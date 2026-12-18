//! The Tray (M4): the floating panel with its Shelf, Clipboard and Board views, ported from
//! v0.2.5's `TrayDock.tsx`, plus what it hands to the main window: the commit sheet
//! ([`commit`], from `CommitSheet.tsx`) and the nudge ([`nudge`], from `TrayNudge.tsx`).
//!
//! Domain logic is core's (lanes, entries, clips, the one-transaction commit). Anything that can
//! block (core's lock, the pasteboard, Touch ID, files) runs on a Rune task and lands back
//! through `AppHandle::update`; the panel never waits on it.
//!
//! - [`TrayUi`] is the panel's own state; core data lives in [`crate::state::Board`].
//! - [`view`] builds the panel; [`ui`] holds the small menu and notice pieces it needs.
//! - [`watch`] is the background clipboard watcher (stories 53–56).
//! - [`drag`] turns rows into OS drag items; drops are handled here.

pub mod commit;
pub mod demo;
pub mod drag;
pub mod nudge;
pub mod thumbs;
pub mod ui;
pub mod view;
pub mod watch;

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use quickboard_core::platform::PasteTarget;
use quickboard_core::{Clip, ClipKind, EntryKind, Item, Kind, SettingsPatch, TrayEntry};
use rune::{row, Cx, El, Key, KeyEvent, TextEdit, Tx};

use crate::paste::{paste_when_frontmost, PasteOutcome};
use crate::state::{AppState, Boot, Page};

/// How far the board's content pane sits in from the window (measured on `brd-12`).
const BOARD_PANE_INSET: f32 = 10.0;

/// The main window's view with what the Tray hands it on top: the nudge (pinned top-right
/// until the board places it, M5) and the commit sheet. `app` wraps the board's view in this.
pub fn main_overlays(root: El, s: &AppState, cx: &mut Cx<AppState>) -> El {
    let motion = s.motion();
    if motion.reduce {
        cx.reduced_motion(true);
    }
    let mut root = root;
    if s.boot == Boot::Ready && s.page == Page::Board {
        let (w, _) = cx.window_size();
        if let Some(n) = nudge::nudge(s, motion, w) {
            // TrayNudge sits 12 pt inside the board's content pane, which is 10 pt in from the
            // window; until M5 hands over its pane, pin to where that lands in the window.
            let inset = quickboard_theme::tray::nudge::INSET + BOARD_PANE_INSET;
            root = root.child(
                row()
                    .key("tray-nudge-slot")
                    .pin(None, Some(inset), Some(inset), None)
                    .child(n),
            );
        }
    }
    if let Some([scrim, card]) = commit::sheet(s, motion) {
        root = root.child(scrim).child(card);
    }
    root
}

/// Copy shown in the panel, word for word.
pub mod copy {
    pub const NOTHING_STAGED: &str = "Nothing staged";
    pub const NOTHING_STAGED_HINT: &str =
        "Drop text, files, images, or screenshots here \u{2014} or press \u{21e5} in \u{2325}Space.";
    pub const LANE_EMPTY: &str = "This lane is empty";
    pub const LANE_EMPTY_HINT: &str = "Drop here to fill this lane, or move items in.";
    pub const NO_SAVED: &str = "No saved items yet";
    pub const NO_SAVED_HINT: &str = "Save items to your board, then pull them out here.";
    pub const NOTHING_HERE: &str = "Nothing here";
    pub const NOTHING_HERE_HINT: &str = "Pick an environment and categories to pull from.";
    pub const NO_CLIPS: &str = "No clips yet";
    pub const NO_CLIPS_HINT: &str = "Recent things you copy will show up here.";
    pub const HISTORY_OFF: &str = "Clipboard history is off";
    pub const HISTORY_OFF_HINT: &str =
        "Keep a rolling history of what you copy. Password-manager copies are skipped.";
    pub const NO_MATCH: &str = "No matching clips";
    pub const NO_MATCH_HINT: &str = "Search checks the full copied text, not just the first line.";
    pub const SEARCH: &str = "Search recent copies...";
    pub const DROP_TITLE: &str = "Drop to Shelf";
    pub const DROP_HINT: &str = "Text, files, images, or screenshots";
    pub const BOARD_HINT: &str = "Drag items out, or click text to paste";
    pub const RESTORED: &str = "Restored";
    pub const REMOVED: &str = "Removed";
    pub const STAGED: &str = "Staged in Shelf";
    pub const STAGE_IMAGE_FAILED: &str = "Couldn't stage image \u{2014} its data expired";
    pub const LANE_DELETED: &str = "Lane deleted";
    pub const UNDO: &str = "Undo";
}

/// Which view the panel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Shelf,
    Clipboard,
    Board,
}

impl View {
    pub fn key(self) -> &'static str {
        match self {
            View::Shelf => "shelf",
            View::Clipboard => "clipboard",
            View::Board => "board",
        }
    }

    /// The list's mode: Board is one mode, Shelf and Clipboard the other (`mode` in the TS).
    pub fn is_board(self) -> bool {
        self == View::Board
    }
}

/// The Shelf's lane filter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Lane {
    #[default]
    All,
    Unsorted,
    Named(String),
}

impl Lane {
    pub fn matches(&self, e: &TrayEntry) -> bool {
        match self {
            Lane::All => true,
            Lane::Unsorted => e.lane.is_none(),
            Lane::Named(n) => e.lane.as_deref() == Some(n.as_str()),
        }
    }

    /// Where a drop lands: the active lane, or Unsorted under All and Unsorted.
    pub fn drop_lane(&self) -> Option<String> {
        match self {
            Lane::Named(n) => Some(n.clone()),
            _ => None,
        }
    }
}

/// The Clipboard view's type filter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClipType {
    #[default]
    All,
    Links,
    Text,
}

