//! Type: Plus Jakarta Sans at five weights, the sizes in use, line heights and
//! tracking.
//!
//! The old app sets sizes with arbitrary Tailwind values (`text-[12.5px]`),
//! which don't set a line height, so text inherits Tailwind preflight's
//! `line-height: 1.5`. Only `text-xs/sm/base/lg` carry their own leading.
//! Rendering was `-webkit-font-smoothing: antialiased` with
//! `optimizeLegibility`; counts and times use tabular figures.

pub use crate::font::FAMILY;

/// The five weights the app loads (`@fontsource/plus-jakarta-sans` 400–800).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weight {
    Regular = 400,
    Medium = 500,
    Semibold = 600,
    Bold = 700,
    Extrabold = 800,
}

impl Weight {
    pub const ALL: [Weight; 5] = [
        Weight::Regular,
        Weight::Medium,
        Weight::Semibold,
        Weight::Bold,
        Weight::Extrabold,
    ];

    pub const fn value(self) -> u16 {
        self as u16
    }
}

/// The monospace stack (Tailwind preflight's `font-mono`), which `<kbd>`, `<code>` and
/// `<pre>` take: the Summon panel's key caps are SF Mono on a Mac, not Plus Jakarta Sans.
pub const MONO: &str =
    "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, \"Liberation Mono\", \"Courier New\", monospace";

/// Inherited line height, as a multiple of the size (preflight `1.5`).
pub const LINE_HEIGHT: f32 = 1.5;
/// `leading-relaxed`.
pub const LINE_HEIGHT_RELAXED: f32 = 1.625;
/// `leading-tight`.
pub const LINE_HEIGHT_TIGHT: f32 = 1.25;
/// `leading-none`.
pub const LINE_HEIGHT_NONE: f32 = 1.0;

/// Letter spacing in em (multiply by the size for points).
pub mod tracking {
    /// Display headings (×7).
    pub const DISPLAY: f32 = -0.03;
    /// The most common tightening (×12).
    pub const TIGHT: f32 = -0.01;
    pub const TIGHTER: f32 = -0.02;
    pub const TIGHT_012: f32 = -0.012;
    /// `tracking-tight` and `-0.025em`.
    pub const TIGHTISH: f32 = -0.025;
    pub const DISPLAY_TIGHT: f32 = -0.035;
    pub const DISPLAY_TIGHTEST: f32 = -0.04;
    /// Small-caps labels such as "ENVIRONMENTS" (0.05–0.07em).
    pub const CAPS: f32 = 0.06;
    pub const CAPS_MIN: f32 = 0.05;
    pub const CAPS_MAX: f32 = 0.07;
    /// `tracking-wide`.
    pub const WIDE: f32 = 0.025;
    /// `tracking-widest`.
    pub const WIDEST: f32 = 0.1;
    /// The masked-value dots use a fixed 2 pt, not an em value.
    pub const DOTS_PT: f32 = 2.0;
}

/// A text style: size and line height in points, weight, tracking in em.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub line_height: f32,
    pub weight: Weight,
    pub tracking: f32,
}

impl TextStyle {
    /// A size with the inherited 1.5 line height and no tracking.
    pub const fn new(size: f32, weight: Weight) -> TextStyle {
        TextStyle {
            size,
            line_height: size * LINE_HEIGHT,
            weight,
            tracking: 0.0,
        }
    }

    pub const fn tracking(self, em: f32) -> TextStyle {
        TextStyle {
            tracking: em,
            ..self
        }
    }

    pub const fn leading(self, multiple: f32) -> TextStyle {
        TextStyle {
            line_height: self.size * multiple,
            ..self
        }
    }

    /// Letter spacing in points.
    pub fn tracking_pt(self) -> f32 {
        self.tracking * self.size
    }
}

/// Every font size in use, with its count in components. The working UI is
/// 10–14.5 pt; 15–44 pt are greetings, onboarding and empty states.
pub const SIZES: &[(f32, u32)] = &[
    (9.5, 1),
    (10.0, 9),
    (10.5, 13),
    (11.0, 33),
    (11.5, 35),
    (12.0, 35),
    (12.5, 33),
    (13.0, 16),
    (13.5, 13),
    (14.0, 27),
    (14.5, 2),
    (15.0, 4),
    (15.5, 1),
    (16.0, 5),
    (17.0, 2),
    (18.0, 4),
    (20.0, 3),
    (21.0, 1),
    (22.0, 1),
    (24.0, 5),
    (30.0, 1),
    (34.0, 2),
    (44.0, 1),
];

/// Tailwind's named sizes, which carry their own line height.
pub const TEXT_XS: TextStyle = TextStyle {
    size: 12.0,
    line_height: 16.0,
    weight: Weight::Regular,
    tracking: 0.0,
};
pub const TEXT_SM: TextStyle = TextStyle {
    size: 14.0,
    line_height: 20.0,
    weight: Weight::Regular,
    tracking: 0.0,
};
pub const TEXT_BASE: TextStyle = TextStyle {
    size: 16.0,
    line_height: 24.0,
    weight: Weight::Regular,
    tracking: 0.0,
};
pub const TEXT_LG: TextStyle = TextStyle {
    size: 18.0,
    line_height: 28.0,
    weight: Weight::Regular,
    tracking: 0.0,
};

/// Styles the catalog pins to a surface.
pub mod role {
    use super::{tracking, TextStyle, Weight};

    /// Summon search input: 16 pt, −0.01em, ink (SUM-08).
    pub const SUMMON_INPUT: TextStyle =
        TextStyle::new(16.0, Weight::Regular).tracking(tracking::TIGHT);
    /// `.qb-input` text.
    pub const INPUT: TextStyle = TextStyle::new(13.5, Weight::Regular);
    /// Kbd caps: 10.5 pt semibold, muted (SUM-08).
    pub const KBD: TextStyle = TextStyle::new(10.5, Weight::Semibold);
    /// Summon scope chips: 11.5 pt semibold (SUM-12).
    pub const CHIP: TextStyle = TextStyle::new(11.5, Weight::Semibold);
    /// Sidebar "ENVIRONMENTS" label: 10.5 pt bold, uppercase, +0.07em, fainter.
    pub const CAPS_LABEL: TextStyle =
        TextStyle::new(10.5, Weight::Bold).tracking(tracking::CAPS_MAX);
    /// Palette empty state: 13 pt, faint (CMD-07).
    pub const EMPTY_NOTE: TextStyle = TextStyle::new(13.0, Weight::Regular);
    /// Onboarding wordmark "quickboard": 34 pt extrabold, −0.04em (ONB-11).
    pub const WORDMARK: TextStyle =
        TextStyle::new(34.0, Weight::Extrabold).tracking(tracking::DISPLAY_TIGHTEST);
}

/// How often each weight appears (semibold dominates the UI).
pub const WEIGHT_USAGE: [(Weight, u32); 5] = [
    (Weight::Semibold, 92),
    (Weight::Medium, 41),
    (Weight::Bold, 26),
    (Weight::Extrabold, 20),
    (Weight::Regular, 1),
];
