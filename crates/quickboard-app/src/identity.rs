//! Who this build is: bundle id, data folder, keychain service and hotkeys.
//!
//! Two identities, picked at build time by the `production` cargo feature ([`BUILD`]):
//!
//! - **Dogfood** (the default, ADR 0003): runs beside the installed Quickboard without touching
//!   its data, keychain entry or hotkeys. The only code that may read the real `quickboard`
//!   keychain service in a dogfood build is the owner-run `--import-from` command
//!   ([`crate::import`]).
//! - **Production** (`--features production`, the v1.0.0 release): exactly the Tauri app's
//!   identity, so an install updated from v0.2.5 or v0.3.0 keeps its data, its key and its
//!   macOS permissions. Bundle id and product name from `src-tauri/tauri.conf.json`, the data
//!   folder Tauri's `app_data_dir()` gives (`src-tauri/src/lib.rs` opens core there), keychain
//!   service and account from `src-tauri/src/keyring_dek.rs`, hotkeys from `lib.rs`'s shortcut
//!   handler. `docs/m7-cutover.md` records the evidence.

use std::ffi::OsString;
use std::path::PathBuf;

/// One build's identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    /// The name shown in the menu-bar icon's tooltip and window titles.
    pub name: &'static str,
    /// The bundle id (`rune bundle --id`), the single-instance id and the data folder's name.
    pub bundle_id: &'static str,
    /// The credential-store service that holds the DEK.
    pub keychain_service: &'static str,
    /// The credential-store account that holds the DEK (the Tauri app's `keyring_dek::ACCOUNT`).
    pub keychain_account: &'static str,
    /// Global shortcut that toggles the Summon panel.
    pub summon_hotkey: &'static str,
    /// Global shortcut that toggles the Tray.
    pub tray_hotkey: &'static str,
    /// macOS: the LaunchAgent plist, inside the bundle's `Contents/Library/LaunchAgents/`, that
    /// "Open at Login" registers through `SMAppService`, so a login launch passes `--hidden`
    /// like the Tauri app's agent did. `None`: register the app itself (no arguments).
    pub login_agent_plist: Option<&'static str>,
    /// This build replaces the Tauri app: on first launch it moves the Tauri login item and
    /// sweeps Tauri's WebKit leftovers ([`crate::cutover`]).
    pub replaces_tauri: bool,
}

/// The dogfood build: its own bundle id, data folder and keychain service, and ⌃⌥Space /
/// ⌃⌥⇧Space so it never fights the installed app's ⌥Space / ⌥⇧Space.
pub const DOGFOOD: Identity = Identity {
    name: "Quickboard Dogfood",
    bundle_id: "tech.treshnanda.quickboard.dogfood",
    keychain_service: "quickboard-dogfood",
    keychain_account: "dek",
    summon_hotkey: "ctrl+alt+space",
    tray_hotkey: "ctrl+alt+shift+space",
    login_agent_plist: None,
    replaces_tauri: false,
};

/// The production build: the Tauri app's identity, unchanged.
pub const PRODUCTION: Identity = Identity {
    // `productName` in tauri.conf.json (lower case, as the Tauri app shows it).
    name: "quickboard",
    bundle_id: "tech.treshnanda.quickboard",
    keychain_service: "quickboard",
    keychain_account: "dek",
    summon_hotkey: "alt+space",
    tray_hotkey: "alt+shift+space",
    login_agent_plist: Some(LOGIN_AGENT_PLIST),
    replaces_tauri: true,
};

/// The production bundle's login LaunchAgent (`bundle/macos/` holds the file; the release
/// script copies it into `Contents/Library/LaunchAgents/`).
pub const LOGIN_AGENT_PLIST: &str = "tech.treshnanda.quickboard.login.plist";

/// The identity this binary was built as: [`PRODUCTION`] with the `production` feature, else
/// [`DOGFOOD`].
#[cfg(feature = "production")]
pub const BUILD: Identity = PRODUCTION;
/// The identity this binary was built as: [`PRODUCTION`] with the `production` feature, else
/// [`DOGFOOD`].
#[cfg(not(feature = "production"))]
pub const BUILD: Identity = DOGFOOD;

impl Identity {
    /// The Summon hotkey as key caps, in macOS order (`["⌃", "⌥", "Space"]` in dogfood).
    pub fn summon_keys(&self) -> Vec<String> {
        key_caps(self.summon_hotkey)
    }

