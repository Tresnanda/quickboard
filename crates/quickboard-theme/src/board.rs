//! The main window's own tokens (M5): the literal sizes, colours, type and
//! icon sizes of `AppShell.tsx`, `Sidebar.tsx`, `Home.tsx`, `ItemRow.tsx`,
//! `CategoryCard.tsx`, the sheets and modals (`DetailModal`, `NewItemSheet`,
//! `NewEnvironmentModal`, `FolderEditor`, `ProfileEditor`, `ImageCropper`,
//! `ConfirmDialog`), the ⌘K palette, toasts and the banners, that the shared
//! scales don't already name. Shared tokens (`color::*`, `radius::*`,
//! `shadow::*`, `space::SIDEBAR_WIDTH`, …) stay where they are.
//!
//! Sizes are points; a pair `(size, stroke)` is an icon drawn at `size` with
//! the lucide stroke width the component gave it.

use crate::color::Rgba;
use crate::shadow::{Shadow, ShadowLayer};
use crate::typography::{tracking, TextStyle, Weight};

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

/// Literal colours the board's components hard-code, named by use.
pub mod ink {
    use crate::color::Rgba;

    /// The active nav pill (`bg-[#e8e8ec]`), also the env row's manage button.
    pub const NAV_PILL: Rgba = Rgba::hex(0xe8e8ec);
    /// Sidebar count badge text (`#82828a`); its fill is `literal::SIDEBAR_BADGE`.
    pub const BADGE_TEXT: Rgba = Rgba::hex(0x82828a);
    /// The profile card's up/down chevron (`#b9b9c1`).
    pub const CHEVRON: Rgba = Rgba::hex(0xb9b9c1);
    /// The board search field (`bg-[#f4f4f6]`), also idle type segments.
    pub const SEARCH_BG: Rgba = Rgba::hex(0xf4f4f6);
    /// Idle type-segment text (`#6e6e76`).
    pub const SEGMENT_TEXT: Rgba = Rgba::hex(0x6e6e76);
    /// The detail modal's category chip (`#f3f3f7`), also the palette's active row (`#f3f3f6`).
    pub const CHIP_BG: Rgba = Rgba::hex(0xf3f3f7);
    pub const PALETTE_ACTIVE: Rgba = Rgba::hex(0xf3f3f6);
    /// Masked-value dots in the detail modal (`#9a9a95`).
    pub const SECRET_DOTS: Rgba = Rgba::hex(0x9a9a95);
    /// The Touch ID ring and glyph (`#c9a23f`, `#a9842c`).
    pub const FINGERPRINT_RING: Rgba = Rgba::hex(0xc9a23f);
    pub const FINGERPRINT: Rgba = Rgba::hex(0xa9842c);
    /// The Confidential row's tile glyph in the New item sheet (`#9a7a2e`).
    pub const FINGERPRINT_TILE: Rgba = Rgba::hex(0x9a7a2e);
    /// Live preview title on a gradient header (`#28282d`), its placeholder
    /// (`rgba(40,40,48,.42)`) and the subtitle (`rgba(38,38,46,.6)`).
    pub const PREVIEW_TITLE: Rgba = Rgba::hex(0x28282d);
    pub const PREVIEW_PLACEHOLDER: Rgba = Rgba::new(40, 40, 48, 0.42);
    pub const PREVIEW_SUBTITLE: Rgba = Rgba::new(38, 38, 46, 0.6);
    /// The New item sheet's frame (`bg-[#e9e9ec]`, `border-[#e2e2e6]`) and its
    /// body card's border (`#ededf0`).
    pub const SHEET_BG: Rgba = Rgba::hex(0xe9e9ec);
    pub const SHEET_BORDER: Rgba = Rgba::hex(0xe2e2e6);
    pub const SHEET_BODY_BORDER: Rgba = Rgba::hex(0xededf0);
    /// The switch track when off (`#dcdce1`).
    pub const SWITCH_OFF: Rgba = Rgba::hex(0xdcdce1);
    /// The folder editor's Delete button (`#fbf2f3` fill, `#f0d9dd` border).
    pub const DANGER_SOFT_BG: Rgba = Rgba::hex(0xfbf2f3);
    pub const DANGER_SOFT_BORDER: Rgba = Rgba::hex(0xf0d9dd);
    /// The cropper's stage (`#0c0c0d`).
    pub const CROP_STAGE: Rgba = Rgba::hex(0x0c0c0d);
    /// The "Copied to clipboard" line and done check (`literal::SUCCESS_INK`).
    pub const COPIED: Rgba = crate::color::literal::SUCCESS_INK;

    /// Toast icon tones (`TONE_RING`).
    pub const TOAST_DEFAULT: Rgba = Rgba::hex(0x52525b);
    pub const TOAST_GOLD: Rgba = Rgba::hex(0xc39a31);
    pub const TOAST_GREEN: Rgba = Rgba::hex(0x3f9c6d);
    pub const TOAST_ROSE: Rgba = Rgba::hex(0xc25b73);

    /// Accessibility banner: border, fill, icon, text, dismiss.
    pub const AX_BORDER: Rgba = Rgba::hex(0xe7c684);
    pub const AX_BG: Rgba = Rgba::hex(0xfdf4e1);
    pub const AX_ICON: Rgba = Rgba::hex(0xb07d18);
    pub const AX_TEXT: Rgba = Rgba::hex(0x7a5a14);
    pub const AX_DISMISS: Rgba = Rgba::hex(0xa8842e);
    /// Update banner dismiss (`#4a7a5e`) and progress fill (`#5fae84/18`); its
    /// fill, border and text are `literal::UPDATE_*`.
    pub const UPDATE_DISMISS: Rgba = Rgba::hex(0x4a7a5e);
    pub const UPDATE_PROGRESS: Rgba = Rgba::new(0x5f, 0xae, 0x84, 0.18);
    /// The quarantine notice's warning glyph (`#b07d18`).
    pub const WARNING: Rgba = AX_ICON;
}

/// The window: a canvas with two floating cards (`AppShell`, `Sidebar`).
pub mod shell {
    /// The drag strip over the sidebar's top (`h-8`), where the traffic lights sit.
    pub const SIDEBAR_DRAG_STRIP: f32 = 32.0;
    /// The board card's drag strip (`h-7`).
    pub const BOARD_DRAG_STRIP: f32 = 28.0;
    /// The close button's top-left (`Chrome::traffic_lights`): brd-13 puts its centre at
    /// (25, 16) and macOS draws 14 pt buttons.
    pub const TRAFFIC_LIGHTS: (f32, f32) = (18.0, 9.0);
}

