//! Quarantine (ADR 0005 refinement): what a migration couldn't read is set
//! aside, not allowed to block the upgrade.
//!
//! Each migration that sets something aside gets one folder:
//!
//! ```text
//! <data>/quarantine/<ms>-v<from>-v<to>/
//!   manifest.json        what is here and why (ids and reasons, no content)
//!   <entry>.row.qb       the raw database row, as JSON sealed with the DEK
//!   <entry>.blob         a raw copy of its file blob, byte for byte
//!   <entry>.clips        a raw copy of an unreadable Clipboard history file
//! ```
//!
//! Row dumps are sealed (record binding `quarantine:<entry>`) because a
//! v0.2.5 row holds plaintext labels; ciphertext columns are kept verbatim
//! inside, so nothing is lost. Blob and history copies are ciphertext as they
//! were.
//!
//! The folder is built as `<name>.partial` while the migration runs, and only
//! renamed once its commit is durable. A failed migration removes it; a crash
//! leaves it for [`settle`], which keeps it when the database reached the
//! migration's target version (the commit happened) and removes it otherwise.
//! The UI shows one notice per folder ([`notice`], [`mark_seen`]).

use std::path::{Path, PathBuf};

use base64::Engine as _;
use serde::{Deserialize, Serialize};

use crate::crypto::{field, seal, Binding, DataKey, KeyId};
use crate::fsutil;

pub(crate) const DIR: &str = "quarantine";
const MANIFEST: &str = "manifest.json";
const PARTIAL: &str = ".partial";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(crate) struct Manifest {
    pub format: u32,
    pub from: i64,
    pub to: i64,
    pub created_at: i64,
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub seen_at: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(crate) struct Entry {
    pub id: String,
    /// "item" or "clipboard_history".
    pub kind: String,
    #[serde(default)]
    pub item_id: Option<String>,
    /// Why it couldn't be read. Never contains content.
    pub reason: String,
    /// File names in the folder that belong to this entry.
    pub files: Vec<String>,
}

/// What the UI shows once: how many things were set aside, and where.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QuarantineNotice {
    pub count: u32,
    pub folder: String,
}

/// One migration's quarantine, built lazily: nothing is created unless
/// something is set aside.
pub(crate) struct Quarantine {
    root: PathBuf,
    name: String,
    manifest: Manifest,
}

fn uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

impl Quarantine {
    pub(crate) fn new(data_dir: &Path, from: i64, to: i64, now: i64) -> Self {
        Quarantine {
            root: data_dir.join(DIR),
            name: format!("{now}-v{from}-v{to}"),
            manifest: Manifest {
                format: 1,
                from,
                to,
                created_at: now,
                entries: Vec::new(),
                seen_at: None,
            },
        }
    }

    fn partial(&self) -> PathBuf {
        self.root.join(format!("{}{PARTIAL}", self.name))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.manifest.entries.is_empty()
    }

    fn write_file(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        fsutil::atomic_write(&self.partial().join(name), bytes)
            .map_err(|e| format!("could not quarantine {name}: {e}"))
    }

    /// Set aside an unreadable Item row (sealed) and, if it has one, a raw
    /// copy of its blob file.
    pub(crate) fn add_item(
        &mut self,
        key: &DataKey,
        key_id: KeyId,
        item_id: &str,
        reason: &str,
        row: &serde_json::Value,
        blob: Option<&Path>,
    ) -> Result<(), String> {
        let id = uuid();
        let owner = format!("quarantine:{id}");
        let json = zeroize::Zeroizing::new(serde_json::to_vec(row).map_err(|e| e.to_string())?);
        let sealed = seal(key, key_id, &Binding::record(&owner, field::DATA), &json)?;
        let mut files = vec![format!("{id}.row.qb")];
        self.write_file(&files[0], &sealed)?;
        if let Some(b) = blob {
            match std::fs::read(b) {
                Ok(bytes) => {
                    files.push(format!("{id}.blob"));
                    self.write_file(&files[1], &bytes)?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("could not quarantine a file: {e}")),
            }
        }
        self.manifest.entries.push(Entry {
            id,
            kind: "item".into(),
            item_id: Some(item_id.to_string()),
            reason: reason.to_string(),
            files,
        });
        Ok(())
    }

