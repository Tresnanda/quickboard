//! Settings' own tokens: the literal sizes, type and surfaces of `src/routes/Settings.tsx`
//! (catalog SET-01 to SET-14), its confirm dialog (`ConfirmDialog.tsx`, SHT-42/43), the
//! Launch environment select (`Select.tsx`), toasts (`Toast.tsx`) and the recovery key dialog
//! (`RecoveryKeyDialog.tsx`). Shared values (`radius::CARD`, `shadow::SM`, `color::HAIR`) stay
//! where they are.
//!
//! The one switch (`switch`) replaces v0.2.5's three: 44 × 24 with an 18 pt knob, the
//! canonical `TOGGLE` geometry (catalog Surprises, `docs/design/motion.md`).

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

/// The page: the drag strip on top (`h-7`), side padding (`px-7`), `pt-1`, `pb-10`.
pub const DRAG_STRIP: f32 = 28.0;
pub const PAGE_PAD_X: f32 = 28.0;
pub const PAGE_PAD_TOP: f32 = 4.0;
pub const PAGE_PAD_BOTTOM: f32 = 40.0;
/// Every block is at most this wide (`max-w-[540px]`).
pub const MAX_W: f32 = 540.0;
/// Subtitle under the title (`mt-0.5`).
pub const SUBTITLE_GAP: f32 = 2.0;

/// Profile card: `mt-5`, `p-3`, `gap-3`; avatar 42 at radius 12.
pub const PROFILE_TOP: f32 = 20.0;
pub const PROFILE_PAD: f32 = 12.0;
pub const PROFILE_GAP: f32 = 12.0;
pub const AVATAR: f32 = 42.0;
pub const AVATAR_RADIUS: f32 = 12.0;
/// Hover fill of the profile card (SET-01).
pub const PROFILE_HOVER: Rgba = Rgba::hex(0xfafafc);

/// Stat tiles: `mt-4`, three columns `gap-3`, `p-4`.
pub const STATS_TOP: f32 = 16.0;
pub const STATS_GAP: f32 = 12.0;
pub const STAT_PAD: f32 = 16.0;

/// Sections: `mt-5`; the title `mb-2 px-1`.
pub const SECTION_TOP: f32 = 20.0;
pub const SECTION_TITLE_GAP: f32 = 8.0;
pub const SECTION_TITLE_PAD_X: f32 = 4.0;

/// Rows: `px-4 py-3 gap-4`; the hint sits `mt-0.5` under the label.
pub const ROW_PAD_X: f32 = 16.0;
pub const ROW_PAD_Y: f32 = 12.0;
pub const ROW_GAP: f32 = 16.0;
pub const HINT_GAP: f32 = 2.0;
/// Status lines under Updates (`px-4 py-2.5`).
pub const STATUS_PAD_Y: f32 = 10.0;
/// The Security info row's icon chip (32, radius 10) and its gap.
pub const INFO_CHIP: f32 = 32.0;
pub const INFO_CHIP_RADIUS: f32 = 10.0;
pub const INFO_GAP: f32 = 12.0;

/// Buttons in rows: 32 tall, radius 9, `px-3`, `gap-1.5`.
pub const BUTTON_H: f32 = 32.0;
pub const BUTTON_RADIUS: f32 = 9.0;
pub const BUTTON_PAD_X: f32 = 12.0;
pub const BUTTON_GAP: f32 = 6.0;
/// Export / Import keep a minimum width across their phases.
pub const BACKUP_MIN_W: f32 = 112.0;

/// Segmented control: track `p-0.5` radius 9, segments `px-2.5 py-1` radius 7.
pub const SEG_PAD: f32 = 2.0;
pub const SEG_RADIUS: f32 = 9.0;
pub const SEG_ITEM_RADIUS: f32 = 7.0;
pub const SEG_ITEM_PAD_X: f32 = 10.0;
pub const SEG_ITEM_PAD_Y: f32 = 4.0;
pub const SEG_TRACK: Rgba = Rgba::hex(0xeeeef2);

/// The one switch (canonical `TOGGLE`): 44 × 24, an 18 pt knob 3 pt in.
pub mod switch {
    use crate::color::Rgba;

    pub const W: f32 = 44.0;
    pub const H: f32 = 24.0;
    pub const KNOB: f32 = 18.0;
    pub const INSET: f32 = 3.0;
    /// Knob travel: from `INSET` to `W - INSET - KNOB`.
    pub const TRAVEL: f32 = W - 2.0 * INSET - KNOB;
    /// Off track (Settings' `#d8d8de`; onboarding's black/14% reads the same on its backdrop).
    pub const OFF: Rgba = Rgba::hex(0xd8d8de);
    /// On track in Settings: ink. Onboarding's rows turn green ([`crate::color::literal::SUCCESS_INK`]).
    pub const ON: Rgba = crate::color::INK;
}

/// Launch environment select (`Select.tsx`): trigger 34 tall, at least 160 wide, radius 10,
/// `px-2.5 gap-2`, fill `#fafafc`; menu 5 pt below, radius 12, `p-1`, at most 220 tall;
/// options radius 8, `px-2.5 py-[7px]`.
pub mod select {
    use crate::color::Rgba;

