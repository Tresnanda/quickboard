//! Every distinct curve in the v0.2.5 app, exactly as the code resolves it.
//!
//! Names follow the source constant where one exists (`SEL`, `POP`,
//! `SETTLE`, `GRAB`, `RECOIL`, …); otherwise they encode the numbers:
//! `SPRING_560_36` is `{ stiffness 560, damping 36, mass 1 }`, `D_450_16` is
//! framer's duration-based `{ duration 0.45, bounce 0.16 }`, `T_160_EMIL` is a
//! 0.16 s tween on [`easing::EMIL_OUT`]. `*_EASE_OUT` tweens are framer
//! transitions that give only a `duration`: motion-dom 12.40 resolves those to
//! `"easeOut"` = `cubic-bezier(0, 0, 0.58, 1)`, not `easeInOut` as parts of the
//! catalog say. [`ALL`] lists every preset.

use super::easing::{self, Easing};
use super::{Curve, Keyframes, Preset, Repeat, Spring, SpringSpec, Tween};

macro_rules! spring {
    ($name:ident, $k:expr, $c:expr, $m:expr, $src:expr) => {
        pub const $name: Preset = Preset {
            name: stringify!($name),
            curve: Curve::Spring(SpringSpec::Physics(Spring::new($k, $c, $m))),
            source: $src,
        };
    };
}

macro_rules! dspring {
    ($name:ident, $d:expr, $b:expr, $src:expr) => {
        pub const $name: Preset = Preset {
            name: stringify!($name),
            curve: Curve::Spring(SpringSpec::FramerDuration {
                duration: $d,
                bounce: $b,
            }),
            source: $src,
        };
    };
}

macro_rules! tween {
    ($name:ident, $d:expr, $e:expr, $src:expr) => {
        pub const $name: Preset = Preset {
            name: stringify!($name),
            curve: Curve::Tween(Tween {
                duration: $d,
                easing: $e,
            }),
            source: $src,
        };
    };
}

macro_rules! keys {
    ($name:ident, $d:expr, $e:expr, $times:expr, $rep:ident, $src:expr) => {
        pub const $name: Preset = Preset {
            name: stringify!($name),
            curve: Curve::Keyframes(Keyframes {
                duration: $d,
                easing: $e,
                times: $times,
                repeat: Repeat::$rep,
            }),
            source: $src,
        };
    };
}

macro_rules! kind {
    ($name:ident, $curve:ident, $src:expr) => {
        pub const $name: Preset = Preset {
            name: stringify!($name),
            curve: Curve::$curve,
            source: $src,
        };
    };
}

const EMIL: Easing = easing::EMIL_OUT;
const EASE_OUT: Easing = easing::EASE_OUT;
const IN_OUT: Easing = easing::EASE_IN_OUT;
const STD: Easing = easing::CSS_STANDARD;

// ── No motion ───────────────────────────────────────────────────────────────
kind!(STATIC, Static, "static styling, geometry or chrome");
kind!(
    INSTANT,
    Instant,
    "changes in one frame (no transition, or a transition overridden by .qb-press)"
);
kind!(
    NATIVE,
    Native,
    "AppKit-driven (drag image, dialogs, window order)"
);
kind!(
    BEHAVIOUR,
    Behaviour,
    "behaviour, sounds or timers only; see motion::timers"
);

// ── framer-motion defaults (motion-dom 12.40 default-transitions.mjs) ──────
spring!(
    FRAMER_SCALE,
    550.0,
    30.0,
    1.0,
    "framer default for scale (whileTap without a transition)"
);
spring!(FRAMER_XY, 500.0, 25.0, 1.0, "framer default for x/y");
tween!(
    FRAMER_OPACITY,
    0.3,
    easing::FRAMER_DEFAULT,
    "framer default for opacity, colour, filter"
);
tween!(
    FRAMER_LAYOUT,
    0.45,
    easing::FRAMER_LAYOUT,
    "framer default layout transition"
);
tween!(
    FRAMER_HOVER_Y,
    0.3,
    EASE_OUT,
    "a per-value transition object without `y`: 0.3 s easeOut tween (ItemCard)"
);

