//! Density, Settings → Appearance: comfortable (default) or compact.
//!
//! Compact is applied by `[data-density="compact"]` rules in `src/index.css`.
//! Only two of them reach a live element: item-row padding and folder-card
//! height. The `.qb-masonry` gap rules (15/11 pt) style a class no component
//! uses, so the folder grid gap is 12 pt in both densities.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

/// The values that change with density.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DensityMetrics {
    /// Item row vertical padding (`py-[7px]`, compact `[data-row]` 4 pt).
    pub row_padding_y: f32,
    /// Folder card minimum height (`min-h-[132px]`, compact 128 pt).
    pub folder_card_min_height: f32,
    /// Folder grid gap; unchanged by density in code.
    pub folder_grid_gap: f32,
}

pub const COMFORTABLE: DensityMetrics = DensityMetrics {
    row_padding_y: 7.0,
    folder_card_min_height: 132.0,
    folder_grid_gap: crate::space::FOLDER_GRID_GAP,
};

pub const COMPACT: DensityMetrics = DensityMetrics {
    row_padding_y: 4.0,
    folder_card_min_height: 128.0,
    folder_grid_gap: crate::space::FOLDER_GRID_GAP,
};

impl Density {
    pub const fn metrics(self) -> DensityMetrics {
        match self {
            Density::Comfortable => COMFORTABLE,
            Density::Compact => COMPACT,
        }
    }

    /// The setting's stored value.
    pub const fn key(self) -> &'static str {
        match self {
            Density::Comfortable => "comfortable",
            Density::Compact => "compact",
        }
    }
}

/// The unused `.qb-masonry` gaps the catalog lists, kept for reference only.
pub const DEAD_MASONRY_GAP: (f32, f32) = (15.0, 11.0);
