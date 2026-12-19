//! The Tray panel's view (TRY-01 to TRY-62): a 364 × 560 card inside the transparent 404 × 600
//! window, 20 pt in, with the view switcher, a sub-bar per view, the list, and a footer.
//!
//! Keys tests and agents use: `tray-card`, `tab-shelf`, `tab-clipboard`, `tab-board`,
//! `select-all`, `tray-close`, `lane-all`, `lane-unsorted`, `lane-<name>`, `lane-dots`,
//! `lane-add`, `lane-input`, `lane-confirm`, `clip-search`, `filter-all`, `filter-links`,
//! `filter-text`, `filter-<app>`, `env-picker`, `cat-all`, `cat-<name>`, `tray-list`,
//! `entry-<id>`, `item-<id>`, `clip-<id>`, `check-<id>`, `paste-<id>`, `remove-<id>`,
//! `move-<id>`, `save-<id>`, `stage-<id>`, `tray-save`, `footer-move`, `tray-clear`,
//! `history-toggle`, `clear-clips`, `turn-on`, `tray-empty`, `tray-drop`, `tray-notice`,
//! `tray-notice-undo`, menu items `menu-rename`, `menu-delete`, `move-to-<lane>`,
//! `move-to-unsorted`, `clear-15m`, `clear-1h`, `clear-all`, `env-<name>`.

use quickboard_core::{Clip, ClipKind, EntryKind, Item};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::tint::{category_tint, TintName};
use quickboard_theme::tray::{self as t, icon as ic, text as tt};
use quickboard_theme::{icons, radius, shadow as sh, space, Icon, Rgba};
use rune::{
    col, el, row, text, text_input, Align, Anim, Cursor, Cx, El, ScrollSpec, Side, SurfaceFit,
    Transition, Tx,
};

use super::{copy, ClipType, Lane, Menu, Row, Stage, View};
use crate::motion::Motion;
use crate::state::{AppState, Boot};
use crate::style::{color, font, icon, shadow};
use crate::ui::menu::{self, ItemTone};
use crate::ui::{handler, Fx};

/// The lane name field's key.
pub const LANE_INPUT_KEY: &str = "lane-input";
/// The clipboard search field's key.
pub const CLIP_SEARCH_KEY: &str = "clip-search";

const CLEAR: Rgba = Rgba::black(0.0);

/// Seconds before a hint shows: the TS Tray's hints are `title` attributes, which macOS shows
/// after about a second, not Rune's default half second.
const HELP_DELAY: f64 = 1.0;

/// Everything a builder needs besides the state.
#[derive(Clone, Copy)]
struct Ctx {
    motion: Motion,
    reduced: bool,
    fx: Fx,
    /// The list just swapped: rows mount without their entrance.
    swap: bool,
}

/// The panel.
pub fn tray_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let fx = Fx::new(s, cx);
    let k = Ctx {
        motion: fx.motion,
        reduced: fx.reduced,
        fx,
        swap: s.tray_ui.swap,
    };
    let root = col()
        .key("tray")
        .w_full()
        .h_full()
        .padding(t::CARD_INSET)
        .on_drop_files(|s: &mut AppState, files, _tx: &mut Tx| s.tray_drop_files(files.to_vec()))
        .on_drop_text(|s: &mut AppState, text, _tx: &mut Tx| s.tray_drop_text(text))
        .on_drop_hover(|s: &mut AppState, over, _tx: &mut Tx| s.tray_ui.dropping = over)
        .on_key_preview(|s: &mut AppState, ev, tx| s.tray_key(ev, tx));
    root.child(card(s, k))
}

/// The card, posed by the open stage (TRY-07, TRY-08): closed it sits at opacity 0, 0.9 scale,
/// 10 pt up from its top-right corner.
///
/// The pose plays as a one-shot keyframe sequence on a wrapper keyed per open and per close,
/// not as springs on the card. Neither the hotkey nor the poll is input in this window, so Rune
/// lands any spring they start at once (motion needs a cause), and showing a hidden window
/// lands everything besides. A sequence on a new key plays out regardless, as Summon's does.
fn card(s: &AppState, k: Ctx) -> El {
    let generation = s.tray_ui.generation;
    let pose = match s.tray_ui.stage {
        Stage::Due | Stage::Armed => el().key(format!("tray-pose-{generation}-due")).opacity(0.0),
        Stage::Open => el()
            .key(format!("tray-pose-{generation}-open"))
            .sequence(pose_sequence(k.motion, true)),
        Stage::Closed | Stage::Closing { .. } => el()
            .key(format!("tray-pose-{generation}-close"))
            .sequence(pose_sequence(k.motion, false)),
    };
    let mut body = col()
        .key("tray-card-body")
        .w_full()
        .h_full()
        .min_h(0.0)
        .clip_rounded(radius::SHELL);
    match &s.boot {
        Boot::Ready => {
            body = body
                .child(header(s, k))
                .child(
                    el().h(1.0)
                        .mx(t::DIVIDER_INSET)
                        .fill(color(t::DIVIDER))
                        .shrink_by(0.0),
                )
                .children(sub_bar(s, k))
                .child(list(s, k))
                .children(footer(s, k));
        }
        boot => body = body.child(boot_note(boot)),
    }
    let mut card = col()
        .key("tray-card")
        .role("dialog")
        .label("Tray")
        .w_full()
        .h_full()
        .radius(radius::SHELL)
        .fill(color(literal::TRAY_CARD))
        .child(body);
    if s.tray_ui.dropping {
        card = card.child(drop_overlay(k));
    }
    if let Some(n) = &s.tray_ui.notice {
        card = card.child(crate::ui::notice::notice(
            n.id,
            &n.text,
            n.undo.as_ref().map(|_| handler(|s, tx| s.tray_undo(tx))),
            k.motion,
        ));
    }
    if s.tray_ui.menu.is_some() {
        card = card
            .child(menu::click_away("tray-menu-away", |s| {
                s.tray_ui.menu = None
            }))
            .children(menu(s, k));
    }
    pose.w_full()
        .h_full()
        .origin(1.0, 0.0)
        .child(shadow(card, sh::TRAY_CARD))
}