/// The sidebar card (`Sidebar.tsx`).
pub mod sidebar {
    /// Logo row: `gap-2.5 px-4 pb-3`, a 28 pt logo tile with radius 9.
    pub const LOGO_GAP: f32 = 10.0;
    pub const LOGO_PAD_X: f32 = 16.0;
    pub const LOGO_PAD_BOTTOM: f32 = 12.0;
    pub const LOGO: f32 = 28.0;
    pub const LOGO_RADIUS: f32 = 9.0;
    /// Side padding of the button block, the nav and the profile (`px-3`).
    pub const PAD_X: f32 = 12.0;
    /// "New item": 36 tall, radius 11, `px-3 gap-2.5`.
    pub const NEW_H: f32 = 36.0;
    pub const NEW_RADIUS: f32 = 11.0;
    /// "Quick find": `mt-1`, 33 tall, radius 10.
    pub const FIND_MT: f32 = 4.0;
    pub const FIND_H: f32 = 33.0;
    pub const FIND_RADIUS: f32 = 10.0;
    /// Button and row padding and icon gap.
    pub const BUTTON_PAD_X: f32 = 12.0;
    pub const BUTTON_GAP: f32 = 10.0;
    /// The ⌘N / ⌘K shortcut pills: `rounded-[5px] px-1.5 py-0.5`.
    pub const SHORTCUT_RADIUS: f32 = 5.0;
    pub const SHORTCUT_PAD_X: f32 = 6.0;
    pub const SHORTCUT_PAD_Y: f32 = 2.0;
    /// Nav: `gap-1.5 px-3 pt-3`.
    pub const NAV_GAP: f32 = 6.0;
    pub const NAV_PAD_TOP: f32 = 12.0;
    /// Nav rows: 32 tall, radius 9, `px-2.5 gap-2.5`.
    pub const ROW_H: f32 = 32.0;
    pub const ROW_RADIUS: f32 = 9.0;
    pub const ROW_PAD_X: f32 = 10.0;
    pub const ROW_GAP: f32 = 10.0;
    /// Count badges: 20 tall, at least 22 wide, radius 7, `px-[6px]`.
    pub const BADGE_H: f32 = 20.0;
    pub const BADGE_MIN_W: f32 = 22.0;
    pub const BADGE_RADIUS: f32 = 7.0;
    pub const BADGE_PAD_X: f32 = 6.0;
    /// "ENVIRONMENTS" header: `mt-5 px-2.5 pb-1.5 gap-1`; the + button is 19 pt, radius 6.
    pub const ENV_HEADER_MT: f32 = 20.0;
    pub const ENV_HEADER_PAD_X: f32 = 10.0;
    pub const ENV_HEADER_PAD_BOTTOM: f32 = 6.0;
    pub const ENV_HEADER_GAP: f32 = 4.0;
    pub const ENV_ADD: f32 = 19.0;
    pub const ENV_ADD_RADIUS: f32 = 6.0;
    /// The env row's "Manage" (…) button: 22 pt, radius 7, `right-1.5`.
    pub const MANAGE: f32 = 22.0;
    pub const MANAGE_RADIUS: f32 = 7.0;
    pub const MANAGE_RIGHT: f32 = 6.0;
    /// The profile card: `px-3 pb-3 pt-2`; card radius 13, `px-2.5 py-2 gap-2.5`.
    pub const PROFILE_PAD_TOP: f32 = 8.0;
    pub const PROFILE_PAD_BOTTOM: f32 = 12.0;
    pub const PROFILE_RADIUS: f32 = 13.0;
    pub const PROFILE_PAD_X: f32 = 10.0;
    pub const PROFILE_PAD_Y: f32 = 8.0;
    pub const PROFILE_GAP: f32 = 10.0;
    /// The avatar: 31 pt, radius 9.
    pub const AVATAR: f32 = 31.0;
    pub const AVATAR_RADIUS: f32 = 9.0;
}

/// The board's header and controls (`Home.tsx`).
pub mod header {
    /// Side padding of the header and the scroll body (`px-5`; `lg:px-8` needs a
    /// 1024 pt window).
    pub const PAD_X: f32 = 20.0;
    pub const PAD_X_WIDE: f32 = 32.0;
    /// The window width at which `lg:` applies.
    pub const WIDE_FROM: f32 = 1024.0;
    /// `pt-1`.
    pub const PAD_TOP: f32 = 4.0;
    /// Title row gap (`gap-1.5`), the back button (28 pt circle).
    pub const TITLE_GAP: f32 = 6.0;
    pub const BACK: f32 = 28.0;
    /// Subtitle: `mt-0.5 gap-1`.
    pub const SUBTITLE_MT: f32 = 2.0;
    pub const SUBTITLE_GAP: f32 = 4.0;
    /// Controls row: `mb-4 mt-3 gap-2`.
    pub const CONTROLS_MT: f32 = 12.0;
    pub const CONTROLS_MB: f32 = 16.0;
    pub const CONTROLS_GAP: f32 = 8.0;
    /// Search field, type trigger and Tray button: 34 tall, radius 10.
    pub const CONTROL_H: f32 = 34.0;
    pub const CONTROL_RADIUS: f32 = 10.0;
    /// Search: `px-3 gap-2`; trigger and Tray: `px-2.5 gap-1.5`.
    pub const SEARCH_PAD_X: f32 = 12.0;
    pub const SEARCH_GAP: f32 = 8.0;
    pub const BUTTON_PAD_X: f32 = 10.0;
    pub const BUTTON_GAP: f32 = 6.0;
    /// The Tray button's first-run dot: a 12 pt box at `-right-1 -top-1`, 6 pt dot.
    pub const PULSE_BOX: f32 = 12.0;
    pub const PULSE_DOT: f32 = 6.0;
    pub const PULSE_INSET: f32 = -4.0;
    /// Below this board-card width the search placeholder is "Search…": the full one would be
    /// cut mid-word beside the type filter and the Tray button.
    pub const SEARCH_FULL_FROM: f32 = 510.0;
    /// Scroll body bottom padding (`pb-8`).
    pub const BODY_PAD_BOTTOM: f32 = 32.0;
    /// Section labels: `mb-3`; Folders section `mb-7`, Pinned section `mb-6`.
    pub const SECTION_LABEL_MB: f32 = 12.0;
    pub const FOLDERS_MB: f32 = 28.0;
    pub const PINNED_MB: f32 = 24.0;
}

/// Item rows and their list (`ItemRow.tsx`, `ItemList`).
pub mod row {
    /// The list card: radius 14, hairline border and dividers.
    pub const LIST_RADIUS: f32 = 14.0;
    /// The thumbnail or icon tile: 32 pt; a photo gets radius 9 and an inset ring.
    pub const TILE: f32 = 32.0;
    pub const THUMB_RADIUS: f32 = 9.0;
    /// Fixed columns: type pill 54 (from a 1024 pt window), time 62 (from 640), actions 58.
    pub const TYPE_W: f32 = 54.0;
    pub const TIME_W: f32 = 62.0;
    pub const ACTIONS_W: f32 = 58.0;
    pub const TYPE_FROM: f32 = 1024.0;
    pub const TIME_FROM: f32 = 640.0;
    /// The type pill: radius 6, `px-2 py-0.5`.
    pub const TYPE_RADIUS: f32 = 6.0;
    pub const TYPE_PAD_X: f32 = 8.0;
    pub const TYPE_PAD_Y: f32 = 2.0;
    /// Row action buttons: 28 pt, radius 8, `gap-0.5`.
    pub const ACTION: f32 = 28.0;
    pub const ACTION_RADIUS: f32 = 8.0;
    pub const ACTION_GAP: f32 = 2.0;
    /// "Copied to clipboard" lingers this long (`COPY_REVERT_MS`).
    pub const COPIED_SECONDS: f64 = 1.2;
    /// The masked preview keeps this many characters (`maskPreview`).
    pub const PREVIEW_HEAD: usize = 6;
    /// Drag-out ghost opacity (BRD-56).
    pub const GHOST_OPACITY: f32 = 0.45;
}

