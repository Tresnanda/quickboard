//! The production app's one-time cutover from the Tauri app (v1.0.0, M7), after core opens.
//!
//! **Login item.** The Tauri app launched at login through `tauri-plugin-autostart` 2.5.1 with
//! `MacosLauncher::LaunchAgent` and `--hidden`. That plugin (via `auto-launch` 0.5.0) writes
//! `~/Library/LaunchAgents/<app name>.plist` with `Label` = the app name, `ProgramArguments` =
//! the executable path and `--hidden`, and `RunAtLoad`; the app name is Tauri's
//! `package_info().name`, the `productName` `quickboard`. It counts as enabled exactly when that
//! file exists (`AutoLaunch::is_enabled`). So: if `~/Library/LaunchAgents/quickboard.plist` exists
//! and is the Tauri app's (label `quickboard`, runs `…/Contents/MacOS/quickboard`), register
//! Rune's login item ([`crate::login`]) and, once that worked, delete the file. If registering
//! fails, the old agent stays: it still starts this app (same executable path, same `--hidden`)
//! and the cutover runs again next launch.
//!
//! **Tauri leftovers.** What the Tauri app leaves that this app never reads (macOS):
//!
//! | Path | What | Here |
//! |---|---|---|
//! | `~/Library/WebKit/<bundle id>/` | WKWebView website data (localStorage, IndexedDB) | deleted once core's legacy import is done (v0.3.0 moved localStorage into core); kept otherwise |
//! | `~/Library/Caches/<bundle id>/WebKit/` | WKWebView network cache | deleted |
//! | `~/Library/Caches/<bundle id>/` (rest) | shared with this app (Rune's updater stages in `Updates/`) | kept |
//! | `~/Library/HTTPStorages/<bundle id>[.binarycookies]` | URL-loading cookies and HSTS; any framework of this app may use it too | kept |
//! | `~/Library/Saved Application State/<bundle id>.savedState`, `~/Library/Preferences/<bundle id>.plist` | AppKit state and defaults, keyed by bundle id, so this app's too | kept |
//! | `$TMPDIR/tauri_current_app*`, `$TMPDIR/tauri_updated_app*` | a crashed Tauri update's temp folders (removed on success); the names aren't Quickboard's alone | kept |
//! | `$TMPDIR/quickboard-clip/`, `$TMPDIR/quickboard-drag/` | core's (its migrations and startup sweeps own them) | core |
//! | `~/Library/Application Support/<bundle id>/` | the data folder | never touched |
//!
//! Core's `tauri_cutover` flag records that the cutover finished, so it runs once.

use std::path::{Path, PathBuf};

/// The Tauri app's LaunchAgent label and file stem (`productName`).
pub const TAURI_AGENT_LABEL: &str = "quickboard";

/// `~/Library/LaunchAgents/quickboard.plist`.
pub fn tauri_launch_agent(home: &Path) -> PathBuf {
    home.join("Library")
        .join("LaunchAgents")
        .join(format!("{TAURI_AGENT_LABEL}.plist"))
}

/// Whether `plist` is the agent `tauri-plugin-autostart` wrote for the Tauri app.
pub fn is_tauri_agent(plist: &str) -> bool {
    string_after(plist, "<key>Label</key>") == Some(TAURI_AGENT_LABEL)
        && plist.contains("/Contents/MacOS/quickboard</string>")
}

/// The `<string>` right after `key` (whitespace between them only).
fn string_after<'a>(plist: &'a str, key: &str) -> Option<&'a str> {
    let rest = plist[plist.find(key)? + key.len()..].trim_start();
    let rest = rest.strip_prefix("<string>")?;
    Some(&rest[..rest.find("</string>")?])
}

/// Turns this app's login item on (`Ok` once registered, even if macOS still wants the person
/// to allow it in System Settings).
pub trait LoginItems {
    fn enable(&self) -> Result<(), String>;
}

/// What happened to the Tauri app's login item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginMove {
    /// The Tauri app wasn't launching at login.
    NoTauriAgent,
    /// Something else sits at that path: left alone.
    NotTauris,
    /// Rune's login item is on and the Tauri agent is gone.
    Moved,
    /// Rune's login item couldn't be turned on, or the agent couldn't be deleted: the agent
    /// stays, and the cutover runs again next launch.
    Failed(String),
}

