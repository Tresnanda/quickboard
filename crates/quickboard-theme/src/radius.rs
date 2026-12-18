//! Corner radii in points. Radii are concentric: an outer radius is the inner
//! radius plus the [`FRAME`] inset (`--r-*` in `src/index.css`).

/// Modal cards (`--r-modal`).
pub const MODAL: f32 = 28.0;
/// Sheets (`--r-sheet`).
pub const SHEET: f32 = 24.0;
/// A media tile inside an 8 pt-framed modal (`--r-inner`).
pub const INNER: f32 = 20.0;
/// Cards on the board (`--r-card`).
pub const CARD: f32 = 16.0;
/// Inputs and pills (`--r-pill`); `.qb-input` uses it.
pub const PILL: f32 = 11.0;
/// Icon tiles (`--r-tile`).
pub const TILE: f32 = 10.0;
/// The inset frame around nested media (`--frame`): outer = inner + frame.
pub const FRAME: f32 = 8.0;

/// shadcn's `--radius` (0.75rem) and its `lg`/`md`/`sm` steps.
pub const LG: f32 = 12.0;
pub const MD: f32 = 10.0;
pub const SM: f32 = 8.0;

/// Shell cards: sidebar, board and the Tray card (literal `18px`).
pub const SHELL: f32 = 18.0;
/// Summon card (literal `22px`).
pub const SUMMON_CARD: f32 = 22.0;
/// Summon selection card and the full-photo preview (literal `14px`).
pub const SELECTION: f32 = 14.0;
/// Popups such as Select and Combobox menus (literal `12px`).
pub const POPUP: f32 = 12.0;
/// Kbd caps (literal `6px`).
pub const KBD: f32 = 6.0;
/// Tailwind `rounded-full`: use half the shorter side.
pub const FULL: f32 = f32::INFINITY;

/// The radius of a box inset by `inset` inside a box of radius `outer`.
pub fn concentric(outer: f32, inset: f32) -> f32 {
    (outer - inset).max(0.0)
}

/// Literal radii in components and how often each appears, for reference:
/// `full`×82, 9×29, 11×23, 10×22, 8×19, 14×17, 7×15, 12×14, 18×6, 20×5,
/// 13×5, 6×4, 16×3, 5×3, 26×2, 22×2, 15×2, 17×1.
pub const LITERAL_USAGE: &[(f32, u32)] = &[
    (FULL, 82),
    (9.0, 29),
    (11.0, 23),
    (10.0, 22),
    (8.0, 19),
    (14.0, 17),
    (7.0, 15),
    (12.0, 14),
    (18.0, 6),
    (20.0, 5),
    (13.0, 5),
    (6.0, 4),
    (16.0, 3),
    (5.0, 3),
    (26.0, 2),
    (22.0, 2),
    (15.0, 2),
    (17.0, 1),
];

#[cfg(test)]
mod tests {
    #[test]
    fn modal_is_concentric_with_inner_tile() {
        assert_eq!(super::concentric(super::MODAL, super::FRAME), super::INNER);
    }
}
