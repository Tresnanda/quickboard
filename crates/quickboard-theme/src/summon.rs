//! The Summon panel's own tokens: the literal sizes, type and surfaces of
//! `src/components/SummonPanel.tsx` (catalog SUM-07 to SUM-25) that the
//! shared scales don't already name. Shared ones (`radius::SUMMON_CARD`,
//! `shadow::SUMMON_*`, `space::SUMMON_*`, `typography::role::SUMMON_INPUT`,
//! `KBD`, `CHIP`, `CAPS_LABEL`) stay where they are.

use crate::color::Rgba;
use crate::shadow::{Shadow, ShadowLayer};
use crate::typography::{tracking, TextStyle, Weight};

/// Search row, section label and footer side padding (`px-[18px]`).
pub const PAD_X: f32 = 18.0;
/// Chip row side padding (`px-[14px]`), top (`pt-2`) and bottom (`pb-0.5`).
pub const CHIPS_PAD_X: f32 = 14.0;
pub const CHIPS_PAD_TOP: f32 = 8.0;
pub const CHIPS_PAD_BOTTOM: f32 = 2.0;
/// Search row gap between icon, field and Kbd (`gap-3`).
pub const SEARCH_GAP: f32 = 12.0;
/// Section label padding (`pt-2.5 pb-0.5`).
pub const LABEL_PAD_TOP: f32 = 10.0;
pub const LABEL_PAD_BOTTOM: f32 = 2.0;
/// Results list padding (`px-2 pb-2`).
pub const LIST_PAD: f32 = 8.0;
/// Result row padding (`px-2.5 py-2.5`), icon-to-text gap (`gap-3`), and
/// the 1 pt between title and meta (`mt-px`).
pub const ROW_PAD: f32 = 10.0;
pub const ROW_GAP: f32 = 12.0;
pub const ROW_META_GAP: f32 = 1.0;
/// The save button is a little taller (`py-3`).
pub const SAVE_PAD_Y: f32 = 12.0;
/// "Recent copies" label padding (`px-2.5 pb-1 pt-2`).
pub const COPIES_PAD_X: f32 = 10.0;
pub const COPIES_PAD_TOP: f32 = 8.0;
pub const COPIES_PAD_BOTTOM: f32 = 4.0;
/// Active-row hint: right padding (`pr-1`), gap (`gap-1.5`), clip hint max width.
pub const HINT_PAD_RIGHT: f32 = 4.0;
pub const HINT_GAP: f32 = 6.0;
pub const HINT_MAX_W: f32 = 170.0;
/// Footer padding (`py-2.5`) and gap between hints (`gap-2.5`); each hint's
/// Kbd-to-word gap (`gap-1.5`).
pub const FOOTER_PAD_Y: f32 = 10.0;
pub const FOOTER_GAP: f32 = 10.0;
pub const FOOTER_HINT_GAP: f32 = 6.0;
/// Footer dot separator.
pub const DOT: f32 = 3.0;
/// Kbd caps: 18 tall, at least 18 wide, `px-1`, 1 pt border.
pub const KBD_H: f32 = 18.0;
pub const KBD_PAD_X: f32 = 4.0;
/// The flash's check badge and its gap to the text (`gap-1.5`).
pub const FLASH_BADGE: f32 = 16.0;
pub const FLASH_GAP: f32 = 6.0;
/// Environment back pill padding (`pl-1.5 pr-2.5`) and chevron gap (`gap-0.5`).
pub const BACK_PAD_LEFT: f32 = 6.0;
pub const BACK_GAP: f32 = 2.0;

