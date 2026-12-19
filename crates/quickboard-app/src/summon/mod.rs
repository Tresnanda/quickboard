//! The Summon panel (M3): search, scope chips, recent and filtered rows, recent copies, and
//! the paste, copy, save and stage actions, ported from v0.2.5's `SummonPanel.tsx`.
//!
//! Search, filtering and ordering are core's (`quickboard_core::search`). Everything that can
//! block (core's lock, Touch ID, the pasteboard) runs on a Rune task and lands back through
//! `AppHandle::update`; the panel never waits on it.

pub mod view;

use quickboard_core::appearance::{AppearancePatch, OwnerKind};
use quickboard_core::search::{self, SummonQuery, SummonResults};
use quickboard_core::{Clip, Item, Kind, UNCATEGORIZED};
use rune::{Key, KeyEvent, TextEdit, Tx};

use crate::state::AppState;

/// Footer messages (SUM-26), word for word.
pub mod copy {
    pub const COPIED: &str = "Copied";
    pub const COPY_FAILED: &str = "Couldn't copy";
    pub const ADDED_TO_TRAY: &str = "Added to tray";
    pub const SAVED: &str = "Saved to board";
    pub const SAVE_FAILED: &str = "Couldn't save";
    /// `AUTH_FAIL_MESSAGE` (`src/lib/confidential-errors.ts`).
    pub const UNLOCK_FAILED: &str = "Couldn't unlock. Try again";
    pub const PLACEHOLDER: &str = "Summon, or paste to save…";
}

/// How long a footer message shows (SUM-26: 1500 ms).
pub const FLASH_SECONDS: f64 = 1.5;
/// PgUp / PgDn step (SUM-19).
const PAGE: usize = 5;
/// Saved labels take the first line, cut to this many characters (`save()`).
const SAVE_LABEL_CHARS: usize = 50;
/// Staged text labels are cut shorter (`stage()`).
const STAGE_LABEL_CHARS: usize = 40;

/// The footer's message and when it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Flash {
    pub text: String,
    /// Seconds on the app's poll clock; set by the first poll after the message appears, so
    /// it doesn't matter which window's handler raised it.
    pub until: Option<f64>,
    /// Bumped per message, so a new message replaces the old one's element (and replays its
    /// entrance) even when the text repeats.
    pub id: u64,
}

/// Where the card's entrance stands after an open ([`Summon::entrance`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entrance {
    /// Opened; the window's reveal frame is still to come.
    Due,
    /// Remount on the next poll.
    Armed,
    Played,
}

/// The panel's own state; core data lives in [`crate::state::Board`].
pub struct Summon {
    pub query: TextEdit,
    /// The highlighted row.
    pub idx: usize,
    /// Scope: an Environment id, then a Category name within it.
    pub scope_env: Option<String>,
    pub scope_cat: Option<String>,
    pub flash: Option<Flash>,
    flashes: u64,
    /// Bumped on every open, so matched flights (selection, scope pill) never glide across opens.
    pub generation: u64,
    /// The card's key, bumped a frame after each open so the card remounts and its entrance plays
    /// (SUM-06). Showing a hidden window is a settling commit that lands every animation, so the
    /// remount waits for the frame after the reveal; until then the card draws transparent.
    pub entrance: u64,
    pub entrance_stage: Entrance,
    /// Hover selects only after a real pointer move since the last key (SUM-18).
    pub pointer_moved: bool,
    last_pointer: Option<(f32, f32)>,
    /// An action is in flight; further picks wait (`busy` in the TS panel).
    pub busy: bool,
}

impl Default for Summon {
    fn default() -> Self {
        let mut query = TextEdit::new("");
        query.focused = true;
        Summon {
            query,
            idx: 0,
            scope_env: None,
            scope_cat: None,
            flash: None,
            flashes: 0,
            generation: 0,
            entrance: 0,
            entrance_stage: Entrance::Played,
            pointer_moved: false,
            last_pointer: None,
            busy: false,
        }
    }
}