    /// The Tray hotkey as key caps (`["⌥", "⇧", "Space"]` in production).
    pub fn tray_keys(&self) -> Vec<String> {
        key_caps(self.tray_hotkey)
    }

    /// The Summon hotkey as copy names it: "⌥Space", "⌃⌥Space" in dogfood.
    pub fn summon_label(&self) -> String {
        self.summon_keys().concat()
    }

    /// The Tray hotkey as copy names it: "⌥⇧Space", "⌃⌥⇧Space" in dogfood.
    pub fn tray_label(&self) -> String {
        self.tray_keys().concat()
    }

    /// This build's data folder: `<app data>/<bundle id>`, the folder Tauri's `app_data_dir()`
    /// resolves to and the one the Tauri app opens core in (`Paths { data_dir:
    /// app_data_dir(), .. }`, `quickboard.db` and `blobs/` directly inside).
    pub fn data_dir(&self) -> Option<PathBuf> {
        app_data_root().map(|root| root.join(self.bundle_id))
    }
}

/// A shortcut spec (`"ctrl+alt+shift+space"`) as key caps: modifiers in the order macOS menus
/// draw them (⌃ ⌥ ⇧ ⌘), then the key. Every place that names a hotkey reads it from here, so
/// the dogfood build never says ⌥Space.
pub fn key_caps(spec: &str) -> Vec<String> {
    const MODS: [(&str, &str); 4] = [
        ("ctrl", "\u{2303}"),
        ("alt", "\u{2325}"),
        ("shift", "\u{21e7}"),
        ("cmd", "\u{2318}"),
    ];
    let parts: Vec<String> = spec.split('+').map(|p| p.trim().to_lowercase()).collect();
    let alias = |p: &str| match p {
        "control" => "ctrl".to_owned(),
        "option" | "opt" => "alt".to_owned(),
        "super" | "command" | "meta" | "logo" => "cmd".to_owned(),
        other => other.to_owned(),
    };
    let parts: Vec<String> = parts.iter().map(|p| alias(p)).collect();
    let mut caps: Vec<String> = MODS
        .iter()
        .filter(|(name, _)| parts.iter().any(|p| p == name))
        .map(|(_, glyph)| (*glyph).to_owned())
        .collect();
    let key = parts
        .iter()
        .find(|p| !MODS.iter().any(|(name, _)| name == p));
    caps.push(match key.map(String::as_str) {
        Some("space") | None => "Space".to_owned(),
        Some("tab") => "\u{21e5}".to_owned(),
        Some("enter" | "return") => "\u{21a9}".to_owned(),
        Some(k) => k.to_uppercase(),
    });
    caps
}

/// The OS families whose data folders differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Macos,
    Windows,
    /// Linux and the other Unixes (XDG).
    Xdg,
}

impl Os {
    pub const fn current() -> Os {
        if cfg!(target_os = "macos") {
            Os::Macos
        } else if cfg!(windows) {
            Os::Windows
        } else {
            Os::Xdg
        }
    }
}

/// The per-user application-data folder, the one `dirs::data_dir()` (and so Tauri's
/// `app_data_dir()`) uses: `~/Library/Application Support` on macOS, `%APPDATA%` (roaming) on
/// Windows, `$XDG_DATA_HOME` or `~/.local/share` elsewhere.
pub fn app_data_root() -> Option<PathBuf> {
    app_data_root_for(Os::current(), &|k| std::env::var_os(k))
}