/// Icon sizes and the lucide stroke widths they were drawn with.
pub mod icon {
    /// Search glyph (18, stroke 2.1).
    pub const SEARCH: (f32, f32) = (18.0, 2.1);
    /// Result tile glyph (19, stroke 1.9).
    pub const ROW: (f32, f32) = (19.0, 1.9);
    /// Hint glyphs: ↵ and the clipboard (12, lucide default 2).
    pub const HINT: (f32, f32) = (12.0, 2.0);
    /// Save tile plus (16, stroke 2.4).
    pub const PLUS: (f32, f32) = (16.0, 2.4);
    /// Footer drop glyph (11, stroke 2.2).
    pub const DROP: (f32, f32) = (11.0, 2.2);
    /// Flash badge check (10, stroke 3).
    pub const CHECK: (f32, f32) = (10.0, 3.0);
    /// Back pill chevron (13, lucide default 2).
    pub const BACK: (f32, f32) = (13.0, 2.0);
}

/// Text roles.
pub mod text {
    use super::*;

    /// Row title: 14 semibold, −0.01em.
    pub const ROW_TITLE: TextStyle =
        TextStyle::new(14.0, Weight::Semibold).tracking(tracking::TIGHT);
    /// Row meta ("Work · Engineering"): 11.5 regular.
    pub const ROW_META: TextStyle = TextStyle::new(11.5, Weight::Regular);
    /// Active-row hint ("↵ paste"): 11 medium.
    pub const HINT: TextStyle = TextStyle::new(11.0, Weight::Medium);
    /// "Recent copies": 10 bold uppercase, +0.07em.
    pub const COPIES_LABEL: TextStyle =
        TextStyle::new(10.0, Weight::Bold).tracking(tracking::CAPS_MAX);
    /// Footer hints: 11 regular.
    pub const FOOTER: TextStyle = TextStyle::new(11.0, Weight::Regular);
    /// Footer message: 11 semibold.
    pub const FLASH: TextStyle = TextStyle::new(11.0, Weight::Semibold);
}

/// Footer surface: `bg-black/[0.012]` and `border-t border-black/[0.05]`.
pub const FOOTER_FILL: Rgba = Rgba::black(0.012);
pub const FOOTER_BORDER: Rgba = Rgba::black(0.05);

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

/// The ink save tile's top highlight (`inset 0 1px 0 rgba(255,255,255,0.18)`).
pub const INK_TILE: Shadow = &[layer(1.0, 0.0, 0.0, Rgba::white(0.18), true)];
/// An image thumbnail tile: inset highlight, a soft drop and an inset
/// hairline ring (`ring-1 ring-inset ring-black/[0.05]`).
pub const THUMB: Shadow = &[
    layer(1.0, 0.0, 0.0, Rgba::white(0.5), true),
    layer(1.0, 2.0, 0.0, Rgba::black(0.05), false),
    layer(0.0, 0.0, 1.0, Rgba::black(0.05), true),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_list_add_up_to_the_reference() {
        // sum-01: rows are 59 pt tall (118 px at 2×): padding plus a 14 pt title
        // line, the 1 pt gap and an 11.5 pt meta line, both at line height 1.5.
        let row =
            2.0 * ROW_PAD + text::ROW_TITLE.line_height + ROW_META_GAP + text::ROW_META.line_height;
        assert!((row - 59.25).abs() < 1e-3, "{row}");
        // The search row is the 58 pt input; the footer is 10 + 18 (Kbd) + 10.
        assert_eq!(crate::space::SUMMON_INPUT_HEIGHT, 58.0);
        assert_eq!(2.0 * FOOTER_PAD_Y + KBD_H, 38.0);
    }

    #[test]
    fn surfaces_are_the_catalogs() {
        assert_eq!(FOOTER_FILL.a, 0.012);
        assert_eq!(FOOTER_BORDER.a, 0.05);
        assert_eq!(INK_TILE[0].color.a, 0.18);
        assert!(THUMB.iter().filter(|l| l.inset).count() == 2);
        assert_eq!(text::COPIES_LABEL.tracking, 0.07);
        // Key caps are `<kbd>`: preflight's monospace stack, system mono first.
        assert!(crate::typography::MONO.starts_with("ui-monospace, SFMono-Regular"));
    }
}
