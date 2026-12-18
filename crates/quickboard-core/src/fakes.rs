//! In-memory fakes of the platform seams, for core's own tests.

use std::cell::{Cell, RefCell};
use std::sync::Mutex;

use crate::crypto::DataKey;
use crate::platform::{
    AuthError, Authorizer, Capture, ChangeCount, KeyError, KeyProvider, Pasteboard, PasteboardError,
};

/// A key store held in memory. Counts writes so tests can prove a key was, or
/// was not, minted.
pub struct MemKeys {
    key: RefCell<Option<[u8; 32]>>,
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

    pub fn with_key(key: [u8; 32]) -> Self {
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

    pub fn stored(&self) -> Option<[u8; 32]> {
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
            None => Ok(self.key.borrow().map(DataKey::from_bytes)),
        }
    }

    fn store(&self, key: &DataKey) -> Result<(), KeyError> {
        self.store_calls.set(self.store_calls.get() + 1);
        if let Some(e) = &self.store_error {
            return Err(e.clone());
        }
        *self.key.borrow_mut() = Some(*key.as_bytes());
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

/// An in-memory pasteboard with a change counter, like NSPasteboard's.
#[derive(Default)]
pub struct FakePasteboard {
    state: Mutex<PbState>,
}

#[derive(Default)]
struct PbState {
    count: ChangeCount,
    content: Option<Capture>,
    types: Vec<String>,
    writes: Vec<Capture>,
}

impl FakePasteboard {
    pub fn new() -> Self {
        Self::default()
    }

    /// Another app copies text (optionally offering extra types).
    pub fn copy_text(&self, text: &str, types: &[&str]) {
        let mut s = self.state.lock().unwrap();
        s.count += 1;
        s.content = Some(Capture::Text(text.to_string()));
        s.types = types.iter().map(|t| t.to_string()).collect();
    }

    /// Another app copies an image.
    pub fn copy_image(&self, png: &[u8]) {
        let mut s = self.state.lock().unwrap();
        s.count += 1;
        s.content = Some(Capture::ImagePng(png.to_vec()));
        s.types.clear();
    }

    /// What Quickboard itself wrote, in order.
    pub fn writes(&self) -> Vec<Capture> {
        self.state.lock().unwrap().writes.clone()
    }
}

impl Pasteboard for FakePasteboard {
    fn write_text(&self, text: &str) -> Result<ChangeCount, PasteboardError> {
        let mut s = self.state.lock().unwrap();
        s.count += 1;
        s.content = Some(Capture::Text(text.to_string()));
        s.types.clear();
        s.writes.push(Capture::Text(text.to_string()));
        Ok(s.count)
    }

    fn write_image(&self, bytes: &[u8]) -> Result<ChangeCount, PasteboardError> {
        let mut s = self.state.lock().unwrap();
        s.count += 1;
        s.content = Some(Capture::ImagePng(bytes.to_vec()));
        s.types.clear();
        s.writes.push(Capture::ImagePng(bytes.to_vec()));
        Ok(s.count)
    }

    fn change_count(&self) -> ChangeCount {
        self.state.lock().unwrap().count
    }

    fn offered_types(&self) -> Vec<String> {
        self.state.lock().unwrap().types.clone()
    }

    fn read(&self) -> Option<Capture> {
        self.state.lock().unwrap().content.clone()
    }
}
