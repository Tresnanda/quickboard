//! Quickboard's design foundation ("Soft Paper"), as plain Rust data.
//!
//! Every screen of the Rune app builds from this crate: colours, the 12 tints,
//! radii, shadows, spacing, type, blur, window geometry, density, motion
//! presets, the Hugeicons set and the bundled Plus Jakarta Sans. The crate has
//! no dependencies and knows nothing about Rune; the app crate converts these
//! values into Rune types (issue #7, ADR 0002).
//!
//! The source of truth is the v0.2.5 Tauri + React app as recorded in
//! `reference/m0/` (motion catalog, screens, recordings), cross-checked
//! against the code. Where the two disagree the code wins; each case is listed
//! in `docs/design/tokens.md`. There is one theme, light. Sizes are logical
//! points (CSS px on the old app), durations are seconds.

pub mod board;
pub mod color;
pub mod density;
pub mod effects;
pub mod font;
pub mod icons;
pub mod motion;
pub mod onboarding;
pub mod radius;
pub mod settings;
pub mod shadow;
pub mod space;
pub mod summon;
pub mod tint;
pub mod tray;
pub mod typography;
pub mod window;

pub use color::Rgba;
pub use density::Density;
pub use icons::Icon;
pub use tint::{Tint, TintName};
