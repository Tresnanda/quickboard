//! The commit sheet, "Save to board" (CMT-01 to CMT-11, `CommitSheet.tsx`): the staged entries
//! with one Environment and Category for the lot and an editable title each, committed in one
//! core transaction (`Core::tray_commit`: every Item is added and its entry removed, or
//! nothing is). It lives in the main window; the Tray hands entries to it with
//! [`AppState::open_commit`], which hides the Tray at once and raises the board (TRY-04).
//!
//! Keys: `commit-sheet`, `commit-scrim`, `commit-env`, `commit-category`, `commit-title-<id>`,
//! `commit-skip-<id>`, `commit-row-<id>`, `commit-save`, `commit-close`, `commit-suggest-<n>`.

use std::collections::{BTreeSet, HashMap};

use quickboard_core::{CommitEntry, EntryKind, TrayEntry};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::tray::{icon as ic, sheet as t, text as tt};
use quickboard_theme::{radius, shadow as sh, space, Icon};
use rune::{col, el, row, text, text_input, Anim, El, Key, KeyEvent, TextEdit, Transition, Tx};

use super::{committable, is_image_entry};
use crate::motion::Motion;
use crate::state::{AppState, Page};
use crate::style::{color, font, icon, shadow};

/// Which combobox shows its suggestions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Environment,
    Category,
}

/// The sheet's state while it's open.
pub struct CommitSheet {
    /// The entries handed over; empty means every committable one.
    pub ids: Vec<String>,
    pub environment: TextEdit,
    pub category: TextEdit,
    pub titles: HashMap<String, TextEdit>,
    pub skipped: BTreeSet<String>,
    pub busy: bool,
    pub done: bool,
    /// Which field lists suggestions, and the highlighted one.
    pub suggest: Option<Field>,
    pub suggest_idx: Option<usize>,
    /// After a commit: close at this poll time (CMT-09: 520 ms).
    pub close_at: Option<f64>,
    close_due: bool,
    /// Removed at this poll time (kept for API symmetry; the sheet closes by unmounting).
    pub closed_at: Option<f64>,
    /// The last commit's error, for tests and the status line.
    pub error: Option<String>,
    /// Polls since it opened. The sheet mounts on the second: when the main window was hidden,
    /// its reveal is a settling commit that would land the entrance (as the Tray card's stage).
    pub reveal: u8,
}

/// A staged entry's content type (`detectType`).
pub fn content_type(e: &TrayEntry) -> &'static str {
    match e.kind {
        EntryKind::File if is_image_entry(e) => "image",
        EntryKind::File => "file",
        _ if e.is_url => "link",
        _ => "note",
    }
}

/// The 1 pt border every bordered box here has. CSS lays it out around the padding; Rune draws
/// it inside, so each padding grows by it.
const EDGE: f32 = 1.0;

fn type_label(t: &str) -> &'static str {
    match t {
        "link" => "Link",
        "image" => "Image",
        "file" => "File",
        "code" => "Code",
        _ => "Note",
    }
}

fn type_icon(t: &str) -> Icon {
    match t {
        "link" => Icon::Link,
        "image" => Icon::Image,
        "file" => Icon::FileText,
        _ => Icon::StickyNote,
    }
}

const IMAGE_SUFFIXES: [&str; 13] = [
    ".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".bmp", ".tif", ".tiff", ".heic", ".avif",
    ".heif", ".jfif",
];

