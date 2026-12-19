//! Pickers: tint swatches, icon cells and a segmented control with a sliding ink pill.
//!
//! - [`swatch`]: a tint's card colour, ringed and checked when chosen (SHT-29).
//! - [`icon_cell`]: a 34 pt icon choice, ink when chosen (SHT-33).
//! - [`segment`]: one segment; give the chosen one's pill a `matched` id per control so it
//!   slides between segments (SHT-25). Lay several out with [`segmented`].
//! - [`segmented_control`]: Settings' compact control (SET-04): a grey track whose chosen
//!   segment is white with `shadow-sm`, swapping at once.

use quickboard_theme::board::{ink, picker as p};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::radius;
use quickboard_theme::settings as st;
use quickboard_theme::{Icon, TintName};
use rune::{el, row, text, Anim, El, Tx};

use super::{Fx, Pick};
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};

/// A tint swatch: `size` points with `radius`, the tint's card colour, a black/7 hairline. Chosen:
/// a 2 pt black/25 ring 1 pt out and a black/55 check at `check`.
pub fn swatch(
    key: impl Into<String>,
    tint: TintName,
    chosen: bool,
    size: f32,
    radius: f32,
    check: (f32, f32),
    fx: Fx,
) -> El {
    let t = tint.tint();
    let mut e = row()
        .key(key.into())
        .role("radio")
        .label(t.label)
        .checked(chosen)
        .focusable(true)
        .press_on_return()
        .size(size, size)
        .radius(radius)
        .justify_center()
        .items_center()
        .fill(color(t.card))
        .border_layout()
        .border(1.0, color(overlay::HAIRLINE));
    if chosen {
        e = e
            .outline(
                p::RING,
                p::RING_OFFSET,
                color(quickboard_theme::Rgba::black(0.25)),
            )
            .child(icon(
                Icon::Check,
                check.0,
                check.1,
                quickboard_theme::Rgba::black(0.55),
            ));
    }
    fx.press(e, quickboard_theme::board::button::PRESS_SCALE)
}

/// A row of the twelve tint swatches, `gap` apart, wrapping.
pub fn swatch_row(children: Vec<El>, gap: f32) -> El {
    row()
        .key("swatches")
        .flex_wrap()
        .gap(gap)
        .children(children)
}

/// An icon choice: 34 pt, radius 10; chosen is ink with a white glyph, else white with a
/// hairline and a muted glyph that darkens on hover.
pub fn icon_cell(key: impl Into<String>, label: &str, i: Icon, chosen: bool, fx: Fx) -> El {
    let (size, stroke) = quickboard_theme::board::icon::ICON_GRID;
    let mut e = row()
        .key(key.into())
        .role("radio")
        .label(label.to_owned())
        .checked(chosen)
        .focusable(true)
        .press_on_return()
        .size(p::ICON_CELL, p::ICON_CELL)
        .radius(p::ICON_CELL_RADIUS)
        .justify_center()
        .items_center()
        .border_layout()
        .border(
            1.0,
            color(if chosen {
                c::INK.with_alpha(0.0)
            } else {
                c::HAIR
            }),
        );
    e = if chosen {
        e.fill(color(c::INK)).child(icon(i, size, stroke, c::ELEV))
    } else {
        fx.hover_fill_instant(e.fill(color(c::ELEV)), c::INPUT_BG)
            .child(icon(i, size, stroke, c::MUTED))
    };
    fx.press(e, quickboard_theme::board::button::PRESS_SCALE)
}

