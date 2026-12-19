//! Quickboard's native app shell on Rune (M2, spec #7): three windows (the board, the Summon
//! panel, the Tray) over one [`quickboard_core::Core`], global shortcuts, the menu-bar icon, and
//! the platform pieces core's traits need. Every line of Rune code in the project lives in this
//! crate (ADR 0002). M3 brings the Summon panel ([`summon`]), M4 the Tray ([`tray`]), M5 the
//! board ([`board`]) and the shared primitives ([`ui`]), M6 Settings, onboarding and the recovery
//! screen ([`settings`], [`onboarding`], [`recovery`]); [`main_window`] layers them.
//!
//! - [`app::build`] makes the `rune::App`; `main` runs it, tests drive it headless.
//! - [`core_link`] opens core off the UI thread and feeds its change events into [`state`].
//! - [`platform`] and [`keys`] implement core's platform traits.
//! - [`identity`] picks dogfood (ADR 0003) or production (`--features production`, v1.0.0);
//!   [`import`] copies real data into dogfood; [`login`] is "Open at Login".
//! - [`updater`] and [`update_flow`] update the production app after v1.0.0; [`cutover`] is its
//!   one-time move off the Tauri app.

pub mod app;
pub mod board;
pub mod core_link;
pub mod cutover;
pub mod demo;
pub mod identity;
pub mod images;
pub mod import;
pub mod keys;
pub mod launch;
pub mod login;
pub mod main_window;
pub mod menu_bar;
pub mod motion;
pub mod onboarding;
pub mod paste;
pub mod placement;
pub mod platform;
pub mod real_demo;
pub mod recovery;
pub mod settings;
pub mod state;
pub mod style;
pub mod summon;
pub mod thumbs;
pub mod tray;
pub mod ui;
pub mod update_flow;
pub mod updater;
pub mod views;
