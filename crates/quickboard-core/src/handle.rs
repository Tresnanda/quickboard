//! [`Core`]: the single entry handle every UI talks to.

use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use base64::Engine as _;
use zeroize::Zeroizing;

use crate::appearance::{Appearance, AppearanceEntry, AppearancePatch, OwnerKind};
use crate::blobs::BlobReader;
use crate::clips::{ClipLimits, ClipWatch};
use crate::crypto::new_key;
use crate::events::{Change, Listener};
use crate::fsutil::now_ms;
use crate::gate::{gate_confidential, EDIT_REASON, RECOVERY_REASON};
use crate::kv::{Flags, FlagsPatch, Profile, ProfilePatch, Settings, SettingsPatch};
use crate::migrate::{self, DbError};
use crate::mime::mime_guess_from_name;
use crate::model::{FileInfo, Item, Kind};
use crate::platform::{Authorizer, KeyError, KeyProvider, Pasteboard};
use crate::quarantine::{self, QuarantineNotice};
use crate::recovery::{self, RecoveryError, RecoveryStatus};
use crate::seal::Sealer;
use crate::staging;
use crate::store::Store;
use crate::taxonomy::{Category, Environment};

/// Where Core keeps its files.
#[derive(Debug, Clone)]
pub struct Paths {
    /// The app-data folder: `quickboard.db` and `blobs/`. Migration snapshots
    /// go next to it, as `<name>.backup-v<from>-<ms>`.
    pub data_dir: PathBuf,
    /// The OS temp folder, home of `quickboard-drag/` (drag-out decrypts
    /// that live only while a drag is in flight).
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
    /// was lost, not a first run. No key was minted; restore the old key or
    /// use the recovery key ([`Core::restore_from_recovery_key`]).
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
                 Enter your recovery key, or restore the keychain entry, and reopen \
                 Quickboard.",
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

/// Mtime grace for drag temp files at startup: spares a drag in flight in
/// another process instance.
const TEMP_SWEEP_GRACE: Duration = Duration::from_secs(300);

/// Owns the encrypted store, the blobs folder and the DEK. Thread-safe: share
/// it (e.g. in an `Arc`) between UI handlers.
///
/// Errors are plain strings for now because they cross the Tauri IPC boundary
/// unchanged; the UI matches some of them by text.
pub struct Core {
    pub(crate) store: Mutex<Store>,
    pub(crate) paths: Paths,
    pub(crate) listeners: Mutex<Vec<Listener>>,
    pub(crate) watch: Mutex<ClipWatch>,
    pub(crate) clip_limits: Mutex<ClipLimits>,
    /// Mirror of the Clipboard-history setting, read by every poll.
    pub(crate) history_on: AtomicBool,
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
    /// 4. Purge removed clips and Tray entries and cached covers of owners
    ///    that are gone, sweep orphan blobs and leftover drag-out temp files.
    /// 5. Delete the snapshot of a successful migration once it is 14 days
    ///    old; finish quarantine folders a crash left.
    pub fn open(paths: Paths, keys: &dyn KeyProvider) -> Result<Core, OpenError> {
        Core::open_at(paths, keys, now_ms())
    }

