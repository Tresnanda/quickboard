//! The recovery key (spec #7 "Recovery", ADR 0005).
//!
//! A recovery code is 28 Crockford Base32 symbols shown in seven groups of
//! four (`XXXX-XXXX-…`): 26 random symbols (130 bits) and two check symbols
//! that catch typos before the slow key derivation runs. The code goes
//! through Argon2id (parameters stored next to the result) to a 256-bit key
//! that wraps the DEK with AES-256-GCM:
//!
//! ```text
//! wrapped = "QBR" | version 1 | key_id (16) | nonce (12) | ciphertext+tag (48)
//! AAD     = "QBR" | version 1 | key_id | u32be len | params JSON | u32be len | salt
//! ```
//!
//! so the wrapped key opens only with its own salt, parameters and key id.
//! `meta` holds the salt, the parameters, the wrapped DEK and two times
//! (created, confirmed saved). Generating a new code replaces all three, so an
//! older code stops working.
//!
//! Restoring needs only the data folder and the code: unwrap, prove the DEK
//! against the key check, and hand it to the [`KeyProvider`].

use std::fmt;
use std::path::Path;

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::Nonce;
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::crypto::{cipher, random_nonce, DataKey, KeyId, NONCE_LEN, TAG_LEN};
use crate::platform::{KeyError, KeyProvider};

/// Crockford Base32: no I, L, O or U.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// Random symbols in a code (5 bits each: 130 bits).
const RANDOM_SYMBOLS: usize = 26;
/// Check symbols (10 bits).
const CHECK_SYMBOLS: usize = 2;
const CODE_SYMBOLS: usize = RANDOM_SYMBOLS + CHECK_SYMBOLS;
const GROUP: usize = 4;
/// A prime just below 2^10: the weighted sum mod this catches every single
/// wrong symbol and every swap of two neighbours.
const CHECK_MOD: u32 = 1021;

const WRAP_MAGIC: [u8; 3] = *b"QBR";
const WRAP_VERSION: u8 = 1;
const WRAP_HEADER_LEN: usize = 3 + 1 + KeyId::LEN;
const SALT_LEN: usize = 16;

/// Argon2id cost parameters, stored as JSON with each wrapped key so they
/// can be raised later without breaking saved codes.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KdfParams {
    /// Always "argon2id".
    pub alg: KdfAlg,
    /// Argon2 version (0x13 = 19).
    pub version: u32,
    /// Memory in KiB.
    pub m_kib: u32,
    /// Passes.
    pub t: u32,
    /// Lanes.
    pub p: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum KdfAlg {
    Argon2id,
}

impl KdfParams {
    /// 64 MiB, 3 passes, 1 lane (RFC 9106's second recommended option, one
    /// lane since the derivation runs once, on one thread). A code already
    /// carries 130 random bits; the cost only makes guessing even slower.
    pub(crate) const PRODUCTION: KdfParams = KdfParams {
        alg: KdfAlg::Argon2id,
        version: 0x13,
        m_kib: 64 * 1024,
        t: 3,
        p: 1,
    };

    /// What new keys are wrapped with. Unit tests run unoptimised, where
    /// 64 MiB × 3 passes takes many seconds per derivation, so they use a
    /// small cost; unwrapping always uses the parameters stored with the key.
    pub(crate) fn current() -> KdfParams {
        if cfg!(test) {
            KdfParams {
                m_kib: 256,
                t: 1,
                ..Self::PRODUCTION
            }
        } else {
            Self::PRODUCTION
        }
    }
}

/// Why a recovery operation failed. The `Display` text is shown to the user.
#[derive(Debug)]
pub enum RecoveryError {
    /// The code is not 28 valid symbols, or its check symbols don't match.
    Typo,
    /// The code is well formed but does not open this data.
    WrongCode,
    /// This data folder has no saved recovery key.
    NoRecoveryKey,
    /// The key provider already holds a different key; restoring would
    /// overwrite it, which core never does.
    KeyPresent,
    /// The key provider failed.
    Key(KeyError),
    /// The data folder could not be read.
    Store(String),
}

impl fmt::Display for RecoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecoveryError::Typo => f.write_str(
                "That code doesn't look right. Check each group of four characters and try again.",
            ),
            RecoveryError::WrongCode => {
                f.write_str("That recovery key doesn't unlock this Mac's Quickboard data.")
            }
            RecoveryError::NoRecoveryKey => f.write_str(
                "No recovery key was ever saved for this data, so it can't be restored this way.",
            ),
            RecoveryError::KeyPresent => f.write_str(
                "This Mac already has a Quickboard key in the keychain. Nothing was changed.",
            ),
            RecoveryError::Key(e) => write!(f, "The keychain couldn't be used: {e}"),
            RecoveryError::Store(m) => write!(f, "Your data couldn't be read: {m}"),
        }
    }
}

