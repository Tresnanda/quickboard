//! The folder grid and its cards (`CategoryCard.tsx`): the cover from core (generated Silk or
//! Dither, or the custom image), the white folder shape with the name on its tab, the count,
//! and the edit button that shows on hover.

use quickboard_theme::board::{self as t, folder as f, header as h, icon as ic, text as tx};
use quickboard_theme::color::{self as c, literal};
use quickboard_theme::{radius, shadow, space, Icon, Rgba};
use rune::{col, el, row, text, El, SurfaceFit, Tx};

use super::data;
use super::view::section_label;
use crate::state::AppState;
use crate::style::{color, font, shadow as with_shadow};
use crate::ui::Fx;

/// The fixed column width of the folder grid, and the gap between cards.
pub const COLUMN: f32 = 178.0;
pub const GAP: f32 = 12.0;
/// A card's minimum height (`min-h-[132px]`).
pub const MIN_H: f32 = 132.0;
/// The tilt's perspective distance and its reach each way (`(p − .5) · 9°`).
pub const TILT_PERSPECTIVE: f32 = 700.0;
pub const TILT_DEG: f32 = 9.0;

/// The tilt (about x, about y, radians) for the pointer at (`x`, `y`) in a `w` × `h` card:
/// the edge under the pointer dips toward it (`CategoryCard.onMove`).
pub fn tilt_toward(x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
    let (px, py) = (
        (x / w.max(1.0)).clamp(0.0, 1.0),
        (y / h.max(1.0)).clamp(0.0, 1.0),
    );
    (
        (0.5 - py) * TILT_DEG.to_radians(),
        (px - 0.5) * TILT_DEG.to_radians(),
    )
}

/// The width the board's content column has in a `window`-wide window.
pub fn content_width(window: (f32, f32)) -> f32 {
    let card =
        window.0 - 2.0 * space::SHELL_PADDING - space::SIDEBAR_WIDTH - space::SHELL_GAP - 2.0;
    let pad = if window.0 >= h::WIDE_FROM {
        h::PAD_X_WIDE
    } else {
        h::PAD_X
    };
    (card - 2.0 * pad).max(COLUMN)
}

/// How many columns fit (`repeat(auto-fill, minmax(min(100%, 132px), 178px))`), and each one's
/// width: 178 pt, or the whole width when even one doesn't fit.
pub fn columns(width: f32) -> (usize, f32) {
    let n = (((width + GAP) / (COLUMN + GAP)).floor() as usize).max(1);
    (n, COLUMN.min(width))
}

/// "FOLDERS" and the grid.
pub fn folder_section(s: &AppState, fx: Fx, window: (f32, f32), folders: &[(String, usize)]) -> El {
    let (n, w) = columns(content_width(window));
    let mut grid = row()
        .key("folders")
        .role("list")
        .label("Folders")
        .w_full()
        .flex_wrap()
        .gap(GAP);
    for (name, count) in folders {
        grid = grid.child(card(s, fx, name, *count, w));
    }
    let _ = n;
    col()
        .key("folder-section")
        .w_full()
        .mb(h::FOLDERS_MB)
        .child(section_label("folders-label", "Folders"))
        .child(grid)
}