impl Summon {
    /// A fresh session (every `summon:open`): empty query, first row, no scope or message.
    pub fn reset(&mut self) {
        self.query.clear();
        self.query.focused = true;
        self.idx = 0;
        self.scope_env = None;
        self.scope_cat = None;
        self.flash = None;
        self.pointer_moved = false;
        self.last_pointer = None;
        self.busy = false;
        self.generation += 1;
        self.entrance_stage = Entrance::Due;
    }

    pub fn query_text(&self) -> &str {
        self.query.text.as_str()
    }

    fn set_flash(&mut self, text: &str) {
        self.flashes += 1;
        self.flash = Some(Flash {
            text: text.to_owned(),
            until: None,
            id: self.flashes,
        });
    }

    /// A pointer move over the panel: the first one after open only calibrates (the panel
    /// appearing under a still cursor sends one), later ones that move count (SUM-18).
    pub fn pointer_at(&mut self, x: f32, y: f32) {
        match self.last_pointer {
            None => self.last_pointer = Some((x, y)),
            Some(last) if last != (x, y) => {
                self.last_pointer = Some((x, y));
                self.pointer_moved = true;
            }
            Some(_) => {}
        }
    }
}

/// One listed row.
#[derive(Clone, Copy, Debug)]
pub enum Row<'a> {
    Item(&'a Item),
    Clip(&'a Clip),
}

impl Row<'_> {
    /// The element key tests and agents find the row by.
    pub fn key(&self) -> String {
        match self {
            Row::Item(i) => format!("item-{}", i.id),
            Row::Clip(c) => format!("clip-{}", c.id),
        }
    }
}

/// What the panel lists now.
pub fn results(s: &AppState) -> SummonResults<'_> {
    search::summon(
        &s.board.items,
        &s.board.clips,
        &SummonQuery {
            text: s.summon.query_text(),
            environment_id: s.summon.scope_env.as_deref(),
            category: s.summon.scope_cat.as_deref(),
        },
    )
}

/// The rows in order: board Items, then recent copies.
pub fn rows<'a>(r: &SummonResults<'a>) -> Vec<Row<'a>> {
    r.items
        .iter()
        .map(|i| Row::Item(i))
        .chain(r.clips.iter().map(|c| Row::Clip(c)))
        .collect()
}

/// An Item's content type: the appearance's explicit one, else derived like `content-type.ts`
/// (image files by mime or extension; text is a note, since the panel has no value to sniff).
pub fn content_type(s: &AppState, item: &Item) -> String {
    if let Some(t) = s
        .board
        .appearance
        .get(&item.id)
        .and_then(|a| a.content_type.clone())
    {
        return t;
    }
    match item.kind {
        Kind::File if is_image_file(item) => "image".into(),
        Kind::File => "file".into(),
        Kind::Text => "note".into(),
    }
}

const IMAGE_EXT: [&str; 11] = [
    "png", "jpg", "jpeg", "gif", "webp", "heic", "heif", "svg", "bmp", "avif", "tiff",
];

/// A file Item holding an image, by stored mime or, for Confidential files, by extension.
pub fn is_image_file(item: &Item) -> bool {
    if item.kind != Kind::File {
        return false;
    }
    if let Some(m) = &item.mime {
        return m.starts_with("image/");
    }
    item.label.rsplit_once('.').is_some_and(|(stem, ext)| {
        !stem.is_empty() && IMAGE_EXT.contains(&ext.to_lowercase().as_str())
    })
}

/// `^https?://\S+$`, case-insensitive (`save()`'s link test).
pub fn is_http_url(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"));
    rest.is_some_and(|r| !r.is_empty() && !r.chars().any(char::is_whitespace))
}

/// The first line of `value`, cut to `n` characters, or "Note".
fn first_line_label(value: &str, n: usize) -> String {
    let line: String = value
        .split('\n')
        .next()
        .unwrap_or("")
        .chars()
        .take(n)
        .collect();
    if line.is_empty() {
        "Note".into()
    } else {
        line
    }
}

/// A deliberate dismissal of the Touch ID prompt (`isAuthCancel`): only `UserCanceled`, not
/// the app or system tearing it down.
pub fn is_auth_cancel(err: &str) -> bool {
    err.to_ascii_lowercase().contains("usercanceled")
}

impl AppState {
    // --- Keys --------------------------------------------------------------------------------

