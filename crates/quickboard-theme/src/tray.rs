//! The Tray's own tokens: the literal sizes, type and surfaces of
//! `src/components/TrayDock.tsx`, `CommitSheet.tsx` and `TrayNudge.tsx`
//! (catalog TRY-01 to TRY-74, CMT-01 to CMT-11) that the shared scales don't
//! already name. Shared ones (`radius::SHELL`, `shadow::TRAY_CARD`,
//! `color::literal::TRAY_CARD`, `TRAY_ROW_SELECTED`, `space::TRAY_TILE`,
//! `TRAY_CLIP_TILE`) stay where they are.
//!
//! Two of the TS colours don't render as written, and the tokens keep what
//! the app shows (the reference screens): Tailwind 3 can't put an opacity
//! modifier on an arbitrary `var()` colour, so `ring-[var(--ink)]/30` (the
//! lane input) falls back to Tailwind's default ring, blue-500 at 50 %, and
//! `border-[var(--ink)]/45` (the drop overlay) to the default border colour.

use crate::color::Rgba;
use crate::shadow::{Shadow, ShadowLayer};
use crate::typography::{tracking, TextStyle, Weight};

/// The card's distance from the window edge (`p-5`).
pub const CARD_INSET: f32 = 20.0;

/// Header row: `px-2.5 pt-2.5 pb-1.5`, `gap-1.5`.
pub const HEADER_PAD_X: f32 = 10.0;
pub const HEADER_PAD_TOP: f32 = 10.0;
pub const HEADER_PAD_BOTTOM: f32 = 6.0;
pub const HEADER_GAP: f32 = 6.0;
/// The right-hand buttons: `gap-1 pl-1`.
pub const HEADER_TOOLS_GAP: f32 = 4.0;
/// The tab track: `rounded-[10px] bg-black/[0.05] p-[3px]`, `gap-0.5`.
pub const TRACK_RADIUS: f32 = 10.0;
pub const TRACK_PAD: f32 = 3.0;
pub const TRACK_GAP: f32 = 2.0;
pub const TRACK_FILL: Rgba = Rgba::black(0.05);
/// A tab: `rounded-[8px] px-2 py-1`, label `gap-1.5`.
pub const TAB_RADIUS: f32 = 8.0;
pub const TAB_PAD_X: f32 = 8.0;
pub const TAB_PAD_Y: f32 = 4.0;
pub const TAB_GAP: f32 = 6.0;
/// The count badge: 15 tall, at least 15 wide, `px-1`.
pub const BADGE: f32 = 15.0;
pub const BADGE_PAD_X: f32 = 4.0;
pub const BADGE_FILL_ACTIVE: Rgba = Rgba::black(0.07);
pub const BADGE_FILL: Rgba = Rgba::black(0.05);
/// Header buttons (select all, close): 24 pt; select all `rounded-[7px]`.
pub const HEADER_BUTTON: f32 = 24.0;
pub const BUTTON_RADIUS: f32 = 7.0;
/// The hairline under the header: `mx-3 h-px bg-black/[0.06]`.
pub const DIVIDER_INSET: f32 = 12.0;
pub const DIVIDER: Rgba = Rgba::black(0.06);

/// Sub-bars (lanes, clipboard search, board controls): `px-2.5 pb-1.5`, the
/// search and board bars also `pt-1`; chips `gap-1`.
pub const BAR_PAD_X: f32 = 10.0;
pub const BAR_PAD_BOTTOM: f32 = 6.0;
pub const BAR_PAD_TOP: f32 = 4.0;
pub const CHIP_GAP: f32 = 4.0;
/// Lane and filter chips: `rounded-full px-2.5 py-1`, `gap-1`.
pub const CHIP_PAD_X: f32 = 10.0;
pub const CHIP_PAD_Y: f32 = 4.0;
pub const CHIP_INNER_GAP: f32 = 4.0;
/// Label caps: lane chips `max-w-[96px]`, filter chips `max-w-[110px]`.
pub const LANE_LABEL_MAX: f32 = 96.0;
pub const CAT_LABEL_MAX: f32 = 110.0;
pub const CHIP_FILL: Rgba = Rgba::black(0.05);
pub const CHIP_HOVER: Rgba = Rgba::black(0.08);
/// The count on an active chip (`text-white/55`).
pub const CHIP_COUNT_ACTIVE: Rgba = Rgba::white(0.55);
/// The active lane's ⋯ button: 18 pt, `ml-1`, chip `pr-1`.
pub const LANE_DOTS: f32 = 18.0;
pub const LANE_DOTS_GAP: f32 = 4.0;
pub const LANE_MANAGE_PAD_RIGHT: f32 = 4.0;
pub const LANE_DOTS_INK: Rgba = Rgba::white(0.7);
pub const LANE_DOTS_HOVER: Rgba = Rgba::white(0.15);
/// The new-lane "+": 26 pt circle.
pub const LANE_ADD: f32 = 26.0;
/// The lane name input: `rounded-full bg-white px-2 py-0.5`, field 88 wide,
/// an 18 pt confirm button, `gap-1`.
pub const LANE_INPUT_PAD_X: f32 = 8.0;
pub const LANE_INPUT_PAD_Y: f32 = 2.0;
pub const LANE_INPUT_W: f32 = 88.0;
pub const LANE_INPUT_RING: Rgba = Rgba::new(59, 130, 246, 0.5);

