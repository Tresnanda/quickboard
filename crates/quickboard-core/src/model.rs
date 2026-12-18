use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    Text,
    File,
}

/// One Item as the board lists it: everything but its body.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Item {
    pub id: String,
    pub label: String,
    pub kind: Kind,
    /// The Category's name (decrypted); see `category_id`.
    pub category: String,
    pub category_id: String,
    pub confidential: bool,
    pub pinned: bool,
    /// Milliseconds since the Unix epoch, like every timestamp in core.
    pub created_at: i64,
    pub updated_at: i64,
    pub last_used_at: i64,
    pub use_count: i64,
    /// The Environment's name (decrypted); see `environment_id`.
    pub environment: String,
    pub environment_id: String,
    /// File items only: the stored mime (e.g. "image/png"), surfaced so the UI can
    /// classify by the file's real type rather than its title. `None` for text items
    /// and confidential files (whose mime is only kept encrypted).
    #[serde(default)]
    pub mime: Option<String>,
}

/// A file Item's metadata, decrypted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileInfo {
    pub filename: String,
    pub mime: String,
    /// Plaintext size in bytes.
    pub size: u64,
}
