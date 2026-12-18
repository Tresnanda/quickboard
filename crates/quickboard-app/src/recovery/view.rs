//! The recovery screen's view: onboarding's backdrop and logo, the code field, the message line
//! and Unlock (M1d's `RecoveryScreen.tsx`).
//!
//! Keys: `recovery`, `recovery-code`, `recovery-message`, `recovery-unlock`, `recovery-quit`.

use quickboard_core::RecoveryError;
use quickboard_theme::color::{self as c, literal};
use quickboard_theme::onboarding::{self as t, palette as p, recovery as r, text as tx_};
use quickboard_theme::{radius, shadow, Icon};
use rune::{col, el, row, text, text_input, Beat, Cx, Easing, El, Sequence, Transition, Tx};

use super::{copy, Phase};
use crate::onboarding::view::{backdrop, corner_button, glow, logo, Feel};
use crate::settings::kit::handler;
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};

/// The code field's key.
pub const FIELD_KEY: &str = "recovery-code";

/// The whole window while core waits for the recovery key.
pub fn recovery_screen(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let feel = Feel::of(s, cx);
    let ui = &s.recovery;
    let enter = feel.motion.part("ONB-01", 0);
    let column = col()
        .key("recovery-column")
        .w_full()
        .max_w(r::COLUMN_MAX_W)
        .px(t::COLUMN_PAD_X)
        .items_center()
        .child(
            el().key("recovery-logo")
                .size(t::RECOVERY_LOGO, t::RECOVERY_LOGO)
                .child(glow(t::RECOVERY_LOGO_GLOW, 0.9).absolute(
                    (t::RECOVERY_LOGO - t::RECOVERY_LOGO_GLOW) / 2.0,
                    (t::RECOVERY_LOGO - t::RECOVERY_LOGO_GLOW) / 2.0,
                ))
                .child(logo(t::RECOVERY_LOGO, t::RECOVERY_LOGO_RADIUS)),
        )
        .child(
            text("Unlock your data")
                .key("recovery-title")
                .role("heading")
                .mt(r::HEADING_TOP)
                .font(font(tx_::RECOVERY_HEADING))
                .color(color(literal::PANEL_INK)),
        )
        .child(
            text(
                "This Mac's keychain no longer has Quickboard's key, so your items can't be \
                 opened yet. They're safe and unchanged. Enter the recovery key you saved to \
                 unlock them.",
            )
            .mt(r::COPY_TOP)
            .max_w(r::COPY_MAX_W)
            .font(font(tx_::COPY))
            .color(color(literal::ONBOARDING_INK))
            .wrap()
            .align(rune::Align::Center),
        )
        .child(field(s, feel))
        .child(message(s, feel))
        .child(unlock(s, feel))
        .child(
            text(
                "No recovery key? Quit and restore Quickboard's keychain entry from a backup, \
                 then reopen the app. Your data stays as it is until then.",
            )
            .mt(r::FOOT_TOP)
            .max_w(r::FOOT_MAX_W)
            .font(font(tx_::FOOT))
            .color(color(p::QUIET))
            .wrap()
            .align(rune::Align::Center),
        )
        .transition(
            Transition::offset(0.0, 14.0)
                .combined(Transition::opacity())
                .combined(Transition::blur(6.0)),
        )
        .transition_motion(enter.enter, enter.exit);
    let _ = ui;
    let mut root = el()
        .key("recovery")
        .role("main")
        .label("Unlock your data")
        .w_full()
        .h_full()
        .clip_rounded(0.0);
    root = root.children(backdrop(feel, false));
    root.child(
        col()
            .key("recovery-layout")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .items_center()
            .justify_center()
            .child(column),
    )
    .child(
        el().key("recovery-drag")
            .pin(Some(0.0), Some(0.0), Some(0.0), None)
            .h(40.0)
            .window_drag(),
    )
    .child(
        corner_button(
            "recovery-quit",
            "Quit",
            feel,
            handler(|_, tx: &mut Tx| tx.quit()),
        )
        .pin(None, Some(t::CORNER), Some(t::CORNER), None),
    )
}