/// Clipboard search field: 30 tall, `rounded-[10px] bg-black/[0.05] px-2.5`,
/// `gap-2`; the chips sit `mt-1` under it.
pub const SEARCH_H: f32 = 30.0;
pub const SEARCH_RADIUS: f32 = 10.0;
pub const SEARCH_PAD_X: f32 = 10.0;
pub const SEARCH_GAP: f32 = 8.0;
pub const SEARCH_CHIPS_GAP: f32 = 4.0;
/// Board environment picker: `rounded-[9px] px-2.5 py-1.5`, label `max-w-[100px]`.
pub const ENV_PICKER_PAD_X: f32 = 10.0;
pub const ENV_PICKER_PAD_Y: f32 = 6.0;
pub const ENV_PICKER_RADIUS: f32 = 9.0;
pub const ENV_LABEL_MAX: f32 = 100.0;

/// The list's padding (`p-1.5`).
pub const LIST_PAD: f32 = 6.0;
/// A Shelf or Board row: `rounded-[12px] py-2.5 pl-1.5 pr-2`, `gap-2.5`.
pub const ROW_RADIUS: f32 = 12.0;
pub const ROW_PAD_Y: f32 = 10.0;
pub const ROW_PAD_LEFT: f32 = 6.0;
pub const ROW_PAD_RIGHT: f32 = 8.0;
pub const ROW_GAP: f32 = 10.0;
pub const ROW_HOVER: Rgba = Rgba::black(0.04);
/// The checkbox's hit area (`h-6 w-5`) and box (17 pt, `rounded-[6px]`).
pub const CHECK_HIT_W: f32 = 20.0;
pub const CHECK_HIT_H: f32 = 24.0;
pub const CHECK_BOX: f32 = 17.0;
pub const CHECK_RADIUS: f32 = 6.0;
pub const CHECK_BORDER: f32 = 1.5;
pub const CHECK_BORDER_COLOR: Rgba = Rgba::black(0.25);
pub const CHECK_FILL: Rgba = Rgba::white(0.6);
/// Tile corner (`rounded-[9px]`) and the thumbnail's inset ring.
pub const TILE_RADIUS: f32 = 9.0;
pub const THUMB_RING: Rgba = Rgba::black(0.07);
/// The meta line's gap to its lock glyph (`gap-1`).
pub const META_GAP: f32 = 4.0;
/// Row action buttons: 24 pt, `rounded-[7px]`, `gap-0.5`; hover `black/[0.06]`.
pub const ACTION: f32 = 24.0;
pub const ACTION_GAP: f32 = 2.0;
pub const ACTION_HOVER: Rgba = Rgba::black(0.06);
/// The per-row Move button: 32 × 24, `bg-black/[0.05]`, glyph gap `gap-0.5`.
pub const MOVE_W: f32 = 32.0;
pub const MOVE_GLYPH_GAP: f32 = 2.0;
/// The paste flash: `bg-[#5fae84]/14 ring-inset ring-[#5fae84]/45`, `rounded-[11px]`.
pub const FLASH_FILL: Rgba = Rgba::new(0x5f, 0xae, 0x84, 0.14);
pub const FLASH_RING: Rgba = Rgba::new(0x5f, 0xae, 0x84, 0.45);
pub const FLASH_RADIUS: f32 = 11.0;
/// How long a paste flash lasts (`flashId` clears at 950 ms).
pub const FLASH_SECONDS: f64 = 0.95;
/// The check badge that replaces a pasted row's actions: 20 pt.
pub const PASTED_BADGE: f32 = 20.0;