/// A clean default title (`defaultTitle`): extensions stripped, random-looking image names
/// replaced by "Image N".
pub fn default_title(e: &TrayEntry, idx: usize) -> String {
    let t = content_type(e);
    let raw = e.label.trim();
    let looks_random = raw.chars().count() > 20 && !raw.chars().any(char::is_whitespace);
    if t == "image" && (raw.is_empty() || looks_random) {
        return format!("Image {}", idx + 1);
    }
    let lower = raw.to_ascii_lowercase();
    let mut base = raw;
    if let Some(sfx) = IMAGE_SUFFIXES.iter().find(|s| lower.ends_with(*s)) {
        base = &raw[..raw.len() - sfx.len()];
    } else if let Some((stem, ext)) = raw.rsplit_once('.') {
        if (1..=5).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric()) {
            base = stem;
        }
    }
    let base = base.trim();
    if base.is_empty() {
        return match t {
            "note" => "Note".into(),
            "link" => "Link".into(),
            "image" => format!("Image {}", idx + 1),
            _ => "File".into(),
        };
    }
    base.to_owned()
}

impl CommitSheet {
    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        if self.reveal < 2 {
            self.reveal += 1;
            if self.reveal == 2 {
                return true;
            }
            tx.wake_at(now);
        }
        if self.close_due && self.close_at.is_none() {
            self.close_at = Some(now + t::CLOSE_AFTER);
            tx.wake_at(now + t::CLOSE_AFTER);
        }
        false
    }

    fn edit(&mut self, f: Field) -> &mut TextEdit {
        match f {
            Field::Environment => &mut self.environment,
            Field::Category => &mut self.category,
        }
    }
}

impl AppState {
    /// The entries the sheet lists now.
    pub fn commit_pending(&self) -> Vec<&TrayEntry> {
        let Some(sheet) = &self.tray_ui.commit else {
            return Vec::new();
        };
        self.board
            .tray
            .iter()
            .filter(|e| committable(e))
            .filter(|e| sheet.ids.is_empty() || sheet.ids.contains(&e.id))
            .collect()
    }

    /// Open the sheet on entries `ids` (empty: everything staged) with `category` prefilled:
    /// the Tray hides at once and the board comes forward (CMT-11).
    pub fn open_commit(&mut self, ids: Vec<String>, category: String, tx: &mut Tx) {
        let environment = self
            .board
            .settings
            .default_environment
            .clone()
            .filter(|e| self.board.environments.iter().any(|x| &x.name == e))
            .unwrap_or_else(|| "Personal".into());
        let mut sheet = CommitSheet {
            ids,
            environment: TextEdit::new(&environment),
            category: TextEdit::new(&category),
            titles: HashMap::new(),
            skipped: BTreeSet::new(),
            busy: false,
            done: false,
            suggest: None,
            suggest_idx: None,
            close_at: None,
            close_due: false,
            closed_at: None,
            error: None,
            reveal: 0,
        };
        let pending: Vec<TrayEntry> = self
            .board
            .tray
            .iter()
            .filter(|e| committable(e))
            .filter(|e| sheet.ids.is_empty() || sheet.ids.contains(&e.id))
            .cloned()
            .collect();
        for (i, e) in pending.iter().enumerate() {
            sheet
                .titles
                .insert(e.id.clone(), TextEdit::new(default_title(e, i)));
        }
        self.tray_ui.commit = Some(sheet);
        if self.tray_open {
            self.tray_hide_now();
        }
        self.open_board(Page::Board);
        // The tap was in the Tray, so the main window's commit has no input of its own.
        tx.animated();
        tx.request_poll();
    }

    /// Close the sheet: a cancel drops the transient entries a clip's Save made (CMT-10).
    pub fn close_commit(&mut self) {
        let Some(sheet) = &self.tray_ui.commit else {
            return;
        };
        if !sheet.done {
            let transient: Vec<String> = self
                .commit_pending()
                .iter()
                .filter(|e| e.transient)
                .map(|e| e.id.clone())
                .collect();
            if !transient.is_empty() {
                self.tray_core(move |core| core.tray_discard(&transient));
            }
        }
        self.tray_ui.commit = None;
    }

    /// The board changed: close when nothing is left to commit (and nothing is in flight), or
    /// at the end of a successful commit's 520 ms.
    pub fn commit_board_changed(&mut self) {
        let Some(sheet) = &self.tray_ui.commit else {
            return;
        };
        if !sheet.busy && !sheet.done && self.commit_pending().is_empty() {
            self.tray_ui.commit = None;
        }
    }