/// Move the Tauri app's login item (if it had one) to this app.
pub fn move_login_item(home: &Path, login: &dyn LoginItems) -> LoginMove {
    let agent = tauri_launch_agent(home);
    let plist = match std::fs::read_to_string(&agent) {
        Ok(p) => p,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return LoginMove::NoTauriAgent,
        Err(e) => return LoginMove::Failed(format!("reading {}: {e}", agent.display())),
    };
    if !is_tauri_agent(&plist) {
        return LoginMove::NotTauris;
    }
    if let Err(e) = login.enable() {
        return LoginMove::Failed(format!("turning on Open at Login: {e}"));
    }
    match std::fs::remove_file(&agent) {
        Ok(()) => LoginMove::Moved,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => LoginMove::Moved,
        Err(e) => LoginMove::Failed(format!("deleting {}: {e}", agent.display())),
    }
}

/// The Tauri-only WebKit folders under `home` for `bundle_id`: the website-data store and the
/// network cache.
pub fn webkit_leftovers(home: &Path, bundle_id: &str) -> [PathBuf; 2] {
    let lib = home.join("Library");
    [
        lib.join("WebKit").join(bundle_id),
        lib.join("Caches").join(bundle_id).join("WebKit"),
    ]
}

/// What the sweep did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sweep {
    pub removed: Vec<PathBuf>,
    /// The WebKit store was kept because core never imported the Tauri app's localStorage.
    pub kept_store: Option<PathBuf>,
    pub errors: Vec<String>,
}

/// Delete the Tauri app's WebKit folders. The website-data store (localStorage) goes only once
/// core's one-time legacy import ran (`legacy_imported`); a v0.2.5 install that skipped v0.3.0
/// still has data only there.
pub fn sweep_webkit(home: &Path, bundle_id: &str, legacy_imported: bool) -> Sweep {
    let [store, cache] = webkit_leftovers(home, bundle_id);
    let mut sweep = Sweep::default();
    let mut remove = |path: PathBuf| match std::fs::remove_dir_all(&path) {
        Ok(()) => sweep.removed.push(path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => sweep
            .errors
            .push(format!("deleting {}: {e}", path.display())),
    };
    remove(cache);
    if legacy_imported {
        remove(store);
    } else if store.exists() {
        sweep.kept_store = Some(store);
    }
    sweep
}

/// The whole cutover's result. `done` when nothing is left to retry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub login: LoginMove,
    pub sweep: Sweep,
}

impl Outcome {
    pub fn done(&self) -> bool {
        !matches!(self.login, LoginMove::Failed(_))
            && self.sweep.errors.is_empty()
            && self.sweep.kept_store.is_none()
    }
}

/// Run the cutover under `home`. Blocks (files, the login-item daemon): off the UI thread.
pub fn run(home: &Path, bundle_id: &str, legacy_imported: bool, login: &dyn LoginItems) -> Outcome {
    Outcome {
        login: move_login_item(home, login),
        sweep: sweep_webkit(home, bundle_id, legacy_imported),
    }
}

/// This app's login item, through [`crate::login`].
pub struct SystemLoginItems(pub crate::identity::Identity);