/// A clip row: `rounded-[11px] p-2`, `gap-2`; its tile `rounded-[7px]` with
/// `ring-inset ring-black/[0.04]`.
pub const CLIP_RADIUS: f32 = 11.0;
pub const CLIP_PAD: f32 = 8.0;
pub const CLIP_GAP: f32 = 8.0;
pub const CLIP_TILE_RADIUS: f32 = 7.0;
pub const CLIP_TILE_RING: Rgba = Rgba::black(0.04);

/// Empty states: `px-5`, `gap-1.5` (the clipboard-off state `gap-2`), 24 pt icon.
pub const EMPTY_PAD_X: f32 = 20.0;
pub const EMPTY_GAP: f32 = 6.0;
pub const EMPTY_OFF_GAP: f32 = 8.0;
pub const EMPTY_ICON: f32 = 24.0;
/// The bob's travel (`y: [0, −5, 0]`).
pub const EMPTY_BOB: f32 = 5.0;
/// "Turn on": `mt-1 rounded-full px-3 py-1.5`, `gap-1.5`.
pub const TURN_ON_PAD_X: f32 = 12.0;
pub const TURN_ON_PAD_Y: f32 = 6.0;
pub const TURN_ON_GAP: f32 = 6.0;

/// Footers: `border-t border-black/[0.06] px-2.5 py-2`, `gap-2`.
pub const FOOTER_PAD_X: f32 = 10.0;
pub const FOOTER_PAD_Y: f32 = 8.0;
pub const FOOTER_GAP: f32 = 8.0;
pub const FOOTER_BORDER: Rgba = Rgba::black(0.06);
/// Footer buttons: `rounded-[9px] px-2.5 py-1.5` (Move `px-2`), `gap-1.5`
/// (Move `gap-1`); hover `black/5%`.
pub const FOOTER_BUTTON_RADIUS: f32 = 9.0;
pub const FOOTER_BUTTON_PAD_X: f32 = 10.0;
pub const FOOTER_MOVE_PAD_X: f32 = 8.0;
pub const FOOTER_BUTTON_PAD_Y: f32 = 6.0;
pub const FOOTER_BUTTON_GAP: f32 = 6.0;
pub const FOOTER_MOVE_GAP: f32 = 4.0;
pub const FOOTER_HOVER: Rgba = Rgba::black(0.05);

/// Menus and popovers: `rounded-[11px] border-black/[0.08] bg-white p-1`;
/// items `rounded-[8px] py-1.5`, `px-2` (footer popovers, row Move) or
/// `px-2.5` (lane options, environments), `gap-2`; the footer popovers'
/// header `px-2 pb-1 pt-0.5`.
pub const MENU_RADIUS: f32 = 11.0;
pub const MENU_PAD: f32 = 4.0;
pub const MENU_BORDER: Rgba = Rgba::black(0.08);
pub const MENU_ITEM_RADIUS: f32 = 8.0;
pub const MENU_ITEM_PAD_Y: f32 = 6.0;
pub const MENU_ITEM_PAD_X: f32 = 8.0;
pub const MENU_ITEM_PAD_X_WIDE: f32 = 10.0;
pub const MENU_ITEM_GAP: f32 = 8.0;
pub const MENU_ITEM_HOVER: Rgba = Rgba::black(0.05);
pub const MENU_DANGER_HOVER: Rgba = Rgba::new(0xb4, 0x42, 0x4f, 0.08);
pub const MENU_HEADER_PAD_X: f32 = 8.0;
pub const MENU_HEADER_PAD_TOP: f32 = 2.0;
pub const MENU_HEADER_PAD_BOTTOM: f32 = 4.0;
/// Menu widths: lane options 140, footer popovers 150, environments 160,
/// row Move 146; heights capped at 190 (footer Move), 220 (environments),
/// 150 (row Move).
pub const LANE_MENU_MIN_W: f32 = 140.0;
pub const POPOVER_MIN_W: f32 = 150.0;
pub const ENV_MENU_MIN_W: f32 = 160.0;
pub const ROW_MENU_MIN_W: f32 = 146.0;
pub const POPOVER_MAX_H: f32 = 190.0;
pub const ENV_MENU_MAX_H: f32 = 220.0;
pub const ROW_MENU_MAX_H: f32 = 150.0;
/// Menus open 6 pt from their trigger.
pub const MENU_GAP: f32 = 6.0;

