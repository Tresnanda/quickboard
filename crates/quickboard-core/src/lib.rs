//! Quickboard's UI-free domain core.
//!
//! Everything a UI needs goes through [`Core`]: open it with [`Core::open`] and
//! a [`platform::KeyProvider`], then call its operations. Confidential egress
//! takes a [`platform::Authorizer`]. OS-specific work lives behind the traits in
//! [`platform`] (ADR 0004); this crate never depends on a UI framework or an OS
//! API, and builds and tests on any platform.
//!
//! On-disk format v5 and its migrations are described in `migrate.rs`,
//! `crypto.rs` and `blobs.rs` (ADR 0005). Storage is private: apps reach it
//! only through [`Core`], which tells subscribers what changed
//! ([`Core::subscribe`], [`Change`]).

pub mod appearance;
pub mod backup;
mod blobs;
pub mod clipboard;
pub mod clips;
mod cover_cache;
pub mod covers;
pub mod crypto;
pub mod events;
mod failpoint;
pub mod files;
mod fsutil;
pub mod gate;
mod handle;
mod history;
pub mod kv;
pub mod legacy;
mod migrate;
pub mod mime;
pub mod model;
pub mod platform;
pub mod quarantine;
pub mod recovery;
mod seal;
pub mod search;
mod serde_util;
pub mod staging;
mod store;
pub mod taxonomy;
mod thumb;
pub mod tray;

#[cfg(test)]
mod fakes;
#[cfg(test)]
mod tests;

pub use appearance::{Appearance, AppearanceEntry, AppearancePatch, CoverHue, OwnerKind};
pub use backup::{BackupImport, BackupPreview};
pub use blobs::BlobReader;
pub use clips::{Clip, ClipKind, ClipLimits};
pub use covers::{CoverStyle, Tint};
pub use events::Change;
pub use handle::{Core, OpenError, Paths};
pub use kv::{Density, Flags, FlagsPatch, Profile, ProfilePatch, Settings, SettingsPatch};
pub use legacy::{LegacyImport, LEGACY_KEYS};
pub use model::{FileInfo, Item, Kind};
pub use quarantine::QuarantineNotice;
pub use recovery::{RecoveryError, RecoveryStatus};
pub use taxonomy::{Category, Environment, UNCATEGORIZED};
pub use tray::{CommitEntry, EntryKind, TrayEntry};
