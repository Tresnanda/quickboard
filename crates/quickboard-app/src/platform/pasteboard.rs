//! The system clipboard through Rune's clipboard API, on every platform.
//!
//! Rune's shared clipboard worker does the OS I/O, so these calls are safe from any thread; they
//! block on the worker, so core calls them off the UI thread. `rune::clipboard::revision()` reads
//! the OS change counter without reading contents: `NSPasteboard.changeCount` on macOS,
//! `GetClipboardSequenceNumber` on Windows, Rune's selection watcher on Linux.

use quickboard_core::platform::{Capture, ChangeCount, Pasteboard, PasteboardError};
use rune::clipboard::{self, ClipboardOffer};

/// Plain-text MIME types tried in order on read.
const TEXT_TYPES: [&str; 2] = ["text/plain;charset=utf-8", "text/plain"];
const PNG: &str = "image/png";

/// The OS clipboard.
pub struct RunePasteboard;

impl RunePasteboard {
    fn write(&self, offer: ClipboardOffer) -> Result<ChangeCount, PasteboardError> {
        clipboard::clipboard_write_formats(offer).map_err(|e| PasteboardError(e.to_string()))?;
        Ok(self.change_count())
    }
}

impl Pasteboard for RunePasteboard {
    fn write_text(&self, text: &str) -> Result<ChangeCount, PasteboardError> {
        self.write(ClipboardOffer::new().text(text))
    }

    fn write_image(&self, bytes: &[u8]) -> Result<ChangeCount, PasteboardError> {
        self.write(ClipboardOffer::new().mime(PNG, bytes.to_vec()))
    }

    /// `0` where the platform has no change counter (core then sees every poll as the same
    /// pasteboard and records nothing, which is the safe failure).
    fn change_count(&self) -> ChangeCount {
        clipboard::revision().unwrap_or(0)
    }

    fn offered_types(&self) -> Vec<String> {
        clipboard::clipboard_available_formats()
    }

    fn read(&self) -> Option<Capture> {
        for mime in TEXT_TYPES {
            if let Some(text) = clipboard::clipboard_read_format(mime)
                .and_then(|b| String::from_utf8(b).ok())
                .filter(|t| !t.trim().is_empty())
            {
                return Some(Capture::Text(text));
            }
        }
        clipboard::clipboard_read_format(PNG)
            .filter(|png| !png.is_empty())
            .map(Capture::ImagePng)
    }
}