impl std::error::Error for RecoveryError {}

/// Symbols in a recovery code (seven groups of four).
pub const CODE_LEN: usize = CODE_SYMBOLS;

/// Check a typed code without touching any data: [`RecoveryError::Typo`] unless it is
/// [`CODE_LEN`] valid symbols whose check symbols match (case, spaces and dashes ignored, I/L
/// read as 1, O as 0). Instant, unlike [`crate::Core::restore_from_recovery_key`]'s key
/// derivation, so a UI can flag a typo as soon as the last symbol is typed.
pub fn check_code(input: &str) -> Result<(), RecoveryError> {
    parse_code(input).map(drop)
}

/// Whether a recovery key exists and whether the user said they saved it.
#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryStatus {
    /// A wrapped DEK is stored.
    pub created: bool,
    /// The user confirmed "I've saved it" for the current code.
    pub saved: bool,
    /// When the current code was made (ms).
    pub created_at: Option<i64>,
}

/// What `meta` stores for one recovery code.
pub(crate) struct Wrapped {
    pub salt: Vec<u8>,
    pub params: String,
    pub blob: Vec<u8>,
}

fn check_value(symbols: &[u8]) -> u32 {
    symbols.iter().enumerate().fold(0u32, |acc, (i, &v)| {
        (acc + (i as u32 + 1) * v as u32) % CHECK_MOD
    })
}

/// A new random code, formatted for display (`XXXX-XXXX-…`).
pub(crate) fn generate_code() -> Zeroizing<String> {
    let mut bytes = Zeroizing::new([0u8; RANDOM_SYMBOLS]);
    rand::thread_rng().fill_bytes(bytes.as_mut());
    let mut symbols = Zeroizing::new([0u8; CODE_SYMBOLS]);
    for (i, b) in bytes.iter().enumerate() {
        symbols[i] = b & 31;
    }
    let check = check_value(&symbols[..RANDOM_SYMBOLS]);
    symbols[RANDOM_SYMBOLS] = (check >> 5) as u8;
    symbols[RANDOM_SYMBOLS + 1] = (check & 31) as u8;
    let mut out = Zeroizing::new(String::with_capacity(CODE_SYMBOLS + CODE_SYMBOLS / GROUP));
    for (i, &v) in symbols.iter().enumerate() {
        if i > 0 && i % GROUP == 0 {
            out.push('-');
        }
        out.push(ALPHABET[v as usize] as char);
    }
    out
}

/// The canonical 28 symbols of a typed code: case, spaces and dashes are
/// ignored, and I/L read as 1, O as 0. Fails on anything else or a bad check.
pub(crate) fn parse_code(input: &str) -> Result<Zeroizing<String>, RecoveryError> {
    let mut symbols = Zeroizing::new(Vec::with_capacity(CODE_SYMBOLS));
    let mut canonical = Zeroizing::new(String::with_capacity(CODE_SYMBOLS));
    for c in input.chars() {
        if c == '-' || c.is_whitespace() {
            continue;
        }
        let c = match c.to_ascii_uppercase() {
            'I' | 'L' => '1',
            'O' => '0',
            c => c,
        };
        let v = ALPHABET
            .iter()
            .position(|&a| a as char == c)
            .ok_or(RecoveryError::Typo)?;
        symbols.push(v as u8);
        canonical.push(c);
    }
    if symbols.len() != CODE_SYMBOLS {
        return Err(RecoveryError::Typo);
    }
    let check = check_value(&symbols[..RANDOM_SYMBOLS]);
    if symbols[RANDOM_SYMBOLS] as u32 != check >> 5
        || symbols[RANDOM_SYMBOLS + 1] as u32 != check & 31
    {
        return Err(RecoveryError::Typo);
    }
    Ok(canonical)
}

fn derive(code: &str, salt: &[u8], p: &KdfParams) -> Result<DataKey, String> {
    let params = argon2::Params::new(p.m_kib, p.t, p.p, Some(DataKey::LEN))
        .map_err(|e| format!("recovery key parameters: {e}"))?;
    let version = argon2::Version::try_from(p.version)
        .map_err(|e| format!("recovery key parameters: {e}"))?;
    let kdf = argon2::Argon2::new(argon2::Algorithm::Argon2id, version, params);
    let mut out = Zeroizing::new([0u8; 32]);
    kdf.hash_password_into(code.as_bytes(), salt, out.as_mut())
        .map_err(|e| format!("recovery key derivation: {e}"))?;
    Ok(DataKey::from_bytes(*out))
}