    fn commit_title(&self, e: &TrayEntry, idx: usize) -> String {
        self.tray_ui
            .commit
            .as_ref()
            .and_then(|s| s.titles.get(&e.id))
            .map(|t| t.text.to_string())
            .unwrap_or_else(|| default_title(e, idx))
    }

    /// Whether Save can run: something included, an Environment and a Category, and a title on
    /// every included entry.
    pub fn commit_can_submit(&self) -> bool {
        let Some(sheet) = &self.tray_ui.commit else {
            return false;
        };
        let pending = self.commit_pending();
        pending.iter().any(|e| !sheet.skipped.contains(&e.id))
            && !sheet.environment.text.trim().is_empty()
            && !sheet.category.text.trim().is_empty()
            && pending.iter().enumerate().all(|(i, e)| {
                sheet.skipped.contains(&e.id) || !self.commit_title(e, i).trim().is_empty()
            })
    }

    /// Save: one transaction in core (CMT-09).
    pub fn commit_submit(&mut self, tx: &mut Tx) {
        if !self.commit_can_submit() || self.tray_ui.commit.as_ref().is_some_and(|s| s.busy) {
            return;
        }
        let pending: Vec<TrayEntry> = self.commit_pending().into_iter().cloned().collect();
        let Some(sheet) = &self.tray_ui.commit else {
            return;
        };
        let entries: Vec<CommitEntry> = pending
            .iter()
            .enumerate()
            .filter(|(_, e)| !sheet.skipped.contains(&e.id))
            .map(|(i, e)| CommitEntry {
                id: e.id.clone(),
                title: self.commit_title(e, i).trim().to_owned(),
                content_type: Some(content_type(e).to_owned()),
            })
            .collect();
        let env = sheet.environment.text.trim().to_owned();
        let cat = sheet.category.text.trim().to_owned();
        if let Some(sheet) = &mut self.tray_ui.commit {
            sheet.busy = true;
            sheet.suggest = None;
        }
        tx.blur();
        self.tray_task(
            move |core| core.tray_commit(&entries, &env, &cat),
            |s, r, tx| {
                let Some(sheet) = &mut s.tray_ui.commit else {
                    return;
                };
                sheet.busy = false;
                match r {
                    Ok(ids) if !ids.is_empty() => {
                        sheet.done = true;
                        sheet.close_due = true;
                        let n = ids.len();
                        s.status = Some(format!(
                            "{n} item{} added to your board",
                            if n > 1 { "s" } else { "" }
                        ));
                        tx.request_poll();
                    }
                    Ok(_) => {
                        sheet.error = Some("Couldn't add to board".into());
                        s.status = Some("Couldn't add to board".into());
                    }
                    Err(e) => {
                        sheet.error = Some(e.clone());
                        s.status = Some(e);
                    }
                }
            },
        );
    }

    /// The poll after a successful commit: close once its 520 ms are up.
    pub fn commit_poll(&mut self, now: f64) -> bool {
        if self
            .tray_ui
            .commit
            .as_ref()
            .and_then(|s| s.close_at)
            .is_some_and(|t| now >= t)
        {
            self.tray_ui.commit = None;
            return true;
        }
        false
    }

    pub fn commit_toggle_skip(&mut self, id: &str) {
        if let Some(sheet) = &mut self.tray_ui.commit {
            if !sheet.skipped.remove(id) {
                sheet.skipped.insert(id.to_owned());
            }
        }
    }

