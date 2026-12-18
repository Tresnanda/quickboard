//! The Clipboard history file `clips.enc`: the frontend's JSON buffer as one
//! v2 ciphertext (field `clips`). M1c moves history into tables; until then
//! this file only has to be safe:
//!
//! - every save is atomic (temp file, fsync, rename), so a crash mid-write
//!   leaves the previous buffer intact;
//! - a file that fails to decrypt is moved aside to
//!   `clips.enc.corrupt-<ms>` and reported, never overwritten, so it can still
//!   be recovered.

use std::path::{Path, PathBuf};

use crate::crypto::{field, open, seal, Binding, DataKey, KeyId};
use crate::fsutil::{self, now_ms};

pub(crate) const FILE: &str = "clips.enc";
/// The v2 file the migration writes; renamed over [`FILE`] once the database
/// commit has made format v2 current.
pub(crate) const MIGRATED: &str = "clips.enc.v2";
const CORRUPT_PREFIX: &str = "clips.enc.corrupt-";

pub(crate) fn path(data_dir: &Path) -> PathBuf {
    data_dir.join(FILE)
}

pub(crate) fn seal_clips(key: &DataKey, key_id: KeyId, json: &[u8]) -> Result<Vec<u8>, String> {
    seal(key, key_id, &Binding::standalone(field::CLIPS), json)
}

pub(crate) fn save(
    data_dir: &Path,
    key: &DataKey,
    key_id: KeyId,
    json: &str,
) -> Result<(), String> {
    let ct = seal_clips(key, key_id, json.as_bytes())?;
    fsutil::atomic_write(&path(data_dir), &ct)
        .map_err(|e| format!("could not save clipboard history: {e}"))
}

/// The saved buffer, or `"[]"` when none exists. A file that does not decrypt
/// is set aside and reported; the next save starts a fresh file.
pub(crate) fn load(data_dir: &Path, key: &DataKey, key_id: KeyId) -> Result<String, String> {
    let p = path(data_dir);
    let ct = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok("[]".to_string()),
        Err(e) => return Err(format!("could not read clipboard history: {e}")),
    };
    let decoded = open(key, key_id, &Binding::standalone(field::CLIPS), &ct)
        .and_then(|pt| String::from_utf8(pt).map_err(|e| e.to_string()));
    match decoded {
        Ok(json) => Ok(json),
        Err(why) => {
            let aside = data_dir.join(format!("{CORRUPT_PREFIX}{}", now_ms()));
            fsutil::durable_rename(&p, &aside).map_err(|e| {
                format!("clipboard history is unreadable ({why}) and could not be set aside: {e}")
            })?;
            Err(format!(
                "clipboard history is unreadable ({why}); it was set aside as {}",
                aside.display()
            ))
        }
    }
}
