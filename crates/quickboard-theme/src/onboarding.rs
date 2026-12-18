//! Onboarding's own tokens (`src/components/Onboarding.tsx`, catalog ONB-01 to ONB-41) and the
//! recovery screen's (`RecoveryScreen.tsx`), which shares its backdrop, logo and type.
//!
//! Sizes are the component's literals; colours the onboarding palette that only these screens
//! use. Shared ones (`literal::PANEL_INK` #1f2024, `literal::ONBOARDING_INK` #6b6577,
//! `literal::ONBOARDING_RING`, `literal::SUCCESS_INK`) stay in [`crate::color`].

use crate::color::Rgba;
use crate::shadow::{Shadow, ShadowLayer};
use crate::typography::{tracking, TextStyle, Weight, LINE_HEIGHT_RELAXED};

const fn layer(y: f32, blur: f32, spread: f32, color: Rgba, inset: bool) -> ShadowLayer {
    ShadowLayer {
        x: 0.0,
        y,
        blur,
        spread,
        color,
        inset,
    }
}

/// The Quickboard mark (`public/quickboard-logo.svg`): one evenodd path, ink, on a 1920 box.
pub const LOGO_SVG: &str = include_str!("../../../quickboard-logo.svg");

/// Colours only onboarding and the recovery screen use.
pub mod palette {
    use crate::color::Rgba;

    /// Backdrop: `linear-gradient(155deg, #fef8fb 0%, #faf8fe 50%, #f7fbff 100%)`.
    pub const BACKDROP: [(f32, Rgba); 3] = [
        (0.0, Rgba::hex(0xfef8fb)),
        (0.5, Rgba::hex(0xfaf8fe)),
        (1.0, Rgba::hex(0xf7fbff)),
    ];
    /// The radial highlight: white/60 at the centre, gone by 62%.
    pub const HIGHLIGHT: Rgba = Rgba::white(0.6);
    /// The diagonal sweep: white/40 at its middle.
    pub const SWEEP: Rgba = Rgba::white(0.4);
    /// Skip and Quit (`#7c7689`).
    pub const SKIP: Rgba = Rgba::hex(0x7c7689);
    /// Back, links, card values and footnotes (`#9a93a8`).
    pub const QUIET: Rgba = Rgba::hex(0x9a93a8);
    /// Placeholders and the keycaps' "+" (`#b3adbf`).
    pub const PLACEHOLDER: Rgba = Rgba::hex(0xb3adbf);
    /// The recovery code field's placeholder (`#c4c0cc`).
    pub const CODE_PLACEHOLDER: Rgba = Rgba::hex(0xc4c0cc);
    /// "Show me instead" and the card tile's glyph (`#6b4ea8`).
    pub const VIOLET: Rgba = Rgba::hex(0x6b4ea8);
    /// The card tile (`#efe9fb`).
    pub const CARD_TILE: Rgba = Rgba::hex(0xefe9fb);
    /// The logo glow (`rgba(180,150,235,.55)`; .5 behind the recovery screen's logo).
    pub const GLOW: Rgba = Rgba::new(180, 150, 235, 0.55);
    /// Progress dots: the active one and the rest (`rgba(31,32,36,.16)`).
    pub const DOT_IDLE: Rgba = Rgba::new(31, 32, 36, 0.16);
    /// A setup row's icon chip when on: fill and glyph.
    pub const CHIP_ON: Rgba = Rgba::hex(0xd8efe1);
    pub const CHIP_ON_INK: Rgba = Rgba::hex(0x347a55);
    /// …and off.
    pub const CHIP_OFF: Rgba = Rgba::black(0.04);
    /// The card sheen under the pointer (`rgba(167,139,250,.18)`).
    pub const SHEEN: Rgba = Rgba::new(167, 139, 250, 0.18);
}

/// One ambient orb (ONB-02): size, colour, position as a fraction of the window, drift and
/// loop length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orb {
    pub size: f32,
    pub color: Rgba,
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
    pub seconds: f64,
}

