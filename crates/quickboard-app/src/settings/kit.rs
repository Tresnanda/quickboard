//! Minimal UI pieces Settings, onboarding and the recovery screen need before M5's shared
//! primitives (`src/ui/`) land: the one switch, a segmented control, row buttons, a select, the
//! confirm dialog and toasts. Each follows its v0.2.5 component's look and its catalog site;
//! reconcile with `src/ui/` when both exist.

use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::settings::{
    self as t, confirm as cf, select as sel, switch as sw, text as tx_,
};
use quickboard_theme::{radius, shadow, Icon};
use rune::{col, el, row, text, Align, Anim, El, Side, Transition, Tx};

use crate::motion::Motion;
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};

/// A press handler the kit wires to its controls.
pub type Handler = std::rc::Rc<dyn Fn(&mut AppState, &mut Tx)>;

/// A choice handler (segmented controls).
pub type Pick = std::rc::Rc<dyn Fn(&mut AppState, &str)>;
/// A choice handler that gets the change's `Tx` (the select).
pub type PickTx = std::rc::Rc<dyn Fn(&mut AppState, &str, &mut Tx)>;

/// The motion a view builds with, and whether it's reduced (the app's setting or the OS's).
#[derive(Clone, Copy)]
pub struct Feel {
    pub motion: Motion,
    pub reduced: bool,
}

impl Feel {
    /// The window's: the app's Reduce Motion turns Rune's reduced motion on for this commit.
    pub fn of(s: &AppState, cx: &mut rune::Cx<AppState>) -> Feel {
        let motion = s.motion();
        if motion.reduce {
            cx.reduced_motion(true);
        }
        Feel {
            motion,
            reduced: cx.is_reduced_motion(),
        }
    }
}

/// Wrap a closure as a [`Handler`].
pub fn handler(f: impl Fn(&mut AppState, &mut Tx) + 'static) -> Handler {
    std::rc::Rc::new(f)
}

fn on(e: El, h: &Handler) -> El {
    let h = h.clone();
    e.on_press(move |s: &mut AppState, tx: &mut Tx| h(s, tx))
}

/// `.qb-press` (scale 0.96 while held) on catalog site `site`'s press part; none under reduced
/// motion.
pub fn pressable(e: El, site: &str, part: usize, scale: f32, feel: Feel) -> El {
    if feel.reduced {
        return e;
    }
    let press = feel.motion.part(site, part);
    e.press_scale(scale).press_motion(press.enter, press.exit)
}

// --- The switch -----------------------------------------------------------------------------

/// The one switch (canonical `TOGGLE`, 44 × 24, knob 18): Settings' rows (SET-03) and
/// onboarding's (ONB-33) share it, with an ink or green track when on. The knob slides on the
/// site's knob curve; the track colour fades on the canonical hover curve in both sets (v0.2.5's
/// `.qb-press` snapped it, a bug not carried over).
pub fn switch(
    key: &str,
    label: &str,
    on: bool,
    on_color: quickboard_theme::Rgba,
    site: Site,
    feel: Feel,
    toggle: Handler,
) -> El {
    let Feel { motion, reduced } = feel;
    let (knob_part, press_part, press_scale) = match site {
        Site::Settings => (motion.part("SET-03", 0), ("SET-03", 2), 0.96),
        Site::Onboarding => (motion.part("ONB-33", 1), ("ONB-33", 2), 0.9),
    };
    let track_fade = crate::motion::anim(quickboard_theme::motion::canonical::HOVER.enter);
    let knob = el()
        .key("knob")
        .absolute(sw::INSET, sw::INSET)
        .size(sw::KNOB, sw::KNOB)
        .radius(radius::FULL)
        .fill(color(c::ELEV))
        .offset(if on { sw::TRAVEL } else { 0.0 }, 0.0)
        .offset_motion(knob_part.enter);
    let knob = with_shadow(knob, t::KNOB_SHADOW);
    let track = row()
        .key(key.to_owned())
        .role("switch")
        .label(label.to_owned())
        .checked(on)
        .size(sw::W, sw::H)
        .radius(radius::FULL)
        .fill(color(if on { on_color } else { sw::OFF }))
        .motion(crate::motion::as_spring_of(track_fade))
        .child(knob);
    let track = pressable(
        track,
        press_part.0,
        press_part.1,
        press_scale,
        Feel { motion, reduced },
    );
    on_press(track, &toggle)
}

/// Which catalog site a switch belongs to (its knob curve and press depth).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Settings,
    Onboarding,
}

fn on_press(e: El, h: &Handler) -> El {
    on(e, h)
}

// --- Segmented control (SET-04) -------------------------------------------------------------

