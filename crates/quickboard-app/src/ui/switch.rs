//! The one toggle: a 44 × 24 track (ink on, `#dcdce1` off) with an 18 pt white knob that slides
//! 20 pt (UI-05, SHT-28). It is only the visual and its role; the row that holds it usually
//! takes the press:
//!
//! ```ignore
//! row().key("confidential").role("switch").checked(on)
//!     .on_press(|s: &mut AppState| s.toggle())
//!     .child(switch(on, fx))
//! ```

use quickboard_theme::board::{ink, switch as sw, SWITCH_KNOB};
use quickboard_theme::color as c;
use quickboard_theme::radius;
use rune::{el, El};

use super::Fx;
use crate::style::{color, shadow};

/// The switch's track and knob, `on` or off.
pub fn switch(on: bool, fx: Fx) -> El {
    let track_motion = fx.part("SHT-28", 0);
    let knob_motion = fx.part("SHT-28", 1);
    let track = if on { c::INK } else { ink::SWITCH_OFF };
    let knob = shadow(
        el().key("knob")
            .size(sw::KNOB, sw::KNOB)
            .radius(radius::FULL)
            .fill(color(c::ELEV))
            .pin(Some(sw::INSET), Some(sw::INSET), None, None)
            .offset(if on { sw::TRAVEL } else { 0.0 }, 0.0)
            .offset_motion(knob_motion.enter)
            .animated_changes(),
        SWITCH_KNOB,
    );
    el().key("track")
        .size(sw::W, sw::H)
        .radius(radius::FULL)
        .fill(color(track))
        .motion(track_motion.enter_spring())
        .animated_changes()
        .child(knob)
}
