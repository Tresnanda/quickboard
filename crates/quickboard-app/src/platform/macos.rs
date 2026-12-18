//! macOS platform pieces: paste-at-cursor (NSWorkspace, NSRunningApplication, CGEvent) and the
//! Touch ID gate (LocalAuthentication through `robius-authentication`, ADR 0001).
//!
//! Not compiled on Linux: a Mac agent must build and check this file (see the M2 report's Mac
//! checklist).

use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation, CGKeyCode};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};
use quickboard_core::platform::{AuthError, Authorizer, PasteError, PasteTarget, Paster};
use robius_authentication::{
    AndroidText, BiometricStrength, Context, PolicyBuilder, Text, WindowsText,
};

use super::PasteHost;

/// The display under the mouse (`CGEventGetLocation` of a fresh event, then
/// `CGGetDisplaysWithPoint`, as Rune's own pointer placement does). Thread-safe.
pub fn pointer_display() -> Option<rune::NativeDisplayId> {
    let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState).ok()?;
    let point = CGEvent::new(source).ok()?.location();
    let (ids, count) = core_graphics::display::CGDisplay::displays_with_point(point, 1).ok()?;
    (count > 0)
        .then(|| ids.first().copied())
        .flatten()
        .map(rune::NativeDisplayId::MacOS)
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

/// Whether Accessibility is granted (`AXIsProcessTrusted`). Thread-safe, never prompts.
pub fn accessibility_trusted() -> bool {
    // SAFETY: a plain C call with no arguments; ApplicationServices is always present on macOS.
    unsafe { AXIsProcessTrusted() }
}

/// `kVK_ANSI_V`: the V key's virtual keycode on an ANSI layout (layout-independent position).
const ANSI_V: CGKeyCode = 0x09;

/// Paste-at-cursor on macOS. A [`PasteTarget`] holds the target app's pid.
///
/// `NSWorkspace.frontmostApplication` and `NSRunningApplication` are safe to read from any
/// thread (their values refresh as the main run loop runs, which the app never blocks), and
/// `CGEventPost` is thread-safe, so [`crate::paste`] drives these from Rune's timer thread.
pub struct MacPaster;

fn pid_of(target: PasteTarget) -> i32 {
    target.0 as i32
}

impl PasteHost for MacPaster {
    fn frontmost(&self) -> Option<PasteTarget> {
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .map(|app| PasteTarget(app.processIdentifier() as u32 as u64))
    }

    fn frontmost_app_name(&self) -> Option<String> {
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .and_then(|app| app.localizedName())
            .map(|name| name.to_string())
    }

    fn activate(&self, target: PasteTarget) {
        if let Some(app) =
            NSRunningApplication::runningApplicationWithProcessIdentifier(pid_of(target))
        {
            let _ = app.activateWithOptions(NSApplicationActivationOptions::ActivateAllWindows);
        }
    }

    /// Posts ⌘V as a key-down and key-up that carry the Command flag themselves, so no Command
    /// key press is ever left latched (the M0b synthetic-chord gotcha). Needs Accessibility
    /// permission; without it macOS drops the events silently and the value stays on the
    /// clipboard.
    fn send_paste_keystroke(&self) -> Result<(), PasteError> {
        let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
            .map_err(|_| PasteError("couldn't create a keyboard event source".into()))?;
        for down in [true, false] {
            let event = CGEvent::new_keyboard_event(source.clone(), ANSI_V, down)
                .map_err(|_| PasteError("couldn't create the ⌘V event".into()))?;
            event.set_flags(CGEventFlags::CGEventFlagCommand);
            event.post(CGEventTapLocation::HID);
        }
        Ok(())
    }
}

impl Paster for MacPaster {
    fn remember_foreground(&self) -> Option<PasteTarget> {
        self.frontmost()
    }

    /// One step, no wait: bring `target` forward if it isn't, then send ⌘V. The app waits for
    /// the target on a timer first ([`crate::paste::paste_when_frontmost`]).
    fn paste_into(&self, target: PasteTarget) -> Result<(), PasteError> {
        if self.frontmost() != Some(target) {
            self.activate(target);
        }
        self.send_paste_keystroke()
    }
}

/// Touch ID (with the device-password fallback) through LocalAuthentication. Blocks while the
/// system prompt is up: core calls it inside gated operations, which the app runs off the UI
/// thread. Needs no keychain entitlement and no signing (ADR 0001).
pub struct TouchId;

impl Authorizer for TouchId {
    fn authorize(&self, reason: &str) -> Result<(), AuthError> {
        let policy = PolicyBuilder::new()
            .biometrics(Some(BiometricStrength::Strong))
            .password(true)
            .build()
            .ok_or_else(|| AuthError("failed to build a valid authentication policy".into()))?;
        // `Text` is cross-platform: every field must be set, macOS shows `apple` as
        // "<app> is trying to <reason>".
        let text = Text {
            android: AndroidText {
                title: reason,
                subtitle: None,
                description: None,
            },
            apple: reason,
            windows: WindowsText::new_truncated("Quickboard", reason),
        };
        Context::new(())
            .blocking_authenticate(text, &policy)
            .map_err(|e| AuthError(format!("biometric auth failed: {e:?}")))
    }
}