    pub const H: f32 = 34.0;
    pub const MIN_W: f32 = 160.0;
    pub const RADIUS: f32 = 10.0;
    pub const PAD_X: f32 = 10.0;
    pub const GAP: f32 = 8.0;
    pub const FILL: Rgba = Rgba::hex(0xfafafc);
    pub const MENU_GAP: f32 = 5.0;
    pub const MENU_RADIUS: f32 = 12.0;
    pub const MENU_PAD: f32 = 4.0;
    pub const MENU_MAX_H: f32 = 220.0;
    pub const OPTION_RADIUS: f32 = 8.0;
    pub const OPTION_PAD_X: f32 = 10.0;
    pub const OPTION_PAD_Y: f32 = 7.0;
}

/// Confirm dialog (SHT-42/43): 360 wide, radius 20, `p-5`; buttons 38 tall, radius 11, `px-4`.
pub mod confirm {
    pub const W: f32 = 360.0;
    pub const RADIUS: f32 = 20.0;
    pub const PAD: f32 = 20.0;
    pub const MESSAGE_GAP: f32 = 6.0;
    pub const BUTTONS_TOP: f32 = 20.0;
    pub const BUTTONS_GAP: f32 = 8.0;
    pub const BUTTON_H: f32 = 38.0;
    pub const BUTTON_RADIUS: f32 = 11.0;
    pub const BUTTON_PAD_X: f32 = 16.0;
    /// The scrim's backdrop blur (`backdrop-blur-[3px]`).
    pub const SCRIM_BLUR: f32 = 3.0;
}

/// The recovery key dialog: 420 wide; header chip 32; the code grid of four columns.
pub mod key_dialog {
    use crate::color::Rgba;

    pub const W: f32 = 420.0;
    pub const CHIP: f32 = 32.0;
    pub const CHIP_FILL: Rgba = Rgba::hex(0xefeaf6);
    pub const CHIP_INK: Rgba = Rgba::hex(0x6b5ca8);
    pub const HEADER_GAP: f32 = 10.0;
    pub const DESC_GAP: f32 = 8.0;
    pub const GRID_TOP: f32 = 16.0;
    pub const GRID_GAP: f32 = 6.0;
    pub const GRID_PAD: f32 = 12.0;
    pub const GRID_RADIUS: f32 = 14.0;
    pub const GRID_FILL: Rgba = Rgba::hex(0xfafafc);
    pub const CELL_RADIUS: f32 = 8.0;
    pub const CELL_PAD_Y: f32 = 6.0;
    pub const CHECK_TOP: f32 = 16.0;
    pub const CHECKBOX: f32 = 16.0;
    /// Each group rises in 0.08 s + 0.03 s · i after the card.
    pub const GROUP_DELAY: f64 = 0.08;
    pub const GROUP_STAGGER: f64 = 0.03;
}

/// Toasts (`Toast.tsx`): a pill 20 pt above the bottom, `px-4 py-2 gap-2.5`, stacked `gap-2`.
pub mod toast {
    use crate::color::Rgba;

    pub const BOTTOM: f32 = 20.0;
    pub const PAD_X: f32 = 16.0;
    pub const PAD_Y: f32 = 8.0;
    pub const GAP: f32 = 10.0;
    pub const STACK_GAP: f32 = 8.0;
    pub const BORDER: Rgba = Rgba::black(0.06);
}

/// Colours of the page's literal states.
pub mod tone {
    use crate::color::Rgba;

    /// The Security info chip (`bg-[#e6f2ea] text-[#3f7a57]`).
    pub const INFO_CHIP: Rgba = Rgba::hex(0xe6f2ea);
    /// Clear… (`border-[#f0d9dd] bg-[#fbf2f3] text-[#b4424f]`).
    pub const DANGER_BORDER: Rgba = Rgba::hex(0xf0d9dd);
    pub const DANGER_FILL: Rgba = Rgba::hex(0xfbf2f3);
    /// A backup button's done state (`border-[#cfe6d8] bg-[#e9f4ee] text-[#3f7a57]`).
    pub const DONE_BORDER: Rgba = Rgba::hex(0xcfe6d8);
    pub const DONE_FILL: Rgba = Rgba::hex(0xe9f4ee);
    /// The recovery key row's arrival tint (`bg-[#f4f0fb]`).
    pub const HIGHLIGHT: Rgba = Rgba::hex(0xf4f0fb);
    /// The select's chosen option and hovered option.
    pub const OPTION_ACTIVE: Rgba = Rgba::hex(0xf1f1f5);
    pub const OPTION_HOVER: Rgba = Rgba::hex(0xf6f6f9);
}