/// The in-panel notice: `inset-x-3 bottom-3 rounded-[11px] px-3 py-2`,
/// `gap-2`; its action `rounded-[7px] bg-white/12 px-2 py-1`.
pub const NOTICE_INSET: f32 = 12.0;
pub const NOTICE_RADIUS: f32 = 11.0;
pub const NOTICE_PAD_X: f32 = 12.0;
pub const NOTICE_PAD_Y: f32 = 8.0;
pub const NOTICE_GAP: f32 = 8.0;
pub const NOTICE_ACTION_FILL: Rgba = Rgba::white(0.12);
pub const NOTICE_ACTION_HOVER: Rgba = Rgba::white(0.18);
pub const NOTICE_ACTION_PAD_X: f32 = 8.0;
pub const NOTICE_ACTION_PAD_Y: f32 = 4.0;
/// How long a notice stays (3200 ms).
pub const NOTICE_SECONDS: f64 = 3.2;

/// The drop overlay: `inset-1.5 rounded-[14px] border-2 border-dashed`,
/// `bg-[#fbfbfa]/85`, `backdrop-blur-[2px]`, `gap-2`; its 48 pt ink circle.
pub const DROP_INSET: f32 = 6.0;
pub const DROP_RADIUS: f32 = 14.0;
pub const DROP_BORDER: f32 = 2.0;
pub const DROP_BORDER_COLOR: Rgba = crate::color::BORDER;
pub const DROP_FILL: Rgba = Rgba::new(0xfb, 0xfb, 0xfa, 0.85);
pub const DROP_BLUR: f32 = 2.0;
pub const DROP_GAP: f32 = 8.0;
pub const DROP_ICON: f32 = 48.0;

/// How long the card's exit plays before the window hides (TRY-08: 180 ms).
pub const HIDE_AFTER: f64 = 0.18;

/// The commit sheet (CMT-02): 480 wide, `rounded-[28px] border-[#e2e2e6]
/// bg-[#e9e9ec] p-2`, `gap-2`; inner cards `rounded-[20px] border-[#ededf0]
/// bg-white`.
pub mod sheet {
    use super::*;

    pub const WIDTH: f32 = 480.0;
    /// At most this share of the window tall (`max-h-[88vh]`): the rows card scrolls, the
    /// header, fields and button stay.
    pub const MAX_H_FRAC: f32 = 0.88;
    /// The centring frame's padding (`p-6`).
    pub const FRAME_PAD: f32 = 24.0;
    pub const PAD: f32 = 8.0;
    pub const GAP: f32 = 8.0;
    pub const FILL: Rgba = Rgba::hex(0xe9e9ec);
    pub const BORDER: Rgba = Rgba::hex(0xe2e2e6);
    pub const CARD_BORDER: Rgba = Rgba::hex(0xededf0);
    /// The scrim's backdrop blur (`backdrop-blur-[3px]`).
    pub const SCRIM_BLUR: f32 = 3.0;
    /// Header: `px-2.5 pt-1.5 pb-0.5`, `gap-2.5`; 32 pt ink tile `rounded-[10px]`;
    /// 28 pt close button.
    pub const HEADER_PAD_X: f32 = 10.0;
    pub const HEADER_PAD_TOP: f32 = 6.0;
    pub const HEADER_PAD_BOTTOM: f32 = 2.0;
    pub const HEADER_GAP: f32 = 10.0;
    pub const HEADER_TILE: f32 = 32.0;
    pub const HEADER_TILE_RADIUS: f32 = 10.0;
    pub const CLOSE: f32 = 28.0;
    /// Destination card padding (`p-3`), column gap (`gap-3`), label gap (`mb-1.5`).
    pub const FIELDS_PAD: f32 = 12.0;
    pub const FIELDS_GAP: f32 = 12.0;
    pub const LABEL_GAP: f32 = 6.0;
    /// The rows card: `p-1.5`, `space-y-1.5`.
    pub const ROWS_PAD: f32 = 6.0;
    pub const ROWS_GAP: f32 = 6.0;
    /// A row: `rounded-[11px] border-[#f0f0f3] bg-[#fafafc] py-1.5 pl-1.5 pr-2`, `gap-2.5`.
    pub const ROW_RADIUS: f32 = 11.0;
    pub const ROW_BORDER: Rgba = Rgba::hex(0xf0f0f3);
    pub const ROW_FILL: Rgba = Rgba::hex(0xfafafc);
    pub const ROW_PAD_Y: f32 = 6.0;
    pub const ROW_PAD_LEFT: f32 = 6.0;
    pub const ROW_PAD_RIGHT: f32 = 8.0;
    pub const ROW_GAP: f32 = 10.0;
    pub const THUMB_RING: Rgba = Rgba::black(0.05);
    /// A skipped row's opacity.
    pub const SKIPPED: f32 = 0.45;
    /// The type pill: `rounded-full bg-black/[0.05] px-2 py-0.5`.
    pub const PILL_PAD_X: f32 = 8.0;
    pub const PILL_PAD_Y: f32 = 2.0;
    /// The commit button: 44 tall, `rounded-[14px]`; disabled at 40 %.
    pub const BUTTON_H: f32 = 44.0;
    pub const BUTTON_RADIUS: f32 = 14.0;
    pub const BUTTON_GAP: f32 = 8.0;
    pub const DISABLED: f32 = 0.4;
    /// Combobox suggestions: 5 pt under the field, `rounded-[12px] p-1`, at most 176 tall.
    pub const SUGGEST_GAP: f32 = 5.0;
    pub const SUGGEST_RADIUS: f32 = 12.0;
    pub const SUGGEST_MAX_H: f32 = 176.0;
    /// The sheet closes this long after a successful commit (CMT-09: 520 ms).
    pub const CLOSE_AFTER: f64 = 0.52;
    /// Card shadow of the two inner cards (`0 1px 2px rgba(0,0,0,0.03)`).
    pub const CARD_SHADOW: Shadow = &[super::layer(0.0, 1.0, 2.0, 0.0, Rgba::black(0.03), false)];
}

