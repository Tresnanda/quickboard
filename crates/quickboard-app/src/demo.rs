//! Demo data like the M0 reference screens (`reference/m0/screens`, `screens.md`): Work and
//! Personal Environments, eight Categories, sixteen Items (notes, three images, a PDF, one
//! Confidential), two pinned, four clips and three Tray entries. The Summon references
//! (`sum-*`) show this content; the three images are crops of their thumbnails. Used by `--demo`
//! (debug builds), headless tests and snapshots.

pub mod heavy;

use std::sync::Mutex;
use std::time::Duration;

use quickboard_core::appearance::{AppearancePatch, OwnerKind};
use quickboard_core::platform::{Capture, ChangeCount, Pasteboard, PasteboardError};
use quickboard_core::{Core, SettingsPatch};

/// Whether this build takes `--demo`, `--first-run` and the `QUICKBOARD_DEMO*` knobs: debug
/// builds, and release builds with the `perf-demo` feature (for measuring; never shipped).
pub const ALLOWED: bool = cfg!(any(debug_assertions, feature = "perf-demo"));

/// What a demo Item holds.
#[derive(Clone, Copy, Debug)]
pub enum Body {
    /// A text value, with its content type.
    Text(&'static str, &'static str),
    /// A file: its name and bytes.
    File(&'static str, &'static [u8]),
}

/// One demo Item.
#[derive(Clone, Copy, Debug)]
pub struct DemoItem {
    pub label: &'static str,
    pub category: &'static str,
    pub environment: &'static str,
    pub confidential: bool,
    pub pinned: bool,
    pub body: Body,
}

const fn note(
    label: &'static str,
    category: &'static str,
    environment: &'static str,
    value: &'static str,
) -> DemoItem {
    DemoItem {
        label,
        category,
        environment,
        confidential: false,
        pinned: false,
        body: Body::Text("note", value),
    }
}

const fn file(
    label: &'static str,
    category: &'static str,
    environment: &'static str,
    name: &'static str,
    bytes: &'static [u8],
) -> DemoItem {
    DemoItem {
        label,
        category,
        environment,
        confidential: false,
        pinned: false,
        body: Body::File(name, bytes),
    }
}

const fn pinned(item: DemoItem) -> DemoItem {
    DemoItem {
        pinned: true,
        ..item
    }
}

const fn confidential(item: DemoItem) -> DemoItem {
    DemoItem {
        confidential: true,
        ..item
    }
}

/// A one-page PDF standing in for the itinerary.
const ITINERARY_PDF: &[u8] = b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n";

/// The demo Items, oldest first: the Summon panel's Recent list shows them newest first
/// (Lisbon itinerary, Q3 signups chart, Moodboard · sunset, Forest trail, Passport number…),
/// and a query lists them in this order.
pub const ITEMS: [DemoItem; 16] = [
    note("Gate code", "Snippets", "Personal", "4417#"),
    note("Bike lock combo", "Snippets", "Personal", "0-2-9-6"),
    note(
        "Lemon pasta",
        "Recipes",
        "Personal",
        "Zest two lemons into warm butter.",
    ),
    pinned(note(
        "Standup notes",
        "Rituals",
        "Work",
        "Yesterday: shipped M2. Today: Summon.",
    )),
    note("Brand palette", "Design", "Work", "#7a68c0 #f7f7f6 #0b0b0c"),
    pinned(note(
        "Wi-Fi · Cabin",
        "Travel",
        "Personal",
        "pinecone-lake-42",
    )),
    note(
        "Flight check-in",
        "Travel",
        "Personal",
        "https://example.com/check-in/QB2719",
    ),
    note(
        "Deploy command",
        "Engineering",
        "Work",
        "./scripts/release.sh --publish",
    ),
    note(
        "SQL: weekly actives",
        "Engineering",
        "Work",
        "SELECT count(*) FROM events WHERE week = 51;",
    ),
    note(
        "Client kickoff agenda",
        "Clients",
        "Work",
        "Goals, timeline, owners, next steps.",
    ),
    note(
        "Sprint board",
        "Rituals",
        "Work",
        "https://example.com/board/sprint-51",
    ),
    confidential(note("Passport number", "Documents", "Personal", "X1234567")),
    file(
        "Forest trail",
        "Travel",
        "Personal",
        "forest-trail.png",
        include_bytes!("../assets/demo/forest-trail.png"),
    ),
    file(
        "Moodboard · sunset",
        "Design",
        "Work",
        "moodboard-sunset.png",
        include_bytes!("../assets/demo/moodboard-sunset.png"),
    ),
    file(
        "Q3 signups chart",
        "Clients",
        "Work",
        "q3-signups-chart.png",
        include_bytes!("../assets/demo/q3-signups-chart.png"),
    ),
    file(
        "Lisbon itinerary",
        "Travel",
        "Personal",
        "lisbon-itinerary.pdf",
        ITINERARY_PDF,
    ),
];