// ── Named constants in the code ────────────────────────────────────────────
/// SEL's physics, shared with the canonical CURSOR.
pub const SEL_SPRING: Spring = Spring::new(1100.0, 60.0, 0.5);
pub const SEL: Preset = Preset {
    name: "SEL",
    curve: Curve::Spring(SpringSpec::Physics(SEL_SPRING)),
    source: "SummonPanel.tsx:28 SEL (selection cursor)",
};
spring!(POP, 700.0, 26.0, 1.0, "SummonPanel.tsx:29 POP (icon pop)");
spring!(
    TRAY_SPRING,
    520.0,
    38.0,
    0.7,
    "TrayDock.tsx:23 SPRING (rows)"
);
spring!(
    SETTLE,
    460.0,
    30.0,
    1.0,
    "Onboarding.tsx:18 SETTLE; also banners, nudge, Tray button"
);
spring!(ONB_POP, 360.0, 15.0, 1.0, "Onboarding.tsx:17 POP");
tween!(
    GRAB,
    0.18,
    EASE_OUT,
    "use-drag-out.ts:7 GRAB_TRANSITION { duration: 0.18 }"
);
keys!(
    RECOIL,
    0.42,
    easing::RECOIL,
    None,
    Once,
    "use-drag-out.ts:8 RECOIL_TRANSITION"
);

// ── Other physics springs (stiffness, damping, mass) ───────────────────────
spring!(SPRING_560_36, 560.0, 36.0, 1.0, "Summon scope pill");
spring!(SPRING_500_30, 500.0, 30.0, 1.0, "Summon hint, Tray notice");
spring!(SPRING_520_24, 520.0, 24.0, 1.0, "Summon flash pill");
spring!(
    SPRING_600_18,
    600.0,
    18.0,
    1.0,
    "Summon flash badge, Tray paste badge"
);
spring!(SPRING_440_30, 440.0, 30.0, 1.0, "Tray panel entrance");
spring!(SPRING_520_36, 520.0, 36.0, 1.0, "Tray view and lane pills");
spring!(
    SPRING_600_22,
    600.0,
    22.0,
    1.0,
    "Tray select-all, nudge count"
);
spring!(SPRING_600_24, 600.0, 24.0, 1.0, "Tray check glyph");
spring!(SPRING_400_18, 400.0, 18.0, 1.0, "Tray tile hover");
spring!(
    SPRING_600_26,
    600.0,
    26.0,
    1.0,
    "Tray lane and category chip press"
);
spring!(
    SPRING_520_38,
    520.0,
    38.0,
    1.0,
    "CommitSheet rows (mass 1, unlike TRAY_SPRING)"
);
spring!(
    TOAST,
    420.0,
    30.0,
    1.0,
    "Toast.tsx (every property, opacity and filter too)"
);
spring!(
    SPRING_420_34,
    420.0,
    34.0,
    1.0,
    "Sidebar pills, segmented type control"
);
spring!(SPRING_500_20, 500.0, 20.0, 1.0, "Tray first-run pulse dot");
spring!(
    SPRING_350_25,
    350.0,
    25.0,
    1.0,
    "Folder card hover lift / press"
);
spring!(
    MAGNET,
    300.0,
    18.0,
    1.0,
    "useSpring: New item magnetic pull"
);
spring!(TILT, 250.0, 18.0, 0.5, "useSpring: folder / item card tilt");
/// PARALLAX's physics, shared with the canonical PARALLAX.
pub const PARALLAX_SPRING: Spring = Spring::new(48.0, 18.0, 1.0);
pub const PARALLAX: Preset = Preset {
    name: "PARALLAX",
    curve: Curve::Spring(SpringSpec::Physics(PARALLAX_SPRING)),
    source: "useSpring: onboarding orb parallax",
};
spring!(CARD_TILT, 200.0, 16.0, 1.0, "useSpring: OnboardCard tilt");
spring!(FLIP, 190.0, 15.0, 1.0, "onboarding logo flip");
spring!(
    SPRING_280_18,
    280.0,
    18.0,
    1.0,
    "onboarding live card preview"
);
spring!(
    SLAM,
    520.0,
    12.0,
    1.0,
    "onboarding stamp badge, check badge"
);
spring!(SPRING_230_17, 230.0, 17.0, 1.0, "onboarding summoned card");
spring!(KNOB, 620.0, 32.0, 1.0, "onboarding toggle knob (layout)");
spring!(
    SPRING_200_13,
    200.0,
    13.0,
    1.0,
    "welcome logo (dead WelcomeOverlay)"
);
spring!(
    SPRING_320_22,
    320.0,
    22.0,
    1.0,
    "welcome button (dead WelcomeOverlay)"
);

