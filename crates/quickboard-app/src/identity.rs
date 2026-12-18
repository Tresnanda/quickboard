//! Who this build is: bundle id, data folder, keychain service and hotkeys.
//!
//! The default (and for now only) build of this crate is the **dogfood** app (ADR 0003): it runs
//! beside the installed Quickboard without touching its data, keychain entry or hotkeys. The only
//! code that may read the real `quickboard` keychain service is the owner-run `--import-from`
//! dev command ([`crate::import`]). M7 adds the production identity when the Rune app ships.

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
};

impl Identity {
    /// This build's data folder: `<app data>/<bundle id>`, the layout Tauri's `app_data_dir`
    /// uses (`~/Library/Application Support/<id>` on macOS).
    pub fn data_dir(&self) -> Option<PathBuf> {
        app_data_root().map(|root| root.join(self.bundle_id))
    }
}

/// The per-user application-data folder: `~/Library/Application Support` on macOS,
/// `$XDG_DATA_HOME` (or `~/.local/share`) elsewhere.
pub fn app_data_root() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from);
    if cfg!(target_os = "macos") {
        return home.map(|h| h.join("Library").join("Application Support"));
    }
    std::env::var_os("XDG_DATA_HOME")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.map(|h| h.join(".local").join("share")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dogfood_never_uses_the_real_identity() {
        assert_ne!(DOGFOOD.keychain_service, "quickboard");
        assert_ne!(DOGFOOD.bundle_id, "tech.treshnanda.quickboard");
        assert_ne!(DOGFOOD.summon_hotkey, "alt+space");
        assert_ne!(DOGFOOD.tray_hotkey, "alt+shift+space");
        let dir = DOGFOOD.data_dir().expect("HOME is set in tests");
        assert!(dir.ends_with("tech.treshnanda.quickboard.dogfood"));
    }
}