pub const ORBS: [Orb; 3] = [
    Orb {
        size: 320.0,
        color: Rgba::hex(0xf6b9d2),
        x: 0.08,
        y: 0.16,
        dx: 40.0,
        dy: 30.0,
        seconds: 13.0,
    },
    Orb {
        size: 280.0,
        color: Rgba::hex(0xc3a9ef),
        x: 0.64,
        y: 0.08,
        dx: -36.0,
        dy: 44.0,
        seconds: 16.0,
    },
    Orb {
        size: 300.0,
        color: Rgba::hex(0xaac6f6),
        x: 0.70,
        y: 0.58,
        dx: 30.0,
        dy: -40.0,
        seconds: 15.0,
    },
];
/// Orbs draw at 24% through a 64 pt blur and grow to 1.12 mid-loop.
pub const ORB_OPACITY: f32 = 0.24;
pub const ORB_BLUR: f32 = 64.0;
pub const ORB_SCALE: f32 = 1.12;
/// The orb field drifts up to ±22 pt opposite the pointer (ONB-03).
pub const PARALLAX: f32 = 44.0;
/// The radial highlight: an 820 pt circle at (50%, 40%), fading out by 62%.
pub const HIGHLIGHT_RADIUS: f32 = 820.0;
pub const HIGHLIGHT_STOP: f32 = 0.62;

/// The beat column: at most 520 wide, `px-8`, `pt-14 pb-6`; the dots row below it is 64 tall.
pub const COLUMN_MAX_W: f32 = 520.0;
pub const COLUMN_PAD_X: f32 = 32.0;
pub const COLUMN_PAD_TOP: f32 = 56.0;
pub const COLUMN_PAD_BOTTOM: f32 = 24.0;
pub const DOTS_ROW: f32 = 64.0;
pub const DOT: f32 = 7.0;
pub const DOT_ACTIVE_W: f32 = 24.0;
pub const DOT_GAP: f32 = 8.0;
/// Skip / Quit sit 20 pt from the top right (`px-3 py-1.5`); Back 24 pt from the bottom left.
pub const CORNER: f32 = 20.0;
pub const BACK_CORNER: f32 = 24.0;
pub const SKIP_PAD_X: f32 = 12.0;
pub const SKIP_PAD_Y: f32 = 6.0;

/// The primary pill (ONB-12): `mt-8 px-6 py-3 gap-2`, its arrow 17 at stroke 2.5.
pub const PRIMARY_TOP: f32 = 32.0;
pub const PRIMARY_PAD_X: f32 = 24.0;
pub const PRIMARY_PAD_Y: f32 = 12.0;
pub const PRIMARY_GAP: f32 = 8.0;
pub const ARROW: (f32, f32) = (17.0, 2.5);

/// Hello's logo: 96 at radius 26 with a 176 glow; the recovery screen's is 80 at radius 22.
pub const LOGO: f32 = 96.0;
pub const LOGO_RADIUS: f32 = 26.0;
pub const LOGO_GLOW: f32 = 176.0;
pub const RECOVERY_LOGO: f32 = 80.0;
pub const RECOVERY_LOGO_RADIUS: f32 = 22.0;
pub const RECOVERY_LOGO_GLOW: f32 = 160.0;
/// The mark's box inside the logo tile (the SVG's own padding included).
pub const LOGO_MARK: f32 = 1.0;

/// Save beat inputs (ONB-14): 380 wide, `gap-2`, radius 12, `px-4 py-2.5`.
pub const INPUTS_W: f32 = 380.0;
pub const INPUTS_TOP: f32 = 24.0;
pub const INPUT_GAP: f32 = 8.0;
pub const INPUT_RADIUS: f32 = 12.0;
pub const INPUT_PAD_X: f32 = 16.0;
pub const INPUT_PAD_Y: f32 = 10.0;
pub const INPUT_FILL: Rgba = Rgba::white(0.8);
pub const INPUT_BORDER: Rgba = Rgba::black(0.08);
pub const INPUT_FOCUS_SCALE: f32 = 1.012;
/// The live preview's slot (`mt-4 h-[64px]`).
pub const PREVIEW_TOP: f32 = 16.0;
pub const PREVIEW_SLOT: f32 = 64.0;

/// The OnboardCard (ONB-16): 280 wide, radius 15, `p-3 gap-2.5`, a 36 tile at radius 10.
pub const CARD_W: f32 = 280.0;
pub const CARD_RADIUS: f32 = 15.0;
pub const CARD_PAD: f32 = 12.0;
pub const CARD_GAP: f32 = 10.0;
pub const CARD_TILE: f32 = 36.0;
pub const CARD_TILE_RADIUS: f32 = 10.0;
pub const CARD_ICON: (f32, f32) = (17.0, 2.0);
pub const CARD_BORDER: Rgba = Rgba::black(0.05);
/// The tilt reaches ±9° at the card's edges.
pub const CARD_TILT_DEG: f32 = 18.0;