/// An open menu or popover (one at a time; any click elsewhere closes it, as in the TS).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Menu {
    /// The active lane's ⋯ menu (Rename / Delete).
    LaneOptions(String),
    /// A Shelf row's Move menu.
    RowMove(String),
    /// The footer's Move popover.
    FooterMove,
    /// The Clipboard footer's Clear popover.
    ClearClips,
    /// The Board view's environment picker.
    Environment,
}

/// A lane being named: a new one, or a rename of `old`.
#[derive(Clone, Debug)]
pub struct LaneEdit {
    pub old: Option<String>,
    pub draft: TextEdit,
}

/// What a notice's Undo does.
#[derive(Clone, Debug)]
pub enum Undo {
    /// Bring Shelf entries back with the lanes they had (remove, clear).
    Restore {
        ids: Vec<String>,
        lanes: Vec<String>,
        entry_lanes: Vec<(String, Option<String>)>,
        lane: Lane,
        /// The Shelf as it was, to put the entries back on screen before core confirms.
        entries: Vec<TrayEntry>,
    },
    /// Put moved entries back in their lanes.
    Move(Vec<(String, Option<String>)>),
    /// Bring cleared clips back (their ids, and the clips as they were).
    Clips(Vec<String>, Vec<Clip>),
}

/// The in-panel notice (TRY-12, TRY-13).
#[derive(Clone, Debug)]
pub struct Notice {
    pub text: String,
    pub undo: Option<Undo>,
    /// Set by the first poll after it appears.
    pub until: Option<f64>,
    /// Bumped per notice, so a timer only clears its own (the TS guards by object identity).
    pub id: u64,
}

/// Where the card's entrance or exit stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stage {
    /// Hidden.
    #[default]
    Closed,
    /// Just shown: the closed pose. The first poll may run in the window's reveal frame, which
    /// lands every animation, so the flip waits for the one after.
    Due,
    /// The reveal frame is past; open on the next poll.
    Armed,
    Open,
    /// Playing the exit; the window hides at `hide_at` (poll clock), or on the next poll.
    Closing {
        hide_at: Option<f64>,
    },
}

/// A row's paste flash (TRY-36, TRY-37, TRY-60).
#[derive(Clone, Debug, PartialEq)]
pub struct Flash {
    pub id: String,
    pub until: Option<f64>,
    pub seq: u64,
}

/// The panel's own state.
pub struct TrayUi {
    pub view: View,
    pub lane: Lane,
    pub selected: BTreeSet<String>,
    /// Board view: the Environment (by name, as Items carry it) and the picked Categories.
    pub board_env: Option<String>,
    pub board_cats: BTreeSet<String>,
    pub clip_query: TextEdit,
    pub clip_type: ClipType,
    pub clip_source: Option<String>,
    pub notice: Option<Notice>,
    notices: u64,
    pub menu: Option<Menu>,
    pub editing: Option<LaneEdit>,
    /// A file or text drag from another app is over the panel.
    pub dropping: bool,
    pub flash: Option<Flash>,
    flashes: u64,
    /// A paste is in flight.
    pub busy: bool,
    pub stage: Stage,
    /// Bumped on every show, so matched pills never glide across opens.
    pub generation: u64,
    /// The list just swapped (lane or view): rows mount at once in this commit, as the TS
    /// list's rows do when their container is new. The next poll clears it.
    pub swap: bool,
    /// The app frontmost when the Tray showed: where a paste goes.
    pub paste_target: Option<PasteTarget>,
    /// Text values of Board text Items and Shelf Item entries, read on press so a drag can
    /// carry them without reading core on the UI thread.
    pub drag_text: HashMap<String, zeroize::Zeroizing<String>>,
    /// Image thumbnails of staged files and clips.
    pub thumbs: thumbs::TrayThumbs,
    /// The main window's commit sheet.
    pub commit: Option<commit::CommitSheet>,
    pub nudge: nudge::NudgeState,
}

impl Default for TrayUi {
    fn default() -> Self {
        TrayUi {
            view: View::Shelf,
            lane: Lane::All,
            selected: BTreeSet::new(),
            board_env: None,
            board_cats: BTreeSet::new(),
            clip_query: TextEdit::new(""),
            clip_type: ClipType::All,
            clip_source: None,
            notice: None,
            notices: 0,
            menu: None,
            editing: None,
            dropping: false,
            flash: None,
            flashes: 0,
            busy: false,
            stage: Stage::Closed,
            generation: 0,
            swap: false,
            paste_target: None,
            drag_text: HashMap::new(),
            thumbs: thumbs::TrayThumbs::default(),
            commit: None,
            nudge: nudge::NudgeState::default(),
        }
    }
}

/// One row of the Shelf or Board list: a Shelf entry, or a board Item shown as one.
#[derive(Clone, Copy, Debug)]
pub enum Row<'a> {
    Shelf(&'a TrayEntry),
    Board(&'a Item),
}

impl<'a> Row<'a> {
    pub fn id(&self) -> &'a str {
        match self {
            Row::Shelf(e) => &e.id,
            Row::Board(i) => &i.id,
        }
    }

    pub fn label(&self) -> &'a str {
        match self {
            Row::Shelf(e) => &e.label,
            Row::Board(i) => &i.label,
        }
    }

    /// The element key tests and agents find the row by.
    pub fn key(&self) -> String {
        match self {
            Row::Shelf(e) => format!("entry-{}", e.id),
            Row::Board(i) => format!("item-{}", i.id),
        }
    }
}

const IMAGE_EXT: [&str; 12] = [
    "png", "jpg", "jpeg", "gif", "webp", "svg", "bmp", "tif", "tiff", "heic", "heif", "avif",
];

fn has_image_ext(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| IMAGE_EXT.contains(&ext.to_ascii_lowercase().as_str()))
}

/// A staged file holding an image (`isTrayImageFile`).
pub fn is_image_entry(e: &TrayEntry) -> bool {
    e.kind == EntryKind::File
        && (e.mime.as_deref().is_some_and(|m| m.starts_with("image/"))
            || e.filename.as_deref().is_some_and(has_image_ext)
            || has_image_ext(&e.label))
}