/// The nudge pill in the main window (TRY-71): `rounded-[16px]
/// border-black/[0.06] bg-white/90 py-1.5 pl-4 pr-1.5`, `gap-1.5`, 12 pt from
/// the top-right corner.
pub mod nudge {
    use super::*;

    pub const INSET: f32 = 12.0;
    pub const RADIUS: f32 = 16.0;
    pub const BORDER: Rgba = Rgba::black(0.06);
    pub const FILL: Rgba = Rgba::white(0.9);
    pub const PAD_Y: f32 = 6.0;
    pub const PAD_LEFT: f32 = 16.0;
    pub const PAD_RIGHT: f32 = 6.0;
    pub const GAP: f32 = 6.0;
    pub const TEXT_GAP: f32 = 8.0;
    /// "Review": `rounded-[9px] px-2.5 py-1.5`, hidden under 560 pt.
    pub const REVIEW_MIN_WINDOW: f32 = 560.0;
    /// In the Rune board the nudge lives in the card's notice band, not the window: "Review"
    /// shows when the band is at least this wide (the whole pill fits on one line; the
    /// header's Tray button does the same job when it doesn't).
    pub const REVIEW_MIN_BAND: f32 = 480.0;
    /// Everything in the pill but its words, without Review: padding, the glyph (14), the count
    /// (16), the gaps, "Add to board" (118), the dismiss button and the border. Review adds
    /// `REVIEW_W`. The board balances the words onto two lines when they don't fit.
    pub const CHROME_W: f32 = PAD_LEFT
        + 14.0
        + 2.0 * TEXT_GAP
        + 16.0
        + 4.0
        + 2.0 * GAP
        + 118.0
        + DISMISS
        + PAD_RIGHT
        + 2.0;
    pub const REVIEW_W: f32 = 66.0;
    /// "Add to board": `rounded-[10px] px-3 py-1.5`; dismiss 28 pt.
    pub const ADD_RADIUS: f32 = 10.0;
    pub const ADD_PAD_X: f32 = 12.0;
    pub const BUTTON_PAD_Y: f32 = 6.0;
    pub const DISMISS: f32 = 28.0;
    pub const SHADOW: Shadow = &[
        super::layer(0.0, 1.0, 2.0, 0.0, Rgba::black(0.06), false),
        super::layer(0.0, 14.0, 34.0, -12.0, Rgba::black(0.32), false),
    ];
    pub const BLUR: f32 = 12.0;
}

