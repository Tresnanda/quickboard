//! The proposed canonical motion set: a small vocabulary replacing the
//! v0.2.5 spread (four modal springs, three toggles, a dozen press feels…).
//! Approved by the owner, then amended by the motion pass (2026-12-19:
//! [`STORY`], [`HERO`], [`LIFT`], and [`FOLLOW`] keeping each site's spring).
//! Every site part names its canonical preset.
//!
//! Springs are written the Rune way, `Spring::new(duration, bounce)`, and
//! picked from values the app already uses where one fits. Exits follow
//! Rune/Kit's rule (10–25 % shorter, no bounce).
//!
//! Reduced motion becomes one rule, in all three windows, for both the macOS
//! setting and the app's own toggle: travel, scale and blur change at once;
//! opacity and colour take [`REDUCED_FADE`]; loops hold their rest pose;
//! celebrations don't run. This fixes today's gaps (the Summon panel ignores
//! reduced motion, the Tray ignores the app toggle, toasts and confetti
//! ignore both).

use super::easing::{self, Easing};
use super::exact;
use super::{Curve, Keyframes, Reduced, Repeat, RuneSpring, SpringSpec, Stagger, Tween};

/// One canonical preset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canonical {
    pub name: &'static str,
    /// Entering, opening, pressing down, moving to a new target.
    pub enter: Curve,
    /// Leaving or closing, when it differs from `enter`.
    pub exit: Option<Curve>,
    /// The proposed reduced-motion behaviour.
    pub reduced: Reduced,
    /// The family keeps each site's exact curve (loops, bursts) and only
    /// unifies reduced motion.
    pub keeps_site_curve: bool,
    pub summary: &'static str,
}

const fn spring(duration: f64, bounce: f64) -> Curve {
    Curve::Spring(SpringSpec::Rune(RuneSpring::new(duration, bounce)))
}

const fn tween(duration: f64, easing: Easing) -> Curve {
    Curve::Tween(Tween { duration, easing })
}

/// Rune's `REDUCED_FADE`: 0.18 s ease-in-out on opacity and colour.
pub const REDUCED_FADE: Tween = Tween {
    duration: 0.18,
    easing: easing::EASE_IN_OUT,
};
const FADE_ONLY: Reduced = Reduced::Fade(REDUCED_FADE);

const fn canon(
    name: &'static str,
    enter: Curve,
    exit: Option<Curve>,
    reduced: Reduced,
    summary: &'static str,
) -> Canonical {
    Canonical {
        name,
        enter,
        exit,
        reduced,
        keeps_site_curve: false,
        summary,
    }
}

const fn family(
    name: &'static str,
    enter: Curve,
    reduced: Reduced,
    summary: &'static str,
) -> Canonical {
    Canonical {
        name,
        enter,
        exit: None,
        reduced,
        keeps_site_curve: true,
        summary,
    }
}

pub const STATIC: Canonical = canon(
    "STATIC",
    Curve::Static,
    None,
    Reduced::NotApplicable,
    "Nothing animates.",
);
pub const INSTANT: Canonical = canon(
    "INSTANT",
    Curve::Instant,
    None,
    Reduced::NotApplicable,
    "State changes in one frame (instant hovers, label swaps, menus that pop).",
);
pub const NATIVE: Canonical = canon(
    "NATIVE",
    Curve::Native,
    None,
    Reduced::NotApplicable,
    "Left to the OS (drag images).",
);
pub const BEHAVIOUR: Canonical = canon(
    "BEHAVIOUR",
    Curve::Behaviour,
    None,
    Reduced::NotApplicable,
    "Timers, sounds and sequencing only.",
);

