//! Onboarding's view (ONB-01 to ONB-41) and the pieces the recovery screen shares with it:
//! the backdrop, the logo, the corner button and the primary pill.
//!
//! Keys tests and agents use: `onboarding`, `onb-beat-<n>`, `onb-dot-<n>`, `onb-skip`,
//! `onb-back`, `onb-get-started`, `onb-name`, `onb-value`, `onb-save`, `onb-preview`,
//! `onb-stamp`, `onb-skip-for-now`, `onb-got-it`, `onb-show-me`, `onb-enable`, `onb-granted`,
//! `onb-launch-at-login`, `onb-clipboard-history`, `onb-continue`, `onb-loop-card`, `onb-open`.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::{Mutex, OnceLock};

use quickboard_theme::color::{literal, overlay};
use quickboard_theme::onboarding::{self as t, palette as p, text as tx_};
use quickboard_theme::{radius, Icon};
use rune::{
    col, el, row, text, text_input, Anim, AnimExt, Beat, Curve, Cx, Easing, El, Sequence, Spring,
    Transition, Tx,
};

use super::beat;
use crate::motion::{Motion, PartMotion};
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};
use crate::ui::switch::{self, Site};
use crate::ui::{handler, Handler};

/// The Save beat's fields.
pub const NAME_KEY: &str = "onb-name";
pub const VALUE_KEY: &str = "onb-value";

fn deg(d: f32) -> f32 {
    d * PI / 180.0
}

/// A part's enter curve as (seconds, easing), for keyframe sequences; a spring becomes its
/// settle time on `fallback`.
fn timing(part: &PartMotion, fallback: Easing) -> (f64, Easing) {
    match part.enter.curve {
        Curve::Tween { duration, easing } => (f64::from(duration), easing),
        Curve::Spring(s) => (f64::from(s.duration).max(0.2), fallback),
        _ => (0.0, fallback),
    }
}

/// A spring part played as keyframes: its settle time and its response baked into the easing,
/// so a slam overshoots exactly as the spring would (ONB-21, ONB-32, ONB-39).
fn baked(part: &PartMotion) -> (f64, Easing) {
    let (d, e) = crate::motion::bake(part.enter);
    (f64::from(d), e)
}

/// Beats sampled from `pose(u)` → (x, y, opacity, scale) over `duration`, linear between
/// samples, denser early: for keyframes whose channels keep their own times (ONB-20's dots).
fn sampled(duration: f64, pose: impl Fn(f32) -> (f32, f32, f32, f32)) -> Vec<Beat> {
    const N: usize = 16;
    (0..=N)
        .map(|k| {
            let u = (k as f32 / N as f32).powf(1.5);
            let (x, y, o, sc) = pose(u);
            Beat::new(f64::from(u) * duration)
                .translate(x, y)
                .opacity(o)
                .scale(sc)
                .easing(Easing::Linear)
        })
        .collect()
}

type SeqCache = Mutex<HashMap<(String, u8), &'static [Beat]>>;

/// A keyframe sequence built once per (name, motion set) and kept for the app's life.
fn seq(name: &str, motion: Motion, build: impl FnOnce() -> Vec<Beat>) -> &'static [Beat] {
    static CACHE: OnceLock<SeqCache> = OnceLock::new();
    let mut map = CACHE
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    map.entry((name.to_owned(), motion.set as u8))
        .or_insert_with(|| Box::leak(build().into_boxed_slice()))
}

pub use crate::ui::Fx;

// --- Shared with the recovery screen ----------------------------------------------------------

/// The static backdrop and the radial highlight (ONB-04 breathes unless reduced).
pub fn backdrop(feel: Fx, ambient: bool) -> Vec<El> {
    let stops: Vec<(f32, rune::Color)> =
        p::BACKDROP.iter().map(|(at, c)| (*at, color(*c))).collect();
    let base = el()
        .key("backdrop")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .linear_gradient(deg(155.0), stops);
    let hl = color(p::HIGHLIGHT);
    let mut highlight = el()
        .key("highlight")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radial_gradient(
            [0.5, 0.4],
            t::HIGHLIGHT_RADIUS,
            [(0.0, hl), (t::HIGHLIGHT_STOP, hl.alpha(0.0))],
        );
    if ambient && !feel.reduced {
        let part = feel.motion.part("ONB-04", 0);
        let (d, _) = timing(&part, Easing::EASE_IN_OUT);
        let beats = seq("breathe", feel.motion, || {
            vec![
                Beat::new(0.0).opacity(0.65),
                Beat::new(d / 2.0)
                    .opacity(1.0)
                    .scale(1.05)
                    .easing(Easing::EASE_IN_OUT),
                Beat::new(d).opacity(0.65).easing(Easing::EASE_IN_OUT),
            ]
        });
        highlight = highlight.sequence(Sequence::new(beats).repeating());
    }
    vec![base, highlight]
}

/// The drifting orbs (ONB-02, parallax ONB-03) and the light sweep (ONB-05): not drawn under
/// reduced motion.
fn ambient(s: &AppState, feel: Fx, size: (f32, f32)) -> Vec<El> {
    if feel.reduced {
        return Vec::new();
    }
    // The pointer moves a Live value (no view rebuild per move); the spring is ONB-03's 48/18.
    let parallax = feel.motion.part("ONB-03", 0).enter;
    let mut field = el()
        .key("orbs")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .inert()
        .live_offset(s.onboarding.parallax.smooth_with(parallax));
    for (i, orb) in t::ORBS.iter().enumerate() {
        let beats = seq(&format!("orb-{i}"), feel.motion, || {
            let d = orb.seconds;
            vec![
                Beat::new(0.0),
                Beat::new(d / 2.0)
                    .translate(orb.dx, orb.dy)
                    .scale(t::ORB_SCALE)
                    .easing(Easing::EASE_IN_OUT),
                Beat::new(d).easing(Easing::EASE_IN_OUT),
            ]
        });
        field = field.child(
            el().key(format!("orb-{i}"))
                .absolute(orb.x * size.0, orb.y * size.1)
                .size(orb.size, orb.size)
                .radius(radius::FULL)
                .fill(color(orb.color))
                .opacity(t::ORB_OPACITY)
                .blur(t::ORB_BLUR)
                .sequence(Sequence::new(beats).repeating()),
        );
    }
    let sweep_part = feel.motion.part("ONB-05", 0);
    let (d, _) = timing(&sweep_part, Easing::EASE_IN_OUT);
    let travel = 0.35 * size.0;
    let beats = seq(&format!("sweep-{}", travel as i32), feel.motion, || {
        vec![
            Beat::new(0.0).translate(-travel, 0.0),
            Beat::new(d)
                .translate(travel, 0.0)
                .easing(Easing::EASE_IN_OUT),
            Beat::new(2.0 * d)
                .translate(-travel, 0.0)
                .easing(Easing::EASE_IN_OUT),
        ]
    });
    let sw = color(p::SWEEP);
    let sweep = el()
        .key("sweep")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .inert()
        .linear_gradient(
            deg(115.0),
            [
                (0.0, sw.alpha(0.0)),
                (0.36, sw.alpha(0.0)),
                (0.5, sw),
                (0.64, sw.alpha(0.0)),
                (1.0, sw.alpha(0.0)),
            ],
        )
        .sequence(Sequence::new(beats).repeating());
    vec![field, sweep]
}

/// The logo tile: the mark on the backdrop, with the drop shadow under it only.
pub fn logo(size: f32, corner: f32) -> El {
    static MARK: OnceLock<&'static rune::Icon> = OnceLock::new();
    let mark = MARK.get_or_init(|| {
        Box::leak(Box::new(rune::Icon::svg(
            "quickboard-logo",
            quickboard_theme::onboarding::LOGO_SVG,
        )))
    });
    with_shadow(
        row()
            .key("logo")
            .role("img")
            .label("quickboard")
            .size(size, size)
            .radius(corner)
            .shadow_outside()
            .justify_center()
            .items_center()
            .child(rune::icon(mark, size * t::LOGO_MARK).color(color(literal::PANEL_INK))),
        t::LOGO_SHADOW,
    )
}

/// The soft violet glow behind the logo (`blur-3xl`).
pub fn glow(size: f32, alpha: f32) -> El {
    let g = color(p::GLOW.with_alpha(alpha));
    el().key("glow")
        .size(size, size)
        .radius(radius::FULL)
        .radial_gradient([0.5, 0.5], size / 2.0, [(0.0, g), (0.7, g.alpha(0.0))])
        .blur(32.0)
        .inert()
}