// ── framer duration-based springs { duration, bounce } ─────────────────────
dspring!(D_300_0, 0.3, 0.0, "CopyCheck icon cross-fade");
dspring!(
    D_500_16,
    0.5,
    0.16,
    "NewItemSheet, CommitSheet, photo preview cards"
);
dspring!(
    D_450_16,
    0.45,
    0.16,
    "NewEnvironmentModal, FolderEditor, ProfileEditor cards"
);
dspring!(D_400_14, 0.4, 0.14, "ConfirmDialog, ImageCropper cards");
dspring!(
    D_400_45,
    0.4,
    0.45,
    "submit 'done' label (NewItemSheet, CommitSheet)"
);
dspring!(D_550_45, 0.55, 0.45, "sheet header icon pop");
dspring!(D_500_42, 0.5, 0.42, "DetailModal icon badge lift-in");
dspring!(D_500_40, 0.5, 0.4, "ProfileEditor avatar pop");
dspring!(D_450_40, 0.45, 0.4, "Settings backup 'done' check");

// ── Tweens on the app's ease-out, cubic-bezier(0.23, 1, 0.32, 1) ───────────
tween!(T_120_EMIL, 0.12, EMIL, "Tray per-row Move menu");
tween!(T_130_EMIL, 0.13, EMIL, "Summon card entrance");
tween!(
    T_140_EMIL,
    0.14,
    EMIL,
    ".qb-press, .qb-input, ui/button (CSS 140ms), Tray menus"
);
tween!(
    T_160_EMIL,
    0.16,
    EMIL,
    "Summon chip swap, drop overlay, Tray tabs, Customize popover"
);
tween!(T_180_EMIL, 0.18, EMIL, "Tray clipboard search bar");
tween!(
    T_200_EMIL,
    0.2,
    EMIL,
    "Tray mode crossfade; NewItemSheet confidential knob (CSS)"
);
tween!(T_220_EMIL, 0.22, EMIL, "Tray board/lane bars");
tween!(
    T_240_EMIL,
    0.24,
    EMIL,
    "route crossfade, title swap, back button, DetailModal card"
);
tween!(T_250_EMIL, 0.25, EMIL, "Tray thumbnail fade");
tween!(
    T_260_EMIL,
    0.26,
    EMIL,
    "environment list collapse, onboarding headline swap"
);
tween!(
    T_280_EMIL,
    0.28,
    EMIL,
    "board item rows; .qb-card-hover shadow (CSS)"
);
tween!(T_300_EMIL, 0.3, EMIL, "DetailModal body rows");
tween!(
    T_320_EMIL,
    0.32,
    EMIL,
    "NewItemSheet form stagger, LoopingCard clear"
);
tween!(T_380_EMIL, 0.38, EMIL, "confidential value reveal");
tween!(T_400_EMIL, 0.4, EMIL, "board view zoom");
tween!(
    T_420_EMIL,
    0.42,
    EMIL,
    "empty state entrance; onboarding keycap squash and chip pulse"
);
tween!(T_450_EMIL, 0.45, EMIL, "onboarding overlay");
tween!(
    T_500_EMIL,
    0.5,
    EMIL,
    "onboarding beat enter, headline cascade, welcome text"
);
tween!(T_520_EMIL, 0.52, EMIL, "onboarding Rise blocks");
tween!(
    T_550_EMIL,
    0.55,
    EMIL,
    "onboarding keycap ring, stamp particles"
);
tween!(
    T_600_EMIL,
    0.6,
    EMIL,
    "onboarding badge rings; welcome curtain exit"
);
tween!(
    T_700_EMIL,
    0.7,
    EMIL,
    ".qb-shine sheen (CSS), onboarding shine and light burst"
);
tween!(T_850_EMIL, 0.85, EMIL, "onboarding portal ring 1");
tween!(T_900_EMIL, 0.9, EMIL, "onboarding bloom and finish ring");
tween!(T_970_EMIL, 0.97, EMIL, "onboarding portal ring 2");
tween!(T_1090_EMIL, 1.09, EMIL, "onboarding portal ring 3");
tween!(T_1300_EMIL, 1.3, EMIL, "onboarding logo glow");

