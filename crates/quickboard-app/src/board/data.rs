//! What the board shows, derived from core's snapshot ([`crate::state::Board`]) and the board's
//! own scope ([`super::BoardUi`]): the scoped Items, folders with counts, the visible rows in
//! "most recent" order, content types, icons and tints, and the small formatting helpers
//! (`Home.tsx`, `content-type.ts`, `icons.ts`, `tints.ts`, `ItemCard.relativeTime`).

use quickboard_core::appearance::{AppearanceEntry, OwnerKind};
use quickboard_core::{CoverStyle, Item, Kind};
use quickboard_theme::tint::{category_tint, TintName};
use quickboard_theme::{icons, Icon};

use crate::state::AppState;

/// An Item's rich content type (`ContentType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContentType {
    Note,
    Link,
    Code,
    Image,
    File,
}

impl ContentType {
    /// The New item sheet's order.
    pub const SHEET: [ContentType; 5] = [
        ContentType::Note,
        ContentType::Link,
        ContentType::Code,
        ContentType::Image,
        ContentType::File,
    ];
    /// The type filter's order (`TYPES` in `Home.tsx`).
    pub const FILTER: [ContentType; 5] = [
        ContentType::Note,
        ContentType::Link,
        ContentType::Image,
        ContentType::File,
        ContentType::Code,
    ];

    /// The stored value (`appearance.contentType`).
    pub fn key(self) -> &'static str {
        match self {
            ContentType::Note => "note",
            ContentType::Link => "link",
            ContentType::Code => "code",
            ContentType::Image => "image",
            ContentType::File => "file",
        }
    }

    pub fn from_key(k: &str) -> Option<ContentType> {
        Self::SHEET.into_iter().find(|t| t.key() == k)
    }

    /// `CONTENT_TYPE_LABEL`.
    pub fn label(self) -> &'static str {
        match self {
            ContentType::Note => "Note",
            ContentType::Link => "Link",
            ContentType::Code => "Code",
            ContentType::Image => "Image",
            ContentType::File => "File",
        }
    }

    /// The type filter's plural ("Notes").
    pub fn plural(self) -> &'static str {
        match self {
            ContentType::Note => "Notes",
            ContentType::Link => "Links",
            ContentType::Code => "Code",
            ContentType::Image => "Images",
            ContentType::File => "Files",
        }
    }

    /// The glyph for this type (`TYPE_DEFAULT`, and the sheet's segment icons).
    pub fn icon(self) -> Icon {
        match self {
            ContentType::Note => Icon::StickyNote,
            ContentType::Link => Icon::Link,
            ContentType::Code => Icon::Code,
            ContentType::Image => Icon::Image,
            ContentType::File => Icon::FileText,
        }
    }

    /// Text types store a value; image and file types store a file.
    pub fn is_text(self) -> bool {
        matches!(
            self,
            ContentType::Note | ContentType::Link | ContentType::Code
        )
    }

    /// The value field's placeholder (`PLACEHOLDER`).
    pub fn placeholder(self) -> &'static str {
        match self {
            ContentType::Note => "What do you want to remember?",
            ContentType::Link => "https://…",
            ContentType::Code => "git push origin main",
            ContentType::Image | ContentType::File => "",
        }
    }
}

/// An Item's content type: the explicit one from its appearance, else derived (`contentType`
/// without a value: image files by mime or extension, other files, text as a note).
pub fn content_type(s: &AppState, item: &Item) -> ContentType {
    let explicit = s
        .board
        .appearance
        .get(&item.id)
        .and_then(|a| a.content_type.as_deref())
        .and_then(ContentType::from_key);
    explicit.unwrap_or(match item.kind {
        Kind::File if crate::summon::is_image_file(item) => ContentType::Image,
        Kind::File => ContentType::File,
        Kind::Text => ContentType::Note,
    })
}

/// An Item's icon: the one it was dressed with, else its type's (a lock when Confidential).
pub fn item_icon(s: &AppState, item: &Item) -> Icon {
    let picked = s
        .board
        .appearance
        .get(&item.id)
        .and_then(|a| a.icon.as_deref())
        .and_then(icons::picker_icon);
    picked.unwrap_or_else(|| {
        if item.confidential {
            Icon::Lock
        } else {
            content_type(s, item).icon()
        }
    })
}

/// An Item's tint: its own, else its Category's default (`itemTint`).
pub fn item_tint(s: &AppState, item: &Item) -> TintName {
    s.board
        .appearance
        .get(&item.id)
        .and_then(|a| a.tint.as_deref())
        .and_then(TintName::from_key)
        .unwrap_or_else(|| category_tint(&item.category))
}

/// The active Environment's name, if one is chosen and still exists.
pub fn env_name(s: &AppState) -> Option<String> {
    let id = s.ui.env.as_deref()?;
    s.board
        .environments
        .iter()
        .find(|e| e.id == id)
        .map(|e| e.name.clone())
}

/// The Items in scope (the active Environment's, or all).
pub fn env_items(s: &AppState) -> Vec<&Item> {
    match s.ui.env.as_deref() {
        Some(id) => s
            .board
            .items
            .iter()
            .filter(|i| i.environment_id == id)
            .collect(),
        None => s.board.items.iter().collect(),
    }
}

/// Folders in scope with their Item counts, by name (`folders` in `Home.tsx`).
pub fn folders(s: &AppState) -> Vec<(String, usize)> {
    let mut m: std::collections::BTreeMap<String, usize> = Default::default();
    for it in env_items(s) {
        if !it.category.is_empty() {
            *m.entry(it.category.clone()).or_default() += 1;
        }
    }
    let mut v: Vec<_> = m.into_iter().collect();
    // `localeCompare`: case-insensitive first.
    v.sort_by(|a, b| {
        a.0.to_lowercase()
            .cmp(&b.0.to_lowercase())
            .then(a.0.cmp(&b.0))
    });
    v
}

