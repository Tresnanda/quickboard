//! Spacing in points: the Tailwind 4 pt scale plus the app's structural
//! constants. Arbitrary values components use are kept where they define a
//! layout. Density-dependent values are in [`crate::density`].

/// Tailwind spacing step `n` (`p-2` = `tw(2.0)` = 8 pt).
pub const fn tw(n: f32) -> f32 {
    n * 4.0
}

/// The scale components use most: 0.5, 1, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10.
pub const SCALE: [f32; 11] = [2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 24.0, 32.0, 40.0];

/// Outer frame of the main window (`p-2`).
pub const SHELL_PADDING: f32 = 8.0;
/// Gap between sidebar and board (`gap-2`).
pub const SHELL_GAP: f32 = 8.0;
/// Sidebar card width.
pub const SIDEBAR_WIDTH: f32 = 226.0;
/// Folder grid gap (`gap-3`), both densities.
pub const FOLDER_GRID_GAP: f32 = 12.0;
/// Folder grid column track: `minmax(min(100%, 132px), 178px)`, auto-fill.
pub const FOLDER_COLUMN_MIN: f32 = 132.0;
pub const FOLDER_COLUMN_MAX: f32 = 178.0;
/// Item row horizontal padding (`px-3`) and gap (`gap-2.5`).
pub const ROW_PADDING_X: f32 = 12.0;
pub const ROW_GAP: f32 = 10.0;

/// `.qb-input`: height, horizontal padding, text size.
pub const INPUT_HEIGHT: f32 = 42.0;
pub const INPUT_PADDING_X: f32 = 13.0;

/// Summon search row height (SUM-08) and result icon tile (SUM-16).
pub const SUMMON_INPUT_HEIGHT: f32 = 58.0;
pub const SUMMON_TILE: f32 = 36.0;
/// Summon divider side inset (`mx-[14px]`).
pub const SUMMON_DIVIDER_INSET: f32 = 14.0;
/// Summon chip padding (`px-2.5 py-1`) and gap.
pub const CHIP_PADDING_X: f32 = 10.0;
pub const CHIP_PADDING_Y: f32 = 4.0;
pub const CHIP_GAP: f32 = 6.0;

/// Tray row tiles: board rows 36, clip rows 28.
pub const TRAY_TILE: f32 = 36.0;
pub const TRAY_CLIP_TILE: f32 = 28.0;

/// `.qb-scroll`: scrollbar width and the transparent border around the thumb.
pub const SCROLLBAR_WIDTH: f32 = 10.0;
pub const SCROLLBAR_THUMB_INSET: f32 = 3.0;