/// Segments switch instantly (SET-04); the chosen one is white with `shadow-sm`.
pub fn segmented(
    key: &str,
    label: &str,
    options: &[(&str, &str)],
    value: &str,
    feel: Feel,
    pick: Pick,
) -> El {
    let mut track = row()
        .key(key.to_owned())
        .role("radiogroup")
        .label(label.to_owned())
        .padding(t::SEG_PAD)
        .radius(t::SEG_RADIUS)
        .fill(color(t::SEG_TRACK))
        .instant_changes();
    for (v, l) in options {
        let chosen = *v == value;
        let mut seg = row()
            .key(format!("{key}-{v}"))
            .role("radio")
            .label((*l).to_owned())
            .checked(chosen)
            .radius(t::SEG_ITEM_RADIUS)
            .px(t::SEG_ITEM_PAD_X)
            .py(t::SEG_ITEM_PAD_Y)
            .hover_group()
            .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
            .keyboard_focus_only();
        let mut label_el = text((*l).to_owned())
            .font(font(tx_::SEGMENT))
            .color(color(if chosen { c::INK } else { c::MUTED }));
        if chosen {
            seg = with_shadow(seg.fill(color(c::ELEV)), shadow::SM);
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
        track = track.child(pressable(seg, "SET-04", 1, 0.96, feel));
    }
    track
}

// --- Row buttons ----------------------------------------------------------------------------

/// How a row button looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// White with the default border, ink text ("Export…", "Replay", "Check for updates").
    Plain,
    /// Ink with white text ("Create…").
    Ink,
    /// "Clear…": rose.
    Danger,
    /// A backup button's done state: green.
    Done,
}

/// A 32 pt row button: an optional icon, then its label.
pub fn button(
    key: &str,
    look: Look,
    leading: Option<El>,
    label: El,
    disabled: bool,
    feel: Feel,
    press: Handler,
) -> El {
    let (fill, border) = match look {
        Look::Plain => (c::ELEV, Some(c::BORDER)),
        Look::Ink => (c::INK, None),
        Look::Danger => (t::tone::DANGER_FILL, Some(t::tone::DANGER_BORDER)),
        Look::Done => (t::tone::DONE_FILL, Some(t::tone::DONE_BORDER)),
    };
    let mut b = row()
        .key(key.to_owned())
        .role("button")
        .h(t::BUTTON_H)
        .px(t::BUTTON_PAD_X)
        .gap(t::BUTTON_GAP)
        .items_center()
        .justify_center()
        .radius(t::BUTTON_RADIUS)
        .fill(color(fill))
        .keyboard_focus_only()
        .disabled(disabled);
    if let Some(border) = border {
        b = b.border(1.0, color(border)).border_layout();
    }
    if let Some(i) = leading {
        b = b.child(i);
    }
    b = b.child(label);
    if disabled {
        return b.opacity(0.5);
    }
    on(pressable(b, "SET-01", 1, 0.96, feel), &press)
}

/// The ink colour of a [`Look`]'s label and icon.
pub fn ink(look: Look) -> quickboard_theme::Rgba {
    match look {
        Look::Plain => c::INK,
        Look::Ink => c::ELEV,
        Look::Danger => literal::DANGER,
        Look::Done => literal::SUCCESS_INK,
    }
}

/// A row button's label text.
pub fn button_text(s: impl Into<String>, look: Look) -> El {
    text(s.into())
        .font(font(tx_::BUTTON))
        .color(color(ink(look)))
}

// --- Select (SET-05) ------------------------------------------------------------------------

