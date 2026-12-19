//! Item rows and lists (`ItemRow.tsx`, `ItemList` and `EmptyState` in `Home.tsx`).

use quickboard_core::{Item, Kind};
use quickboard_theme::board::{
    self as t, empty as em, header as h, icon as ic, ink, row as r, rows_motion as rm, text as tx,
};
use quickboard_theme::color::{self as c, overlay};
use quickboard_theme::{shadow, Icon, Rgba};
use rune::{col, el, row, text, El, SurfaceFit, Transition, Tx};

use super::actions::{self, CopyFrom};
use super::data::{self, ContentType};
use super::view::section_label;
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};
use crate::ui::Fx;

/// The board's item sections: Pinned and the rest, or the empty state.
pub fn items_content(s: &AppState, fx: Fx, window: (f32, f32), visible: &[&Item]) -> El {
    if visible.is_empty() {
        return empty_state(fx, !s.board.items.is_empty());
    }
    let pinned: Vec<&Item> = visible.iter().copied().filter(|i| i.pinned).collect();
    let rest: Vec<&Item> = visible.iter().copied().filter(|i| !i.pinned).collect();
    let show_pinned = !s.ui.favorites && !pinned.is_empty();
    let main: Vec<&Item> = if s.ui.favorites {
        visible.to_vec()
    } else {
        rest
    };
    let mut out = col().key("item-sections").w_full();
    if show_pinned {
        out = out.child(
            col()
                .key("pinned-section")
                .w_full()
                .mb(h::PINNED_MB)
                .child(section_label("pinned-label", "Pinned"))
                .child(list(s, fx, window, "pinned-list", &pinned)),
        );
    }
    if !main.is_empty() {
        let label = if s.ui.favorites {
            "Favorites".to_owned()
        } else if show_pinned {
            "Everything else".to_owned()
        } else {
            s.ui.category.clone().unwrap_or_else(|| "All items".into())
        };
        out = out.child(
            col()
                .key("main-section")
                .w_full()
                .child(section_label("main-label", &label))
                .child(list(s, fx, window, "item-list", &main)),
        );
    }
    out
}

/// A white list of rows with hairline dividers (`ItemList`). Rows enter 20 ms apart (BRD-33) and
/// the list's height follows them (`layout`).
fn list(s: &AppState, fx: Fx, window: (f32, f32), key: &str, items: &[&Item]) -> El {
    let enter = fx.part("BRD-33", 0);
    let layout = fx.part("BRD-34", 0);
    let mut l = col()
        .key(key.to_owned())
        .role("list")
        .label(key.replace('-', " "))
        .w_full()
        .radius(r::LIST_RADIUS)
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::HAIR))
        .clip_rounded(r::LIST_RADIUS)
        .motion(layout.enter_spring())
        .animate_layout();
    for (i, item) in items.iter().enumerate() {
        let delay = (i.min(rm::STAGGER_CAP) as f32) * rm::STAGGER;
        let mut wrap = el()
            .key(format!("row-{}", item.id))
            .w_full()
            .transition(Transition::asymmetric(
                Transition::offset(0.0, rm::ENTER_Y).combined(Transition::opacity()),
                Transition::opacity(),
            ))
            .transition_motion(enter.enter, enter.exit)
            .enter_delay(delay)
            .motion(layout.enter_spring())
            .animate_layout();
        if i > 0 {
            wrap = wrap.border_sides([1.0, 0.0, 0.0, 0.0], color(c::HAIR));
        }
        l = l.child(wrap.child(item_row(s, fx, window, item)));
    }
    l
}

/// "now", "5m ago", "3h ago", "Yesterday", "4d ago", then "Mar 4" (`relativeTime`).
pub fn relative_time(ms: i64, now_ms: i64) -> String {
    if ms == 0 {
        return String::new();
    }
    let mins = ((now_ms - ms).max(0) / 60_000) as u64;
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
    month_day(ms)
}