/// Folder cards (`CategoryCard.tsx`).
pub mod folder {
    use super::*;

    /// Card: radius 16, `p-2`; the minimum height is density's.
    pub const RADIUS: f32 = 16.0;
    pub const PAD: f32 = 8.0;
    /// The name tab: 39 tall, 62% wide, 23 pt above the body, top radius 13, `px-3.5`.
    pub const TAB_H: f32 = 39.0;
    pub const TAB_W_FRACTION: f32 = 0.62;
    pub const TAB_RISE: f32 = 23.0;
    pub const TAB_RADIUS: f32 = 13.0;
    pub const PAD_X: f32 = 14.0;
    /// The name's average advance (15 pt extra bold): brd-13's "Engineeri…" measures 6.8 pt a
    /// character. A name longer than its tab holds gets a tooltip with all of it.
    pub const NAME_CHAR_W: f32 = 6.8;
    /// The concave fillet joining the tab to the body: 14 pt, cut by a 13 pt circle.
    pub const FILLET: f32 = 14.0;
    pub const FILLET_CUT: f32 = 13.0;
    /// The body: radius 13, `pb-2.5 pt-[18px]`; footer `mt-2 pt-1.5`.
    pub const BODY_RADIUS: f32 = 13.0;
    pub const BODY_PAD_TOP: f32 = 18.0;
    pub const BODY_PAD_BOTTOM: f32 = 10.0;
    pub const FOOTER_MT: f32 = 8.0;
    pub const FOOTER_PT: f32 = 6.0;
    /// The edit (…) button: 28 pt circle, 10 pt in from the top right.
    pub const EDIT: f32 = 28.0;
    pub const EDIT_INSET: f32 = 10.0;
    /// Hover lift (BRD-42) and press scale.
    pub const HOVER_LIFT: f32 = -4.0;
    pub const PRESS_SCALE: f32 = 0.985;
    /// The folder shape's `drop-shadow(0 3px 8px rgba(0,0,0,0.11))`.
    pub const SHAPE_SHADOW: Shadow = &[layer(3.0, 8.0, 0.0, Rgba::black(0.11), false)];
    /// Its hairline border (`border-black/[0.05]`) and the footer rule.
    pub const BORDER: Rgba = Rgba::black(0.05);
    /// Generated covers are drawn at the card's 2× size.
    pub const COVER_PX: (u32, u32) = (356, 264);
}

/// Dropdown menus (the type filter, `DropdownMenu.Content`).
pub mod menu {
    /// `min-w-[176px] rounded-[12px] p-1.5`, 6 pt below its trigger.
    pub const MIN_W: f32 = 176.0;
    pub const RADIUS: f32 = 12.0;
    pub const PAD: f32 = 6.0;
    pub const OFFSET: f32 = 6.0;
    /// Items: radius 8, `px-2.5 py-[7px] gap-2.5`.
    pub const ITEM_RADIUS: f32 = 8.0;
    pub const ITEM_PAD_X: f32 = 10.0;
    pub const ITEM_PAD_Y: f32 = 7.0;
    pub const ITEM_GAP: f32 = 10.0;
    /// Open zoom (UI-03): from 95%.
    pub const ENTER_SCALE: f32 = 0.95;
}

/// Modal and sheet cards.
pub mod modal {
    /// Widths: detail 392, New item 466, environment 400, folder 420, profile
    /// 380, cropper 460, confirm 360, palette 560.
    pub const DETAIL_W: f32 = 392.0;
    pub const SHEET_W: f32 = 466.0;
    pub const ENV_W: f32 = 400.0;
    pub const FOLDER_W: f32 = 420.0;
    pub const PROFILE_W: f32 = 380.0;
    pub const CROPPER_W: f32 = 460.0;
    pub const CONFIRM_W: f32 = 360.0;
    pub const PALETTE_W: f32 = 560.0;
    /// The window margin modals keep (`p-6`, `max-w-[calc(100vw-3rem)]`).
    pub const MARGIN: f32 = 24.0;
    /// The New item sheet is at most 88% of the window tall; the others 90%.
    pub const SHEET_MAX_H: f32 = 0.88;
    pub const MAX_H: f32 = 0.90;
    /// The frame between a modal's edge and its header tile (`p-2`).
    pub const FRAME: f32 = 8.0;
    /// Close and favourite buttons on a header: 28 pt circles, 12 pt in.
    pub const HEADER_BUTTON: f32 = 28.0;
    pub const HEADER_BUTTON_INSET: f32 = 12.0;
    /// Header tiles: sheet and environment 150, folder 100, detail 92 (180 with a photo).
    pub const SHEET_HEADER_H: f32 = 150.0;
    pub const FOLDER_HEADER_H: f32 = 100.0;
    pub const DETAIL_HEADER_H: f32 = 92.0;
    pub const DETAIL_PHOTO_H: f32 = 180.0;
    /// The live preview on a header: `p-4 gap-3`, a 46 pt tile with radius 14.
    pub const PREVIEW_PAD: f32 = 16.0;
    pub const PREVIEW_GAP: f32 = 12.0;
    pub const PREVIEW_TILE: f32 = 46.0;
    pub const PREVIEW_TILE_RADIUS: f32 = 14.0;
    /// Form bodies: `px-3 pb-3 pt-4`, blocks `space-y-4`; the sheet's body
    /// card is `px-3.5 py-4`.
    pub const BODY_PAD_X: f32 = 12.0;
    pub const BODY_PAD_TOP: f32 = 16.0;
    pub const BODY_PAD_BOTTOM: f32 = 12.0;
    pub const BODY_GAP: f32 = 16.0;
    pub const SHEET_BODY_PAD_X: f32 = 14.0;
    pub const SHEET_BODY_PAD_Y: f32 = 16.0;
    /// Field label to control (`mb-1.5`), and fields apart in the sheet (`space-y-3.5`).
    pub const LABEL_GAP: f32 = 6.0;
    pub const SHEET_FIELD_GAP: f32 = 14.0;
    /// Enter scales (`scale: .93, y: 12`) and exit (`scale: .97, y: 6`).
    pub const ENTER_SCALE: f32 = 0.93;
    pub const ENTER_Y: f32 = 12.0;
    pub const EXIT_SCALE: f32 = 0.97;
    pub const EXIT_Y: f32 = 6.0;
    /// Confirm and cropper cards enter from `scale .94, y 10` (SHT-40, SHT-42).
    pub const SMALL_ENTER_SCALE: f32 = 0.94;
    pub const SMALL_ENTER_Y: f32 = 10.0;
    /// The detail card enters from 96% (SHT-04).
    pub const DETAIL_ENTER_SCALE: f32 = 0.96;
}