impl LoginItems for SystemLoginItems {
    fn enable(&self) -> Result<(), String> {
        crate::login::set_enabled(&self.0, true)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    const ID: &str = "tech.treshnanda.quickboard";

    /// Byte for byte what `auto-launch` 0.5.0's `enable()` writes for the Tauri app.
    const TAURI_AGENT: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \
        \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
        <plist version=\"1.0\">\n  <dict>\n  <key>Label</key>\n  <string>quickboard</string>\n  \
        <key>ProgramArguments</key>\n  <array><string>/Applications/quickboard.app/Contents/MacOS/\
        quickboard</string><string>--hidden</string></array>\n  <key>RunAtLoad</key>\n  <true/>\n  \
        </dict>\n</plist>";

    struct Login {
        ok: bool,
        calls: Cell<u32>,
    }

    impl LoginItems for Login {
        fn enable(&self) -> Result<(), String> {
            self.calls.set(self.calls.get() + 1);
            if self.ok {
                Ok(())
            } else {
                Err("SMAppService said no".into())
            }
        }
    }

    fn login(ok: bool) -> Login {
        Login {
            ok,
            calls: Cell::new(0),
        }
    }

    fn put(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn reads_the_tauri_agent_and_nothing_else() {
        assert!(is_tauri_agent(TAURI_AGENT));
        assert!(!is_tauri_agent(&TAURI_AGENT.replace(
            "<string>quickboard</string>",
            "<string>someone.else</string>"
        )));
        assert!(!is_tauri_agent(
            &TAURI_AGENT.replace("Contents/MacOS/quickboard", "Contents/MacOS/other")
        ));
        assert!(!is_tauri_agent("garbage"));
    }

    #[test]
    fn an_enabled_tauri_login_item_moves_to_rune() {
        let home = tempfile::tempdir().unwrap();
        let agent = tauri_launch_agent(home.path());
        assert!(agent.ends_with("Library/LaunchAgents/quickboard.plist"));
        put(&agent, TAURI_AGENT);
        let l = login(true);
        assert_eq!(move_login_item(home.path(), &l), LoginMove::Moved);
        assert_eq!(l.calls.get(), 1);
        assert!(!agent.exists());
        // Run again (next launch): nothing to do, no second registration.
        assert_eq!(move_login_item(home.path(), &l), LoginMove::NoTauriAgent);
        assert_eq!(l.calls.get(), 1);
    }

    #[test]
    fn no_tauri_login_item_means_rune_stays_off() {
        let home = tempfile::tempdir().unwrap();
        let l = login(true);
        assert_eq!(move_login_item(home.path(), &l), LoginMove::NoTauriAgent);
        assert_eq!(l.calls.get(), 0);
    }

    #[test]
    fn a_failed_registration_keeps_the_tauri_agent() {
        let home = tempfile::tempdir().unwrap();
        let agent = tauri_launch_agent(home.path());
        put(&agent, TAURI_AGENT);
        let outcome = run(home.path(), ID, true, &login(false));
        assert!(matches!(outcome.login, LoginMove::Failed(_)));
        assert!(agent.exists(), "it still launches the app at login");
        assert!(!outcome.done(), "retried next launch");
    }

    #[test]
    fn someone_elses_agent_is_left_alone() {
        let home = tempfile::tempdir().unwrap();
        let agent = tauri_launch_agent(home.path());
        put(
            &agent,
            "<plist><dict><key>Label</key><string>other</string></dict></plist>",
        );
        let l = login(true);
        assert_eq!(move_login_item(home.path(), &l), LoginMove::NotTauris);
        assert_eq!(l.calls.get(), 0);
        assert!(agent.exists());
    }

    #[test]
    fn webkit_leftovers_go_and_everything_else_stays() {
        let home = tempfile::tempdir().unwrap();
        let lib = home.path().join("Library");
        let store = lib
            .join("WebKit")
            .join(ID)
            .join("WebsiteData/LocalStorage/x.sqlite3");
        let cache = lib.join("Caches").join(ID).join("WebKit/NetworkCache/blob");
        let updates = lib
            .join("Caches")
            .join(ID)
            .join("Updates/updater-store.json");
        let data = lib
            .join("Application Support")
            .join(ID)
            .join("quickboard.db");
        let other_app = lib.join("WebKit").join("com.example.other").join("x");
        for p in [&store, &cache, &updates, &data, &other_app] {
            put(p, "x");
        }

        // Before the legacy import: the store holds data only it has. Keep it, retry later.
        let outcome = run(home.path(), ID, false, &login(true));
        assert!(!cache.exists());
        assert!(store.exists());
        assert_eq!(outcome.sweep.kept_store, Some(lib.join("WebKit").join(ID)));
        assert!(!outcome.done());

        let outcome = run(home.path(), ID, true, &login(true));
        assert!(outcome.done(), "{outcome:?}");
        assert_eq!(outcome.sweep.removed, vec![lib.join("WebKit").join(ID)]);
        assert!(!lib.join("WebKit").join(ID).exists());
        for kept in [&updates, &data, &other_app] {
            assert!(kept.exists(), "{} must stay", kept.display());
        }
    }
}