    /// The suggestions a field lists: existing names containing what's typed, not equal to it.
    pub fn commit_suggestions(&self, f: Field) -> Vec<String> {
        let Some(sheet) = &self.tray_ui.commit else {
            return Vec::new();
        };
        let options: Vec<String> = match f {
            Field::Environment => self
                .board
                .environments
                .iter()
                .map(|e| e.name.clone())
                .collect(),
            Field::Category => {
                let env = sheet.environment.text.trim();
                self.board
                    .items
                    .iter()
                    .filter(|i| i.environment == env)
                    .map(|i| i.category.clone())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect()
            }
        };
        let typed = match f {
            Field::Environment => &sheet.environment.text,
            Field::Category => &sheet.category.text,
        }
        .trim()
        .to_lowercase();
        options
            .into_iter()
            .filter(|o| {
                let l = o.to_lowercase();
                l.contains(&typed) && l != typed
            })
            .collect()
    }

    fn commit_choose(&mut self, f: Field, value: String) {
        if let Some(sheet) = &mut self.tray_ui.commit {
            *sheet.edit(f) = TextEdit::new(&value);
            sheet.edit(f).focused = true;
            sheet.suggest = None;
            sheet.suggest_idx = None;
        }
    }

    /// The combobox keys (`Combobox.tsx`): ↓/↑ move through suggestions, Enter picks, Escape
    /// closes the list.
    fn commit_field_key(&mut self, f: Field, ev: &KeyEvent) -> bool {
        let options = self.commit_suggestions(f);
        let Some(sheet) = &mut self.tray_ui.commit else {
            return false;
        };
        let showing = sheet.suggest == Some(f) && !options.is_empty();
        match ev.key {
            Key::Down if !showing => {
                sheet.suggest = Some(f);
                sheet.suggest_idx = None;
                true
            }
            Key::Down => {
                let n = options.len();
                sheet.suggest_idx = Some(sheet.suggest_idx.map_or(0, |i| (i + 1).min(n - 1)));
                true
            }
            Key::Up if showing => {
                sheet.suggest_idx = Some(sheet.suggest_idx.map_or(0, |i| i.saturating_sub(1)));
                true
            }
            Key::Enter if showing && sheet.suggest_idx.is_some() => {
                let v = options[sheet.suggest_idx.unwrap_or(0).min(options.len() - 1)].clone();
                self.commit_choose(f, v);
                true
            }
            Key::Escape if showing => {
                sheet.suggest = None;
                true
            }
            _ => false,
        }
    }
}

// --- View ----------------------------------------------------------------------------------

/// The sheet over the main window, when open: the scrim and the card.
pub fn sheet(s: &AppState, motion: Motion) -> Option<[El; 2]> {
    let sheet = s.tray_ui.commit.as_ref().filter(|c| c.reveal >= 2)?;
    let pending = s.commit_pending();
    let active = pending
        .iter()
        .filter(|e| !sheet.skipped.contains(&e.id))
        .count();
    let scrim_m = motion.part("CMT-01", 0);
    let scrim = el()
        .key("commit-scrim")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(color(overlay::SCRIM))
        .backdrop_blur(t::SCRIM_BLUR)
        .transition(Transition::opacity())
        .transition_motion(scrim_m.enter, scrim_m.exit)
        .on_press(|s: &mut AppState| s.close_commit());
    let card_m = motion.part("CMT-02", 0);
    let subtitle = format!(
        "{active} of {} staged {}",
        pending.len(),
        if pending.len() == 1 { "item" } else { "items" }
    );
    let card = col()
        .key("commit-sheet")
        .role("dialog")
        .label("Save to board")
        .w(t::WIDTH)
        .max_w_full()
        .padding(t::PAD + EDGE)
        .gap(t::GAP)
        .radius(radius::MODAL)
        .fill(color(t::FILL))
        .border(1.0, color(t::BORDER))
        .modal(true, |s: &mut AppState| s.close_commit())
        .on_escape(|s: &mut AppState, _tx: &mut Tx| s.close_commit())
        .transition(Transition::asymmetric(
            Transition::scale(0.93)
                .combined(Transition::offset(0.0, 12.0))
                .combined(Transition::opacity()),
            Transition::scale(0.97)
                .combined(Transition::offset(0.0, 6.0))
                .combined(Transition::opacity()),
        ))
        .transition_motion(card_m.enter, card_m.exit)
        .child(header(subtitle, motion))
        .child(fields(s, sheet, motion))
        .child(rows(s, sheet, &pending, motion))
        .child(save_button(s, sheet, active, motion));
    let centre = col()
        .key("commit-centre")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .padding(24.0)
        .justify_center()
        .items_center()
        .hover_passes_below()
        .child(shadow(card, sh::MODAL));
    Some([scrim, centre])
}