/// Icon sizes and the lucide stroke widths they were drawn with.
pub mod icon {
    /// Row button glyphs (Download, Upload, Trash: 14, default stroke 2).
    pub const BUTTON: (f32, f32) = (14.0, 2.0);
    /// Refresh and key glyphs (13).
    pub const SMALL: (f32, f32) = (13.0, 2.0);
    /// The done check (14, stroke 2.6).
    pub const CHECK: (f32, f32) = (14.0, 2.6);
    /// The Security shield (16).
    pub const INFO: (f32, f32) = (16.0, 2.0);
    /// The select chevron (14) and option check (13).
    pub const CHEVRON: (f32, f32) = (14.0, 2.0);
    pub const OPTION_CHECK: (f32, f32) = (13.0, 2.0);
    /// The key dialog's chip glyph (16).
    pub const KEY: (f32, f32) = (16.0, 2.0);
    /// Toast icons (14, stroke 2.6 for the check, 2.2 for the bin).
    pub const TOAST: (f32, f32) = (14.0, 2.6);
}

/// Text roles.
pub mod text {
    use super::*;

    /// "Settings": 18 extrabold, −0.03em.
    pub const TITLE: TextStyle =
        TextStyle::new(18.0, Weight::Extrabold).tracking(tracking::DISPLAY);
    /// "Everything stays local on this Mac.", row hints, stat labels: 11.5 regular.
    pub const SMALL: TextStyle = TextStyle::new(11.5, Weight::Regular);
    /// Profile name: 14 bold.
    pub const NAME: TextStyle = TextStyle::new(14.0, Weight::Bold);
    /// Profile "Edit", row buttons: 12 semibold.
    pub const BUTTON: TextStyle = TextStyle::new(12.0, Weight::Semibold);
    /// Stat values: 22 extrabold, −0.03em.
    pub const STAT: TextStyle = TextStyle::new(22.0, Weight::Extrabold).tracking(tracking::DISPLAY);
    /// Section titles: 11 bold uppercase, +0.06em.
    pub const SECTION: TextStyle = TextStyle::new(11.0, Weight::Bold).tracking(tracking::CAPS);
    /// Row labels: 13 semibold.
    pub const LABEL: TextStyle = TextStyle::new(13.0, Weight::Semibold);
    /// Segments: 11.5 semibold.
    pub const SEGMENT: TextStyle = TextStyle::new(11.5, Weight::Semibold);
    /// The select: 12.5 medium trigger, 12.5 options (semibold when chosen).
    pub const SELECT: TextStyle = TextStyle::new(12.5, Weight::Medium);
    pub const OPTION: TextStyle = TextStyle::new(12.5, Weight::Regular);
    pub const OPTION_CHOSEN: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    /// Dialog titles: 15 extrabold, −0.02em.
    pub const DIALOG_TITLE: TextStyle =
        TextStyle::new(15.0, Weight::Extrabold).tracking(tracking::TIGHTER);
    /// Dialog bodies: 12.5, relaxed.
    pub const DIALOG_BODY: TextStyle =
        TextStyle::new(12.5, Weight::Regular).leading(LINE_HEIGHT_RELAXED);
    /// Dialog buttons and toasts: 12.5 semibold.
    pub const DIALOG_BUTTON: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    /// A recovery code group: 14 semibold mono, +0.08em.
    pub const CODE: TextStyle = TextStyle::new(14.0, Weight::Semibold).tracking(0.08);
}

/// The recovery key row's arrival tint fades out over 0.7 s after 1.6 s.
pub const HIGHLIGHT_HOLD: f64 = 1.6;
pub const HIGHLIGHT_FADE: f64 = 0.7;

/// The switch knob's `shadow-sm`.
pub const KNOB_SHADOW: Shadow = &[layer(1.0, 2.0, 0.0, Rgba::black(0.04), false)];
/// A code group's `shadow-[0_1px_2px_rgba(0,0,0,0.05)]`.
pub const CODE_CELL_SHADOW: Shadow = &[layer(1.0, 2.0, 0.0, Rgba::black(0.05), false)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_add_up_to_the_reference() {
        // set-01: a toggle row is 63.5 pt from divider to divider (127 px at 2×): padding, a
        // 13 pt label line, the 2 pt gap and an 11.5 pt hint line at line height 1.5, plus the
        // 1 pt divider.
        let row = 2.0 * ROW_PAD_Y + text::LABEL.line_height + HINT_GAP + text::SMALL.line_height;
        assert!((row + 1.0 - 63.75).abs() < 0.3, "{row}");
        // The switch fits the row's right edge and its knob travels 20 pt.
        assert_eq!(switch::TRAVEL, 20.0);
        const { assert!(switch::H <= text::LABEL.line_height + HINT_GAP + text::SMALL.line_height) };
    }

    #[test]
    fn surfaces_are_the_sources() {
        assert_eq!(SEG_TRACK.to_hex(), "#eeeef2");
        assert_eq!(tone::DANGER_FILL.to_hex(), "#fbf2f3");
        assert_eq!(tone::DONE_BORDER.to_hex(), "#cfe6d8");
        assert_eq!(switch::OFF.to_hex(), "#d8d8de");
        assert_eq!(select::MENU_MAX_H, 220.0);
        assert_eq!(confirm::W, 360.0);
        assert_eq!(text::SECTION.tracking, 0.06);
        assert!((text::DIALOG_BODY.line_height - 12.5 * 1.625).abs() < 1e-4);
    }
}