/// TRY-07 (open) or TRY-08 (close) between the closed pose and rest, as a two-beat sequence:
/// a spring becomes its sampled response as CSS `linear()` stops.
fn pose_sequence(motion: Motion, open: bool) -> rune::Sequence {
    use rune::Beat;
    use std::sync::OnceLock;
    static BEATS: [[OnceLock<&'static [Beat]>; 2]; 2] = [
        [OnceLock::new(), OnceLock::new()],
        [OnceLock::new(), OnceLock::new()],
    ];
    let beats = BEATS[motion.set as usize][usize::from(open)].get_or_init(|| {
        let anim = if open {
            motion.part("TRY-07", 0).enter
        } else {
            motion.part("TRY-08", 0).exit
        };
        let (duration, easing) = crate::motion::bake(anim);
        let closed = Beat::new(0.0).opacity(0.0).scale(0.9).translate(0.0, -10.0);
        let beats = if open {
            [closed, Beat::new(f64::from(duration)).easing(easing)]
        } else {
            [
                Beat::new(0.0),
                Beat {
                    at: f64::from(duration),
                    easing,
                    ..closed
                },
            ]
        };
        Box::leak(Box::new(beats))
    });
    rune::Sequence::new(beats)
}

fn boot_note(boot: &Boot) -> El {
    let message = match boot {
        Boot::Opening => "Opening your board…".to_owned(),
        Boot::Recovery(_) => "Recovery needed. Open Quickboard to continue.".to_owned(),
        Boot::Failed(m) => format!("Quickboard couldn't open: {m}"),
        Boot::Ready => String::new(),
    };
    let key = match boot {
        Boot::Recovery(_) => "recovery",
        Boot::Failed(_) => "boot-failed",
        _ => "boot-opening",
    };
    row().key(key).padding(16.0).child(
        text(message)
            .wrap()
            .font(font(tt::EMPTY_HINT))
            .color(color(c::FAINT)),
    )
}

// --- Header (TRY-15 to TRY-19) --------------------------------------------------------------

fn header(s: &AppState, k: Ctx) -> El {
    let ui_ = &s.tray_ui;
    let tabs = row()
        .key("tray-tabs")
        .role("tablist")
        .gap(t::TRACK_GAP)
        .padding(t::TRACK_PAD)
        .radius(t::TRACK_RADIUS)
        .fill(color(t::TRACK_FILL))
        .items_center()
        .shrink()
        .min_w(0.0)
        .child(tab(
            s,
            View::Shelf,
            Icon::Layers,
            "Shelf",
            s.board.tray.len(),
            k,
        ))
        .child(tab(
            s,
            View::Clipboard,
            Icon::ClipboardList,
            "Clipboard",
            s.board.clips.len(),
            k,
        ))
        .child(tab(s, View::Board, Icon::LayoutGrid, "Board", 0, k));
    let mut tools = row()
        .gap(t::HEADER_TOOLS_GAP)
        .pl(t::HEADER_TOOLS_GAP)
        .items_center();
    let rows = s.tray_rows();
    if !rows.is_empty() && ui_.view != View::Clipboard {
        let all = rows.iter().all(|r| ui_.selected.contains(r.id()));
        tools = tools.child(select_all(all, k));
    }
    tools = tools.child(close_button(k));
    row()
        .key("tray-header")
        .px(t::HEADER_PAD_X)
        .pt(t::HEADER_PAD_TOP)
        .pb(t::HEADER_PAD_BOTTOM)
        .gap(t::HEADER_GAP)
        .items_center()
        .window_drag_only()
        .child(tabs)
        .child(el().grow(1.0))
        .child(tools)
}

fn tab(s: &AppState, view: View, glyph: Icon, label: &str, count: usize, k: Ctx) -> El {
    let active = s.tray_ui.view == view;
    let ink = if active { c::INK } else { c::MUTED };
    let pill_m = k.motion.part("TRY-15", 0);
    let colour = k.motion.part("TRY-16", 0);
    let (size, stroke) = ic::TAB;
    let mut b = row()
        .key(format!("tab-{}", view.key()))
        .role("tab")
        .label(label.to_owned())
        .checked(active)
        .px(t::TAB_PAD_X)
        .py(t::TAB_PAD_Y)
        .gap(t::TAB_GAP)
        .items_center()
        .motion(colour.enter_spring())
        .keyboard_focus_only();
    if active {
        let pill = el()
            .key("tab-pill")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(t::TAB_RADIUS)
            .fill(color(c::ELEV))
            .matched(format!("tray-tab-pill-{}", s.tray_ui.generation))
            // Glides in its own paint order, as `layoutId` does: under the drop overlay.
            .matched_in_place()
            .matched_motion(pill_m.enter_spring());
        b = b.child(shadow(pill, t::TAB_PILL));
    }
    b = b
        .child(icon(glyph, size, stroke, ink))
        .child(text(label.to_owned()).font(font(tt::TAB)).color(color(ink)));
    if count > 0 {
        b = b.child(
            row()
                .key("tab-count")
                .h(t::BADGE)
                .min_w(t::BADGE)
                .px(t::BADGE_PAD_X)
                .radius(radius::FULL)
                .justify_center()
                .items_center()
                .fill(color(if active {
                    t::BADGE_FILL_ACTIVE
                } else {
                    t::BADGE_FILL
                }))
                .child(
                    text(count.to_string())
                        .font(font(tt::BADGE))
                        .font_features([(*b"tnum", 1)])
                        .color(color(if active { c::MUTED } else { c::FAINT })),
                ),
        );
    }
    b.on_press(move |s: &mut AppState, tx: &mut Tx| {
        s.tray_show_view(view);
        tx.request_poll();
    })
}

fn select_all(all: bool, k: Ctx) -> El {
    let pop = k.motion.part("TRY-17", 0);
    let (size, stroke) = ic::SELECT_ALL;
    let label = if all { "Deselect all" } else { "Select all" };
    let b = row()
        .key("select-all")
        .role("button")
        .label(label)
        .help(label)
        .help_delay(HELP_DELAY)
        .size(t::HEADER_BUTTON, t::HEADER_BUTTON)
        .radius(t::BUTTON_RADIUS)
        .justify_center()
        .items_center()
        .fill(color(if all { c::INK } else { CLEAR }))
        .hover_group()
        .transition(
            Transition::scale(0.6)
                .allow_small_scale()
                .combined(Transition::opacity()),
        )
        .transition_motion(pop.enter, pop.exit)
        .child({
            let g = icon(
                Icon::CheckCheck,
                size,
                stroke,
                if all { c::ELEV } else { c::MUTED },
            );
            if all {
                g
            } else {
                g.group_color(color(c::INK))
            }
        })
        .on_press(|s: &mut AppState| s.tray_toggle_select_all());
    let b = if all {
        b
    } else {
        k.fx.hover_fill_at(b, overlay::HOVER_STRONG, "TRY-41")
    };
    k.fx.press_site(b, 0.9, "TRY-18", 0)
}

fn close_button(k: Ctx) -> El {
    let (size, stroke) = ic::CLOSE;
    let b = row()
        .key("tray-close")
        .role("button")
        .label("Close tray")
        .size(t::HEADER_BUTTON, t::HEADER_BUTTON)
        .radius(radius::FULL)
        .justify_center()
        .items_center()
        .hover_group()
        .child(icon(Icon::X, size, stroke, c::FAINT).group_color(color(c::INK)))
        .on_press(|s: &mut AppState, tx: &mut Tx| s.tray_close(tx));
    let b = k.fx.hover_fill_at(b, overlay::HOVER_STRONG, "TRY-41");
    k.fx.press_site(b, 0.88, "TRY-19", 1)
}

// --- Sub-bars (TRY-20 to TRY-23, TRY-40 to TRY-45, TRY-55, TRY-56) -----------------------

/// The bar under the header for the view showing, mounting with a short fade down and leaving
/// at once (no AnimatePresence in the TS).
fn sub_bar(s: &AppState, k: Ctx) -> Option<El> {
    let (key, site, bar) = match s.tray_ui.view {
        View::Shelf if !s.board.tray.is_empty() || !s.board.lanes.is_empty() => {
            ("lane-bar", "TRY-21", lane_bar(s, k))
        }
        View::Clipboard if !s.board.clips.is_empty() => ("clip-bar", "TRY-22", clip_bar(s, k)),
        View::Board => ("board-bar", "TRY-20", board_bar(s, k)),
        _ => return None,
    };
    let m = k.motion.part(site, 0);
    Some(
        bar.key(key)
            .transition(Transition::asymmetric(
                Transition::offset(0.0, -6.0).combined(Transition::opacity()),
                Transition::none(),
            ))
            .transition_motion(m.enter, Anim::INSTANT),
    )
}

/// A chip's label and count (`gap-1`), the count dimmer.
fn chip_body(glyph: Option<Icon>, label: &str, count: usize, active: bool, max_w: f32) -> El {
    let ink = if active { c::ELEV } else { c::MUTED };
    let mut b = row().gap(t::CHIP_INNER_GAP).items_center();
    if let Some(g) = glyph {
        let (size, stroke) = ic::CHIP;
        b = b.child(icon(g, size, stroke, ink));
    }
    b.child(
        text(label.to_owned())
            .font(font(tt::CHIP))
            .color(color(ink))
            .max_w(max_w)
            .truncate(),
    )
    .child(
        text(count.to_string())
            .font(font(tt::CHIP))
            .font_features([(*b"tnum", 1)])
            .color(color(if active {
                t::CHIP_COUNT_ACTIVE
            } else {
                c::FAINT
            })),
    )
}

fn lane_bar(s: &AppState, k: Ctx) -> El {
    let tray = &s.board.tray;
    let ui_ = &s.tray_ui;
    let mut bar = row()
        .gap(t::CHIP_GAP)
        .px(t::BAR_PAD_X)
        .pb(t::BAR_PAD_BOTTOM)
        .items_center()
        .scroll_x();
    bar = bar.child(lane_chip(
        s,
        "lane-all",
        None,
        "All",
        tray.len(),
        Lane::All,
        k,
    ));
    for name in &s.board.lanes {
        let editing_this = ui_
            .editing
            .as_ref()
            .is_some_and(|e| e.old.as_deref() == Some(name.as_str()));
        if editing_this {
            bar = bar.child(lane_input(s, "Lane name"));
            continue;
        }
        let count = tray
            .iter()
            .filter(|e| e.lane.as_deref() == Some(name.as_str()))
            .count();
        bar = bar.child(lane_chip(
            s,
            &format!("lane-{name}"),
            None,
            name,
            count,
            Lane::Named(name.clone()),
            k,
        ));
    }
    let unsorted = tray.iter().filter(|e| e.lane.is_none()).count();
    if unsorted > 0 {
        bar = bar.child(lane_chip(
            s,
            "lane-unsorted",
            Some(Icon::Inbox),
            "Unsorted",
            unsorted,
            Lane::Unsorted,
            k,
        ));
    }
    if ui_.editing.as_ref().is_some_and(|e| e.old.is_none()) {
        bar = bar.child(lane_input(s, "New lane"));
    } else {
        let (size, stroke) = ic::ADD;
        let add = row()
            .key("lane-add")
            .role("button")
            .label("New lane")
            .size(t::LANE_ADD, t::LANE_ADD)
            .radius(radius::FULL)
            .justify_center()
            .items_center()
            .fill(color(t::CHIP_FILL))
            .hover_group()
            .child(icon(Icon::Plus, size, stroke, c::MUTED).group_color(color(c::INK)))
            .on_press(|s: &mut AppState, tx: &mut Tx| s.tray_edit_lane(None, tx));
        bar = bar.child(k.fx.hover_fill_at(add, t::CHIP_HOVER, "TRY-41"));
    }
    bar
}

fn lane_chip(
    s: &AppState,
    key: &str,
    glyph: Option<Icon>,
    label: &str,
    count: usize,
    lane: Lane,
    k: Ctx,
) -> El {
    let active = s.tray_ui.lane == lane;
    let manageable = active && matches!(lane, Lane::Named(_));
    let pill_m = k.motion.part("TRY-40", 1);
    let mut chip = row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .checked(active)
        .pl(t::CHIP_PAD_X)
        .pr(if manageable {
            t::LANE_MANAGE_PAD_RIGHT
        } else {
            t::CHIP_PAD_X
        })
        .py(t::CHIP_PAD_Y)
        .radius(radius::FULL)
        .items_center()
        .keyboard_focus_only();
    if active {
        chip = chip.child(
            el().key("lane-pill")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(radius::FULL)
                .fill(color(c::INK))
                .matched(format!("tray-lane-pill-{}", s.tray_ui.generation))
                // Glides in its own paint order, as `layoutId` does: under the drop overlay.
                .matched_in_place()
                .matched_motion(pill_m.enter_spring()),
        );
    } else {
        chip =
            k.fx.hover_fill_at(chip.fill(color(t::CHIP_FILL)), t::CHIP_HOVER, "TRY-41");
    }
    chip = chip.child(chip_body(glyph, label, count, active, t::LANE_LABEL_MAX));
    if let (true, Lane::Named(name)) = (manageable, &lane) {
        let (size, stroke) = ic::DOTS;
        let name = name.clone();
        chip = chip.child(
            row()
                .key("lane-dots")
                .role("button")
                .label("Lane options")
                .ml(t::LANE_DOTS_GAP)
                .size(t::LANE_DOTS, t::LANE_DOTS)
                .radius(radius::FULL)
                .justify_center()
                .items_center()
                .hover_group()
                .hover_fill(color(t::LANE_DOTS_HOVER))
                .child(
                    icon(Icon::MoreHorizontal, size, stroke, t::LANE_DOTS_INK)
                        .group_color(color(c::ELEV)),
                )
                .on_press(move |s: &mut AppState| {
                    s.tray_toggle_menu(Menu::LaneOptions(name.clone()))
                }),
        );
    }
    let chip = chip.on_press(move |s: &mut AppState, tx: &mut Tx| {
        s.tray_choose_lane(lane.clone());
        tx.request_poll();
    });
    k.fx.press_site(chip, 0.93, "TRY-40", 0)
}

/// The lane name field (TRY-43): Enter or blur commits, Escape cancels.
fn lane_input(s: &AppState, placeholder: &str) -> El {
    let Some(edit) = &s.tray_ui.editing else {
        return el();
    };
    let (size, stroke) = ic::CONFIRM;
    let field = text_input(&edit.draft, font(tt::CHIP))
        .key(LANE_INPUT_KEY)
        .label(placeholder.to_owned())
        .single_line()
        .w(t::LANE_INPUT_W)
        .color(color(c::INK))
        .caret_color(color(c::INK))
        .placeholder(placeholder.to_owned(), color(c::FAINTER))
        .placeholder_font(font(tt::CHIP_PLACEHOLDER))
        .spellcheck(false)
        .autocorrect(false)
        .on_edit(|s: &mut AppState| {
            &mut s
                .tray_ui
                .editing
                .as_mut()
                .expect("a lane is being named")
                .draft
        })
        .on_submit(|s: &mut AppState, _tx: &mut Tx| s.tray_commit_lane_edit())
        .on_focus_lost(|s: &mut AppState, _tx: &mut Tx| s.tray_commit_lane_edit())
        .on_key_preview(|s: &mut AppState, ev, _tx| {
            if ev.key == rune::Key::Escape {
                s.tray_ui.editing = None;
                return true;
            }
            false
        });
    let pill = row()
        .key("lane-edit")
        .gap(t::CHIP_INNER_GAP)
        .items_center()
        .px(t::LANE_INPUT_PAD_X)
        .py(t::LANE_INPUT_PAD_Y)
        .radius(radius::FULL)
        .fill(color(c::ELEV))
        .child(field)
        .child(
            row()
                .key("lane-confirm")
                .role("button")
                .label("Confirm")
                .size(18.0, 18.0)
                .radius(radius::FULL)
                .fill(color(c::INK))
                .justify_center()
                .items_center()
                .keyboard_focus_only()
                .child(icon(Icon::Check, size, stroke, c::ELEV))
                .on_press(|s: &mut AppState| s.tray_commit_lane_edit()),
        );
    shadow(pill, t::LANE_INPUT)
}

/// A filter chip (TRY-56): no sliding pill, its fill cross-fades.
fn cat_chip(key: String, label: &str, count: usize, active: bool, k: Ctx) -> El {
    let colour = k.motion.part("TRY-56", 1);
    let chip = row()
        .key(key)
        .role("button")
        .label(label.to_owned())
        .checked(active)
        .px(t::CHIP_PAD_X)
        .py(t::CHIP_PAD_Y)
        .radius(radius::FULL)
        .items_center()
        .fill(color(if active { c::INK } else { t::CHIP_FILL }))
        .motion(colour.enter_spring())
        .keyboard_focus_only()
        .child(chip_body(None, label, count, active, t::CAT_LABEL_MAX));
    let chip = if active {
        chip
    } else {
        k.fx.hover_fill_at(chip, t::CHIP_HOVER, "TRY-41")
    };
    k.fx.press_site(chip, 0.93, "TRY-56", 0)
}

fn clip_bar(s: &AppState, k: Ctx) -> El {
    let clips = &s.board.clips;
    let ui_ = &s.tray_ui;
    let (size, stroke) = ic::SEARCH;
    let field = text_input(&ui_.clip_query, font(tt::SEARCH))
        .key(CLIP_SEARCH_KEY)
        .label("Search recent copies")
        .single_line()
        .grow(1.0)
        .shrink()
        .color(color(c::INK))
        .caret_color(color(c::INK))
        .placeholder(copy::SEARCH, color(c::FAINTER))
        .spellcheck(false)
        .autocorrect(false)
        .on_edit(|s: &mut AppState| &mut s.tray_ui.clip_query);
    let search = row()
        .key("clip-search-box")
        .h(t::SEARCH_H)
        .radius(t::SEARCH_RADIUS)
        .fill(color(t::CHIP_FILL))
        .px(t::SEARCH_PAD_X)
        .gap(t::SEARCH_GAP)
        .items_center()
        .cursor(Cursor::Text)
        .child(icon(Icon::Search, size, stroke, c::FAINTER))
        .child(field);
    let links = clips.iter().filter(|c| c.is_url).count();
    let mut chips = row()
        .mt(t::SEARCH_CHIPS_GAP)
        .gap(t::CHIP_GAP)
        .items_center()
        .scroll_x()
        .child(
            cat_chip(
                "filter-all".into(),
                "All",
                clips.len(),
                ui_.clip_type == ClipType::All && ui_.clip_source.is_none(),
                k,
            )
            .on_press(|s: &mut AppState| {
                s.tray_ui.clip_type = ClipType::All;
                s.tray_ui.clip_source = None;
            }),
        )
        .child(
            cat_chip(
                "filter-links".into(),
                "Links",
                links,
                ui_.clip_type == ClipType::Links,
                k,
            )
            .on_press(|s: &mut AppState| {
                s.tray_ui.clip_type = if s.tray_ui.clip_type == ClipType::Links {
                    ClipType::All
                } else {
                    ClipType::Links
                };
            }),
        )
        .child(
            cat_chip(
                "filter-text".into(),
                "Text",
                clips.len() - links,
                ui_.clip_type == ClipType::Text,
                k,
            )
            .on_press(|s: &mut AppState| {
                s.tray_ui.clip_type = if s.tray_ui.clip_type == ClipType::Text {
                    ClipType::All
                } else {
                    ClipType::Text
                };
            }),
        );
    for source in s.tray_clip_sources() {
        let n = clips
            .iter()
            .filter(|c| c.source_app.as_deref().map(str::trim) == Some(source.as_str()))
            .count();
        let active = ui_.clip_source.as_deref() == Some(source.as_str());
        let src = source.clone();
        chips = chips.child(
            cat_chip(format!("filter-{source}"), &source, n, active, k).on_press(
                move |s: &mut AppState| {
                    s.tray_ui.clip_source = if s.tray_ui.clip_source.as_deref() == Some(&src) {
                        None
                    } else {
                        Some(src.clone())
                    };
                },
            ),
        );
    }
    col()
        .px(t::BAR_PAD_X)
        .pt(t::BAR_PAD_TOP)
        .pb(t::BAR_PAD_BOTTOM)
        .child(search)
        .child(chips)
}

fn board_bar(s: &AppState, k: Ctx) -> El {
    let env = s.tray_board_env();
    let cats = &s.tray_ui.board_cats;
    let in_env = |i: &&Item| Some(&i.environment) == env.as_ref();
    let env_count = s.board.items.iter().filter(in_env).count();
    let open = s.tray_ui.menu == Some(Menu::Environment);
    let (size, stroke) = ic::ENV_CHEVRON;
    let picker = row()
        .key("env-picker")
        .role("button")
        .label(env.clone().unwrap_or_else(|| "Environment".into()))
        .gap(t::CHIP_INNER_GAP)
        .items_center()
        .px(t::ENV_PICKER_PAD_X)
        .py(t::ENV_PICKER_PAD_Y)
        .radius(t::ENV_PICKER_RADIUS)
        .fill(color(t::CHIP_FILL))
        .child(
            text(env.clone().unwrap_or_else(|| "Environment".into()))
                .font(font(tt::PICKER))
                .color(color(c::INK))
                .max_w(t::ENV_LABEL_MAX)
                .truncate(),
        )
        .child(
            icon(Icon::ChevronDown, size, stroke, c::MUTED)
                .rotate(if open { std::f32::consts::PI } else { 0.0 })
                .rotate_motion(k.motion.part("TRY-55", 0).enter),
        )
        .on_press(|s: &mut AppState| s.tray_toggle_menu(Menu::Environment));
    let mut bar = row()
        .gap(t::CHIP_GAP)
        .px(t::BAR_PAD_X)
        .pt(t::BAR_PAD_TOP)
        .pb(t::BAR_PAD_BOTTOM)
        .items_center()
        .scroll_x()
        .child(k.fx.hover_fill_at(picker, t::CHIP_HOVER, "TRY-41"))
        .child(
            cat_chip("cat-all".into(), "All", env_count, cats.is_empty(), k)
                .on_press(|s: &mut AppState| s.tray_ui.board_cats.clear()),
        );
    for cat in s.tray_board_categories() {
        let n = s
            .board
            .items
            .iter()
            .filter(in_env)
            .filter(|i| i.category == cat)
            .count();
        let name = cat.clone();
        bar = bar.child(
            cat_chip(format!("cat-{cat}"), &cat, n, cats.contains(&cat), k)
                .on_press(move |s: &mut AppState| s.tray_toggle_category(&name)),
        );
    }
    bar
}

// --- The list (TRY-24 to TRY-39, TRY-57 to TRY-62) ----------------------------------------

fn list(s: &AppState, k: Ctx) -> El {
    let ui_ = &s.tray_ui;
    let mode = k.motion.part("TRY-24", 0);
    let mode_in = k.motion.part("TRY-24", 1);
    let tab_m = k.motion.part("TRY-25", 0);
    let tab_in = k.motion.part("TRY-25", 1);
    let inner = if ui_.view.is_board() {
        board_list(s, k)
    } else {
        col()
            .key(format!("tray-view-{}", ui_.view.key()))
            .w_full()
            .transition(Transition::blur(6.0).combined(Transition::opacity()))
            .transition_motion(tab_in.enter, tab_m.exit)
            .enter_delay(tab_m.exit_duration())
            .child(match ui_.view {
                View::Clipboard => clip_list(s, k),
                _ => shelf_list(s, k),
            })
    };
    let mode_key = if ui_.view.is_board() { "board" } else { "tray" };
    let content = col()
        .key(format!("tray-mode-{mode_key}"))
        .w_full()
        .transition(Transition::blur(7.0).combined(Transition::opacity()))
        .transition_motion(mode_in.enter, mode.exit)
        .enter_delay(mode.exit_duration())
        .child(inner);
    col()
        .key("tray-list")
        .role("list")
        .label("Tray")
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .padding(t::LIST_PAD)
        .child(content)
        .scroll(ScrollSpec::default())
}

fn empty(glyph: Icon, title: &str, hint: &str, k: Ctx) -> El {
    let (size, stroke) = ic::EMPTY;
    let bob = bob_sequence(k.motion);
    let mut g = row()
        .key("tray-empty-icon")
        .child(icon(glyph, size, stroke, c::FAINTER));
    if let Some(seq) = bob {
        g = g.sequence(seq);
    }
    col()
        .key("tray-empty")
        // TS renders empty states without motion: no default fade.
        .transition(Transition::none())
        .role("status")
        .label(title.to_owned())
        .w_full()
        .px(t::EMPTY_PAD_X)
        .gap(t::EMPTY_GAP)
        .items_center()
        .child(g)
        .child(
            text(title.to_owned())
                .font(font(tt::EMPTY_TITLE))
                .color(color(c::MUTED)),
        )
        .child(
            text(hint.to_owned())
                .wrap()
                .align(Align::Center)
                .font(font(tt::EMPTY_HINT))
                .color(color(c::FAINT)),
        )
}

/// TRY-57's bob: y 0 → −5 → 0 over 2.6 s, forever (held still under reduced motion).
fn bob_sequence(motion: Motion) -> Option<rune::Sequence> {
    use rune::{Beat, Easing};
    let m = motion.part("TRY-57", 0);
    let d = f64::from(m.enter.curve.logical_duration());
    if d <= 0.0 {
        return None;
    }
    use std::sync::OnceLock;
    static BEATS: [OnceLock<&'static [Beat]>; 2] = [OnceLock::new(), OnceLock::new()];
    let beats = BEATS[motion.set as usize].get_or_init(|| {
        Box::leak(Box::new([
            Beat::new(0.0),
            Beat::new(d / 2.0)
                .translate(0.0, -t::EMPTY_BOB)
                .easing(Easing::EASE_IN_OUT),
            Beat::new(d).easing(Easing::EASE_IN_OUT),
        ]))
    });
    Some(rune::Sequence::new(beats).repeating())
}

fn rows_container(key: &str, k: Ctx) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .motion(k.motion.part("TRY-28", 0).enter_spring())
}

fn shelf_list(s: &AppState, k: Ctx) -> El {
    let rows = s.tray_rows();
    if rows.is_empty() {
        return if s.board.tray.is_empty() {
            empty(
                Icon::Layers,
                copy::NOTHING_STAGED,
                &copy::nothing_staged_hint(&s.launch.identity.summon_label()),
                k,
            )
        } else {
            empty(Icon::Inbox, copy::LANE_EMPTY, copy::LANE_EMPTY_HINT, k)
        };
    }
    let any = s.tray_selected_count() > 0;
    let lanes = !s.board.lanes.is_empty();
    rows_container("shelf-rows", k).children(rows.iter().map(|r| tray_row(s, *r, any, lanes, k)))
}

fn board_list(s: &AppState, k: Ctx) -> El {
    let rows = s.tray_rows();
    let inner = if rows.is_empty() {
        if s.board.environments.is_empty() {
            empty(Icon::LayoutGrid, copy::NO_SAVED, copy::NO_SAVED_HINT, k)
        } else {
            empty(
                Icon::LayoutGrid,
                copy::NOTHING_HERE,
                copy::NOTHING_HERE_HINT,
                k,
            )
        }
    } else {
        let any = s.tray_selected_count() > 0;
        rows_container("board-rows", k)
            .children(rows.iter().map(|r| tray_row(s, *r, any, false, k)))
    };
    col().key("tray-view-board").w_full().child(inner)
}

fn clip_list(s: &AppState, k: Ctx) -> El {
    if s.board.clips.is_empty() {
        if s.board.settings.clipboard_history {
            return empty(Icon::ClipboardList, copy::NO_CLIPS, copy::NO_CLIPS_HINT, k);
        }
        return history_off(k);
    }
    let clips = s.tray_clips();
    if clips.is_empty() {
        return empty(Icon::Search, copy::NO_MATCH, copy::NO_MATCH_HINT, k);
    }
    rows_container("clip-rows", k).children(clips.into_iter().map(|c| clip_row(s, c, k)))
}

/// Clipboard history off and nothing kept (TRY-58): no bob, and a "Turn on".
fn history_off(k: Ctx) -> El {
    let (size, stroke) = ic::EMPTY;
    let (bs, bstroke) = ic::SAVE;
    let turn_on = row()
        .key("turn-on")
        .role("button")
        .label("Turn on")
        .mt(4.0)
        .gap(t::TURN_ON_GAP)
        .items_center()
        .px(t::TURN_ON_PAD_X)
        .py(t::TURN_ON_PAD_Y)
        .radius(radius::FULL)
        .fill(color(c::INK))
        .child(icon(Icon::Check, bs, bstroke, c::ELEV))
        .child(
            text("Turn on")
                .font(font(tt::FOOTER_STRONG))
                .color(color(c::ELEV)),
        )
        .on_press(|s: &mut AppState| s.tray_set_history(true));
    col()
        .key("tray-empty")
        // TS renders empty states without motion: no default fade.
        .transition(Transition::none())
        .role("status")
        .label(copy::HISTORY_OFF)
        .w_full()
        .px(t::EMPTY_PAD_X)
        .gap(t::EMPTY_OFF_GAP)
        .items_center()
        .child(icon(Icon::ClipboardList, size, stroke, c::FAINTER))
        .child(
            text(copy::HISTORY_OFF)
                .font(font(tt::EMPTY_TITLE))
                .color(color(c::MUTED)),
        )
        .child(
            text(copy::HISTORY_OFF_HINT)
                .wrap()
                .align(Align::Center)
                .font(font(tt::EMPTY_HINT))
                .color(color(c::FAINT)),
        )
        .child(k.fx.press_site(turn_on, 0.96, "TRY-58", 0))
}

/// A row's enter and exit (TRY-26, TRY-27; TRY-59 for clips).
fn row_presence(e: El, k: Ctx, site_in: (&str, usize), site_out: (&str, usize)) -> El {
    let enter = k.motion.part(site_in.0, site_in.1);
    let exit = k.motion.part(site_out.0, site_out.1);
    e.transition(Transition::asymmetric(
        Transition::offset(0.0, 8.0)
            .combined(Transition::scale(0.97))
            .combined(Transition::opacity()),
        Transition::scale(0.94).combined(Transition::opacity()),
    ))
    .transition_motion(if k.swap { Anim::INSTANT } else { enter.enter }, exit.exit)
}

/// The green paste flash (TRY-36, TRY-60): opacity 0 → 1 → 0 over 0.9 s, scale 0.96 → 1.
fn flash_overlay(seq: u64, k: Ctx) -> El {
    let o = el()
        .key(format!("flash-{seq}"))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(t::FLASH_RADIUS)
        .fill(color(t::FLASH_FILL));
    let o = shadow(o, t::FLASH);
    match flash_sequence(k.motion, k.reduced) {
        Some(seq) => o.sequence(seq),
        None => o.opacity(0.0),
    }
}

fn flash_sequence(motion: Motion, reduced: bool) -> Option<rune::Sequence> {
    use rune::{Beat, Easing};
    use std::sync::OnceLock;
    let m = motion.part("TRY-36", 0);
    let d = f64::from(m.enter.curve.logical_duration()).max(0.9);
    static BEATS: [OnceLock<&'static [Beat]>; 2] = [OnceLock::new(), OnceLock::new()];
    let beats = BEATS[usize::from(reduced)].get_or_init(|| {
        let start = if reduced { 1.0 } else { 0.96 };
        Box::leak(Box::new([
            Beat::new(0.0).opacity(0.0).scale(start),
            Beat::new(d / 2.0).easing(Easing::EASE_IN_OUT),
            Beat::new(d).opacity(0.0).easing(Easing::EASE_IN_OUT),
        ]))
    });
    Some(rune::Sequence::new(beats))
}

fn row_glyph(s: &AppState, row: Row) -> (Icon, Rgba) {
    match row {
        Row::Shelf(e) => match e.kind {
            EntryKind::Item => match e.item_id.as_deref().and_then(|i| s.tray_item(i)) {
                Some(it) => (item_icon(s, it), item_tint(s, it).tint().tile_ink),
                None => (Icon::StickyNote, TintName::Violet.tint().tile_ink),
            },
            EntryKind::File => (Icon::FileText, TintName::Sage.tint().tile_ink),
            EntryKind::Text => (
                if e.is_url {
                    Icon::Link2
                } else {
                    Icon::StickyNote
                },
                TintName::Violet.tint().tile_ink,
            ),
        },
        Row::Board(it) => (item_icon(s, it), item_tint(s, it).tint().tile_ink),
    }
}

/// An Item's glyph: its picked icon, else the default for its content type (`defaultIcon`).
fn item_icon(s: &AppState, item: &Item) -> Icon {
    let picked = s
        .board
        .appearance
        .get(&item.id)
        .and_then(|a| a.icon.as_deref())
        .and_then(icons::picker_icon);
    picked.unwrap_or_else(|| {
        if item.confidential {
            return Icon::Lock;
        }
        match crate::summon::content_type(s, item).as_str() {
            "link" => Icon::Link,
            "code" => Icon::Code,
            "image" => Icon::Image,
            "file" => Icon::FileText,
            _ => Icon::StickyNote,
        }
    })
}

fn item_tint(s: &AppState, item: &Item) -> TintName {
    s.board
        .appearance
        .get(&item.id)
        .and_then(|a| a.tint.as_deref())
        .and_then(TintName::from_key)
        .unwrap_or_else(|| category_tint(&item.category))
}

fn row_thumb<'a>(s: &'a AppState, row: Row) -> Option<&'a rune::Image> {
    match row {
        Row::Shelf(e) if super::is_image_entry(e) => s.tray_ui.thumbs.entry(&e.id),
        Row::Shelf(e) if e.kind == EntryKind::Item => {
            let it = e.item_id.as_deref().and_then(|i| s.tray_item(i))?;
            (!it.confidential).then(|| s.thumbs.get(&it.id)).flatten()
        }
        Row::Board(it) if !it.confidential => s.thumbs.get(&it.id),
        _ => None,
    }
}