/// Copies made in other apps while Clipboard history was on, oldest first, with the app.
pub const CLIPS: [(&str, &str); 4] = [
    ("ssh deploy@staging.example.com", "Terminal"),
    ("#7a68c0", "Figma"),
    ("npm run test -- --watch", "Terminal"),
    ("Remember: invoices go out on the 1st.", "Notes"),
];

/// Text staged on the Tray's Shelf.
pub const TRAY_TEXT: [(&str, &str); 2] = [
    ("Draft reply", "Sounds good, let's do Thursday."),
    ("Invoice link", "https://billing.example.com/inv/2026-12"),
];

/// The Item also staged on the Shelf.
pub const TRAY_ITEM: &str = "Client kickoff agenda";

/// Fill an empty core with the demo data.
pub fn seed(core: &Core) -> Result<(), String> {
    if crate::real_demo::wanted() {
        return crate::real_demo::seed(core);
    }
    let existing = core.list_environments()?;
    for env in ["Work", "Personal"] {
        if !existing.iter().any(|e| e.name.eq_ignore_ascii_case(env)) {
            core.create_environment(env)?;
        }
    }
    // The reference screens' Work wears the code icon.
    if let Some(work) = core
        .list_environments()?
        .into_iter()
        .find(|e| e.name == "Work")
    {
        let patch = AppearancePatch {
            icon: Some(Some("code".to_owned())),
            ..AppearancePatch::default()
        };
        core.set_appearance(OwnerKind::Environment, &work.id, &patch)?;
    }
    // Named like a demo folder, so a launch sweeps it if seeding is ever cut short.
    let files = tempfile::Builder::new()
        .prefix(&format!("{}files-", crate::launch::DEMO_PREFIX))
        .tempdir()
        .map_err(|e| format!("demo files: {e}"))?;
    for item in ITEMS {
        let id = match item.body {
            Body::Text(content_type, value) => {
                let id = core.add_text_item(
                    item.label,
                    item.category,
                    item.environment,
                    item.confidential,
                    value,
                )?;
                let patch = AppearancePatch {
                    content_type: Some(Some(content_type.to_owned())),
                    ..AppearancePatch::default()
                };
                core.set_appearance(OwnerKind::Item, &id, &patch)?;
                id
            }
            Body::File(name, bytes) => {
                let path = files.path().join(name);
                std::fs::write(&path, bytes).map_err(|e| format!("demo file {name}: {e}"))?;
                core.add_file_item(
                    item.label,
                    item.category,
                    item.environment,
                    item.confidential,
                    &path.to_string_lossy(),
                )?
            }
        };
        if item.pinned {
            core.set_pinned(&id, true)?;
        }
        // Distinct creation times keep "most recent" in this order (timestamps are ms).
        std::thread::sleep(Duration::from_millis(2));
    }
    seed_clips(core)?;
    let item_id = core
        .list_items()?
        .into_iter()
        .find(|i| i.label == TRAY_ITEM)
        .map(|i| i.id)
        .ok_or("demo Item missing")?;
    core.tray_add_item(&item_id, TRAY_ITEM)?;
    for (label, value) in TRAY_TEXT {
        let is_url = quickboard_core::clipboard::is_url(value);
        core.tray_add_text(label, value, is_url, None, false)?;
    }
    // The demo opens on the board, as the references do; `--first-run` shows onboarding. The
    // references predate M1d's recovery key, so its nudge (`board::notices`) starts dismissed.
    core.update_flags(quickboard_core::FlagsPatch {
        onboarded: Some(true),
        recovery_nudged: Some(true),
        ..Default::default()
    })?;
    if crate::tray::demo::wanted() {
        crate::tray::demo::seed(core)?;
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
    for (text, app) in CLIPS {
        pb.copy(text);
        core.poll_clipboard(&pb, Some(app))?;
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
