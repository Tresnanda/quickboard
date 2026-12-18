//! Demo data like the M0 reference screens (`reference/m0/screens`): Personal and Work
//! Environments with Categories; text, link and code Items; one Confidential Item; pinned Items;
//! a few clips and Tray entries. Used by `--demo` (debug builds), headless tests and snapshots.

use std::sync::Mutex;

use quickboard_core::appearance::{AppearancePatch, OwnerKind};
use quickboard_core::platform::{Capture, ChangeCount, Pasteboard, PasteboardError};
use quickboard_core::{Core, SettingsPatch};

/// `(label, Category, Environment, confidential, pinned, content type, value)`.
type DemoItem = (
    &'static str,
    &'static str,
    &'static str,
    bool,
    bool,
    &'static str,
    &'static str,
);

/// The demo Items, in the order they are added.
pub const ITEMS: [DemoItem; 9] = [
    (
        "Home address",
        "Details",
        "Personal",
        false,
        true,
        "note",
        "12 Rose Lane, Bristol BS1 4DJ",
    ),
    (
        "Passport number",
        "Details",
        "Personal",
        true,
        false,
        "note",
        "X1234567",
    ),
    (
        "Reading list",
        "Links",
        "Personal",
        false,
        false,
        "link",
        "https://example.com/reading-list",
    ),
    (
        "Recipe: lemon pasta",
        "Notes",
        "Personal",
        false,
        false,
        "note",
        "Zest two lemons into warm butter.",
    ),
    (
        "Standup notes",
        "Meetings",
        "Work",
        false,
        true,
        "note",
        "Yesterday: shipped M1c. Today: M2 shell.",
    ),
    (
        "Team wiki",
        "Links",
        "Work",
        false,
        false,
        "link",
        "https://wiki.example.com/team",
    ),
    (
        "Deploy command",
        "Snippets",
        "Work",
        false,
        false,
        "code",
        "./scripts/release.sh --publish",
    ),
    (
        "SQL: active users",
        "Snippets",
        "Work",
        false,
        false,
        "code",
        "SELECT count(*) FROM users WHERE active;",
    ),
    (
        "Out-of-office reply",
        "Templates",
        "Work",
        false,
        false,
        "note",
        "Thanks for your note. I'm away until Monday.",
    ),
];

/// Copies made in other apps while Clipboard history was on.
pub const CLIPS: [&str; 3] = [
    "https://rune.example.dev/docs/windows",
    "Meeting moved to 3pm",
    "cargo test -p quickboard-app",
];

/// Text staged on the Tray's Shelf.
pub const TRAY_TEXT: [(&str, &str); 2] = [
    ("Draft reply", "Sounds good, let's do Thursday."),
    ("Invoice link", "https://billing.example.com/inv/2026-12"),
];

/// Fill an empty core with the demo data.
pub fn seed(core: &Core) -> Result<(), String> {
    let existing = core.list_environments()?;
    for env in ["Personal", "Work"] {
        if !existing.iter().any(|e| e.name.eq_ignore_ascii_case(env)) {
            core.create_environment(env)?;
        }
    }
    for (label, category, environment, confidential, pinned, content_type, value) in ITEMS {
        let id = core.add_text_item(label, category, environment, confidential, value)?;
        if pinned {
            core.set_pinned(&id, true)?;
        }
        let patch = AppearancePatch {
            content_type: Some(Some(content_type.to_owned())),
            ..AppearancePatch::default()
        };
        core.set_appearance(OwnerKind::Item, &id, &patch)?;
    }
    seed_clips(core)?;
    let item_id = core
        .list_items()?
        .into_iter()
        .find(|i| i.label == "Team wiki")
        .map(|i| i.id)
        .ok_or("demo Item missing")?;
    core.tray_add_item(&item_id, "Team wiki")?;
    for (label, value) in TRAY_TEXT {
        let is_url = quickboard_core::clipboard::is_url(value);
        core.tray_add_text(label, value, is_url, None, false)?;
    }
    Ok(())
}

/// Record [`CLIPS`] the way the watcher does: turn history on, then poll a pasteboard another
/// app keeps copying to.
fn seed_clips(core: &Core) -> Result<(), String> {
    core.update_settings(SettingsPatch {
        clipboard_history: Some(true),
        ..SettingsPatch::default()
    })?;
    let pb = ScriptedPasteboard::default();
    // The first poll only notes what was already there.
    core.poll_clipboard(&pb, None)?;
    for text in CLIPS {
        pb.copy(text);
        core.poll_clipboard(&pb, Some("Safari"))?;
    }
    core.update_settings(SettingsPatch {
        clipboard_history: Some(false),
        ..SettingsPatch::default()
    })?;
    Ok(())
}

/// A pasteboard that other apps "copy" to, for seeding clips.
#[derive(Default)]
struct ScriptedPasteboard {
    state: Mutex<(ChangeCount, Option<String>)>,
}

impl ScriptedPasteboard {
    fn copy(&self, text: &str) {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        s.0 += 1;
        s.1 = Some(text.to_owned());
    }
}

impl Pasteboard for ScriptedPasteboard {
    fn write_text(&self, _text: &str) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("read-only".into()))
    }
    fn write_image(&self, _bytes: &[u8]) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("read-only".into()))
    }
    fn change_count(&self) -> ChangeCount {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).0
    }
    fn offered_types(&self) -> Vec<String> {
        Vec::new()
    }
    fn read(&self) -> Option<Capture> {
        let s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        s.1.clone().map(Capture::Text)
    }
}