/// The hint a row's tooltip gives (TRY-31).
fn row_hint(can_paste: bool, can_drag: bool, movable: bool) -> &'static str {
    match (movable, can_paste, can_drag) {
        (true, true, true) => "Click to paste, drag out, or use Move",
        (true, false, true) => "Drag out, or use Move",
        (true, true, false) => "Click to paste or use Move",
        (true, false, false) => "Use Move to organize",
        (false, true, _) => "click to paste",
        (false, false, true) => "drag out",
        (false, false, false) => "open in app",
    }
}

fn action_button(key: String, label: &str, glyph: Icon, ink: Rgba, danger: bool, k: Ctx) -> El {
    let (size, stroke) = ic::ACTION;
    let mut g = icon(glyph, size, stroke, ink);
    if danger {
        g = g.group_color(color(literal::DANGER));
    }
    let b = row()
        .key(key)
        .role("button")
        .label(label.to_owned())
        .help(label.to_owned())
        .help_delay(HELP_DELAY)
        .size(t::ACTION, t::ACTION)
        .radius(t::BUTTON_RADIUS)
        .justify_center()
        .items_center()
        .hover_group()
        .hover_fill(color(t::ACTION_HOVER))
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .child(g);
    k.fx.press_site(b, 0.85, "TRY-38", 2)
}

