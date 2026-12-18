//! Quickboard's native app shell on Rune (M2, spec #7): three windows (the board, the Summon
//! panel, the Tray) over one [`quickboard_core::Core`], global shortcuts, the menu-bar icon, and
//! the platform pieces core's traits need. Every line of Rune code in the project lives in this
//! crate (ADR 0002); the screens themselves arrive in M3–M6.
//!
//! - [`app::build`] makes the `rune::App`; `main` runs it, tests drive it headless.
//! - [`core_link`] opens core off the UI thread and feeds its change events into [`state`].
//! - [`platform`] and [`keys`] implement core's platform traits.
//! - [`identity`] is the dogfood identity (ADR 0003); [`import`] copies real data into it.

pub mod app;
pub mod core_link;
pub mod demo;
pub mod identity;
pub mod import;
pub mod keys;
pub mod launch;
pub mod menu_bar;
pub mod paste;
pub mod platform;
pub mod state;
pub mod views;
