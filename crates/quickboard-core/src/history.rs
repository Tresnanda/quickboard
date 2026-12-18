//! The format-v2 Clipboard history file `clips.enc` (the webview's JSON
//! buffer as one v2 ciphertext, field `clips`). Format v3 keeps history in the
//! `clips` table; this module only lets the migrations read and convert the
//! file. A file that fails to decrypt is moved aside to
//! `clips.enc.corrupt-<ms>` and reported, never overwritten or deleted, so it
//! can still be recovered.

use std::path::Path;

use crate::crypto::{field, open, seal, Binding, DataKey, KeyId};
use crate::fsutil::{self, now_ms};

pub(crate) const FILE: &str = "clips.enc";
/// The v2 file the 0→2 migration writes; renamed over [`FILE`] once the
/// database commit has made format v2 current.
pub(crate) const MIGRATED: &str = "clips.enc.v2";
const CORRUPT_PREFIX: &str = "clips.enc.corrupt-";

pub(crate) fn seal_clips(key: &DataKey, key_id: KeyId, json: &[u8]) -> Result<Vec<u8>, String> {
    seal(key, key_id, &Binding::standalone(field::CLIPS), json)
}

/// The v2 history buffer, or `None` when there is no file. A file that does
/// not decrypt is set aside and `None` returned: an unreadable history must
/// not stop an upgrade.
pub(crate) fn load_v2(
    data_dir: &Path,
    key: &DataKey,
    key_id: KeyId,
) -> Result<Option<String>, String> {
    let p = data_dir.join(FILE);
    let ct = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("could not read clipboard history: {e}")),
    };
    let decoded = open(key, key_id, &Binding::standalone(field::CLIPS), &ct)
        .and_then(|pt| String::from_utf8(pt).map_err(|e| e.to_string()));
    match decoded {
        Ok(json) => Ok(Some(json)),
        Err(_) => {
            let aside = data_dir.join(format!("{CORRUPT_PREFIX}{}", now_ms()));
            fsutil::durable_rename(&p, &aside).map_err(|e| {
                format!("clipboard history is unreadable and could not be set aside: {e}")
            })?;
            Ok(None)
        }
    }
}
