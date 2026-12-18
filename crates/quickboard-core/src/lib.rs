//! Quickboard's UI-free domain core.
//!
//! Everything a UI needs goes through [`Core`]: open it with [`Core::open`] and
//! a [`platform::KeyProvider`], then call its operations. Confidential egress
//! takes a [`platform::Authorizer`]. OS-specific work lives behind the traits in
//! [`platform`] (ADR 0004); this crate never depends on a UI framework or an OS
//! API, and builds and tests on any platform.
//!
//! The lower layers (`store`, `blobs`, `crypto`) stay public while the format
//! work in M1 is under way; apps should not call them directly.

pub mod blobs;
pub mod clipboard;
pub mod crypto;
pub mod files;
pub mod gate;
mod handle;
pub mod keys;
pub mod mime;
pub mod model;
pub mod platform;
pub mod staging;
pub mod store;

#[cfg(test)]
mod fakes;

pub use handle::{Core, OpenError, Paths};
pub use model::{Item, Kind};
