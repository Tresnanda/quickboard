//! The format-v2 Clipboard history file `clips.enc` (the webview's JSON
//! buffer as one v2 ciphertext, field `clips`). Format v3 keeps history in the
//! `clips` table; this module only lets the migrations read and convert the
//! file. A file that fails to decrypt is quarantined by the migration (see
//! [`crate::quarantine`]), never overwritten in place, so it can still be
//! recovered.

use std::path::Path;

use crate::crypto::{field, open, seal, Binding, DataKey, KeyId};

pub(crate) const FILE: &str = "clips.enc";
/// The v2 file the 0→2 migration writes; renamed over [`FILE`] once the
/// database commit has made format v2 current.
pub(crate) const MIGRATED: &str = "clips.enc.v2";

pub(crate) fn seal_clips(key: &DataKey, key_id: KeyId, json: &[u8]) -> Result<Vec<u8>, String> {
    seal(key, key_id, &Binding::standalone(field::CLIPS), json)
}

/// What the v2 history file held.
pub(crate) enum Loaded {
    /// No file.
    None,
    Json(String),
    /// The file doesn't decrypt: its raw bytes, for the quarantine.
    Unreadable {
        raw: Vec<u8>,
        reason: String,
    },
}

/// Read the v2 history buffer. An unreadable file is reported, not an error:
/// it must not stop an upgrade.
pub(crate) fn load_v2(data_dir: &Path, key: &DataKey, key_id: KeyId) -> Result<Loaded, String> {
    let p = data_dir.join(FILE);
    let ct = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Loaded::None),
        Err(e) => return Err(format!("could not read clipboard history: {e}")),
    };
    let decoded = open(key, key_id, &Binding::standalone(field::CLIPS), &ct)
        .and_then(|pt| String::from_utf8(pt).map_err(|e| e.to_string()));
    Ok(match decoded {
        Ok(json) => Loaded::Json(json),
        Err(e) => Loaded::Unreadable {
            raw: ct,
            reason: format!("clipboard history: {e}"),
        },
    })
}