// ── framer duration-only tweens: "easeOut" = cubic-bezier(0, 0, 0.58, 1) ──
tween!(T_120_EASE_OUT, 0.12, EASE_OUT, "submit idle label exit");
tween!(
    T_140_EASE_OUT,
    0.14,
    EASE_OUT,
    "CommitSheet row exit, Tray footer popovers"
);
tween!(T_160_EASE_OUT, 0.16, EASE_OUT, "Tray row exit");
tween!(
    T_180_EASE_OUT,
    0.18,
    EASE_OUT,
    "detail/confirm/cropper scrims, Tray footer collapse"
);
tween!(
    T_200_EASE_OUT,
    0.2,
    EASE_OUT,
    "sheet scrims, reduced-motion card fallbacks, secret dots"
);
tween!(
    T_300_EASE_OUT,
    0.3,
    EASE_OUT,
    "update download progress fill (explicit easeOut)"
);
keys!(
    FLASH,
    0.9,
    EASE_OUT,
    None,
    Once,
    "Tray paste flash opacity [0, 1, 0]"
);
keys!(
    COPY_PULSE,
    0.6,
    EASE_OUT,
    None,
    Once,
    "ItemCard copy ring (explicit easeOut)"
);
keys!(
    SPARKS,
    0.5,
    EASE_OUT,
    None,
    Once,
    "FavoriteButton sparks (explicit easeOut)"
);

// ── Tailwind / CSS transitions ─────────────────────────────────────────────
tween!(
    CSS_150,
    0.15,
    STD,
    "transition-colors / -opacity / -transform (150ms default)"
);
tween!(CSS_200, 0.2, STD, "duration-200 with the default curve");
tween!(TRAY_EXIT, 0.15, easing::EASE_IN, "Tray panel exit, ease-in");
tween!(
    CSS_EASE_150,
    0.15,
    easing::CSS_EASE,
    "keyframe animations, 150ms `ease` (tooltip, menus, dialog overlay)"
);
tween!(
    CSS_EASE_200,
    0.2,
    easing::CSS_EASE,
    "ui/dialog content, 200ms `ease`"
);
tween!(
    SHEET_OPEN,
    0.5,
    EMIL,
    "ui/sheet open (duration-500 ease-out)"
);
tween!(
    SHEET_CLOSE,
    0.3,
    EMIL,
    "ui/sheet close (duration-300 ease-out)"
);
tween!(
    BACKUP_SWAP,
    0.18,
    easing::SNAP_OUT,
    "Settings backup button phase swap"
);

// ── Keyframed one-shots ────────────────────────────────────────────────────
keys!(
    MINT_ROW,
    1.15,
    EMIL,
    Some(&[0.0, 0.16, 1.0]),
    Once,
    ".qb-mint-row CSS keyframes"
);
keys!(
    STAR_POP,
    0.45,
    easing::OVERSHOOT,
    None,
    Once,
    "FavoriteButton SPRING (a tween, not a spring)"
);
keys!(
    SHAKE,
    0.4,
    IN_OUT,
    None,
    Once,
    "confidential-errors.ts SHAKE_TRANSITION"
);
keys!(
    CONFETTI,
    1.15,
    easing::CONFETTI,
    Some(&[0.0, 0.35, 1.0]),
    Once,
    "Confetti.tsx"
);
keys!(
    SLOT_ROLL,
    0.3,
    easing::OVERSHOOT,
    None,
    Once,
    "slot-text 0.3.1 roll (stagger 45 ms per char)"
);
keys!(
    STAMP_SQUASH,
    0.55,
    IN_OUT,
    Some(&[0.0, 0.18, 0.38, 0.62, 1.0]),
    Once,
    "onboarding stamp squash"
);
keys!(
    STAMP_FLASH,
    0.5,
    EMIL,
    Some(&[0.0, 0.3, 1.0]),
    Once,
    "onboarding stamp flash"
);
keys!(
    STAMP_RING,
    0.6,
    EMIL,
    Some(&[0.0, 0.25, 1.0]),
    Once,
    "onboarding shockwave ring"
);
keys!(
    KEY_SQUASH,
    0.42,
    EMIL,
    None,
    Once,
    "onboarding keycap squash, chip pulse"
);
keys!(
    ONB_EXIT,
    0.34,
    easing::ONB_IN,
    None,
    Once,
    "onboarding beat exit (IN)"
);