/// "Most recent": `last_used_at || created_at`, newest first.
pub fn recency(item: &Item) -> i64 {
    if item.last_used_at != 0 {
        item.last_used_at
    } else {
        item.created_at
    }
}

/// The Items the board lists now: scope, Favorites, folder, type and search, newest first.
pub fn visible(s: &AppState) -> Vec<&Item> {
    let q = s.ui.query.text.trim().to_lowercase();
    let mut v: Vec<&Item> = env_items(s)
        .into_iter()
        .filter(|it| {
            if s.ui.favorites && !it.pinned {
                return false;
            }
            if let Some(cat) = &s.ui.category {
                if &it.category != cat {
                    return false;
                }
            }
            if let Some(t) = s.ui.type_filter {
                if content_type(s, it) != t {
                    return false;
                }
            }
            if !q.is_empty()
                && !it.label.to_lowercase().contains(&q)
                && !it.category.to_lowercase().contains(&q)
            {
                return false;
            }
            true
        })
        .collect();
    v.sort_by_key(|it| std::cmp::Reverse(recency(it)));
    v
}

/// The Category ids a folder card stands for: in an Environment its one Category of that name,
/// under All every Category of that name (`categoryIds`).
pub fn category_ids(s: &AppState, name: &str) -> Vec<String> {
    s.board
        .categories
        .iter()
        .filter(|c| c.name == name)
        .filter(|c| s.ui.env.as_deref().is_none_or(|e| c.environment_id == e))
        .map(|c| c.id.clone())
        .collect()
}

/// An owner's appearance row, if it has one.
pub fn look<'a>(s: &'a AppState, kind: OwnerKind, id: &str) -> Option<&'a AppearanceEntry> {
    s.board
        .owner_looks
        .iter()
        .find(|e| e.kind == kind && e.id == id)
}

/// A folder's look: under All, the first of its Categories that is dressed
/// (`getCategoryAppearance`). Returns the Category id it came from (or the first id).
pub fn folder_look<'a>(
    s: &'a AppState,
    name: &str,
) -> (Option<String>, Option<&'a AppearanceEntry>) {
    let ids = category_ids(s, name);
    for id in &ids {
        if let Some(l) = look(s, OwnerKind::Category, id) {
            return (Some(id.clone()), Some(l));
        }
    }
    (ids.into_iter().next(), None)
}

/// A folder's tint: dressed, else the name's default.
pub fn folder_tint(s: &AppState, name: &str) -> TintName {
    folder_look(s, name)
        .1
        .and_then(|l| l.appearance.tint.as_deref())
        .and_then(TintName::from_key)
        .unwrap_or_else(|| category_tint(name))
}

/// A folder's generated cover style (Silk unless chosen).
pub fn folder_style(s: &AppState, name: &str) -> CoverStyle {
    folder_look(s, name)
        .1
        .and_then(|l| l.appearance.cover_style)
        .unwrap_or_default()
}

/// An Environment's icon and tint, if dressed.
pub fn env_look(s: &AppState, id: &str) -> (Option<Icon>, Option<TintName>) {
    let a = look(s, OwnerKind::Environment, id).map(|l| &l.appearance);
    let icon = a
        .and_then(|a| a.icon.as_deref())
        .and_then(icons::picker_icon);
    let tint = a
        .and_then(|a| a.tint.as_deref())
        .and_then(TintName::from_key);
    (icon, tint)
}

/// `maskPreview`: the first `head` characters of a one-line value, then four dots.
pub fn mask_preview(raw: &str, head: usize) -> String {
    let one_line = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= head {
        return one_line;
    }
    let mut s: String = one_line.chars().take(head).collect();
    s.push_str("••••");
    s
}

/// A file's extension, lowercase (`fileExt`).
pub fn file_ext(label: &str) -> String {
    match label.rfind('.') {
        Some(dot) if dot > 0 && dot < label.len() - 1 => label[dot + 1..].to_lowercase(),
        _ => String::new(),
    }
}

/// "Good morning" and friends by the local hour (`greeting`).
pub fn greeting(hour: u32) -> &'static str {
    match hour {
        0..=4 => "Good night",
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

/// The local hour now.
pub fn local_hour() -> u32 {
    let t: libc::time_t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    // SAFETY: `localtime_r` writes only into `tm`, which outlives the call.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            return 12;
        }
        tm.tm_hour.clamp(0, 23) as u32
    }
}

/// The initial on the generated avatar (`profileInitial`).
pub fn initial(name: &str) -> String {
    name.trim()
        .chars()
        .next()
        .unwrap_or('y')
        .to_uppercase()
        .collect()
}

/// "1 thing" / "2 things" style counts.
pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_greetings_and_extensions() {
        assert_eq!(mask_preview("pinecone-lake-42", 6), "pineco••••");
        assert_eq!(mask_preview("a  b\nc", 6), "a b c");
        assert_eq!(mask_preview("", 6), "");
        assert_eq!(file_ext("trip.PDF"), "pdf");
        assert_eq!(file_ext(".env"), "");
        assert_eq!(file_ext("notes."), "");
        assert_eq!(greeting(3), "Good night");
        assert_eq!(greeting(9), "Good morning");
        assert_eq!(greeting(14), "Good afternoon");
        assert_eq!(greeting(20), "Good evening");
        assert_eq!(initial("  you"), "Y");
        assert_eq!(initial(""), "Y");
        assert_eq!(plural(1, "thing", "things"), "1 thing");
        assert!(local_hour() < 24);
        for t in ContentType::SHEET {
            assert_eq!(ContentType::from_key(t.key()), Some(t));
        }
    }
}