/// Icon sizes and the lucide stroke widths they were drawn with.
pub mod icon {
    /// Tab glyphs (12.5, stroke 2.2).
    pub const TAB: (f32, f32) = (12.5, 2.2);
    /// Select all (14, stroke 2.4) and close (14, lucide default 2).
    pub const SELECT_ALL: (f32, f32) = (14.0, 2.4);
    pub const CLOSE: (f32, f32) = (14.0, 2.0);
    /// Unsorted's inbox in a chip (11, stroke 2.3); the ⋯ (12, 2.4); "+" (14, 2.4).
    pub const CHIP: (f32, f32) = (11.0, 2.3);
    pub const DOTS: (f32, f32) = (12.0, 2.4);
    pub const ADD: (f32, f32) = (14.0, 2.4);
    /// The lane input's confirm check (11, 2.8).
    pub const CONFIRM: (f32, f32) = (11.0, 2.8);
    /// Search (13, 2); environment chevron (13, 2).
    pub const SEARCH: (f32, f32) = (13.0, 2.0);
    pub const ENV_CHEVRON: (f32, f32) = (13.0, 2.0);
    /// Row tile glyph (19, 1.9); clip tile glyph (16, 1.9).
    pub const ROW: (f32, f32) = (19.0, 1.9);
    pub const CLIP: (f32, f32) = (16.0, 1.9);
    /// The checkbox check (11, 3.2); the pasted badge check (11, 3).
    pub const CHECK: (f32, f32) = (11.0, 3.2);
    pub const PASTED: (f32, f32) = (11.0, 3.0);
    /// The meta line's lock (9, 2.4).
    pub const LOCK: (f32, f32) = (9.0, 2.4);
    /// Row action glyphs (12, 2); the row Move chevron (9, 2).
    pub const ACTION: (f32, f32) = (12.0, 2.0);
    pub const MOVE_CHEVRON: (f32, f32) = (9.0, 2.0);
    /// Empty-state glyph (24, 2).
    pub const EMPTY: (f32, f32) = (24.0, 2.0);
    /// Footer: Save's check (13, 2.6), Move/Clear glyphs (13, 2), chevrons (11, 2).
    pub const SAVE: (f32, f32) = (13.0, 2.6);
    pub const FOOTER: (f32, f32) = (13.0, 2.0);
    pub const FOOTER_CHEVRON: (f32, f32) = (11.0, 2.0);
    /// Menu item glyphs (12, 2).
    pub const MENU: (f32, f32) = (12.0, 2.0);
    /// The drop overlay's download (22, 2).
    pub const DROP: (f32, f32) = (22.0, 2.0);
    /// Commit sheet: header layers (16, 2), close (15, 2), row type glyph (16, 1.9),
    /// skip X (13, 2.4), include plus (13, 2.6), button plus (16, 2.4), done check (17, 2.6).
    pub const SHEET_TILE: (f32, f32) = (16.0, 2.0);
    pub const SHEET_CLOSE: (f32, f32) = (15.0, 2.0);
    pub const SHEET_ROW: (f32, f32) = (16.0, 1.9);
    pub const SHEET_SKIP: (f32, f32) = (13.0, 2.4);
    pub const SHEET_INCLUDE: (f32, f32) = (13.0, 2.6);
    pub const SHEET_BUTTON: (f32, f32) = (16.0, 2.4);
    pub const SHEET_DONE: (f32, f32) = (17.0, 2.6);
    /// Nudge: layers (14, 2), add check (13, 2.6), dismiss X (14, 2).
    pub const NUDGE: (f32, f32) = (14.0, 2.0);
    pub const NUDGE_ADD: (f32, f32) = (13.0, 2.6);
}

/// Text roles.
pub mod text {
    use super::*;