/// One segment of a segmented control (34 tall, radius 10, 12 semibold, a 13 pt glyph). The
/// chosen segment holds an ink pill whose `matched` id is `pill_id`, so the pill slides between
/// segments (SHT-25); idle ones are `#f4f4f6` and lighten on hover.
pub fn segment(
    key: impl Into<String>,
    label: &str,
    glyph: Option<Icon>,
    chosen: bool,
    pill_id: &str,
    fx: Fx,
) -> El {
    let slide = fx.part("SHT-25", 0);
    let ink_c = if chosen { c::ELEV } else { ink::SEGMENT_TEXT };
    let mut e = row()
        .key(key.into())
        .role("radio")
        .label(label.to_owned())
        .checked(chosen)
        .focusable(true)
        .press_on_return()
        .h(p::SEGMENT_H)
        .grow(1.0)
        .shrink()
        .flex_basis(0.0)
        .gap(6.0)
        .justify_center()
        .items_center()
        .radius(p::SEGMENT_RADIUS);
    if chosen {
        e = e.child(
            el().key("segment-pill")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(p::SEGMENT_RADIUS)
                .fill(color(c::INK))
                .matched(pill_id.to_owned())
                // Behind the label while it slides, not lifted over the window.
                .matched_in_place()
                .matched_motion(slide.enter_spring()),
        );
    } else {
        e = fx.hover_fill_instant(e.fill(color(ink::SEARCH_BG)), c::HAIR_SOFT);
    }
    if let Some(g) = glyph {
        let (size, stroke) = quickboard_theme::board::icon::SEGMENT;
        e = e.child(icon(g, size, stroke, ink_c));
    }
    e = e.child(
        text(label.to_owned())
            .font(font(quickboard_theme::board::text::SEGMENT))
            .color(color(ink_c)),
    );
    fx.press(e, quickboard_theme::board::button::PRESS_SCALE)
}

/// Segments side by side, 6 pt apart, sharing the width.
pub fn segmented(key: impl Into<String>, label: &str, segments: Vec<El>) -> El {
    row()
        .key(key.into())
        .role("radiogroup")
        .label(label.to_owned())
        .w_full()
        .gap(p::SEGMENT_GAP)
        .children(segments)
}

/// A circle swatch for the avatar colour (26 pt).
pub fn round_swatch(key: impl Into<String>, tint: TintName, chosen: bool, fx: Fx) -> El {
    swatch(
        key,
        tint,
        chosen,
        p::AVATAR_SWATCH,
        radius::FULL,
        quickboard_theme::board::icon::AVATAR_SWATCH_CHECK,
        fx,
    )
}

/// The danger ink, for pickers that delete.
pub const DANGER: quickboard_theme::Rgba = literal::DANGER;

/// Settings' segmented control (SET-04): segments switch instantly; the chosen one is white with
/// `shadow-sm`. Keys: `key` (the radiogroup) and `<key>-<value>` (each radio).
pub fn segmented_control(
    key: &str,
    label: &str,
    options: &[(&str, &str)],
    value: &str,
    fx: Fx,
    pick: Pick,
) -> El {
    let mut track = row()
        .key(key.to_owned())
        .role("radiogroup")
        .label(label.to_owned())
        .padding(st::SEG_PAD)
        .radius(st::SEG_RADIUS)
        .fill(color(st::SEG_TRACK))
        .instant_changes();
    for (v, l) in options {
        let chosen = *v == value;
        let mut seg = row()
            .key(format!("{key}-{v}"))
            .role("radio")
            .label((*l).to_owned())
            .checked(chosen)
            .radius(st::SEG_ITEM_RADIUS)
            .px(st::SEG_ITEM_PAD_X)
            .py(st::SEG_ITEM_PAD_Y)
            .hover_group()
            .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
            .keyboard_focus_only();
        let mut label_el = text((*l).to_owned())
            .font(font(st::text::SEGMENT))
            .color(color(if chosen { c::INK } else { c::MUTED }));
        if chosen {
            seg = with_shadow(seg.fill(color(c::ELEV)), quickboard_theme::shadow::SM);
        } else {
            label_el = label_el.group_color(color(c::INK));
        }
        let pick = pick.clone();
        let v = (*v).to_owned();
        seg = seg
            .child(label_el)
            .on_press(move |s: &mut AppState, tx: &mut Tx| {
                // SET-04 swaps at once: the white pill and the label colours don't fade.
                tx.instant();
                pick(s, &v)
            });
        track = track.child(fx.press_site(seg, 0.96, "SET-04", 1));
    }
    track
}
