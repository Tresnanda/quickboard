//! Placeholders for platforms whose paste-at-cursor and user-presence gate come later (Windows
//! v1.1, Linux v1.2+). They report "unsupported" so Confidential items stay locked and a pick
//! leaves the value on the clipboard.

use quickboard_core::platform::{AuthError, Authorizer, PasteError, PasteTarget, Paster};

use super::PasteHost;

const UNSUPPORTED_PASTE: &str = "paste at cursor isn't supported on this platform yet";

/// No foreground tracking or synthetic paste.
pub struct UnsupportedPaster;

impl Paster for UnsupportedPaster {
    fn remember_foreground(&self) -> Option<PasteTarget> {
        None
    }

    fn paste_into(&self, _target: PasteTarget) -> Result<(), PasteError> {
        Err(PasteError(UNSUPPORTED_PASTE.into()))
    }
}

impl PasteHost for UnsupportedPaster {
    fn frontmost(&self) -> Option<PasteTarget> {
        None
    }

    fn activate(&self, _target: PasteTarget) {}

    fn send_paste_keystroke(&self) -> Result<(), PasteError> {
        Err(PasteError(UNSUPPORTED_PASTE.into()))
    }
}

/// Denies every request: Confidential items can't be revealed here yet.
pub struct UnsupportedAuthorizer;

impl Authorizer for UnsupportedAuthorizer {
    fn authorize(&self, _reason: &str) -> Result<(), AuthError> {
        Err(AuthError(
            "unlocking confidential items isn't supported on this platform yet".into(),
        ))
    }
}
