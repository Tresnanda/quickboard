//! The one toggle: a 44 × 24 track with an 18 pt white knob that slides 20 pt. Its geometry is
//! the same everywhere; each screen keeps its reference's colours and catalog curves ([`Look`]).
//!
//! - [`switch`] is the visual alone, for a row that takes the press itself (the New item sheet's
//!   Confidential row, SHT-28):
//!
//! ```ignore
//! row().key("confidential").role("switch").checked(on)
//!     .on_press(|s: &mut AppState| s.toggle())
//!     .child(switch(on, fx))
//! ```
//!
//! - [`control`] is a switch that is its own control: keyed, labelled, pressable (Settings'
//!   rows, SET-03; onboarding's setup rows, ONB-33).

use quickboard_theme::board::{ink, switch as sw, SWITCH_KNOB};
use quickboard_theme::color::{self as c, literal};
use quickboard_theme::radius;
use quickboard_theme::shadow::Shadow;
use quickboard_theme::Rgba;
use rune::{el, Anim, El, Spring};

use super::{Fx, Handler};
use crate::style::{color, shadow};

/// A switch's colours, knob shadow and curves.
#[derive(Clone, Copy)]
pub struct Look {
    pub on: Rgba,
    pub off: Rgba,
    pub knob_shadow: Shadow,
    /// The knob's slide.
    pub knob: Anim,
    /// The track's colour change.
    pub track: Spring,
    /// Animate changes that arrive with no input in the window (the sheet's row is toggled from
    /// state the sheet owns, Settings' from core's refresh).
    pub animated_changes: bool,
}

impl Look {
    /// The New item sheet's (SHT-28): ink on, `#dcdce1` off, knob and track on the site's curves.
    pub fn sheet(fx: Fx) -> Look {
        Look {
            on: c::INK,
            off: ink::SWITCH_OFF,
            knob_shadow: SWITCH_KNOB,
            knob: fx.part("SHT-28", 1).enter,
            track: fx.part("SHT-28", 0).enter_spring(),
            animated_changes: true,
        }
    }
}

/// Where a [`control`] sits: its colours, knob curve and press depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    /// Settings' rows (SET-03): ink on.
    Settings,
    /// Onboarding's setup rows (ONB-33): green on.
    Onboarding,
}

impl Site {
    /// The look: `#d8d8de` off and a `shadow-sm` knob. The knob slides on the site's knob curve;
    /// the track colour fades on the canonical hover curve in both sets (v0.2.5's `.qb-press`
    /// snapped it, a bug not carried over).
    pub fn look(self, fx: Fx) -> Look {
        use quickboard_theme::settings::{switch as ssw, KNOB_SHADOW};
        let (on, knob) = match self {
            Site::Settings => (ssw::ON, fx.part("SET-03", 0)),
            Site::Onboarding => (literal::SUCCESS_INK, fx.part("ONB-33", 1)),
        };
        let fade = crate::motion::anim(quickboard_theme::motion::canonical::HOVER.enter);
        Look {
            on,
            off: ssw::OFF,
            knob_shadow: KNOB_SHADOW,
            knob: knob.enter,
            track: crate::motion::as_spring_of(fade),
            animated_changes: false,
        }
    }

    /// The press: catalog part and depth.
    fn press(self) -> (&'static str, usize, f32) {
        match self {
            Site::Settings => ("SET-03", 2, 0.96),
            Site::Onboarding => ("ONB-33", 2, 0.9),
        }
    }
}

/// The track and knob, `on` or off, keyed `key`.
pub fn track(key: &str, on: bool, look: Look) -> El {
    let mut knob = el()
        .key("knob")
        .size(sw::KNOB, sw::KNOB)
        .radius(radius::FULL)
        .fill(color(c::ELEV))
        .pin(Some(sw::INSET), Some(sw::INSET), None, None)
        .offset(if on { sw::TRAVEL } else { 0.0 }, 0.0)
        .offset_motion(look.knob);
    let mut track = el()
        .key(key.to_owned())
        .size(sw::W, sw::H)
        .radius(radius::FULL)
        .fill(color(if on { look.on } else { look.off }))
        .motion(look.track);
    if look.animated_changes {
        knob = knob.animated_changes();
        track = track.animated_changes();
    }
    track.child(shadow(knob, look.knob_shadow))
}

/// The switch's track and knob, `on` or off (the sheet's look; the row takes the press).
pub fn switch(on: bool, fx: Fx) -> El {
    track("track", on, Look::sheet(fx))
}

/// A switch that is its own control: role `switch`, checked when `on`, pressable at `site`'s
/// depth (none under reduced motion), `toggle` on press.
pub fn control(key: &str, label: &str, on: bool, site: Site, fx: Fx, toggle: Handler) -> El {
    let (press_site, part, scale) = site.press();
    let e = track(key, on, site.look(fx))
        .role("switch")
        .label(label.to_owned())
        .checked(on);
    fx.press_site(e, scale, press_site, part)
        .on_press(move |s: &mut crate::state::AppState, tx: &mut rune::Tx| toggle(s, tx))
}
