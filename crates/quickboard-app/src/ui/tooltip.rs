//! Hover hints. v0.2.5 had no custom tooltips: its hints were native `title` attributes
//! (`reference/m0/screens.md`), so a tooltip here is Rune's own help bubble, which also names the
//! element for assistive tech when it has no label.
//!
//! ```ignore
//! tooltip(tray_button, "Show tray (⌥⇧Space)")
//! ```

use rune::El;

/// `e` with a hover hint.
pub fn tooltip(e: El, hint: &str) -> El {
    e.help(hint.to_owned())
}
