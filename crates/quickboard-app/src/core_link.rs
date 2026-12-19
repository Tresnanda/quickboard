//! Core to app state, without blocking the UI thread.
//!
//! 1. [`start`] opens core on a Rune task (`rune::task::spawn`): the keychain read may show a
//!    prompt and migrations take time.
//! 2. It subscribes to core's change events *before* taking the first snapshot, so no change is
//!    missed, and hands core plus the snapshot to the UI with `AppHandle::update`.
//! 3. Core calls listeners on the thread that made the change, and they must not block, so the
//!    listener only queues the change and pings a service (`rune::task::serve`). The service
//!    drains every queued change, refetches what they name ([`Board::refetch`]) on its own
//!    thread, and lands the result with one `AppHandle::update`. Updating shared state from any
//!    window's handle marks all three windows dirty, so every window redraws from it.

use std::ops::ControlFlow;
use std::sync::{mpsc, Arc, Mutex};

use quickboard_core::Change;
use rune::AppHandle;

use crate::launch::{Launch, OpenFailure, Opened};
use crate::state::{AppState, Board, Boot};

/// Open core in the background and connect its events to `handle`'s state.
pub fn start(handle: AppHandle<AppState>, launch: Arc<Launch>) {
    let task_handle = handle.clone();
    let spawned = rune::task::spawn("quickboard-core-open", move || match launch.open_core() {
        Ok(opened) => connect(task_handle, opened),
        Err(failure) => {
            let boot = boot_for(&failure);
            task_handle.update(move |s, _| s.boot = boot);
        }
    });
    if let Err(e) = spawned {
        handle.update(move |s, _| s.boot = Boot::Failed(format!("couldn't start: {e}")));
    }
}

fn boot_for(failure: &OpenFailure) -> Boot {
    match failure {
        OpenFailure::Core(e) => Boot::from_open_error(e),
        OpenFailure::Setup(m) => Boot::Failed(m.clone()),
    }
}

fn connect(handle: AppHandle<AppState>, opened: Opened) {
    let Opened { core, demo_dir } = opened;
    let pending: Arc<Mutex<Vec<Change>>> = Arc::default();
    let (ping, pings) = mpsc::channel::<()>();
    {
        let pending = Arc::clone(&pending);
        core.subscribe(move |change| {
            lock(&pending).push(change.clone());
            let _ = ping.send(());
        });
    }
    let board = Board::load(&core);
    let ready_core = Arc::clone(&core);
    handle.update(move |s, tx| {
        // The board's rows cascade in on launch as v0.2.5's mounted (BRD-33), though this
        // commit comes from a task.
        tx.animated();
        match board {
            Ok(board) => s.core_ready(ready_core, board, demo_dir),
            Err(e) => s.boot = Boot::Failed(format!("couldn't read your board: {e}")),
        }
    });
    let service_handle = handle.clone();
    let served = rune::task::serve("quickboard-core-events", pings, move |()| {
        let changes = std::mem::take(&mut *lock(&pending));
        if !changes.is_empty() {
            let patch = Board::refetch(&core, &changes);
            service_handle.update(move |s, tx| {
                // Data a user's action changed (a pin, an add, a delete) moves on screen as the
                // reference's lists did, though no input in the window caused this commit.
                tx.animated();
                // The panels show the same data: a clipboard capture's row enters the Tray.
                s.cause.ask_all();
                s.apply_patch(patch);
                s.tray_animate_refresh(tx);
            });
        }
        ControlFlow::Continue(())
    });
    if let Err(e) = served {
        handle.update(move |s, _| s.status = Some(format!("Live updates are off: {e}")));
    }
}

fn lock(pending: &Mutex<Vec<Change>>) -> std::sync::MutexGuard<'_, Vec<Change>> {
    pending.lock().unwrap_or_else(|e| e.into_inner())
}