fn header(subtitle: String, motion: Motion) -> El {
    let (ts, tstroke) = ic::SHEET_TILE;
    let (cs, cstroke) = ic::SHEET_CLOSE;
    let close_press = motion.part("CMT-03", 0);
    row()
        .px(t::HEADER_PAD_X)
        .pt(t::HEADER_PAD_TOP)
        .pb(t::HEADER_PAD_BOTTOM)
        .gap(t::HEADER_GAP)
        .items_center()
        .child(
            row()
                .size(t::HEADER_TILE, t::HEADER_TILE)
                .radius(t::HEADER_TILE_RADIUS)
                .fill(color(c::INK))
                .justify_center()
                .items_center()
                .child(icon(Icon::Layers, ts, tstroke, c::ELEV)),
        )
        .child(
            col()
                .grow(1.0)
                .shrink()
                .child(
                    text("Save to board")
                        .role("heading")
                        .font(font(tt::SHEET_TITLE))
                        .color(color(c::INK)),
                )
                .child(
                    text(subtitle)
                        .key("commit-subtitle")
                        .font(font(tt::SHEET_SUBTITLE))
                        .color(color(c::FAINT)),
                ),
        )
        .child(
            row()
                .key("commit-close")
                .role("button")
                .label("Close")
                .size(t::CLOSE, t::CLOSE)
                .radius(radius::FULL)
                .justify_center()
                .items_center()
                .hover_fill(color(overlay::HOVER_STRONG))
                .hover_motion(Anim::INSTANT, Anim::INSTANT)
                .press_scale(0.96)
                .press_motion(close_press.enter, close_press.exit)
                .child(icon(Icon::X, cs, cstroke, c::FAINT).group_color(color(c::INK)))
                .hover_group()
                .on_press(|s: &mut AppState| s.close_commit()),
        )
}

fn inner_card(e: El) -> El {
    shadow(
        e.radius(radius::INNER)
            .fill(color(c::ELEV))
            .border(1.0, color(t::CARD_BORDER)),
        t::CARD_SHADOW,
    )
}

