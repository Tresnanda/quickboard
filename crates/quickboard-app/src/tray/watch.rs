//! The clipboard watcher (stories 53–56, TRY-70): every 600 ms, on Rune's timer thread, core
//! looks at the pasteboard and records a new copy while Clipboard history is on. Core skips
//! Quickboard's own writes by change number, concealed (password-manager) copies, repeats and
//! whatever was on the pasteboard when watching started, and keeps the ring within its count
//! and byte budget; a new clip arrives as a `Change::Clips` event like any other change.
//!
//! The source app is attached only when the same app was frontmost on two polls in a row, as
//! the Tauri watcher did.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use quickboard_core::platform::Pasteboard;
use quickboard_core::Core;

use crate::platform::PasteHost;

/// How often the pasteboard is checked (`commands.rs:566`).
pub const POLL_EVERY: Duration = Duration::from_millis(600);

struct Watch {
    core: Arc<Core>,
    pasteboard: Arc<dyn Pasteboard + Send + Sync>,
    host: Arc<dyn PasteHost>,
    last_app: Option<String>,
}

/// Start watching for good (the app owns one core for its whole run).
pub fn start(
    core: Arc<Core>,
    pasteboard: Arc<dyn Pasteboard + Send + Sync>,
    host: Arc<dyn PasteHost>,
) {
    schedule(Watch {
        core,
        pasteboard,
        host,
        last_app: None,
    });
}

fn schedule(watch: Watch) {
    let slot = Arc::new(Mutex::new(Some(watch)));
    let _ = rune::task::spawn_after("quickboard-clipboard-watch", POLL_EVERY, move || {
        let taken = slot.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(mut w) = taken {
            step(&mut w);
            schedule(w);
        }
    });
}

fn step(w: &mut Watch) {
    // Cheap when history is off: core reads an atomic and forgets the change number.
    let app = w.host.frontmost_app_name();
    let source = (app.is_some() && app == w.last_app)
        .then(|| app.clone())
        .flatten();
    w.last_app = app;
    let _ = w.core.poll_clipboard(&*w.pasteboard, source.as_deref());
}