// ── Loops ──────────────────────────────────────────────────────────────────
keys!(FLOAT, 3.6, IN_OUT, None, Loop, ".qb-float");
keys!(DRIFT, 14.0, IN_OUT, None, Loop, ".qb-drift");
keys!(
    PING,
    1.0,
    easing::PING,
    Some(&[0.0, 0.75, 1.0]),
    Loop,
    "Tailwind animate-ping"
);
keys!(
    SPIN,
    1.0,
    Easing::Linear,
    None,
    Loop,
    "Tailwind animate-spin"
);
keys!(BOB, 2.6, IN_OUT, None, Loop, "Tray empty-state icon bob");
keys!(
    KEY_BOB,
    1.8,
    IN_OUT,
    None,
    Loop,
    "onboarding keycap idle bob"
);
keys!(ORB_13, 13.0, IN_OUT, None, Loop, "onboarding orb 1");
keys!(ORB_16, 16.0, IN_OUT, None, Loop, "onboarding orb 2");
keys!(ORB_15, 15.0, IN_OUT, None, Loop, "onboarding orb 3");
keys!(
    BREATHE,
    7.0,
    IN_OUT,
    None,
    Loop,
    "onboarding radial highlight"
);
keys!(
    SWEEP,
    10.0,
    IN_OUT,
    None,
    Mirror,
    "onboarding diagonal light sweep"
);
keys!(HERO_FLOAT, 4.6, IN_OUT, None, Loop, "onboarding logo float");
keys!(
    WOBBLE,
    4.0,
    IN_OUT,
    None,
    Loop,
    "onboarding finish hero wobble"
);
kind!(
    SHADER_CLOCK,
    Static,
    "ShaderHeader's own WebGL clock; becomes a static cover in Rune"
);

/// Every exact preset.
pub const ALL: &[&Preset] = &[
    &STATIC,
    &INSTANT,
    &NATIVE,
    &BEHAVIOUR,
    &FRAMER_SCALE,
    &FRAMER_XY,
    &FRAMER_OPACITY,
    &FRAMER_LAYOUT,
    &FRAMER_HOVER_Y,
    &SEL,
    &POP,
    &TRAY_SPRING,
    &SETTLE,
    &ONB_POP,
    &GRAB,
    &RECOIL,
    &SPRING_560_36,
    &SPRING_500_30,
    &SPRING_520_24,
    &SPRING_600_18,
    &SPRING_440_30,
    &SPRING_520_36,
    &SPRING_600_22,
    &SPRING_600_24,
    &SPRING_400_18,
    &SPRING_600_26,
    &SPRING_520_38,
    &TOAST,
    &SPRING_420_34,
    &SPRING_500_20,
    &SPRING_350_25,
    &MAGNET,
    &TILT,
    &PARALLAX,
    &CARD_TILT,
    &FLIP,
    &SPRING_280_18,
    &SLAM,
    &SPRING_230_17,
    &KNOB,
    &SPRING_200_13,
    &SPRING_320_22,
    &D_300_0,
    &D_500_16,
    &D_450_16,
    &D_400_14,
    &D_400_45,
    &D_550_45,
    &D_500_42,
    &D_500_40,
    &D_450_40,
    &T_120_EMIL,
    &T_130_EMIL,
    &T_140_EMIL,
    &T_160_EMIL,
    &T_180_EMIL,
    &T_200_EMIL,
    &T_220_EMIL,
    &T_240_EMIL,
    &T_250_EMIL,
    &T_260_EMIL,
    &T_280_EMIL,
    &T_300_EMIL,
    &T_320_EMIL,
    &T_380_EMIL,
    &T_400_EMIL,
    &T_420_EMIL,
    &T_450_EMIL,
    &T_500_EMIL,
    &T_520_EMIL,
    &T_550_EMIL,
    &T_600_EMIL,
    &T_700_EMIL,
    &T_850_EMIL,
    &T_900_EMIL,
    &T_970_EMIL,
    &T_1090_EMIL,
    &T_1300_EMIL,
    &T_120_EASE_OUT,
    &T_140_EASE_OUT,
    &T_160_EASE_OUT,
    &T_180_EASE_OUT,
    &T_200_EASE_OUT,
    &T_300_EASE_OUT,
    &FLASH,
    &COPY_PULSE,
    &SPARKS,
    &CSS_150,
    &CSS_200,
    &TRAY_EXIT,
    &CSS_EASE_150,
    &CSS_EASE_200,
    &SHEET_OPEN,
    &SHEET_CLOSE,
    &BACKUP_SWAP,
    &MINT_ROW,
    &STAR_POP,
    &SHAKE,
    &CONFETTI,
    &SLOT_ROLL,
    &STAMP_SQUASH,
    &STAMP_FLASH,
    &STAMP_RING,
    &KEY_SQUASH,
    &ONB_EXIT,
    &FLOAT,
    &DRIFT,
    &PING,
    &SPIN,
    &BOB,
    &KEY_BOB,
    &ORB_13,
    &ORB_16,
    &ORB_15,
    &BREATHE,
    &SWEEP,
    &HERO_FLOAT,
    &WOBBLE,
    &SHADER_CLOCK,
];

/// Looks a preset up by name.
pub fn by_name(name: &str) -> Option<&'static Preset> {
    ALL.iter().copied().find(|p| p.name == name)
}