    /// Set aside an unreadable Clipboard history file (a raw copy).
    pub(crate) fn add_history(&mut self, bytes: &[u8], reason: &str) -> Result<(), String> {
        let id = uuid();
        let name = format!("{id}.clips");
        self.write_file(&name, bytes)?;
        self.manifest.entries.push(Entry {
            id,
            kind: "clipboard_history".into(),
            item_id: None,
            reason: reason.to_string(),
            files: vec![name],
        });
        Ok(())
    }

    /// Write the manifest, durably, before the migration commits.
    pub(crate) fn seal_manifest(&self) -> Result<(), String> {
        if self.is_empty() {
            return Ok(());
        }
        let json = serde_json::to_vec_pretty(&self.manifest).map_err(|e| e.to_string())?;
        self.write_file(MANIFEST, &json)?;
        fsutil::sync_dir(&self.partial()).map_err(|e| e.to_string())?;
        fsutil::sync_dir(&self.root).map_err(|e| e.to_string())
    }

    /// The migration committed: make the folder final.
    pub(crate) fn promote(&self) -> Result<(), String> {
        let p = self.partial();
        if !p.exists() {
            return Ok(());
        }
        fsutil::durable_rename(&p, &self.root.join(&self.name)).map_err(|e| e.to_string())
    }

    /// The migration failed: drop what was set aside (the old data still has it).
    pub(crate) fn discard(&self) {
        let _ = std::fs::remove_dir_all(self.partial());
        let _ = std::fs::remove_dir(&self.root); // only if now empty
    }
}

fn read_manifest(dir: &Path) -> Option<Manifest> {
    serde_json::from_slice(&std::fs::read(dir.join(MANIFEST)).ok()?).ok()
}

fn folders(data_dir: &Path) -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = std::fs::read_dir(data_dir.join(DIR))
        .map(|it| {
            it.flatten()
                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Finish what a crash left: a `.partial` folder whose migration committed
/// (`to <= version`) becomes final; any other is removed.
pub(crate) fn settle(data_dir: &Path, version: i64) {
    for (name, path) in folders(data_dir) {
        let Some(base) = name.strip_suffix(PARTIAL) else {
            continue;
        };
        match read_manifest(&path) {
            Some(m) if m.to <= version => {
                let _ = fsutil::durable_rename(&path, &data_dir.join(DIR).join(base));
            }
            _ => {
                let _ = std::fs::remove_dir_all(&path);
            }
        }
    }
}

/// Everything set aside that the user hasn't been told about yet.
pub(crate) fn notice(data_dir: &Path) -> Option<QuarantineNotice> {
    let count: usize = folders(data_dir)
        .iter()
        .filter(|(n, _)| !n.ends_with(PARTIAL))
        .filter_map(|(_, p)| read_manifest(p))
        .filter(|m| m.seen_at.is_none())
        .map(|m| m.entries.len())
        .sum();
    (count > 0).then(|| QuarantineNotice {
        count: count as u32,
        folder: data_dir.join(DIR).to_string_lossy().to_string(),
    })
}

/// Record that the notice was shown, so it isn't shown again.
pub(crate) fn mark_seen(data_dir: &Path, now: i64) -> Result<(), String> {
    for (name, path) in folders(data_dir) {
        if name.ends_with(PARTIAL) {
            continue;
        }
        let Some(mut m) = read_manifest(&path) else {
            continue;
        };
        if m.seen_at.is_some() {
            continue;
        }
        m.seen_at = Some(now);
        let json = serde_json::to_vec_pretty(&m).map_err(|e| e.to_string())?;
        fsutil::atomic_write(&path.join(MANIFEST), &json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// A raw database value as JSON: text as is, bytes as base64.
pub(crate) fn raw_value(v: rusqlite::types::ValueRef<'_>) -> serde_json::Value {
    use rusqlite::types::ValueRef;
    match v {
        ValueRef::Null => serde_json::Value::Null,
        ValueRef::Integer(i) => i.into(),
        ValueRef::Real(f) => f.into(),
        ValueRef::Text(t) => String::from_utf8_lossy(t).into(),
        ValueRef::Blob(b) => serde_json::json!({
            "base64": base64::engine::general_purpose::STANDARD.encode(b)
        }),
    }
}
