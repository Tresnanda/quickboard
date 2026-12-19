//! The Tray nudge in the main window (TRY-71 to TRY-74, `TrayNudge.tsx`): "N things waiting in
//! your tray", with Review (show the Tray), Add to board (the commit sheet on everything
//! staged) and a dismiss that lasts until more arrive. The board places it with [`nudge`] in
//! its top notices, under the Accessibility and update banners (`board::notices`).
//!
//! Keys: `tray-nudge`, `nudge-count`, `nudge-review`, `nudge-add`, `nudge-dismiss`.

use quickboard_theme::color::{self as c, overlay};
use quickboard_theme::tray::{icon as ic, nudge as t, text as tt};
use quickboard_theme::Icon;
use rune::{row, text, Anim, El, Transition, Tx};

use super::committable;
use crate::motion::Motion;
use crate::state::AppState;
use crate::style::{color, font, icon, shadow};

/// Whether the nudge was dismissed, and the count it was dismissed at.
#[derive(Default)]
pub struct NudgeState {
    pub dismissed: bool,
    prev: usize,
}

impl AppState {
    /// How many staged entries "Add to board" would commit.
    pub fn tray_waiting(&self) -> usize {
        self.board.tray.iter().filter(|e| committable(e)).count()
    }

    /// More arrived: show the nudge again (TRY-74).
    pub(super) fn tray_nudge_changed(&mut self) {
        let n = self.tray_waiting();
        if n > self.tray_ui.nudge.prev {
            self.tray_ui.nudge.dismissed = false;
        }
        self.tray_ui.nudge.prev = n;
    }

    pub fn tray_nudge_shows(&self) -> bool {
        self.tray_waiting() > 0 && !self.tray_ui.nudge.dismissed
    }
}

/// The pill, when it shows. `band_w` is the width of the board's notice band: Review hides when
/// the pill wouldn't fit on one line with it (the TS hid it in narrow windows), and the words wrap
/// rather than cut off.
pub fn nudge(s: &AppState, motion: Motion, band_w: f32) -> Option<El> {
    if !s.tray_nudge_shows() {
        return None;
    }
    let n = s.tray_waiting();
    let m = motion.part("TRY-71", 0);
    let pop = motion.part("TRY-72", 0);
    let press = motion.part("TRY-73", 0);
    let reduced = motion.reduce;
    let pressable = |e: El, scale: f32| {
        if reduced {
            e
        } else {
            e.press_scale(scale).press_motion(press.enter, press.exit)
        }
    };
    let (ls, lstroke) = ic::NUDGE;
    let (as_, astroke) = ic::NUDGE_ADD;
    let words = if n == 1 { "thing" } else { "things" };
    let mut pill = row()
        .key("tray-nudge")
        .role("status")
        .label(format!("{n} {words} waiting in your tray"))
        .max_w_full()
        .gap(t::GAP)
        .items_center()
        .pl(t::PAD_LEFT)
        .pr(t::PAD_RIGHT)
        .py(t::PAD_Y)
        .radius(t::RADIUS)
        .fill(color(t::FILL))
        .border(1.0, color(t::BORDER))
        .backdrop_blur(t::BLUR)
        .transition(Transition::asymmetric(
            Transition::offset(0.0, -16.0)
                .combined(Transition::scale(0.96))
                .combined(Transition::opacity()),
            Transition::offset(0.0, -12.0)
                .combined(Transition::scale(0.97))
                .combined(Transition::opacity()),
        ))
        .transition_motion(m.enter, m.exit)
        .child(
            row()
                .gap(t::TEXT_GAP)
                .items_center()
                .pr(4.0)
                .shrink()
                .child(icon(Icon::Layers, ls, lstroke, c::MUTED))
                .child(
                    text(n.to_string())
                        .key(format!("nudge-count-{n}"))
                        .font(font(tt::NUDGE))
                        .font_features([(*b"tnum", 1)])
                        .color(color(c::INK))
                        .transition(
                            Transition::scale(0.6)
                                .allow_small_scale()
                                .combined(Transition::opacity()),
                        )
                        .transition_motion(pop.enter, Anim::INSTANT),
                )
                .child(
                    text(crate::board::notices::balance(
                        &format!("{words} waiting in your tray"),
                        band_w,
                        if band_w >= t::REVIEW_MIN_BAND {
                            t::CHROME_W + t::REVIEW_W
                        } else {
                            t::CHROME_W
                        },
                    ))
                    .font(font(tt::NUDGE))
                    .color(color(c::INK))
                    .wrap()
                    .shrink(),
                ),
        );
    if band_w >= t::REVIEW_MIN_BAND {
        pill = pill.child(
            row()
                .key("nudge-review")
                .role("button")
                .label("Review")
                .px(10.0)
                .py(t::BUTTON_PAD_Y)
                .radius(9.0)
                .hover_fill(color(overlay::CHIP))
                .child(
                    text("Review")
                        .font(font(tt::NUDGE_REVIEW))
                        .color(color(c::MUTED)),
                )
                .on_press(|s: &mut AppState, tx: &mut Tx| {
                    if !s.tray_open {
                        s.show_tray(tx.activation_token().map(str::to_owned));
                    }
                }),
        );
    }
    pill = pill
        .child(pressable(
            row()
                .key("nudge-add")
                .role("button")
                .label("Add to board")
                .gap(6.0)
                .items_center()
                .px(t::ADD_PAD_X)
                .py(t::BUTTON_PAD_Y)
                .radius(t::ADD_RADIUS)
                .fill(color(c::INK))
                .child(icon(Icon::Check, as_, astroke, c::ELEV))
                .child(
                    text("Add to board")
                        .font(font(tt::NUDGE_ADD))
                        .color(color(c::ELEV)),
                )
                .on_press(|s: &mut AppState, tx: &mut Tx| {
                    s.open_commit(Vec::new(), String::new(), tx)
                }),
            0.96,
        ))
        .child(pressable(
            row()
                .key("nudge-dismiss")
                .role("button")
                .label("Dismiss")
                .size(t::DISMISS, t::DISMISS)
                .radius(quickboard_theme::radius::FULL)
                .justify_center()
                .items_center()
                .hover_group()
                .hover_fill(color(overlay::HOVER_STRONG))
                .child(icon(Icon::X, ls, lstroke, c::FAINT).group_color(color(c::INK)))
                .on_press(|s: &mut AppState| s.tray_ui.nudge.dismissed = true),
            0.9,
        ));
    Some(shadow(pill, t::SHADOW))
}
