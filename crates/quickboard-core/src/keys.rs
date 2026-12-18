//! DEK lifecycle policy, independent of where the key is stored.
//!
//! The rule (CONTEXT.md invariant 2): a new DEK is minted **only** when the
//! key provider positively reports that no entry exists. Any other failure
//! aborts, because overwriting a key that is merely unreadable right now
//! (locked keychain, denied prompt) would make every stored item unreadable.

use crate::crypto::{new_key, DataKey};
use crate::platform::{KeyError, KeyProvider};

/// Load the DEK from `keys`, minting and storing a fresh one only on
/// "no entry".
///
/// Idempotent: once a key is stored, every later call returns it unchanged.
pub fn load_or_create(keys: &dyn KeyProvider) -> Result<DataKey, KeyError> {
    match keys.load()? {
        Some(k) => Ok(k),
        None => {
            let k = new_key();
            keys.store(&k)?;
            Ok(k)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fakes::MemKeys;

    #[test]
    fn no_entry_mints_and_stores_a_key() {
        let keys = MemKeys::empty();
        let k = load_or_create(&keys).unwrap();
        assert_eq!(keys.stored(), Some(k));
        assert_eq!(keys.store_calls(), 1);
    }

    #[test]
    fn existing_key_is_returned_without_writing() {
        let keys = MemKeys::with_key([9u8; 32]);
        assert_eq!(load_or_create(&keys).unwrap(), [9u8; 32]);
        assert_eq!(keys.store_calls(), 0);
    }

    #[test]
    fn loads_same_key_twice() {
        let keys = MemKeys::empty();
        let k1 = load_or_create(&keys).unwrap(); // create + persist
        let k2 = load_or_create(&keys).unwrap(); // load existing
        assert_eq!(k1, k2);
        assert_eq!(keys.store_calls(), 1);
    }

    #[test]
    fn unavailable_store_aborts_without_minting() {
        let keys = MemKeys::failing(KeyError::Unavailable("keychain read failed: locked".into()));
        let err = load_or_create(&keys).unwrap_err();
        assert_eq!(err.to_string(), "keychain read failed: locked");
        assert_eq!(keys.store_calls(), 0);
    }

    #[test]
    fn malformed_key_aborts_without_minting() {
        let keys = MemKeys::failing(KeyError::Malformed("bad DEK length".into()));
        assert!(load_or_create(&keys).is_err());
        assert_eq!(keys.store_calls(), 0);
    }

    #[test]
    fn store_failure_after_mint_is_an_error() {
        let keys = MemKeys::empty().with_store_error(KeyError::Unavailable("denied".into()));
        assert_eq!(
            load_or_create(&keys).unwrap_err(),
            KeyError::Unavailable("denied".into())
        );
    }
}
