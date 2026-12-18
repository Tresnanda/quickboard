//! Blur, vibrancy and grain.
//!
//! The old app uses no native vibrancy (no `NSVisualEffectView`): every blur
//! is a CSS backdrop or filter blur. Radii are CSS blur radii in points.
//! Animated entrance blurs belong to their motion sites (see `motion`).

/// Whether any surface uses native vibrancy. None does.
pub const NATIVE_VIBRANCY: bool = false;

/// Backdrop blurs on overlays, scrims and drop targets.
pub mod backdrop {
    /// `backdrop-blur-[2px]`: detail scrim (×4).
    pub const XS: f32 = 2.0;
    /// `backdrop-blur-[3px]`: sheet and confirm scrims (×8).
    pub const SCRIM: f32 = 3.0;
    /// `backdrop-blur-sm`: close buttons over media, chips (×12).
    pub const SM: f32 = 4.0;
    /// `backdrop-blur`: (×3).
    pub const DEFAULT: f32 = 8.0;
    /// `backdrop-blur-md`: drop overlays (×3).
    pub const MD: f32 = 12.0;
}

/// Static filter blurs on decoration.
pub mod filter {
    /// Onboarding ambient orbs (`blur-[64px]`).
    pub const ORB: f32 = 64.0;
    /// `blur-2xl`.
    pub const XL2: f32 = 40.0;
    /// `blur-3xl` (onboarding logo glow).
    pub const XL3: f32 = 64.0;
    /// The masked-value dots' static blur (SHT-07).
    pub const SECRET_DOTS: f32 = 0.5;
}

/// `.qb-grain`: fractal-noise film grain over gradient covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grain {
    /// Size the noise tile is drawn at.
    pub tile: f32,
    /// Size of the SVG the noise is generated in (scaled down to `tile`).
    pub source_size: f32,
    /// `feTurbulence type="fractalNoise"` base frequency and octaves.
    pub base_frequency: f32,
    pub octaves: u32,
    /// Desaturated, then blended with `mix-blend-mode: overlay` at this opacity.
    pub opacity: f32,
}

pub const GRAIN: Grain = Grain {
    tile: 116.0,
    source_size: 130.0,
    base_frequency: 0.9,
    octaves: 2,
    opacity: 0.07,
};