fn header(key_id: KeyId) -> [u8; WRAP_HEADER_LEN] {
    let mut h = [0u8; WRAP_HEADER_LEN];
    h[..3].copy_from_slice(&WRAP_MAGIC);
    h[3] = WRAP_VERSION;
    h[4..].copy_from_slice(&key_id.0);
    h
}

fn aad(header: &[u8], params: &str, salt: &[u8]) -> Vec<u8> {
    let mut a = header.to_vec();
    a.extend_from_slice(&(params.len() as u32).to_be_bytes());
    a.extend_from_slice(params.as_bytes());
    a.extend_from_slice(&(salt.len() as u32).to_be_bytes());
    a.extend_from_slice(salt);
    a
}

/// Wrap `dek` under a key derived from the canonical `code`.
pub(crate) fn wrap(
    dek: &DataKey,
    key_id: KeyId,
    code: &str,
    params: &KdfParams,
) -> Result<Wrapped, String> {
    let mut salt = vec![0u8; SALT_LEN];
    rand::thread_rng().fill_bytes(&mut salt);
    let params_json = serde_json::to_string(params).map_err(|e| e.to_string())?;
    let kek = derive(code, &salt, params)?;
    let h = header(key_id);
    let nonce = random_nonce();
    let ct = cipher(&kek)
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: dek.as_bytes(),
                aad: &aad(&h, &params_json, &salt),
            },
        )
        .map_err(|e| format!("recovery key: encryption failed: {e}"))?;
    let mut blob = Vec::with_capacity(WRAP_HEADER_LEN + NONCE_LEN + ct.len());
    blob.extend_from_slice(&h);
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(&ct);
    Ok(Wrapped {
        salt,
        params: params_json,
        blob,
    })
}

/// Unwrap the DEK with the canonical `code`. `Ok(None)` means the code (or
/// the stored record) does not open it.
pub(crate) fn unwrap(w: &Wrapped, key_id: KeyId, code: &str) -> Result<Option<DataKey>, String> {
    let params: KdfParams = serde_json::from_str(&w.params)
        .map_err(|e| format!("stored recovery key parameters are malformed: {e}"))?;
    let b = &w.blob;
    if b.len() != WRAP_HEADER_LEN + NONCE_LEN + DataKey::LEN + TAG_LEN
        || b[..3] != WRAP_MAGIC
        || b[3] != WRAP_VERSION
        || b[4..WRAP_HEADER_LEN] != key_id.0
    {
        return Ok(None);
    }
    let kek = derive(code, &w.salt, &params)?;
    let (h, rest) = b.split_at(WRAP_HEADER_LEN);
    let (nonce, ct) = rest.split_at(NONCE_LEN);
    let pt = cipher(&kek).decrypt(
        Nonce::from_slice(nonce),
        Payload {
            msg: ct,
            aad: &aad(h, &w.params, &w.salt),
        },
    );
    Ok(pt
        .ok()
        .map(Zeroizing::new)
        .and_then(|pt| DataKey::from_slice(&pt)))
}

// ---------------------------------------------------------------------------
// `meta` columns
// ---------------------------------------------------------------------------