/// Buttons used across the sheets.
pub mod button {
    /// Primary ink buttons: submit 46 (radius 14), save 42 (radius 12), detail
    /// actions 38 (radius 12, `px-5`), confirm/cropper 38 (radius 11, `px-4`).
    pub const SUBMIT_H: f32 = 46.0;
    pub const SUBMIT_RADIUS: f32 = 14.0;
    pub const SAVE_H: f32 = 42.0;
    pub const SAVE_RADIUS: f32 = 12.0;
    pub const ACTION_H: f32 = 38.0;
    pub const ACTION_RADIUS: f32 = 12.0;
    pub const ACTION_PAD_X: f32 = 20.0;
    pub const DIALOG_RADIUS: f32 = 11.0;
    pub const DIALOG_PAD_X: f32 = 16.0;
    /// Icon buttons in the detail action row: 38 pt, radius 11.
    pub const ICON: f32 = 38.0;
    pub const ICON_RADIUS: f32 = 11.0;
    /// Dashed pickers ("Choose image", "Choose a file…"): 34 or 42 tall, radius 10 or 11.
    pub const PICKER_H: f32 = 34.0;
    pub const PICKER_RADIUS: f32 = 10.0;
    /// `.qb-press` scale (UI-01).
    pub const PRESS_SCALE: f32 = 0.96;
}

/// Pickers: tint swatches, icon grids and segmented controls.
pub mod picker {
    /// Swatches: 28 pt, radius 9, `gap-2`; the profile's are 26 pt circles, `gap-1.5`.
    pub const SWATCH: f32 = 28.0;
    pub const SWATCH_RADIUS: f32 = 9.0;
    pub const SWATCH_GAP: f32 = 8.0;
    pub const AVATAR_SWATCH: f32 = 26.0;
    pub const AVATAR_SWATCH_GAP: f32 = 6.0;
    /// The selected swatch's ring: 2 pt at black/25, 1 pt from the swatch.
    pub const RING: f32 = 2.0;
    pub const RING_OFFSET: f32 = 1.0;
    /// Environment icon grid: 34 pt, radius 10, `gap-1.5`.
    pub const ICON_CELL: f32 = 34.0;
    pub const ICON_CELL_RADIUS: f32 = 10.0;
    pub const ICON_GAP: f32 = 6.0;
    /// Segmented controls (New item type, cover style): 34 tall, radius 10, `gap-1.5`.
    pub const SEGMENT_H: f32 = 34.0;
    pub const SEGMENT_RADIUS: f32 = 10.0;
    pub const SEGMENT_GAP: f32 = 6.0;
}

/// The one toggle switch: 44 × 24, an 18 pt knob 3 pt in, travelling 20.
pub mod switch {
    pub const W: f32 = 44.0;
    pub const H: f32 = 24.0;
    pub const KNOB: f32 = 18.0;
    pub const INSET: f32 = 3.0;
    pub const TRAVEL: f32 = W - KNOB - 2.0 * INSET;
}

/// The Confidential row in the New item sheet.
pub mod confidential {
    /// `rounded-[12px] px-3 py-2.5 gap-3`, a 30 pt tile with radius 9.
    pub const RADIUS: f32 = 12.0;
    pub const PAD_X: f32 = 12.0;
    pub const PAD_Y: f32 = 10.0;
    pub const GAP: f32 = 12.0;
    pub const TILE: f32 = 30.0;
    pub const TILE_RADIUS: f32 = 9.0;
}

/// The detail modal's body (`DetailModal.tsx`).
pub mod detail {
    /// Body `px-3.5 pb-3`; the badge: 58 pt, radius 17, lifted 30 pt into the header.
    pub const PAD_X: f32 = 14.0;
    pub const PAD_BOTTOM: f32 = 12.0;
    pub const BADGE: f32 = 58.0;
    pub const BADGE_RADIUS: f32 = 17.0;
    pub const BADGE_LIFT: f32 = 30.0;
    pub const BADGE_MB: f32 = 10.0;
    /// Meta row: `mt-2 gap-2`; category chip radius 7, `px-2.5 py-[3px]`.
    pub const META_MT: f32 = 8.0;
    pub const META_GAP: f32 = 8.0;
    pub const CHIP_RADIUS: f32 = 7.0;
    pub const CHIP_PAD_X: f32 = 10.0;
    pub const CHIP_PAD_Y: f32 = 3.0;
    /// Value box: `mt-4 rounded-[14px] px-4 py-3.5`, at most 180 tall.
    pub const VALUE_MT: f32 = 16.0;
    pub const VALUE_RADIUS: f32 = 14.0;
    pub const VALUE_PAD_X: f32 = 16.0;
    pub const VALUE_PAD_Y: f32 = 14.0;
    pub const VALUE_MAX_H: f32 = 180.0;
    /// The Touch ID ring: 24 pt circle with a 1.6 pt border.
    pub const FINGERPRINT_RING: f32 = 24.0;
    pub const FINGERPRINT_BORDER: f32 = 1.6;
    /// Actions: `mt-4 gap-2`.
    pub const ACTIONS_MT: f32 = 16.0;
    pub const ACTIONS_GAP: f32 = 8.0;
    /// The badge's shadow: `0 12px 26px -12px rgba(0,0,0,.32), inset 0 1px 0 rgba(255,255,255,.9)`.
    pub const BADGE_SHADOW: super::Shadow = &[
        super::layer(12.0, 26.0, -12.0, super::Rgba::black(0.32), false),
        super::layer(1.0, 0.0, 0.0, super::Rgba::white(0.9), true),
        super::layer(0.0, 0.0, 1.0, super::Rgba::black(0.06), false),
    ];
    /// The customize popover: 252 wide, radius 18, `p-4`, 46 pt above its trigger.
    pub const POPOVER_W: f32 = 252.0;
    pub const POPOVER_RADIUS: f32 = 18.0;
    pub const POPOVER_PAD: f32 = 16.0;
    pub const POPOVER_GAP: f32 = 8.0;
    /// Its swatches (24 pt, radius 8) and 6-column icon grid (`gap-1.5`, radius 9).
    pub const POPOVER_SWATCH: f32 = 24.0;
    pub const POPOVER_SWATCH_RADIUS: f32 = 8.0;
    pub const POPOVER_ICON_RADIUS: f32 = 9.0;
}

/// The header tile's preview glass: `0 8px 22px -8px rgba(0,0,0,.28), inset 0 1px 0 rgba(255,255,255,.85)`.
pub const PREVIEW_TILE: Shadow = &[
    layer(8.0, 22.0, -8.0, Rgba::black(0.28), false),
    layer(1.0, 0.0, 0.0, Rgba::white(0.85), true),
];
/// The sheet body card's `shadow-[0_1px_2px_rgba(0,0,0,0.03)]`.
pub const SHEET_BODY: Shadow = &[layer(1.0, 2.0, 0.0, Rgba::black(0.03), false)];
/// The switch knob's Tailwind `shadow`.
pub const SWITCH_KNOB: Shadow = &[
    layer(1.0, 3.0, 0.0, Rgba::black(0.1), false),
    layer(1.0, 2.0, -1.0, Rgba::black(0.1), false),
];
/// Floating pills (banners, Tray nudge, upgrade notices):
/// `0 1px 2px rgba(0,0,0,.05|.06), 0 14px 34px -12px rgba(0,0,0,.30|.32)`.
pub const BANNER: Shadow = &[
    layer(1.0, 2.0, 0.0, Rgba::black(0.05), false),
    layer(14.0, 34.0, -12.0, Rgba::black(0.30), false),
];
pub const NOTICE: Shadow = &[
    layer(1.0, 2.0, 0.0, Rgba::black(0.06), false),
    layer(14.0, 34.0, -12.0, Rgba::black(0.32), false),
];
/// The full-photo preview card: `0 36px 90px -24px rgba(0,0,0,.65)` and a black/10 ring.
pub const PHOTO_PREVIEW: Shadow = &[
    layer(36.0, 90.0, -24.0, Rgba::black(0.65), false),
    layer(0.0, 0.0, 1.0, Rgba::black(0.10), false),
];
/// The profile avatar: `0 10px 26px -10px rgba(0,0,0,.3)` and a 3 pt white ring.
pub const PROFILE_AVATAR: Shadow = &[
    layer(10.0, 26.0, -10.0, Rgba::black(0.30), false),
    layer(0.0, 0.0, 3.0, Rgba::white(1.0), false),
];

