//! Seam A: tests through the public [`Core`] API, with in-memory fakes for
//! the platform traits and a per-test temp folder. Assertions look only at
//! what a caller or the disk can observe.

mod clips;
mod files;
mod items;
mod keys;
mod migration;
mod tamper;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::fakes::MemKeys;
use crate::{Core, OpenError, Paths};

/// A temp root (removed on drop) holding `data/` and `tmp/`, plus a key store.
pub(super) struct Env {
    pub root: tempfile::TempDir,
    pub keys: MemKeys,
}

impl Env {
    pub fn new() -> Self {
        Env::with_keys(MemKeys::empty())
    }

    pub fn with_keys(keys: MemKeys) -> Self {
        Env {
            root: tempfile::Builder::new()
                .prefix("qb-core-test-")
                .tempdir()
                .unwrap(),
            keys,
        }
    }

    pub fn data(&self) -> PathBuf {
        self.root.path().join("data")
    }

    pub fn blobs(&self) -> PathBuf {
        self.data().join("blobs")
    }

    pub fn paths(&self) -> Paths {
        Paths {
            data_dir: self.data(),
            temp_dir: self.root.path().join("tmp"),
        }
    }

    pub fn try_open(&self) -> Result<Core, OpenError> {
        Core::open(self.paths(), &self.keys)
    }

    pub fn open(&self) -> Core {
        self.try_open().unwrap()
    }

    /// A second connection to the database, as an attacker or a test would
    /// use it. Open it only while no Core is open.
    pub fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.data().join("quickboard.db")).unwrap()
    }

    /// Write `bytes` to a file under the temp root and return its path.
    pub fn source_file(&self, name: &str, bytes: &[u8]) -> String {
        let p = self.root.path().join(name);
        std::fs::write(&p, bytes).unwrap();
        p.to_string_lossy().to_string()
    }
}

/// Every file under `dir`, relative path to bytes.
pub(super) fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p.strip_prefix(base).unwrap().to_string_lossy().to_string();
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// File names directly inside `dir`, sorted.
pub(super) fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|it| {
            it.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

pub(super) fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let dest = to.join(e.file_name());
        if e.path().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// Deterministic file bytes; the same function as the fixture generator.
pub(super) fn pattern(seed: u32, len: usize) -> Vec<u8> {
    (0..len as u32)
        .map(|i| (i.wrapping_add(seed).wrapping_mul(2_654_435_761) >> 24) as u8)
        .collect()
}

pub(super) fn now_ms() -> i64 {
    crate::fsutil::now_ms()
}