fn tray_row(s: &AppState, r: Row, any_selected: bool, lanes: bool, k: Ctx) -> El {
    let id = r.id().to_owned();
    let selected = s.tray_ui.selected.contains(&id);
    let file_like = s.tray_file_like(r);
    let confidential = s.tray_confidential(r);
    let can_paste = !file_like;
    let can_drag = !confidential;
    let shelf = matches!(r, Row::Shelf(_));
    let movable = shelf && lanes;
    let show_check = selected || any_selected || movable;
    let hover_m = k.motion.part("TRY-29", 0);
    let meta = match r {
        Row::Shelf(e) => match e.kind {
            EntryKind::Item => "item",
            EntryKind::File => "file",
            EntryKind::Text if e.is_url => "link",
            EntryKind::Text => "note",
        },
        Row::Board(_) => "item",
    };
    let mut e = row()
        .key(r.key())
        .role("listitem")
        .label(r.label().to_owned())
        .gap(t::ROW_GAP)
        .items_center()
        .radius(t::ROW_RADIUS)
        .py(t::ROW_PAD_Y)
        .pl(t::ROW_PAD_LEFT)
        .pr(t::ROW_PAD_RIGHT)
        .fill(color(if selected {
            literal::TRAY_ROW_SELECTED
        } else {
            CLEAR
        }))
        .hover_group()
        .help(row_hint(can_paste, can_drag, movable))
        .help_delay(HELP_DELAY)
        .cursor(if can_paste {
            Cursor::Pointer
        } else if can_drag {
            Cursor::Grab
        } else {
            Cursor::Default
        })
        .keyboard_focus_only();
    if !selected {
        e = e
            .hover_fill(color(t::ROW_HOVER))
            .hover_motion(hover_m.enter, hover_m.exit);
    }
    e = row_presence(e, k, ("TRY-26", 0), ("TRY-27", 0));
    let flashing = s.tray_ui.flash.as_ref().filter(|f| f.id == id);
    if let Some(f) = flashing {
        e = e.child(flash_overlay(f.seq, k));
    }
    // The selection checkbox (TRY-32, TRY-33).
    let pop = k.motion.part("TRY-33", 1);
    let (cs, cstroke) = ic::CHECK;
    let mut boxed = row()
        .size(t::CHECK_BOX, t::CHECK_BOX)
        .radius(t::CHECK_RADIUS)
        .justify_center()
        .items_center()
        .motion(k.motion.part("TRY-33", 0).enter_spring());
    boxed = if selected {
        boxed.fill(color(c::INK)).child(
            row()
                .key("check-glyph")
                .transition(Transition::asymmetric(
                    Transition::identity(),
                    Transition::scale(0.5)
                        .allow_small_scale()
                        .combined(Transition::opacity()),
                ))
                .transition_motion(pop.enter, pop.exit)
                .sequence(rune::Sequence::new(crate::motion::pop_beats(
                    "TRY-33",
                    k.motion,
                    pop.enter,
                    (0.3, 0.0),
                )))
                .child(icon(Icon::Check, cs, cstroke, c::ELEV)),
        )
    } else {
        boxed
            .fill(color(t::CHECK_FILL))
            .border(t::CHECK_BORDER, color(t::CHECK_BORDER_COLOR))
    };
    let check_id = id.clone();
    let reveal = k.motion.part("TRY-32", 0);
    let mut check = row()
        .key(format!("check-{id}"))
        .role("checkbox")
        .label(if selected { "Deselect" } else { "Select" })
        .checked(selected)
        .size(t::CHECK_HIT_W, t::CHECK_HIT_H)
        .justify_center()
        .items_center()
        .child(boxed)
        .on_press(move |s: &mut AppState| s.tray_toggle_select(&check_id));
    if !show_check {
        check = check
            .group_opacity(0.0, 1.0)
            .group_motion(reveal.enter, reveal.exit);
    }
    e = e.child(check);
    // The tile (TRY-34, TRY-35).
    let (glyph, ink) = row_glyph(s, r);
    let (gs, gstroke) = ic::ROW;
    let tile_pop = k.motion.part("TRY-34", 0);
    let mut tile = row()
        .key("tile")
        .size(space::TRAY_TILE, space::TRAY_TILE)
        .radius(t::TILE_RADIUS)
        .clip_rounded(t::TILE_RADIUS)
        .justify_center()
        .items_center();
    if !k.reduced {
        tile = tile
            .hover_scale(1.08)
            .hover_motion(tile_pop.enter, tile_pop.exit);
    }
    let tile = match row_thumb(s, r) {
        Some(img) => {
            let fade = k.motion.part("TRY-35", 0);
            shadow(
                tile.child(
                    el().key("thumb")
                        .w_full()
                        .h_full()
                        .pixels_fit(img.pixels(), SurfaceFit::Fill)
                        .transition(Transition::opacity())
                        .transition_motion(fade.enter, Anim::INSTANT),
                ),
                t::THUMB,
            )
        }
        None => tile.child(icon(glyph, gs, gstroke, ink)),
    };
    e = e.child(tile);
    // The text.
    let (ls, lstroke) = ic::LOCK;
    let mut meta_row = row().gap(t::META_GAP).items_center();
    if confidential {
        meta_row = meta_row.child(icon(Icon::Lock, ls, lstroke, c::FAINT));
    }
    meta_row = meta_row.child(
        text(meta)
            .font(font(tt::ROW_META))
            .color(color(c::FAINT))
            .truncate(),
    );
    e = e.child(
        col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .child(
                text(r.label().to_owned())
                    .font(font(tt::ROW_TITLE))
                    .color(color(c::INK))
                    .truncate(),
            )
            .child(meta_row),
    );
    // The actions, or the pasted badge (TRY-37, TRY-38).
    let badge_m = k.motion.part("TRY-37", 1);
    let fade = k.motion.part("TRY-37", 0);
    let actions = if let Some(f) = flashing {
        let (bs, bstroke) = ic::PASTED;
        row()
            .key(format!("pasted-{}", f.seq))
            .size(t::PASTED_BADGE, t::PASTED_BADGE)
            .radius(radius::FULL)
            .fill(color(literal::SUCCESS_INK))
            .justify_center()
            .items_center()
            // Scale .4 → 1 and rotate −25° → 0 on the bouncy 600/18, after the actions'
            // fade (mode wait); leaves to .6 (Rune's transitions stop at .5 on the way in).
            .transition(Transition::asymmetric(
                Transition::identity(),
                Transition::scale(0.6)
                    .allow_small_scale()
                    .combined(Transition::opacity()),
            ))
            .transition_motion(Anim::INSTANT, badge_m.exit)
            .sequence(
                rune::Sequence::new(crate::motion::pop_beats(
                    "TRY-37",
                    k.motion,
                    badge_m.enter,
                    (0.4, -25.0),
                ))
                .delay(f64::from(fade.exit_duration())),
            )
            .child(icon(Icon::Check, bs, bstroke, c::ELEV))
    } else {
        let mut a = row()
            .key("actions")
            .gap(t::ACTION_GAP)
            .items_center()
            .transition(Transition::opacity())
            .transition_motion(fade.enter, fade.exit);
        if movable {
            a = a.child(row_move_button(
                &id,
                s.tray_ui.menu == Some(Menu::RowMove(id.clone())),
                k,
            ));
        }
        if can_paste {
            let pid = id.clone();
            a = a.child(
                action_button(
                    format!("paste-{id}"),
                    "Paste at cursor",
                    Icon::CornerDownLeft,
                    c::MUTED,
                    false,
                    k,
                )
                .on_press(move |s: &mut AppState, tx: &mut Tx| s.tray_paste_row(pid.clone(), tx)),
            );
        }
        if shelf {
            let rid = id.clone();
            a = a.child(
                action_button(format!("remove-{id}"), "Remove", Icon::X, c::FAINT, true, k)
                    .on_press(move |s: &mut AppState, tx: &mut Tx| s.tray_remove(rid.clone(), tx)),
            );
        }
        a
    };
    e = e.child(row().key("row-end").items_center().child(actions));
    // Paste on click; drag out.
    if can_paste {
        let pid = id.clone();
        e = e.on_press(move |s: &mut AppState, tx: &mut Tx| s.tray_paste_row(pid.clone(), tx));
        e = k.fx.press_site(e, 0.985, "TRY-30", 0);
    }
    if can_drag {
        let (did, sid, pid) = (id.clone(), id.clone(), id.clone());
        e = e
            .drag_out(move |s: &AppState| s.tray_drag_item(&did))
            .on_drag_start(move |s: &mut AppState, tx: &mut Tx| s.tray_drag_started(&sid, tx))
            .on_pressing_change(move |s: &mut AppState, down, _tx: &mut Tx| {
                if down {
                    s.tray_prefetch_drag(&pid);
                }
            });
    }
    e
}