    /// [`Core::open`] with the current time given, for snapshot retention.
    pub(crate) fn open_at(
        paths: Paths,
        keys: &dyn KeyProvider,
        now: i64,
    ) -> Result<Core, OpenError> {
        let had_data = migrate::has_data(&paths.data_dir).map_err(OpenError::Store)?;
        let key = match keys.load()? {
            Some(k) => k,
            None if had_data => return Err(OpenError::Recovery),
            None => {
                let k = new_key();
                keys.store(&k)?;
                k
            }
        };
        std::fs::create_dir_all(&paths.data_dir).map_err(OpenError::DataDir)?;
        let (conn, key_id) = migrate::open_db(&paths, &key, had_data, now)?;
        let store = Store::new(
            conn,
            Sealer::new(key, key_id, paths.data_dir.join(migrate::BLOB_DIR)),
        );
        let history = store
            .settings()
            .map_err(OpenError::Store)?
            .clipboard_history;
        let core = Core {
            store: Mutex::new(store),
            paths,
            listeners: Mutex::new(Vec::new()),
            watch: Mutex::new(ClipWatch::default()),
            clip_limits: Mutex::new(ClipLimits::default()),
            history_on: AtomicBool::new(history),
        };
        core.purge_removed(i64::MAX).map_err(OpenError::Store)?;
        core.store()
            .purge_cover_orphans()
            .map_err(OpenError::Store)?;
        core.sweep_orphan_blobs().map_err(OpenError::Store)?;
        staging::sweep_flat_dir(&core.drag_dir(), &Default::default(), TEMP_SWEEP_GRACE);
        Ok(core)
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    /// The store, recovering from a poisoned lock: a panic in one handler
    /// must not lock every later caller out.
    pub(crate) fn store(&self) -> MutexGuard<'_, Store> {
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

    pub(crate) fn drag_dir(&self) -> PathBuf {
        self.paths.temp_dir.join("quickboard-drag")
    }

    /// Hard-delete clips and Tray entries removed before `before` (ms).
    fn purge_removed(&self, before: i64) -> Result<(), String> {
        let store = self.store();
        let tx = store
            .conn
            .unchecked_transaction()
            .map_err(|e| e.to_string())?;
        let gone = crate::clips::purge_removed(&tx, before)?;
        tx.commit().map_err(|e| e.to_string())?;
        store.s.delete_blobs(gone.iter());
        Ok(())
    }

    /// Delete blob files no live record references (an interrupted delete, a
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

    fn items_changed(&self, ids: &[&str], taxonomy: bool) {
        self.emit(Change::Items {
            ids: ids.iter().map(|s| s.to_string()).collect(),
        });
        if taxonomy {
            self.emit(Change::Taxonomy);
        }
    }

    /// Add a text Item, placed by Environment and Category name (created if
    /// missing).
    pub fn add_text_item(
        &self,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: &str,
    ) -> Result<String, String> {
        let id = self
            .store()
            .add_text(label, category, environment, confidential, value)?;
        self.items_changed(&[&id], true);
        Ok(id)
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
        let id = self.store().add_file(
            label,
            category,
            environment,
            confidential,
            &filename,
            &mime,
            &mut src,
        )?;
        self.items_changed(&[&id], true);
        Ok(id)
    }

    /// Edit an Item; `value` re-encrypts the body of a text Item. Changing the
    /// confidential flag re-encrypts every field and the file blob.
    ///
    /// SECURITY: editing a Confidential item, clearing its flag included, goes
    /// through `auth` first (the store lock is released while it prompts). A
    /// denied prompt changes nothing. Marking an item Confidential never
    /// prompts.
    #[allow(clippy::too_many_arguments)]
    pub fn update_item(
        &self,
        id: &str,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: Option<&str>,
        auth: &dyn Authorizer,
    ) -> Result<(), String> {
        let was_confidential = self.store().is_confidential(id)?;
        if was_confidential {
            auth.authorize(EDIT_REASON).map_err(|e| e.to_string())?;
        }
        {
            let store = self.store();
            // Refuses if the item became Confidential while `auth` prompted.
            let old_blob = store.update_item(
                id,
                label,
                category,
                environment,
                confidential,
                value,
                was_confidential,
            )?;
            // Committed; a failed delete leaves an orphan for the next sweep.
            store.s.delete_blobs(old_blob.iter());
        }
        self.items_changed(&[id], true);
        Ok(())
    }

    pub fn set_pinned(&self, id: &str, pinned: bool) -> Result<(), String> {
        self.store().set_pinned(id, pinned)?;
        self.items_changed(&[id], false);
        Ok(())
    }

    /// Delete an Item: tombstone the row (every ciphertext cleared, its
    /// appearance and Tray references dropped), then, once that has
    /// committed, remove its blob. A crash in between leaves an orphan the
    /// startup sweep removes.
    pub fn delete_item(&self, id: &str) -> Result<(), String> {
        let res = {
            let store = self.store();
            let gone = store.delete(id)?;
            let mut err = None;
            for name in &gone {
                if let Err(e) = crate::blobs::delete(store.blob_dir(), name) {
                    err = Some(format!(
                        "item deleted, but its file could not be removed yet: {e}"
                    ));
                }
            }
            err
        };
        self.items_changed(&[id], false);
        self.emit(Change::Appearance);
        self.emit(Change::Tray);
        match res {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    /// Move an Item to the Environment named `environment` (created if
    /// missing), into the Category of the same name there.
    pub fn set_environment(&self, id: &str, environment: &str) -> Result<(), String> {
        self.store().set_environment(id, environment)?;
        self.items_changed(&[id], true);
        Ok(())
    }

    // --- Environments and Categories --------------------------------------

    /// Every Environment, in sidebar order.
    pub fn list_environments(&self) -> Result<Vec<Environment>, String> {
        let store = self.store();
        store.environments(&store.conn)
    }

    /// Every Category, by Environment, then name.
    pub fn list_categories(&self) -> Result<Vec<Category>, String> {
        let store = self.store();
        store.categories(&store.conn)
    }

    fn taxonomy_changed(&self, gone: Vec<String>) {
        self.store().s.delete_blobs(gone.iter());
        self.emit(Change::Taxonomy);
        self.emit(Change::Items { ids: Vec::new() });
        self.emit(Change::Appearance);
    }

    /// A new, empty Environment (names are unique, ignoring case).
    pub fn create_environment(&self, name: &str) -> Result<String, String> {
        let id = self.store().create_environment(name)?;
        self.emit(Change::Taxonomy);
        Ok(id)
    }

    pub fn rename_environment(&self, id: &str, name: &str) -> Result<(), String> {
        self.store().rename_environment(id, name)?;
        self.taxonomy_changed(Vec::new());
        self.emit(Change::Settings);
        Ok(())
    }

    /// Delete an Environment in one transaction; its Items (and Categories)
    /// move to the Environment named `reassign_to`.
    pub fn delete_environment(&self, id: &str, reassign_to: &str) -> Result<(), String> {
        let gone = self.store().delete_environment(id, reassign_to)?;
        self.taxonomy_changed(gone);
        self.emit(Change::Settings);
        Ok(())
    }

    /// Rename Categories (one folder across several Environments) in one
    /// transaction; onto an existing name in the same Environment, they merge.
    pub fn rename_categories(&self, ids: &[String], name: &str) -> Result<(), String> {
        let gone = self.store().rename_categories(ids, name)?;
        self.taxonomy_changed(gone);
        Ok(())
    }

    /// Delete Categories in one transaction; their Items move to
    /// "Uncategorized" in the same Environment.
    pub fn delete_categories(&self, ids: &[String]) -> Result<(), String> {
        let gone = self.store().delete_categories(ids)?;
        self.taxonomy_changed(gone);
        Ok(())
    }

    // --- Appearance -------------------------------------------------------

    /// Every appearance row (Items, Categories, Environments).
    pub fn list_appearance(&self) -> Result<Vec<AppearanceEntry>, String> {
        self.store().appearance_list()
    }

    pub fn appearance(&self, kind: OwnerKind, id: &str) -> Result<Appearance, String> {
        self.store().appearance(kind, id)
    }

    pub fn set_appearance(
        &self,
        kind: OwnerKind,
        id: &str,
        patch: &AppearancePatch,
    ) -> Result<(), String> {
        self.store().set_appearance(kind, id, patch)?;
        self.emit(Change::Appearance);
        Ok(())
    }

    /// Set an owner's cover from a `data:` URL, or remove it with `None`. The
    /// image is stored as an encrypted blob.
    pub fn set_cover(
        &self,
        kind: OwnerKind,
        id: &str,
        data_url: Option<&str>,
    ) -> Result<(), String> {
        let parsed = match data_url {
            Some(u) => Some(crate::files::parse_data_url(u)?),
            None => None,
        };
        {
            let store = self.store();
            let old = store.set_cover(
                kind,
                id,
                parsed.as_ref().map(|(m, b)| {
                    let m: &str = if m.is_empty() { "image/png" } else { m };
                    (m, b.as_slice())
                }),
            )?;
            store.s.delete_blobs(old.iter());
        }
        self.emit(Change::Appearance);
        Ok(())
    }

    /// An owner's cover image `(mime, bytes)`.
    pub fn cover(&self, kind: OwnerKind, id: &str) -> Result<Option<(String, Vec<u8>)>, String> {
        self.store().cover(kind, id)
    }

    // --- Settings, profile, flags -----------------------------------------

    pub fn settings(&self) -> Result<Settings, String> {
        self.store().settings()
    }

    pub fn update_settings(&self, patch: SettingsPatch) -> Result<Settings, String> {
        let s = self.store().update_settings(patch)?;
        self.history_on
            .store(s.clipboard_history, Ordering::Relaxed);
        self.emit(Change::Settings);
        Ok(s)
    }

    pub fn profile(&self) -> Result<Profile, String> {
        self.store().profile()
    }

    pub fn update_profile(&self, patch: ProfilePatch) -> Result<Profile, String> {
        let p = self.store().update_profile(patch)?;
        self.emit(Change::Settings);
        Ok(p)
    }

    pub fn flags(&self) -> Result<Flags, String> {
        self.store().flags()
    }

    pub fn update_flags(&self, patch: FlagsPatch) -> Result<Flags, String> {
        let f = self.store().update_flags(patch)?;
        self.emit(Change::Settings);
        Ok(f)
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

    /// Put an Item on the pasteboard (gated): a text Item's value, or an
    /// image file's image. History skips the write. Records a use: every
    /// copy and paste of an Item goes through here.
    pub fn copy_item(
        &self,
        id: &str,
        auth: &dyn Authorizer,
        pb: &dyn Pasteboard,
    ) -> Result<(), String> {
        let kind = self.store().row(id)?.kind;
        match kind {
            Kind::Text => {
                let v = Zeroizing::new(self.get_text_value(id, auth)?);
                self.write_text_to_pasteboard(pb, &v)?;
            }
            Kind::File => {
                let bytes = Zeroizing::new(self.read_image(id, auth)?);
                self.write_image_to_pasteboard(pb, &bytes)?;
            }
        }
        self.record_use(id);
        Ok(())
    }

    /// Decrypt a file Item into `<temp>/quickboard-drag/<filename>` for
    /// drag-out and return that path. Streams; never holds the whole file.
    /// Release it with [`Core::release_drag_files`] when the drag ends.
    /// Records a use.
    pub fn file_to_temp(&self, id: &str, auth: &dyn Authorizer) -> Result<String, String> {
        let (info, mut reader) = self.open_file(id, auth)?;
        let path = self
            .write_drag_file(&info.filename, &mut reader)
            .map_err(|e| format!("item {id}: {e}"))?;
        self.record_use(id);
        Ok(path)
    }

    /// Decrypt a file Item into `dest`, the path a drop target asked for
    /// (a promised file on drag-out), and record a use. Gated first, then
    /// streamed into a sibling temp file that is renamed over `dest`, so a
    /// failure leaves nothing half-written. No copy stays in the drag folder.
    pub fn write_file_to(
        &self,
        id: &str,
        auth: &dyn Authorizer,
        dest: &Path,
    ) -> Result<(), String> {
        let (_, mut reader) = self.open_file(id, auth)?;
        crate::fsutil::write_with(dest, |f| std::io::copy(&mut reader, f).map(drop))
            .map_err(|e| format!("item {id}: {e}"))?;
        self.record_use(id);
        Ok(())
    }

    /// Stamp an Item as used now (last used, use count), after a successful
    /// copy, paste or drag-out. "Most recent" on the board sorts by this.
    /// Best-effort: the egress already happened, so a failed stamp is not an
    /// error for the caller.
    pub(crate) fn record_use(&self, id: &str) {
        if self.store().record_use(id, now_ms()).is_ok() {
            self.items_changed(&[id], false);
        }
    }

    // --- Recovery key ------------------------------------------------------

    /// Whether a recovery key exists and has been confirmed as saved.
    pub fn recovery_status(&self) -> Result<RecoveryStatus, String> {
        recovery::status(&self.store().conn)
    }

    /// Make a new recovery key (Touch ID first) and return its code, to be
    /// shown once. Replaces any earlier key: the old code stops working. The
    /// new one counts as saved only after [`Core::confirm_recovery_key`].
    /// Slow (Argon2id); call it off the UI thread.
    pub fn create_recovery_key(&self, auth: &dyn Authorizer) -> Result<String, String> {
        auth.authorize(RECOVERY_REASON).map_err(|e| e.to_string())?;
        let code = recovery::generate_code();
        let canonical = recovery::parse_code(&code).map_err(|e| e.to_string())?;
        // Derive outside the store lock, with a copy of the key that is wiped
        // when this returns.
        let (key, key_id) = {
            let store = self.store();
            (store.s.key().duplicate(), store.s.key_id())
        };
        let wrapped = recovery::wrap(&key, key_id, &canonical, &recovery::KdfParams::current())?;
        recovery::store_wrapped(&self.store().conn, &wrapped, now_ms())?;
        self.emit(Change::Settings);
        Ok(code.to_string())
    }

    /// The user confirmed they saved the current recovery code.
    pub fn confirm_recovery_key(&self) -> Result<RecoveryStatus, String> {
        let status = {
            let store = self.store();
            if !recovery::mark_saved(&store.conn, now_ms())? {
                return Err("there is no recovery key to confirm".into());
            }
            recovery::status(&store.conn)?
        };
        self.emit(Change::Settings);
        Ok(status)
    }

    /// Restore access with a recovery code after [`OpenError::Recovery`]:
    /// unwrap the DEK stored in `paths.data_dir`, prove it against the key
    /// check and store it through `keys` (only when `keys` has no entry).
    /// Writes nothing to the data folder; open the core again afterwards.
    /// Slow (Argon2id); call it off the UI thread.
    pub fn restore_from_recovery_key(
        paths: &Paths,
        keys: &dyn KeyProvider,
        code: &str,
    ) -> Result<(), RecoveryError> {
        recovery::restore(&paths.data_dir, keys, code)
    }

    // --- Quarantine ----------------------------------------------------------

    /// What migrations set aside that the user hasn't been told about.
    pub fn quarantine_notice(&self) -> Option<QuarantineNotice> {
        quarantine::notice(&self.paths.data_dir)
    }

    /// The notice was shown; don't show it again.
    pub fn dismiss_quarantine_notice(&self) -> Result<(), String> {
        quarantine::mark_seen(&self.paths.data_dir, now_ms())
    }

    // --- Drag-out temp files ----------------------------------------------

    /// Write `src` to `<temp>/quickboard-drag/<name>` and return the path.
    pub(crate) fn write_drag_file(&self, name: &str, src: &mut dyn Read) -> Result<String, String> {
        let dir = self.drag_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let name = staging::safe_file_name(name, "");
        let p = dir.join(name);
        let res = File::create(&p).and_then(|mut f| std::io::copy(src, &mut f));
        if let Err(e) = res {
            let _ = std::fs::remove_file(&p);
            return Err(e.to_string());
        }
        Ok(p.to_string_lossy().to_string())
    }

    /// Delete drag-out temp files once their drag has ended. Paths outside
    /// the drag folder are ignored. Returns the count removed.
    pub fn release_drag_files(&self, paths: &[String]) -> u32 {
        let dir = self.drag_dir();
        let mut n = 0;
        for p in paths {
            let p = Path::new(p);
            if p.parent() == Some(dir.as_path()) && std::fs::remove_file(p).is_ok() {
                n += 1;
            }
        }
        n
    }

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
    /// (files + text) drag-out. Release it like any drag file.
    pub fn stage_text_file(&self, label: &str, value: &str) -> Result<String, String> {
        staging::write_text_note(&self.drag_dir(), label, value)
    }
}