pub const HOVER: Canonical = canon(
    "HOVER",
    tween(0.15, easing::CSS_STANDARD),
    None,
    Reduced::Full,
    "Colour, opacity and shadow responses to hover/focus: 0.15 s cubic-bezier(0.4,0,0.2,1).",
);
pub const PRESS: Canonical = canon(
    "PRESS",
    spring(0.15, 0.0),
    None,
    Reduced::Skip,
    "Press-down scale (0.96): Spring::new(0.15, 0), t90 ≈ 93 ms. Replaces .qb-press 140 ms and framer's 550/30, 600/26, 460/30, 350/25 presses.",
);
pub const CURSOR: Canonical = canon(
    "CURSOR",
    Curve::Spring(SpringSpec::Physics(exact::SEL_SPRING)),
    None,
    Reduced::Instant,
    "Keyboard selection cursor: SEL (1100/60/0.5 = Spring::new(0.134, −0.218)), fast and never overshoots under key repeat.",
);
pub const PILL: Canonical = canon(
    "PILL",
    spring(0.28, 0.2),
    None,
    Reduced::Instant,
    "Active pill / segment glides: Spring::new(0.28, 0.2) (≈ 520/36). Replaces 560/36, 520/36, 420/34.",
);
pub const POP: Canonical = canon(
    "POP",
    spring(0.26, 0.5),
    Some(spring(0.2, 0.0)),
    FADE_ONLY,
    "Small glyph and badge pops: Spring::new(0.26, 0.5) (≈ 600/24). Replaces POP 700/26, 600/18, 600/22, 600/24, 500/20, 400/18.",
);
pub const CELEBRATE: Canonical = canon(
    "CELEBRATE",
    spring(0.33, 0.6),
    None,
    FADE_ONLY,
    "Bouncy hero and stamp pops: Spring::new(0.33, 0.6) (= onboarding POP 360/15). Replaces 520/12, 190/15, {0.4, 0.45}, {0.55, 0.45}, {0.5, 0.4–0.42}.",
);
pub const PANEL: Canonical = canon(
    "PANEL",
    spring(0.29, 0.3),
    Some(spring(0.23, 0.0)),
    FADE_ONLY,
    "Floating surfaces in and out (Tray card, toasts, banners, nudge, notices, flash pill): Spring::new(0.29, 0.3) (≈ SETTLE 460/30), exit Spring::new(0.23, 0).",
);
pub const MODAL: Canonical = canon(
    "MODAL",
    spring(0.32, 0.16),
    Some(spring(0.26, 0.0)),
    FADE_ONLY,
    "Every sheet, dialog and modal card: Spring::new(0.32, 0.16) (≈ framer {0.45, 0.16} = Spring::new(0.3234, 0.16)), from opacity 0, scale 0.94, y 10; exit Spring::new(0.26, 0) to opacity 0, scale 0.97, y 6.",
);
pub const SCRIM: Canonical = canon(
    "SCRIM",
    tween(0.2, easing::EASE_OUT),
    None,
    Reduced::Full,
    "Modal scrims fade 0.2 s cubic-bezier(0,0,0.58,1). Replaces 0.18 s variants.",
);
pub const FADE_QUICK: Canonical = canon(
    "FADE_QUICK",
    tween(0.15, easing::EMIL_OUT),
    None,
    FADE_ONLY,
    "Small swaps: popovers, menus, chip groups, tabs, hints, drop overlays, icon cross-fades: 0.15 s ease-out (0.23,1,0.32,1).",
);
pub const FADE: Canonical = canon(
    "FADE",
    tween(0.24, easing::EMIL_OUT),
    None,
    FADE_ONLY,
    "View and content crossfades and mounts (route, title, bars, blocks): 0.24 s ease-out. Replaces 0.18–0.42 s tweens.",
);
pub const ZOOM: Canonical = canon(
    "ZOOM",
    tween(0.4, easing::EMIL_OUT),
    None,
    FADE_ONLY,
    "The board's folder view zoom (scale + 18 pt blur crossfade): 0.4 s ease-out, unchanged.",
);
pub const ROW: Canonical = canon(
    "ROW",
    spring(0.23, 0.0),
    Some(spring(0.18, 0.0)),
    FADE_ONLY,
    "List rows enter, leave and reflow: Spring::new(0.23, 0) (= Tray SPRING 520/38/0.7). Replaces board rows' 0.28 s tween and the list box's 0.45 s layout tween.",
);
pub const SUMMON_OPEN: Canonical = canon(
    "SUMMON_OPEN",
    tween(0.13, easing::EMIL_OUT),
    None,
    FADE_ONLY,
    "Summon card entrance, unchanged (0.13 s ease-out, scale 0.985, y −4); the hide stays instant.",
);
pub const TOGGLE: Canonical = canon(
    "TOGGLE",
    spring(0.25, 0.2),
    None,
    Reduced::SnapTransforms,
    "One switch, 44 × 24 with an 18 pt knob: knob Spring::new(0.25, 0.2), track colour HOVER. Replaces the Settings (CSS left 200 ms), confidential (200 ms) and onboarding (620/32) switches.",
);
pub const SHEEN: Canonical = canon(
    "SHEEN",
    tween(0.7, easing::EMIL_OUT),
    None,
    Reduced::Skip,
    "Hover sheen sweep across a button, 0.7 s ease-out.",
);
pub const GHOST: Canonical = canon(
    "GHOST",
    tween(0.18, easing::EASE_OUT),
    None,
    Reduced::Full,
    "Drag-out source dims to 0.45 opacity, 0.18 s cubic-bezier(0,0,0.58,1).",
);
pub const RECOIL: Canonical = canon(
    "RECOIL",
    Curve::Keyframes(Keyframes { duration: 0.42, easing: easing::RECOIL, times: None, repeat: Repeat::Once }),
    None,
    Reduced::Skip,
    "Squash-and-return of a grabbed thumbnail or dropped icon, 0.42 s cubic-bezier(0.34,1.4,0.5,1).",
);
pub const ROLL: Canonical = canon(
    "ROLL",
    Curve::Keyframes(Keyframes {
        duration: 0.3,
        easing: easing::OVERSHOOT,
        times: None,
        repeat: Repeat::Once,
    }),
    None,
    Reduced::Instant,
    "Rolling digits: 0.3 s cubic-bezier(0.34,1.56,0.64,1), 45 ms per character.",
);
pub const FOLLOW: Canonical = family(
    "FOLLOW",
    Curve::Spring(SpringSpec::Rune(RuneSpring::new(0.4, 0.2))),
    Reduced::Skip,
    "Pointer-follow effects (magnetic pull 300/18, card tilts 250/18/0.5 and 200/16) keep their own springs: one shared Spring::new(0.4, 0.2) lost the magnetic pull's 15 % overshoot and slowed the tilts by 40 % (motion pass, 2026-12-19). Off under reduced motion.",
);
pub const PARALLAX: Canonical = canon(
    "PARALLAX",
    Curve::Spring(SpringSpec::Physics(exact::PARALLAX_SPRING)),
    None,
    Reduced::Skip,
    "Slow onboarding orb parallax, 48/18, unchanged.",
);
pub const AMBIENT: Canonical = family(
    "AMBIENT",
    Curve::Keyframes(Keyframes {
        duration: 0.0,
        easing: easing::EASE_IN_OUT,
        times: None,
        repeat: Repeat::Loop,
    }),
    Reduced::Hold,
    "Ambient loops keep their own period on ease-in-out and hold still under reduced motion.",
);
pub const SPINNER: Canonical = canon(
    "SPINNER",
    Curve::Keyframes(Keyframes {
        duration: 1.0,
        easing: Easing::Linear,
        times: None,
        repeat: Repeat::Loop,
    }),
    None,
    Reduced::Full,
    "Progress spinner, 1 s linear. Keeps running under reduced motion (it reports ongoing work).",
);
/// Motion pass (2026-12-19): the owner's feel check found onboarding "barely animated" and
/// motion in general worse than v0.2.5. These families keep each site's own v0.2.5 curve where
/// one shared preset had shortened or flattened it.
pub const STORY: Canonical = family(
    "STORY",
    tween(0.5, easing::EMIL_OUT),
    FADE_ONLY,
    "Choreographed entrances keep v0.2.5's long ease-outs (0.42–0.6 s): onboarding's overlay, beat zoom, rising blocks and kinetic headline, the empty state, the revealed value. FADE's 0.24 s made them read as barely animated.",
);
pub const HERO: Canonical = family(
    "HERO",
    spring(0.45, 0.45),
    FADE_ONLY,
    "Hero flips, materialisations and slams keep their own springs (logo flip 190/15, preview card 280/18, summoned card 230/17, stamp badges 520/12); a fade under reduced motion.",
);
pub const LIFT: Canonical = family(
    "LIFT",
    spring(0.34, 0.33),
    Reduced::Skip,
    "Card hover lifts keep their springy rise and the 0.28 s card-hover shadow (folder cards); no travel under reduced motion.",
);
pub const BURST: Canonical = family(
    "BURST",
    Curve::Keyframes(Keyframes { duration: 0.0, easing: easing::EMIL_OUT, times: None, repeat: Repeat::Once }),
    Reduced::Skip,
    "Celebration keyframes (confetti, sparks, rings, stamp, bloom) keep their curves and don't run under reduced motion.",
);
pub const SHAKE: Canonical = canon(
    "SHAKE",
    Curve::Keyframes(Keyframes {
        duration: 0.4,
        easing: easing::EASE_IN_OUT,
        times: None,
        repeat: Repeat::Once,
    }),
    None,
    Reduced::Skip,
    "Failed-unlock fingerprint shake, 0.4 s; a still glyph under reduced motion.",
);
pub const FLASH: Canonical = canon(
    "FLASH",
    Curve::Keyframes(Keyframes {
        duration: 0.9,
        easing: easing::EASE_OUT,
        times: None,
        repeat: Repeat::Once,
    }),
    None,
    Reduced::SnapTransforms,
    "Success flash pulses (paste flash, copy ring): opacity 0 → 1 → 0 over 0.9 s.",
);

