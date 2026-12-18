//! The ink notice (the Tray's, TRY-12 to TRY-14): a dark pill pinned along the bottom of its
//! container with a message and an optional Undo, that leaves on its own timer.
//!
//! Keys: `tray-notice` (the pill), `tray-notice-undo`, `tray-notice-life-<id>` (its timed wrapper).

use quickboard_theme::color as c;
use quickboard_theme::tray::{self as t, text as tt};
use rune::{el, row, text, El, Transition, Tx};

use super::Handler;
use crate::motion::Motion;
use crate::state::AppState;
use crate::style::{color, font, shadow};

/// The Undo button's label.
pub const UNDO: &str = "Undo";

/// The ink notice at the bottom of its container (TRY-12): its text and an optional Undo, which
/// runs `undo`. A replacement swaps its text in place (TRY-13), so the element keeps one key.
///
/// It carries its own timed exit (TRY-13): a sequence on a wrapper keyed per notice holds it for
/// 3.2 s and then plays TRY-12's exit, because the poll that clears it is no input in this
/// window and would only snap it away. The poll removes it once that exit has played.
pub fn notice(id: u64, message: &str, undo: Option<Handler>, motion: Motion) -> El {
    let m = motion.part("TRY-12", 0);
    let life = el()
        .key(format!("tray-notice-life-{id}"))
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
        .label(message.to_owned())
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
            text(message.to_owned())
                .font(font(tt::NOTICE))
                .color(color(c::ELEV))
                .shrink(),
        );
    if let Some(undo) = undo {
        let a = motion.part("TRY-14", 0);
        r = r.child(
            row()
                .key("tray-notice-undo")
                .role("button")
                .label(UNDO)
                .px(t::NOTICE_ACTION_PAD_X)
                .py(t::NOTICE_ACTION_PAD_Y)
                .radius(t::BUTTON_RADIUS)
                .fill(color(t::NOTICE_ACTION_FILL))
                .hover_fill(color(t::NOTICE_ACTION_HOVER))
                .hover_motion(a.enter, a.exit)
                .child(
                    text(UNDO)
                        .font(font(tt::NOTICE_ACTION))
                        .color(color(c::ELEV)),
                )
                .on_press(move |s: &mut AppState, tx: &mut Tx| undo(s, tx)),
        );
    }
    life.child(shadow(r, t::NOTICE))
}

/// How long a notice's timed exit takes to play out.
pub fn notice_exit_seconds(motion: Motion) -> f32 {
    crate::motion::bake(motion.part("TRY-12", 0).exit).0
}

fn notice_exit_sequence(motion: Motion) -> rune::Sequence {
    use rune::Beat;
    use std::sync::OnceLock;
    static BEATS: [OnceLock<&'static [Beat]>; 2] = [OnceLock::new(), OnceLock::new()];
    let beats = BEATS[motion.set as usize].get_or_init(|| {
        let (d, easing) = crate::motion::bake(motion.part("TRY-12", 0).exit);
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
