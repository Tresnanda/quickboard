//! AES-256-GCM encryption, format v2 (ADR 0005).
//!
//! Every field ciphertext is
//!
//! ```text
//! magic "QBF" (3) | version 2 (1) | key_id (16) | nonce (12) | ciphertext+tag
//! ```
//!
//! and is sealed with the AAD
//!
//! ```text
//! magic | version | key_id | u32be len | item id | u32be len | field | confidential (1) | kind (1)
//! ```
//!
//! so a ciphertext only opens in the row, field, confidential state and kind it
//! was written for: flipping the `confidential` column, or swapping a body or
//! blob between rows, fails authentication. Ciphertexts that belong to no Item
//! (the key check, the Clipboard history file) use an empty item id and their
//! own field name. Records that are not Items (Environments, Categories,
//! appearance, clips, Tray entries, settings) bind to an owner string of the
//! form `<table>:<id>` with [`Binding::record`], so a ciphertext can't be moved
//! between tables or rows either. Chunked blobs use the same binding; see
//! [`crate::blobs`].
//!
//! v1 (`nonce || ciphertext+tag`, no header, no AAD) is still decrypted by
//! [`v1_decrypt`], only so the migration can read v0.2.5 data.

use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Key, Nonce,
};
use rand::RngCore;
use std::fmt;

/// A 256-bit (32-byte) symmetric data-encryption key.
///
/// Not `Copy` and not `Clone`: every copy of the key is one more place it
/// lingers in memory, so it moves or is lent by reference, and its bytes are
/// wiped when it is dropped. `Debug` never prints the bytes.
pub struct DataKey([u8; 32]);

impl DataKey {
    pub const LEN: usize = 32;

    /// Take ownership of raw key bytes. The caller should wipe its own copy.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        DataKey(bytes)
    }

    /// The key from a slice of exactly 32 bytes.
    pub fn from_slice(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != Self::LEN {
            return None;
        }
        let mut k = DataKey([0u8; 32]);
        k.0.copy_from_slice(bytes);
        Some(k)
    }

    /// The raw bytes, for a key provider to persist.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// An explicit second copy (also wiped on drop). Only for a holder that
    /// must own the key while the original stays with its owner.
    pub(crate) fn duplicate(&self) -> DataKey {
        DataKey(self.0)
    }
}

impl Drop for DataKey {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.0.zeroize();
    }
}

impl fmt::Debug for DataKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataKey(..)")
    }
}

impl PartialEq for DataKey {
    /// Constant-time comparison.
    fn eq(&self, other: &Self) -> bool {
        self.0
            .iter()
            .zip(other.0.iter())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
    }
}

impl Eq for DataKey {}

/// The format version written into every header and bound into every AAD.
pub const FORMAT_VERSION: u8 = 2;

pub(crate) const NONCE_LEN: usize = 12;
pub(crate) const TAG_LEN: usize = 16;
const FIELD_MAGIC: [u8; 3] = *b"QBF";
/// Length of a field header: magic, version, key id.
const FIELD_HEADER_LEN: usize = 3 + 1 + KeyId::LEN;

/// Generate a fresh random 256-bit key from the OS CSPRNG.
pub fn new_key() -> DataKey {
    let mut k = DataKey([0u8; 32]);
    rand::thread_rng().fill_bytes(&mut k.0);
    k
}

/// A random id for one DEK, kept in `meta` and in every ciphertext header, so
/// data encrypted under another key is recognised before decrypting.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyId(pub [u8; 16]);

impl KeyId {
    pub const LEN: usize = 16;

    pub fn random() -> Self {
        let mut id = [0u8; Self::LEN];
        rand::thread_rng().fill_bytes(&mut id);
        KeyId(id)
    }

    pub fn from_slice(b: &[u8]) -> Option<Self> {
        <[u8; 16]>::try_from(b).ok().map(KeyId)
    }
}

/// The Item kind as bound into the AAD. `None` is for ciphertexts that belong
/// to no Item.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AadKind {
    None = 0,
    Text = 1,
    File = 2,
}

/// What a ciphertext is bound to.
#[derive(Clone, Copy, Debug)]
pub struct Binding<'a> {
    pub item_id: &'a str,
    pub field: &'a str,
    pub confidential: bool,
    pub kind: AadKind,
}

impl<'a> Binding<'a> {
    /// A field of an Item.
    pub fn item(item_id: &'a str, field: &'a str, confidential: bool, kind: AadKind) -> Self {
        Binding {
            item_id,
            field,
            confidential,
            kind,
        }
    }

    /// A ciphertext that belongs to no Item, told apart by `field` alone.
    pub fn standalone(field: &'a str) -> Self {
        Binding {
            item_id: "",
            field,
            confidential: false,
            kind: AadKind::None,
        }
    }

