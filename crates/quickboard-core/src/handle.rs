//! [`Core`]: the single entry handle every UI talks to.

use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use base64::Engine as _;

use crate::gate::gate_confidential;
use crate::keys;
use crate::mime::{ext_for_mime, mime_guess_from_name};
use crate::model::Item;
use crate::platform::{Authorizer, KeyError, KeyProvider};
use crate::staging;
use crate::store::Store;

/// Where Core keeps its files.
#[derive(Debug, Clone)]
pub struct Paths {
    /// The app-data folder: `quickboard.db`, `blobs/`, `clips.enc`, `staged/`.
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

/// Opening the core failed. The app must not start on any of these.
#[derive(Debug)]
pub enum OpenError {
    /// The DEK could not be loaded (and was deliberately not re-minted).
    Key(KeyError),
    /// The data folder could not be created.
    DataDir(std::io::Error),
    /// The SQLite store could not be opened or migrated.
    Store(String),
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenError::Key(e) => e.fmt(f),
            OpenError::DataDir(e) => e.fmt(f),
            OpenError::Store(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for OpenError {}

impl From<KeyError> for OpenError {
    fn from(e: KeyError) -> Self {
        OpenError::Key(e)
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
    /// Load the DEK through `keys` (minting one only on "no entry"), create the
    /// data folder, and open `quickboard.db` inside it.
    pub fn open(paths: Paths, keys: &dyn KeyProvider) -> Result<Core, OpenError> {
        let key = keys::load_or_create(keys)?;
        std::fs::create_dir_all(&paths.data_dir).map_err(OpenError::DataDir)?;
        let db_path = paths.data_dir.join("quickboard.db");
        let store = Store::open(&db_path.to_string_lossy(), key).map_err(OpenError::Store)?;
        Ok(Core {
            store: Mutex::new(store),
            paths,
        })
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

    // --- Items -------------------------------------------------------------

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

    /// Read the file at `src_path` and store it as a file Item, named after its
    /// basename with a mime guessed from the extension.
    pub fn add_file_item(
        &self,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        src_path: &str,
    ) -> Result<String, String> {
        let bytes = std::fs::read(src_path).map_err(|e| e.to_string())?;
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
            &bytes,
        )
    }

    /// Edit an Item's metadata; `value` re-encrypts the body of a text Item.
    pub fn update_item(
        &self,
        id: &str,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: Option<&str>,
    ) -> Result<(), String> {
        self.store()
            .update_item(id, label, category, environment, confidential, value)
    }

    pub fn set_pinned(&self, id: &str, pinned: bool) -> Result<(), String> {
        self.store().set_pinned(id, pinned)
    }

    pub fn delete_item(&self, id: &str) -> Result<(), String> {
        self.store().delete(id)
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

    /// A file Item's bytes as a `data:` URL, for in-app display (image covers).
    pub fn image_data_url(&self, id: &str, auth: &dyn Authorizer) -> Result<String, String> {
        let (_filename, mime, bytes) = self.gated(id, auth, |s| s.read_file(id))?;
        Ok(crate::files::to_data_url(&mime, &bytes))
    }

    /// The decoded bytes of an image file Item, for pasting. Errors with
    /// "item is not an image" for any other mime.
    pub fn read_image(&self, id: &str, auth: &dyn Authorizer) -> Result<Vec<u8>, String> {
        let (_filename, mime, bytes) = self.gated(id, auth, |s| s.read_file(id))?;
        if !mime.starts_with("image/") {
            return Err("item is not an image".to_string());
        }
        Ok(bytes)
    }

    /// Decrypt a file Item into `<temp>/quickboard-drag/<filename>` for
    /// drag-out and return that path.
    pub fn file_to_temp(&self, id: &str, auth: &dyn Authorizer) -> Result<String, String> {
        let (filename, bytes) = self.gated(id, auth, |s| s.read_file_bytes(id))?;
        let dir = self.drag_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let p = dir.join(filename);
        std::fs::write(&p, bytes).map_err(|e| e.to_string())?;
        Ok(p.to_string_lossy().to_string())
    }

    // --- Clipboard history ---------------------------------------------------

    /// Persist the Clipboard history buffer (a JSON array), encrypted.
    pub fn save_clip_history(&self, json: &str) -> Result<(), String> {
        self.store().save_clips(json)
    }

    /// Load the Clipboard history buffer; `"[]"` when none was saved yet.
    pub fn load_clip_history(&self) -> Result<String, String> {
        self.store().load_clips()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fakes::{FakeAuth, MemKeys};

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("qb-core-test-{tag}-{}", staging::now_nanos()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn open(tag: &str) -> (Core, PathBuf) {
        let root = scratch(tag);
        let paths = Paths {
            data_dir: root.join("data"),
            temp_dir: root.join("tmp"),
        };
        (Core::open(paths, &MemKeys::empty()).unwrap(), root)
    }

    #[test]
    fn core_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Core>();
    }

    #[test]
    fn open_creates_the_database_and_reopens_with_the_same_key() {
        let root = scratch("reopen");
        let keys = MemKeys::empty();
        let paths = Paths {
            data_dir: root.join("data"),
            temp_dir: root.join("tmp"),
        };
        let id = {
            let core = Core::open(paths.clone(), &keys).unwrap();
            core.add_text_item("Note", "Home", "Personal", false, "hello")
                .unwrap()
        };
        assert!(root.join("data").join("quickboard.db").exists());
        let core = Core::open(paths, &keys).unwrap();
        assert_eq!(
            core.get_text_value(&id, &FakeAuth::allow()).unwrap(),
            "hello"
        );
        assert_eq!(keys.store_calls(), 1);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn open_aborts_on_key_error_without_touching_disk() {
        let root = scratch("keyerr");
        let keys = MemKeys::failing(KeyError::Unavailable("keychain read failed: locked".into()));
        let err = Core::open(Paths::new(root.join("data")), &keys)
            .err()
            .expect("open must fail");
        assert!(matches!(err, OpenError::Key(_)));
        assert_eq!(err.to_string(), "keychain read failed: locked");
        assert!(!root.join("data").exists());
        assert_eq!(keys.store_calls(), 0);
        std::fs::remove_dir_all(&root).ok();
    }

    /// A confidential item stored through Core reports confidential, so the
    /// gate actually engages: without auth nothing is released.
    #[test]
    fn confidential_text_needs_auth() {
        let (core, root) = open("gate-text");
        let secret = core
            .add_text_item("KTP number", "Identity", "Personal", true, "1234567890")
            .unwrap();
        let plain = core
            .add_text_item("Nickname", "Personal", "Personal", false, "hi")
            .unwrap();

        let deny = FakeAuth::deny("biometric auth failed: UserCanceled");
        assert_eq!(
            core.get_text_value(&secret, &deny),
            Err("biometric auth failed: UserCanceled".to_string())
        );
        assert_eq!(core.get_text_value(&plain, &deny).unwrap(), "hi");
        assert_eq!(deny.calls(), 1); // only the confidential read prompted

        let allow = FakeAuth::allow();
        assert_eq!(core.get_text_value(&secret, &allow).unwrap(), "1234567890");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn file_egress_is_gated_and_writes_drag_temp() {
        let (core, root) = open("gate-file");
        let src = root.join("ktp.png");
        std::fs::write(&src, b"PNGBYTES").unwrap();
        let id = core
            .add_file_item("KTP", "Identity", "Personal", true, &src.to_string_lossy())
            .unwrap();

        let deny = FakeAuth::deny("no");
        assert!(core.file_to_temp(&id, &deny).is_err());
        assert!(core.image_data_url(&id, &deny).is_err());
        assert!(core.read_image(&id, &deny).is_err());
        assert!(!root.join("tmp").join("quickboard-drag").exists());

        let allow = FakeAuth::allow();
        let p = core.file_to_temp(&id, &allow).unwrap();
        assert_eq!(
            Path::new(&p),
            root.join("tmp").join("quickboard-drag").join("ktp.png")
        );
        assert_eq!(std::fs::read(&p).unwrap(), b"PNGBYTES");
        assert_eq!(
            core.image_data_url(&id, &allow).unwrap(),
            crate::files::to_data_url("image/png", b"PNGBYTES")
        );
        assert_eq!(core.read_image(&id, &allow).unwrap(), b"PNGBYTES");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn read_image_rejects_non_images() {
        let (core, root) = open("notimg");
        let src = root.join("doc.pdf");
        std::fs::write(&src, b"%PDF").unwrap();
        let id = core
            .add_file_item("Doc", "Work", "Personal", false, &src.to_string_lossy())
            .unwrap();
        assert_eq!(
            core.read_image(&id, &FakeAuth::allow()),
            Err("item is not an image".to_string())
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn staging_writes_land_in_their_folders_and_sweeps_reclaim_them() {
        let (core, root) = open("stage");
        let staged = core
            .stage_blob_file(&crate::files::to_data_url("image/png", b"P"), "shot")
            .unwrap();
        assert!(staged.starts_with(&*root.join("data").join("staged").to_string_lossy()));
        assert!(staged.ends_with("shot.png"));

        let persisted = core
            .persist_staged_file(&staged, "copy", Some("image/jpeg"))
            .unwrap();
        assert!(persisted.ends_with("copy.jpg"));

        let note = core.stage_text_file("Hello", "world").unwrap();
        assert_eq!(
            Path::new(&note),
            root.join("tmp").join("quickboard-drag").join("Hello.txt")
        );
        let icon = core
            .write_drag_icon(&crate::files::to_data_url("image/png", b"I"))
            .unwrap();
        assert!(icon.ends_with("drag-icon.png"));
        let clip = core.write_clip_capture(b"PNG").unwrap();
        assert!(clip.starts_with(&*root.join("tmp").join("quickboard-clip").to_string_lossy()));
        assert!(clip.ends_with("clip.png"));

        // Everything was just written, so the mtime grace spares it all.
        assert_eq!(core.sweep_staged_files(vec![]), 0);
        assert_eq!(core.sweep_temp_files(vec![]), 0);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn clip_history_round_trips() {
        let (core, root) = open("clips");
        assert_eq!(core.load_clip_history().unwrap(), "[]");
        core.save_clip_history(r#"[{"id":"a"}]"#).unwrap();
        assert_eq!(core.load_clip_history().unwrap(), r#"[{"id":"a"}]"#);
        assert!(root.join("data").join("clips.enc").exists());
        std::fs::remove_dir_all(&root).ok();
    }
}
