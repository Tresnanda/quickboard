//! The four platform seams (ADR 0004).
//!
//! Core never talks to an OS API. Each app implements these traits for its
//! platform (macOS keychain, NSPasteboard, CGEvent, Touch ID, …) and hands them
//! to [`crate::Core`]; tests use in-memory fakes. Keep the traits small: a new
//! platform should mean implementing four traits, not rewriting the app.

use std::fmt;

use crate::crypto::DataKey;

// ---------------------------------------------------------------------------
// Key provider
// ---------------------------------------------------------------------------

/// Persists the single 32-byte data-encryption key (DEK) in the OS credential
/// store: the keychain on macOS, Credential Manager on Windows, Secret Service
/// on Linux.
///
/// Implementations only move bytes; the policy of when a new key may be minted
/// lives in [`crate::keys::load_or_create`].
pub trait KeyProvider {
    /// Read the stored DEK.
    ///
    /// - `Ok(Some(key))`: a valid 32-byte key is stored.
    /// - `Ok(None)`: the backend positively reports that **no entry exists**.
    ///   This is the only answer that lets core mint a new key.
    /// - `Err(_)`: anything else (locked store, denied prompt, transient
    ///   failure, malformed value). Core aborts rather than re-key, because an
    ///   existing key may just be unreadable right now.
    fn load(&self) -> Result<Option<DataKey>, KeyError>;

    /// Persist `key`, replacing any stored value.
    fn store(&self, key: &DataKey) -> Result<(), KeyError>;
}

/// A key-provider failure other than "no entry". Messages never contain key
/// material.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    /// The credential store could not be read or written.
    Unavailable(String),
    /// A value is stored but is not a valid 32-byte key.
    Malformed(String),
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyError::Unavailable(m) | KeyError::Malformed(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for KeyError {}

// ---------------------------------------------------------------------------
// Authorizer
// ---------------------------------------------------------------------------

/// User-presence check that gates Confidential items: Touch ID (ADR 0001),
/// Windows Hello, or polkit.
///
/// Core calls it inside its own operations before any confidential byte is
/// decrypted; the UI never decides. `authorize` may block while the system
/// prompt is up, so call core's gated operations off the UI thread.
pub trait Authorizer {
    /// Ask the user to confirm their presence. `reason` is shown in the prompt.
    /// `Ok(())` only when the user authenticated.
    fn authorize(&self, reason: &str) -> Result<(), AuthError>;
}

/// Why authorization did not succeed (cancelled, failed, unavailable). The
/// message reaches the UI verbatim, which tells a deliberate cancel apart by
/// its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthError(pub String);

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AuthError {}

// ---------------------------------------------------------------------------
// Pasteboard
// ---------------------------------------------------------------------------

/// The pasteboard's change number (NSPasteboard `changeCount`, Win32
/// `GetClipboardSequenceNumber`, …). Core uses it to skip its own writes when
/// recording clipboard history, without remembering the values it wrote.
pub type ChangeCount = u64;

/// One capture read off the pasteboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Capture {
    Text(String),
    /// Image data, transcoded to PNG by the platform.
    ImagePng(Vec<u8>),
}

/// The system clipboard. Core drives it: [`crate::Core::poll_clipboard`]
/// watches (compare [`Pasteboard::change_count`] with the last seen value,
/// check [`Pasteboard::offered_types`] for concealed types, then
/// [`Pasteboard::read`]), and every write Quickboard makes goes through
/// `Core::write_*_to_pasteboard`, which remembers the returned change number
/// so the watcher skips it.
pub trait Pasteboard {
    /// Replace the contents with `text`; returns the change number the
    /// pasteboard has once the write is complete.
    fn write_text(&self, text: &str) -> Result<ChangeCount, PasteboardError>;
    /// Replace the contents with an encoded image; returns the change number.
    fn write_image(&self, bytes: &[u8]) -> Result<ChangeCount, PasteboardError>;
    /// The current change number.
    fn change_count(&self) -> ChangeCount;
    /// The type identifiers currently offered (used to spot password-manager
    /// copies, see [`crate::clipboard::is_concealed_type`]).
    fn offered_types(&self) -> Vec<String>;
    /// The current contents as text (preferred) or a PNG image, if any.
    fn read(&self) -> Option<Capture>;
}

/// A pasteboard write failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasteboardError(pub String);

impl fmt::Display for PasteboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PasteboardError {}

// ---------------------------------------------------------------------------
// Paster
// ---------------------------------------------------------------------------

/// An opaque handle to the app that should receive a paste (a pid on macOS,
/// an HWND on Windows, …). Only the platform that produced it interprets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PasteTarget(pub u64);

/// Paste-at-cursor: remember the foreground app before Quickboard shows a
/// panel, then bring it back and send the paste keystroke. Not yet routed
/// through core (M1a only defines it).
///
/// Implementations must never sleep on the UI thread while waiting for the
/// target to become frontmost.
pub trait Paster {
    /// The app currently in the foreground, if it can be determined.
    fn remember_foreground(&self) -> Option<PasteTarget>;
    /// Re-activate `target` and paste the current pasteboard contents into it.
    fn paste_into(&self, target: PasteTarget) -> Result<(), PasteError>;
}

/// Paste-at-cursor failed (no permission, target gone, synthesis failed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasteError(pub String);

impl fmt::Display for PasteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PasteError {}