fn month_day(ms: i64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    // Civil date from days since the epoch (Howard Hinnant's algorithm), in UTC.
    let z = ms.div_euclid(86_400_000) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{} {d}", MONTHS[(m - 1) as usize])
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The row's second line: dots when Confidential, "PDF · File", or the masked preview.
pub fn row_value(s: &AppState, item: &Item) -> String {
    if item.confidential {
        "•••••••••••".into()
    } else if item.kind == Kind::File {
        let ext = data::file_ext(&item.label);
        if ext.is_empty() {
            "File".into()
        } else {
            format!("{} · File", ext.to_uppercase())
        }
    } else {
        s.ui.previews
            .get(&item.id)
            .map(|(_, p)| p.clone())
            .unwrap_or_else(|| "—".into())
    }
}

/// One row: tile, title and value, type chip, time, and copy/pin on hover.
pub fn item_row(s: &AppState, fx: Fx, window: (f32, f32), item: &Item) -> El {
    let tint = data::item_tint(s, item).tint();
    let kind = data::content_type(s, item);
    let is_file = item.kind == Kind::File;
    let copied = s.ui.copied.as_ref().is_some_and(|(id, _)| id == &item.id);
    let minted = s.ui.minted.as_ref().is_some_and(|(id, _)| id == &item.id);
    let (rs, rstroke) = ic::ROW;

    let thumb = (kind == ContentType::Image && !item.confidential)
        .then(|| s.thumbs.get(&item.id))
        .flatten();
    let mut tile = el()
        .key("tile")
        .size(r::TILE, r::TILE)
        .justify_center()
        .items_center();
    tile = match thumb {
        Some(img) => tile
            .radius(r::THUMB_RADIUS)
            .clip_rounded(r::THUMB_RADIUS)
            .fill(color(tint.tile))
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .pixels_fit(img.pixels(), SurfaceFit::Fill),
            )
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(r::THUMB_RADIUS)
                    .border_layout()
                    .border(1.0, color(Rgba::black(0.10))),
            ),
        None => tile.child(icon(data::item_icon(s, item), rs, rstroke, tint.tile_ink)),
    };

    let value_style = if item.confidential {
        font(tx::ROW_VALUE).mono().tracking(2.0)
    } else if kind == ContentType::Code {
        font(tx::ROW_VALUE).mono()
    } else {
        font(tx::ROW_VALUE)
    };
    let second = if copied {
        text("Copied to clipboard")
            .key("copied")
            .font(font(tx::ROW_COPIED))
            .color(color(ink::COPIED))
    } else {
        let mut v = text(row_value(s, item))
            .key("value")
            .font(value_style)
            .color(color(c::MUTED))
            .truncate();
        if item.confidential {
            v = v.blur(0.4);
        }
        v
    };
    let mut line = row()
        .key(format!("item-{}", item.id))
        .role("listitem")
        .label(crate::views::item_label(item))
        .focusable(true)
        .press_on_return()
        .hover_group()
        .w_full()
        .px(t::row::ACTION_GAP + 10.0)
        .py(quickboard_theme::density::COMFORTABLE.row_padding_y)
        .gap(10.0)
        .items_center()
        .child(tile)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(
                    text(item.label.clone())
                        .font(font(tx::ROW_TITLE))
                        .color(color(c::INK))
                        .truncate(),
                )
                .child(second),
        );
    if window.0 >= r::TYPE_FROM {
        line = line.child(
            el().w(r::TYPE_W).child(
                text(kind.label())
                    .px(r::TYPE_PAD_X)
                    .py(r::TYPE_PAD_Y)
                    .radius(r::TYPE_RADIUS)
                    .fill(color(Rgba::black(0.045)))
                    .font(font(tx::ROW_TYPE))
                    .color(color(c::MUTED)),
            ),
        );
    }
    if window.0 >= r::TIME_FROM {
        line = line.child(
            row().w(r::TIME_W).justify_end().child(
                text(relative_time(data::recency(item), now_ms()))
                    .font(font(tx::ROW_TIME).features(crate::style::TNUM))
                    .color(color(c::FAINTER)),
            ),
        );
    }
    line = line.child(row_actions(s, fx, item, copied));

    let id = item.id.clone();
    line = line.on_press(move |s: &mut AppState| s.open_detail(&id));
    line = fx.hover_fill(line, Rgba::hex(0xf6f6f9));
    if is_file {
        let id = item.id.clone();
        line = line.drag_out(move |s: &AppState| actions::drag_item(s, &id));
    }
    if minted {
        let mint = fx.part("BRD-55", 0);
        line = line
            .transition(Transition::offset(0.0, -rm::MINT_RISE).combined(Transition::opacity()))
            .transition_motion(mint.enter, mint.exit);
    }
    line
}

