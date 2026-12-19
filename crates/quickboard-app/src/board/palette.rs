//! The ⌘K palette (`CommandPalette.tsx`): type to filter, ↑/↓ to move, Enter copies the
//! highlighted text Item (a file opens its detail), a click opens the detail modal. It opens and
//! closes in one frame (CMD-01).

use quickboard_core::{Item, Kind};
use quickboard_theme::board::{icon as ic, ink, modal as m, palette as p, text as tx};
use quickboard_theme::color as c;
use quickboard_theme::{shadow, Icon, Rgba};
use rune::{col, el, row, text, text_input, Align, El, Key, KeyEvent, ScrollSpec, Transition, Tx};

use super::actions::CopyFrom;
use super::{data, Palette};
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};
use crate::ui::modal::{modal, ModalSpec};
use crate::ui::Fx;

const SPEC: ModalSpec = ModalSpec {
    key: "palette",
    width: m::PALETTE_W,
    max_h: m::MAX_H,
    scrim: Rgba::black(0.30),
    blur: 2.0,
    scrim_site: ("CMD-01", 0),
    card_site: ("CMD-01", 0),
    enter: (1.0, 0.0),
    exit: (1.0, 0.0),
    top: Some(p::TOP),
    instant: true,
};

/// The palette's matches: label, folder or Environment containing the query, or the most recent
/// when it's empty; at most eight.
pub fn matches<'a>(s: &'a AppState, query: &str) -> Vec<&'a Item> {
    let q = query.trim().to_lowercase();
    let mut v: Vec<&Item> = if q.is_empty() {
        let mut all: Vec<&Item> = s.board.items.iter().collect();
        all.sort_by_key(|i| std::cmp::Reverse(data::recency(i)));
        all
    } else {
        s.board
            .items
            .iter()
            .filter(|i| {
                i.label.to_lowercase().contains(&q)
                    || i.category.to_lowercase().contains(&q)
                    || i.environment.to_lowercase().contains(&q)
            })
            .collect()
    };
    v.truncate(p::MAX);
    v
}

pub fn palette(s: &AppState, pl: &Palette, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let found = matches(s, &pl.query.text);
    let idx = pl.idx.min(found.len().saturating_sub(1));
    let (ss, sstroke) = ic::PALETTE_SEARCH;
    let search = row()
        .key("palette-search")
        .w_full()
        .px(p::PAD_X)
        .gap(p::SEARCH_GAP)
        .items_center()
        .border_layout()
        .border_sides([0.0, 0.0, 1.0, 0.0], color(c::HAIR))
        .child(icon(Icon::Search, ss, sstroke, c::FAINTER))
        .child(
            text_input(&pl.query, font(tx::PALETTE_INPUT))
                .key("palette-query")
                .label("Quick find")
                .single_line()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(p::INPUT_H)
                .align_y(Align::Center)
                .color(color(c::INK))
                .caret_color(color(c::INK))
                .placeholder("Search your board…   \u{21b5} to copy", color(c::FAINTER))
                .on_edit(|s: &mut AppState| match &mut s.ui.palette {
                    Some(p) => {
                        p.idx = 0;
                        &mut p.query
                    }
                    None => &mut s.ui.spare_edit,
                }),
        );
    let mut list = col()
        .key("palette-list")
        .role("listbox")
        .label("Matches")
        .w_full()
        .max_h(p::LIST_MAX_H)
        .padding(p::LIST_PAD);
    if found.is_empty() {
        list = list.child(
            text("No matches")
                .key("palette-empty")
                .w_full()
                .py(p::EMPTY_PAD_Y)
                .align(Align::Center)
                .font(font(tx::EMPTY_TEXT))
                .color(color(c::FAINT)),
        );
    }
    for (i, it) in found.iter().enumerate() {
        let tint = data::item_tint(s, it).tint();
        let (rs, rstroke) = ic::ROW;
        let active = i == idx;
        let id = it.id.clone();
        let mut r = row()
            .key(format!("palette-{}", it.id))
            .role("option")
            .label(it.label.clone())
            .checked(active)
            .w_full()
            .px(p::ROW_PAD_X)
            .py(p::ROW_PAD_Y)
            .gap(p::ROW_GAP)
            .items_center()
            .radius(p::ROW_RADIUS)
            .child(
                el().size(p::TILE, p::TILE)
                    .justify_center()
                    .items_center()
                    .child(icon(data::item_icon(s, it), rs, rstroke, tint.tile_ink)),
            )
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .child(
                        text(it.label.clone())
                            .font(font(tx::PALETTE_TITLE))
                            .color(color(c::INK))
                            .truncate(),
                    )
                    .child(
                        text(format!("{} · {}", it.environment, it.category))
                            .font(font(tx::PALETTE_META))
                            .color(color(c::FAINT))
                            .truncate(),
                    ),
            )
            .on_hover_change(move |s: &mut AppState, on: bool, _tx: &mut Tx| {
                if on {
                    if let Some(p) = &mut s.ui.palette {
                        p.idx = i;
                    }
                }
            })
            .on_press(move |s: &mut AppState| {
                s.close_palette();
                s.open_detail(&id);
            });
        if active {
            r = r.fill(color(ink::PALETTE_ACTIVE)).child(
                text("\u{21b5} copy")
                    .key("hint")
                    .font(font(tx::PALETTE_HINT))
                    .color(color(c::FAINT))
                    .transition(Transition::none()),
            );
        }
        list = list.child(r);
    }
    let card = with_shadow(
        col()
            .role("dialog")
            .label("Quick find")
            .radius(p::RADIUS)
            .fill(color(c::ELEV))
            .border_layout()
            .border(1.0, color(c::HAIR))
            .clip_rounded(p::RADIUS)
            .on_key_preview(|s: &mut AppState, ev: &KeyEvent, tx: &mut Tx| s.palette_key(ev, tx))
            .child(search)
            .child(list.scroll(ScrollSpec::default())),
        shadow::MODAL,
    );
    modal(&SPEC, card, window, fx, |s: &mut AppState, _| {
        s.close_palette()
    })
}

impl AppState {
    /// ↑/↓ move the highlight; Enter copies it (a file opens its detail).
    pub fn palette_key(&mut self, ev: &KeyEvent, _tx: &mut Tx) -> bool {
        let Some(pl) = &self.ui.palette else {
            return false;
        };
        let found: Vec<(String, Kind)> = matches(self, &pl.query.text)
            .into_iter()
            .map(|i| (i.id.clone(), i.kind.clone()))
            .collect();
        let n = found.len();
        let idx = pl.idx.min(n.saturating_sub(1));
        match ev.key {
            Key::Down => {
                if let Some(p) = &mut self.ui.palette {
                    p.idx = (idx + 1).min(n.saturating_sub(1));
                }
                true
            }
            Key::Up => {
                if let Some(p) = &mut self.ui.palette {
                    p.idx = idx.saturating_sub(1);
                }
                true
            }
            Key::Enter => {
                if let Some((id, kind)) = found.get(idx).cloned() {
                    if kind == Kind::File {
                        self.close_palette();
                        self.open_detail(&id);
                    } else {
                        self.copy_item(&id, CopyFrom::Palette);
                    }
                }
                true
            }
            _ => false,
        }
    }
}