/// The ⌘K palette (`CommandPalette.tsx`).
pub mod palette {
    /// Top edge at 14% of the window; radius 18.
    pub const TOP: f32 = 0.14;
    pub const RADIUS: f32 = 18.0;
    /// Search row: `px-4 gap-3`, the field 52 tall.
    pub const PAD_X: f32 = 16.0;
    pub const SEARCH_GAP: f32 = 12.0;
    pub const INPUT_H: f32 = 52.0;
    /// List: `p-1.5`, at most 340 tall; rows radius 11, `px-3 py-2.5 gap-3`, 32 pt tiles.
    pub const LIST_PAD: f32 = 6.0;
    pub const LIST_MAX_H: f32 = 340.0;
    pub const ROW_RADIUS: f32 = 11.0;
    pub const ROW_PAD_X: f32 = 12.0;
    pub const ROW_PAD_Y: f32 = 10.0;
    pub const ROW_GAP: f32 = 12.0;
    pub const TILE: f32 = 32.0;
    /// Empty state `py-7`.
    pub const EMPTY_PAD_Y: f32 = 28.0;
    /// At most this many results (`MAX`).
    pub const MAX: usize = 8;
}

/// Toasts (`Toast.tsx`).
pub mod toast {
    /// 20 pt from the bottom, stacked 8 apart; pills `px-4 py-2 gap-2.5`.
    pub const BOTTOM: f32 = 20.0;
    pub const STACK_GAP: f32 = 8.0;
    pub const PAD_X: f32 = 16.0;
    pub const PAD_Y: f32 = 8.0;
    pub const GAP: f32 = 10.0;
    /// Each shows 2200 ms; at most three at once.
    pub const SECONDS: f64 = 2.2;
    pub const MAX: usize = 3;
    /// Enter from `y 22, scale .9, blur 4`; exit to `y 10, scale .92, blur 2`.
    pub const ENTER_Y: f32 = 22.0;
    pub const ENTER_SCALE: f32 = 0.9;
    pub const ENTER_BLUR: f32 = 4.0;
    pub const EXIT_Y: f32 = 10.0;
    pub const EXIT_SCALE: f32 = 0.92;
    pub const EXIT_BLUR: f32 = 2.0;
}

/// Banners and notices (`AccessibilityBanner`, `UpdateBanner`, `TrayNudge`, `UpgradeNotices`).
pub mod banner {
    /// 12 pt from the board's top (or bottom right for notices), at most 94% wide.
    pub const INSET: f32 = 12.0;
    pub const MAX_W: f32 = 0.94;
    /// Banners: `py-1.5 pl-3.5 pr-1.5 gap-2.5`; notices and the nudge: radius 16,
    /// `pl-4|3.5 gap-1.5`.
    pub const PAD_Y: f32 = 6.0;
    pub const PAD_LEFT: f32 = 14.0;
    pub const PAD_RIGHT: f32 = 6.0;
    pub const GAP: f32 = 10.0;
    pub const NOTICE_RADIUS: f32 = 16.0;
    pub const NUDGE_PAD_LEFT: f32 = 16.0;
    pub const NOTICE_GAP: f32 = 6.0;
    /// Buttons: ink pills `px-3 py-1.5`; quiet buttons radius 9 `px-2.5 py-1.5`; dismiss 28.
    pub const BUTTON_PAD_X: f32 = 12.0;
    pub const BUTTON_PAD_Y: f32 = 6.0;
    pub const QUIET_RADIUS: f32 = 9.0;
    pub const QUIET_PAD_X: f32 = 10.0;
    pub const DISMISS: f32 = 28.0;
    /// The Tray nudge's ink button radius (10) and the content gap (`gap-2`).
    pub const NUDGE_BUTTON_RADIUS: f32 = 10.0;
    pub const NUDGE_CONTENT_GAP: f32 = 8.0;
    /// Enter from `y −16, scale .96`, exit to `y −12, scale .97` (BRD-02); notices rise
    /// from below instead.
    pub const ENTER_Y: f32 = -16.0;
    pub const ENTER_SCALE: f32 = 0.96;
    pub const EXIT_Y: f32 = -12.0;
    pub const EXIT_SCALE: f32 = 0.97;
    /// Accessibility is polled this often until granted.
    pub const AX_POLL_SECONDS: f64 = 2.5;
    /// A one-line banner's height: `py-1.5` around the 30 pt "Open Settings" pill, plus the
    /// 1 pt border (brd-02 measures 44).
    pub const LINE_H: f32 = 44.0;
    /// The banners' corner: half of [`LINE_H`], so one line is the reference's pill and a
    /// banner whose text wraps is a rounded card, not a capsule.
    pub const RADIUS: f32 = LINE_H / 2.0;
    /// The notice bands (M5 polish): the top band holds the banners and the Tray nudge, the
    /// bottom band the upgrade notices. Both sit in the board card's flow, so the board's content
    /// shrinks to make room and nothing covers it. Notices stack `STACK_GAP` apart.
    pub const STACK_GAP: f32 = 8.0;
    /// The banner text's average advance (12.5 pt medium): brd-02 measures 6.1 pt a
    /// character; the margin keeps a one-line guess from cutting the last word onto its own line.
    pub const CHAR_W: f32 = 6.3;
    /// Everything in the Accessibility banner but its text: padding, the Zap glyph (14), three
    /// gaps, the "Open Settings" pill (108), the dismiss button and the border.
    pub const AX_CHROME_W: f32 = PAD_LEFT + 14.0 + 3.0 * GAP + 108.0 + DISMISS + PAD_RIGHT + 2.0;
}

/// The image cropper (`ImageCropper.tsx`).
pub mod cropper {
    use crate::color::Rgba;

    /// Card `p-3` radius 20; header `px-1 pb-2.5`; stage 290 tall, radius 14.
    pub const PAD: f32 = 12.0;
    pub const RADIUS: f32 = 20.0;
    pub const HEADER_PAD_X: f32 = 4.0;
    pub const HEADER_PAD_BOTTOM: f32 = 10.0;
    pub const STAGE_H: f32 = 290.0;
    pub const STAGE_RADIUS: f32 = 14.0;
    /// The crop window keeps this margin inside the stage (react-easy-crop fits
    /// the crop area to the media; we leave a frame so the mask reads).
    pub const STAGE_MARGIN: f32 = 24.0;
    /// Zoom: 1×–3× in 0.2 steps; the pill sits 12 pt from the bottom.
    pub const ZOOM_MIN: f32 = 1.0;
    pub const ZOOM_MAX: f32 = 3.0;
    pub const ZOOM_STEP: f32 = 0.2;
    pub const ZOOM_BOTTOM: f32 = 12.0;
    pub const ZOOM_BUTTON: f32 = 24.0;
    pub const ZOOM_LABEL_W: f32 = 40.0;
    /// The mask outside the crop window and its outline.
    pub const MASK: Rgba = Rgba::black(0.5);
    pub const OUTLINE: Rgba = Rgba::white(0.5);
    /// Output: the longest side at most 640 px, JPEG quality 82.
    pub const OUT_MAX: u32 = 640;
    pub const JPEG_QUALITY: u8 = 82;
    /// Aspect ratios: folders 1.5, the avatar 1 (round).
    pub const FOLDER_ASPECT: f32 = 1.5;
    pub const AVATAR_ASPECT: f32 = 1.0;
}

