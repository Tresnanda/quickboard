//! A dropdown menu anchored to its trigger (the board's type filter, Radix `DropdownMenu`): white,
//! radius 12, `shadow-pop`, 6 pt below the trigger and aligned to `align`, zooming in from 95%
//! (UI-03). Arrow keys move through the items, Return picks, Escape or a click outside closes.
//!
//! The Tray's menus and popovers (TRY-42, TRY-46, TRY-50, TRY-53) are their own look: a
//! [`surface`] anchored to any side, [`tone_item`] rows, a caps [`header`], the [`enter_only`]
//! and [`popover_motion`] transitions, and [`click_away`] under them.
//!
//! ```ignore
//! let items = vec![menu_item("type-all", "All types", None, true, fx).on_press(..), ..];
//! root = root.child(menu("type-menu", "type-trigger", rune::Align::End, items, fx,
//!     |s: &mut AppState, _| s.ui.type_menu = false));
//! ```

use quickboard_theme::board::{icon as ic, menu as m, text as tx};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::tray::{self as t, text as tt};
use quickboard_theme::{shadow, Icon};
use rune::{col, el, row, text, Align, Anim, El, Side, Transition, Tx};

use super::Fx;
use crate::motion::{Motion, PartMotion};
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

// --- The Tray's menus and popovers ------------------------------------------------------

/// The enter-only transition the portal menus use: they mount with `scale`/`y` and vanish at
/// once (TRY-42, TRY-46, TRY-55: no AnimatePresence).
pub fn enter_only(e: El, scale: f32, y: f32, m: PartMotion) -> El {
    e.transition(Transition::asymmetric(
        Transition::scale(scale)
            .combined(Transition::offset(0.0, y))
            .combined(Transition::opacity()),
        Transition::none(),
    ))
    .transition_motion(m.enter, Anim::INSTANT)
}

/// The footer popovers' transition: in from `y 6, scale .97`, out to `y 4, scale .98`
/// (TRY-50, TRY-53).
pub fn popover_motion(e: El, m: PartMotion) -> El {
    e.transition(Transition::asymmetric(
        Transition::scale(0.97)
            .combined(Transition::offset(0.0, 6.0))
            .combined(Transition::opacity()),
        Transition::scale(0.98)
            .combined(Transition::offset(0.0, 4.0))
            .combined(Transition::opacity()),
    ))
    .transition_motion(m.enter, m.exit)
}

/// A menu's white surface, anchored to the element keyed `trigger`.
pub fn surface(
    key: &str,
    trigger: &str,
    side: Side,
    align: Align,
    min_w: f32,
    max_h: f32,
    surface_shadow: quickboard_theme::shadow::Shadow,
) -> El {
    let m = rune::col()
        .key(key.to_owned())
        .role("menu")
        .min_w(min_w)
        .max_h(max_h)
        // CSS lays the 1 pt border out around the padding; Rune draws it inside.
        .padding(t::MENU_PAD + 1.0)
        .radius(t::MENU_RADIUS)
        .fill(color(c::ELEV))
        .border(1.0, color(t::MENU_BORDER))
        .anchored(trigger.to_owned(), side, align, t::MENU_GAP)
        .anchored_round();
    with_shadow(m, surface_shadow)
}

/// How a menu item reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ItemTone {
    /// Ink, semibold.
    Strong,
    /// Muted, medium ("Unsorted", an inactive Environment is muted semibold).
    Quiet,
    /// Muted, semibold.
    Muted,
    /// Rose (Delete, All clips).
    Danger,
}

/// One menu row: an optional glyph, a label, optional trailing check.
pub fn tone_item(
    key: String,
    glyph: Option<Icon>,
    label: &str,
    tone: ItemTone,
    wide: bool,
    trailing_check: bool,
    motion: Motion,
) -> El {
    let (size, stroke) = t::icon::MENU;
    let (ink, style, glyph_ink) = match tone {
        ItemTone::Strong => (c::INK, tt::MENU_ITEM, c::MUTED),
        ItemTone::Quiet => (c::MUTED, tt::MENU_QUIET, c::MUTED),
        ItemTone::Muted => (c::MUTED, tt::MENU_ITEM, c::MUTED),
        ItemTone::Danger => (literal::DANGER, tt::MENU_ITEM, literal::DANGER),
    };
    let mut r = row()
        .key(key)
        .role("menuitem")
        .label(label.to_owned())
        .w_full()
        .gap(t::MENU_ITEM_GAP)
        .items_center()
        .radius(t::MENU_ITEM_RADIUS)
        .px(if wide {
            t::MENU_ITEM_PAD_X_WIDE
        } else {
            t::MENU_ITEM_PAD_X
        })
        .py(t::MENU_ITEM_PAD_Y)
        .keyboard_focus_only();
    let hover = motion.part("TRY-41", 0);
    r = r
        .hover_fill(color(if tone == ItemTone::Danger {
            t::MENU_DANGER_HOVER
        } else {
            t::MENU_ITEM_HOVER
        }))
        .hover_motion(hover.enter, hover.exit);
    if let Some(g) = glyph {
        r = r.child(icon(g, size, stroke, glyph_ink));
    }
    r = r.child(
        text(label.to_owned())
            .font(font(style))
            .color(color(ink))
            .truncate()
            .shrink(),
    );
    if trailing_check {
        r = r
            .child(el().grow(1.0))
            .child(icon(Icon::Check, size, stroke, c::INK));
    }
    r
}

/// A popover's caps header ("MOVE TO").
pub fn header(label: &str) -> El {
    row()
        .px(t::MENU_HEADER_PAD_X)
        .pt(t::MENU_HEADER_PAD_TOP)
        .pb(t::MENU_HEADER_PAD_BOTTOM)
        .child(
            text(label.to_uppercase())
                .font(font(tt::MENU_HEADER))
                .color(color(c::FAINTER)),
        )
}

/// A transparent layer over its whole container, under an open menu: a press anywhere else runs
/// `close`, as the TS menus' window click listener did. Hover passes through to what's below.
pub fn click_away(key: &str, close: impl Fn(&mut AppState) + 'static) -> El {
    el().key(key.to_owned())
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .hover_passes_below()
        .on_press(move |s: &mut AppState, _tx: &mut Tx| close(s))
}
