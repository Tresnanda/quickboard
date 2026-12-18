//! The app's icons: Hugeicons Free (MIT, Stroke Rounded), embedded as SVG.
//!
//! Each [`Icon`] is named after the lucide icon it replaces; the choices and
//! notes are in `docs/design/icon-map.md`, the review sheet is
//! `docs/design/icon-map.png`. The SVGs are the package's own paths:
//! `viewBox="0 0 24 24"`, `stroke-width="1.5"`, `stroke="currentColor"` (the
//! app substitutes the colour). Regenerate with `tools/gen-icons.sh`.

mod generated;

use generated::TABLE;
pub use generated::{Icon, HUGEICONS_VERSION};

impl Icon {
    /// Every icon, in the map's order.
    pub fn all() -> impl Iterator<Item = Icon> {
        TABLE.iter().map(|row| row.0)
    }

    fn row(self) -> &'static (Icon, &'static str, &'static str, bool, &'static str) {
        TABLE
            .iter()
            .find(|row| row.0 == self)
            .expect("every Icon has a table row")
    }

    /// The SVG document.
    pub fn svg(self) -> &'static str {
        self.row().4
    }

    /// The lucide name it replaces (`"Trash2"`).
    pub fn lucide(self) -> &'static str {
        self.row().1
    }

    /// The Hugeicons export name (`"Delete02Icon"`).
    pub fn hugeicon(self) -> &'static str {
        self.row().2
    }

    /// No Hugeicons Free glyph has the lucide shape; this is the nearest.
    pub fn weak_match(self) -> bool {
        self.row().3
    }

    /// The icon replacing a lucide component name.
    pub fn from_lucide(name: &str) -> Option<Icon> {
        TABLE.iter().find(|row| row.1 == name).map(|row| row.0)
    }

    /// The SVG with `currentColor` replaced by `color` (for example `"#1f2024"`).
    pub fn svg_colored(self, color: &str) -> String {
        self.svg().replace("currentColor", color)
    }
}

/// The item icon picker's choices, by stored name (`src/lib/icons.ts`).
pub const PICKER: [(&str, Icon); 24] = [
    ("note", Icon::StickyNote),
    ("lock", Icon::Lock),
    ("key", Icon::KeyRound),
    ("wifi", Icon::Wifi),
    ("link", Icon::Link),
    ("code", Icon::Code),
    ("file", Icon::FileText),
    ("image", Icon::Image),
    ("card", Icon::CreditCard),
    ("mail", Icon::Mail),
    ("globe", Icon::Globe),
    ("hash", Icon::Hash),
    ("star", Icon::Star),
    ("folder", Icon::Folder),
    ("terminal", Icon::Terminal),
    ("shield", Icon::Shield),
    ("bookmark", Icon::Bookmark),
    ("phone", Icon::Phone),
    ("calendar", Icon::Calendar),
    ("briefcase", Icon::Briefcase),
    ("heart", Icon::Heart),
    ("user", Icon::User),
    ("pin", Icon::MapPin),
    ("database", Icon::Database),
];

/// The icon for a stored picker name; an undressed item falls back to its
/// content type's default (`lock` when confidential).
pub fn picker_icon(name: &str) -> Option<Icon> {
    PICKER.iter().find(|(n, _)| *n == name).map(|(_, i)| *i)
}