/// Skip / Quit, top right (ONB-06): hover grows to 1.04 over a black/5 fill, press 0.94.
pub fn corner_button(key: &str, label: &str, feel: Fx, press: Handler) -> El {
    let part = feel.motion.part("ONB-06", 0);
    let hover_fill = feel.motion.part("ONB-06", 1);
    let mut b = row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .px(t::SKIP_PAD_X)
        .py(t::SKIP_PAD_Y)
        .radius(radius::FULL)
        .hover_fill(color(overlay::CHIP))
        .hover_motion(hover_fill.enter, hover_fill.exit)
        .keyboard_focus_only()
        .press_on_return()
        .child(
            text(label.to_owned())
                .font(font(tx_::CORNER))
                .color(color(p::SKIP)),
        );
    if !feel.reduced {
        b = b
            .hover_scale(1.04)
            .press_scale(0.94)
            .press_motion(part.enter, part.exit);
    }
    let press = press.clone();
    b.on_press(move |s: &mut AppState, tx: &mut Tx| press(s, tx))
}

/// The OnboardCard sheen's resting centre (ONB-16: 50 % across, 28 % down).
pub const SHEEN_REST: [f32; 2] = [t::CARD_W * 0.5, CARD_H * 0.28];
/// The OnboardCard's height: padding, the 36 pt tile, the border.
const CARD_H: f32 = t::CARD_PAD * 2.0 + t::CARD_TILE + 2.0;

/// The pill's width, for its shine (the bar is a third of it): padding, the arrow, the label at
/// about 7.6 pt a character. The bar starts and ends outside the clip, so the estimate only
/// shifts when it crosses.
fn primary_width(label: &str, arrow: bool) -> f32 {
    let text = label.chars().count() as f32 * 7.6;
    t::PRIMARY_PAD_X * 2.0
        + text
        + if arrow {
            t::PRIMARY_GAP + t::ARROW.0
        } else {
            0.0
        }
}

/// The ink pill (ONB-12): hover lifts it 2 pt, nudges the arrow 3 pt and sweeps a shine bar
/// across it (and back on leave, as v0.2.5's variants do); press 0.96.
pub fn primary_button(
    s: &AppState,
    key: &str,
    label: &str,
    arrow: bool,
    feel: Fx,
    press: Handler,
) -> El {
    let settle = feel.motion.part("ONB-12", 0);
    let sheen = feel.motion.part("ONB-12", 1);
    let hovered = s.onboarding.hover.as_deref() == Some(key);
    let (ws, wstroke) = t::ARROW;
    // `absolute inset-y-0 -left-1/3 w-1/3 skew-x-12 bg-white/25 blur-md`, x −160 % ↔ 560 %.
    let bar_w = primary_width(label, arrow) / 3.0;
    let shine = el()
        .key("shine")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .clip_rounded(radius::FULL)
        .inert()
        .a11y_hidden()
        .child(
            el().pin(Some(-bar_w), Some(0.0), None, Some(0.0))
                .w(bar_w)
                .skew_xy(deg(12.0), 0.0)
                .fill(color(quickboard_theme::Rgba::white(0.25)))
                .blur(12.0)
                .offset(if hovered { 5.6 * bar_w } else { -1.6 * bar_w }, 0.0)
                .offset_motion(sheen.enter),
        );
    let mut b = row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .px(t::PRIMARY_PAD_X)
        .py(t::PRIMARY_PAD_Y)
        .gap(t::PRIMARY_GAP)
        .items_center()
        .radius(radius::FULL)
        .fill(color(literal::PANEL_INK))
        .keyboard_focus_only()
        // Return presses the beat's main button wherever focus is (but in a field, where it
        // submits); Space presses whichever button has focus.
        .default_button()
        .press_on_return()
        .child(shine)
        .child(
            text(label.to_owned())
                .font(font(tx_::PRIMARY))
                .color(color(quickboard_theme::color::ELEV)),
        );
    if arrow {
        b = b.child(
            icon(Icon::ArrowRight, ws, wstroke, quickboard_theme::color::ELEV)
                .offset(if hovered { 3.0 } else { 0.0 }, 0.0)
                .offset_motion(settle.enter),
        );
    }
    b = with_shadow(b, t::PRIMARY_SHADOW)
        .offset(0.0, if hovered { -2.0 } else { 0.0 })
        .offset_motion(settle.enter);
    if !feel.reduced {
        b = b.press_scale(0.96).press_motion(settle.enter, settle.exit);
    }
    let key_owned = key.to_owned();
    let press = press.clone();
    b.on_hover_change(move |s: &mut AppState, on: bool, _tx: &mut Tx| {
        if on {
            s.onboarding.hover = Some(key_owned.clone());
        } else if s.onboarding.hover.as_deref() == Some(key_owned.as_str()) {
            s.onboarding.hover = None;
        }
    })
    .on_press(move |s: &mut AppState, tx: &mut Tx| press(s, tx))
}

// --- The overlay ------------------------------------------------------------------------------

/// Everything onboarding draws over the main window, while it runs.
pub fn overlay(s: &AppState, cx: &mut Cx<AppState>) -> Option<El> {
    if !s.onboarding_drawn() {
        return None;
    }
    // Skip or "Open quickboard": the overlay blurs 10 pt, grows to 1.05 and fades (ONB-01).
    let leaving = !s.onboarding_visible();
    let feel = Fx::new(s, cx);
    let size = cx.window_size();
    let o = &s.onboarding;
    let enter = feel.motion.part("ONB-01", 0);
    let mut root = el()
        .key("onboarding")
        .role("dialog")
        .label("Welcome to quickboard")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .raise()
        .transition(Transition::opacity())
        .transition_motion(enter.enter, enter.exit)
        // The exit as properties, not a presence transition: Rune caps a leaving element's blur
        // at 4 pt and its scale at 1.1.
        .opacity(if leaving { 0.0 } else { 1.0 })
        .opacity_motion(enter.exit)
        .scale(if leaving { 1.05 } else { 1.0 })
        .scale_motion(enter.exit)
        .blur(if leaving { 10.0 } else { 0.0 })
        .blur_motion(enter.exit)
        .on_pointer_move_local(|s: &mut AppState, p, tx: &mut Tx| {
            let w = p.w.max(1.0);
            let h = p.h.max(1.0);
            s.onboarding
                .parallax
                .set([(0.5 - p.x / w) * t::PARALLAX, (0.5 - p.y / h) * t::PARALLAX]);
            tx.live_only();
        })
        .clip_rounded(0.0);
    root = if leaving {
        root.inert()
    } else {
        root.modal_trap()
    };
    root = root.children(backdrop(feel, true));
    root = root.children(ambient(s, feel, size));
    let column = col()
        .key("onb-column")
        .w_full()
        .max_w(t::COLUMN_MAX_W)
        .grow(1.0)
        .min_h(0.0)
        .px(t::COLUMN_PAD_X)
        .items_center()
        .justify_center()
        .child(beat_el(s, feel));
    let layout = col()
        .key("onb-layout")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .items_center()
        .child(column)
        .child(dots(o.beat, feel));
    root = root.child(layout);
    if o.beat < beat::FINISH {
        root = root.child(
            corner_button(
                "onb-skip",
                "Skip",
                feel,
                handler(|s, tx| s.onboarding_finish(tx.clock())),
            )
            .pin(None, Some(t::CORNER), Some(t::CORNER), None)
            // Mounted and removed at once (ONB-06, ONB-07), not on Rune's default fade.
            .transition(Transition::none()),
        );
    }
    if o.beat > beat::HELLO && o.beat < beat::FINISH {
        root = root.child(back_button(s, feel).transition(Transition::none()));
    }
    Some(root)
}

/// "← Back" (ONB-07): bottom left; hover nudges it 2 pt left and darkens it.
fn back_button(s: &AppState, feel: Fx) -> El {
    let nudge = feel.motion.part("ONB-07", 0);
    let fade = feel.motion.part("ONB-07", 1);
    let hovered = s.onboarding.hover.as_deref() == Some("onb-back");
    row()
        .key("onb-back")
        .role("button")
        .label("Back")
        .pin(Some(t::BACK_CORNER), None, None, Some(t::BACK_CORNER))
        .hover_group()
        .hover_motion_within(fade.enter, fade.exit)
        .keyboard_focus_only()
        .press_on_return()
        .offset(if hovered { -2.0 } else { 0.0 }, 0.0)
        .offset_motion(nudge.enter)
        .child(
            text("\u{2190} Back")
                .font(font(tx_::CORNER))
                .color(color(p::QUIET))
                .group_color(color(literal::PANEL_INK)),
        )
        .on_hover_change(|s: &mut AppState, on: bool, _tx: &mut Tx| {
            s.onboarding.hover = on.then(|| "onb-back".to_owned());
        })
        .on_press(|s: &mut AppState, tx: &mut Tx| s.onboarding_go(-1, tx))
}

