//! Shadows as layer lists, outermost first like CSS `box-shadow`.
//!
//! The `--shadow-*` tokens come from `src/index.css`; the rest are the
//! literal shadows of specific surfaces. Tailwind `ring-1 ring-black/[a]`
//! rings are expressed as a zero-blur, 1 pt spread layer.

use crate::color::Rgba;

/// One `box-shadow` layer: offset, blur radius and spread in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLayer {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba,
    pub inset: bool,
}

/// A shadow is a list of layers, painted in order (first is on top).
pub type Shadow = &'static [ShadowLayer];

const fn drop(y: f32, blur: f32, spread: f32, a: f32) -> ShadowLayer {
    ShadowLayer {
        x: 0.0,
        y,
        blur,
        spread,
        color: Rgba::black(a),
        inset: false,
    }
}

const fn inset_highlight(a: f32) -> ShadowLayer {
    ShadowLayer {
        x: 0.0,
        y: 1.0,
        blur: 0.0,
        spread: 0.0,
        color: Rgba::white(a),
        inset: true,
    }
}

const fn ring(color: Rgba) -> ShadowLayer {
    ShadowLayer {
        x: 0.0,
        y: 0.0,
        blur: 0.0,
        spread: 1.0,
        color,
        inset: false,
    }
}

/// `--shadow-sm`.
pub const SM: Shadow = &[drop(1.0, 2.0, 0.0, 0.04)];
/// `--shadow-shell`: sidebar and board cards.
pub const SHELL: Shadow = &[drop(1.0, 2.0, 0.0, 0.04), drop(14.0, 34.0, -18.0, 0.16)];
/// `--shadow-card`.
pub const CARD: Shadow = &[drop(1.0, 2.0, 0.0, 0.05), drop(6.0, 14.0, -8.0, 0.13)];
/// `--shadow-pill`.
pub const PILL: Shadow = &[drop(1.0, 2.0, 0.0, 0.06), drop(8.0, 18.0, -8.0, 0.22)];
/// `--shadow-pop`: popovers and menus.
pub const POP: Shadow = &[drop(1.0, 3.0, 0.0, 0.06), drop(24.0, 50.0, -20.0, 0.30)];
/// `--shadow-modal`.
pub const MODAL: Shadow = &[drop(1.0, 3.0, 0.0, 0.08), drop(44.0, 84.0, -30.0, 0.55)];
/// `--shadow-ink`: ink buttons.
pub const INK: Shadow = &[drop(6.0, 16.0, -8.0, 0.60), inset_highlight(0.13)];
/// `.qb-card-hover:hover` (folder cards lift by shadow only, BRD-43).
pub const CARD_HOVER: Shadow = &[drop(18.0, 40.0, -14.0, 0.28), drop(3.0, 10.0, -4.0, 0.09)];

/// The Tray card (`TrayDock.tsx:514`), with its `ring-1 ring-black/[0.09]`.
pub const TRAY_CARD: Shadow = &[
    inset_highlight(0.7),
    drop(10.0, 28.0, -16.0, 0.50),
    drop(2.0, 8.0, -3.0, 0.16),
    ring(Rgba::black(0.09)),
];
/// The Summon card (SUM-07), with its `ring-1 ring-black/[0.08]`.
pub const SUMMON_CARD: Shadow = &[
    inset_highlight(0.7),
    drop(12.0, 40.0, -14.0, 0.42),
    drop(2.0, 8.0, -3.0, 0.14),
    ring(Rgba::black(0.08)),
];
/// The Summon selection card (SUM-15), with its `ring-1 ring-black/[0.05]`.
pub const SUMMON_SELECTION: Shadow = &[
    drop(1.0, 2.0, 0.0, 0.04),
    drop(10.0, 26.0, -12.0, 0.24),
    ring(Rgba::black(0.05)),
];
/// The Summon "Save to board" button when it can save (SUM-23).
pub const SUMMON_SAVE: Shadow = &[
    drop(1.0, 2.0, 0.0, 0.04),
    drop(10.0, 26.0, -12.0, 0.22),
    ring(Rgba::black(0.05)),
];
/// Kbd caps (SUM-08).
pub const KBD: Shadow = &[drop(1.0, 0.0, 0.0, 0.04)];
/// `.qb-input:focus` ring: `0 0 0 3px rgba(11,11,12,.05)`.
pub const INPUT_FOCUS_RING: Shadow = &[ShadowLayer {
    x: 0.0,
    y: 0.0,
    blur: 0.0,
    spread: 3.0,
    color: Rgba::new(11, 11, 12, 0.05),
    inset: false,
}];
