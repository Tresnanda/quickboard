//! The recovery screen (M6, M1d's `RecoveryScreen.tsx`): shown instead of everything when the
//! keychain lost Quickboard's key but this Mac has data (`OpenError::Recovery`). The only way
//! forward is the recovery key.
//!
//! The field is forgiving (any case, spaces or dashes; formatted into groups of four as you
//! type), core flags a typo as soon as the last symbol is in (`recovery::check_code`), and core
//! restores the key (`Core::restore_from_recovery_key`, Argon2id, off the UI thread). Then the
//! app opens core again and lands on the board.

pub mod view;

use quickboard_core::recovery::{check_code, CODE_LEN};
use quickboard_core::Core;
use quickboard_theme::onboarding::recovery as r;
use rune::{TextEdit, Tx};

use crate::state::{AppState, Boot};

/// Messages, word for word from M1d.
pub mod copy {
    pub const HINT: &str = "28 letters and numbers. Dashes and capitals don't matter.";
    pub const UNLOCKED: &str = "Unlocked. Restarting Quickboard…";
    pub const RETRY: &str = "That didn't work. Try again.";
    pub const UNAVAILABLE: &str = "This data can't be restored from here.";
}

/// Where an unlock stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Working,
    Done,
}

/// The screen's state.
pub struct RecoveryUi {
    pub code: TextEdit,
    pub phase: Phase,
    /// Core's answer to the last unlock ("That recovery key doesn't unlock…").
    pub error: Option<String>,
    /// Bumped per wrong code, so the field shakes again.
    pub shake: u64,
    /// When to open core again after "Unlocked", on the poll clock.
    restart_at: Option<f64>,
}

impl Default for RecoveryUi {
    fn default() -> Self {
        let mut code = TextEdit::new("");
        code.focused = true;
        RecoveryUi {
            code,
            phase: Phase::Idle,
            error: None,
            shake: 0,
            restart_at: None,
        }
    }
}

/// A code's symbols as typed: letters and digits only, upper case, at most 28
/// (`recoveryCodeSymbols`).
pub fn code_symbols(input: &str) -> String {
    input
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .take(CODE_LEN)
        .collect()
}

/// `abcd efgh-ij` → `ABCD-EFGH-IJ` (`formatRecoveryCode`).
pub fn format_code(input: &str) -> String {
    let s = code_symbols(input);
    let groups: Vec<String> = s
        .as_bytes()
        .chunks(4)
        .map(|g| String::from_utf8_lossy(g).into_owned())
        .collect();
    groups.join("-")
}

impl RecoveryUi {
    /// All 28 symbols are in.
    pub fn complete(&self) -> bool {
        code_symbols(&self.code.text).len() == CODE_LEN
    }

    /// The instant typo check: complete, and core says the check symbols don't match.
    pub fn typo(&self) -> Option<String> {
        if !self.complete() {
            return None;
        }
        check_code(&self.code.text).err().map(|e| e.to_string())
    }
}

impl AppState {
    /// The field changed: keep it formatted, and clear the last error.
    pub fn recovery_typed(&mut self) {
        let ui = &mut self.recovery;
        let formatted = format_code(&ui.code.text);
        if formatted != ui.code.text {
            ui.code.replace_text(formatted.clone());
            ui.code.set_caret(formatted.len());
        }
        ui.error = None;
    }

    /// Unlock (the button or Return): restore the key from the code, off the UI thread.
    pub fn recovery_unlock(&mut self) {
        let ui = &self.recovery;
        if !ui.complete() || ui.typo().is_some() || ui.phase != Phase::Idle {
            return;
        }
        let Some((paths, keys)) = self.launch.recovery_target() else {
            self.recovery.error = Some(copy::UNAVAILABLE.into());
            return;
        };
        self.recovery.phase = Phase::Working;
        self.recovery.error = None;
        let code = zeroize::Zeroizing::new(self.recovery.code.text.clone());
        let handle = self.handle.clone();
        let reduced = self.board.settings.reduce_motion;
        let spawned = rune::task::spawn("quickboard-recovery-restore", move || {
            let restored = Core::restore_from_recovery_key(&paths, &*keys, &code);
            handle.update(move |s, tx| match restored {
                Ok(()) => {
                    s.recovery.phase = Phase::Done;
                    let after = if reduced {
                        r::RESTART_AFTER_REDUCED
                    } else {
                        r::RESTART_AFTER
                    };
                    let due = tx.clock() + after;
                    s.recovery.restart_at = Some(due);
                    tx.wake_at(due);
                }
                Err(e) => {
                    s.recovery.phase = Phase::Idle;
                    let msg = e.to_string();
                    s.recovery.error = Some(if msg.is_empty() {
                        copy::RETRY.into()
                    } else {
                        msg
                    });
                    s.recovery.shake += 1;
                    tx.focus(view::FIELD_KEY, false);
                }
            });
        });
        if spawned.is_err() {
            self.recovery.phase = Phase::Idle;
            self.recovery.error = Some(copy::RETRY.into());
        }
    }

    /// The recovery screen's timer: after "Unlocked", open core again onto the board.
    pub fn recovery_poll(&mut self, now: f64, _tx: &mut Tx) -> bool {
        let Some(due) = self.recovery.restart_at else {
            return false;
        };
        if now < due {
            return false;
        }
        self.recovery = RecoveryUi::default();
        self.boot = Boot::Opening;
        crate::core_link::start(self.handle.clone(), std::sync::Arc::clone(&self.launch));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_is_forgiving() {
        assert_eq!(format_code("abcd efgh-ij"), "ABCD-EFGH-IJ");
        assert_eq!(format_code("  a-b c "), "ABC");
        let long = "x".repeat(40);
        assert_eq!(code_symbols(&long).len(), CODE_LEN);
        assert_eq!(format_code(&long).len(), CODE_LEN + 6);
        assert_eq!(format_code(""), "");
    }
}
