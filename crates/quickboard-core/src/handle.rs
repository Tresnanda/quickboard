//! [`Core`]: the single entry handle every UI talks to.

use std::collections::HashSet;
use std::fmt;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use base64::Engine as _;
use zeroize::Zeroizing;

use crate::blobs::BlobReader;
use crate::crypto::new_key;
use crate::gate::gate_confidential;
use crate::history;
use crate::migrate::{self, DbError};
use crate::mime::{ext_for_mime, mime_guess_from_name};
use crate::model::{FileInfo, Item};
use crate::platform::{Authorizer, KeyError, KeyProvider};
use crate::staging;
use crate::store::Store;

/// Where Core keeps its files.
#[derive(Debug, Clone)]
pub struct Paths {
    /// The app-data folder: `quickboard.db`, `blobs/`, `clips.enc`, `staged/`.
    /// Migration snapshots go next to it, as `<name>.backup-v<from>-<ms>`.
    pub data_dir: PathBuf,
    /// The OS temp folder, home of `quickboard-drag/` and `quickboard-clip/`.
    pub temp_dir: PathBuf,
}

impl Paths {
    /// `data_dir` plus the process temp dir ([`std::env::temp_dir`]).
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
            temp_dir: std::env::temp_dir(),
        }
    }
}

/// Opening the core failed. The app must not start on any of these, and none
/// of them mints a key or changes existing data.
#[derive(Debug)]
pub enum OpenError {
    /// The key provider failed (locked keychain, denied prompt, malformed
    /// value). Nothing was read or written.
    Key(KeyError),
    /// The key provider has no DEK, but the data folder holds data: the key
    /// was lost, not a first run. No key was minted; restoring needs the old
    /// key or (M1d) the recovery key.
    Recovery,
    /// The DEK does not open this data (key check failed). Nothing was written.
    WrongKey,
    /// The data folder could not be created.
    DataDir(std::io::Error),
    /// The database could not be opened.
    Store(String),
    /// A format migration failed. The data is as it was before (or, after a
    /// crash past the commit, fully migrated); `backup` is the snapshot taken
    /// before it started, if one was.
    Migration {
        from: i64,
        to: i64,
        message: String,
        backup: Option<PathBuf>,
    },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenError::Key(e) => e.fmt(f),
            OpenError::Recovery => f.write_str(
                "Quickboard's encryption key is missing from the keychain, but this Mac \
                 has Quickboard data. No new key was created and your data is untouched. \
                 Restore the keychain entry (or use your recovery key, once available) and \
                 reopen Quickboard.",
            ),
            OpenError::WrongKey => f.write_str(
                "The encryption key in the keychain does not open your Quickboard data. \
                 Nothing was changed.",
            ),
            OpenError::DataDir(e) => write!(f, "could not create the data folder: {e}"),
            OpenError::Store(m) => f.write_str(m),
            OpenError::Migration {
                from,
                to,
                message,
                backup,
            } => {
                write!(
                    f,
                    "Upgrading your data (schema {from} to {to}) failed: {message}. \
                     Your data was left as it was."
                )?;
                if let Some(b) = backup {
                    write!(f, " A backup is at {}.", b.display())?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for OpenError {}

impl From<KeyError> for OpenError {
    fn from(e: KeyError) -> Self {
        OpenError::Key(e)
    }
}

impl From<DbError> for OpenError {
    fn from(e: DbError) -> Self {
        match e {
            DbError::WrongKey => OpenError::WrongKey,
            DbError::Store(m) => OpenError::Store(m),
            DbError::Migration {
                from,
                to,
                message,
                backup,
            } => OpenError::Migration {
                from,
                to,
                message,
                backup,
            },
        }
    }
}

/// Mtime grace before an unreferenced staged file may be swept: spares a file
/// another window staged mid-startup.
const STAGED_SWEEP_GRACE: Duration = Duration::from_secs(30);
/// Mtime grace for temp files: spares a drag or capture still in flight.
const TEMP_SWEEP_GRACE: Duration = Duration::from_secs(300);

/// Owns the encrypted store, the blobs folder and the DEK. Thread-safe: share
/// it (e.g. in an `Arc`) between UI handlers.
///
/// Errors are plain strings for now because they cross the Tauri IPC boundary
/// unchanged; the UI matches some of them by text.
pub struct Core {
    store: Mutex<Store>,
    paths: Paths,
}

impl Core {
    /// Open the data folder.
    ///
    /// 1. Look at the folder without writing: does it hold data?
    /// 2. Load the DEK. Only when the provider reports "no entry" **and** the
    ///    folder holds no data is a new DEK minted and stored; "no entry" with
    ///    data is [`OpenError::Recovery`].
    /// 3. Check the DEK against the data ([`OpenError::WrongKey`]), snapshot
    ///    and migrate to the current format, finish interrupted file swaps.
    /// 4. Sweep orphan blobs and temp files of interrupted writes.
    pub fn open(paths: Paths, keys: &dyn KeyProvider) -> Result<Core, OpenError> {
        let had_data = migrate::has_data(&paths.data_dir).map_err(OpenError::Store)?;
        let key = Zeroizing::new(match keys.load()? {
            Some(k) => k,
            None if had_data => return Err(OpenError::Recovery),
            None => {
                let k = new_key();
                keys.store(&k)?;
                k
            }
        });
        std::fs::create_dir_all(&paths.data_dir).map_err(OpenError::DataDir)?;
        let (conn, key_id) = migrate::open_db(&paths.data_dir, &key, had_data)?;
        let store = Store::new(conn, *key, key_id, paths.data_dir.join(migrate::BLOB_DIR));
        let core = Core {
            store: Mutex::new(store),
            paths,
        };
        core.sweep_orphan_blobs().map_err(OpenError::Store)?;
        migrate::sweep_history_temps(&core.paths.data_dir);
        Ok(core)
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    /// The store, recovering from a poisoned lock: a panic in one handler
    /// must not lock every later caller out.
    fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Run `read` only after the Confidential gate passes for `id`. The store
    /// lock is released while `auth` prompts.
    fn gated<T>(
        &self,
        id: &str,
        auth: &dyn Authorizer,
        read: impl FnOnce(&Store) -> Result<T, String>,
    ) -> Result<T, String> {
        // SECURITY: the gate must run before any read of the body.
        let confidential = self.store().is_confidential(id)?;
        gate_confidential(confidential, auth)?;
        let store = self.store();
        read(&store)
    }

    /// `<data>/staged`: durable Tray staging. NOT the OS temp dir: macOS reaps
    /// files under `/var/folders/.../T/` after ~3 days, but the Tray keeps a
    /// path reference indefinitely, so a staged image that outlived its bytes
    /// silently "turned into a file". Orphans are reclaimed by
    /// [`Core::sweep_staged_files`] on startup (not on remove, which is undoable).
    fn staged_dir(&self) -> PathBuf {
        self.paths.data_dir.join("staged")
    }

    fn drag_dir(&self) -> PathBuf {
        self.paths.temp_dir.join("quickboard-drag")
    }

    fn clip_capture_dir(&self) -> PathBuf {
        self.paths.temp_dir.join("quickboard-clip")
    }

    /// Delete blob files no live Item references (an interrupted delete, a
    /// failed insert, pre-migration blobs, temp files). Runs on open; returns
    /// the count removed.
    pub fn sweep_orphan_blobs(&self) -> Result<u32, String> {
        let store = self.store();
        let live = store.live_blob_names()?;
        Ok(migrate::sweep_blobs(store.blob_dir(), &live))
    }

    // --- Items -------------------------------------------------------------

    /// Every live Item, without bodies. Timestamps are milliseconds.
    pub fn list_items(&self) -> Result<Vec<Item>, String> {
        self.store().list()
    }

    pub fn add_text_item(
        &self,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: &str,
    ) -> Result<String, String> {
        self.store()
            .add_text(label, category, environment, confidential, value)
    }

    /// Stream the file at `src_path` into an encrypted blob and store it as a
    /// file Item, named after its basename with a mime guessed from the
    /// extension.
    pub fn add_file_item(
        &self,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        src_path: &str,
    ) -> Result<String, String> {
        let mut src = File::open(src_path).map_err(|e| e.to_string())?;
        let filename = Path::new(src_path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file")
            .to_string();
        let mime = mime_guess_from_name(&filename);
        self.store().add_file(
            label,
            category,
            environment,
            confidential,
            &filename,
            &mime,
            &mut src,
        )
    }

    /// Edit an Item; `value` re-encrypts the body of a text Item. Changing the
    /// confidential flag re-encrypts every field and the file blob.
    pub fn update_item(
        &self,
        id: &str,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: Option<&str>,
    ) -> Result<(), String> {
        let mut store = self.store();
        let old_blob = store.update_item(id, label, category, environment, confidential, value)?;
        if let Some(name) = old_blob {
            // Committed; a failed delete leaves an orphan for the next sweep.
            let _ = crate::blobs::delete(store.blob_dir(), &name);
        }
        Ok(())
    }

    pub fn set_pinned(&self, id: &str, pinned: bool) -> Result<(), String> {
        self.store().set_pinned(id, pinned)
    }

    /// Delete an Item: tombstone the row (every ciphertext cleared), then,
    /// once that has committed, remove its blob. A crash in between leaves an
    /// orphan the startup sweep removes.
    pub fn delete_item(&self, id: &str) -> Result<(), String> {
        let store = self.store();
        if let Some(name) = store.delete(id)? {
            crate::blobs::delete(store.blob_dir(), &name)
                .map_err(|e| format!("item deleted, but its file could not be removed yet: {e}"))?;
        }
        Ok(())
    }

    pub fn set_environment(&self, id: &str, environment: &str) -> Result<(), String> {
        self.store().set_environment(id, environment)
    }

    // --- Environments and Categories --------------------------------------

    pub fn list_categories(&self) -> Result<Vec<String>, String> {
        self.store().list_categories()
    }

    pub fn list_environments(&self) -> Result<Vec<String>, String> {
        self.store().list_environments()
    }

    pub fn rename_category(
        &self,
        old: &str,
        new: &str,
        environment: Option<&str>,
    ) -> Result<(), String> {
        self.store().rename_category(old, new, environment)
    }

    pub fn delete_category(&self, category: &str, environment: Option<&str>) -> Result<(), String> {
        self.store().delete_category(category, environment)
    }

    pub fn rename_environment(&self, old: &str, new: &str) -> Result<(), String> {
        self.store().rename_environment(old, new)
    }

    pub fn delete_environment(&self, environment: &str, reassign_to: &str) -> Result<(), String> {
        self.store().delete_environment(environment, reassign_to)
    }

    // --- Gated egress (may prompt; call off the UI thread) -----------------

    /// Decrypt a text Item's value. Confidential items need `auth` first.
    pub fn get_text_value(&self, id: &str, auth: &dyn Authorizer) -> Result<String, String> {
        self.gated(id, auth, |s| s.get_text(id))
    }

    /// Open a file Item as a decrypting stream. The reader holds no lock and
    /// fails (rather than ending early) on tampered or truncated data.
    pub fn open_file(
        &self,
        id: &str,
        auth: &dyn Authorizer,
    ) -> Result<(FileInfo, BlobReader), String> {
        self.gated(id, auth, |s| s.open_file(id))
    }

    /// A file Item's bytes as a `data:` URL, for in-app display (image covers).
    pub fn image_data_url(&self, id: &str, auth: &dyn Authorizer) -> Result<String, String> {
        let (info, bytes) = self.gated(id, auth, |s| s.read_file(id))?;
        Ok(crate::files::to_data_url(&info.mime, &bytes))
    }

    /// The decoded bytes of an image file Item, for pasting. Errors with
    /// "item is not an image" for any other mime.
    pub fn read_image(&self, id: &str, auth: &dyn Authorizer) -> Result<Vec<u8>, String> {
        let (info, bytes) = self.gated(id, auth, |s| s.read_file(id))?;
        if !info.mime.starts_with("image/") {
            return Err("item is not an image".to_string());
        }
        Ok(bytes)
    }

    /// Decrypt a file Item into `<temp>/quickboard-drag/<filename>` for
    /// drag-out and return that path. Streams; never holds the whole file.
    pub fn file_to_temp(&self, id: &str, auth: &dyn Authorizer) -> Result<String, String> {
        let (info, mut reader) = self.open_file(id, auth)?;
        let dir = self.drag_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let p = dir.join(&info.filename);
        let res = File::create(&p).and_then(|mut f| std::io::copy(&mut reader, &mut f));
        if let Err(e) = res {
            let _ = std::fs::remove_file(&p);
            return Err(format!("item {id}: {e}"));
        }
        Ok(p.to_string_lossy().to_string())
    }

    // --- Clipboard history ---------------------------------------------------

    /// Persist the Clipboard history buffer (a JSON array), encrypted. The
    /// write is atomic: a crash leaves the previous buffer intact.
    pub fn save_clip_history(&self, json: &str) -> Result<(), String> {
        let store = self.store();
        history::save(&self.paths.data_dir, store.key(), store.key_id(), json)
    }

    /// Load the Clipboard history buffer; `"[]"` when none was saved yet. A
    /// file that fails to decrypt is moved aside to `clips.enc.corrupt-<ms>`
    /// (never overwritten) and reported as an error.
    pub fn load_clip_history(&self) -> Result<String, String> {
        let store = self.store();
        history::load(&self.paths.data_dir, store.key(), store.key_id())
    }

    /// Stash a captured clipboard image (PNG) as
    /// `<temp>/quickboard-clip/<stamp:x>/clip.png` and return the path.
    pub fn write_clip_capture(&self, png: &[u8]) -> Result<String, String> {
        staging::write_staged(
            &self.clip_capture_dir(),
            staging::now_nanos(),
            "clip.png",
            "",
            png,
        )
    }

    // --- Staging and temp files ---------------------------------------------

    /// Write a small `data:` URL image to `<temp>/quickboard-drag/drag-icon.png`
    /// for use as a drag preview.
    pub fn write_drag_icon(&self, data_url: &str) -> Result<String, String> {
        let b64 = data_url
            .split(',')
            .nth(1)
            .ok_or_else(|| "bad data url".to_string())?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .map_err(|e| e.to_string())?;
        let dir = self.drag_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let p = dir.join("drag-icon.png");
        std::fs::write(&p, &bytes).map_err(|e| e.to_string())?;
        Ok(p.to_string_lossy().to_string())
    }

    /// Write a Tray text entry to a temp `.txt` so it can ride along in a mixed
    /// (files + text) drag-out. Lives in the temp dir the drop-to-save
    /// listeners ignore.
    pub fn stage_text_file(&self, label: &str, value: &str) -> Result<String, String> {
        staging::write_text_note(&self.drag_dir(), label, value)
    }

    /// Stage bytes dropped into the UI as a `data:` URL (browser image drags,
    /// Finder files on the Tray) in the durable staged dir.
    pub fn stage_blob_file(&self, data_url: &str, name: &str) -> Result<String, String> {
        let (mime, bytes) = crate::files::parse_data_url(data_url)?;
        staging::write_staged(
            &self.staged_dir(),
            staging::now_nanos(),
            name,
            ext_for_mime(mime),
            &bytes,
        )
    }

    /// Copy an already-written file (a Clipboard-lane image in the temp clip
    /// dir) into the durable staged dir, so a Shelf entry referencing it
    /// survives temp reaping. `mime` backfills an extension when `name` has none.
    pub fn persist_staged_file(
        &self,
        path: &str,
        name: &str,
        mime: Option<&str>,
    ) -> Result<String, String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        staging::write_staged(
            &self.staged_dir(),
            staging::now_nanos(),
            name,
            ext_for_mime(mime.unwrap_or("")),
            &bytes,
        )
    }

    /// Startup sweep: delete staged files the Tray no longer references.
    /// No undo is pending across a restart, so an unreferenced file is a true
    /// orphan. Returns the count removed.
    pub fn sweep_staged_files(&self, keep: Vec<String>) -> u32 {
        let keep: HashSet<String> = keep.into_iter().collect();
        staging::sweep_dir(&self.staged_dir(), &keep, STAGED_SWEEP_GRACE)
    }

    /// Startup sweep: delete plaintext temp files (drag-out decrypts, clipboard
    /// captures) the Tray/Clipboard no longer reference. Returns the count removed.
    pub fn sweep_temp_files(&self, keep: Vec<String>) -> u32 {
        let keep: HashSet<String> = keep.into_iter().collect();
        let mut n = staging::sweep_flat_dir(&self.drag_dir(), &keep, TEMP_SWEEP_GRACE);
        // quickboard-clip nests per-capture stamp subdirs — same layout as the
        // staged dir, so the subdir sweeper is the right tool.
        n += staging::sweep_dir(&self.clip_capture_dir(), &keep, TEMP_SWEEP_GRACE);
        n
    }
}