/// Entries "Save to board" takes: text and files, not staged Items (`committable`).
pub fn committable(e: &TrayEntry) -> bool {
    matches!(e.kind, EntryKind::Text | EntryKind::File)
}

/// A dropped file's label (`labelForTrayFile`): its name, or "Image"/"File" for a missing or
/// hash-like one.
pub fn label_for_file(name: &str, mime: Option<&str>) -> String {
    let raw = name.trim();
    let image = mime.is_some_and(|m| m.starts_with("image/")) || has_image_ext(raw);
    if raw.is_empty() {
        return if image { "Image" } else { "File" }.into();
    }
    let stem = match raw.rsplit_once('.') {
        Some((stem, ext)) if (1..=6).contains(&ext.len()) => stem,
        _ => raw,
    };
    if image && stem.len() >= 24 && stem.chars().all(|c| c.is_ascii_hexdigit()) {
        return "Image".into();
    }
    raw.to_owned()
}

/// A dropped text's label: its first line, cut to 48 characters, or "Note".
pub fn label_for_text(text: &str) -> String {
    let line: String = text
        .split('\n')
        .next()
        .unwrap_or("")
        .chars()
        .take(48)
        .collect();
    if line.is_empty() {
        "Note".into()
    } else {
        line
    }
}

/// `/^https?:\/\//i` (a dropped text is a link).
pub fn starts_with_http(text: &str) -> bool {
    let l = text.get(..8).unwrap_or(text).to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://")
}

fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// Clip search (`clipMatches`): every word of the compacted query against the label, value,
/// source app, "link" and the kind.
pub fn clip_matches(clip: &Clip, query: &str) -> bool {
    let q = quickboard_core::search::compact(query).to_lowercase();
    if q.is_empty() {
        return true;
    }
    let kind = match clip.kind {
        ClipKind::Text => "text",
        ClipKind::Image => "image",
    };
    [
        clip.label.as_str(),
        clip.value.as_deref().unwrap_or(""),
        clip.source_app.as_deref().unwrap_or(""),
        if clip.is_url { "link" } else { "" },
        kind,
    ]
    .iter()
    .any(|v| {
        quickboard_core::search::compact(v)
            .to_lowercase()
            .contains(&q)
    })
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

impl AppState {
    // --- What the panel lists ----------------------------------------------------------------

    /// The Board view's Environment: the chosen one if it still exists, else the default
    /// Environment, else the first (`preferredBoardEnv`).
    pub fn tray_board_env(&self) -> Option<String> {
        let envs = &self.board.environments;
        if let Some(e) = &self.tray_ui.board_env {
            if envs.iter().any(|x| &x.name == e) {
                return Some(e.clone());
            }
        }
        let preferred = self.board.settings.default_environment.as_deref();
        envs.iter()
            .find(|e| Some(e.name.as_str()) == preferred)
            .or(envs.first())
            .map(|e| e.name.clone())
    }

    /// The Board view's Categories (sorted) in its Environment.
    pub fn tray_board_categories(&self) -> Vec<String> {
        let env = self.tray_board_env();
        let mut cats: Vec<String> = self
            .board
            .items
            .iter()
            .filter(|i| Some(&i.environment) == env.as_ref())
            .map(|i| i.category.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        cats.sort();
        cats
    }

    /// The rows of the Shelf (filtered to the lane) or of the Board view.
    pub fn tray_rows(&self) -> Vec<Row<'_>> {
        match self.tray_ui.view {
            View::Board => {
                let env = self.tray_board_env();
                let cats = &self.tray_ui.board_cats;
                self.board
                    .items
                    .iter()
                    .filter(|i| Some(&i.environment) == env.as_ref())
                    .filter(|i| cats.is_empty() || cats.contains(&i.category))
                    .map(Row::Board)
                    .collect()
            }
            _ => self
                .board
                .tray
                .iter()
                .filter(|e| self.tray_ui.lane.matches(e))
                .map(Row::Shelf)
                .collect(),
        }
    }

    /// Clips after the type, source and search filters.
    pub fn tray_clips(&self) -> Vec<&Clip> {
        let ui = &self.tray_ui;
        self.board
            .clips
            .iter()
            .filter(|c| match ui.clip_type {
                ClipType::All => true,
                ClipType::Links => c.is_url,
                ClipType::Text => !c.is_url,
            })
            .filter(|c| {
                ui.clip_source
                    .as_deref()
                    .is_none_or(|src| c.source_app.as_deref().map(str::trim) == Some(src))
            })
            .filter(|c| clip_matches(c, &ui.clip_query.text))
            .collect()
    }

    /// The source apps clips came from, sorted.
    pub fn tray_clip_sources(&self) -> Vec<String> {
        self.board
            .clips
            .iter()
            .filter_map(|c| c.source_app.as_deref().map(str::trim))
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    pub fn tray_item(&self, id: &str) -> Option<&Item> {
        self.board.items.iter().find(|i| i.id == id)
    }

    /// A row that can't paste as text: a file, or a file or image Item.
    pub fn tray_file_like(&self, row: Row) -> bool {
        match row {
            Row::Shelf(e) => match e.kind {
                EntryKind::File => true,
                EntryKind::Item => e
                    .item_id
                    .as_deref()
                    .and_then(|id| self.tray_item(id))
                    .is_some_and(|i| self.tray_item_is_file_like(i)),
                EntryKind::Text => false,
            },
            Row::Board(i) => self.tray_item_is_file_like(i),
        }
    }

    fn tray_item_is_file_like(&self, item: &Item) -> bool {
        item.kind == Kind::File || crate::summon::content_type(self, item) == "image"
    }

    /// A row backed by a Confidential Item.
    pub fn tray_confidential(&self, row: Row) -> bool {
        match row {
            Row::Shelf(e) => e
                .item_id
                .as_deref()
                .and_then(|id| self.tray_item(id))
                .is_some_and(|i| i.confidential),
            Row::Board(i) => i.confidential,
        }
    }

    /// How many visible rows are selected.
    pub fn tray_selected_count(&self) -> usize {
        self.tray_rows()
            .iter()
            .filter(|r| self.tray_ui.selected.contains(r.id()))
            .count()
    }

    /// Ids "Save to board" takes: the selected committable entries, else every committable one
    /// in the lane.
    pub fn tray_save_ids(&self) -> (Vec<String>, bool) {
        let pending: Vec<&TrayEntry> = self
            .board
            .tray
            .iter()
            .filter(|e| self.tray_ui.lane.matches(e) && committable(e))
            .collect();
        let picked: Vec<String> = pending
            .iter()
            .filter(|e| self.tray_ui.selected.contains(&e.id))
            .map(|e| e.id.clone())
            .collect();
        if picked.is_empty() {
            (pending.iter().map(|e| e.id.clone()).collect(), false)
        } else {
            (picked, true)
        }
    }

    // --- Show, hide, poll -----------------------------------------------------------------------

    /// The window is about to show: remember where a paste goes and start the entrance. Every
    /// show plays it, including after an instant hide (the TS skipped it then: Surprise 1).
    pub fn tray_will_show(&mut self) {
        self.tray_ui.paste_target = self.launch.platform.paste.remember_foreground();
        self.tray_ui.stage = Stage::Due;
        self.tray_ui.generation += 1;
        self.tray_ui.dropping = false;
        self.tray_ui.menu = None;
    }

    /// ⌥⇧Space or the close button while showing: play the exit, hide 180 ms later (TRY-08).
    pub fn tray_close(&mut self, tx: &mut Tx) {
        if !self.tray_open {
            return;
        }
        self.tray_ui.menu = None;
        self.tray_ui.editing = None;
        self.tray_ui.stage = Stage::Closing { hide_at: None };
        // The hotkey is no input in this window: without this the exit lands at once.
        tx.animated();
        tx.request_poll();
        tx.wake_after(std::time::Duration::from_secs_f64(
            quickboard_theme::tray::HIDE_AFTER,
        ));
    }

    /// A native hide (commit, image paste): no exit, the next show still animates (TRY-04).
    pub fn tray_hide_now(&mut self) {
        self.tray_ui.stage = Stage::Closed;
        self.hide_tray();
    }

    /// The app's poll: the entrance flip, the delayed hide, the notice and flash timers.
    pub fn tray_poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        self.tray_ui.swap = false;
        match self.tray_ui.stage {
            Stage::Due if self.tray_open => {
                self.tray_ui.stage = Stage::Armed;
                tx.wake_at(now);
            }
            Stage::Armed if self.tray_open => {
                self.tray_ui.stage = Stage::Open;
                changed = true;
            }
            Stage::Closing { hide_at: None } => {
                self.tray_ui.stage = Stage::Closing {
                    hide_at: Some(now + quickboard_theme::tray::HIDE_AFTER),
                };
                tx.wake_at(now + quickboard_theme::tray::HIDE_AFTER);
            }
            Stage::Closing { hide_at: Some(t) } if now >= t => {
                self.tray_ui.stage = Stage::Closed;
                self.hide_tray();
                changed = true;
            }
            _ => {}
        }
        let notice_exit = f64::from(ui::notice_exit_seconds(self.motion()));
        if let Some(n) = &mut self.tray_ui.notice {
            match n.until {
                None => {
                    // Gone once its own timed exit has played (see `ui::notice`).
                    let life = quickboard_theme::tray::NOTICE_SECONDS + notice_exit;
                    n.until = Some(now + life);
                    tx.wake_at(now + life);
                }
                Some(t) if now >= t => {
                    self.tray_ui.notice = None;
                    changed = true;
                }
                Some(_) => {}
            }
        }
        if let Some(f) = &mut self.tray_ui.flash {
            match f.until {
                None => {
                    f.until = Some(now + quickboard_theme::tray::FLASH_SECONDS);
                    tx.wake_at(now + quickboard_theme::tray::FLASH_SECONDS);
                }
                Some(t) if now >= t => {
                    self.tray_ui.flash = None;
                    changed = true;
                }
                Some(_) => {}
            }
        }
        if let Some(sheet) = &mut self.tray_ui.commit {
            changed |= sheet.poll(now, tx);
        }
        changed |= self.commit_poll(now);
        if changed {
            // A poll is no input, so Rune would land these at once: the entrance flip, a
            // notice or flash running out, the sheet closing.
            tx.animated();
        }
        changed
    }

    /// Animate a core refresh that changes what the Tray puts in the main window (the nudge,
    /// the commit sheet's rows): it arrives with no input (`core_link`). This reaches only the
    /// main window's commit, where updates run; the Tray window's own rows can't be animated
    /// from here, so its actions change the board with the tap instead.
    pub fn tray_animate_refresh(&self, tx: &mut Tx) {
        if self.tray_ui.commit.is_some() || self.tray_nudge_shows() {
            tx.animated();
        }
    }

    /// A board refresh landed: drop selections, lanes and filters that no longer exist, and
    /// keep the commit sheet's list in step.
    pub fn tray_board_changed(&mut self) {
        let live: BTreeSet<&str> = self
            .board
            .tray
            .iter()
            .map(|e| e.id.as_str())
            .chain(self.board.items.iter().map(|i| i.id.as_str()))
            .collect();
        self.tray_ui
            .selected
            .retain(|id| live.contains(id.as_str()));
        if let Lane::Named(n) = &self.tray_ui.lane {
            if !self.board.lanes.contains(n) {
                self.tray_ui.lane = Lane::All;
            }
        }
        let cats = self.tray_board_categories();
        self.tray_ui.board_cats.retain(|c| cats.contains(c));
        if let Some(src) = &self.tray_ui.clip_source {
            if !self.tray_clip_sources().contains(src) {
                self.tray_ui.clip_source = None;
            }
        }
        if let Some(core) = &self.core {
            self.tray_ui
                .thumbs
                .refresh(&self.board.tray, &self.board.clips, core, &self.handle);
        }
        self.tray_nudge_changed();
        self.commit_board_changed();
    }

    // --- Keys ----------------------------------------------------------------------------------

    /// Escape closes an open menu, cancels a lane name, else closes the Tray.
    pub fn tray_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if ev.key != Key::Escape {
            return false;
        }
        if self.tray_ui.menu.take().is_some() {
            return true;
        }
        if self.tray_ui.editing.take().is_some() {
            return true;
        }
        self.tray_close(tx);
        true
    }

    // --- Views, lanes, selection ----------------------------------------------------------------

    /// A tab (`switchView`): clears the selection; Board picks its Environment.
    pub fn tray_show_view(&mut self, view: View) {
        if view == self.tray_ui.view {
            return;
        }
        self.tray_ui.view = view;
        self.tray_ui.swap = true;
        self.tray_ui.selected.clear();
        self.tray_ui.menu = None;
        if view == View::Board && self.tray_ui.board_env.is_none() {
            self.tray_ui.board_env = self.tray_board_env();
        }
    }

    /// A lane chip: filter, and clear the selection.
    pub fn tray_choose_lane(&mut self, lane: Lane) {
        self.tray_ui.swap |= self.tray_ui.lane != lane;
        self.tray_ui.lane = lane;
        self.tray_ui.selected.clear();
    }

    pub fn tray_toggle_select(&mut self, id: &str) {
        if !self.tray_ui.selected.remove(id) {
            self.tray_ui.selected.insert(id.to_owned());
        }
    }

    /// Select every visible row, or none when all are.
    pub fn tray_toggle_select_all(&mut self) {
        let ids: Vec<String> = self.tray_rows().iter().map(|r| r.id().to_owned()).collect();
        if !ids.is_empty() && ids.iter().all(|id| self.tray_ui.selected.contains(id)) {
            self.tray_ui.selected.clear();
        } else {
            self.tray_ui.selected = ids.into_iter().collect();
        }
    }

    pub fn tray_set_board_env(&mut self, env: String) {
        self.tray_ui.board_env = Some(env);
        self.tray_ui.board_cats.clear();
        self.tray_ui.selected.clear();
        self.tray_ui.menu = None;
    }

    pub fn tray_toggle_category(&mut self, cat: &str) {
        if !self.tray_ui.board_cats.remove(cat) {
            self.tray_ui.board_cats.insert(cat.to_owned());
        }
    }

    pub fn tray_toggle_menu(&mut self, menu: Menu) {
        if self.tray_ui.menu.as_ref() == Some(&menu) {
            self.tray_ui.menu = None;
        } else {
            self.tray_ui.menu = Some(menu);
        }
    }

    /// Start naming a new lane (`None`) or renaming `old`; focus the field.
    pub fn tray_edit_lane(&mut self, old: Option<String>, tx: &mut Tx) {
        let mut draft = TextEdit::new(old.as_deref().unwrap_or(""));
        draft.focused = true;
        self.tray_ui.editing = Some(LaneEdit { old, draft });
        self.tray_ui.menu = None;
        tx.focus_when_shown(view::LANE_INPUT_KEY, false);
    }

    /// Enter, blur or ✓: create or rename, then close the field.
    pub fn tray_commit_lane_edit(&mut self) {
        let Some(edit) = self.tray_ui.editing.take() else {
            return;
        };
        let name = edit.draft.text.trim().to_owned();
        match edit.old {
            None if !name.is_empty() => {
                let n = name.clone();
                if !self.board.lanes.contains(&name) {
                    self.board.lanes.push(name.clone());
                }
                self.tray_core(move |core| core.tray_add_lane(&n));
                self.tray_choose_lane(Lane::Named(name));
            }
            Some(old) if !name.is_empty() && name != old => {
                if self.tray_ui.lane == Lane::Named(old.clone()) {
                    self.tray_ui.lane = Lane::Named(name.clone());
                }
                for l in &mut self.board.lanes {
                    if *l == old {
                        *l = name.clone();
                    }
                }
                for e in &mut self.board.tray {
                    if e.lane.as_deref() == Some(old.as_str()) {
                        e.lane = Some(name.clone());
                    }
                }
                self.tray_core(move |core| core.tray_rename_lane(&old, &name));
            }
            _ => {}
        }
    }

    /// Delete a lane: its entries fall back to Unsorted. The TS had no Undo here (Surprise 16);
    /// this one offers it like every other destructive Shelf action.
    pub fn tray_delete_lane(&mut self, name: String, tx: &mut Tx) {
        self.tray_ui.menu = None;
        let lanes = self.board.lanes.clone();
        let entry_lanes: Vec<(String, Option<String>)> = self
            .board
            .tray
            .iter()
            .filter(|e| e.lane.as_deref() == Some(name.as_str()))
            .map(|e| (e.id.clone(), e.lane.clone()))
            .collect();
        let entries = self.board.tray.clone();
        let was_active = self.tray_ui.lane == Lane::Named(name.clone());
        if was_active {
            self.tray_choose_lane(Lane::All);
        }
        self.board.lanes.retain(|l| *l != name);
        for e in &mut self.board.tray {
            if e.lane.as_deref() == Some(name.as_str()) {
                e.lane = None;
            }
        }
        self.tray_board_changed();
        self.tray_core(move |core| core.tray_remove_lane(&name));
        let lane = if was_active {
            self.tray_ui.lane.clone()
        } else {
            Lane::All
        };
        self.tray_notice(
            copy::LANE_DELETED,
            Some(Undo::Restore {
                ids: Vec::new(),
                lanes,
                entry_lanes,
                lane,
                entries,
            }),
            tx,
        );
    }

    // --- Shelf actions ---------------------------------------------------------------------------

    fn shelf_snapshot(&self) -> (Vec<String>, Vec<(String, Option<String>)>) {
        (
            self.board.lanes.clone(),
            self.board
                .tray
                .iter()
                .map(|e| (e.id.clone(), e.lane.clone()))
                .collect(),
        )
    }

    /// The row's ✕: remove, with Undo.
    pub fn tray_remove(&mut self, id: String, tx: &mut Tx) {
        let (lanes, entry_lanes) = self.shelf_snapshot();
        self.tray_ui.selected.remove(&id);
        let undo = Undo::Restore {
            ids: vec![id.clone()],
            lanes,
            entry_lanes,
            lane: self.tray_ui.lane.clone(),
            entries: self.board.tray.clone(),
        };
        self.board.tray.retain(|e| e.id != id);
        self.tray_board_changed();
        self.tray_core(move |core| core.tray_remove(&[id]));
        self.tray_notice(copy::REMOVED, Some(undo), tx);
    }

    /// Move entries to a lane (`None`: Unsorted), with Undo.
    pub fn tray_move(&mut self, ids: Vec<String>, lane: Option<String>, tx: &mut Tx) {
        let previous: Vec<(String, Option<String>)> = self
            .board
            .tray
            .iter()
            .filter(|e| ids.contains(&e.id))
            .map(|e| (e.id.clone(), e.lane.clone()))
            .collect();
        self.tray_ui.menu = None;
        if previous.is_empty() {
            return;
        }
        self.tray_ui.selected.clear();
        let text = match &lane {
            Some(l) => format!("Moved to {l}"),
            None => "Moved to Unsorted".into(),
        };
        self.tray_set_lanes(ids.iter().map(|id| (id.clone(), lane.clone())));
        self.tray_core(move |core| core.tray_move(&ids, lane.as_deref()));
        self.tray_notice(&text, Some(Undo::Move(previous)), tx);
    }

    /// A row's Move menu: the whole selection when the row is part of it.
    pub fn tray_move_row(&mut self, id: String, lane: Option<String>, tx: &mut Tx) {
        let ids = if self.tray_ui.selected.contains(&id) && self.tray_selected_count() > 0 {
            self.tray_ui.selected.iter().cloned().collect()
        } else {
            vec![id]
        };
        self.tray_move(ids, lane, tx);
    }

    /// Clear: every entry and lane, with Undo.
    pub fn tray_clear(&mut self, tx: &mut Tx) {
        let n = self.board.tray.len();
        let (lanes, entry_lanes) = self.shelf_snapshot();
        let ids: Vec<String> = self.board.tray.iter().map(|e| e.id.clone()).collect();
        let undo = Undo::Restore {
            ids,
            lanes,
            entry_lanes,
            lane: self.tray_ui.lane.clone(),
            entries: std::mem::take(&mut self.board.tray),
        };
        self.board.lanes.clear();
        self.tray_ui.selected.clear();
        self.tray_choose_lane(Lane::All);
        self.tray_board_changed();
        self.tray_core(|core| core.tray_clear().map(drop));
        self.tray_notice(&format!("{} cleared", plural(n, "item")), Some(undo), tx);
    }

    /// A notice's Undo.
    pub fn tray_undo(&mut self, tx: &mut Tx) {
        let Some(undo) = self.tray_ui.notice.take().and_then(|n| n.undo) else {
            return;
        };
        match undo {
            Undo::Restore {
                ids,
                lanes,
                entry_lanes,
                lane,
                entries,
            } => {
                // Back on screen now, so the rows enter with this tap; core confirms.
                for (i, e) in entries.into_iter().enumerate() {
                    if !self.board.tray.iter().any(|x| x.id == e.id) {
                        let at = i.min(self.board.tray.len());
                        self.board.tray.insert(at, e);
                    }
                }
                self.board.lanes = lanes.clone();
                self.tray_set_lanes(entry_lanes.iter().cloned());
                self.tray_core(move |core| core.tray_restore(&ids, Some(&lanes), &entry_lanes));
                self.tray_ui.lane = lane;
                self.tray_ui.selected.clear();
            }
            Undo::Move(previous) => {
                self.tray_set_lanes(previous.iter().cloned());
                self.tray_core(move |core| {
                    for (id, lane) in &previous {
                        core.tray_move(std::slice::from_ref(id), lane.as_deref())?;
                    }
                    Ok(())
                });
            }
            Undo::Clips(ids, clips) => {
                for c in clips {
                    if !self.board.clips.iter().any(|x| x.id == c.id) {
                        self.board.clips.push(c);
                    }
                }
                self.board
                    .clips
                    .sort_by_key(|c| std::cmp::Reverse(c.captured_at));
                self.tray_board_changed();
                self.tray_core(move |core| core.restore_clips(&ids));
            }
        }
        self.tray_notice(copy::RESTORED, None, tx);
    }

    // --- Paste ----------------------------------------------------------------------------------

    /// Click a pasteable row: core writes the pasteboard (Touch ID first for a Confidential
    /// Item), then ⌘V goes to the app frontmost when the Tray showed. The Tray stays open and
    /// the row flashes (TRY-39).
    pub fn tray_paste_row(&mut self, id: String, tx: &mut Tx) {
        let Some(row) = self.tray_rows().into_iter().find(|r| r.id() == id) else {
            return;
        };
        if self.tray_ui.busy || self.tray_file_like(row) {
            return;
        }
        let shelf = matches!(row, Row::Shelf(_));
        self.tray_paste(id, tx, move |core, platform, id| {
            if shelf {
                core.copy_tray_entry(id, &*platform.authorizer, &*platform.pasteboard)
            } else {
                core.copy_item(id, &*platform.authorizer, &*platform.pasteboard)
            }
            .map(|()| false)
        });
    }

    /// A clip's paste: text pastes with the Tray open; an image hides the Tray first (TRY-60).
    pub fn tray_paste_clip(&mut self, id: String, tx: &mut Tx) {
        let Some(clip) = self.board.clips.iter().find(|c| c.id == id) else {
            return;
        };
        if clip.kind == ClipKind::Image && !clip.has_image {
            return;
        }
        self.tray_paste(id, tx, |core, platform, id| {
            core.copy_clip(id, &*platform.pasteboard)
                .map(|kind| kind == ClipKind::Image)
        });
    }

    /// `copy` puts the value on the pasteboard off the UI thread and says whether the Tray
    /// should hide before the paste (an image).
    fn tray_paste(
        &mut self,
        id: String,
        _tx: &mut Tx,
        copy: impl FnOnce(&quickboard_core::Core, &crate::platform::Platform, &str) -> Result<bool, String>
            + Send
            + 'static,
    ) {
        let Some(core) = self.core.clone() else {
            return;
        };
        self.tray_ui.busy = true;
        let platform = self.launch.platform.clone();
        let handle = self.handle.clone();
        let target = self.tray_ui.paste_target;
        let spawned = rune::task::spawn("quickboard-tray-paste", move || {
            let copied = copy(&core, &platform, &id);
            handle.update(move |s, tx| {
                s.tray_ui.busy = false;
                match copied {
                    Ok(hide) => {
                        if hide {
                            s.tray_hide_now();
                        }
                        s.tray_flash(id, tx);
                        s.tray_paste_into(target);
                    }
                    Err(e) => s.status = Some(format!("Couldn't paste: {e}")),
                }
            });
        });
        if spawned.is_err() {
            self.tray_ui.busy = false;
        }
    }

    fn tray_paste_into(&mut self, target: Option<PasteTarget>) {
        let Some(target) = target else {
            self.status = Some("Copied".into());
            return;
        };
        let handle = self.handle.clone();
        paste_when_frontmost(self.launch.platform.paste.clone(), target, move |outcome| {
            handle.update(move |s, _| {
                s.status = Some(match &outcome {
                    PasteOutcome::Pasted { .. } => "Pasted".into(),
                    PasteOutcome::TimedOut => "Copied (the previous app didn't come back)".into(),
                    PasteOutcome::Failed(e) => format!("Copied, but couldn't paste: {e}"),
                });
                s.last_paste = Some(outcome);
            });
        });
    }

    fn tray_flash(&mut self, id: String, tx: &mut Tx) {
        self.tray_ui.flashes += 1;
        self.tray_ui.flash = Some(Flash {
            id,
            until: None,
            seq: self.tray_ui.flashes,
        });
        tx.request_poll();
    }

    // --- Clipboard ------------------------------------------------------------------------------

    /// A clip's Stage: copy it onto the Shelf.
    pub fn tray_stage_clip(&mut self, id: String, tx: &mut Tx) {
        let image = self
            .board
            .clips
            .iter()
            .any(|c| c.id == id && c.kind == ClipKind::Image);
        // The notice enters with the tap (a later result can't animate in this window); a
        // failure replaces it.
        self.tray_notice(copy::STAGED, None, tx);
        self.tray_task(
            move |core| core.tray_add_clip(&id, None, false).map(drop),
            move |s, r, tx| match r {
                Ok(()) => {}
                Err(_) if image => s.tray_notice(copy::STAGE_IMAGE_FAILED, None, tx),
                Err(e) => {
                    s.tray_ui.notice = None;
                    s.status = Some(format!("Couldn't stage: {e}"));
                }
            },
        );
    }

    /// A clip's Save: stage it as a transient entry and open the commit sheet on it.
    pub fn tray_save_clip(&mut self, id: String) {
        let image = self
            .board
            .clips
            .iter()
            .any(|c| c.id == id && c.kind == ClipKind::Image);
        self.tray_task(
            move |core| core.tray_add_clip(&id, None, true),
            move |s, r, tx| match r {
                Ok(entry) => s.open_commit(vec![entry], String::new(), tx),
                Err(_) if image => s.tray_notice(copy::STAGE_IMAGE_FAILED, None, tx),
                Err(e) => s.status = Some(format!("Couldn't stage: {e}")),
            },
        );
    }

    pub fn tray_remove_clip(&mut self, id: String) {
        self.board.clips.retain(|c| c.id != id);
        self.tray_board_changed();
        self.tray_core(move |core| core.remove_clips(&[id]));
    }

    /// The Clear menu: clips from the last `seconds`, or all; Undo brings them back. Nothing
    /// happens when none match.
    pub fn tray_clear_clips(&mut self, seconds: Option<i64>, tx: &mut Tx) {
        self.tray_ui.menu = None;
        let since = seconds.map(|s| now_ms() - s * 1000);
        // Off the screen with this tap (core confirms): the same rule core's clear applies.
        let (gone, kept): (Vec<Clip>, Vec<Clip>) = std::mem::take(&mut self.board.clips)
            .into_iter()
            .partition(|c| since.is_none_or(|t| c.captured_at >= t));
        self.board.clips = kept;
        if gone.is_empty() {
            return;
        }
        self.tray_board_changed();
        let ids: Vec<String> = gone.iter().map(|c| c.id.clone()).collect();
        let text = format!("{} cleared", plural(ids.len(), "clip"));
        self.tray_notice(&text, Some(Undo::Clips(ids, gone)), tx);
        self.tray_core(move |core| core.clear_clips(since).map(drop));
    }

    /// Put entries in lanes on screen, before core confirms.
    fn tray_set_lanes(&mut self, lanes: impl IntoIterator<Item = (String, Option<String>)>) {
        for (id, lane) in lanes {
            if let Some(e) = self.board.tray.iter_mut().find(|e| e.id == id) {
                e.lane = lane;
            }
        }
        self.tray_board_changed();
    }

    /// Pause / Resume History and the empty state's "Turn on".
    pub fn tray_set_history(&mut self, on: bool) {
        self.tray_core(move |core| {
            core.update_settings(SettingsPatch {
                clipboard_history: Some(on),
                ..SettingsPatch::default()
            })
            .map(drop)
        });
    }

    // --- Drops ----------------------------------------------------------------------------------

    /// Files dropped on the panel: stage each into the active lane (Unsorted under All), then
    /// show the Shelf. One failure skips that file (TRY-11).
    pub fn tray_drop_files(&mut self, paths: Vec<PathBuf>) {
        self.tray_ui.dropping = false;
        if paths.is_empty() {
            return;
        }
        let lane = self.tray_ui.lane.drop_lane();
        self.tray_task(
            move |core| {
                let staged = paths
                    .iter()
                    .filter(|p| {
                        let name = p.file_name().map(|n| n.to_string_lossy().to_string());
                        let mime = quickboard_core::mime::mime_guess_from_name(
                            name.as_deref().unwrap_or(""),
                        );
                        let label = label_for_file(name.as_deref().unwrap_or(""), Some(&mime));
                        core.tray_add_path(p, &label, lane.as_deref()).is_ok()
                    })
                    .count();
                Ok(staged)
            },
            |s, r, _| {
                if r.is_ok_and(|n| n > 0) {
                    s.tray_show_view(View::Shelf);
                }
            },
        );
    }

    /// Text dropped on the panel: one entry, labelled by its first line.
    pub fn tray_drop_text(&mut self, text: &str) {
        self.tray_ui.dropping = false;
        let value = text.trim().to_owned();
        if value.is_empty() {
            return;
        }
        let lane = self.tray_ui.lane.drop_lane();
        let label = label_for_text(&value);
        let url = starts_with_http(&value);
        self.tray_task(
            move |core| core.tray_add_text(&label, &value, url, lane.as_deref(), false),
            |s, r, _| {
                if r.is_ok() {
                    s.tray_show_view(View::Shelf);
                }
            },
        );
        self.tray_show_view(View::Shelf);
    }

    // --- Commit ---------------------------------------------------------------------------------

    /// "Save … to board": hand the entries to the main window's commit sheet, prefilled with
    /// the lane's name as the Category (CMT-11).
    pub fn tray_save_to_board(&mut self, tx: &mut Tx) {
        let (ids, _) = self.tray_save_ids();
        if ids.is_empty() {
            return;
        }
        let category = match &self.tray_ui.lane {
            Lane::Named(n) => n.clone(),
            _ => String::new(),
        };
        self.open_commit(ids, category, tx);
    }

    // --- Plumbing -------------------------------------------------------------------------------

    /// Show a notice for 3.2 s, replacing any other in place (TRY-13).
    pub fn tray_notice(&mut self, text: &str, undo: Option<Undo>, tx: &mut Tx) {
        self.tray_ui.notices += 1;
        self.tray_ui.notice = Some(Notice {
            text: text.to_owned(),
            undo,
            until: None,
            id: self.tray_ui.notices,
        });
        tx.request_poll();
    }

    /// A core write off the UI thread; a failure goes to the status line.
    pub fn tray_core(
        &self,
        f: impl FnOnce(&quickboard_core::Core) -> Result<(), String> + Send + 'static,
    ) {
        self.tray_task(f, |s, r, _| {
            if let Err(e) = r {
                s.status = Some(format!("Tray: {e}"));
            }
        });
    }

    /// Run `f` against core on a Rune task, then `done` with its result on the UI thread.
    pub fn tray_task<T: Send + 'static>(
        &self,
        f: impl FnOnce(&quickboard_core::Core) -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut AppState, Result<T, String>, &mut Tx) + Send + 'static,
    ) {
        let Some(core) = self.core.clone() else {
            return;
        };
        let handle = self.handle.clone();
        let spawned = rune::task::spawn("quickboard-tray", move || {
            let r = f(&core);
            handle.update(move |s, tx| {
                // The result of something the user did in the Tray: animate it.
                tx.animated();
                done(s, r, tx)
            });
        });
        if let Err(e) = spawned {
            let handle = self.handle.clone();
            handle.update(move |s, _| s.status = Some(format!("Tray: {e}")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_for_drops_follow_the_tray() {
        assert_eq!(label_for_file("photo.png", Some("image/png")), "photo.png");
        assert_eq!(label_for_file("", Some("image/png")), "Image");
        assert_eq!(label_for_file("", None), "File");
        assert_eq!(
            label_for_file("0123456789abcdef0123456789abcdef.jpg", None),
            "Image"
        );
        assert_eq!(label_for_text("one\ntwo"), "one");
        assert_eq!(label_for_text(&"x".repeat(60)).len(), 48);
        assert!(starts_with_http("HTTPS://x"));
        assert!(!starts_with_http("ftp://x"));
    }

    #[test]
    fn lanes_filter_and_pick_where_drops_land() {
        let e = |lane: Option<&str>| TrayEntry {
            id: "e".into(),
            kind: EntryKind::Text,
            label: "x".into(),
            item_id: None,
            value: None,
            is_url: false,
            mime: None,
            filename: None,
            size: None,
            lane: lane.map(str::to_owned),
            transient: false,
        };
        assert!(Lane::All.matches(&e(Some("Trip"))));
        assert!(Lane::Unsorted.matches(&e(None)));
        assert!(!Lane::Unsorted.matches(&e(Some("Trip"))));
        assert!(Lane::Named("Trip".into()).matches(&e(Some("Trip"))));
        assert_eq!(Lane::Unsorted.drop_lane(), None);
        assert_eq!(
            Lane::Named("Trip".into()).drop_lane().as_deref(),
            Some("Trip")
        );
        let mut img = e(None);
        img.kind = EntryKind::File;
        img.filename = Some("a.JPG".into());
        assert!(is_image_entry(&img));
        assert!(committable(&img));
    }
}