fn row_move_button(id: &str, open: bool, k: Ctx) -> El {
    let (size, stroke) = ic::ACTION;
    let (cs, cstroke) = ic::MOVE_CHEVRON;
    let mid = id.to_owned();
    let chevron = k.motion.part("TRY-45", 1);
    let b = row()
        .key(format!("move-{id}"))
        .role("button")
        .label("Move to lane")
        .help("Move to lane")
        .help_delay(HELP_DELAY)
        .w(t::MOVE_W)
        .h(t::ACTION)
        .gap(t::MOVE_GLYPH_GAP)
        .radius(t::BUTTON_RADIUS)
        .justify_center()
        .items_center()
        .fill(color(t::CHIP_FILL))
        .hover_group()
        .child(icon(Icon::FolderInput, size, stroke, c::MUTED).group_color(color(c::INK)))
        .child(
            icon(Icon::ChevronDown, cs, cstroke, c::MUTED)
                .group_color(color(c::INK))
                .rotate(if open { std::f32::consts::PI } else { 0.0 })
                .rotate_motion(chevron.enter),
        )
        .on_press(move |s: &mut AppState| s.tray_toggle_menu(Menu::RowMove(mid.clone())));
    k.fx.hover_fill_at(b, t::CHIP_HOVER, "TRY-41")
}

