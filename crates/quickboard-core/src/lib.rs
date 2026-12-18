//! Quickboard's UI-free domain core.
//!
//! Everything a UI needs goes through [`Core`]: open it with [`Core::open`] and
//! a [`platform::KeyProvider`], then call its operations. Confidential egress
//! takes a [`platform::Authorizer`]. OS-specific work lives behind the traits in
//! [`platform`] (ADR 0004); this crate never depends on a UI framework or an OS
//! API, and builds and tests on any platform.
//!
//! On-disk format v2 and its migrations are described in `migrate.rs`,
//! `crypto.rs` and `blobs.rs` (ADR 0005). Storage is private: apps reach it
//! only through [`Core`].

mod blobs;
pub mod clipboard;
pub mod crypto;
mod failpoint;
pub mod files;
mod fsutil;
pub mod gate;
mod handle;
mod history;
mod migrate;
pub mod mime;
pub mod model;
pub mod platform;
pub mod staging;
mod store;

#[cfg(test)]
mod fakes;
#[cfg(test)]
mod tests;

pub use blobs::BlobReader;
pub use handle::{Core, OpenError, Paths};
pub use model::{FileInfo, Item, Kind};