/// The stamp (ONB-17 to ONB-21): a 48 badge with a 24 check, a 48 ring, 7 particles of 6 pt
/// flying 50 pt.
pub const STAMP: f32 = 48.0;
pub const STAMP_CHECK: (f32, f32) = (24.0, 3.2);
pub const PARTICLES: usize = 7;
pub const PARTICLE: f32 = 6.0;
pub const PARTICLE_FLY: f32 = 50.0;

/// Keycaps (ONB-23): 48 square or `px-5` wide, radius 12; "+" between them, `gap-2`.
pub const KEYCAP: f32 = 48.0;
pub const KEYCAP_WIDE_PAD_X: f32 = 20.0;
pub const KEYCAP_RADIUS: f32 = 12.0;
pub const KEYCAP_GAP: f32 = 8.0;
/// The ring around the keycaps on a summon: 20 pt out, radius 20, 2 pt.
pub const KEY_RING_OUT: f32 = 20.0;
pub const KEY_RING_RADIUS: f32 = 20.0;
/// Summon and Tray beats: headline `mt-7`, subtitle at most 400 wide, the card slot `mt-6`
/// 92 tall, the links `mt-7 gap-2.5`.
pub const HEADLINE_TOP: f32 = 28.0;
pub const SUBTITLE_TOP: f32 = 6.0;
pub const SUBTITLE_MAX_W: f32 = 400.0;
pub const TAGLINE_MAX_W: f32 = 360.0;
pub const SUMMONED_TOP: f32 = 24.0;
pub const SUMMONED_SLOT: f32 = 92.0;
pub const LINKS_TOP: f32 = 28.0;
pub const LINKS_GAP: f32 = 10.0;

/// Setup rows (ONB-30): `mt-6 gap-2.5`, radius 14, `px-4 py-3 gap-3`, a 36 chip at radius 10.
pub const SETUP_TOP: f32 = 24.0;
pub const SETUP_GAP: f32 = 10.0;
pub const SETUP_RADIUS: f32 = 14.0;
pub const SETUP_PAD_X: f32 = 16.0;
pub const SETUP_PAD_Y: f32 = 12.0;
pub const SETUP_ROW_GAP: f32 = 12.0;
pub const SETUP_FILL: Rgba = Rgba::white(0.7);
pub const SETUP_CHIP: f32 = 36.0;
pub const SETUP_ICON: (f32, f32) = (17.0, 2.0);
/// Enable (`px-3 py-1.5`) and the granted badge (24, check 13 at stroke 3.2).
pub const ENABLE_PAD_X: f32 = 12.0;
pub const ENABLE_PAD_Y: f32 = 6.0;
pub const GRANTED: f32 = 24.0;
pub const GRANTED_CHECK: (f32, f32) = (13.0, 3.2);
/// The "all systems go" bloom: 208 × 96.
pub const BLOOM: (f32, f32) = (208.0, 96.0);

/// Finish: an 80 hero with a 36 check; the LoopingCard's 32 badge, 10 pt out at the top right.
pub const HERO: f32 = 80.0;
pub const HERO_CHECK: (f32, f32) = (36.0, 2.5);
pub const HERO_RING_OUT: f32 = 16.0;
pub const FINISH_HEADLINE_TOP: f32 = 20.0;
pub const LOOP_TOP: f32 = 24.0;
pub const LOOP_BADGE: f32 = 32.0;
pub const LOOP_BADGE_OUT: f32 = 10.0;
pub const LOOP_CHECK: (f32, f32) = (17.0, 3.2);

/// Recovery screen: a 460 column; heading `mt-6`, copy `mt-2` at most 380; the field 48 tall
/// at radius 13, `mt-7`; the message line `mt-2.5`, at least 36 tall; Unlock 46 tall, at
/// least 150 wide, `mt-4`; the footnote `mt-8`, at most 360.
pub mod recovery {
    use crate::color::Rgba;