    /// Summon's keys (SUM-19 and the actions), ahead of the search field like the TS
    /// `onKeyDown`, so Home/End and the arrows move the selection, not the caret.
    pub fn summon_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let m = ev.mods;
        let ctrl_char = |c: char| {
            m.ctrl
                && match &ev.key {
                    Key::Command(k) => k.eq_ignore_ascii_case(&c),
                    Key::Text(t) => t.eq_ignore_ascii_case(&c.to_string()),
                    _ => false,
                }
        };
        let rows = rows(&results(self)).len();
        match &ev.key {
            Key::Escape => self.hide_summon(),
            Key::Tab => self.summon_stage(tx),
            Key::Enter if m.cmd || m.ctrl => self.summon_save_highlighted(tx),
            Key::Command(c) if c.eq_ignore_ascii_case(&'c') => self.summon_copy(tx),
            _ if ctrl_char('c') => self.summon_copy(tx),
            Key::Down if m.cmd && !m.ctrl_only() => self.summon_jump(rows.saturating_sub(1), tx),
            Key::Up if m.cmd && !m.ctrl_only() => self.summon_jump(0, tx),
            Key::Down => self.summon_move(1, tx),
            Key::Up => self.summon_move(-1, tx),
            _ if ctrl_char('n') => self.summon_move(1, tx),
            _ if ctrl_char('p') => self.summon_move(-1, tx),
            Key::Home => self.summon_jump(0, tx),
            Key::End => self.summon_jump(rows.saturating_sub(1), tx),
            Key::PageDown => self.summon_jump_by(PAGE as isize, tx),
            Key::PageUp => self.summon_jump_by(-(PAGE as isize), tx),
            Key::Enter => {
                if rows > 0 {
                    self.summon_pick(self.summon.idx, tx);
                } else {
                    self.summon_save(tx);
                }
            }
            _ => return false,
        }
        true
    }

    fn summon_select(&mut self, idx: usize, tx: &mut Tx) {
        self.summon.idx = idx;
        self.summon.pointer_moved = false;
        let r = results(self);
        if let Some(row) = rows(&r).get(idx) {
            tx.scroll_into_view(row.key());
        }
    }

    /// ↓/↑, ⌃N/⌃P: one row, wrapping around.
    fn summon_move(&mut self, dir: isize, tx: &mut Tx) {
        let n = rows(&results(self)).len() as isize;
        if n == 0 {
            return;
        }
        let idx = (self.summon.idx as isize + dir).rem_euclid(n) as usize;
        self.summon_select(idx, tx);
    }

    /// Home/End, ⌘↑/⌘↓: to an end, clamped.
    fn summon_jump(&mut self, idx: usize, tx: &mut Tx) {
        let n = rows(&results(self)).len();
        if n == 0 {
            return;
        }
        self.summon_select(idx.min(n - 1), tx);
    }

    /// PgUp/PgDn: five rows, clamped.
    fn summon_jump_by(&mut self, by: isize, tx: &mut Tx) {
        let n = rows(&results(self)).len() as isize;
        if n == 0 {
            return;
        }
        let idx = (self.summon.idx as isize + by).clamp(0, n - 1) as usize;
        self.summon_select(idx, tx);
    }

    /// The pointer entered row `idx`: it selects only after a real move (SUM-18).
    pub fn summon_hover(&mut self, idx: usize) {
        if self.summon.pointer_moved {
            self.summon.idx = idx;
        }
    }

    /// The query changed: back to the first row, hover frozen until the pointer moves.
    pub fn summon_query_changed(&mut self) {
        self.summon.idx = 0;
        self.summon.pointer_moved = false;
    }

    // --- Scope (SUM-09, SUM-10) ---------------------------------------------------------------

    /// Drill into an Environment (by id), or back out to every Environment.
    pub fn summon_scope_env(&mut self, env: Option<String>) {
        self.summon.scope_env = env;
        self.summon.scope_cat = None;
        self.summon.idx = 0;
    }

    pub fn summon_scope_category(&mut self, category: Option<String>) {
        self.summon.scope_cat = category;
        self.summon.idx = 0;
    }

    /// Drop a scope whose Environment or Category no longer exists, and keep the selection on a
    /// row (the TS panel's effects).
    pub fn summon_fix_scope(&mut self) {
        if let Some(env) = &self.summon.scope_env {
            if !self.board.environments.iter().any(|e| &e.id == env) {
                self.summon_scope_env(None);
            }
        }
        if let Some(cat) = &self.summon.scope_cat {
            let cats =
                search::scope_categories(&self.board.items, self.summon.scope_env.as_deref());
            if !cats.contains(cat) {
                self.summon_scope_category(None);
            }
        }
        if self.summon.idx >= rows(&results(self)).len() {
            self.summon.idx = 0;
        }
    }

    // --- Footer messages -----------------------------------------------------------------------

    /// Show `text` in the footer for [`FLASH_SECONDS`]. Each message gets its full time (the
    /// TS panel's timers weren't cleared, so a second message could be cut short).
    pub fn summon_flash(&mut self, text: &str, tx: &mut Tx) {
        self.summon.set_flash(text);
        // Copies and saves land from a task: the flash plays in the Summon window anyway.
        self.cause.ask(crate::motion::Win::Summon);
        tx.request_poll();
        tx.wake_after(std::time::Duration::from_secs_f64(FLASH_SECONDS));
    }

    /// The app's poll: start a new message's clock, clear one whose time is up. True when
    /// something changed.
    pub fn summon_poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let entered = match self.summon.entrance_stage {
            Entrance::Due if self.summon_open => {
                // This poll can run in the reveal's own frame: wait one more.
                self.summon.entrance_stage = Entrance::Armed;
                tx.wake_at(now);
                false
            }
            Entrance::Armed => {
                self.summon.entrance_stage = Entrance::Played;
                self.summon.entrance += 1;
                true
            }
            _ => false,
        };
        let Some(flash) = &mut self.summon.flash else {
            return entered;
        };
        let cleared = match flash.until {
            None => {
                flash.until = Some(now + FLASH_SECONDS);
                tx.wake_after(std::time::Duration::from_secs_f64(FLASH_SECONDS));
                false
            }
            Some(until) if now >= until => {
                self.summon.flash = None;
                self.cause.ask(crate::motion::Win::Summon);
                true
            }
            Some(_) => false,
        };
        entered || cleared
    }

    // --- Actions -----------------------------------------------------------------------------

    /// Enter or a click on row `idx` (SUM-32 to SUM-35).
    pub fn summon_pick(&mut self, idx: usize, tx: &mut Tx) {
        if self.summon.busy {
            return;
        }
        let r = results(self);
        let Some(row) = rows(&r).get(idx).copied() else {
            return;
        };
        match row {
            Row::Clip(c) => {
                let id = c.id.clone();
                self.summon_paste_clip(id);
            }
            Row::Item(item) if item.kind == Kind::File && !is_image_file(item) => {
                // A file can't paste as text: stage it to drag out of the Tray.
                let (id, label) = (item.id.clone(), item.label.clone());
                self.summon_stage_item(id, label, tx);
            }
            Row::Item(item) => {
                let image = item.kind == Kind::File;
                let id = item.id.clone();
                self.summon_paste_item(id, image);
            }
        }
    }

    /// Core puts the Item on the pasteboard (Touch ID first if it's Confidential), then the
    /// panel hides and ⌘V goes to the previous app. The panel stays up while the prompt is.
    fn summon_paste_item(&mut self, id: String, image: bool) {
        let Some(core) = self.core.clone() else {
            return;
        };
        self.summon.busy = true;
        self.pick_busy = true;
        let platform = self.launch.platform.clone();
        let handle = self.handle.clone();
        let target = self.paste_target;
        let spawned = rune::task::spawn("quickboard-summon-paste", move || {
            let copied = core.copy_item(&id, &*platform.authorizer, &*platform.pasteboard);
            handle.update(move |s, tx| {
                s.summon.busy = false;
                s.pick_busy = false;
                match copied {
                    Ok(()) => s.paste_after_copy(target),
                    // An image that won't paste goes to the Tray instead, cancel included (SUM-34).
                    Err(_) if image => {
                        let label = s.item_label(&id);
                        s.summon_stage_item(id, label, tx);
                    }
                    // A deliberate cancel dismisses; any other failure keeps the panel up and
                    // says why, so the person can try the unlock again (SUM-32, story 50).
                    Err(e) if is_auth_cancel(&e) => s.hide_summon(),
                    Err(e) => {
                        s.status = Some(format!("Couldn't copy: {e}"));
                        s.summon_flash(copy::UNLOCK_FAILED, tx);
                    }
                }
            });
        });
        if spawned.is_err() {
            self.summon.busy = false;
            self.pick_busy = false;
        }
    }

    /// A recent copy pastes like an Item; any failure just dismisses (SUM-33).
    fn summon_paste_clip(&mut self, id: String) {
        let Some(core) = self.core.clone() else {
            return;
        };
        self.summon.busy = true;
        let platform = self.launch.platform.clone();
        let handle = self.handle.clone();
        let target = self.paste_target;
        let spawned = rune::task::spawn("quickboard-summon-clip", move || {
            let copied = core.copy_clip(&id, &*platform.pasteboard);
            handle.update(move |s, _| {
                s.summon.busy = false;
                match copied {
                    Ok(_) => s.paste_after_copy(target),
                    Err(e) => {
                        s.status = Some(format!("Couldn't paste: {e}"));
                        s.hide_summon();
                    }
                }
            });
        });
        if spawned.is_err() {
            self.summon.busy = false;
        }
    }

    fn item_label(&self, id: &str) -> String {
        self.board
            .items
            .iter()
            .find(|i| i.id == id)
            .map(|i| i.label.clone())
            .unwrap_or_default()
    }

    /// ⌘C: copy the highlighted text Item or clip and stay open (SUM-36). Files don't copy.
    pub fn summon_copy(&mut self, tx: &mut Tx) {
        let Some(core) = self.core.clone() else {
            return;
        };
        if self.summon.busy {
            return;
        }
        let r = results(self);
        let target = match rows(&r).get(self.summon.idx).copied() {
            Some(Row::Item(i)) if i.kind == Kind::Text => Ok(i.id.clone()),
            Some(Row::Clip(c)) => Err(c.id.clone()),
            _ => return,
        };
        self.summon.busy = true;
        self.pick_busy = true;
        let platform = self.launch.platform.clone();
        let handle = self.handle.clone();
        let spawned = rune::task::spawn("quickboard-summon-copy", move || {
            let copied = match &target {
                Ok(id) => core.copy_item(id, &*platform.authorizer, &*platform.pasteboard),
                Err(id) => core.copy_clip(id, &*platform.pasteboard).map(|_| ()),
            };
            handle.update(move |s, tx| {
                s.summon.busy = false;
                s.pick_busy = false;
                let text = if copied.is_ok() {
                    copy::COPIED
                } else {
                    copy::COPY_FAILED
                };
                s.summon_flash(text, tx);
            });
        });
        if spawned.is_err() {
            self.summon.busy = false;
            self.pick_busy = false;
            self.summon_flash(copy::COPY_FAILED, tx);
        }
    }

    /// ⌘↵: save the highlighted clip, else the typed text (SUM-37).
    pub fn summon_save_highlighted(&mut self, tx: &mut Tx) {
        let r = results(self);
        if let Some(Row::Clip(c)) = rows(&r).get(self.summon.idx).copied() {
            let (label, value, url) = (c.label.clone(), c.value.clone(), c.is_url);
            self.summon_save_value(label, value.unwrap_or_default(), url, false, tx);
        } else {
            self.summon_save(tx);
        }
    }

    /// Save the typed text as an Item in the default Environment, Uncategorized (SUM-37).
    pub fn summon_save(&mut self, tx: &mut Tx) {
        let value = self.summon.query_text().trim().to_owned();
        let label = first_line_label(&value, SAVE_LABEL_CHARS);
        let url = is_http_url(&value);
        self.summon_save_value(label, value, url, true, tx);
    }

    fn summon_save_value(
        &mut self,
        label: String,
        value: String,
        url: bool,
        clear_query: bool,
        tx: &mut Tx,
    ) {
        let value = value.trim().to_owned();
        let Some(core) = self.core.clone() else {
            return;
        };
        if value.is_empty() || self.summon.busy {
            return;
        }
        self.summon.busy = true;
        let environment = self
            .board
            .settings
            .default_environment
            .clone()
            .unwrap_or_else(|| "Personal".into());
        let handle = self.handle.clone();
        let spawned = rune::task::spawn("quickboard-summon-save", move || {
            let saved = core
                .add_text_item(&label, UNCATEGORIZED, &environment, false, &value)
                .and_then(|id| {
                    let patch = AppearancePatch {
                        content_type: Some(Some(if url { "link" } else { "note" }.into())),
                        ..AppearancePatch::default()
                    };
                    core.set_appearance(OwnerKind::Item, &id, &patch)
                });
            handle.update(move |s, tx| {
                s.summon.busy = false;
                match saved {
                    Ok(()) => {
                        if clear_query {
                            s.summon.query.clear();
                            s.summon.idx = 0;
                        }
                        s.summon_flash(copy::SAVED, tx);
                    }
                    Err(e) => {
                        s.status = Some(format!("Couldn't save: {e}"));
                        s.summon_flash(copy::SAVE_FAILED, tx);
                    }
                }
            });
        });
        if spawned.is_err() {
            self.summon.busy = false;
            self.summon_flash(copy::SAVE_FAILED, tx);
        }
    }

    /// Tab: stage the highlighted row, else the typed text, to the Tray (SUM-38).
    pub fn summon_stage(&mut self, tx: &mut Tx) {
        let r = results(self);
        match rows(&r).get(self.summon.idx).copied() {
            Some(Row::Item(i)) => {
                let (id, label) = (i.id.clone(), i.label.clone());
                self.summon_stage_item(id, label, tx);
            }
            Some(Row::Clip(c)) => {
                let id = c.id.clone();
                self.summon_to_tray(
                    move |core| core.tray_add_clip(&id, None, false).map(drop),
                    tx,
                );
            }
            None => {
                let value = self.summon.query_text().trim().to_owned();
                if value.is_empty() {
                    return;
                }
                self.summon.query.clear();
                self.summon.idx = 0;
                let label = first_line_label(&value, STAGE_LABEL_CHARS);
                let url = is_http_url(&value);
                self.summon_to_tray(
                    move |core| {
                        core.tray_add_text(&label, &value, url, None, false)
                            .map(drop)
                    },
                    tx,
                );
            }
        }
    }

    fn summon_stage_item(&mut self, id: String, label: String, tx: &mut Tx) {
        self.summon_to_tray(move |core| core.tray_add_item(&id, &label).map(drop), tx);
    }

    /// Add to the Tray off the UI thread, show the Tray, say so in the footer.
    fn summon_to_tray(
        &mut self,
        add: impl FnOnce(&quickboard_core::Core) -> Result<(), String> + Send + 'static,
        tx: &mut Tx,
    ) {
        let Some(core) = self.core.clone() else {
            return;
        };
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-summon-stage", move || {
            if let Err(e) = add(&core) {
                handle.update(move |s, _| s.status = Some(format!("Couldn't stage: {e}")));
            }
        });
        if !self.tray_open {
            self.show_tray_behind_summon();
        }
        self.summon_flash(copy::ADDED_TO_TRAY, tx);
    }
}

trait ModsExt {
    /// Physical Control without the primary modifier (macOS ⌃, which isn't ⌘).
    fn ctrl_only(&self) -> bool;
}

impl ModsExt for rune::Mods {
    fn ctrl_only(&self) -> bool {
        self.ctrl && cfg!(target_os = "macos") && !self.logo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_labels_and_cancels() {
        assert!(is_http_url("https://example.com/x"));
        assert!(is_http_url("HTTP://EXAMPLE.COM"));
        assert!(!is_http_url("https://example.com x"));
        assert!(!is_http_url("example.com"));
        assert!(!is_http_url("https://"));
        assert_eq!(first_line_label("one\ntwo", 50), "one");
        assert_eq!(first_line_label("", 50), "Note");
        assert_eq!(first_line_label(&"x".repeat(60), 50).len(), 50);
        assert!(is_auth_cancel("biometric auth failed: UserCanceled"));
        assert!(!is_auth_cancel("biometric auth failed: SystemCanceled"));
    }
}
