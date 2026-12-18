//! Shared helpers for the headless tests (Seam B): the real app on a demo or test core, with
//! in-memory platform fakes, driven through Rune's headless runtime.

#![allow(dead_code)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use quickboard_app::app;
use quickboard_app::identity::DOGFOOD;
use quickboard_app::launch::{DataSource, Launch};
use quickboard_app::platform::{PasteHost, Platform};
use quickboard_app::state::{AppState, Boot};
use quickboard_core::platform::{
    AuthError, Authorizer, Capture, ChangeCount, PasteError, PasteTarget, Pasteboard,
    PasteboardError, Paster,
};
use rune::{Env, Runtime};

/// The app this test pastes into.
pub const TARGET: PasteTarget = PasteTarget(4242);

/// An in-memory pasteboard that records Quickboard's writes.
#[derive(Default)]
pub struct MemPasteboard {
    state: Mutex<(ChangeCount, Option<Capture>)>,
    pub writes: Mutex<Vec<Capture>>,
}

impl MemPasteboard {
    /// Another app copies `text`: the change count moves, Quickboard wrote nothing.
    pub fn copy_from_other_app(&self, text: &str) {
        let mut s = self.state.lock().unwrap();
        s.0 += 1;
        s.1 = Some(Capture::Text(text.into()));
    }

    /// The last thing Quickboard wrote, as text.
    pub fn last_text(&self) -> Option<String> {
        self.writes
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find_map(|c| match c {
                Capture::Text(t) => Some(t.clone()),
                _ => None,
            })
    }
}

impl Pasteboard for MemPasteboard {
    fn write_text(&self, text: &str) -> Result<ChangeCount, PasteboardError> {
        let mut s = self.state.lock().unwrap();
        s.0 += 1;
        s.1 = Some(Capture::Text(text.into()));
        self.writes.lock().unwrap().push(Capture::Text(text.into()));
        Ok(s.0)
    }
    fn write_image(&self, bytes: &[u8]) -> Result<ChangeCount, PasteboardError> {
        let mut s = self.state.lock().unwrap();
        s.0 += 1;
        s.1 = Some(Capture::ImagePng(bytes.to_vec()));
        self.writes
            .lock()
            .unwrap()
            .push(Capture::ImagePng(bytes.to_vec()));
        Ok(s.0)
    }
    fn change_count(&self) -> ChangeCount {
        self.state.lock().unwrap().0
    }
    fn offered_types(&self) -> Vec<String> {
        Vec::new()
    }
    fn read(&self) -> Option<Capture> {
        self.state.lock().unwrap().1.clone()
    }
}

/// A foreground app that comes back after `away` frontmost checks.
pub struct FakeHost {
    away: AtomicU32,
    pub checks: AtomicU32,
    pub activations: AtomicU32,
    pub keystrokes: AtomicU32,
}

impl FakeHost {
    pub fn returning_after(away: u32) -> Self {
        FakeHost {
            away: AtomicU32::new(away),
            checks: AtomicU32::new(0),
            activations: AtomicU32::new(0),
            keystrokes: AtomicU32::new(0),
        }
    }
}

impl Paster for FakeHost {
    fn remember_foreground(&self) -> Option<PasteTarget> {
        Some(TARGET)
    }
    fn paste_into(&self, _target: PasteTarget) -> Result<(), PasteError> {
        self.send_paste_keystroke()
    }
}

impl PasteHost for FakeHost {
    fn frontmost(&self) -> Option<PasteTarget> {
        self.checks.fetch_add(1, Ordering::SeqCst);
        let away = self.away.load(Ordering::SeqCst);
        if away == 0 {
            return Some(TARGET);
        }
        self.away.store(away - 1, Ordering::SeqCst);
        None
    }
    fn activate(&self, _target: PasteTarget) {
        self.activations.fetch_add(1, Ordering::SeqCst);
    }
    fn send_paste_keystroke(&self) -> Result<(), PasteError> {
        self.keystrokes.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

/// Touch ID stand-in with a fixed answer.
pub struct FakeAuth {
    pub allow: bool,
    pub asked: AtomicU32,
}

impl Authorizer for FakeAuth {
    fn authorize(&self, _reason: &str) -> Result<(), AuthError> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        if self.allow {
            Ok(())
        } else {
            Err(AuthError("Authentication was cancelled".into()))
        }
    }
}

pub struct Fakes {
    pub pasteboard: Arc<MemPasteboard>,
    pub host: Arc<FakeHost>,
    pub auth: Arc<FakeAuth>,
}

impl Fakes {
    pub fn new(allow_auth: bool) -> Self {
        Fakes {
            pasteboard: Arc::new(MemPasteboard::default()),
            host: Arc::new(FakeHost::returning_after(2)),
            auth: Arc::new(FakeAuth {
                allow: allow_auth,
                asked: AtomicU32::new(0),
            }),
        }
    }

    pub fn platform(&self) -> Platform {
        Platform {
            pasteboard: self.pasteboard.clone(),
            paste: self.host.clone(),
            authorizer: self.auth.clone(),
        }
    }
}

/// The real app, headless, on `data`. No menu-bar icon (there is no menu bar).
pub fn runtime(data: DataSource, fakes: &Fakes) -> Runtime<AppState> {
    let mut launch = Launch::new(DOGFOOD, data, fakes.platform());
    launch.menu_bar = false;
    app::build(launch).headless_runtime(app::BOARD_SIZE, Env::new(false, 1.0))
}

/// Step frames (real time passes: core and the paste timer run on real threads) until `done`.
pub fn wait_for(rt: &mut Runtime<AppState>, what: &str, done: impl Fn(&AppState) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        rt.frame(1.0 / 60.0);
        if done(&rt.state) {
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The demo app, booted.
pub fn demo(fakes: &Fakes) -> Runtime<AppState> {
    let mut rt = runtime(DataSource::Demo, fakes);
    wait_for(&mut rt, "core to open", |s| s.boot == Boot::Ready);
    rt
}

/// Step a few frames so queued updates land and every window rebuilds.
pub fn settle(rt: &mut Runtime<AppState>) {
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

/// The shared windows on screen now.
pub fn shown(rt: &Runtime<AppState>) -> Vec<String> {
    rt.shared_window_keys()
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// Whether `rt`'s accessibility tree has a list item named `label`.
pub fn has_list_item(rt: &Runtime<AppState>, label: &str) -> bool {
    rt.accessibility_tree()
        .nodes
        .iter()
        .any(|(_, n)| n.role() == rune::a11y::Role::ListItem && n.label() == Some(label))
}
