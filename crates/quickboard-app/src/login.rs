//! "Open at Login" through `rune::login_item`, with this build's options.
//!
//! A login launch passes `--hidden`, as the Tauri app's LaunchAgent did, so the app starts in the
//! menu bar with no window and no Dock icon ([`crate::launch::Launch::hidden`]). macOS can't pass
//! arguments to `SMAppService.mainAppService`, so production registers the LaunchAgent bundled at
//! `Contents/Library/LaunchAgents/<plist>` (`bundle/macos/`, copied in by
//! `scripts/release-rune.sh`), whose `ProgramArguments` carry `--hidden`. Windows and Linux pass
//! the argument directly. Dogfood registers the app itself.
//!
//! Every call blocks (an OS daemon, the registry, a file): run it off the UI thread. Headless runs
//! use Rune's in-memory backend.

use rune::login_item::{LoginItemError, LoginItemOptions, LoginItemStatus};

use crate::identity::Identity;

/// The argument a login launch passes.
pub const HIDDEN_ARG: &str = "--hidden";

/// The login item's options for `identity`.
pub fn options(identity: &Identity) -> LoginItemOptions {
    let mut options = LoginItemOptions::new()
        .app_id(identity.bundle_id)
        .display_name(identity.name);
    if let Some(plist) = identity.login_agent_plist {
        options = options.macos_agent_plist(plist).arg(HIDDEN_ARG);
    }
    options
}

pub fn status(identity: &Identity) -> LoginItemStatus {
    rune::login_item::status_with(&options(identity))
}

pub fn set_enabled(identity: &Identity, on: bool) -> Result<LoginItemStatus, LoginItemError> {
    rune::login_item::set_enabled_with(on, &options(identity))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{DOGFOOD, LOGIN_AGENT_PLIST, PRODUCTION};

    #[test]
    fn production_logs_in_hidden_through_its_bundled_agent() {
        let o = options(&PRODUCTION);
        assert_eq!(o.macos_agent_plist_name(), Some(LOGIN_AGENT_PLIST));
        assert_eq!(o.launch_args(), [HIDDEN_ARG]);
        assert_eq!(o.app_id_override(), Some("tech.treshnanda.quickboard"));
        let d = options(&DOGFOOD);
        assert_eq!(d.macos_agent_plist_name(), None);
        assert!(d.launch_args().is_empty());
    }

    /// The bundled agent plist launches the app's own executable with `--hidden`, under a label
    /// of its own (not the Tauri agent's `quickboard`).
    #[test]
    fn the_bundled_agent_plist_runs_quickboard_hidden() {
        let plist = include_str!("../bundle/macos/tech.treshnanda.quickboard.login.plist");
        assert!(plist.contains("<string>tech.treshnanda.quickboard.login</string>"));
        assert!(plist.contains("<string>Contents/MacOS/quickboard</string>"));
        assert!(plist.contains("<string>--hidden</string>"));
        assert!(plist.contains("<string>tech.treshnanda.quickboard</string>"));
        assert_eq!(
            LOGIN_AGENT_PLIST, "tech.treshnanda.quickboard.login.plist",
            "the file name the release script copies"
        );
    }
}