pub(crate) fn store_wrapped(conn: &Connection, w: &Wrapped, now: i64) -> Result<(), String> {
    conn.execute(
        "UPDATE meta SET recovery_salt=?1, recovery_params=?2, recovery_wrapped=?3, \
         recovery_created_at=?4, recovery_saved_at=NULL WHERE id=1",
        params![w.salt, w.params, w.blob, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub(crate) fn load_wrapped(conn: &Connection) -> Result<Option<Wrapped>, String> {
    let row = conn
        .query_row(
            "SELECT recovery_salt, recovery_params, recovery_wrapped FROM meta WHERE id=1 \
             AND recovery_salt IS NOT NULL AND recovery_params IS NOT NULL \
             AND recovery_wrapped IS NOT NULL",
            [],
            |r| {
                Ok(Wrapped {
                    salt: r.get(0)?,
                    params: r.get(1)?,
                    blob: r.get(2)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;
    Ok(row)
}

pub(crate) fn status(conn: &Connection) -> Result<RecoveryStatus, String> {
    let (wrapped, created_at, saved_at): (Option<Vec<u8>>, Option<i64>, Option<i64>) = conn
        .query_row(
            "SELECT recovery_wrapped, recovery_created_at, recovery_saved_at FROM meta WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| e.to_string())?;
    Ok(RecoveryStatus {
        created: wrapped.is_some(),
        saved: wrapped.is_some() && saved_at.is_some(),
        created_at: wrapped.and(created_at),
    })
}

pub(crate) fn mark_saved(conn: &Connection, now: i64) -> Result<bool, String> {
    let n = conn
        .execute(
            "UPDATE meta SET recovery_saved_at=?1 WHERE id=1 AND recovery_wrapped IS NOT NULL",
            [now],
        )
        .map_err(|e| e.to_string())?;
    Ok(n > 0)
}

/// Restore the DEK of the data in `data_dir` from a recovery code and store
/// it through `keys`. Writes nothing to the data folder.
pub(crate) fn restore(
    data_dir: &Path,
    keys: &dyn KeyProvider,
    code: &str,
) -> Result<(), RecoveryError> {
    let code = parse_code(code)?;
    let db = data_dir.join(crate::migrate::DB_FILE);
    if !db.exists() {
        return Err(RecoveryError::NoRecoveryKey);
    }
    let conn = Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .map_err(|e| RecoveryError::Store(e.to_string()))?;
    let has_recovery = crate::migrate::column_exists(&conn, "meta", "recovery_wrapped")
        .map_err(RecoveryError::Store)?;
    if !has_recovery {
        return Err(RecoveryError::NoRecoveryKey);
    }
    let (key_id, check) = crate::migrate::read_meta(&conn).map_err(RecoveryError::Store)?;
    let wrapped = load_wrapped(&conn)
        .map_err(RecoveryError::Store)?
        .ok_or(RecoveryError::NoRecoveryKey)?;
    drop(conn);

    match keys.load().map_err(RecoveryError::Key)? {
        Some(existing) if crate::migrate::verify_key_check(&existing, key_id, &check) => {
            return Ok(()); // the keychain already opens this data
        }
        Some(_) => return Err(RecoveryError::KeyPresent),
        None => {}
    }
    let dek = unwrap(&wrapped, key_id, &code)
        .map_err(RecoveryError::Store)?
        .ok_or(RecoveryError::WrongCode)?;
    if !crate::migrate::verify_key_check(&dek, key_id, &check) {
        return Err(RecoveryError::WrongCode);
    }
    keys.store(&dek).map_err(RecoveryError::Key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_seven_groups_of_four_and_parses_back() {
        let c = generate_code();
        let groups: Vec<&str> = c.split('-').collect();
        assert_eq!(groups.len(), 7);
        assert!(groups.iter().all(|g| g.len() == 4));
        let canon = parse_code(&c).unwrap();
        assert_eq!(canon.as_str(), c.replace('-', ""));
        // Lowercase, spaces and look-alike letters are accepted.
        let typed = c
            .to_lowercase()
            .replace('-', " ")
            .replace('1', "l")
            .replace('0', "o");
        assert_eq!(parse_code(&typed).unwrap().as_str(), canon.as_str());
    }

    #[test]
    fn a_single_typo_or_swap_is_caught_before_derivation() {
        let c = generate_code().replace('-', "");
        let mut bytes = c.clone().into_bytes();
        let i = 5;
        bytes[i] = if bytes[i] == b'2' { b'3' } else { b'2' };
        assert!(matches!(
            parse_code(std::str::from_utf8(&bytes).unwrap()),
            Err(RecoveryError::Typo)
        ));
        let mut swapped = c.clone().into_bytes();
        let j = (0..RANDOM_SYMBOLS - 1)
            .find(|&j| swapped[j] != swapped[j + 1])
            .unwrap();
        swapped.swap(j, j + 1);
        assert!(matches!(
            parse_code(std::str::from_utf8(&swapped).unwrap()),
            Err(RecoveryError::Typo)
        ));
        assert!(matches!(parse_code("ABCD"), Err(RecoveryError::Typo)));
        assert!(matches!(
            parse_code(&format!("{c}U")),
            Err(RecoveryError::Typo)
        ));
    }

    /// The production cost is what the docs promise, and a key wrapped with
    /// it unwraps (one slow derivation pair, the only one in the suite).
    #[test]
    fn production_parameters_round_trip() {
        let p = KdfParams::PRODUCTION;
        assert_eq!((p.m_kib, p.t, p.p, p.version), (65536, 3, 1, 0x13));
        let dek = crate::crypto::new_key();
        let id = KeyId::random();
        let code = parse_code(&generate_code()).unwrap();
        let w = wrap(&dek, id, &code, &p).unwrap();
        assert!(w.params.contains("\"m_kib\":65536"));
        assert_eq!(unwrap(&w, id, &code).unwrap(), Some(dek));
    }
}