fn field(s: &AppState, sheet: &CommitSheet, f: Field, motion: Motion) -> El {
    let (label, key, placeholder, edit) = match f {
        Field::Environment => ("Environment", "commit-env", "Personal", &sheet.environment),
        Field::Category => ("Category", "commit-category", "Identity", &sheet.category),
    };
    let input = text_input(edit, font(quickboard_theme::typography::role::INPUT))
        .key(key)
        .label(label)
        .single_line()
        .w_full()
        .h(space::INPUT_HEIGHT)
        .px(space::INPUT_PADDING_X)
        .align_y(rune::Align::Center)
        .radius(radius::PILL)
        .fill(color(c::INPUT_BG))
        .border(1.0, color(c::BORDER))
        .color(color(c::INK))
        .caret_color(color(c::INK))
        .placeholder(placeholder, color(c::FAINTER))
        .spellcheck(false)
        .autocorrect(false)
        .on_edit(move |s: &mut AppState| {
            let sheet = s.tray_ui.commit.as_mut().expect("the sheet is open");
            match f {
                Field::Environment => &mut sheet.environment,
                Field::Category => &mut sheet.category,
            }
        })
        .on_input_change(move |s: &mut AppState, _| {
            if let Some(sheet) = &mut s.tray_ui.commit {
                sheet.suggest = Some(f);
                sheet.suggest_idx = None;
            }
        })
        .on_focus_change(move |s: &mut AppState, on, _tx: &mut Tx| {
            if let Some(sheet) = &mut s.tray_ui.commit {
                if on {
                    sheet.suggest = Some(f);
                } else if sheet.suggest == Some(f) {
                    sheet.suggest = None;
                }
            }
        })
        .on_key_preview(move |s: &mut AppState, ev, _tx| s.commit_field_key(f, ev));
    let mut wrap = col()
        .grow(1.0)
        .shrink()
        .w(0.0)
        .child(
            text(label)
                .mb(t::LABEL_GAP)
                .font(font(tt::SHEET_LABEL))
                .color(color(c::MUTED)),
        )
        .child(input);
    let options = s.commit_suggestions(f);
    if sheet.suggest == Some(f) && !options.is_empty() {
        let mut list = col()
            .key(format!("{key}-suggestions"))
            .role("listbox")
            .min_w(160.0)
            .max_h(t::SUGGEST_MAX_H)
            .padding(4.0 + EDGE)
            .radius(t::SUGGEST_RADIUS)
            .fill(color(c::ELEV))
            .border(1.0, color(c::HAIR))
            .anchored(
                key.to_owned(),
                rune::Side::Bottom,
                rune::Align::Start,
                t::SUGGEST_GAP,
            );
        for (i, o) in options.into_iter().enumerate() {
            let active = sheet.suggest_idx == Some(i);
            let v = o.clone();
            list = list.child(
                row()
                    .key(format!("commit-suggest-{i}"))
                    .role("option")
                    .label(o.clone())
                    .px(10.0)
                    .py(7.0)
                    .radius(radius::SM)
                    .fill(color(if active {
                        literal::OPTION_ACTIVE
                    } else {
                        quickboard_theme::Rgba::black(0.0)
                    }))
                    .hover_fill(color(literal::ROW_HOVER))
                    .keyboard_focus_only()
                    .child(
                        text(o)
                            .font(font(quickboard_theme::typography::role::INPUT))
                            .color(color(c::INK)),
                    )
                    .on_press(move |s: &mut AppState| s.commit_choose(f, v.clone())),
            );
        }
        wrap = wrap.child(shadow(list.scroll(rune::ScrollSpec::default()), sh::POP));
    }
    let _ = motion;
    wrap
}

fn fields(s: &AppState, sheet: &CommitSheet, motion: Motion) -> El {
    inner_card(
        row()
            .padding(t::FIELDS_PAD + EDGE)
            .gap(t::FIELDS_GAP)
            .child(field(s, sheet, Field::Environment, motion))
            .child(field(s, sheet, Field::Category, motion)),
    )
}