/// The profile editor's preview block: `px-4 pb-4 pt-6 gap-2`, a 60 pt avatar.
pub mod profile {
    pub const PREVIEW_PAD_X: f32 = 16.0;
    pub const PREVIEW_PAD_TOP: f32 = 24.0;
    pub const PREVIEW_PAD_BOTTOM: f32 = 16.0;
    pub const PREVIEW_GAP: f32 = 8.0;
    pub const AVATAR: f32 = 60.0;
    /// Form: `space-y-3 px-3 pb-3 pt-3.5`; labels `mb-1`.
    pub const BODY_GAP: f32 = 12.0;
    pub const BODY_PAD_TOP: f32 = 14.0;
    pub const LABEL_GAP: f32 = 4.0;
}

/// The empty state (`EmptyState`): `py-16`, a 56 pt tile with radius 18, at most 300 wide.
pub mod empty {
    pub const PAD_Y: f32 = 64.0;
    pub const MAX_W: f32 = 300.0;
    pub const TILE: f32 = 56.0;
    pub const TILE_RADIUS: f32 = 18.0;
    pub const TILE_MB: f32 = 16.0;
    pub const CTA_H: f32 = 38.0;
    pub const CTA_RADIUS: f32 = 11.0;
    pub const CTA_PAD_X: f32 = 16.0;
    /// The floating glyph's travel (BRD-37: y 0 → −6 → 0 over 3.6 s).
    pub const FLOAT_Y: f32 = -6.0;
    pub const FLOAT_SECONDS: f32 = 3.6;
}

/// Text roles.
pub mod text {
    use super::*;

