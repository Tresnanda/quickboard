//! The Summon panel's view (SUM-05 to SUM-25): a 620 pt card pinned to the top of the
//! transparent 700 × 540 window, 40 pt in, hugging its content up to 460 pt.
//!
//! Keys tests and agents use: `summon-card`, `summon-query`, `scope-all`, `scope-env-<name>`,
//! `scope-back`, `scope-cat-<name>`, `section-label`, `summon-results`, `item-<id>`,
//! `clip-<id>`, `recent-copies`, `summon-save`, `summon-footer`, `summon-flash`.

use quickboard_core::search::scope_categories;
use quickboard_core::{Clip, Item};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::summon::{self as t, icon as ic, text as tx_};
use quickboard_theme::tint::{category_tint, TintName};
use quickboard_theme::typography::role;
use quickboard_theme::window::SUMMON as WINDOW;
use quickboard_theme::{icons, radius, shadow, space, Icon};
use rune::{col, el, row, text, text_input, Anim, Cx, El, ScrollSpec, SurfaceFit, Transition, Tx};

use super::{content_type, is_image_file, results, rows, Entrance, Row};
use crate::motion::Motion;
use crate::state::{AppState, Boot};
use crate::style::{color, font, icon, shadow as with_shadow};

/// Clicks in the panel leave the caret in the search field, as the TS panel's input kept it.
fn keep_caret(tx: &mut Tx) {
    tx.focus(QUERY_KEY, false);
}

/// The search field's key.
pub const QUERY_KEY: &str = "summon-query";

/// The panel.
pub fn summon_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let motion = s.motion();
    if motion.reduce {
        cx.reduced_motion(true);
    }
    let reduced = cx.is_reduced_motion();
    let card = WINDOW.card.expect("Summon has a card");
    let root = col()
        .key("summon")
        .w_full()
        .h_full()
        .padding(card.inset)
        .items_center()
        .on_pointer_move(|s: &mut AppState, p| s.summon.pointer_at(p.x, p.y))
        .on_key_preview(|s: &mut AppState, ev, tx| s.summon_key(ev, tx));
    let body = match &s.boot {
        Boot::Ready => panel(s, motion, reduced),
        boot => vec![boot_note(boot)],
    };
    root.child(card_el(s, motion, body))
}

/// The card surface, remounted per open so its entrance replays (SUM-06, SUM-07).
fn card_el(s: &AppState, motion: Motion, body: Vec<El>) -> El {
    let card = WINDOW.card.expect("Summon has a card");
    let mut surface = col()
        .key(format!("summon-card-{}", s.summon.entrance))
        .role("dialog")
        .label("Summon")
        .w(card.width)
        .max_w_full()
        .max_h(card.max_height)
        .radius(card.radius)
        .fill(color(literal::SUMMON_CARD))
        .origin(0.5, 0.0);
    if let Some(entrance) = card_entrance(motion) {
        surface = if s.summon.entrance_stage == Entrance::Played {
            surface.sequence(entrance)
        } else {
            // The reveal frame: the entrance starts transparent on the next one.
            surface.opacity(0.0)
        };
    }
    let inner = col()
        .key("summon-card")
        .w_full()
        .max_h(card.max_height)
        .min_h(0.0)
        .clip_rounded(card.radius)
        .children(body);
    with_shadow(surface, shadow::SUMMON_CARD).child(inner)
}