    pub const COLUMN_MAX_W: f32 = 460.0;
    pub const HEADING_TOP: f32 = 24.0;
    pub const COPY_TOP: f32 = 8.0;
    pub const COPY_MAX_W: f32 = 380.0;
    pub const FIELD_TOP: f32 = 28.0;
    pub const FIELD_H: f32 = 48.0;
    pub const FIELD_RADIUS: f32 = 13.0;
    pub const FIELD_FILL: Rgba = Rgba::white(0.9);
    pub const MESSAGE_TOP: f32 = 10.0;
    pub const MESSAGE_MIN_H: f32 = 36.0;
    pub const BUTTON_TOP: f32 = 16.0;
    pub const BUTTON_H: f32 = 46.0;
    pub const BUTTON_MIN_W: f32 = 150.0;
    pub const FOOT_TOP: f32 = 32.0;
    pub const FOOT_MAX_W: f32 = 360.0;
    /// The wrong-code shake: x through these offsets over 0.4 s.
    pub const SHAKE: [f32; 6] = [0.0, -6.0, 6.0, -4.0, 4.0, 0.0];
    pub const SHAKE_SECONDS: f64 = 0.4;
    /// After "Unlocked", restart onto the board this much later (0.3 s under reduced motion).
    pub const RESTART_AFTER: f64 = 0.9;
    pub const RESTART_AFTER_REDUCED: f64 = 0.3;
}

/// Text roles.
pub mod text {
    use super::*;

    /// Beat headlines: 24 extrabold, −0.03em.
    pub const HEADLINE: TextStyle =
        TextStyle::new(24.0, Weight::Extrabold).tracking(tracking::DISPLAY);
    /// "You're all set": 30 extrabold, −0.035em.
    pub const FINISH: TextStyle =
        TextStyle::new(30.0, Weight::Extrabold).tracking(tracking::DISPLAY_TIGHT);
    /// "Unlock your data": 26 extrabold, −0.04em.
    pub const RECOVERY_HEADING: TextStyle =
        TextStyle::new(26.0, Weight::Extrabold).tracking(tracking::DISPLAY_TIGHTEST);
    /// Hello's tagline: 14.5, relaxed.
    pub const TAGLINE: TextStyle =
        TextStyle::new(14.5, Weight::Regular).leading(LINE_HEIGHT_RELAXED);
    /// Beat subtitles: 13.5 (relaxed under the Summon and Tray headlines).
    pub const SUBTITLE: TextStyle = TextStyle::new(13.5, Weight::Regular);
    pub const SUBTITLE_RELAXED: TextStyle =
        TextStyle::new(13.5, Weight::Regular).leading(LINE_HEIGHT_RELAXED);
    /// The recovery screen's copy: 14, relaxed.
    pub const COPY: TextStyle = TextStyle::new(14.0, Weight::Regular).leading(LINE_HEIGHT_RELAXED);
    /// The primary pill: 14 bold.
    pub const PRIMARY: TextStyle = TextStyle::new(14.0, Weight::Bold);
    /// Skip, Quit, Back: 12 medium.
    pub const CORNER: TextStyle = TextStyle::new(12.0, Weight::Medium);
    /// "Skip for now": 12.5 medium; "Show me instead": 12.5 semibold.
    pub const LINK: TextStyle = TextStyle::new(12.5, Weight::Medium);
    pub const LINK_STRONG: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    /// Inputs: 14 (the name field medium).
    pub const INPUT: TextStyle = TextStyle::new(14.0, Weight::Regular);
    pub const INPUT_NAME: TextStyle = TextStyle::new(14.0, Weight::Medium);
    /// The card: name 13 bold −0.012em, value 11.5.
    pub const CARD_NAME: TextStyle =
        TextStyle::new(13.0, Weight::Bold).tracking(tracking::TIGHT_012);
    pub const CARD_VALUE: TextStyle = TextStyle::new(11.5, Weight::Regular);
    /// Keycaps: 15 bold; the "+": 20 bold.
    pub const KEYCAP: TextStyle = TextStyle::new(15.0, Weight::Bold);
    pub const KEY_PLUS: TextStyle = TextStyle::new(20.0, Weight::Bold);
    /// Setup rows: label 13.5 bold −0.01em, sub 11.5; Enable 11.5 semibold.
    pub const SETUP_LABEL: TextStyle = TextStyle::new(13.5, Weight::Bold).tracking(tracking::TIGHT);
    pub const SETUP_SUB: TextStyle = TextStyle::new(11.5, Weight::Regular);
    pub const ENABLE: TextStyle = TextStyle::new(11.5, Weight::Semibold);
    /// The recovery code field: 15 mono, +0.06em; its message line 12.5 (`leading-snug`).
    pub const CODE: TextStyle = TextStyle::new(15.0, Weight::Regular).tracking(0.06);
    pub const MESSAGE: TextStyle = TextStyle::new(12.5, Weight::Regular).leading(1.375);
    /// The recovery footnote: 12, relaxed.
    pub const FOOT: TextStyle = TextStyle::new(12.0, Weight::Regular).leading(LINE_HEIGHT_RELAXED);
}