fn rows(s: &AppState, sheet: &CommitSheet, pending: &[&TrayEntry], motion: Motion) -> El {
    let row_m = motion.part("CMT-04", 0);
    let row_out = motion.part("CMT-04", 1);
    let skip_m = motion.part("CMT-05", 0);
    let mut list = col()
        .key("commit-rows")
        .role("list")
        .label("Staged items")
        .padding(t::ROWS_PAD + EDGE)
        .gap(t::ROWS_GAP)
        .motion(row_m.enter_spring());
    for e in pending {
        let id = e.id.clone();
        let skipped = sheet.skipped.contains(&id);
        let ty = content_type(e);
        let (rs, rstroke) = ic::SHEET_ROW;
        let thumb = if ty == "image" {
            s.tray_ui.thumbs.entry(&id)
        } else {
            None
        };
        let tile = row()
            .size(space::TRAY_TILE, space::TRAY_TILE)
            .radius(quickboard_theme::tray::TILE_RADIUS)
            .fill(color(c::ELEV))
            .clip_rounded(quickboard_theme::tray::TILE_RADIUS)
            .justify_center()
            .items_center();
        let tile = match thumb {
            Some(img) => tile.child(
                el().w_full()
                    .h_full()
                    .pixels_fit(img.pixels(), rune::SurfaceFit::Fill),
            ),
            None => tile.child(icon(type_icon(ty), rs, rstroke, c::MUTED)),
        };
        let tile = shadow(
            tile,
            &[quickboard_theme::shadow::ShadowLayer {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: 1.0,
                color: t::THUMB_RING,
                inset: true,
            }],
        );
        let tid = id.clone();
        let title = sheet
            .titles
            .get(&id)
            .cloned()
            .unwrap_or_else(|| TextEdit::new(""));
        let mut input = text_input(&title, font(tt::SHEET_ROW))
            .key(format!("commit-title-{id}"))
            .label("Title")
            .single_line()
            .grow(1.0)
            .shrink()
            .color(color(c::INK))
            .caret_color(color(c::INK))
            .placeholder(type_label(ty), color(c::FAINTER))
            .spellcheck(false)
            .autocorrect(false)
            .on_edit(move |s: &mut AppState| {
                s.tray_ui
                    .commit
                    .as_mut()
                    .expect("the sheet is open")
                    .titles
                    .entry(tid.clone())
                    .or_insert_with(|| TextEdit::new(""))
            });
        if skipped {
            let n = title.text.len();
            input = input.disabled(true).strike(0, n, None);
        }
        let skip_id = id.clone();
        let (gs, gstroke) = if skipped {
            ic::SHEET_INCLUDE
        } else {
            ic::SHEET_SKIP
        };
        let skip = row()
            .key(format!("commit-skip-{id}"))
            .role("button")
            .label(if skipped { "Include" } else { "Skip" })
            .size(24.0, 24.0)
            .radius(7.0)
            .justify_center()
            .items_center()
            .fill(color(if skipped {
                c::INK
            } else {
                quickboard_theme::Rgba::black(0.0)
            }))
            .hover_group()
            .press_scale(0.96)
            .press_motion(
                motion.part("CMT-05", 2).enter,
                motion.part("CMT-05", 2).exit,
            )
            .child(if skipped {
                icon(Icon::Plus, gs, gstroke, c::ELEV)
            } else {
                icon(Icon::X, gs, gstroke, c::FAINT).group_color(color(literal::DANGER))
            })
            .on_press(move |s: &mut AppState| s.commit_toggle_skip(&skip_id));
        let skip = if skipped {
            skip
        } else {
            skip.hover_fill(color(overlay::HOVER_STRONG))
                .hover_motion(Anim::INSTANT, Anim::INSTANT)
        };
        list = list.child(
            row()
                .key(format!("commit-row-{id}"))
                .role("listitem")
                .label(e.label.clone())
                .gap(t::ROW_GAP)
                .items_center()
                .radius(t::ROW_RADIUS)
                .fill(color(t::ROW_FILL))
                .border(1.0, color(t::ROW_BORDER))
                .pt(t::ROW_PAD_Y + EDGE)
                .pb(t::ROW_PAD_Y + EDGE)
                .pl(t::ROW_PAD_LEFT + EDGE)
                .pr(t::ROW_PAD_RIGHT + EDGE)
                .opacity(if skipped { t::SKIPPED } else { 1.0 })
                .opacity_motion(skip_m.enter)
                .transition(Transition::asymmetric(
                    Transition::offset(0.0, 6.0).combined(Transition::opacity()),
                    Transition::scale(0.96).combined(Transition::opacity()),
                ))
                .transition_motion(row_m.enter, row_out.enter)
                .child(tile)
                .child(input)
                .child(
                    row()
                        .px(t::PILL_PAD_X)
                        .py(t::PILL_PAD_Y)
                        .radius(radius::FULL)
                        .fill(color(overlay::CHIP))
                        .child(
                            text(type_label(ty))
                                .font(font(tt::SHEET_PILL))
                                .color(color(c::MUTED)),
                        ),
                )
                .child(skip),
        );
    }
    inner_card(list.scroll(rune::ScrollSpec::default()).shrink().min_h(0.0))
}

