//! A select (`Select.tsx`, SET-05): a trigger showing the current choice and, while open, a
//! listbox under it, right-aligned 5 pt below. It appears and goes at once; the chevron turns.
//! Settings' Launch environment uses it.

use quickboard_theme::color as c;
use quickboard_theme::settings::{self as t, select as sel, text as tx_};
use quickboard_theme::{shadow, Icon};
use rune::{col, row, text, Align, Anim, El, Side, Transition, Tx};

use super::{Fx, Handler, PickTx};
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};

fn on(e: El, h: &Handler) -> El {
    let h = h.clone();
    e.on_press(move |s: &mut AppState, tx: &mut Tx| h(s, tx))
}

/// A select: a trigger and, while `open`, a menu under it, right-aligned
/// 5 pt below (it appears and goes at once, SET-05; the chevron turns).
#[allow(clippy::too_many_arguments)]
pub fn select(
    key: &str,
    label: &str,
    options: &[(String, String)],
    value: &str,
    open: bool,
    fx: Fx,
    toggle: Handler,
    pick: PickTx,
) -> El {
    let current = options
        .iter()
        .find(|(v, _)| v == value)
        .map(|(_, l)| l.clone())
        .unwrap_or_default();
    let (cs, cstroke) = t::icon::CHEVRON;
    let turn = fx.part("SET-05", 0);
    let chevron = icon(Icon::ChevronDown, cs, cstroke, c::FAINT)
        .rotate(if open { std::f32::consts::PI } else { 0.0 })
        .rotate_motion(turn.enter);
    let trigger = row()
        .key(key.to_owned())
        .role("button")
        .label(format!("{label}: {current}"))
        .h(sel::H)
        .min_w(sel::MIN_W)
        .px(sel::PAD_X)
        .gap(sel::GAP)
        .items_center()
        .radius(sel::RADIUS)
        .fill(color(sel::FILL))
        .border(1.0, color(c::BORDER))
        .border_layout()
        .keyboard_focus_only()
        .child(
            text(current)
                .font(font(tx_::SELECT))
                .color(color(c::INK))
                .grow(1.0)
                .truncate(),
        )
        .child(chevron);
    let trigger = on(fx.press_site(trigger, 0.96, "SET-05", 2), &toggle);
    if !open {
        return trigger;
    }
    let mut menu = col()
        .key(format!("{key}-menu"))
        .role("listbox")
        .label(label.to_owned())
        .anchored(key.to_owned(), Side::Bottom, Align::End, sel::MENU_GAP)
        .raise()
        .min_w(sel::MIN_W)
        .max_h(sel::MENU_MAX_H)
        .padding(sel::MENU_PAD)
        .radius(sel::MENU_RADIUS)
        .fill(color(c::ELEV))
        .border(1.0, color(c::HAIR))
        .border_layout()
        .transition(Transition::none())
        .modal_tx(true, move |s: &mut AppState, tx: &mut Tx| (toggle)(s, tx));
    let (ks, kstroke) = t::icon::OPTION_CHECK;
    for (v, l) in options {
        let chosen = v == value;
        let mut o = row()
            .key(format!("{key}-option-{v}"))
            .role("option")
            .label(l.clone())
            .checked(chosen)
            .gap(sel::GAP)
            .items_center()
            .radius(sel::OPTION_RADIUS)
            .px(sel::OPTION_PAD_X)
            .py(sel::OPTION_PAD_Y)
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .child(
                text(l.clone())
                    .font(font(if chosen {
                        tx_::OPTION_CHOSEN
                    } else {
                        tx_::OPTION
                    }))
                    .color(color(if chosen { c::INK } else { c::TEXT }))
                    .grow(1.0)
                    .truncate(),
            );
        o = if chosen {
            o.fill(color(t::tone::OPTION_ACTIVE))
                .child(icon(Icon::Check, ks, kstroke, c::INK))
        } else {
            o.hover_fill(color(t::tone::OPTION_HOVER))
        };
        let pick = pick.clone();
        let v = v.clone();
        menu = menu.child(o.on_press(move |s: &mut AppState, tx: &mut Tx| pick(s, &v, tx)));
    }
    let menu = with_shadow(menu, shadow::POP).scroll(rune::ScrollSpec::default());
    col().child(trigger).child(menu)
}