fn clip_row(s: &AppState, clip: &Clip, k: Ctx) -> El {
    let id = clip.id.clone();
    let hover_m = k.motion.part("TRY-59", 2);
    let can_drag = clip.kind == ClipKind::Text || clip.has_image;
    let mut e = row()
        .key(format!("clip-{id}"))
        .role("listitem")
        .label(clip.label.clone())
        .gap(t::CLIP_GAP)
        .items_center()
        .radius(t::CLIP_RADIUS)
        .padding(t::CLIP_PAD)
        .hover_group()
        .hover_fill(color(t::ROW_HOVER))
        .hover_motion(hover_m.enter, hover_m.exit)
        .cursor(Cursor::Pointer)
        .keyboard_focus_only();
    e = row_presence(e, k, ("TRY-59", 0), ("TRY-59", 1));
    if let Some(f) = s.tray_ui.flash.as_ref().filter(|f| f.id == id) {
        e = e.child(flash_overlay(f.seq, k));
    }
    let glyph = match (clip.kind, clip.is_url) {
        (ClipKind::Image, _) => Icon::Image,
        (_, true) => Icon::Link2,
        _ => Icon::StickyNote,
    };
    let (gs, gstroke) = ic::CLIP;
    let tile = row()
        .size(space::TRAY_CLIP_TILE, space::TRAY_CLIP_TILE)
        .radius(t::CLIP_TILE_RADIUS)
        .clip_rounded(t::CLIP_TILE_RADIUS)
        .justify_center()
        .items_center();
    let tile = match (clip.kind, s.tray_ui.thumbs.clip(&id)) {
        (ClipKind::Image, Some(img)) => tile.child(
            el().w_full()
                .h_full()
                .pixels_fit(img.pixels(), SurfaceFit::Fill),
        ),
        _ => tile.child(icon(glyph, gs, gstroke, TintName::Sky.tint().tile_ink)),
    };
    e = e.child(shadow(tile, t::CLIP_TILE));
    let preview = quickboard_core::search::compact(clip.value.as_deref().unwrap_or(&clip.label));
    let source = clip
        .source_app
        .as_deref()
        .map(str::trim)
        .filter(|a| !a.is_empty());
    let when = relative_time(clip.captured_at);
    let differs = !preview.is_empty() && preview != clip.label;
    let second = if differs {
        preview.clone()
    } else if let Some(src) = source {
        format!("From {src}")
    } else {
        when.clone()
    };
    let mut text_col = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(
            text(clip.label.clone())
                .font(font(tt::ROW_TITLE))
                .color(color(c::INK))
                .truncate(),
        )
        .child(
            text(second)
                .font(font(tt::ROW_META))
                .color(color(c::FAINT))
                .truncate(),
        );
    if differs {
        let third = match source {
            Some(src) => format!("{src} \u{b7} {when}"),
            None => when,
        };
        text_col = text_col.child(
            text(third)
                .font(font(tt::CLIP_TIME))
                .font_features([(*b"tnum", 1)])
                .color(color(c::FAINTER))
                .truncate(),
        );
    }
    e = e.child(text_col);
    let mut actions = row().key("actions").gap(t::ACTION_GAP).items_center();
    let (pid, sid, tid, rid) = (id.clone(), id.clone(), id.clone(), id.clone());
    actions = actions
        .child(
            action_button(
                format!("paste-{id}"),
                "Paste",
                Icon::CornerDownLeft,
                c::MUTED,
                false,
                k,
            )
            .on_press(move |s: &mut AppState, tx: &mut Tx| s.tray_paste_clip(pid.clone(), tx)),
        )
        .child(
            action_button(
                format!("save-{id}"),
                "Save",
                Icon::Bookmark,
                c::MUTED,
                false,
                k,
            )
            .on_press(move |s: &mut AppState| s.tray_save_clip(sid.clone())),
        )
        .child(
            action_button(
                format!("stage-{id}"),
                "Stage",
                Icon::FolderInput,
                c::MUTED,
                false,
                k,
            )
            .on_press(move |s: &mut AppState, tx: &mut Tx| s.tray_stage_clip(tid.clone(), tx)),
        )
        .child(
            action_button(format!("remove-{id}"), "Remove", Icon::X, c::FAINT, true, k)
                .on_press(move |s: &mut AppState| s.tray_remove_clip(rid.clone())),
        );
    e = e.child(actions);
    let cid = id.clone();
    e = e.on_press(move |s: &mut AppState, tx: &mut Tx| s.tray_paste_clip(cid.clone(), tx));
    e = k.fx.press_site(e, 0.985, "TRY-30", 0);
    if can_drag {
        let did = id.clone();
        e = e.drag_out(move |s: &AppState| s.tray_clip_drag_item(&did));
    }
    e
}

