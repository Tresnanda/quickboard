//! The DEK [`KeyProvider`]s: the OS credential store through `rune::credentials` (the keychain
//! on macOS, Secret Service on Linux, Credential Manager on Windows), and an in-memory key for
//! `--demo` and tests.
//!
//! The secret is the DEK base64-encoded, the exact text the Tauri app's `keyring` entry holds
//! (M0b read that entry through `rune::credentials` on the Mac), so an import copies it as is.
//! Only bytes move here; when a key may be minted is core's policy (`Core::open`).

use std::sync::Mutex;

use base64::{engine::general_purpose::STANDARD, Engine};
use quickboard_core::crypto::DataKey;
use quickboard_core::platform::{KeyError, KeyProvider};
use rune::credentials::{CredentialError, Credentials};

/// The DEK in a credential store, under `service` / `account`.
///
/// Every call blocks and can show a system prompt: use it off the UI thread.
pub struct CredentialKeys {
    store: Credentials,
    service: String,
    account: String,
}

impl CredentialKeys {
    /// The platform's store. Headless runs and tests get Rune's in-memory store instead
    /// (`rune::credentials` module docs), so they never touch the person's keychain.
    pub fn system(service: &str, account: &str) -> Self {
        Self::new(Credentials::system(), service, account)
    }

    pub fn new(store: Credentials, service: &str, account: &str) -> Self {
        Self {
            store,
            service: service.to_owned(),
            account: account.to_owned(),
        }
    }

    /// The stored secret, raw (base64 text), without decoding it.
    pub(crate) fn read_raw(&self) -> Result<Option<Vec<u8>>, KeyError> {
        match self.store.read_account(&self.service, &self.account) {
            Ok(found) => Ok(found.map(|c| c.secret().to_vec())),
            Err(e) => Err(KeyError::Unavailable(describe(&self.service, &e))),
        }
    }

    /// Store a secret exactly as read from another entry ([`Self::read_raw`]).
    pub(crate) fn write_raw(&self, secret: &[u8]) -> Result<(), KeyError> {
        self.store
            .write_account(&self.service, &self.account, secret)
            .map_err(|e| KeyError::Unavailable(describe(&self.service, &e)))
    }
}

impl KeyProvider for CredentialKeys {
    fn load(&self) -> Result<Option<DataKey>, KeyError> {
        match self.read_raw()? {
            None => Ok(None),
            Some(raw) => decode_key(&raw).map(Some),
        }
    }

    fn store(&self, key: &DataKey) -> Result<(), KeyError> {
        self.write_raw(STANDARD.encode(key.as_bytes()).as_bytes())
    }
}

fn describe(service: &str, e: &CredentialError) -> String {
    format!("credential store ({service}): {e}")
}

/// A stored secret (base64 text of 32 bytes) as a DEK. Never echoes the value.
pub fn decode_key(raw: &[u8]) -> Result<DataKey, KeyError> {
    let text =
        std::str::from_utf8(raw).map_err(|_| KeyError::Malformed("DEK is not text".into()))?;
    let bytes = STANDARD
        .decode(text.trim())
        .map_err(|_| KeyError::Malformed("DEK is not base64".into()))?;
    key_from_bytes(&bytes)
}

/// 32 bytes as a [`DataKey`]. The one place that builds a key from bytes, so a change to
/// core's key type (M1d makes it non-`Copy`) touches only this function.
pub fn key_from_bytes(bytes: &[u8]) -> Result<DataKey, KeyError> {
    DataKey::from_slice(bytes).ok_or_else(|| KeyError::Malformed("bad DEK length".into()))
}

/// A key held only in this process: `--demo` and tests. Starts empty, so core mints one.
#[derive(Default)]
pub struct MemoryKeys {
    key: Mutex<Option<DataKey>>,
}

impl MemoryKeys {
    /// Holding `key` from the start: a demo folder kept between runs (`QUICKBOARD_DEMO_DIR`).
    pub fn holding(key: DataKey) -> Self {
        MemoryKeys {
            key: Mutex::new(Some(key)),
        }
    }
}

impl KeyProvider for MemoryKeys {
    fn load(&self) -> Result<Option<DataKey>, KeyError> {
        let held = self.key.lock().unwrap_or_else(|e| e.into_inner());
        Ok(held
            .as_ref()
            .and_then(|k| DataKey::from_slice(k.as_bytes())))
    }

    fn store(&self, key: &DataKey) -> Result<(), KeyError> {
        *self.key.lock().unwrap_or_else(|e| e.into_inner()) = DataKey::from_slice(key.as_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_keys_round_trip_as_base64_text() {
        let keys = CredentialKeys::new(Credentials::memory(), "quickboard-test", "dek");
        assert_eq!(keys.load().unwrap(), None);
        keys.store(&DataKey::from_bytes([7u8; 32])).unwrap();
        assert_eq!(keys.load().unwrap(), Some(DataKey::from_bytes([7u8; 32])));
        let raw = keys.read_raw().unwrap().unwrap();
        assert_eq!(raw, STANDARD.encode([7u8; 32]).into_bytes());
    }

    #[test]
    fn malformed_secrets_are_errors_not_missing_keys() {
        assert!(decode_key(b"not base64!").is_err());
        assert!(decode_key(STANDARD.encode([1u8; 16]).as_bytes()).is_err());
        assert!(decode_key(&[0xff, 0xfe]).is_err());
    }
}