    /// Wordmark "quickboard": 14 extrabold, −0.025em.
    pub const WORDMARK: TextStyle =
        TextStyle::new(14.0, Weight::Extrabold).tracking(tracking::TIGHTISH);
    /// "New item": 13 semibold, −0.01em.
    pub const NEW_ITEM: TextStyle =
        TextStyle::new(13.0, Weight::Semibold).tracking(tracking::TIGHT);
    /// Nav rows and "Quick find": 12.5 medium (semibold when active).
    pub const NAV: TextStyle = TextStyle::new(12.5, Weight::Medium);
    pub const NAV_ACTIVE: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    /// Shortcut pills (⌘N, ⌘K): 10 medium / 10 regular.
    pub const SHORTCUT: TextStyle = TextStyle::new(10.0, Weight::Medium);
    pub const SHORTCUT_QUIET: TextStyle = TextStyle::new(10.0, Weight::Regular);
    /// Count badges: 11 medium.
    pub const BADGE: TextStyle = TextStyle::new(11.0, Weight::Medium);
    /// Profile card name (12.5 semibold, `leading-tight`) and status (10.5).
    pub const PROFILE_NAME: TextStyle =
        TextStyle::new(12.5, Weight::Semibold).leading(crate::typography::LINE_HEIGHT_TIGHT);
    pub const PROFILE_STATUS: TextStyle = TextStyle::new(10.5, Weight::Regular);
    /// Avatar initial: 13 extrabold (sidebar), 24 (profile editor).
    pub const AVATAR_INITIAL: TextStyle = TextStyle::new(13.0, Weight::Extrabold);
    pub const AVATAR_INITIAL_LARGE: TextStyle = TextStyle::new(24.0, Weight::Extrabold);
    /// Board title: 18 extrabold, −0.025em.
    pub const TITLE: TextStyle =
        TextStyle::new(18.0, Weight::Extrabold).tracking(tracking::TIGHTISH);
    /// Subtitle: 11.5, faint.
    pub const SUBTITLE: TextStyle = TextStyle::new(11.5, Weight::Regular);
    /// Search field text: 12.5.
    pub const SEARCH: TextStyle = TextStyle::new(12.5, Weight::Regular);
    /// Type trigger and Tray button: 12 medium.
    pub const CONTROL: TextStyle = TextStyle::new(12.0, Weight::Medium);
    /// Section labels: 11 bold uppercase, +0.06em.
    pub const SECTION: TextStyle = TextStyle::new(11.0, Weight::Bold).tracking(tracking::CAPS);
    /// Row title (12.5 semibold, −0.01em), value (11), type pill (10 medium), time (10.5).
    pub const ROW_TITLE: TextStyle =
        TextStyle::new(12.5, Weight::Semibold).tracking(tracking::TIGHT);
    pub const ROW_VALUE: TextStyle = TextStyle::new(11.0, Weight::Regular);
    pub const ROW_COPIED: TextStyle = TextStyle::new(11.0, Weight::Semibold);
    pub const ROW_TYPE: TextStyle = TextStyle::new(10.0, Weight::Medium);
    pub const ROW_TIME: TextStyle = TextStyle::new(10.5, Weight::Regular);
    /// Folder name (13.5 bold, −0.012em), count (12.5 semibold, unit medium), footer (10.5).
    pub const FOLDER_NAME: TextStyle =
        TextStyle::new(13.5, Weight::Bold).tracking(tracking::TIGHT_012);
    pub const FOLDER_COUNT: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    pub const FOLDER_UNIT: TextStyle = TextStyle::new(12.5, Weight::Medium);
    pub const FOLDER_FOOTER: TextStyle = TextStyle::new(10.5, Weight::Medium);
    pub const FOLDER_OPEN: TextStyle = TextStyle::new(10.5, Weight::Semibold);
    /// Menu items: 13 (semibold when chosen).
    pub const MENU_ITEM: TextStyle = TextStyle::new(13.0, Weight::Regular);
    pub const MENU_ITEM_ACTIVE: TextStyle = TextStyle::new(13.0, Weight::Semibold);
    /// Field labels: 11 semibold, muted.
    pub const FIELD_LABEL: TextStyle = TextStyle::new(11.0, Weight::Semibold);
    /// Validation text: 11.
    pub const FIELD_ERROR: TextStyle = TextStyle::new(11.0, Weight::Regular);
    /// `.qb-input` text: 13.5; code values 12.5 mono.
    pub const INPUT: TextStyle = crate::typography::role::INPUT;
    pub const INPUT_CODE: TextStyle = TextStyle::new(12.5, Weight::Regular);
    /// Header preview title (17 extrabold, −0.02em) and subtitle (12).
    pub const PREVIEW_TITLE: TextStyle =
        TextStyle::new(17.0, Weight::Extrabold).tracking(tracking::TIGHTER);
    pub const PREVIEW_SUBTITLE: TextStyle = TextStyle::new(12.0, Weight::Regular);
    /// Segments: 12 semibold.
    pub const SEGMENT: TextStyle = TextStyle::new(12.0, Weight::Semibold);
    /// The Confidential row: title 13 semibold, help 11.5.
    pub const SWITCH_TITLE: TextStyle = TextStyle::new(13.0, Weight::Semibold);
    pub const SWITCH_HELP: TextStyle = TextStyle::new(11.5, Weight::Regular);
    /// Buttons: submit 14, save and detail actions 13.5, dialog 12.5, all semibold.
    pub const SUBMIT: TextStyle = TextStyle::new(14.0, Weight::Semibold);
    pub const BUTTON: TextStyle = TextStyle::new(13.5, Weight::Semibold);
    pub const BUTTON_SMALL: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    /// The folder editor's Delete (13 semibold) and the dashed pickers (12.5 medium).
    pub const BUTTON_DELETE: TextStyle = TextStyle::new(13.0, Weight::Semibold);
    pub const PICKER: TextStyle = TextStyle::new(12.5, Weight::Medium);
    pub const PICKER_FILE: TextStyle = TextStyle::new(13.0, Weight::Regular);
    /// Detail title (21 extrabold, −0.025em), meta (12; env medium), chip (11.5 semibold).
    pub const DETAIL_TITLE: TextStyle =
        TextStyle::new(21.0, Weight::Extrabold).tracking(tracking::TIGHTISH);
    pub const DETAIL_META: TextStyle = TextStyle::new(12.0, Weight::Regular);
    pub const DETAIL_META_ENV: TextStyle = TextStyle::new(12.0, Weight::Medium);
    pub const DETAIL_CHIP: TextStyle = TextStyle::new(11.5, Weight::Semibold);
    /// Value box text: 13.5 (code 12.5 mono, secrets 14 mono, dots 15 mono), file note 12.5.
    pub const DETAIL_VALUE: TextStyle = TextStyle::new(13.5, Weight::Regular);
    pub const DETAIL_SECRET: TextStyle = TextStyle::new(14.0, Weight::Regular);
    pub const DETAIL_DOTS: TextStyle = TextStyle::new(15.0, Weight::Regular);
    pub const DETAIL_NOTE: TextStyle = TextStyle::new(12.5, Weight::Regular);
    /// "Touch ID to reveal": 12 semibold.
    pub const REVEAL: TextStyle = TextStyle::new(12.0, Weight::Semibold);
    /// Popover section labels: 10.5 bold uppercase, +0.05em; env pills 12 medium.
    pub const POPOVER_LABEL: TextStyle =
        TextStyle::new(10.5, Weight::Bold).tracking(tracking::CAPS_MIN);
    pub const POPOVER_PILL: TextStyle = TextStyle::new(12.0, Weight::Medium);
    /// Confirm: title 15 extrabold −0.02em, message 12.5 relaxed.
    pub const CONFIRM_TITLE: TextStyle =
        TextStyle::new(15.0, Weight::Extrabold).tracking(tracking::TIGHTER);
    pub const CONFIRM_MESSAGE: TextStyle =
        TextStyle::new(12.5, Weight::Regular).leading(crate::typography::LINE_HEIGHT_RELAXED);
    /// Cropper title (14 extrabold, −0.02em) and zoom readout (11 semibold).
    pub const CROPPER_TITLE: TextStyle =
        TextStyle::new(14.0, Weight::Extrabold).tracking(tracking::TIGHTER);
    pub const ZOOM: TextStyle = TextStyle::new(11.0, Weight::Semibold);
    /// Profile editor: name 15.5 extrabold −0.02em, status 11.5 (both `leading-tight`).
    pub const PROFILE_PREVIEW_NAME: TextStyle = TextStyle::new(15.5, Weight::Extrabold)
        .tracking(tracking::TIGHTER)
        .leading(crate::typography::LINE_HEIGHT_TIGHT);
    pub const PROFILE_PREVIEW_STATUS: TextStyle =
        TextStyle::new(11.5, Weight::Regular).leading(crate::typography::LINE_HEIGHT_TIGHT);
    /// Palette: field 14.5, title 13.5 semibold, meta 11.5, hint 11.
    pub const PALETTE_INPUT: TextStyle = TextStyle::new(14.5, Weight::Regular);
    pub const PALETTE_TITLE: TextStyle = TextStyle::new(13.5, Weight::Semibold);
    pub const PALETTE_META: TextStyle = TextStyle::new(11.5, Weight::Regular);
    pub const PALETTE_HINT: TextStyle = TextStyle::new(11.0, Weight::Regular);
    /// Toasts: 12.5 semibold.
    pub const TOAST: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    /// Banners (12.5 medium), their buttons (12 semibold, quiet 12 medium), nudge text 12.5 semibold.
    pub const BANNER: TextStyle = TextStyle::new(12.5, Weight::Medium);
    pub const BANNER_BUTTON: TextStyle = TextStyle::new(12.0, Weight::Semibold);
    pub const BANNER_QUIET: TextStyle = TextStyle::new(12.0, Weight::Medium);
    pub const NUDGE: TextStyle = TextStyle::new(12.5, Weight::Semibold);
    /// Empty state: heading 16 bold −0.01em, text 13 relaxed, CTA 13 semibold.
    pub const EMPTY_TITLE: TextStyle = TextStyle::new(16.0, Weight::Bold).tracking(tracking::TIGHT);
    pub const EMPTY_TEXT: TextStyle =
        TextStyle::new(13.0, Weight::Regular).leading(crate::typography::LINE_HEIGHT_RELAXED);
    pub const EMPTY_CTA: TextStyle = TextStyle::new(13.0, Weight::Semibold);
}