fn card(s: &AppState, fx: Fx, name: &str, count: usize, width: f32) -> El {
    let tint = data::folder_tint(s, name);
    let hovered = s.ui.folder_hover.as_deref() == Some(name);
    let lift = fx.part("BRD-42", 0);
    let cover = s
        .folder_cover(name, super::px::FOLDER)
        .and_then(|(key, _)| s.ui.covers.get(&key));

    let mut e = col()
        .key(format!("folder-{name}"))
        .role("button")
        .label(format!("{name}, {}", data::plural(count, "item", "items")))
        .focusable(true)
        .press_on_return()
        .hover_group()
        .w(width)
        .min_h(MIN_H)
        .padding(f::PAD)
        .radius(f::RADIUS)
        .fill(color(tint.tint().tile))
        .border_layout()
        .border(1.0, color(f::BORDER))
        .clip_rounded(f::RADIUS);
    if let Some(img) = cover {
        e = e.child(
            el().key("cover")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .pixels_fit(img.pixels(), SurfaceFit::Fill),
        );
    }
    // The edit button: white/80 glass, shows while the card is hovered.
    let (es, estroke) = ic::FOLDER_EDIT;
    let edit_name = name.to_owned();
    let edit = crate::ui::button::icon_button(
        format!("folder-edit-{name}"),
        "Edit folder",
        Icon::MoreHorizontal,
        (es, estroke),
        literal::ICON_INK,
        f::EDIT,
        radius::FULL,
    )
    .fill(color(Rgba::white(0.8)))
    .hover_fill(color(Rgba::white(1.0)))
    .backdrop_blur(quickboard_theme::effects::backdrop::SM)
    .pin(None, Some(f::EDIT_INSET), Some(f::EDIT_INSET), None)
    .group_opacity(0.0, 1.0)
    .group_motion(fx.part("BRD-44", 0).enter, fx.part("BRD-44", 0).exit)
    .on_press(move |s: &mut AppState, tx: &mut Tx| s.open_folder_editor(&edit_name, tx));
    // The tab cuts a long name short: hovering the card shows all of it.
    let tab_text = (width - 2.0 * f::PAD) * f::TAB_W_FRACTION - 2.0 * f::PAD_X;
    if name.chars().count() as f32 * f::NAME_CHAR_W > tab_text {
        e = e.help(name.to_owned());
    }
    e = e
        .child(el().grow(1.0))
        .child(shape(name, count, width - 2.0 * f::PAD))
        .child(fx.press(edit, t::button::PRESS_SCALE));

    let open = name.to_owned();
    e = e.on_press(move |s: &mut AppState, tx: &mut Tx| s.open_folder_at(open.clone(), tx));
    let hover_name = name.to_owned();
    e = e.on_hover_change(move |s: &mut AppState, on: bool, _tx: &mut Tx| {
        if on {
            s.ui.folder_hover = Some(hover_name.clone());
        } else if s.ui.folder_hover.as_deref() == Some(hover_name.as_str()) {
            s.ui.folder_hover = None;
            s.ui.folder_tilt = (0.0, 0.0);
        }
    });
    if !fx.reduced {
        // BRD-40: tilt ±4.5° toward the pointer (perspective 700), springing back on leave.
        let tilt = fx.part("BRD-40", 0);
        let (rx, ry) = if hovered {
            s.ui.folder_tilt
        } else {
            (0.0, 0.0)
        };
        e = e
            .perspective(TILT_PERSPECTIVE)
            .rotate_x(rx)
            .rotate_y(ry)
            .rotate_x_motion(tilt.enter)
            .rotate_y_motion(tilt.enter)
            .on_pointer_move_local(|s: &mut AppState, p: rune::PointerEvent, _tx: &mut Tx| {
                s.ui.folder_tilt = tilt_toward(p.x, p.y, p.w, p.h);
            });
        e = e
            .offset(0.0, if hovered { f::HOVER_LIFT } else { 0.0 })
            .offset_motion(lift.enter)
            .press_scale(f::PRESS_SCALE)
            .press_motion(lift.enter, lift.enter);
    }
    with_shadow(e, shadow::CARD)
}