/// The progress dots (ONB-08): the current one stretches to 24 pt and turns ink.
fn dots(current: usize, feel: Fx) -> El {
    let settle = feel.motion.part("ONB-08", 0).enter_spring();
    let mut r = row()
        .key("onb-dots")
        .role("progressbar")
        .label(format!("Step {} of {}", current + 1, t::BEATS))
        .h(t::DOTS_ROW)
        .gap(t::DOT_GAP)
        .items_center();
    for i in 0..t::BEATS {
        let on = i == current;
        r = r.child(
            el().key(format!("onb-dot-{i}"))
                .h(t::DOT)
                .radius(radius::FULL)
                .fill(color(if on { literal::PANEL_INK } else { p::DOT_IDLE }))
                .motion(settle)
                .animated_width(if on { t::DOT_ACTIVE_W } else { t::DOT }, settle),
        );
    }
    r
}

/// The current beat, remounted on every change so it zooms through (ONB-09): the old beat
/// leaves growing toward 1.14 while fading, then the new one comes in from 0.86.
///
/// The beat and everything in it mount at their from-poses and move to rest when `entered`
/// flips on the poll after the old beat's exit, as properties rather than presence transitions:
/// Rune's transitions drop the blur of anything that also travels, cap blur at 4 pt and scale
/// at 0.9–1.1, and the rising blocks and headline characters need 6 and 5 pt with travel.
fn beat_el(s: &AppState, feel: Fx) -> El {
    let o = &s.onboarding;
    let out = feel.motion.part("ONB-09", 0);
    let incoming = feel.motion.part("ONB-09", 1);
    let wait = if o.waits { out.exit_duration() } else { 0.0 };
    let entered = o.entered == o.generation;
    let b = Builder {
        s,
        feel,
        wait,
        entered,
    };
    let content = match o.beat {
        beat::HELLO => b.hello(),
        beat::SAVE => b.save(),
        beat::SUMMON => b.summon(),
        beat::TRAY => b.tray(),
        beat::SETUP => b.setup(),
        _ => b.finish(),
    };
    col()
        .key(format!("onb-beat-{}-{}", o.generation.max(1), o.beat))
        .w_full()
        .pt(t::COLUMN_PAD_TOP)
        .pb(t::COLUMN_PAD_BOTTOM)
        .items_center()
        .opacity(if entered { 1.0 } else { 0.0 })
        .opacity_motion(incoming.enter)
        .scale(if entered || feel.reduced { 1.0 } else { 0.86 })
        .scale_motion(incoming.enter)
        // The exit stays a presence transition (the beat is gone from state); Rune caps its
        // 1.14 at 1.1, under a fade that hides most of the difference.
        .transition(Transition::asymmetric(
            Transition::identity(),
            Transition::scale(1.14).combined(Transition::opacity()),
        ))
        .transition_motion(Anim::INSTANT, out.exit)
        .children(content)
}

struct Builder<'a> {
    s: &'a AppState,
    feel: Fx,
    /// Seconds the beat waits for the old one's exit.
    wait: f32,
    /// The beat's entrance has started: from-poses go to rest.
    entered: bool,
}