/// The code field, shaking on a wrong code.
fn field(s: &AppState, feel: Feel) -> El {
    let ui = &s.recovery;
    let focused = ui.code.focused;
    let input = text_input(&ui.code, font(tx_::CODE).mono())
        .key(FIELD_KEY)
        .label("Recovery key")
        .single_line()
        .w_full()
        .h(r::FIELD_H)
        .align(rune::Align::Center)
        .align_y(rune::Align::Center)
        .color(color(literal::PANEL_INK))
        .caret_color(color(literal::PANEL_INK))
        .placeholder(
            "XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX",
            color(p::CODE_PLACEHOLDER),
        )
        .spellcheck(false)
        .autocorrect(false)
        .invalid(ui.error.is_some() || ui.typo().is_some())
        .read_only(ui.phase != Phase::Idle)
        .on_edit(|s: &mut AppState| &mut s.recovery.code)
        .on_input_change(|s: &mut AppState, _tx: &mut Tx| s.recovery_typed())
        .on_submit(|s: &mut AppState, _tx: &mut Tx| s.recovery_unlock());
    let mut boxed = row()
        .key("recovery-field")
        .w_full()
        .h(r::FIELD_H)
        .px(t::INPUT_PAD_X)
        .items_center()
        .radius(r::FIELD_RADIUS)
        .fill(color(r::FIELD_FILL))
        .border(
            1.0,
            color(if focused {
                c::INPUT_FOCUS_BORDER
            } else {
                t::INPUT_BORDER
            }),
        )
        .border_layout()
        .opacity(if ui.phase == Phase::Idle { 1.0 } else { 0.6 })
        .child(input);
    boxed = with_shadow(boxed, t::FIELD_SHADOW);
    if focused {
        boxed = with_shadow(boxed, shadow::INPUT_FOCUS_RING);
    }
    let mut wrap = el()
        .key(format!("recovery-shake-{}", ui.shake))
        .w_full()
        .mt(r::FIELD_TOP)
        .child(boxed);
    if ui.shake > 0 && !feel.reduced {
        static SHAKE: std::sync::OnceLock<&'static [Beat]> = std::sync::OnceLock::new();
        let beats = SHAKE.get_or_init(|| {
            let n = r::SHAKE.len() - 1;
            let beats: Vec<Beat> = r::SHAKE
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    Beat::new(r::SHAKE_SECONDS * i as f64 / n as f64)
                        .translate(*x, 0.0)
                        .easing(Easing::EASE_IN_OUT)
                })
                .collect();
            Box::leak(beats.into_boxed_slice())
        });
        wrap = wrap.sequence(Sequence::new(beats));
    }
    wrap.transition(Transition::none())
}

/// The line under the field: the error, "Unlocked…", the instant typo hint, or the format hint.
fn message(s: &AppState, feel: Feel) -> El {
    let ui = &s.recovery;
    let swap = feel.motion.part("SET-06", 0);
    let (key, words, ink) = if let Some(e) = &ui.error {
        ("err", e.clone(), literal::DANGER)
    } else if ui.phase == Phase::Done {
        ("ok", copy::UNLOCKED.to_owned(), literal::SUCCESS_INK)
    } else if let Some(typo) = ui.typo() {
        ("typo", typo, literal::DANGER)
    } else {
        ("hint", copy::HINT.to_owned(), p::QUIET)
    };
    let line = text(words.clone())
        .key(format!("recovery-message-{key}"))
        .role(if key == "hint" { "note" } else { "status" })
        .label(words)
        .font(font(tx_::MESSAGE))
        .color(color(ink))
        .wrap()
        .align(rune::Align::Center)
        .transition(Transition::asymmetric(
            Transition::offset(0.0, -4.0).combined(Transition::opacity()),
            Transition::opacity(),
        ))
        .transition_motion(swap.enter, swap.exit)
        .enter_delay(swap.exit_duration());
    col()
        .key("recovery-message")
        .live_region(rune::LiveRegion::Polite)
        .w_full()
        .mt(r::MESSAGE_TOP)
        .min_h(r::MESSAGE_MIN_H)
        .items_center()
        .child(line)
}

/// Unlock: enabled once the code is complete and passes the typo check.
fn unlock(s: &AppState, feel: Feel) -> El {
    let ui = &s.recovery;
    let ready = ui.complete() && ui.typo().is_none() && ui.phase == Phase::Idle;
    let white = c::ELEV;
    let (lead, words) = match ui.phase {
        Phase::Working => {
            const TURN: &[Beat] = &[
                Beat::new(0.0).rotate(0.0),
                Beat::new(1.0)
                    .rotate(std::f32::consts::TAU)
                    .easing(Easing::LINEAR),
            ];
            (
                icon(Icon::RefreshCw, 15.0, 2.0, white).sequence(Sequence::new(TURN).repeating()),
                "Checking…",
            )
        }
        Phase::Done => (icon(Icon::Check, 16.0, 2.6, white), "Unlocked"),
        Phase::Idle => (icon(Icon::KeyRound, 16.0, 2.4, white), "Unlock"),
    };
    let hovered = s.onboarding.hover.as_deref() == Some("recovery-unlock");
    let settle = feel.motion.part("ONB-12", 0);
    let mut b = row()
        .key("recovery-unlock")
        .role("button")
        .label(words)
        .disabled(!ready)
        .mt(r::BUTTON_TOP)
        .h(r::BUTTON_H)
        .min_w(r::BUTTON_MIN_W)
        .px(t::PRIMARY_PAD_X)
        .gap(t::PRIMARY_GAP)
        .justify_center()
        .items_center()
        .radius(radius::FULL)
        .fill(color(literal::PANEL_INK))
        .opacity(if ready || ui.phase != Phase::Idle {
            1.0
        } else {
            0.4
        })
        .keyboard_focus_only()
        .child(lead)
        .child(text(words).font(font(tx_::PRIMARY)).color(color(white)))
        .offset(0.0, if hovered && ready { -2.0 } else { 0.0 })
        .offset_motion(settle.enter)
        .on_hover_change(|s: &mut AppState, on: bool, _tx: &mut Tx| {
            s.onboarding.hover = on.then(|| "recovery-unlock".to_owned());
        });
    b = with_shadow(b, t::PRIMARY_SHADOW);
    if ready {
        if !feel.reduced {
            b = b.press_scale(0.96).press_motion(settle.enter, settle.exit);
        }
        b = b.on_press(|s: &mut AppState| s.recovery_unlock());
    }
    b
}

/// The typo message core gives, for tests.
pub fn typo_message() -> String {
    RecoveryError::Typo.to_string()
}
