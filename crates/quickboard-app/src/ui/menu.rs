//! A dropdown menu anchored to its trigger (the board's type filter, Radix `DropdownMenu`): white,
//! radius 12, `shadow-pop`, 6 pt below the trigger and aligned to `align`, zooming in from 95%
//! (UI-03). Arrow keys move through the items, Return picks, Escape or a click outside closes.
//!
//! ```ignore
//! let items = vec![menu_item("type-all", "All types", None, true, fx).on_press(..), ..];
//! root = root.child(menu("type-menu", "type-trigger", rune::Align::End, items, fx,
//!     |s: &mut AppState, _| s.ui.type_menu = false));
//! ```

use quickboard_theme::board::{icon as ic, menu as m, text as tx};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::{shadow, Icon};
use rune::{col, el, row, text, El, Side, Transition, Tx};

use super::Fx;
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};

/// One item: a 15 pt glyph (or its blank space), the label, a check when chosen. Add `.on_press`.
pub fn menu_item(
    key: impl Into<String>,
    label: &str,
    glyph: Option<Icon>,
    chosen: bool,
    fx: Fx,
) -> El {
    let (size, stroke) = ic::MENU;
    let lead = match glyph {
        Some(g) => icon(g, size, stroke, literal::NAV_ICON),
        None => el().size(size, size),
    };
    let style = if chosen {
        tx::MENU_ITEM_ACTIVE
    } else {
        tx::MENU_ITEM
    };
    let ink = if chosen { c::INK } else { literal::NAV_TEXT };
    let mut e = row()
        .key(key.into())
        .role("menuitemradio")
        .label(label.to_owned())
        .checked(chosen)
        .focusable(true)
        .press_on_return()
        .w_full()
        .px(m::ITEM_PAD_X)
        .py(m::ITEM_PAD_Y)
        .gap(m::ITEM_GAP)
        .items_center()
        .radius(m::ITEM_RADIUS)
        .child(lead)
        .child(
            text(label.to_owned())
                .font(font(style))
                .color(color(ink))
                .grow(1.0),
        );
    if chosen {
        let (cs, cstroke) = ic::MENU_CHECK;
        e = e.child(icon(Icon::Check, cs, cstroke, c::INK));
    } else {
        e = fx
            .hover_fill(e, overlay::HOVER)
            .focus_fill(color(overlay::HOVER));
    }
    e
}

/// The menu surface, anchored below `anchor` and aligned to `align`. Build it at the window
/// root, only while open.
pub fn menu(
    key: &str,
    anchor: &str,
    align: rune::Align,
    items: Vec<El>,
    fx: Fx,
    close: impl Fn(&mut AppState, &mut Tx) + Clone + 'static,
) -> El {
    let open = fx.part("UI-03", 0);
    let escape = close.clone();
    let surface = col()
        .key(key.to_owned())
        .role("menu")
        .min_w(m::MIN_W)
        .padding(m::PAD)
        .radius(m::RADIUS)
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::HAIR))
        .focus_group()
        .anchored(anchor.to_owned(), Side::Bottom, align, m::OFFSET)
        .modal_tx(true, close)
        .on_escape(move |s: &mut AppState, tx: &mut Tx| escape(s, tx))
        .transition(Transition::scale(m::ENTER_SCALE).combined(Transition::opacity()))
        .transition_motion(open.enter, open.exit)
        .children(items);
    with_shadow(surface, shadow::POP)
}