    /// A field of a non-Item record. `owner` is `<table>:<row id>` (for
    /// example `clip:3f2a…`), so ids from different tables never collide.
    pub fn record(owner: &'a str, field: &'a str) -> Self {
        Binding {
            item_id: owner,
            field,
            confidential: false,
            kind: AadKind::None,
        }
    }

    /// Append the binding to an AAD under construction.
    pub(crate) fn write_to(&self, aad: &mut Vec<u8>) {
        aad.extend_from_slice(&(self.item_id.len() as u32).to_be_bytes());
        aad.extend_from_slice(self.item_id.as_bytes());
        aad.extend_from_slice(&(self.field.len() as u32).to_be_bytes());
        aad.extend_from_slice(self.field.as_bytes());
        aad.push(self.confidential as u8);
        aad.push(self.kind as u8);
    }
}

/// Field names bound into AADs.
pub mod field {
    pub const LABEL: &str = "label";
    pub const BODY: &str = "body";
    pub const FILE_META: &str = "file_meta";
    pub const FILE: &str = "file";
    pub const KEY_CHECK: &str = "key_check";
    pub const CLIPS: &str = "clips";
    /// An Environment's or Category's name, a Tray lane's name.
    pub const NAME: &str = "name";
    /// A record's encrypted JSON payload (appearance, clip, Tray entry, setting).
    pub const DATA: &str = "data";
    /// A record's encrypted image or file bytes (clip image, Tray file, cover).
    pub const BLOB: &str = "blob";
    /// A clip's thumbnail bytes.
    pub const THUMB: &str = "thumb";
}

pub(crate) fn cipher(key: &DataKey) -> Aes256Gcm {
    Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key.0))
}

pub(crate) fn random_nonce() -> [u8; NONCE_LEN] {
    let mut nonce = [0u8; NONCE_LEN];
    rand::thread_rng().fill_bytes(&mut nonce);
    nonce
}

fn field_header(key_id: KeyId) -> [u8; FIELD_HEADER_LEN] {
    let mut h = [0u8; FIELD_HEADER_LEN];
    h[..3].copy_from_slice(&FIELD_MAGIC);
    h[3] = FORMAT_VERSION;
    h[4..].copy_from_slice(&key_id.0);
    h
}

fn field_aad(header: &[u8], binding: &Binding) -> Vec<u8> {
    let mut aad = header.to_vec();
    binding.write_to(&mut aad);
    aad
}

/// Encrypt `plaintext` as a v2 field ciphertext bound to `binding`.
pub fn seal(
    key: &DataKey,
    key_id: KeyId,
    binding: &Binding,
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    let header = field_header(key_id);
    let nonce = random_nonce();
    let ct = cipher(key)
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: plaintext,
                aad: &field_aad(&header, binding),
            },
        )
        .map_err(|e| format!("encryption failed: {e}"))?;
    let mut out = Vec::with_capacity(FIELD_HEADER_LEN + NONCE_LEN + ct.len());
    out.extend_from_slice(&header);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

/// Decrypt a v2 field ciphertext. Fails when the header is not v2, names
/// another key, or authentication fails (tampered bytes, or a binding other
/// than the one it was sealed with).
pub fn open(
    key: &DataKey,
    key_id: KeyId,
    binding: &Binding,
    blob: &[u8],
) -> Result<Vec<u8>, String> {
    if blob.len() < FIELD_HEADER_LEN + NONCE_LEN + TAG_LEN || blob[..3] != FIELD_MAGIC {
        return Err(format!("{}: not a v2 ciphertext", binding.field));
    }
    if blob[3] != FORMAT_VERSION {
        return Err(format!(
            "{}: unsupported format version {}",
            binding.field, blob[3]
        ));
    }
    let (header, rest) = blob.split_at(FIELD_HEADER_LEN);
    if header[4..] != key_id.0 {
        return Err(format!("{}: encrypted under another key", binding.field));
    }
    let (nonce, ct) = rest.split_at(NONCE_LEN);
    cipher(key)
        .decrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: ct,
                aad: &field_aad(header, binding),
            },
        )
        .map_err(|_| format!("{}: failed authentication", binding.field))
}

/// Decrypt a v1 (v0.2.5) `nonce || ciphertext+tag` blob. Read path for the
/// migration only: nothing writes v1 any more.
pub(crate) fn v1_decrypt(key: &DataKey, blob: &[u8]) -> Result<Vec<u8>, String> {
    if blob.len() < NONCE_LEN + TAG_LEN {
        return Err("v1 ciphertext too short".into());
    }
    let (nonce, ct) = blob.split_at(NONCE_LEN);
    cipher(key)
        .decrypt(Nonce::from_slice(nonce), ct)
        .map_err(|_| "v1 ciphertext failed authentication".to_string())
}