/// [`app_data_root`] for `os`, reading the environment through `env` (tests).
pub fn app_data_root_for(os: Os, env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let var = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    match os {
        Os::Macos => var("HOME").map(|h| h.join("Library").join("Application Support")),
        Os::Windows => {
            var("APPDATA").or_else(|| var("USERPROFILE").map(|h| h.join("AppData").join("Roaming")))
        }
        Os::Xdg => var("XDG_DATA_HOME")
            .filter(|d| d.is_absolute())
            .or_else(|| var("HOME").map(|h| h.join(".local").join("share"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |k| {
            pairs
                .iter()
                .find(|(key, _)| *key == k)
                .map(|(_, v)| OsString::from(v))
        }
    }

    #[test]
    fn dogfood_never_uses_the_real_identity() {
        assert_ne!(DOGFOOD.keychain_service, PRODUCTION.keychain_service);
        assert_ne!(DOGFOOD.bundle_id, PRODUCTION.bundle_id);
        assert_ne!(DOGFOOD.summon_hotkey, PRODUCTION.summon_hotkey);
        assert_ne!(DOGFOOD.tray_hotkey, PRODUCTION.tray_hotkey);
        assert!(!DOGFOOD.replaces_tauri && DOGFOOD.login_agent_plist.is_none());
        let dir = DOGFOOD.data_dir().expect("HOME is set in tests");
        assert!(dir.ends_with("tech.treshnanda.quickboard.dogfood"));
    }

    /// The Tauri app's identity, as `src-tauri/` defines it (checked by hand against
    /// tauri.conf.json, lib.rs and keyring_dek.rs; `docs/m7-cutover.md` lists the evidence).
    #[test]
    fn production_is_the_tauri_apps_identity() {
        assert_eq!(PRODUCTION.bundle_id, "tech.treshnanda.quickboard");
        assert_eq!(PRODUCTION.name, "quickboard");
        assert_eq!(
            (PRODUCTION.keychain_service, PRODUCTION.keychain_account),
            ("quickboard", "dek")
        );
        assert_eq!(
            (PRODUCTION.summon_hotkey, PRODUCTION.tray_hotkey),
            ("alt+space", "alt+shift+space")
        );
        assert_eq!(
            (PRODUCTION.replaces_tauri, PRODUCTION.login_agent_plist),
            (true, Some(LOGIN_AGENT_PLIST))
        );
        let mac = app_data_root_for(Os::Macos, &env(&[("HOME", "/Users/me")])).unwrap();
        assert_eq!(
            mac.join(PRODUCTION.bundle_id),
            PathBuf::from("/Users/me/Library/Application Support/tech.treshnanda.quickboard")
        );
    }

    #[test]
    fn the_build_identity_follows_the_feature() {
        let want = if cfg!(feature = "production") {
            PRODUCTION
        } else {
            DOGFOOD
        };
        assert_eq!(BUILD, want);
    }

    #[test]
    fn hotkeys_read_as_key_caps_in_mac_order() {
        assert_eq!(DOGFOOD.summon_keys(), ["\u{2303}", "\u{2325}", "Space"]);
        assert_eq!(DOGFOOD.summon_label(), "\u{2303}\u{2325}Space");
        assert_eq!(DOGFOOD.tray_label(), "\u{2303}\u{2325}\u{21e7}Space");
        assert_eq!(PRODUCTION.summon_label(), "\u{2325}Space");
        assert_eq!(PRODUCTION.tray_keys(), ["\u{2325}", "\u{21e7}", "Space"]);
        // Order and aliases don't change the caps.
        assert_eq!(key_caps("shift+cmd+K"), ["\u{21e7}", "\u{2318}", "K"]);
        assert_eq!(key_caps("option+control+space"), key_caps("ctrl+alt+space"));
    }

    #[test]
    fn data_roots_per_os() {
        let home = [("HOME", "/home/me")];
        assert_eq!(
            app_data_root_for(Os::Xdg, &env(&home)).unwrap(),
            PathBuf::from("/home/me/.local/share")
        );
        let xdg = [("HOME", "/home/me"), ("XDG_DATA_HOME", "/data/me")];
        assert_eq!(
            app_data_root_for(Os::Xdg, &env(&xdg)).unwrap(),
            PathBuf::from("/data/me")
        );
        // The XDG spec ignores a relative XDG_DATA_HOME.
        let relative = [("HOME", "/home/me"), ("XDG_DATA_HOME", "rel")];
        assert_eq!(
            app_data_root_for(Os::Xdg, &env(&relative)).unwrap(),
            PathBuf::from("/home/me/.local/share")
        );
        let win = [("APPDATA", r"C:\Users\me\AppData\Roaming")];
        assert_eq!(
            app_data_root_for(Os::Windows, &env(&win)).unwrap(),
            PathBuf::from(r"C:\Users\me\AppData\Roaming")
        );
        let profile = [("USERPROFILE", r"C:\Users\me")];
        assert_eq!(
            app_data_root_for(Os::Windows, &env(&profile)).unwrap(),
            PathBuf::from(r"C:\Users\me")
                .join("AppData")
                .join("Roaming")
        );
        assert_eq!(app_data_root_for(Os::Macos, &env(&[])), None);
        assert_eq!(app_data_root_for(Os::Windows, &env(&home)), None);
    }
}