impl Builder<'_> {
    /// A from-pose that rises to rest when the beat enters: opacity 0, `dy` down, `blur` pt,
    /// moving on `curve` after `delay` seconds from the beat's mount. Under reduced motion only
    /// the fade plays.
    fn reveal(&self, e: El, curve: Anim, delay: f32, dy: f32, blur: f32) -> El {
        // `entered` flips 20 ms after the mount (see `Onboarding::enter_beat`).
        let a = curve.delay((delay - 0.02).max(0.0));
        let at_rest = self.entered || self.feel.reduced;
        e.opacity(if self.entered { 1.0 } else { 0.0 })
            .opacity_motion(a)
            .offset(0.0, if at_rest { 0.0 } else { dy })
            .offset_motion(a)
            .blur(if at_rest { 0.0 } else { blur })
            .blur_motion(a)
    }

    /// ONB-10: a block rising into place, the `i`th of its beat (0.08 + 0.07 i s): opacity,
    /// y 18 → 0 and blur 6 → 0 on 0.52 s ease-out. Wrapped, so the block keeps its own offset
    /// (the pill's hover lift).
    fn rise(&self, e: El, i: u32) -> El {
        let part = self.feel.motion.part("ONB-10", 0);
        let wrap = col()
            .key(format!("rise-{i}"))
            .w_full()
            .items_center()
            .transition(Transition::none())
            .child(e);
        self.reveal(wrap, part.enter, 0.08 + 0.07 * i as f32, 18.0, 6.0)
    }

    /// ONB-11: a headline whose characters rise one after another from `base` s.
    fn kinetic(
        &self,
        key: &str,
        words: &str,
        style: quickboard_theme::typography::TextStyle,
        base: f32,
    ) -> El {
        let part = self.feel.motion.part("ONB-11", 0);
        let mut r = row()
            .key(key.to_owned())
            .role("heading")
            .label(words.to_owned())
            .justify_center();
        for (i, ch) in words.chars().enumerate() {
            let glyph = if ch == ' ' { '\u{a0}' } else { ch };
            // Each character: y 18 → 0, opacity, blur 5 → 0 on 0.5 s ease-out, 28 ms apart.
            let c = text(glyph.to_string())
                .key(format!("c{i}"))
                .font(font(style))
                .color(color(literal::PANEL_INK))
                .a11y_hidden()
                .transition(Transition::none());
            r = r.child(self.reveal(c, part.enter, base + 0.028 * i as f32, 18.0, 5.0));
        }
        r
    }

    fn para(
        &self,
        key: &str,
        words: &str,
        style: quickboard_theme::typography::TextStyle,
        max_w: Option<f32>,
    ) -> El {
        let mut e = text(words.to_owned())
            .key(key.to_owned())
            .font(font(style))
            .color(color(literal::ONBOARDING_INK))
            .wrap()
            .align(rune::Align::Center);
        if let Some(w) = max_w {
            e = e.max_w(w);
        }
        e
    }

    /// The OnboardCard with its tilt and sheen (ONB-16): the pointer tips it up to ±9° toward
    /// itself on the 200/16 spring and moves a violet sheen 1:1, through Live values (no view
    /// rebuild per move). Leaving springs it flat; the sheen stays. Off under reduced motion.
    fn card(&self, name: &str, value: &str) -> El {
        let tilt = &self.s.onboarding.tilt;
        let spring = self.feel.motion.part("ONB-16", 0).enter;
        let sh = color(p::SHEEN);
        let sheen = el()
            .key("sheen")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .clip_rounded(t::CARD_RADIUS)
            .inert()
            .a11y_hidden()
            .child(
                el().absolute(-SHEEN_R, -SHEEN_R)
                    .size(2.0 * SHEEN_R, 2.0 * SHEEN_R)
                    .radial_gradient([0.5, 0.5], SHEEN_R, [(0.0, sh), (0.62, sh.alpha(0.0))])
                    .live_offset(&tilt.sheen),
            );
        let card = onboard_card_with(name, value, Some(sheen))
            .perspective(800.0)
            .live_rotate_x(tilt.rx.smooth_with(spring))
            .live_rotate_y(tilt.ry.smooth_with(spring));
        if self.feel.reduced {
            return card;
        }
        card.on_pointer_move_local(|s: &mut AppState, p, tx: &mut Tx| {
            let px = (p.x / p.w.max(1.0)).clamp(0.0, 1.0);
            let py = (p.y / p.h.max(1.0)).clamp(0.0, 1.0);
            let max = deg(t::CARD_TILT_DEG);
            let tilt = &s.onboarding.tilt;
            tilt.ry.set((px - 0.5) * max);
            tilt.rx.set((0.5 - py) * max);
            tilt.sheen.set([px * p.w, py * p.h]);
            tx.live_only();
        })
        .on_hover_change(|s: &mut AppState, on: bool, tx: &mut Tx| {
            if !on {
                s.onboarding.tilt.rx.set(0.0);
                s.onboarding.tilt.ry.set(0.0);
            }
            tx.live_only();
        })
    }

    fn primary(&self, key: &str, label: &str, press: Handler) -> El {
        primary_button(self.s, key, label, true, self.feel, press).mt(t::PRIMARY_TOP)
    }

    // --- 0. Hello (ONB-13) ---------------------------------------------------------------------

    fn hello(&self) -> Vec<El> {
        let flip = self.feel.motion.part("ONB-13", 0);
        let glow_part = self.feel.motion.part("ONB-13", 1);
        let float = self.feel.motion.part("ONB-13", 2);
        let entered = self.entered;
        let (gd, ge) = timing(&glow_part, quickboard_theme_emil_out());
        let glow_beats = seq("hello-glow", self.feel.motion, || {
            vec![
                Beat::new(0.0).opacity(0.0).scale(0.5),
                Beat::new(gd * 0.5).opacity(0.85).scale(1.15).easing(ge),
                Beat::new(gd).opacity(0.5).scale(1.0).easing(ge),
            ]
        });
        let (fd, _) = timing(&float, Easing::EASE_IN_OUT);
        let float_beats = seq("hello-float", self.feel.motion, || {
            vec![
                Beat::new(0.0),
                Beat::new(fd / 2.0)
                    .translate(0.0, -7.0)
                    .easing(Easing::EASE_IN_OUT),
                Beat::new(fd).easing(Easing::EASE_IN_OUT),
            ]
        });
        let glow_el = glow(t::LOGO_GLOW, 1.0)
            .absolute(
                (t::LOGO - t::LOGO_GLOW) / 2.0,
                (t::LOGO - t::LOGO_GLOW) / 2.0,
            )
            .sequence(Sequence::new(glow_beats).delay(f64::from(self.wait) + 0.1));
        let mark = logo(t::LOGO, t::LOGO_RADIUS).sequence(
            Sequence::new(float_beats)
                .repeating()
                .delay(f64::from(self.wait) + f64::from(float.delay)),
        );
        // Opacity 0 → 1, scale .55 → 1 and rotateY −95° → 0 on the 190/15 flip spring, the
        // beat's first block (0.08 s).
        let flip_in = flip.enter.delay(0.06);
        let rest = entered || self.feel.reduced;
        let tile = el()
            .key("hello-logo")
            .size(t::LOGO, t::LOGO)
            .child(glow_el)
            .child(mark)
            .perspective(800.0)
            .rotate_y(if rest { 0.0 } else { deg(-95.0) })
            .rotate_y_motion(flip_in)
            .scale(if rest { 1.0 } else { 0.55 })
            .scale_motion(flip_in)
            .opacity(if entered { 1.0 } else { 0.0 })
            .opacity_motion(flip_in)
            .transition(Transition::none());
        vec![
            tile,
            self.kinetic(
                "onb-wordmark",
                "quickboard",
                quickboard_theme::typography::role::WORDMARK,
                0.35,
            )
            .mt(24.0),
            self.rise(
                self.para(
                    "onb-tagline",
                    "Save anything once. Summon it back to your cursor in seconds.",
                    tx_::TAGLINE,
                    Some(t::TAGLINE_MAX_W),
                )
                .mt(6.0),
                1,
            ),
            self.rise(
                self.primary(
                    "onb-get-started",
                    "Get started",
                    handler(|s, tx| s.onboarding_go(1, tx)),
                ),
                2,
            ),
        ]
    }

    // --- 1. Save (ONB-14 to ONB-22) ------------------------------------------------------------

    fn save(&self) -> Vec<El> {
        let o = &self.s.onboarding;
        let has = !o.name.text.trim().is_empty() || !o.value.text.trim().is_empty();
        let fields = col()
            .key("onb-fields")
            .w(t::INPUTS_W)
            .max_w_full()
            .gap(t::INPUT_GAP)
            .child(self.field(
                NAME_KEY,
                "Name (e.g. Work email)",
                &o.name,
                tx_::INPUT_NAME,
                |s| &mut s.onboarding.name,
            ))
            .child(self.field(
                VALUE_KEY,
                "Value (the text, link, or address)",
                &o.value,
                tx_::INPUT,
                |s| &mut s.onboarding.value,
            ));
        let mut slot = row()
            .key("onb-preview-slot")
            .mt(t::PREVIEW_TOP)
            .h(t::PREVIEW_SLOT)
            .justify_center()
            .items_center();
        if has || o.preview_shown {
            // ONB-15: mounts flat on the typing commit (which lands at once), then flips up
            // toward the viewer on the next poll: rotateX −55° → 0, y 24 → 0, scale .9 → 1,
            // opacity, on the 280/18 spring. Clearing both fields plays the exit.
            let spring = self.feel.motion.part("ONB-15", 0);
            let shown = o.preview_shown;
            let rest = shown || self.feel.reduced;
            let card = self.card(o.name.text.trim(), o.value.text.trim());
            let mut preview = el()
                .key("onb-preview")
                .child(card)
                .perspective(900.0)
                .rotate_x(if rest { 0.0 } else { deg(-55.0) })
                .rotate_x_motion(spring.enter)
                .offset(0.0, if rest { 0.0 } else { 24.0 })
                .offset_motion(spring.enter)
                .scale(if rest { 1.0 } else { 0.9 })
                .scale_motion(spring.enter)
                .opacity(if shown { 1.0 } else { 0.0 })
                .opacity_motion(spring.enter)
                .transition(Transition::asymmetric(
                    Transition::identity(),
                    Transition::scale(0.9).combined(Transition::opacity()),
                ))
                .transition_motion(Anim::INSTANT, spring.exit);
            // ONB-17: the squash-and-stretch, frame by frame.
            if let Some(sq) = o.squash.filter(|q| q.kind == super::Squash::Stamp) {
                preview = preview.scale_xy(sq.sx, sq.sy);
            }
            if o.stamping {
                preview = preview.child(self.stamp());
            }
            slot = slot.child(preview);
        }
        vec![
            self.kinetic(
                "onb-save-title",
                "Save your first thing",
                tx_::HEADLINE,
                0.12,
            ),
            self.rise(
                self.para(
                    "onb-save-sub",
                    "Give it a name, then the value you'll paste later.",
                    tx_::SUBTITLE,
                    None,
                )
                .mt(6.0),
                0,
            ),
            self.rise(fields.mt(t::INPUTS_TOP), 1),
            slot,
            self.rise(
                self.primary(
                    "onb-save",
                    "Save it",
                    handler(|s, tx| s.onboarding_save(tx)),
                ),
                2,
            ),
        ]
    }

    fn field(
        &self,
        key: &'static str,
        placeholder: &str,
        edit: &rune::TextEdit,
        style: quickboard_theme::typography::TextStyle,
        bind: fn(&mut AppState) -> &mut rune::TextEdit,
    ) -> El {
        // Focusing a field lands at once in Rune; the drawn focus follows a frame later so the
        // 1.012 scale and the shadow ease in (ONB-14).
        let focused = self.s.onboarding.focus_shown == Some(key);
        let settle = self.feel.motion.part("ONB-14", 0);
        let input = text_input(edit, font(style))
            .key(key)
            .label(placeholder.to_owned())
            .single_line()
            .w_full()
            .color(color(literal::PANEL_INK))
            .caret_color(color(literal::PANEL_INK))
            .placeholder(placeholder.to_owned(), color(p::PLACEHOLDER))
            .spellcheck(false)
            .autocorrect(false)
            .on_edit(move |s: &mut AppState| bind(s))
            .on_submit(|s: &mut AppState, tx: &mut Tx| s.onboarding_save(tx))
            .on_focus_change(move |s: &mut AppState, on: bool, _tx: &mut Tx| {
                if on {
                    s.onboarding.focus = Some(key);
                } else if s.onboarding.focus == Some(key) {
                    s.onboarding.focus = None;
                }
            });
        let mut boxed = row()
            .key(format!("{key}-box"))
            .w_full()
            .px(t::INPUT_PAD_X)
            .py(t::INPUT_PAD_Y)
            .radius(t::INPUT_RADIUS)
            .fill(color(t::INPUT_FILL))
            .border(1.0, color(t::INPUT_BORDER))
            .border_layout()
            .child(input)
            .scale(if focused && !self.feel.reduced {
                t::INPUT_FOCUS_SCALE
            } else {
                1.0
            })
            .scale_motion(settle.enter)
            .motion(settle.enter_spring());
        if focused {
            boxed = with_shadow(boxed, t::INPUT_FOCUS);
        }
        boxed
    }

    /// The stamp of approval (ONB-18 to ONB-21): flash, shockwave, particles, the badge slam.
    fn stamp(&self) -> El {
        let m = self.feel.motion;
        let green = color(literal::SUCCESS_INK);
        let flash_part = m.part("ONB-18", 0);
        let (fd, fe) = timing(&flash_part, quickboard_theme_emil_out());
        let flash = seq("stamp-flash", m, || {
            vec![
                Beat::new(0.0).opacity(0.0),
                Beat::new(fd * 0.3).opacity(0.16).easing(fe),
                Beat::new(fd).opacity(0.0).easing(fe),
            ]
        });
        let ring_part = m.part("ONB-19", 0);
        let (rd, re) = timing(&ring_part, quickboard_theme_emil_out());
        let ring = seq("stamp-ring", m, || {
            vec![
                Beat::new(0.0).opacity(0.0).scale(0.5),
                Beat::new(rd * 0.25).opacity(0.85).scale(1.0).easing(re),
                Beat::new(rd).opacity(0.0).scale(2.4).easing(re),
            ]
        });
        // ONB-21: scale 1.9 → 1, opacity, rotate −18° → −7° on the 520/12 spring, baked.
        let slam_part = m.part("ONB-21", 0);
        let slam = seq("stamp-slam", m, || {
            let (sd, se) = baked(&slam_part);
            vec![
                Beat::new(0.0).opacity(0.0).scale(1.9).rotate(deg(-18.0)),
                Beat::new(sd)
                    .opacity(1.0)
                    .scale(1.0)
                    .rotate(deg(-7.0))
                    .easing(se),
            ]
        });
        let (cs, cstroke) = t::STAMP_CHECK;
        let mut stamp = row()
            .key("onb-stamp")
            .role("status")
            .label("Saved")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .justify_center()
            .items_center()
            .inert()
            .transition(Transition::identity())
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(t::CARD_RADIUS)
                    .fill(green)
                    .sequence(Sequence::new(flash).delay(f64::from(flash_part.delay))),
            )
            .child(centred(
                centre_box(t::STAMP, t::STAMP)
                    .radius(radius::FULL)
                    .border(2.0, green)
                    .sequence(Sequence::new(ring).delay(f64::from(ring_part.delay))),
            ));
        let part = m.part("ONB-20", 0);
        let (pd, pe) = timing(&part, quickboard_theme_emil_out());
        for i in 0..t::PARTICLES {
            let a = i as f32 / t::PARTICLES as f32 * 2.0 * PI;
            // ONB-20: x, y 0 → 50 pt out over the whole 0.55 s; opacity [0, 1, 0] and scale
            // [1, 1, .3] at halves; every channel on the ease-out.
            let beats = seq(&format!("particle-{i}"), m, || {
                sampled(pd, |u| {
                    let e = |x: f32| pe.eval(x.clamp(0.0, 1.0));
                    let fly = t::PARTICLE_FLY * e(u);
                    let (o, sc) = if u <= 0.5 {
                        (e(u * 2.0), 1.0)
                    } else {
                        let k = e(u * 2.0 - 1.0);
                        (1.0 - k, 1.0 - 0.7 * k)
                    };
                    (a.cos() * fly, a.sin() * fly, o, sc)
                })
            });
            stamp = stamp.child(centred(
                centre_box(t::PARTICLE, t::PARTICLE)
                    .radius(radius::FULL)
                    .fill(green)
                    .sequence(Sequence::new(beats).delay(f64::from(part.delay))),
            ));
        }
        let badge = with_shadow(
            row()
                .size(t::STAMP, t::STAMP)
                .radius(radius::FULL)
                .fill(green)
                .justify_center()
                .items_center()
                .child(icon(
                    Icon::Check,
                    cs,
                    cstroke,
                    quickboard_theme::color::ELEV,
                )),
            t::STAMP_SHADOW,
        )
        .sequence(Sequence::new(slam).delay(f64::from(slam_part.delay)));
        stamp.child(badge)
    }

    // --- 2. Summon and 3. Tray (ONB-23 to ONB-29) ----------------------------------------------

    fn keycaps(&self, keys: &[&str], hit: bool) -> El {
        let m = self.feel.motion;
        let mut caps = row()
            .key(format!("caps-{hit}"))
            .gap(t::KEYCAP_GAP)
            .items_center();
        for (i, k) in keys.iter().enumerate() {
            if i > 0 {
                caps = caps.child(
                    text("+")
                        .font(font(tx_::KEY_PLUS))
                        .color(color(p::PLACEHOLDER)),
                );
            }
            let wide = k.chars().count() > 1;
            let mut cap = row()
                .h(t::KEYCAP)
                .justify_center()
                .items_center()
                .radius(t::KEYCAP_RADIUS)
                .fill(color(quickboard_theme::color::ELEV))
                .border(1.0, color(t::INPUT_BORDER))
                .border_layout()
                .child(
                    text((*k).to_owned())
                        .font(font(tx_::KEYCAP))
                        .color(color(literal::PANEL_INK)),
                );
            cap = if wide {
                cap.px(t::KEYCAP_WIDE_PAD_X)
            } else {
                cap.w(t::KEYCAP)
            };
            caps = caps.child(with_shadow(cap, t::KEYCAP_SHADOW));
        }
        if hit {
            // ONB-24: the keys press down, `scaleY [1, .76, 1]` and `y [0, 5, 0]`, frame by
            // frame (Rune's sequences only scale uniformly).
            if let Some(sq) = self
                .s
                .onboarding
                .squash
                .filter(|q| q.kind == super::Squash::Keys)
            {
                caps = caps
                    .scale_xy(sq.sx, sq.sy)
                    .offset(0.0, sq.y)
                    .offset_motion(Anim::INSTANT);
            }
        } else {
            let bob = m.part("ONB-23", 0);
            let (d, _) = timing(&bob, Easing::EASE_IN_OUT);
            let beats = seq("key-bob", m, || {
                vec![
                    Beat::new(0.0),
                    Beat::new(d / 2.0)
                        .translate(0.0, -6.0)
                        .easing(Easing::EASE_IN_OUT),
                    Beat::new(d).easing(Easing::EASE_IN_OUT),
                ]
            });
            caps = caps.sequence(Sequence::new(beats).repeating());
        }
        let mut wrap = el().key("onb-keys").child(caps);
        if hit {
            let ring_part = m.part("ONB-24", 1);
            let (d, e) = timing(&ring_part, quickboard_theme_emil_out());
            let beats = seq("key-ring", m, || {
                vec![
                    Beat::new(0.0).opacity(0.85).scale(0.85),
                    Beat::new(d).opacity(0.0).scale(1.45).easing(e),
                ]
            });
            wrap = wrap.child(
                el().key("key-ring")
                    .pin(
                        Some(-t::KEY_RING_OUT),
                        Some(-t::KEY_RING_OUT),
                        Some(-t::KEY_RING_OUT),
                        Some(-t::KEY_RING_OUT),
                    )
                    .radius(t::KEY_RING_RADIUS)
                    .border(2.0, color(literal::ONBOARDING_RING))
                    .inert()
                    .sequence(Sequence::new(beats)),
            );
        }
        wrap
    }

    /// The headline that swaps when the panel shows (ONB-25, `mode="wait"`).
    fn swap_headline(&self, key: &str, words: &str, swapped: bool) -> El {
        let out = self.feel.motion.part("ONB-25", 0);
        let incoming = self.feel.motion.part("ONB-25", 1);
        // The travel and the fade on the outer element, the blur in place on the inner one:
        // Rune drops the blur of a transition that travels. It peaks at Rune's 4 pt (5 in the
        // TS).
        let words_el = text(words.to_owned())
            .font(font(tx_::HEADLINE))
            .color(color(literal::PANEL_INK))
            .key("words")
            .transition(Transition::blur(5.0))
            .transition_motion(incoming.enter, out.exit);
        let e = el()
            .key(format!("{key}-{swapped}"))
            .role("heading")
            .label(words.to_owned())
            .child(words_el)
            .transition(Transition::asymmetric(
                Transition::offset(0.0, 8.0).combined(Transition::opacity()),
                Transition::offset(0.0, -6.0).combined(Transition::opacity()),
            ))
            .transition_motion(incoming.enter, out.exit);
        if swapped {
            e.enter_delay(out.exit_duration())
        } else {
            e
        }
    }

    fn got_it(&self) -> El {
        let pop = self.feel.motion.part("ONB-29", 0);
        el().key("onb-got-it-wrap")
            .child(self.primary(
                "onb-got-it",
                "Got it",
                handler(|s, tx| s.onboarding_go(1, tx)),
            ))
            .transition(
                Transition::scale(0.85)
                    .allow_small_scale()
                    .combined(Transition::opacity()),
            )
            .transition_motion(pop.enter, pop.exit)
            .enter_delay(pop.delay)
    }

    fn link(&self, key: &str, label: &str, strong: bool, press: Handler) -> El {
        let fade = self.feel.motion.part("ONB-07", 1);
        let ink = if strong { p::VIOLET } else { p::QUIET };
        let press = press.clone();
        row()
            .key(key.to_owned())
            .role("button")
            .label(label.to_owned())
            .hover_group()
            .hover_motion_within(fade.enter, fade.exit)
            .keyboard_focus_only()
            .press_on_return()
            .child(
                text(label.to_owned())
                    .font(font(if strong { tx_::LINK_STRONG } else { tx_::LINK }))
                    .color(color(ink))
                    .group_color(color(literal::PANEL_INK)),
            )
            .on_press(move |s: &mut AppState, tx: &mut Tx| press(s, tx))
    }

    fn summon(&self) -> Vec<El> {
        let o = &self.s.onboarding;
        let hit = o.summoned;
        let name = o.saved.as_ref().map(|(n, _)| n.clone()).unwrap_or_default();
        let keys = self.s.launch.identity.summon_keys();
        let caps: Vec<&str> = keys.iter().map(String::as_str).collect();
        let hotkey = keys.concat();
        let mut out = vec![
            self.rise(self.keycaps(&caps, hit), 0),
            self.rise(
                self.swap_headline(
                    "onb-summon-title",
                    if hit { "There it is" } else { "Now summon it" },
                    hit,
                )
                .mt(t::HEADLINE_TOP),
                1,
            ),
            self.rise(
                self.para(
                    "onb-summon-sub",
                    &if hit {
                        "Summoned from anywhere, dropped right where you need it.".to_owned()
                    } else {
                        format!("Press {hotkey} anywhere and \u{201c}{name}\u{201d} will appear.")
                    },
                    tx_::SUBTITLE_RELAXED,
                    Some(t::SUBTITLE_MAX_W),
                )
                .mt(t::SUBTITLE_TOP),
                2,
            ),
        ];
        let mut slot = row()
            .key("onb-summoned-slot")
            .mt(t::SUMMONED_TOP)
            .h(t::SUMMONED_SLOT)
            .justify_center()
            .items_center();
        if hit {
            slot = slot.child(self.summoned_card(o.saved.as_ref()));
        }
        out.push(slot);
        if hit {
            out.push(self.got_it());
        } else {
            out.push(
                self.rise(
                    self.link(
                        "onb-skip-for-now",
                        "Skip for now",
                        false,
                        handler(|s, tx| s.onboarding_go(1, tx)),
                    )
                    .mt(t::LINKS_TOP)
                    .transition(Transition::none()),
                    3,
                ),
            );
        }
        out
    }

    /// The card you made, materialising from a point of light (ONB-26 to ONB-28).
    fn summoned_card(&self, saved: Option<&(String, String)>) -> El {
        let m = self.feel.motion;
        let mat = m.part("ONB-26", 0);
        let burst_part = m.part("ONB-27", 0);
        let (bd, be) = timing(&burst_part, quickboard_theme_emil_out());
        let burst = seq("summon-burst", m, || {
            vec![
                Beat::new(0.0).opacity(1.0).scale(0.3),
                Beat::new(bd).opacity(0.0).scale(2.2).easing(be),
            ]
        });
        let (name, value) = saved.cloned().unwrap_or_default();
        let mut card = el().key("onb-summoned").child(centred(
            centre_box(240.0, 240.0)
                .radius(radius::FULL)
                .fill(color(quickboard_theme::color::ELEV))
                .blur(20.0)
                .sequence(Sequence::new(burst)),
        ));
        for i in 0..3 {
            let part = m.part("ONB-28", i);
            let (rd, re) = timing(&part, quickboard_theme_emil_out());
            let to = 2.6 + 0.8 * i as f32;
            let beats = seq(&format!("portal-{i}"), m, || {
                vec![
                    Beat::new(0.0).opacity(0.6).scale(0.4),
                    Beat::new(rd).opacity(0.0).scale(to).easing(re),
                ]
            });
            card = card.child(centred(
                centre_box(112.0, 112.0)
                    .radius(radius::FULL)
                    .border(1.0, color(literal::ONBOARDING_RING))
                    .sequence(Sequence::new(beats).delay(f64::from(part.delay))),
            ));
        }
        // ONB-26: opacity, scale .25 → 1 and blur 12 → 0 on the 230/17 spring, from the frame
        // after the hotkey's commit mounted it (Rune's transitions stop at .5 and 4 pt).
        let shown = self.s.onboarding.reacted;
        let rest = shown || self.feel.reduced;
        let body = el()
            .key("onb-summoned-card")
            .child(self.card(&name, &value))
            .opacity(if shown { 1.0 } else { 0.0 })
            .opacity_motion(mat.enter)
            .scale(if rest { 1.0 } else { 0.25 })
            .scale_motion(mat.enter)
            .blur(if rest { 0.0 } else { 12.0 })
            .blur_motion(mat.enter);
        card.child(body).transition(Transition::none())
    }

    fn tray(&self) -> Vec<El> {
        let o = &self.s.onboarding;
        let hit = o.tray_shown;
        let keys = self.s.launch.identity.tray_keys();
        let caps: Vec<&str> = keys.iter().map(String::as_str).collect();
        let waiting = format!(
            "A staging area for things on the move. Press {} and it appears beside your work.",
            keys.concat()
        );
        let mut out = vec![
            self.rise(self.keycaps(&caps, hit), 0),
            self.rise(
                self.swap_headline(
                    "onb-tray-title",
                    if hit {
                        "There's your tray"
                    } else {
                        "One more: the tray"
                    },
                    hit,
                )
                .mt(t::HEADLINE_TOP),
                1,
            ),
            self.rise(
                self.para(
                    "onb-tray-sub",
                    if hit {
                        "It floats beside your work. Drop in files and images, sort them into \
                         lanes, then send a whole lane to your board in one step."
                    } else {
                        &waiting
                    },
                    tx_::SUBTITLE_RELAXED,
                    Some(t::SUBTITLE_MAX_W),
                )
                .mt(t::SUBTITLE_TOP),
                2,
            ),
        ];
        if hit {
            out.push(self.got_it());
        } else {
            out.push(
                self.rise(
                    col()
                        .key("onb-tray-links")
                        .mt(t::LINKS_TOP)
                        .gap(t::LINKS_GAP)
                        .items_center()
                        .transition(Transition::none())
                        .child(self.link(
                            "onb-show-me",
                            "Show me instead",
                            true,
                            handler(|s, _| s.onboarding_show_tray()),
                        ))
                        .child(self.link(
                            "onb-skip-for-now",
                            "Skip for now",
                            false,
                            handler(|s, tx| s.onboarding_go(1, tx)),
                        )),
                    3,
                ),
            );
        }
        out
    }

    // --- 4. Setup (ONB-30 to ONB-34) -----------------------------------------------------------

    fn setup(&self) -> Vec<El> {
        let s = self.s;
        let ax = s.onboarding.accessibility;
        let login = s.launch_at_login.unwrap_or(false);
        let clip = s.board.settings.clipboard_history;
        let ax_control = if ax {
            let slam = self.feel.motion.part("ONB-32", 2);
            let (gc, gstroke) = t::GRANTED_CHECK;
            // ONB-32: scale 1.7 → 1, opacity, rotate −16° → 0 on 520/12 (baked), and a ring
            // scale .8 → 2.3, opacity .9 → 0 over 0.6 s.
            let m = self.feel.motion;
            let beats = seq("granted-slam", m, || {
                let (d, e) = baked(&slam);
                vec![
                    Beat::new(0.0).opacity(0.0).scale(1.7).rotate(deg(-16.0)),
                    Beat::new(d).opacity(1.0).scale(1.0).rotate(0.0).easing(e),
                ]
            });
            let ring_part = m.part("ONB-32", 3);
            let ring = seq("granted-ring", m, || {
                let (d, e) = timing(&ring_part, quickboard_theme_emil_out());
                vec![
                    Beat::new(0.0).opacity(0.9).scale(0.8),
                    Beat::new(d).opacity(0.0).scale(2.3).easing(e),
                ]
            });
            row()
                .key("onb-granted")
                .role("img")
                .label("Paste at cursor is on")
                .size(t::GRANTED, t::GRANTED)
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .radius(radius::FULL)
                        .border(2.0, color(literal::SUCCESS_INK))
                        .inert()
                        .sequence(Sequence::new(ring)),
                )
                .child(
                    row()
                        .size(t::GRANTED, t::GRANTED)
                        .radius(radius::FULL)
                        .fill(color(literal::SUCCESS_INK))
                        .justify_center()
                        .items_center()
                        .child(icon(
                            Icon::Check,
                            gc,
                            gstroke,
                            quickboard_theme::color::ELEV,
                        ))
                        .sequence(Sequence::new(beats)),
                )
                .transition(Transition::none())
        } else {
            let press = self.feel.motion.part("ONB-32", 1);
            let mut b = row()
                .key("onb-enable")
                .role("button")
                .label("Enable paste at cursor")
                .px(t::ENABLE_PAD_X)
                .py(t::ENABLE_PAD_Y)
                .radius(radius::FULL)
                .fill(color(literal::PANEL_INK))
                .keyboard_focus_only()
                .press_on_return()
                .transition(Transition::none())
                .child(
                    text("Enable")
                        .font(font(tx_::ENABLE))
                        .color(color(quickboard_theme::color::ELEV)),
                )
                .on_press(|s: &mut AppState| s.onboarding_enable_accessibility());
            if !self.feel.reduced {
                b = b.press_scale(0.94).press_motion(press.enter, press.exit);
            }
            b
        };
        let login_switch = switch::control(
            "onb-launch-at-login",
            "Launch with your Mac",
            login,
            Site::Onboarding,
            self.feel,
            handler(move |s, _| s.settings_set_login_item(!login)),
        );
        let clip_switch = switch::control(
            "onb-clipboard-history",
            "Remember what you copy",
            clip,
            Site::Onboarding,
            self.feel,
            handler(move |s, _| s.set_setting(crate::settings::Setting::ClipboardHistory(!clip))),
        );
        let mut rows = el().key("onb-setup-rows").w_full().mt(t::SETUP_TOP);
        if ax && login && clip {
            let bloom = self.feel.motion.part("ONB-34", 0);
            let (d, e) = timing(&bloom, quickboard_theme_emil_out());
            let beats = seq("bloom", self.feel.motion, || {
                vec![
                    Beat::new(0.0).opacity(0.7).scale(0.5),
                    Beat::new(d).opacity(0.0).scale(1.9).easing(e),
                ]
            });
            rows = rows.child(centred(
                centre_box(t::BLOOM.0, t::BLOOM.1)
                    .key("onb-bloom")
                    .radius(radius::FULL)
                    .fill(color(literal::SUCCESS_INK.with_alpha(0.35)))
                    .blur(20.0)
                    .sequence(Sequence::new(beats)),
            ));
        }
        let list = col()
            .w_full()
            .gap(t::SETUP_GAP)
            .child(self.rise(
                self.setup_row(
                    "onb-row-paste",
                    Icon::Zap,
                    "Let quickboard paste for you",
                    "Needed to paste at your cursor",
                    ax,
                    ax_control,
                ),
                1,
            ))
            .child(self.rise(
                self.setup_row(
                    "onb-row-login",
                    Icon::Power,
                    "Launch with your Mac",
                    "Always a keystroke away",
                    login,
                    login_switch,
                ),
                2,
            ))
            .child(self.rise(
                self.setup_row(
                    "onb-row-clipboard",
                    Icon::Clipboard,
                    "Remember what you copy",
                    "Clipboard history, passwords skipped",
                    clip,
                    clip_switch,
                ),
                3,
            ));
        rows = rows.child(list);
        vec![
            self.kinetic(
                "onb-setup-title",
                "A couple of quick switches",
                tx_::HEADLINE,
                0.12,
            ),
            self.rise(
                self.para(
                    "onb-setup-sub",
                    "So quickboard can do its thing.",
                    tx_::SUBTITLE,
                    None,
                )
                .mt(6.0),
                0,
            ),
            rows,
            self.rise(
                self.primary(
                    "onb-continue",
                    "Continue",
                    handler(|s, tx| s.onboarding_go(1, tx)),
                ),
                4,
            ),
        ]
    }

    fn setup_row(
        &self,
        key: &str,
        glyph: Icon,
        label: &str,
        sub: &str,
        on: bool,
        control: El,
    ) -> El {
        let m = self.feel.motion;
        let settle = m.part("ONB-30", 0);
        let hovered = self.s.onboarding.hover.as_deref() == Some(key);
        let (is, istroke) = t::SETUP_ICON;
        let mut chip = row()
            .key(format!("chip-{on}"))
            .size(t::SETUP_CHIP, t::SETUP_CHIP)
            .radius(t::CARD_TILE_RADIUS)
            .fill(color(if on { p::CHIP_ON } else { p::CHIP_OFF }))
            .justify_center()
            .items_center()
            .child(icon(
                glyph,
                is,
                istroke,
                if on {
                    p::CHIP_ON_INK
                } else {
                    literal::PANEL_INK
                },
            ))
            .transition(Transition::none());
        if on {
            let pulse = m.part("ONB-31", 0);
            let (d, e) = timing(&pulse, quickboard_theme_emil_out());
            let beats = seq("chip-pulse", m, || {
                vec![
                    Beat::new(0.0),
                    Beat::new(d * 0.4).scale(1.28).easing(e),
                    Beat::new(d).easing(e),
                ]
            });
            chip = chip.sequence(Sequence::new(beats));
        }
        let key_owned = key.to_owned();
        let r = row()
            .key(key.to_owned())
            .w_full()
            .gap(t::SETUP_ROW_GAP)
            .items_center()
            .px(t::SETUP_PAD_X)
            .py(t::SETUP_PAD_Y)
            .radius(t::SETUP_RADIUS)
            .fill(color(t::SETUP_FILL))
            .offset(
                if hovered && !self.feel.reduced {
                    2.0
                } else {
                    0.0
                },
                0.0,
            )
            .offset_motion(settle.enter)
            .motion(settle.enter_spring())
            .child(chip)
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .child(
                        text(label.to_owned())
                            .font(font(tx_::SETUP_LABEL))
                            .color(color(literal::PANEL_INK))
                            .truncate(),
                    )
                    .child(
                        text(sub.to_owned())
                            .font(font(tx_::SETUP_SUB))
                            .color(color(p::QUIET))
                            .truncate(),
                    ),
            )
            .child(control)
            .on_hover_change(move |s: &mut AppState, on: bool, _tx: &mut Tx| {
                if on {
                    s.onboarding.hover = Some(key_owned.clone());
                } else if s.onboarding.hover.as_deref() == Some(key_owned.as_str()) {
                    s.onboarding.hover = None;
                }
            });
        with_shadow(r, if on { t::SETUP_ON } else { t::SETUP_OFF })
    }

    // --- 5. Finish (ONB-35 to ONB-41) ----------------------------------------------------------

    fn finish(&self) -> Vec<El> {
        let m = self.feel.motion;
        let pop = m.part("ONB-35", 0);
        let ring_part = m.part("ONB-35", 1);
        let wobble = m.part("ONB-36", 0);
        let (rd, re) = timing(&ring_part, quickboard_theme_emil_out());
        let ring = seq("hero-ring", m, || {
            vec![
                Beat::new(0.0).opacity(0.7).scale(0.6),
                Beat::new(rd).opacity(0.0).scale(1.6).easing(re),
            ]
        });
        let (wd, _) = timing(&wobble, Easing::EASE_IN_OUT);
        let wob = seq("hero-wobble", m, || {
            vec![
                Beat::new(0.0),
                Beat::new(wd / 3.0)
                    .rotate(deg(-4.0))
                    .easing(Easing::EASE_IN_OUT),
                Beat::new(2.0 * wd / 3.0)
                    .rotate(deg(4.0))
                    .easing(Easing::EASE_IN_OUT),
                Beat::new(wd).easing(Easing::EASE_IN_OUT),
            ]
        });
        let (hc, hstroke) = t::HERO_CHECK;
        let hero = with_shadow(
            row()
                .size(t::HERO, t::HERO)
                .radius(radius::FULL)
                .fill(color(literal::PANEL_INK))
                .justify_center()
                .items_center()
                .child(icon(
                    Icon::Check,
                    hc,
                    hstroke,
                    quickboard_theme::color::ELEV,
                )),
            t::HERO_SHADOW,
        )
        .sequence(
            Sequence::new(wob)
                .repeating()
                .delay(f64::from(self.wait) + f64::from(wobble.delay)),
        );
        let out = t::HERO_RING_OUT;
        let hero_wrap = el()
            .key("onb-hero")
            .role("img")
            .label("Done")
            .child(
                el().pin(Some(-out), Some(-out), Some(-out), Some(-out))
                    .radius(radius::FULL)
                    .border(2.0, color(literal::PANEL_INK.with_alpha(0.15)))
                    .inert()
                    .sequence(
                        Sequence::new(ring)
                            .delay(f64::from(self.wait) + f64::from(ring_part.delay)),
                    ),
            )
            .child(hero)
            .transition(
                Transition::scale(0.5)
                    .allow_small_scale()
                    .combined(Transition::opacity()),
            )
            .transition_motion(pop.enter, pop.exit)
            .enter_delay(self.wait);
        vec![
            hero_wrap,
            self.kinetic("onb-finish-title", "You're all set", tx_::FINISH, 0.12)
                .mt(t::FINISH_HEADLINE_TOP),
            self.rise(
                self.para(
                    "onb-finish-sub",
                    &format!(
                        "Save anything, then summon it anywhere with {}.",
                        self.s.launch.identity.summon_label()
                    ),
                    tx_::TAGLINE.leading(quickboard_theme::typography::LINE_HEIGHT_RELAXED),
                    Some(t::TAGLINE_MAX_W),
                )
                .mt(6.0),
                0,
            ),
            self.rise(self.looping_card().mt(t::LOOP_TOP), 1),
            self.rise(
                self.primary(
                    "onb-open",
                    "Open quickboard",
                    handler(|s, tx| s.onboarding_open(tx)),
                ),
                2,
            ),
        ]
    }

    /// The self-typing card (ONB-38 to ONB-40).
    fn looping_card(&self) -> El {
        let m = self.feel.motion;
        let o = &self.s.onboarding;
        let c = &o.card;
        let items = o.loop_items();
        let (n, v) = &items[c.index % items.len()];
        let name: String = n.chars().take(c.name_len).collect();
        let value: String = v.chars().take(c.value_len).collect();
        let blur = m.part("ONB-40", 0);
        let mut card = el()
            .key("onb-loop-card")
            .child(self.card(&name, &value))
            .opacity(if c.clearing { 0.7 } else { 1.0 })
            .opacity_motion(blur.enter)
            .blur(if c.clearing { 12.0 } else { 0.0 })
            .blur_motion(blur.enter);
        if c.stamped {
            // ONB-39: the badge slams in (scale 1.7 → 1, opacity, rotate −16° → −8° on 520/12,
            // baked: Rune's transitions stop at 1.1) with a ring (scale .8 → 2.2, opacity .9 → 0,
            // 0.6 s); it leaves shrinking to .6.
            let slam = m.part("ONB-39", 0);
            let ring_part = m.part("ONB-39", 1);
            let slam_beats = seq("loop-slam", m, || {
                let (d, e) = baked(&slam);
                vec![
                    Beat::new(0.0).opacity(0.0).scale(1.7).rotate(deg(-16.0)),
                    Beat::new(d)
                        .opacity(1.0)
                        .scale(1.0)
                        .rotate(deg(-8.0))
                        .easing(e),
                ]
            });
            let ring = seq("loop-ring", m, || {
                let (d, e) = timing(&ring_part, quickboard_theme_emil_out());
                vec![
                    Beat::new(0.0).opacity(0.9).scale(0.8),
                    Beat::new(d).opacity(0.0).scale(2.2).easing(e),
                ]
            });
            let (lc, lstroke) = t::LOOP_CHECK;
            let badge = with_shadow(
                row()
                    .size(t::LOOP_BADGE, t::LOOP_BADGE)
                    .radius(radius::FULL)
                    .fill(color(literal::SUCCESS_INK))
                    .justify_center()
                    .items_center()
                    .child(icon(
                        Icon::Check,
                        lc,
                        lstroke,
                        quickboard_theme::color::ELEV,
                    )),
                t::LOOP_BADGE_SHADOW,
            )
            .sequence(Sequence::new(slam_beats));
            card = card.child(
                el().key(format!("onb-loop-stamp-{}", c.index))
                    .absolute(
                        t::CARD_W - t::LOOP_BADGE + t::LOOP_BADGE_OUT,
                        -t::LOOP_BADGE_OUT,
                    )
                    .size(t::LOOP_BADGE, t::LOOP_BADGE)
                    .child(
                        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .radius(radius::FULL)
                            .border(2.0, color(literal::SUCCESS_INK))
                            .inert()
                            .sequence(Sequence::new(ring)),
                    )
                    .child(badge)
                    .transition(Transition::asymmetric(
                        Transition::identity(),
                        Transition::scale(0.6)
                            .allow_small_scale()
                            .combined(Transition::opacity()),
                    ))
                    .transition_motion(Anim::INSTANT, slam.exit),
            );
        }
        card
    }
}

