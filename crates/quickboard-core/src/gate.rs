//! The Confidential egress gate (CONTEXT.md invariant 1).
//!
//! Every operation that releases an item's bytes (reveal, copy, drag, paste,
//! cover) routes through [`gate_confidential`] before it reads the body.

use crate::platform::Authorizer;

/// The reason shown in the system prompt (macOS renders it as
/// "quickboard is trying to <reason>").
pub const UNLOCK_REASON: &str = "Unlock your confidential items";

/// The reason shown before a Confidential item is edited or made ordinary.
pub const EDIT_REASON: &str = "Change a confidential item";

/// The reason shown before a recovery key is made and shown.
pub const RECOVERY_REASON: &str = "Show your recovery key";

/// Release the value only after `auth` succeeds. A non-confidential item never
/// prompts. The error string is the authorizer's message, unchanged, because
/// the UI tells a deliberate cancel apart by its text.
pub fn gate_confidential(confidential: bool, auth: &dyn Authorizer) -> Result<(), String> {
    if confidential {
        auth.authorize(UNLOCK_REASON).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fakes::FakeAuth;

    /// A non-confidential item must NEVER trigger the authorizer (no prompt on
    /// the board).
    #[test]
    fn gate_skips_authorizer_when_not_confidential() {
        let auth = FakeAuth::deny("must not be asked");
        assert_eq!(gate_confidential(false, &auth), Ok(()));
        assert_eq!(auth.calls(), 0);
    }

    /// A confidential item proceeds only when the authorizer succeeds.
    #[test]
    fn gate_proceeds_on_successful_auth() {
        let auth = FakeAuth::allow();
        assert_eq!(gate_confidential(true, &auth), Ok(()));
        assert_eq!(auth.calls(), 1);
    }

    /// A confidential item is REFUSED when the authorizer fails (cancel / no
    /// biometrics): the error propagates verbatim.
    #[test]
    fn gate_refuses_on_failed_auth() {
        let auth = FakeAuth::deny("cancelled");
        assert_eq!(gate_confidential(true, &auth), Err("cancelled".to_string()));
    }
}