/// The primary pill's shadow (`0 8px 24px -8px rgba(0,0,0,.55)`).
pub const PRIMARY_SHADOW: Shadow = &[layer(8.0, 24.0, -8.0, Rgba::black(0.55), false)];
/// The logo tile's (`0 22px 55px -18px rgba(0,0,0,.5)`).
pub const LOGO_SHADOW: Shadow = &[layer(22.0, 55.0, -18.0, Rgba::black(0.5), false)];
/// A focused input (`0 0 0 4px rgba(31,32,36,.07), 0 8px 22px -12px rgba(0,0,0,.28)`).
pub const INPUT_FOCUS: Shadow = &[
    layer(0.0, 0.0, 4.0, Rgba::new(31, 32, 36, 0.07), false),
    layer(8.0, 22.0, -12.0, Rgba::black(0.28), false),
];
/// The OnboardCard (`0 22px 46px -18px rgba(0,0,0,.42)`).
pub const CARD_SHADOW: Shadow = &[layer(22.0, 46.0, -18.0, Rgba::black(0.42), false)];
/// Keycaps (`0 3px 0 rgba(0,0,0,.08), 0 6px 16px -6px rgba(0,0,0,.35)`).
pub const KEYCAP_SHADOW: Shadow = &[
    layer(3.0, 0.0, 0.0, Rgba::black(0.08), false),
    layer(6.0, 16.0, -6.0, Rgba::black(0.35), false),
];
/// A setup row off (`inset 0 0 0 1px rgba(0,0,0,.05)`) and on (green ring and glow).
pub const SETUP_OFF: Shadow = &[layer(0.0, 0.0, 1.0, Rgba::black(0.05), true)];
pub const SETUP_ON: Shadow = &[
    layer(0.0, 0.0, 1.0, Rgba::new(63, 122, 87, 0.4), true),
    layer(12.0, 26.0, -12.0, Rgba::new(63, 122, 87, 0.55), false),
];
/// The stamp badge (`0 10px 22px -6px rgba(63,122,87,.75)`) and the loop badge's.
pub const STAMP_SHADOW: Shadow = &[layer(10.0, 22.0, -6.0, Rgba::new(63, 122, 87, 0.75), false)];
pub const LOOP_BADGE_SHADOW: Shadow = &[layer(8.0, 18.0, -5.0, Rgba::new(63, 122, 87, 0.7), false)];
/// The Finish hero (`0 20px 50px -16px rgba(0,0,0,.5)`).
pub const HERO_SHADOW: Shadow = &[layer(20.0, 50.0, -16.0, Rgba::black(0.5), false)];
/// The recovery field (`0 1px 2px rgba(0,0,0,.04)`).
pub const FIELD_SHADOW: Shadow = &[layer(1.0, 2.0, 0.0, Rgba::black(0.04), false)];

/// Beats, in order.
pub const BEATS: usize = 6;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_matches_onb_01() {
        // onb-01: the dots row is centred 568 pt down (1136 px at 2×) in the 600 pt window:
        // the 64 pt row sits on the window's bottom edge.
        assert!((600.0 - DOTS_ROW / 2.0 - 568.0).abs() < 1.0);
        // Six dots: one 24 wide, five 7 wide, 8 apart: 99 pt (350–449 pt in onb-01).
        let w = DOT_ACTIVE_W + 5.0 * DOT + 5.0 * DOT_GAP;
        assert_eq!(w, 99.0);
        assert_eq!(ORBS.len(), 3);
        assert_eq!(BEATS, 6);
    }

    #[test]
    fn the_palette_is_the_components() {
        assert_eq!(palette::SKIP.to_hex(), "#7c7689");
        assert_eq!(palette::QUIET.to_hex(), "#9a93a8");
        assert_eq!(palette::BACKDROP[1].1.to_hex(), "#faf8fe");
        assert_eq!(text::HEADLINE.tracking, -0.03);
        assert_eq!(recovery::SHAKE.iter().sum::<f32>(), 0.0);
        assert!(LOGO_SVG.contains("viewBox=\"0 0 1920 1920\""));
        assert_eq!(SETUP_ON.len(), 2);
    }
}
