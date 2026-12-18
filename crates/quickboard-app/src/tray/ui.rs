//! Small pieces the Tray needs that the shared `src/ui/` (M5's) doesn't have yet: an anchored
//! menu surface with its items and header, the in-panel notice, a click-away layer, and press
//! and hover helpers. They follow the Tray's own looks (TRY-12, TRY-42, TRY-46, TRY-50); fold
//! them into `src/ui/` when it has equivalents.

use quickboard_theme::color::{self as c, literal};
use quickboard_theme::tray::{self as t, text as tt};
use quickboard_theme::Icon;
use rune::{el, row, text, Align, Anim, El, Side, Transition, Tx};

use super::Notice;
use crate::motion::{Motion, PartMotion};
use crate::state::AppState;
use crate::style::{color, font, icon, shadow};

/// The press feel of catalog `site` part `part`: shrink to `scale` while held, none under
/// reduced motion (the canonical rule).
pub fn press(e: El, motion: Motion, reduced: bool, site: &str, part: usize, scale: f32) -> El {
    if reduced {
        return e;
    }
    let p = motion.part(site, part);
    e.press_scale(scale).press_motion(p.enter, p.exit)
}

/// A hover fill on the 150 ms CSS curve (TRY-29, TRY-41 …).
pub fn hover(e: El, fill: quickboard_theme::Rgba, motion: Motion) -> El {
    let m = motion.part("TRY-41", 0);
    e.hover_fill(color(fill)).hover_motion(m.enter, m.exit)
}

/// The enter-only transition the portal menus use: they mount with `scale`/`y` and vanish at
/// once (TRY-42, TRY-46, TRY-55: no AnimatePresence).
pub fn menu_enter(e: El, scale: f32, y: f32, m: PartMotion) -> El {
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
pub fn menu_surface(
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
    shadow(m, surface_shadow)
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
pub fn menu_item(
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
    r = hover(
        r,
        if tone == ItemTone::Danger {
            t::MENU_DANGER_HOVER
        } else {
            t::MENU_ITEM_HOVER
        },
        motion,
    );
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
pub fn menu_header(label: &str) -> El {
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

/// A transparent full-window layer under an open menu: a press anywhere else closes it, as the
/// TS menus' window click listener did.
pub fn click_away() -> El {
    el().key("tray-menu-away")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .hover_passes_below()
        .on_press(|s: &mut AppState, _tx: &mut Tx| {
            s.tray_ui.menu = None;
        })
}

/// The ink notice at the card's bottom (TRY-12): its text and an optional Undo. A replacement
/// swaps its text in place (TRY-13), so the element keeps one key.
///
/// It carries its own timed exit (TRY-13): a sequence on a wrapper keyed per notice holds it for
/// 3.2 s and then plays TRY-12's exit, because the poll that clears it is no input in this
/// window and would only snap it away. The poll removes it once that exit has played.
pub fn notice(n: &Notice, motion: Motion) -> El {
    let m = motion.part("TRY-12", 0);
    let life = el()
        .key(format!("tray-notice-life-{}", n.id))
        .transition(Transition::none())
        .pin(
            Some(t::NOTICE_INSET),
            None,
            Some(t::NOTICE_INSET),
            Some(t::NOTICE_INSET),
        )
        .sequence(notice_exit_sequence(motion));
    let mut r = row()
        .key("tray-notice")
        .role("status")
        .label(n.text.clone())
        .w_full()
        .gap(t::NOTICE_GAP)
        .justify_center()
        .items_center()
        .px(t::NOTICE_PAD_X)
        .py(t::NOTICE_PAD_Y)
        .radius(t::NOTICE_RADIUS)
        .fill(color(c::INK))
        .transition(Transition::asymmetric(
            Transition::offset(0.0, 10.0)
                .combined(Transition::scale(0.96))
                .combined(Transition::opacity()),
            Transition::offset(0.0, 8.0)
                .combined(Transition::scale(0.97))
                .combined(Transition::opacity()),
        ))
        .transition_motion(m.enter, m.exit)
        .child(
            text(n.text.clone())
                .font(font(tt::NOTICE))
                .color(color(c::ELEV))
                .shrink(),
        );
    if n.undo.is_some() {
        let a = motion.part("TRY-14", 0);
        r = r.child(
            row()
                .key("tray-notice-undo")
                .role("button")
                .label(super::copy::UNDO)
                .px(t::NOTICE_ACTION_PAD_X)
                .py(t::NOTICE_ACTION_PAD_Y)
                .radius(t::BUTTON_RADIUS)
                .fill(color(t::NOTICE_ACTION_FILL))
                .hover_fill(color(t::NOTICE_ACTION_HOVER))
                .hover_motion(a.enter, a.exit)
                .child(
                    text(super::copy::UNDO)
                        .font(font(tt::NOTICE_ACTION))
                        .color(color(c::ELEV)),
                )
                .on_press(|s: &mut AppState, tx: &mut Tx| s.tray_undo(tx)),
        );
    }
    life.child(shadow(r, t::NOTICE))
}

/// How long a notice's timed exit takes to play out.
pub fn notice_exit_seconds(motion: Motion) -> f32 {
    bake(motion.part("TRY-12", 0).exit).0
}

fn notice_exit_sequence(motion: Motion) -> rune::Sequence {
    use rune::Beat;
    use std::sync::OnceLock;
    static BEATS: [OnceLock<&'static [Beat]>; 2] = [OnceLock::new(), OnceLock::new()];
    let beats = BEATS[motion.set as usize].get_or_init(|| {
        let (d, easing) = bake(motion.part("TRY-12", 0).exit);
        let gone = Beat::new(f64::from(d))
            .opacity(0.0)
            .scale(0.97)
            .translate(0.0, 8.0);
        // Held well past the poll's removal; released (rather than holding the last beat) so
        // that under Reduce Motion, where a one-shot doesn't play, the notice stays visible.
        Box::leak(Box::new([
            Beat::new(0.0),
            gone.easing(easing),
            Beat {
                at: f64::from(d) + 5.0,
                ..gone
            },
        ]))
    });
    rune::Sequence::new(beats)
        .release()
        .delay(t::NOTICE_SECONDS)
}

/// A curve as a duration and an easing a sequence beat can carry: a spring becomes its sampled
/// response as CSS `linear()` stops (leaked: callers cache per motion set).
pub fn bake(anim: Anim) -> (f32, rune::Easing) {
    use rune::{Curve, Easing};
    match anim.curve {
        Curve::Tween { duration, easing } => (duration, easing),
        Curve::Spring(spring) => {
            const STOPS: usize = 32;
            let d = spring.settling_duration(0.001).max(0.01);
            let stops: Vec<[f32; 2]> = (0..=STOPS)
                .map(|i| {
                    let x = i as f32 / STOPS as f32;
                    [x, spring.sample(0.0, 0.0, 1.0, x * d).0]
                })
                .collect();
            (d, Easing::Piecewise(Box::leak(stops.into_boxed_slice())))
        }
        _ => (0.001, Easing::Linear),
    }
}