fn save_button(s: &AppState, sheet: &CommitSheet, active: usize, motion: Motion) -> El {
    let can = s.commit_can_submit() && !sheet.busy;
    let press = motion.part("CMT-07", 1);
    let idle = motion.part("CMT-08", 0);
    let pop = motion.part("CMT-08", 1);
    let content = if sheet.done {
        let (ds, dstroke) = ic::SHEET_DONE;
        row()
            .key("commit-done")
            .gap(t::BUTTON_GAP)
            .items_center()
            .transition(
                Transition::scale(0.6)
                    .allow_small_scale()
                    .combined(Transition::opacity()),
            )
            .transition_motion(pop.enter, Anim::INSTANT)
            .enter_delay(idle.exit_duration())
            .child(icon(Icon::Check, ds, dstroke, c::ELEV))
            .child(
                text("Added to board")
                    .font(font(tt::SHEET_BUTTON))
                    .color(color(c::ELEV)),
            )
    } else {
        let (bs, bstroke) = ic::SHEET_BUTTON;
        let label = if sheet.busy {
            "Saving\u{2026}".to_owned()
        } else if active > 0 {
            format!("Save {active} to board")
        } else {
            "Save to board".to_owned()
        };
        row()
            .key("commit-idle")
            .gap(t::BUTTON_GAP)
            .items_center()
            .transition(Transition::opacity())
            .transition_motion(idle.enter, idle.exit)
            .child(icon(Icon::Plus, bs, bstroke, c::ELEV))
            .child(
                text(label)
                    .font(font(tt::SHEET_BUTTON))
                    .color(color(c::ELEV)),
            )
    };
    let b = row()
        .key("commit-save")
        .role("button")
        .label(if sheet.done {
            "Added to board"
        } else {
            "Save to board"
        })
        .disabled(!can)
        .h(t::BUTTON_H)
        .radius(t::BUTTON_RADIUS)
        .justify_center()
        .items_center()
        .fill(color(if sheet.done {
            literal::DONE_GREEN
        } else {
            c::INK
        }))
        .opacity(if can || sheet.done { 1.0 } else { t::DISABLED })
        .opacity_motion(Anim::INSTANT)
        .child(content);
    let b = if can {
        b.press_scale(0.96)
            .press_motion(press.enter, press.exit)
            .on_press(|s: &mut AppState, tx: &mut Tx| s.commit_submit(tx))
    } else {
        b
    };
    shadow(b, sh::INK)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(kind: EntryKind, label: &str, url: bool, filename: Option<&str>) -> TrayEntry {
        TrayEntry {
            id: "e".into(),
            kind,
            label: label.into(),
            item_id: None,
            value: None,
            is_url: url,
            mime: None,
            filename: filename.map(str::to_owned),
            size: None,
            lane: None,
            transient: false,
        }
    }

    #[test]
    fn default_titles_follow_the_sheet() {
        let img = entry(EntryKind::File, "shot.png", false, Some("shot.png"));
        assert_eq!(content_type(&img), "image");
        assert_eq!(default_title(&img, 0), "shot");
        let blob = entry(
            EntryKind::File,
            "AbCdEfGhIjKlMnOpQrStUvWx.png",
            false,
            Some("x.png"),
        );
        assert_eq!(default_title(&blob, 2), "Image 3");
        let pdf = entry(EntryKind::File, "Lisbon itinerary.pdf", false, None);
        assert_eq!(content_type(&pdf), "file");
        assert_eq!(default_title(&pdf, 0), "Lisbon itinerary");
        let link = entry(EntryKind::Text, "Invoice link", true, None);
        assert_eq!(content_type(&link), "link");
        assert_eq!(default_title(&link, 0), "Invoice link");
        assert_eq!(
            default_title(&entry(EntryKind::Text, " ", false, None), 0),
            "Note"
        );
    }
}
