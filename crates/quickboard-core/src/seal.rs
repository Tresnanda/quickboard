//! [`Sealer`]: the DEK, its key id and the blobs folder, with the record-level
//! encryption helpers every table uses. The store owns one; a migration makes
//! its own before a store exists.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;
use zeroize::Zeroizing;

use crate::blobs::{self, BlobReader};
use crate::crypto::{open, seal, Binding, DataKey, KeyId};

pub(crate) struct Sealer {
    key: Zeroizing<DataKey>,
    key_id: KeyId,
    blob_dir: PathBuf,
}

/// The AAD owner string of a non-Item record: `<table>:<id>`.
pub(crate) fn owner(table: &str, id: &str) -> String {
    format!("{table}:{id}")
}

impl Sealer {
    pub(crate) fn new(key: DataKey, key_id: KeyId, blob_dir: PathBuf) -> Self {
        Sealer {
            key: Zeroizing::new(key),
            key_id,
            blob_dir,
        }
    }

    pub(crate) fn key(&self) -> &DataKey {
        &self.key
    }

    pub(crate) fn key_id(&self) -> KeyId {
        self.key_id
    }

    pub(crate) fn blob_dir(&self) -> &Path {
        &self.blob_dir
    }

    pub(crate) fn seal(&self, b: &Binding, pt: &[u8]) -> Result<Vec<u8>, String> {
        seal(&self.key, self.key_id, b, pt)
    }

    pub(crate) fn open(&self, b: &Binding, ct: &[u8]) -> Result<Vec<u8>, String> {
        open(&self.key, self.key_id, b, ct).map_err(|e| format!("{}: {e}", b.item_id))
    }

    /// Seal a field of the record `owner` (see [`owner`]).
    pub(crate) fn seal_rec(&self, owner: &str, field: &str, pt: &[u8]) -> Result<Vec<u8>, String> {
        self.seal(&Binding::record(owner, field), pt)
    }

    pub(crate) fn open_rec(&self, owner: &str, field: &str, ct: &[u8]) -> Result<Vec<u8>, String> {
        self.open(&Binding::record(owner, field), ct)
    }

    pub(crate) fn seal_str(&self, owner: &str, field: &str, s: &str) -> Result<Vec<u8>, String> {
        self.seal_rec(owner, field, s.as_bytes())
    }

    pub(crate) fn open_str(&self, owner: &str, field: &str, ct: &[u8]) -> Result<String, String> {
        String::from_utf8(self.open_rec(owner, field, ct)?).map_err(|e| format!("{owner}: {e}"))
    }

    pub(crate) fn seal_json<T: Serialize>(
        &self,
        owner: &str,
        field: &str,
        v: &T,
    ) -> Result<Vec<u8>, String> {
        let pt = Zeroizing::new(serde_json::to_vec(v).map_err(|e| e.to_string())?);
        self.seal_rec(owner, field, &pt)
    }

    pub(crate) fn open_json<T: DeserializeOwned>(
        &self,
        owner: &str,
        field: &str,
        ct: &[u8],
    ) -> Result<T, String> {
        let pt = Zeroizing::new(self.open_rec(owner, field, ct)?);
        serde_json::from_slice(&pt).map_err(|e| format!("{owner}: bad {field}: {e}"))
    }

    /// Encrypt `src` into a new blob bound to `b`; returns its name and the
    /// plaintext size.
    pub(crate) fn write_blob(
        &self,
        b: &Binding,
        src: &mut dyn Read,
    ) -> Result<(String, u64), String> {
        let name = blobs::new_name();
        let size = blobs::write(&self.blob_dir, &name, &self.key, self.key_id, b, src)?;
        Ok((name, size))
    }

    pub(crate) fn open_blob(&self, name: &str, b: &Binding) -> Result<BlobReader, String> {
        BlobReader::open(&self.blob_dir, name, &self.key, self.key_id, b)
    }

    pub(crate) fn read_blob(&self, name: &str, b: &Binding) -> Result<Vec<u8>, String> {
        let mut r = self.open_blob(name, b)?;
        let mut out = Vec::new();
        r.read_to_end(&mut out)
            .map_err(|e| format!("{}: {e}", b.item_id))?;
        Ok(out)
    }

    /// Re-encrypt blob `name` (bound to `from`) as a new blob bound to `to`,
    /// streaming. The old blob is left for the caller to delete after commit.
    pub(crate) fn rebind_blob(
        &self,
        name: &str,
        from: &Binding,
        to: &Binding,
    ) -> Result<(String, u64), String> {
        let mut r = self.open_blob(name, from)?;
        self.write_blob(to, &mut r)
    }

    /// Delete blobs, ignoring failures: an orphan is reclaimed by the startup
    /// sweep. Call only after the commit that stopped referencing them.
    pub(crate) fn delete_blobs<'a>(&self, names: impl IntoIterator<Item = &'a String>) {
        for n in names {
            let _ = blobs::delete(&self.blob_dir, n);
        }
    }
}
