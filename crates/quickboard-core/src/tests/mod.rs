//! Seam A: tests through the public [`Core`] API, with in-memory fakes for
//! the platform traits and a per-test temp folder. Assertions look only at
//! what a caller or the disk can observe.

mod appearance;
mod backup;
mod clips;
mod covers;
mod edit_gate;
mod events;
mod files;
mod import;
mod items;
mod keys;
mod migration;
mod plaintext;
mod quarantine;
mod recency;
mod recovery;
mod retention;
mod search;
mod settings;
mod tamper;
mod taxonomy;
mod tray;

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

    /// Open as if the clock read `now` (ms).
    pub fn try_open_at(&self, now: i64) -> Result<Core, OpenError> {
        Core::open_at(self.paths(), &self.keys, now)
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

/// Every needle found in any file under `dir`, with the file it was in.
pub(super) fn find_plaintext(dir: &Path, needles: &[&[u8]]) -> Vec<String> {
    let mut hits = Vec::new();
    for (rel, bytes) in tree(dir) {
        for n in needles {
            if !n.is_empty() && bytes.windows(n.len()).any(|w| w == *n) {
                hits.push(format!("{} in {rel}", String::from_utf8_lossy(n)));
            }
        }
    }
    hits
}

/// A small PNG whose pixels spell out `seed`, so its bytes are unique.
pub(super) fn png(seed: u8, w: u32, h: u32) -> Vec<u8> {
    let px: Vec<u8> = (0..w * h)
        .flat_map(|i| [seed, (i % 251) as u8, seed.wrapping_mul(7), 255])
        .collect();
    crate::thumb::encode_rgba(w, h, &px).unwrap()
}

/// The names of `core`'s Environments, in order.
pub(super) fn env_names(core: &Core) -> Vec<String> {
    core.list_environments()
        .unwrap()
        .into_iter()
        .map(|e| e.name)
        .collect()
}

/// `(environment name, category name)` of every Category, in order.
pub(super) fn cat_names(core: &Core) -> Vec<(String, String)> {
    let envs = core.list_environments().unwrap();
    core.list_categories()
        .unwrap()
        .into_iter()
        .map(|c| {
            let e = envs.iter().find(|e| e.id == c.environment_id).unwrap();
            (e.name.clone(), c.name)
        })
        .collect()
}

/// The id of the Category named `cat` in the Environment named `env`.
pub(super) fn cat_id(core: &Core, env: &str, cat: &str) -> String {
    let envs = core.list_environments().unwrap();
    let e = envs.iter().find(|e| e.name == env).unwrap();
    core.list_categories()
        .unwrap()
        .into_iter()
        .find(|c| c.environment_id == e.id && c.name == cat)
        .unwrap()
        .id
}

pub(super) fn env_id(core: &Core, env: &str) -> String {
    core.list_environments()
        .unwrap()
        .into_iter()
        .find(|e| e.name == env)
        .unwrap()
        .id
}