/// An element of `w` × `h` centred over its parent, out of flow.
fn centre_box(w: f32, h: f32) -> El {
    el().size(w, h)
}

/// Centre `e` over its parent, out of flow, ignoring the pointer.
fn centred(e: El) -> El {
    row()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .justify_center()
        .items_center()
        .inert()
        .child(e)
}

/// The sheen's radius (`radial-gradient(170px circle …)`).
const SHEEN_R: f32 = 170.0;

/// The card your words become (ONB-16): a 280 pt card with a note or link tile.
pub fn onboard_card(name: &str, value: &str) -> El {
    onboard_card_with(name, value, None)
}

/// [`onboard_card`] with a layer under its content (the sheen).
fn onboard_card_with(name: &str, value: &str, under: Option<El>) -> El {
    let lower = value.to_ascii_lowercase();
    let is_url =
        lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("www.");
    let (is, istroke) = t::CARD_ICON;
    let mut card = row()
        .key("onboard-card")
        .w(t::CARD_W)
        .padding(t::CARD_PAD)
        .gap(t::CARD_GAP)
        .items_center()
        .radius(t::CARD_RADIUS)
        .fill(color(quickboard_theme::color::ELEV))
        .border(1.0, color(t::CARD_BORDER))
        .border_layout();
    if let Some(under) = under {
        card = card.child(under);
    }
    let card = card
        .child(
            row()
                .size(t::CARD_TILE, t::CARD_TILE)
                .radius(t::CARD_TILE_RADIUS)
                .fill(color(p::CARD_TILE))
                .justify_center()
                .items_center()
                .child(icon(
                    if is_url {
                        Icon::Link2
                    } else {
                        Icon::StickyNote
                    },
                    is,
                    istroke,
                    p::VIOLET,
                )),
        )
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(
                    text(if name.is_empty() { "Untitled" } else { name }.to_owned())
                        .font(font(tx_::CARD_NAME))
                        .color(color(literal::PANEL_INK))
                        .truncate(),
                )
                .child(
                    text(if value.is_empty() { "\u{2026}" } else { value }.to_owned())
                        .font(font(tx_::CARD_VALUE))
                        .color(color(p::QUIET))
                        .truncate(),
                ),
        );
    with_shadow(card, t::CARD_SHADOW)
}

/// The app's strong ease-out (`OUT` = cubic-bezier(0.23, 1, 0.32, 1)).
fn quickboard_theme_emil_out() -> Easing {
    let quickboard_theme::motion::Easing::CubicBezier(a, b, c, d) =
        quickboard_theme::motion::easing::EMIL_OUT
    else {
        return Easing::EASE_OUT;
    };
    Easing::cubic(a as f32, b as f32, c as f32, d as f32)
}

/// A spring as Rune's, for tests.
pub fn settle_spring(motion: Motion) -> Spring {
    motion.part("ONB-08", 0).enter_spring()
}