/// SUM-06 as a one-shot keyframe pair (opacity 0 → 1, scale 0.985 → 1, y −4 → 0) on the render
/// clock. A transition can't carry it: showing a hidden window is a settling commit, and Rune
/// lands every entrance in it, so the remounted card would simply appear.
fn card_entrance(motion: Motion) -> Option<rune::Sequence> {
    use rune::{Beat, Curve};
    use std::sync::OnceLock;
    static BEATS: [OnceLock<Option<&'static [Beat]>>; 2] = [OnceLock::new(), OnceLock::new()];
    let beats = BEATS[motion.set as usize].get_or_init(|| {
        let Curve::Tween { duration, easing } = motion.part("SUM-06", 0).enter.curve else {
            return None;
        };
        let beats = [
            Beat::new(0.0)
                .opacity(0.0)
                .scale(0.985)
                .translate(0.0, -4.0),
            Beat::new(f64::from(duration)).easing(easing),
        ];
        Some(Box::leak(Box::new(beats)))
    });
    beats.map(rune::Sequence::new)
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
    row()
        .key(key)
        .px(t::PAD_X)
        .h(space::SUMMON_INPUT_HEIGHT)
        .items_center()
        .child(
            text(message)
                .font(font(role::SUMMON_INPUT))
                .color(color(c::FAINT))
                .truncate(),
        )
}

fn panel(s: &AppState, motion: Motion, reduced: bool) -> Vec<El> {
    let r = results(s);
    let rows = rows(&r);
    let query = s.summon.query_text().trim();
    let label = if !query.is_empty() && rows.is_empty() {
        "New".to_owned()
    } else if query.is_empty() {
        "Recent".to_owned()
    } else {
        let n = rows.len();
        format!("{n} result{}", if n == 1 { "" } else { "s" })
    };
    vec![
        search_row(s),
        divider(),
        chips(s, motion, reduced),
        section_label(label),
        list(s, &rows, motion, reduced),
        footer(s, motion),
    ]
}

// --- Search (SUM-05, SUM-08) ---------------------------------------------------------------

fn search_row(s: &AppState) -> El {
    let (size, stroke) = ic::SEARCH;
    let field = text_input(&s.summon.query, font(role::SUMMON_INPUT))
        .key(QUERY_KEY)
        .label("Search")
        .single_line()
        .grow(1.0)
        .shrink()
        .h(space::SUMMON_INPUT_HEIGHT)
        .align_y(rune::Align::Center)
        .color(color(c::INK))
        .caret_color(color(c::INK))
        .placeholder(super::copy::PLACEHOLDER, color(c::FAINTER))
        .spellcheck(false)
        .autocorrect(false)
        .on_edit(|s: &mut AppState| &mut s.summon.query)
        .on_input_change(|s: &mut AppState, _| s.summon_query_changed());
    row()
        .key("summon-search")
        .px(t::PAD_X)
        .gap(t::SEARCH_GAP)
        .items_center()
        .child(icon(Icon::Search, size, stroke, c::FAINT))
        .child(field)
        .child(kbd("esc"))
}

/// The hairline under the search row: transparent → black/7% → transparent, 14 pt in.
fn divider() -> El {
    let mid = color(overlay::HAIRLINE);
    el().key("summon-divider")
        .h(1.0)
        .mx(space::SUMMON_DIVIDER_INSET)
        .linear_gradient(
            std::f32::consts::FRAC_PI_2,
            [(0.0, mid.alpha(0.0)), (0.5, mid), (1.0, mid.alpha(0.0))],
        )
}

/// A key cap (SUM-08): 18 tall, white, hairline border, 10.5 semibold muted.
fn kbd(label: &str) -> El {
    let cap = row()
        .h(t::KBD_H)
        .min_w(t::KBD_H)
        .px(t::KBD_PAD_X)
        .justify_center()
        .items_center()
        .radius(radius::KBD)
        .fill(color(c::ELEV))
        .border(1.0, color(overlay::HAIRLINE))
        .child(
            text(label.to_owned())
                // `<kbd>`: the monospace family.
                .font(font(role::KBD).mono())
                .color(color(c::MUTED)),
        );
    with_shadow(cap, shadow::KBD)
}

// --- Scope chips (SUM-09 to SUM-13) --------------------------------------------------------

fn chips(s: &AppState, motion: Motion, reduced: bool) -> El {
    let swap = motion.part("SUM-09", 0);
    let incoming = motion.part("SUM-09", 1);
    let group_key = s.summon.scope_env.clone().unwrap_or_else(|| "root".into());
    let mut group = row()
        .key(format!("scope-{group_key}"))
        .gap(space::CHIP_GAP)
        .items_center()
        .transition(Transition::asymmetric(
            Transition::offset(8.0, 0.0).combined(Transition::opacity()),
            Transition::offset(-8.0, 0.0).combined(Transition::opacity()),
        ))
        .transition_motion(incoming.enter, swap.exit)
        // `mode="wait"`: the new group comes in once the old one has left.
        .enter_delay(swap.exit_duration());
    match &s.summon.scope_env {
        None => {
            group = group.child(chip("scope-all", "All", true, s, motion, reduced));
            for env in &s.board.environments {
                let id = env.id.clone();
                group = group.child(
                    chip(
                        &format!("scope-env-{}", env.name),
                        &env.name,
                        false,
                        s,
                        motion,
                        reduced,
                    )
                    .on_press(move |s: &mut AppState, tx: &mut Tx| {
                        s.summon_scope_env(Some(id.clone()));
                        keep_caret(tx);
                    }),
                );
            }
        }
        Some(env_id) => {
            let name = s
                .board
                .environments
                .iter()
                .find(|e| &e.id == env_id)
                .map(|e| e.name.clone())
                .unwrap_or_default();
            group = group.child(back_pill(&name, motion, reduced));
            group = group.child(
                chip(
                    "scope-all",
                    "All",
                    s.summon.scope_cat.is_none(),
                    s,
                    motion,
                    reduced,
                )
                .on_press(|s: &mut AppState, tx: &mut Tx| {
                    s.summon_scope_category(None);
                    keep_caret(tx);
                }),
            );
            for cat in scope_categories(&s.board.items, Some(env_id)) {
                let active = s.summon.scope_cat.as_deref() == Some(cat.as_str());
                let name = cat.clone();
                group = group.child(
                    chip(
                        &format!("scope-cat-{cat}"),
                        &cat,
                        active,
                        s,
                        motion,
                        reduced,
                    )
                    .on_press(move |s: &mut AppState| s.summon_scope_category(Some(name.clone()))),
                );
            }
        }
    }
    row()
        .key("summon-chips")
        .px(t::CHIPS_PAD_X)
        .pt(t::CHIPS_PAD_TOP)
        .pb(t::CHIPS_PAD_BOTTOM)
        .scroll_x()
        .child(group)
}

/// Press feel shared by chips and the back pill (SUM-11, SUM-13): 0.93 while held, none under
/// reduced motion.
fn pressable(e: El, site: &str, scale: f32, motion: Motion, reduced: bool) -> El {
    if reduced {
        return e;
    }
    let press = motion.part(site, 0);
    e.press_scale(scale).press_motion(press.enter, press.exit)
}

fn chip(key: &str, label: &str, active: bool, s: &AppState, motion: Motion, reduced: bool) -> El {
    let pill_motion = motion.part("SUM-10", 0);
    let pill = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(radius::FULL);
    let pill = if active {
        pill.key("scope-pill")
            .fill(color(c::INK))
            // One id per chip row: the pill glides between chips of a row (SUM-10) and comes
            // and goes with its row on a drill (SUM-09) rather than flying across.
            .matched(format!(
                "scope-pill-{}-{}",
                s.summon.generation,
                s.summon.scope_env.as_deref().unwrap_or("root")
            ))
            // Behind the chip's label while it glides, not lifted over the window.
            .matched_in_place()
            .matched_motion(pill_motion.enter_spring())
    } else {
        pill.fill(color(overlay::CHIP))
    };
    let ink = if active { c::ELEV } else { c::MUTED };
    let mut label_el = text(label.to_owned())
        .font(font(role::CHIP))
        .color(color(ink));
    if !active {
        // SUM-12: muted → ink on hover, instantly.
        label_el = label_el.group_color(color(c::INK));
    }
    let e = row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .checked(active)
        .hover_group()
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
        .keyboard_focus_only()
        .px(space::CHIP_PADDING_X)
        .py(space::CHIP_PADDING_Y)
        .items_center()
        .child(pill)
        .child(label_el);
    pressable(e, "SUM-11", 0.93, motion, reduced)
}

fn back_pill(name: &str, motion: Motion, reduced: bool) -> El {
    let (size, stroke) = ic::BACK;
    let e = row()
        .key("scope-back")
        .role("button")
        .label(format!("Back from {name}"))
        .pl(t::BACK_PAD_LEFT)
        .pr(space::CHIP_PADDING_X)
        .py(space::CHIP_PADDING_Y)
        .gap(t::BACK_GAP)
        .items_center()
        .radius(radius::FULL)
        .fill(color(c::INK))
        .keyboard_focus_only()
        .child(icon(Icon::ChevronLeft, size, stroke, c::ELEV))
        .child(
            text(name.to_owned())
                .font(font(role::CHIP))
                .color(color(c::ELEV)),
        )
        .on_press(|s: &mut AppState, tx: &mut Tx| {
            s.summon_scope_env(None);
            keep_caret(tx);
        });
    pressable(e, "SUM-13", 0.93, motion, reduced)
}

// --- Results (SUM-14 to SUM-23) ------------------------------------------------------------

fn caps(label: &str) -> String {
    label.to_uppercase()
}

fn section_label(label: String) -> El {
    row()
        .key("section-label")
        .px(t::PAD_X)
        .pt(t::LABEL_PAD_TOP)
        .pb(t::LABEL_PAD_BOTTOM)
        .label(label.clone())
        .child(
            text(caps(&label))
                .font(font(role::CAPS_LABEL))
                .color(color(c::FAINTER)),
        )
}

fn list(s: &AppState, rows: &[Row], motion: Motion, reduced: bool) -> El {
    let mut list = col()
        .key("summon-results")
        .role("list")
        .label("Results")
        .px(t::LIST_PAD)
        .pb(t::LIST_PAD);
    if rows.is_empty() {
        list = list.child(save_button(s, motion, reduced));
    } else {
        let first_clip = rows.iter().position(|r| matches!(r, Row::Clip(_)));
        for (i, r) in rows.iter().enumerate() {
            if Some(i) == first_clip {
                list = list.child(copies_label());
            }
            let active = i == s.summon.idx;
            list = list.child(match r {
                Row::Item(item) => item_row(s, item, i, active, motion),
                Row::Clip(clip) => clip_row(s, clip, i, active, motion),
            });
        }
    }
    // Filtering swaps the rows at once (SUM-14, SUM-20: "the list is intentionally instant");
    // only the selection, the tile pop and the hint move.
    list.instant_changes()
        .scroll(ScrollSpec::default())
        .shrink()
        .min_h(0.0)
}

fn copies_label() -> El {
    row()
        .key("recent-copies")
        .px(t::COPIES_PAD_X)
        .pt(t::COPIES_PAD_TOP)
        .pb(t::COPIES_PAD_BOTTOM)
        .label("Recent copies")
        .child(
            text(caps("Recent copies"))
                .font(font(tx_::COPIES_LABEL))
                .color(color(c::FAINTER)),
        )
}

/// The white card that glides to the active row (SUM-15).
fn selection(s: &AppState, motion: Motion) -> El {
    let glide = motion.part("SUM-15", 0);
    let card = el()
        .key("selection")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(radius::SELECTION)
        .fill(color(c::ELEV))
        .matched(format!("sel-bg-{}", s.summon.generation))
        // In the row's paint order while it glides: lifted over the window, the card covered
        // the new row's title and subtitle until its spring settled (~0.3 s, seen on the Mac).
        .matched_in_place()
        .matched_motion(glide.enter_spring())
        .animated_changes();
    with_shadow(card, shadow::SUMMON_SELECTION)
}

/// The active row's hint, sliding in from the right (SUM-17).
fn hint(children: Vec<El>, max_w: Option<f32>, motion: Motion) -> El {
    let slide = motion.part("SUM-17", 0);
    let mut h = row()
        .key("hint")
        .pr(t::HINT_PAD_RIGHT)
        .gap(t::HINT_GAP)
        .items_center()
        .transition(Transition::offset(8.0, 0.0).combined(Transition::opacity()))
        .transition_motion(slide.enter, slide.exit)
        .animated_changes()
        .children(children);
    if let Some(w) = max_w {
        h = h.max_w(w).shrink();
    }
    h
}

fn hint_text(s: impl Into<String>) -> El {
    text(s.into())
        .font(font(tx_::HINT))
        .color(color(c::MUTED))
        .truncate()
}

fn row_text(title: &str, meta: String) -> El {
    col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(
            text(title.to_owned())
                .font(font(tx_::ROW_TITLE))
                .color(color(c::INK))
                .truncate(),
        )
        .child(
            text(meta)
                .mt(t::ROW_META_GAP)
                .font(font(tx_::ROW_META))
                .color(color(c::FAINT))
                .truncate(),
        )
}

fn row_shell(key: String, label: String, idx: usize) -> El {
    row()
        .key(key)
        .role("listitem")
        .label(label)
        .gap(t::ROW_GAP)
        .items_center()
        .radius(radius::SELECTION)
        .px(t::ROW_PAD)
        .py(t::ROW_PAD)
        .keyboard_focus_only()
        .on_hover(move |s: &mut AppState| s.summon_hover(idx))
        .on_press(move |s: &mut AppState, tx: &mut Tx| {
            keep_caret(tx);
            s.summon_pick(idx, tx);
        })
}

/// How an Item reads to assistive tech (and in tests).
pub fn item_label(item: &Item) -> String {
    crate::views::item_label(item)
}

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
        match content_type(s, item).as_str() {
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

fn item_row(s: &AppState, item: &Item, idx: usize, active: bool, motion: Motion) -> El {
    let tint = item_tint(s, item).tint();
    let (size, stroke) = ic::ROW;
    let pop = motion.part("SUM-16", 0);
    let thumb = (is_image_file(item) && !item.confidential)
        .then(|| s.thumbs.get(&item.id))
        .flatten();
    let tile = row()
        .key("tile")
        .size(space::SUMMON_TILE, space::SUMMON_TILE)
        .justify_center()
        .items_center()
        .scale(if active { 1.08 } else { 1.0 })
        .scale_motion(pop.enter)
        .animated_changes();
    let tile = match thumb {
        Some(img) => with_shadow(
            tile.radius(radius::TILE)
                .fill(color(tint.tile))
                .clip_rounded(radius::TILE)
                .child(
                    el().w_full()
                        .h_full()
                        .pixels_fit(img.pixels(), SurfaceFit::Fill),
                ),
            t::THUMB,
        ),
        None => tile.child(icon(item_icon(s, item), size, stroke, tint.tile_ink)),
    };
    let meta = format!("{} · {}", item.environment, item.category);
    let mut r = row_shell(format!("item-{}", item.id), item_label(item), idx);
    if active {
        r = r.child(selection(s, motion));
    }
    r = r.child(tile).child(row_text(&item.label, meta));
    if active {
        let (hs, hstroke) = ic::HINT;
        let content = if item.kind == quickboard_core::Kind::File {
            vec![hint_text("drag out")]
        } else {
            vec![
                icon(Icon::CornerDownLeft, hs, hstroke, c::MUTED),
                hint_text("paste"),
            ]
        };
        r = r.child(hint(content, None, motion));
    }
    r
}

/// "now", "5m ago", "3h ago", "Yesterday", "4d ago", or a date (`relativeTime`).
pub fn relative_time(captured_ms: i64, now_ms: i64) -> String {
    if captured_ms <= 0 {
        return String::new();
    }
    let diff = (now_ms - captured_ms).max(0) / 1000;
    let mins = diff / 60;
    if mins < 1 {
        return "now".into();
    }
    if mins < 60 {
        return format!("{mins}m ago");
    }
    let hours = mins / 60;
    if hours < 24 {
        return format!("{hours}h ago");
    }
    let days = hours / 24;
    if days == 1 {
        return "Yesterday".into();
    }
    if days < 7 {
        return format!("{days}d ago");
    }
    // `toLocaleDateString(undefined, { month: "short", day: "numeric" })` in en-US.
    let (_, m, d) = civil_from_days(captured_ms.div_euclid(86_400_000));
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!("{} {d}", MONTHS[(m - 1) as usize])
}

/// Days since 1970-01-01 to (year, month, day), proleptic Gregorian (UTC).
pub(crate) fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn clip_row(s: &AppState, clip: &Clip, idx: usize, active: bool, motion: Motion) -> El {
    let (size, stroke) = ic::ROW;
    let glyph = if clip.is_url {
        Icon::Link2
    } else {
        Icon::StickyNote
    };
    let tile = row()
        .key("tile")
        .size(space::SUMMON_TILE, space::SUMMON_TILE)
        .justify_center()
        .items_center()
        .radius(radius::TILE)
        .child(icon(glyph, size, stroke, TintName::Sky.tint().tile_ink));
    let preview = quickboard_core::search::compact(clip.value.as_deref().unwrap_or(&clip.label));
    let meta = if preview.is_empty() {
        "Copied text".to_owned()
    } else {
        preview
    };
    let mut r = row_shell(format!("clip-{}", clip.id), clip.label.clone(), idx);
    if active {
        r = r.child(selection(s, motion));
    }
    r = r.child(tile).child(row_text(&clip.label, meta));
    if active {
        let when = relative_time(clip.captured_at, now_ms());
        let source = clip
            .source_app
            .as_deref()
            .map(str::trim)
            .filter(|a| !a.is_empty());
        let line = match source {
            Some(app) => format!("{app} · {when}"),
            None => when,
        };
        let (hs, hstroke) = ic::HINT;
        r = r.child(hint(
            vec![
                icon(Icon::ClipboardList, hs, hstroke, c::MUTED),
                hint_text(line).shrink(),
            ],
            Some(t::HINT_MAX_W),
            motion,
        ));
    }
    r
}

/// Nothing listed: save what was typed (SUM-22, SUM-23).
fn save_button(s: &AppState, motion: Motion, reduced: bool) -> El {
    let query = s.summon.query_text().trim().to_owned();
    let can_save = !query.is_empty();
    let rise = motion.part("SUM-22", 0);
    let (size, stroke) = ic::PLUS;
    let tile = with_shadow(
        row()
            .size(space::SUMMON_TILE, space::SUMMON_TILE)
            .justify_center()
            .items_center()
            .radius(radius::TILE)
            .fill(color(c::INK))
            .child(icon(Icon::Plus, size, stroke, c::ELEV)),
        t::INK_TILE,
    );
    let label = if can_save {
        format!("Save \u{201c}{query}\u{201d} to board")
    } else {
        "Type or paste something to save".to_owned()
    };
    let mut b = row()
        .key("summon-save")
        .role("button")
        .label(label.clone())
        .w_full()
        .gap(t::ROW_GAP)
        .items_center()
        .radius(radius::SELECTION)
        .px(t::ROW_PAD)
        .py(t::SAVE_PAD_Y)
        .keyboard_focus_only()
        // A non-matching query mounts it in a typing commit, which Rune applies at once, so the
        // rise is a sequence; its exit was instant in the TS too.
        .transition(Transition::none())
        .sequence(rune::Sequence::new(crate::motion::rise_beats(
            "SUM-22", motion, rise.enter, 6.0,
        )))
        .child(tile)
        .child(
            text(label)
                .font(font(tx_::ROW_TITLE))
                .color(color(c::INK))
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    if can_save {
        b = with_shadow(b.fill(color(c::ELEV)), shadow::SUMMON_SAVE)
            .child(kbd("\u{2318}\u{21b5}"))
            .on_press(|s: &mut AppState, tx: &mut Tx| {
                keep_caret(tx);
                s.summon_save(tx);
            });
        if !reduced {
            let press = motion.part("SUM-23", 2);
            b = b.press_scale(0.985).press_motion(press.enter, press.exit);
        }
    }
    b
}

// --- Footer (SUM-24, SUM-25) ---------------------------------------------------------------

fn dot() -> El {
    el().size(t::DOT, t::DOT)
        .radius(radius::FULL)
        .fill(color(c::FAINTER))
}

fn footer_word(word: &str) -> El {
    text(word.to_owned())
        .font(font(tx_::FOOTER))
        .color(color(c::FAINT))
}

fn hints(motion: Motion, enter_after: f32) -> El {
    let fade = motion.part("SUM-24", 0);
    let pair = |cap: El, word: &str| {
        row()
            .gap(t::FOOTER_HINT_GAP)
            .items_center()
            .child(cap)
            .child(footer_word(word))
    };
    let (ds, dstroke) = ic::DROP;
    row()
        .key("footer-hints")
        .gap(t::FOOTER_GAP)
        .items_center()
        .transition(Transition::opacity())
        .transition_motion(fade.enter, fade.exit)
        .enter_delay(enter_after)
        .child(pair(kbd("\u{21b5}"), "paste"))
        .child(dot())
        .child(pair(kbd("\u{2318}\u{21b5}"), "save"))
        .child(dot())
        .child(pair(kbd("\u{21e5}"), "tray"))
        .child(dot())
        .child(pair(icon(Icon::Download, ds, dstroke, c::FAINT), "drop"))
}

fn flash(text_: &str, id: u64, motion: Motion, enter_after: f32) -> El {
    let pill = motion.part("SUM-24", 1);
    let badge_pop = motion.part("SUM-25", 0);
    let (cs, cstroke) = ic::CHECK;
    let ink = literal::SUCCESS_INK;
    let badge = row()
        .key("flash-badge")
        .size(t::FLASH_BADGE, t::FLASH_BADGE)
        .justify_center()
        .items_center()
        .radius(radius::FULL)
        .fill(color(ink))
        .child(icon(Icon::Check, cs, cstroke, c::ELEV))
        .transition(Transition::none())
        .sequence(
            rune::Sequence::new(crate::motion::pop_beats(
                "SUM-25",
                motion,
                badge_pop.enter,
                (0.0, -30.0),
            ))
            .delay(f64::from(enter_after + badge_pop.delay)),
        );
    row()
        .key(format!("summon-flash-{id}"))
        .role("status")
        .label(text_.to_owned())
        .gap(t::FLASH_GAP)
        .items_center()
        .transition(Transition::asymmetric(
            Transition::scale(0.8)
                .allow_small_scale()
                .combined(Transition::offset(0.0, 4.0)),
            Transition::offset(0.0, -4.0).combined(Transition::opacity()),
        ))
        .transition_motion(pill.enter, pill.exit)
        .enter_delay(enter_after)
        .child(badge)
        .child(
            text(text_.to_owned())
                .font(font(tx_::FLASH))
                .color(color(ink)),
        )
}

fn footer(s: &AppState, motion: Motion) -> El {
    // `mode="wait"`: whichever is leaving goes first, then the other comes in.
    let hints_out = motion.part("SUM-24", 0).exit_duration();
    let flash_out = motion.part("SUM-24", 1).exit_duration();
    let content = match &s.summon.flash {
        Some(f) => flash(&f.text, f.id, motion, hints_out),
        None => hints(motion, flash_out),
    };
    row()
        .key("summon-footer")
        .px(t::PAD_X)
        .py(t::FOOTER_PAD_Y)
        .items_center()
        .fill(color(t::FOOTER_FILL))
        .border_sides([1.0, 0.0, 0.0, 0.0], color(t::FOOTER_BORDER))
        // CSS `border-t` takes its point of height.
        .border_layout()
        .child(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_times_read_like_the_tray() {
        let now = 1_766_000_000_000;
        assert_eq!(relative_time(now - 10_000, now), "now");
        assert_eq!(relative_time(now - 5 * 60_000, now), "5m ago");
        assert_eq!(relative_time(now - 3 * 3_600_000, now), "3h ago");
        assert_eq!(relative_time(now - 26 * 3_600_000, now), "Yesterday");
        assert_eq!(relative_time(now - 4 * 86_400_000, now), "4d ago");
        // 2025-12-17 (UTC) minus 10 days.
        assert_eq!(relative_time(now - 10 * 86_400_000, now), "Dec 7");
        assert_eq!(relative_time(0, now), "");
    }
}