    /// Tab labels and footer buttons' bold: 11.5 semibold.
    pub const TAB: TextStyle = TextStyle::new(11.5, Weight::Semibold);
    /// Tab count badge: 9.5 bold (tabular).
    pub const BADGE: TextStyle = TextStyle::new(9.5, Weight::Bold);
    /// Lane and filter chips: 11 semibold.
    pub const CHIP: TextStyle = TextStyle::new(11.0, Weight::Semibold);
    /// The lane input's placeholder: 11 medium.
    pub const CHIP_PLACEHOLDER: TextStyle = TextStyle::new(11.0, Weight::Medium);
    /// Clipboard search: 12 medium.
    pub const SEARCH: TextStyle = TextStyle::new(12.0, Weight::Medium);
    /// Environment picker, menu items: 12 semibold.
    pub const PICKER: TextStyle = TextStyle::new(12.0, Weight::Semibold);
    pub const MENU_ITEM: TextStyle = TextStyle::new(12.0, Weight::Semibold);
    /// Menu items in the quiet style ("Unsorted"): 12 medium.
    pub const MENU_QUIET: TextStyle = TextStyle::new(12.0, Weight::Medium);
    /// Popover header ("MOVE TO"): 10 bold, uppercase, +0.025em.
    pub const MENU_HEADER: TextStyle = TextStyle::new(10.0, Weight::Bold).tracking(tracking::WIDE);
    /// Row title: 12.5 semibold, −0.01em.
    pub const ROW_TITLE: TextStyle =
        TextStyle::new(12.5, Weight::Semibold).tracking(tracking::TIGHT);
    /// Row meta ("note", "From Terminal"): 10.5 regular.
    pub const ROW_META: TextStyle = TextStyle::new(10.5, Weight::Regular);
    /// A clip's third line (source · time): 10 regular, tabular.
    pub const CLIP_TIME: TextStyle = TextStyle::new(10.0, Weight::Regular);
    /// Empty-state title 12.5 semibold; hint 11 relaxed.
    pub const EMPTY_TITLE: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    pub const EMPTY_HINT: TextStyle =
        TextStyle::new(11.0, Weight::Regular).leading(crate::typography::LINE_HEIGHT_RELAXED);
    /// Footer buttons: Save 11.5 semibold; the quiet ones 11.5 medium.
    pub const FOOTER_STRONG: TextStyle = TextStyle::new(11.5, Weight::Semibold);
    pub const FOOTER: TextStyle = TextStyle::new(11.5, Weight::Medium);
    /// The Board footer's hint: 11 regular.
    pub const FOOTER_HINT: TextStyle = TextStyle::new(11.0, Weight::Regular);
    /// Notice: 11.5 medium; its action 11 bold.
    pub const NOTICE: TextStyle = TextStyle::new(11.5, Weight::Medium);
    pub const NOTICE_ACTION: TextStyle = TextStyle::new(11.0, Weight::Bold);
    /// Drop overlay: title 12.5 bold −0.01em; subtitle 11 medium.
    pub const DROP_TITLE: TextStyle = TextStyle::new(12.5, Weight::Bold).tracking(tracking::TIGHT);
    pub const DROP_HINT: TextStyle = TextStyle::new(11.0, Weight::Medium);
    /// Commit sheet: title 15 extrabold −0.02em; subtitle 11.5; field labels 11
    /// semibold; row titles 13 semibold −0.01em; type pills 10 bold; the button
    /// 13.5 semibold; field text `.qb-input` 13.5.
    pub const SHEET_TITLE: TextStyle =
        TextStyle::new(15.0, Weight::Extrabold).tracking(tracking::TIGHTER);
    pub const SHEET_SUBTITLE: TextStyle = TextStyle::new(11.5, Weight::Regular);
    pub const SHEET_LABEL: TextStyle = TextStyle::new(11.0, Weight::Semibold);
    pub const SHEET_ROW: TextStyle =
        TextStyle::new(13.0, Weight::Semibold).tracking(tracking::TIGHT);
    pub const SHEET_PILL: TextStyle = TextStyle::new(10.0, Weight::Bold);
    pub const SHEET_BUTTON: TextStyle = TextStyle::new(13.5, Weight::Semibold);
    /// Nudge: 12.5 semibold; its buttons 12 (Review medium, Add semibold).
    pub const NUDGE: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    pub const NUDGE_REVIEW: TextStyle = TextStyle::new(12.0, Weight::Medium);
    pub const NUDGE_ADD: TextStyle = TextStyle::new(12.0, Weight::Semibold);
}

const fn layer(x: f32, y: f32, blur: f32, spread: f32, color: Rgba, inset: bool) -> ShadowLayer {
    ShadowLayer {
        x,
        y,
        blur,
        spread,
        color,
        inset,
    }
}

