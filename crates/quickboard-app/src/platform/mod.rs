//! The platform pieces core's traits need (ADR 0004), bundled for the app.
//!
//! - **Pasteboard:** [`RunePasteboard`] on every platform: Rune's clipboard API for writes, reads
//!   and offered types, and Rune's clipboard revision as the change count (on macOS that is
//!   `NSPasteboard.changeCount`).
//! - **Paster** ([`PasteHost`]) and **Authorizer:** macOS implementations in [`macos`]
//!   (`NSWorkspace` + CGEvent ⌘V, Touch ID); elsewhere stubs that report "unsupported" until
//!   v1.1+.
//! - **Key provider:** [`crate::keys`].

use std::sync::Arc;

use quickboard_core::platform::{Authorizer, PasteError, PasteTarget, Pasteboard, Paster};

mod pasteboard;
pub use pasteboard::RunePasteboard;

#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(not(target_os = "macos"))]
pub mod stub;

/// The foreground-app side of paste-at-cursor, split into steps so the app can wait for the
/// target app on a timer ([`crate::paste`]) instead of sleeping.
///
/// Every method returns at once; none of them waits.
pub trait PasteHost: Paster + Send + Sync {
    /// The app in the foreground now.
    fn frontmost(&self) -> Option<PasteTarget>;
    /// Ask `target` to come to the foreground (no wait).
    fn activate(&self, target: PasteTarget);
    /// Send the paste keystroke (⌘V) to whatever is in the foreground.
    fn send_paste_keystroke(&self) -> Result<(), PasteError>;
    /// The foreground app's name, for a clip's source (the Tray's Clipboard view). Read from
    /// the clipboard watcher's timer thread.
    fn frontmost_app_name(&self) -> Option<String> {
        None
    }
}

/// The display under the pointer, where the platform can tell (macOS); `None` elsewhere, and
/// Summon opens on the display Rune finds under the pointer, sized by the primary display.
pub fn pointer_display() -> Option<rune::NativeDisplayId> {
    #[cfg(target_os = "macos")]
    {
        macos::pointer_display()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// Whether this app may post keystrokes (paste at cursor): `AXIsProcessTrusted` on macOS; true
/// elsewhere, where there's no such gate to show a banner for.
pub fn accessibility_trusted() -> bool {
    #[cfg(target_os = "macos")]
    {
        macos::accessibility_trusted()
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

/// Open System Settings at Privacy › Accessibility (macOS; nothing elsewhere).
pub fn open_accessibility_settings() {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
            .spawn();
    }
}

/// The platform pieces one running app uses.
#[derive(Clone)]
pub struct Platform {
    pub pasteboard: Arc<dyn Pasteboard + Send + Sync>,
    pub paste: Arc<dyn PasteHost>,
    pub authorizer: Arc<dyn Authorizer + Send + Sync>,
}

impl Platform {
    /// This OS's real implementations.
    pub fn native() -> Self {
        #[cfg(target_os = "macos")]
        {
            Self {
                pasteboard: Arc::new(RunePasteboard),
                paste: Arc::new(macos::MacPaster),
                authorizer: Arc::new(macos::TouchId),
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            Self {
                pasteboard: Arc::new(RunePasteboard),
                paste: Arc::new(stub::UnsupportedPaster),
                authorizer: Arc::new(stub::UnsupportedAuthorizer),
            }
        }
    }
}