/// The Launch environment select: a trigger and, while `open`, a menu under it, right-aligned
/// 5 pt below (it appears and goes at once, SET-05; the chevron turns).
#[allow(clippy::too_many_arguments)]
pub fn select(
    key: &str,
    label: &str,
    options: &[(String, String)],
    value: &str,
    open: bool,
    feel: Feel,
    toggle: Handler,
    pick: PickTx,
) -> El {
    let motion = feel.motion;
    let current = options
        .iter()
        .find(|(v, _)| v == value)
        .map(|(_, l)| l.clone())
        .unwrap_or_default();
    let (cs, cstroke) = t::icon::CHEVRON;
    let turn = motion.part("SET-05", 0);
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
    let trigger = on(pressable(trigger, "SET-05", 2, 0.96, feel), &toggle);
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

// --- Confirm dialog (SHT-42, SHT-43) --------------------------------------------------------

/// A confirm request: what it says and what Confirm does.
#[derive(Clone, Debug, PartialEq)]
pub struct Confirm {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub danger: bool,
    pub action: super::ConfirmAction,
}

/// The confirm dialog over the whole window: scrim black/40 with a 3 pt backdrop blur, a 360 pt
/// card. Escape and a click outside cancel; Cancel takes focus first (Radix's default).
pub fn confirm_dialog(req: &Confirm, feel: Feel) -> El {
    let motion = feel.motion;
    let scrim_part = motion.part("SHT-42", 0);
    let card_part = motion.part("SHT-42", 1);
    let scrim = el()
        .key("confirm-scrim")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(color(overlay::SCRIM))
        .backdrop_blur(cf::SCRIM_BLUR)
        .transition(Transition::opacity())
        .transition_motion(scrim_part.enter, scrim_part.exit)
        .on_press(|s: &mut AppState, tx: &mut Tx| s.settings_answer(false, tx));
    let button =
        |key: &str, label: &str, fill: quickboard_theme::Rgba, ink: quickboard_theme::Rgba| {
            row()
                .key(key.to_owned())
                .role("button")
                .label(label.to_owned())
                .h(cf::BUTTON_H)
                .px(cf::BUTTON_PAD_X)
                .items_center()
                .radius(cf::BUTTON_RADIUS)
                .fill(color(fill))
                .child(
                    text(label.to_owned())
                        .font(font(tx_::DIALOG_BUTTON))
                        .color(color(ink)),
                )
        };
    let cancel = button("confirm-cancel", "Cancel", c::ELEV, c::TEXT)
        .border(1.0, color(c::BORDER))
        .border_layout()
        .autofocus()
        .on_press(|s: &mut AppState, tx: &mut Tx| s.settings_answer(false, tx));
    let ok_fill = if req.danger { literal::DANGER } else { c::INK };
    let ok = with_shadow(
        button("confirm-ok", &req.confirm_label, ok_fill, c::ELEV),
        shadow::INK,
    )
    .on_press(|s: &mut AppState, tx: &mut Tx| s.settings_answer(true, tx));
    let mut card = col()
        .key("confirm-card")
        .role("alertdialog")
        .label(req.title.clone())
        .w(cf::W)
        .max_w_full()
        .padding(cf::PAD)
        .radius(cf::RADIUS)
        .fill(color(c::ELEV))
        .child(
            text(req.title.clone())
                .font(font(tx_::DIALOG_TITLE))
                .color(color(c::INK))
                .wrap(),
        );
    if !req.message.is_empty() {
        card = card.child(
            text(req.message.clone())
                .key("confirm-message")
                .mt(cf::MESSAGE_GAP)
                .font(font(tx_::DIALOG_BODY))
                .color(color(c::MUTED))
                .wrap(),
        );
    }
    card = card.child(
        row()
            .mt(cf::BUTTONS_TOP)
            .gap(cf::BUTTONS_GAP)
            .justify_end()
            .child(pressable(cancel, "SHT-43", 0, 0.96, feel))
            .child(pressable(ok, "SHT-43", 0, 0.96, feel)),
    );
    // SHT-42 is never reduced in v0.2.5; here reduced motion keeps the fade only.
    let card = with_shadow(card, shadow::MODAL)
        .transition(
            Transition::asymmetric(
                Transition::scale(0.94).combined(Transition::offset(0.0, 10.0)),
                Transition::scale(0.97).combined(Transition::offset(0.0, 6.0)),
            )
            .combined(Transition::opacity()),
        )
        .transition_motion(card_part.enter, card_part.exit);
    let centre = col()
        .key("confirm-centre")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .padding(24.0)
        .items_center()
        .justify_center()
        .child(card)
        .transition(Transition::identity());
    el().key("confirm")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .raise()
        .modal_tx(true, |s: &mut AppState, tx: &mut Tx| {
            s.settings_answer(false, tx)
        })
        .transition(Transition::identity())
        .child(scrim)
        .child(centre)
}

// --- Toasts (GLB-03) ------------------------------------------------------------------------

/// A toast's tone: the colour of its icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Green,
    Rose,
}

/// One toast.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub text: String,
    pub icon: Option<Icon>,
    pub tone: Tone,
    /// When it goes, on the poll clock (set on the first poll after it shows).
    pub until: Option<f64>,
}

/// The toast stack, bottom centre, newest last; at most three.
pub fn toasts(list: &[Toast], motion: Motion) -> El {
    let part = motion.part("GLB-03", 0);
    let mut stack = col()
        .key("toasts")
        .role("status")
        .live_region(rune::LiveRegion::Polite)
        .pin(Some(0.0), None, Some(0.0), Some(t::toast::BOTTOM))
        .gap(t::toast::STACK_GAP)
        .items_center()
        .inert()
        .raise();
    for toast in list {
        let (is, istroke) = t::icon::TOAST;
        let tint = match toast.tone {
            Tone::Plain => c::INK,
            Tone::Green => literal::SUCCESS_INK,
            Tone::Rose => literal::DANGER,
        };
        let mut pill = row()
            .key(format!("toast-{}", toast.id))
            .label(toast.text.clone())
            .gap(t::toast::GAP)
            .items_center()
            .px(t::toast::PAD_X)
            .py(t::toast::PAD_Y)
            .radius(radius::FULL)
            .fill(color(c::ELEV))
            .border(1.0, color(t::toast::BORDER))
            .border_layout()
            .transition(
                Transition::offset(0.0, 12.0)
                    .combined(Transition::scale(0.96))
                    .combined(Transition::opacity()),
            )
            .transition_motion(part.enter, part.exit);
        if let Some(i) = toast.icon {
            pill = pill.child(icon(i, is, istroke, tint));
        }
        pill = pill.child(
            text(toast.text.clone())
                .font(font(tx_::DIALOG_BUTTON))
                .color(color(c::INK)),
        );
        stack = stack.child(with_shadow(pill, shadow::MODAL));
    }
    stack
}