/// "now", "5m ago", … like the TS `relativeTime`, from a capture time in ms.
pub fn relative_time(captured_ms: i64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    crate::summon::view::relative_time(captured_ms, now)
}

// --- Footer (TRY-48 to TRY-54) --------------------------------------------------------------

fn footer_button(key: &str, label: &str, glyph: Option<Icon>, k: Ctx) -> El {
    let mut b = row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .gap(t::FOOTER_BUTTON_GAP)
        .items_center()
        .px(t::FOOTER_BUTTON_PAD_X)
        .py(t::FOOTER_BUTTON_PAD_Y)
        .radius(t::FOOTER_BUTTON_RADIUS);
    if let Some(g) = glyph {
        let (size, stroke) = ic::FOOTER;
        b = b.child(icon(g, size, stroke, c::MUTED).transition(Transition::none()));
    }
    // TS footer buttons and labels swap without motion (TRY-49, TRY-50): no default fades.
    b = b.child(
        text(label.to_owned())
            .font(font(tt::FOOTER))
            .color(color(c::MUTED))
            .transition(Transition::none()),
    );
    k.fx.hover_fill_at(b, t::FOOTER_HOVER, "TRY-41")
}

fn chevron(open: bool, k: Ctx, site: &str) -> El {
    let (size, stroke) = ic::FOOTER_CHEVRON;
    icon(Icon::ChevronDown, size, stroke, c::MUTED)
        .transition(Transition::none())
        .rotate(if open { std::f32::consts::PI } else { 0.0 })
        .rotate_motion(k.motion.part(site, 0).enter)
}

fn footer_bar(key: &str) -> El {
    row()
        .key(key.to_owned())
        .gap(t::FOOTER_GAP)
        .items_center()
        .px(t::FOOTER_PAD_X)
        .py(t::FOOTER_PAD_Y)
        .border_sides([1.0, 0.0, 0.0, 0.0], color(t::FOOTER_BORDER))
        .border_layout()
}

fn footer(s: &AppState, k: Ctx) -> Option<El> {
    let ui_ = &s.tray_ui;
    if ui_.view == View::Board {
        let rows = s.tray_rows();
        if rows.is_empty() {
            return None;
        }
        let n = s.tray_selected_count();
        let hint = if n > 0 {
            format!("{n} selected \u{b7} drag any out")
        } else {
            copy::BOARD_HINT.to_owned()
        };
        let mut bar = footer_bar("board-footer").child(
            text(hint)
                .font(font(tt::FOOTER_HINT))
                .color(color(c::FAINT))
                .truncate()
                .shrink(),
        );
        if n > 0 {
            bar = bar.child(el().grow(1.0)).child(
                footer_button("board-clear", "Clear", None, k)
                    .on_press(|s: &mut AppState| s.tray_ui.selected.clear()),
            );
        }
        return Some(bar);
    }
    let shows =
        (ui_.view == View::Shelf && !s.board.tray.is_empty()) || ui_.view == View::Clipboard;
    if !shows {
        return None;
    }
    let m = k.motion.part("TRY-48", 0);
    let mut bar = footer_bar("tray-footer")
        .transition(Transition::opacity().hold_layout())
        .transition_motion(m.enter, m.exit);
    if ui_.view == View::Shelf {
        let (ids, picked) = s.tray_save_ids();
        if !ids.is_empty() {
            let label = if picked {
                format!("Save {} to board", ids.len())
            } else if matches!(ui_.lane, Lane::Named(_)) {
                "Save lane to board".to_owned()
            } else {
                "Save all to board".to_owned()
            };
            let (size, stroke) = ic::SAVE;
            let save = row()
                .key("tray-save")
                .role("button")
                .label(label.clone())
                .gap(t::FOOTER_BUTTON_GAP)
                .items_center()
                .px(t::FOOTER_BUTTON_PAD_X)
                .py(t::FOOTER_BUTTON_PAD_Y)
                .radius(t::FOOTER_BUTTON_RADIUS)
                .fill(color(c::INK))
                .child(icon(Icon::Check, size, stroke, c::ELEV).transition(Transition::none()))
                .child(
                    text(label)
                        .font(font(tt::FOOTER_STRONG))
                        .color(color(c::ELEV))
                        .transition(Transition::none()),
                )
                .on_press(|s: &mut AppState, tx: &mut Tx| s.tray_save_to_board(tx));
            bar =
                bar.child(k.fx.press_site(save.transition(Transition::none()), 0.95, "TRY-51", 1));
        }
        if s.tray_selected_count() > 0 && !s.board.lanes.is_empty() {
            let open = ui_.menu == Some(Menu::FooterMove);
            let mv = footer_button("footer-move", "Move", Some(Icon::FolderInput), k)
                .px(t::FOOTER_MOVE_PAD_X)
                .gap(t::FOOTER_MOVE_GAP)
                .child(chevron(open, k, "TRY-50"))
                .on_press(|s: &mut AppState| s.tray_toggle_menu(Menu::FooterMove))
                .transition(Transition::none());
            bar = bar.child(mv);
        }
        bar = bar.child(el().grow(1.0)).child(
            k.fx.press_site(
                footer_button("tray-clear", "Clear", Some(Icon::Trash2), k)
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.tray_clear(tx)),
                0.95,
                "TRY-51",
                1,
            ),
        );
    } else {
        let on = s.board.settings.clipboard_history;
        bar = bar.child(
            k.fx.press_site(
                footer_button(
                    "history-toggle",
                    if on {
                        "Pause History"
                    } else {
                        "Resume History"
                    },
                    None,
                    k,
                )
                .on_press(move |s: &mut AppState| s.tray_set_history(!on)),
                0.95,
                "TRY-52",
                1,
            ),
        );
        if !s.board.clips.is_empty() {
            let open = ui_.menu == Some(Menu::ClearClips);
            bar = bar.child(el().grow(1.0)).child(
                footer_button("clear-clips", "Clear", Some(Icon::Trash2), k)
                    .child(chevron(open, k, "TRY-53"))
                    .on_press(|s: &mut AppState| s.tray_toggle_menu(Menu::ClearClips)),
            );
        }
    }
    Some(bar)
}