/// Every canonical preset.
pub const ALL: &[&Canonical] = &[
    &STATIC,
    &INSTANT,
    &NATIVE,
    &BEHAVIOUR,
    &HOVER,
    &PRESS,
    &CURSOR,
    &PILL,
    &POP,
    &CELEBRATE,
    &PANEL,
    &MODAL,
    &SCRIM,
    &FADE_QUICK,
    &FADE,
    &ZOOM,
    &ROW,
    &SUMMON_OPEN,
    &TOGGLE,
    &SHEEN,
    &GHOST,
    &RECOIL,
    &ROLL,
    &FOLLOW,
    &STORY,
    &HERO,
    &LIFT,
    &PARALLAX,
    &AMBIENT,
    &SPINNER,
    &BURST,
    &SHAKE,
    &FLASH,
];

/// Proposed staggers.
pub mod stagger {
    use super::Stagger;

    /// List rows: 20 ms per index, capped at 12 (board rows today).
    pub const LIST: Stagger = Stagger::new(0.0, 0.02).capped(12);
    /// Blocks inside a card or beat: 60 ms apart. Replaces 0.06–0.09 s.
    pub const BLOCK: Stagger = Stagger::new(0.08, 0.06);
    /// Headline characters: 28 ms each (onboarding KineticText).
    pub const CHAR: Stagger = Stagger::new(0.0, 0.028);
}

pub fn by_name(name: &str) -> Option<&'static Canonical> {
    ALL.iter().copied().find(|c| c.name == name)
}
