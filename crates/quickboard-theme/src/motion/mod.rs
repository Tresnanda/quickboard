//! Motion: every spring, tween, stagger and timer of the v0.2.5 app, in a
//! framework-neutral form.
//!
//! - [`exact`] holds each distinct curve the app uses, named after its source
//!   constant where it has one (`SEL`, `POP`, `SETTLE`, `GRAB`, `RECOIL`, …).
//! - [`sites`] maps every catalog id (`reference/m0/motion-catalog.md`) to
//!   the exact presets of its parts, with today's reduced-motion behaviour,
//!   so the Rune build can match v0.2.5 one site at a time.
//! - [`canonical`] is the proposed smaller set (one modal spring, one toggle,
//!   …) with the reduced-motion rule each would follow. Every site part names
//!   its canonical preset, so adopting the set is a lookup, not a rewrite.
//!   It awaits the owner's approval; until then use the exact values.
//! - [`timers`] holds the timeouts that sequence UI (toast dismiss, copy revert…).
//!
//! Durations are seconds. Springs carry framer-motion's physics and convert
//! to Rune's `Spring::new(duration, bounce)` with [`SpringSpec::rune`].

pub mod canonical;
pub mod easing;
pub mod exact;
pub mod sites;
pub mod spring;
pub mod timers;

pub use easing::Easing;
pub use sites::{site_by_id, Part, Site};
pub use spring::{framer_duration_spring, RuneSpring, Spring};

/// How a spring is specified.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpringSpec {
    /// framer-motion `{ stiffness, damping, mass }`.
    Physics(Spring),
    /// framer-motion duration-based `{ type: "spring", duration, bounce }`,
    /// resolved through framer's `findSpring` (not Motion's `visualDuration`).
    FramerDuration { duration: f64, bounce: f64 },
    /// Rune-native `Spring::new(duration, bounce)` (the canonical set).
    Rune(RuneSpring),
}

impl SpringSpec {
    /// The physics this spec resolves to.
    pub fn physics(self) -> Spring {
        match self {
            SpringSpec::Physics(s) => s,
            SpringSpec::FramerDuration { duration, bounce } => {
                framer_duration_spring(duration, bounce)
            }
            SpringSpec::Rune(r) => r.physics(),
        }
    }

    /// The equivalent Rune `Spring::new(duration, bounce)`.
    pub fn rune(self) -> RuneSpring {
        match self {
            SpringSpec::Rune(r) => r,
            other => other.physics().to_rune(),
        }
    }
}

/// A time-based curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    pub duration: f64,
    pub easing: Easing,
}

/// How a keyframe animation repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Once,
    /// Restarts from the first keyframe forever.
    Loop,
    /// Plays forward then backward forever (`repeatType: "mirror"`).
    Mirror,
}

/// A keyframe animation: the easing applies to every segment. `times` are
/// normalised offsets per keyframe; `None` spaces keyframes evenly. The
/// keyframe values themselves are part of the site (see `Part::what`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframes {
    pub duration: f64,
    pub easing: Easing,
    pub times: Option<&'static [f64]>,
    pub repeat: Repeat,
}

/// What drives a change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Spring(SpringSpec),
    Tween(Tween),
    Keyframes(Keyframes),
    /// The new state shows in the next frame.
    Instant,
    /// Nothing animates: static styling, geometry or chrome.
    Static,
    /// The OS animates it (AppKit drag images, native dialogs).
    Native,
    /// No motion of its own: behaviour, sounds or timers (see [`timers`]).
    Behaviour,
}

/// A named curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    pub name: &'static str,
    pub curve: Curve,
    /// Where the value comes from in the v0.2.5 code.
    pub source: &'static str,
}

impl Preset {
    /// The Rune spring for a spring preset.
    pub fn rune_spring(&self) -> Option<RuneSpring> {
        match self.curve {
            Curve::Spring(s) => Some(s.rune()),
            _ => None,
        }
    }
}

/// What reduced motion does to one animated part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reduced {
    /// Plays exactly as with full motion.
    Full,
    /// Position, scale, rotation, size and layout jump to the end; opacity,
    /// colour, filter and shadow keep their curve (framer `MotionConfig`).
    SnapTransforms,
    /// Everything jumps to the end (CSS durations forced to 0.01 ms).
    Instant,
    /// Replaced by an opacity-only tween.
    Fade(Tween),
    /// Not run or not rendered at all.
    Skip,
    /// A loop holds its rest pose.
    Hold,
    NotApplicable,
}

/// Today's reduced-motion behaviour, which differs by signal: macOS "Reduce
/// motion" (`os`) versus the app's Settings → "Reduce motion" (`app`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReducedToday {
    pub os: Reduced,
    pub app: Reduced,
}

/// An index-based delay: item `i` starts at `start + each · min(i, cap)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stagger {
    pub start: f64,
    pub each: f64,
    pub cap: Option<u32>,
}

impl Stagger {
    pub const fn new(start: f64, each: f64) -> Stagger {
        Stagger {
            start,
            each,
            cap: None,
        }
    }

    pub const fn capped(self, cap: u32) -> Stagger {
        Stagger {
            cap: Some(cap),
            ..self
        }
    }

    /// The delay of item `i`, in seconds.
    pub fn delay(self, i: u32) -> f64 {
        let i = match self.cap {
            Some(cap) => i.min(cap),
            None => i,
        };
        self.start + self.each * f64::from(i)
    }
}
