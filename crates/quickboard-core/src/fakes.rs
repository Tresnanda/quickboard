//! In-memory fakes of the platform seams, for core's own tests.

use std::cell::{Cell, RefCell};

use crate::crypto::DataKey;
use crate::platform::{AuthError, Authorizer, KeyError, KeyProvider};

/// A key store held in memory. Counts writes so tests can prove a key was, or
/// was not, minted.
pub struct MemKeys {
    key: RefCell<Option<DataKey>>,
    load_error: Option<KeyError>,
    store_error: Option<KeyError>,
    store_calls: Cell<u32>,
}

impl MemKeys {
    pub fn empty() -> Self {
        Self {
            key: RefCell::new(None),
            load_error: None,
            store_error: None,
            store_calls: Cell::new(0),
        }
    }

    pub fn with_key(key: DataKey) -> Self {
        let keys = Self::empty();
        *keys.key.borrow_mut() = Some(key);
        keys
    }

    /// Every `load` fails with `err` (a locked or denied store).
    pub fn failing(err: KeyError) -> Self {
        Self {
            load_error: Some(err),
            ..Self::empty()
        }
    }

    pub fn with_store_error(mut self, err: KeyError) -> Self {
        self.store_error = Some(err);
        self
    }

    pub fn stored(&self) -> Option<DataKey> {
        *self.key.borrow()
    }

    pub fn store_calls(&self) -> u32 {
        self.store_calls.get()
    }
}

impl KeyProvider for MemKeys {
    fn load(&self) -> Result<Option<DataKey>, KeyError> {
        match &self.load_error {
            Some(e) => Err(e.clone()),
            None => Ok(*self.key.borrow()),
        }
    }

    fn store(&self, key: &DataKey) -> Result<(), KeyError> {
        self.store_calls.set(self.store_calls.get() + 1);
        if let Some(e) = &self.store_error {
            return Err(e.clone());
        }
        *self.key.borrow_mut() = Some(*key);
        Ok(())
    }
}

/// An authorizer with a scripted answer that records how often it was asked.
pub struct FakeAuth {
    answer: Result<(), AuthError>,
    calls: Cell<u32>,
}

impl FakeAuth {
    pub fn allow() -> Self {
        Self {
            answer: Ok(()),
            calls: Cell::new(0),
        }
    }

    pub fn deny(msg: &str) -> Self {
        Self {
            answer: Err(AuthError(msg.to_string())),
            calls: Cell::new(0),
        }
    }

    pub fn calls(&self) -> u32 {
        self.calls.get()
    }
}

impl Authorizer for FakeAuth {
    fn authorize(&self, _reason: &str) -> Result<(), AuthError> {
        self.calls.set(self.calls.get() + 1);
        self.answer.clone()
    }
}