/// The white folder: a tab holding the name (62% wide, rising 23 pt), the fillet where the tab
/// meets the body, and the body with the count and the "Folder" footer.
fn shape(name: &str, count: usize, width: f32) -> El {
    let tab_w = width * f::TAB_W_FRACTION;
    let tab = row()
        .key("tab")
        .pin(Some(0.0), Some(-f::TAB_RISE), None, None)
        .w(tab_w)
        .h(f::TAB_H)
        .px(f::PAD_X)
        .items_center()
        .clip_corners([f::TAB_RADIUS, f::TAB_RADIUS, 0.0, 0.0])
        .fill(color(c::ELEV))
        .child(
            text(name.to_owned())
                .font(font(tx::FOLDER_NAME))
                .color(color(c::INK))
                .truncate(),
        );
    // A white square with a quarter circle cut from its top right: the inside curve.
    let fillet = el()
        .key("fillet")
        .pin(Some(tab_w), Some(-f::FILLET), None, None)
        .size(f::FILLET, f::FILLET)
        .fill(color(c::ELEV))
        .cutout_circle([f::FILLET, 0.0], f::FILLET_CUT, f::FILLET_CUT + 0.5);
    let body = col()
        .key("body")
        .w_full()
        .radius(f::BODY_RADIUS)
        .fill(color(c::ELEV))
        .px(f::PAD_X)
        .pt(f::BODY_PAD_TOP)
        .pb(f::BODY_PAD_BOTTOM)
        .child(
            row()
                .gap(4.0)
                .child(
                    text(count.to_string())
                        // Tabular, as CategoryCard.tsx's `.tabular` count.
                        .font(font(tx::FOLDER_COUNT).features(crate::style::TNUM))
                        .color(color(c::INK)),
                )
                .child(
                    text(if count == 1 { "item" } else { "items" })
                        .font(font(tx::FOLDER_UNIT))
                        .color(color(c::MUTED)),
                ),
        )
        .child(
            row()
                .mt(f::FOOTER_MT)
                .pt(f::FOOTER_PT)
                .border_layout()
                .border_sides([1.0, 0.0, 0.0, 0.0], color(Rgba::black(0.05)))
                .child(
                    text("Folder")
                        .font(font(tx::FOLDER_FOOTER))
                        .color(color(c::MUTED)),
                ),
        );
    with_shadow(
        // The tab and fillet paint over the body's top edge (they're `absolute` in CSS).
        el().key("shape")
            .w_full()
            .child(body)
            .child(tab)
            .child(fillet),
        f::SHAPE_SHADOW,
    )
}

impl AppState {
    /// Open folder `name`, the zoom growing out of where it was pressed (BRD-31): the press
    /// point in units of the board's current view. A keyboard press zooms from the centre.
    pub fn open_folder_at(&mut self, name: String, tx: &mut Tx) {
        let Some(p) = tx.press_point() else {
            self.open_folder(name, Some((0.5, 0.5)));
            return;
        };
        let (px, py) = (p.x, p.y);
        let view = format!("view-{}", self.ui.view_gen);
        tx.read_layout(view, move |s: &mut AppState, rect, _| {
            let origin = rect.filter(|r| r[2] > 0.0 && r[3] > 0.0).map(|r| {
                (
                    ((px - r[0]) / r[2]).clamp(0.0, 1.0),
                    ((py - r[1]) / r[3]).clamp(0.0, 1.0),
                )
            });
            s.open_folder(name, origin.or(Some((0.5, 0.5))));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_window_fits_two_columns() {
        // brd-13: 800 pt wide, two 178+ pt folder columns.
        let w = content_width((800.0, 560.0));
        let (n, col_w) = columns(w);
        assert_eq!(n, 2);
        assert_eq!(col_w, COLUMN);
        // A wide window fits more.
        assert!(columns(content_width((1280.0, 800.0))).0 >= 4);
    }

    #[test]
    fn the_tilt_reaches_four_and_a_half_degrees() {
        let (rx, ry) = tilt_toward(178.0, 0.0, 178.0, 132.0);
        assert!((rx.to_degrees() - 4.5).abs() < 1e-4 && (ry.to_degrees() - 4.5).abs() < 1e-4);
        assert_eq!(tilt_toward(89.0, 66.0, 178.0, 132.0), (0.0, 0.0));
    }
}