/// Icon sizes and the lucide stroke widths they were drawn with.
pub mod icon {
    /// "New item" plus (16, 2.1); "Quick find" bolt (16, 1.8).
    pub const NEW: (f32, f32) = (16.0, 2.1);
    pub const FIND: (f32, f32) = (16.0, 1.8);
    /// Nav icons (16, 1.85).
    pub const NAV: (f32, f32) = (16.0, 1.85);
    /// "Environments" chevron (13, 2) and its + (13, 2.3); manage dots (14, 2).
    pub const ENV_CHEVRON: (f32, f32) = (13.0, 2.0);
    pub const ENV_ADD: (f32, f32) = (13.0, 2.3);
    pub const MANAGE: (f32, f32) = (14.0, 2.0);
    /// Profile chevrons (16, 2).
    pub const PROFILE_CHEVRON: (f32, f32) = (16.0, 2.0);
    /// Back arrow (17, 2); search (15, 2); controls (13, 2).
    pub const BACK: (f32, f32) = (17.0, 2.0);
    pub const SEARCH: (f32, f32) = (15.0, 2.0);
    pub const CONTROL: (f32, f32) = (13.0, 2.0);
    /// Menu item icons (15, 1.85) and the check (14, 2).
    pub const MENU: (f32, f32) = (15.0, 1.85);
    pub const MENU_CHECK: (f32, f32) = (14.0, 2.0);
    /// Row tile glyph (18, 1.9); row actions (14, 2).
    pub const ROW: (f32, f32) = (18.0, 1.9);
    pub const ROW_ACTION: (f32, f32) = (14.0, 2.0);
    /// Folder edit dots (15, 2).
    pub const FOLDER_EDIT: (f32, f32) = (15.0, 2.0);
    /// Header close / favourite (15, 2).
    pub const HEADER: (f32, f32) = (15.0, 2.0);
    /// Preview tile glyph (22, 1.9); detail badge (26, 1.85).
    pub const PREVIEW: (f32, f32) = (22.0, 1.9);
    pub const BADGE: (f32, f32) = (26.0, 1.85);
    /// Detail action icons (16, 2); Touch ID (13, 2).
    pub const ACTION: (f32, f32) = (16.0, 2.0);
    pub const FINGERPRINT: (f32, f32) = (13.0, 2.0);
    /// Type segments (13, 2); the Confidential tile (16, 2); file picker clip (15, 2).
    pub const SEGMENT: (f32, f32) = (13.0, 2.0);
    pub const CONFIDENTIAL: (f32, f32) = (16.0, 2.0);
    pub const PAPERCLIP: (f32, f32) = (15.0, 2.0);
    /// Swatch check (14, 2.75); profile swatch check (13, 2.75).
    pub const SWATCH_CHECK: (f32, f32) = (14.0, 2.75);
    pub const AVATAR_SWATCH_CHECK: (f32, f32) = (13.0, 2.75);
    /// Environment icon grid (17, 1.85); customize grid (15, 1.8).
    pub const ICON_GRID: (f32, f32) = (17.0, 1.85);
    pub const POPOVER_GRID: (f32, f32) = (15.0, 1.8);
    /// Submit plus/check (17, 2.4), done check (18, 2.6).
    pub const SUBMIT: (f32, f32) = (17.0, 2.4);
    pub const SUBMIT_DONE: (f32, f32) = (18.0, 2.6);
    /// Delete buttons (15, 2.1); dashed picker image (14, 2); remove X (15, 2).
    pub const DELETE: (f32, f32) = (15.0, 2.1);
    pub const PICKER: (f32, f32) = (14.0, 2.0);
    /// Palette search (17, 2) and row glyph (18, 1.9).
    pub const PALETTE_SEARCH: (f32, f32) = (17.0, 2.0);
    /// Toast glyphs (14, 2.6 for checks, 2.2 for the rest).
    pub const TOAST: (f32, f32) = (14.0, 2.2);
    pub const TOAST_CHECK: (f32, f32) = (14.0, 2.6);
    /// Banner glyphs (14, 2.2), dismiss (14, 2), nudge check (13, 2.6), notice buttons (13, 2).
    pub const BANNER: (f32, f32) = (14.0, 2.2);
    pub const DISMISS: (f32, f32) = (14.0, 2.0);
    pub const NUDGE_CHECK: (f32, f32) = (13.0, 2.6);
    pub const NOTICE_BUTTON: (f32, f32) = (13.0, 2.0);
    /// Cropper zoom (14, 2); empty-state glyph (24, 1.6) and CTA plus (15, 2.2).
    pub const ZOOM: (f32, f32) = (14.0, 2.0);
    pub const EMPTY: (f32, f32) = (24.0, 1.6);
    pub const EMPTY_CTA: (f32, f32) = (15.0, 2.2);
}

/// The view zoom between Home, a folder and Favorites (BRD-30): a folder
/// zooms from 56%, Home from 110%, both from an 18 pt blur.
pub mod zoom {
    pub const FOLDER_SCALE: f32 = 0.56;
    pub const HOME_SCALE: f32 = 1.1;
    pub const BLUR: f32 = 18.0;
    /// Home's origin: centre, 28% down.
    pub const HOME_ORIGIN_Y: f32 = 0.28;
}

/// Row enter (BRD-33): from `y 8`, 20 ms apart, at most 12 steps.
pub mod rows_motion {
    pub const ENTER_Y: f32 = 8.0;
    pub const STAGGER: f32 = 0.02;
    pub const STAGGER_CAP: usize = 12;
    /// The new-row mint (BRD-55): rises 9 pt while its tile tint fades over 1.15 s.
    pub const MINT_RISE: f32 = -9.0;
    pub const MINT_SECONDS: f64 = 1.15;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shell_adds_up_to_the_reference_window() {
        // brd-13: an 800 pt window, 8 pt frame and gap, a 226 pt sidebar; the
        // board card spans the rest (550 pt, 1100 px at 2×).
        let board = crate::window::MAIN.width
            - 2.0 * crate::space::SHELL_PADDING
            - crate::space::SIDEBAR_WIDTH
            - crate::space::SHELL_GAP;
        assert_eq!(board, 550.0);
        // The default window keeps the full search placeholder; the minimum one doesn't.
        assert!(board >= header::SEARCH_FULL_FROM);
        let min_board = 640.0
            - 2.0 * crate::space::SHELL_PADDING
            - crate::space::SIDEBAR_WIDTH
            - crate::space::SHELL_GAP;
        assert!(min_board < header::SEARCH_FULL_FROM);
        // The board's text column starts 20 pt into the card.
        assert_eq!(header::PAD_X, 20.0);
        // The reference window is narrower than the wide breakpoint.
        assert_eq!(
            crate::window::MAIN.width.min(header::WIDE_FROM),
            crate::window::MAIN.width
        );
    }

    #[test]
    fn a_one_line_banner_is_a_pill() {
        assert_eq!(banner::LINE_H, 2.0 * banner::RADIUS);
        const { assert!(banner::STACK_GAP >= banner::NOTICE_GAP) };
        assert_eq!(banner::AX_CHROME_W, 202.0);
    }

    #[test]
    fn the_switch_knob_travels_inside_its_track() {
        assert_eq!(switch::TRAVEL, 20.0);
        assert_eq!(switch::KNOB + 2.0 * switch::INSET, switch::H);
    }

    #[test]
    fn modal_headers_are_concentric_with_their_cards() {
        // A modal card's header tile sits in the 8 pt frame.
        assert_eq!(
            crate::radius::concentric(crate::radius::MODAL, modal::FRAME),
            crate::radius::INNER
        );
        // The folder body inside an 8 pt padded card of radius 16 is 13: the reference's,
        // a touch over the strictly concentric 8.
        assert_eq!(folder::BODY_RADIUS, 13.0);
        assert_eq!(folder::RADIUS - folder::PAD, 8.0);
    }

    #[test]
    fn rows_are_as_tall_as_the_reference() {
        // brd-08: rows are 50.5 pt (101 px) apart: 7 + 18.75 + 16.5 + 7 + the 1 pt divider.
        let row = 2.0 * crate::density::COMFORTABLE.row_padding_y
            + text::ROW_TITLE.line_height
            + text::ROW_VALUE.line_height;
        assert!((row - 49.25).abs() < 1e-3, "{row}");
    }

    #[test]
    fn toasts_and_banners_are_the_catalogs() {
        assert_eq!(toast::SECONDS, 2.2);
        assert_eq!(toast::MAX, 3);
        assert_eq!(BANNER[1].spread, -12.0);
        assert_eq!(NOTICE[1].color.a, 0.32);
        assert_eq!(ink::UPDATE_PROGRESS.a, 0.18);
        assert_eq!(palette::MAX, 8);
        assert_eq!(cropper::JPEG_QUALITY, 82);
    }
}