// --- Menus (TRY-42, TRY-46, TRY-50, TRY-53, TRY-55) ----------------------------------------

fn lane_targets(
    s: &AppState,
    k: Ctx,
    on: impl Fn(Option<String>) -> Box<dyn Fn(&mut AppState, &mut Tx)>,
) -> Vec<El> {
    let mut items: Vec<El> = s
        .board
        .lanes
        .iter()
        .map(|l| {
            let f = on(Some(l.clone()));
            menu::tone_item(
                format!("move-to-{l}"),
                Some(Icon::Layers),
                l,
                ItemTone::Strong,
                false,
                false,
                k.motion,
            )
            .on_press(move |s: &mut AppState, tx: &mut Tx| f(s, tx))
        })
        .collect();
    let f = on(None);
    items.push(
        menu::tone_item(
            "move-to-unsorted".into(),
            Some(Icon::Inbox),
            "Unsorted",
            ItemTone::Quiet,
            false,
            false,
            k.motion,
        )
        .on_press(move |s: &mut AppState, tx: &mut Tx| f(s, tx)),
    );
    items
}

fn menu(s: &AppState, k: Ctx) -> Option<El> {
    let m = s.tray_ui.menu.as_ref()?;
    Some(match m {
        Menu::LaneOptions(name) => {
            let (rn, dn) = (name.clone(), name.clone());
            let surface = menu::surface(
                "lane-menu",
                "lane-dots",
                Side::Bottom,
                Align::Start,
                t::LANE_MENU_MIN_W,
                f32::INFINITY,
                t::MENU,
            )
            .child(
                menu::tone_item(
                    "menu-rename".into(),
                    Some(Icon::Pencil),
                    "Rename",
                    ItemTone::Strong,
                    true,
                    false,
                    k.motion,
                )
                .on_press(move |s: &mut AppState, tx: &mut Tx| {
                    s.tray_edit_lane(Some(rn.clone()), tx)
                }),
            )
            .child(
                menu::tone_item(
                    "menu-delete".into(),
                    Some(Icon::Trash2),
                    "Delete",
                    ItemTone::Danger,
                    true,
                    false,
                    k.motion,
                )
                .on_press(move |s: &mut AppState, tx: &mut Tx| s.tray_delete_lane(dn.clone(), tx)),
            );
            menu::enter_only(surface, 0.92, -4.0, k.motion.part("TRY-42", 1))
        }
        Menu::RowMove(id) => {
            let trigger = format!("move-{id}");
            let id = id.clone();
            let surface = menu::surface(
                "row-move-menu",
                &trigger,
                Side::Bottom,
                Align::Start,
                t::ROW_MENU_MIN_W,
                t::ROW_MENU_MAX_H,
                t::MENU,
            )
            .children(lane_targets(s, k, |lane| {
                let id = id.clone();
                Box::new(move |s: &mut AppState, tx: &mut Tx| {
                    s.tray_move_row(id.clone(), lane.clone(), tx)
                })
            }));
            menu::enter_only(
                surface.scroll(ScrollSpec::default()),
                0.96,
                -3.0,
                k.motion.part("TRY-46", 0),
            )
        }
        Menu::FooterMove => {
            let surface = menu::surface(
                "footer-move-menu",
                "footer-move",
                Side::Top,
                Align::Start,
                t::POPOVER_MIN_W,
                t::POPOVER_MAX_H,
                t::POPOVER,
            )
            .child(menu::header("Move to"))
            .children(lane_targets(s, k, |lane| {
                Box::new(move |s: &mut AppState, tx: &mut Tx| {
                    let ids: Vec<String> = s.tray_ui.selected.iter().cloned().collect();
                    s.tray_move(ids, lane.clone(), tx)
                })
            }));
            menu::popover_motion(surface, k.motion.part("TRY-50", 1))
        }
        Menu::ClearClips => {
            let item = |key: &str, label: &str, tone, secs: Option<i64>| {
                menu::tone_item(key.into(), None, label, tone, false, false, k.motion)
                    .on_press(move |s: &mut AppState, tx: &mut Tx| s.tray_clear_clips(secs, tx))
            };
            let surface = menu::surface(
                "clear-clips-menu",
                "clear-clips",
                Side::Top,
                Align::End,
                t::POPOVER_MIN_W,
                f32::INFINITY,
                t::POPOVER,
            )
            .child(menu::header("Clear recent"))
            .child(item(
                "clear-15m",
                "Last 15 min",
                ItemTone::Strong,
                Some(15 * 60),
            ))
            .child(item(
                "clear-1h",
                "Last hour",
                ItemTone::Strong,
                Some(60 * 60),
            ))
            .child(item("clear-all", "All clips", ItemTone::Danger, None));
            menu::popover_motion(surface, k.motion.part("TRY-53", 1))
        }
        Menu::Environment => {
            let current = s.tray_board_env();
            let mut surface = menu::surface(
                "env-menu",
                "env-picker",
                Side::Bottom,
                Align::Start,
                t::ENV_MENU_MIN_W,
                t::ENV_MENU_MAX_H,
                t::MENU,
            );
            if s.board.environments.is_empty() {
                surface = surface.child(
                    row().px(10.0).py(8.0).child(
                        text("No environments yet")
                            .font(font(tt::MENU_QUIET))
                            .color(color(c::FAINT)),
                    ),
                );
            }
            for env in &s.board.environments {
                let active = current.as_deref() == Some(env.name.as_str());
                let name = env.name.clone();
                surface = surface.child(
                    menu::tone_item(
                        format!("env-{}", env.name),
                        None,
                        &env.name,
                        if active {
                            ItemTone::Strong
                        } else {
                            ItemTone::Muted
                        },
                        true,
                        active,
                        k.motion,
                    )
                    .on_press(move |s: &mut AppState| s.tray_set_board_env(name.clone())),
                );
            }
            menu::enter_only(
                surface.scroll(ScrollSpec::default()),
                0.92,
                -4.0,
                k.motion.part("TRY-55", 1),
            )
        }
    })
}

// --- Drop overlay (TRY-09, TRY-10) ---------------------------------------------------------

fn drop_overlay(k: Ctx) -> El {
    let fade = k.motion.part("TRY-09", 0);
    let (size, stroke) = ic::DROP;
    let mut circle = row()
        .key("drop-icon")
        .size(t::DROP_ICON, t::DROP_ICON)
        .radius(radius::FULL)
        .fill(color(c::INK))
        .justify_center()
        .items_center()
        .child(icon(Icon::Download, size, stroke, c::ELEV));
    if let Some(seq) = drop_pop(k.motion) {
        circle = circle.sequence(seq);
    }
    let circle = shadow(circle, t::DROP_ICON_SHADOW);
    col()
        .key("tray-drop")
        .role("status")
        .label(copy::DROP_TITLE)
        .pin(
            Some(t::DROP_INSET),
            Some(t::DROP_INSET),
            Some(t::DROP_INSET),
            Some(t::DROP_INSET),
        )
        .radius(t::DROP_RADIUS)
        .border(t::DROP_BORDER, color(t::DROP_BORDER_COLOR))
        .border_dash(6.0, 4.0)
        .fill(color(t::DROP_FILL))
        .backdrop_blur(t::DROP_BLUR)
        .gap(t::DROP_GAP)
        .justify_center()
        .items_center()
        .transition(Transition::opacity())
        .transition_motion(fade.enter, fade.exit)
        .child(circle)
        .child(
            text(copy::DROP_TITLE)
                .font(font(tt::DROP_TITLE))
                .color(color(c::INK)),
        )
        .child(
            text(copy::DROP_HINT)
                .font(font(tt::DROP_HINT))
                .color(color(c::FAINT)),
        )
}

/// TRY-10: scale .85 → 1.08 → 1 and y 5 → 0 over 0.42 s on the overshooting ease.
fn drop_pop(motion: Motion) -> Option<rune::Sequence> {
    use rune::{Beat, Easing};
    use std::sync::OnceLock;
    let m = motion.part("TRY-10", 0);
    let d = f64::from(m.enter.curve.logical_duration());
    if d <= 0.0 {
        return None;
    }
    static BEATS: OnceLock<&'static [Beat]> = OnceLock::new();
    let ease = Easing::cubic(0.34, 1.4, 0.5, 1.0);
    let beats = BEATS.get_or_init(|| {
        Box::leak(Box::new([
            Beat::new(0.0).scale(0.85).translate(0.0, 5.0),
            Beat::new(d / 2.0)
                .scale(1.08)
                .translate(0.0, 1.0)
                .easing(ease),
            Beat::new(d).easing(ease),
        ]))
    });
    Some(rune::Sequence::new(beats))
}