fn row_actions(s: &AppState, fx: Fx, item: &Item, copied: bool) -> El {
    let (as_, astroke) = ic::ROW_ACTION;
    let mut actions_ = row()
        .key("row-actions")
        .w(r::ACTIONS_W)
        .gap(r::ACTION_GAP)
        .justify_end()
        .items_center()
        .group_opacity(0.0, 1.0);
    let _ = s;
    if item.kind != Kind::File {
        let id = item.id.clone();
        let glyph = if copied { Icon::Check } else { Icon::Copy };
        let ink_c = if copied { ink::COPIED } else { c::MUTED };
        let copy = crate::ui::button::icon_button(
            format!("copy-{}", item.id),
            "Copy",
            glyph,
            (as_, astroke),
            ink_c,
            r::ACTION,
            r::ACTION_RADIUS,
        )
        .on_press(move |s: &mut AppState| s.copy_item(&id, CopyFrom::Row));
        actions_ = actions_.child(fx.press(
            fx.hover_fill_instant(copy, overlay::HOVER_STRONG),
            t::button::PRESS_SCALE,
        ));
    }
    let id = item.id.clone();
    let pin = crate::ui::button::glyph_button(
        format!("pin-{}", item.id),
        if item.pinned {
            "Remove from favorites"
        } else {
            "Add to favorites"
        },
        crate::ui::star::star(item.pinned, as_, c::FAINTER),
        r::ACTION,
        r::ACTION_RADIUS,
    )
    .checked(item.pinned)
    .on_press(move |s: &mut AppState, tx: &mut Tx| s.toggle_pin(&id, tx));
    actions_.child(fx.press(
        fx.hover_fill_instant(pin, overlay::HOVER_STRONG),
        t::button::PRESS_SCALE,
    ))
}

/// "Welcome to quickboard" with "Add your first item", or "Nothing here" when a filter hides
/// everything. Children rise in 90 ms apart (BRD-36).
fn empty_state(fx: Fx, filtered: bool) -> El {
    let rise = fx.part("BRD-36", 0);
    let step = |e: El, i: usize| {
        e.transition(Transition::offset(0.0, 10.0).combined(Transition::opacity()))
            .transition_motion(rise.enter, rise.exit)
            .enter_delay(0.05 + i as f32 * 0.09)
    };
    let (es, estroke) = ic::EMPTY;
    let tile = with_shadow(
        el().size(em::TILE, em::TILE)
            .radius(em::TILE_RADIUS)
            .fill(color(c::ELEV))
            .border_layout()
            .border(1.0, color(c::HAIR))
            .justify_center()
            .items_center()
            .child(icon(Icon::StickyNote, es, estroke, c::FAINT)),
        shadow::SM,
    );
    let mut body = col()
        .max_w(em::MAX_W)
        .items_center()
        .child(step(el().key("empty-tile").mb(em::TILE_MB).child(tile), 0))
        .child(step(
            text(if filtered { "Nothing here" } else { "Welcome to quickboard" })
                .key("empty-title")
                .role("heading")
                .font(font(tx::EMPTY_TITLE))
                .color(color(c::INK))
                .align(rune::Align::Center),
            1,
        ))
        .child(step(
            text(if filtered {
                "No items match this view."
            } else {
                "Stash the things you reach for constantly — facts, files, snippets — and summon them in a keystroke."
            })
            .key("empty-text")
            .wrap()
            .mt(4.0)
            .font(font(tx::EMPTY_TEXT))
            .color(color(c::FAINT))
            .align(rune::Align::Center),
            2,
        ));
    if !filtered {
        let (ps, pstroke) = ic::EMPTY_CTA;
        let cta = crate::ui::button::Button::new("empty-add", "Add your first item")
            .size(em::CTA_H, em::CTA_RADIUS, em::CTA_PAD_X)
            .font(tx::EMPTY_CTA)
            .icon(Icon::Plus, (ps, pstroke))
            .build(fx)
            .mt(16.0)
            .on_press(|s: &mut AppState, tx: &mut Tx| s.open_new_item(tx));
        body = body.child(step(cta, 3));
    }
    col()
        .key("empty")
        .w_full()
        .py(em::PAD_Y)
        .items_center()
        .child(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_times_read_like_the_reference() {
        let now = 1_700_000_000_000;
        assert_eq!(relative_time(0, now), "");
        assert_eq!(relative_time(now - 30_000, now), "now");
        assert_eq!(relative_time(now - 5 * 60_000, now), "5m ago");
        assert_eq!(relative_time(now - 3 * 3_600_000, now), "3h ago");
        assert_eq!(relative_time(now - 30 * 3_600_000, now), "Yesterday");
        assert_eq!(relative_time(now - 4 * 86_400_000, now), "4d ago");
        // 2023-11-14 is 1_700_000_000_000; a month earlier is Oct 15.
        assert_eq!(relative_time(now - 30 * 86_400_000, now), "Oct 15");
    }
}