/// The active tab's white pill: `0 1px 2px rgba(0,0,0,.09), 0 1px 1px rgba(0,0,0,.04)`.
pub const TAB_PILL: Shadow = &[
    layer(0.0, 1.0, 2.0, 0.0, Rgba::black(0.09), false),
    layer(0.0, 1.0, 1.0, 0.0, Rgba::black(0.04), false),
];
/// Lane menus and the environment menu: `0 12px 34px -10px rgba(0,0,0,.5)`.
pub const MENU: Shadow = &[layer(0.0, 12.0, 34.0, -10.0, Rgba::black(0.5), false)];
/// Footer popovers (Move, Clear): `0 10px 30px -10px rgba(0,0,0,.45)`.
pub const POPOVER: Shadow = &[layer(0.0, 10.0, 30.0, -10.0, Rgba::black(0.45), false)];
/// The notice: `0 8px 24px -8px rgba(0,0,0,.5)`.
pub const NOTICE: Shadow = &[layer(0.0, 8.0, 24.0, -8.0, Rgba::black(0.5), false)];
/// The drop overlay's ink circle: `0 8px 20px -6px rgba(0,0,0,.4)`.
pub const DROP_ICON_SHADOW: Shadow = &[layer(0.0, 8.0, 20.0, -6.0, Rgba::black(0.4), false)];
/// A thumbnail's inset ring (`ring-1 ring-inset ring-black/[0.07]`).
pub const THUMB: Shadow = &[layer(0.0, 0.0, 0.0, 1.0, THUMB_RING, true)];
/// A clip tile's inset ring (`ring-black/[0.04]`).
pub const CLIP_TILE: Shadow = &[layer(0.0, 0.0, 0.0, 1.0, CLIP_TILE_RING, true)];
/// The paste flash's inset ring.
pub const FLASH: Shadow = &[layer(0.0, 0.0, 0.0, 1.0, FLASH_RING, true)];
/// The lane input's ring (`ring-1`, see the module note).
pub const LANE_INPUT: Shadow = &[layer(0.0, 0.0, 0.0, 1.0, LANE_INPUT_RING, false)];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::TRAY;

    #[test]
    fn the_card_fills_the_window_less_its_inset() {
        let card = TRAY.card.unwrap();
        assert_eq!(card.inset, CARD_INSET);
        assert_eq!(TRAY.width - 2.0 * CARD_INSET, 364.0);
        assert_eq!(TRAY.height - 2.0 * CARD_INSET, 560.0);
    }

    #[test]
    fn rows_add_up_to_the_reference() {
        // tray-04: a Shelf row is its 36 pt tile plus padding (the 12.5 pt title
        // and 10.5 pt meta lines are 34.5 pt together).
        let text = text::ROW_TITLE.line_height + text::ROW_META.line_height;
        assert!((text - 34.5).abs() < 1e-3, "{text}");
        let row = 2.0 * ROW_PAD_Y + crate::space::TRAY_TILE.max(text);
        assert_eq!(row, 56.0);
        // The header: 10 + the 31.25 pt track (3 + 4 + 17.25 + 4 + 3) + 6.
        let track = 2.0 * TRACK_PAD + 2.0 * TAB_PAD_Y + text::TAB.line_height;
        assert!((track - 31.25).abs() < 1e-3, "{track}");
        // Footer: 8 + (6 + 17.25 + 6) + 8 = 45.25 pt plus its 1 pt border.
        let footer = 2.0 * FOOTER_PAD_Y + 2.0 * FOOTER_BUTTON_PAD_Y + text::FOOTER.line_height;
        assert!((footer - 45.25).abs() < 1e-3, "{footer}");
    }

    #[test]
    fn the_nudge_fits_its_band_with_review() {
        // brd-12's pill is 444 pt with "2 things waiting in your tray": chrome, Review and the
        // words (27 characters) fit the band from which Review shows.
        assert_eq!(nudge::CHROME_W, 232.0);
        const { assert!(nudge::CHROME_W + nudge::REVIEW_W + 27.0 * 6.3 <= nudge::REVIEW_MIN_BAND) };
    }

    #[test]
    fn surfaces_are_the_catalogs() {
        assert_eq!(TRACK_FILL.a, 0.05);
        assert_eq!(CHIP_COUNT_ACTIVE.a, 0.55);
        assert_eq!(FLASH_FILL.rgb(), 0x5fae84);
        assert_eq!(FLASH_FILL.a, 0.14);
        assert_eq!(NOTICE_SECONDS, 3.2);
        assert_eq!(HIDE_AFTER, 0.18);
        assert_eq!(sheet::WIDTH, 480.0);
        assert_eq!(sheet::CLOSE_AFTER, 0.52);
        assert_eq!(TAB_PILL.len(), 2);
        assert!(THUMB[0].inset && CLIP_TILE[0].inset && FLASH[0].inset);
        // The lane input's ring is what WebKit drew (Tailwind's default ring).
        assert_eq!(LANE_INPUT_RING.rgb(), 0x3b82f6);
        assert_eq!(text::SHEET_TITLE.weight, Weight::Extrabold);
    }
}
