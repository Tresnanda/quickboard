//! Paste-at-cursor's wait: after the Summon panel hides, poll on Rune's timer thread until the
//! remembered app is frontmost again, then send ⌘V. Nothing here sleeps, and nothing runs on the
//! UI thread (ADR 0004: "never sleep on the UI thread").
//!
//! M0b measured 2 polls and 24–32 ms from pick to ⌘V from the non-activating panel, with no
//! settle delay needed, so the poll is short and bounded.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use quickboard_core::platform::{PasteError, PasteTarget};

use crate::platform::PasteHost;

/// How often the frontmost app is checked.
pub const POLL_EVERY: Duration = Duration::from_millis(8);
/// The first check waits one frame, so the panel's hide reaches the window server first.
pub const FIRST_CHECK: Duration = Duration::from_millis(16);
/// Give up (the value stays on the clipboard) after this long.
pub const GIVE_UP_AFTER: Duration = Duration::from_millis(500);

/// What happened to one paste.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PasteOutcome {
    /// ⌘V was sent to the target after `polls` checks.
    Pasted { polls: u32 },
    /// The target never came back in time; nothing was sent.
    TimedOut,
    /// Sending the keystroke failed.
    Failed(String),
}

type Done = Box<dyn FnOnce(PasteOutcome) + Send>;

struct Job {
    host: Arc<dyn PasteHost>,
    target: PasteTarget,
    started: Instant,
    polls: u32,
    done: Done,
}

/// Wait for `target` to be frontmost, then paste into it, reporting the outcome to `done` (on a
/// Rune task thread). Asks `target` to activate once if it isn't frontmost at the first check.
pub fn paste_when_frontmost(
    host: Arc<dyn PasteHost>,
    target: PasteTarget,
    done: impl FnOnce(PasteOutcome) + Send + 'static,
) {
    let job = Job {
        host,
        target,
        started: Instant::now(),
        polls: 0,
        done: Box::new(done),
    };
    schedule(job, FIRST_CHECK);
}

fn schedule(job: Job, after: Duration) {
    // Shared so the job can still report if the timer thread can't be had.
    let slot = Arc::new(Mutex::new(Some(job)));
    let task_slot = Arc::clone(&slot);
    let spawned = rune::task::spawn_after("quickboard-paste", after, move || {
        if let Some(job) = take(&task_slot) {
            step(job);
        }
    });
    if let Err(e) = spawned {
        if let Some(job) = take(&slot) {
            (job.done)(PasteOutcome::Failed(format!("paste timer: {e}")));
        }
    }
}

fn take(slot: &Mutex<Option<Job>>) -> Option<Job> {
    slot.lock().unwrap_or_else(|e| e.into_inner()).take()
}

fn step(mut job: Job) {
    job.polls += 1;
    if job.host.frontmost() == Some(job.target) {
        let outcome = match job.host.send_paste_keystroke() {
            Ok(()) => PasteOutcome::Pasted { polls: job.polls },
            Err(PasteError(e)) => PasteOutcome::Failed(e),
        };
        (job.done)(outcome);
        return;
    }
    if job.started.elapsed() >= GIVE_UP_AFTER {
        (job.done)(PasteOutcome::TimedOut);
        return;
    }
    if job.polls == 1 {
        job.host.activate(job.target);
    }
    schedule(job, POLL_EVERY);
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc;

    use quickboard_core::platform::Paster;

    use super::*;

    const TARGET: PasteTarget = PasteTarget(7);

    /// Frontmost after `away` checks (never, with `u32::MAX`).
    struct Host {
        away: AtomicU32,
        activations: AtomicU32,
        keystrokes: AtomicU32,
    }

    impl Host {
        fn new(away: u32) -> Arc<Self> {
            Arc::new(Host {
                away: AtomicU32::new(away),
                activations: AtomicU32::new(0),
                keystrokes: AtomicU32::new(0),
            })
        }
    }

    impl Paster for Host {
        fn remember_foreground(&self) -> Option<PasteTarget> {
            Some(TARGET)
        }
        fn paste_into(&self, _: PasteTarget) -> Result<(), PasteError> {
            self.send_paste_keystroke()
        }
    }

    impl PasteHost for Host {
        fn frontmost(&self) -> Option<PasteTarget> {
            let away = self.away.load(Ordering::SeqCst);
            if away == 0 {
                return Some(TARGET);
            }
            self.away.store(away.saturating_sub(1), Ordering::SeqCst);
            None
        }
        fn activate(&self, _: PasteTarget) {
            self.activations.fetch_add(1, Ordering::SeqCst);
        }
        fn send_paste_keystroke(&self) -> Result<(), PasteError> {
            self.keystrokes.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    fn outcome(host: Arc<Host>) -> PasteOutcome {
        let (tx, rx) = mpsc::channel();
        paste_when_frontmost(host, TARGET, move |o| tx.send(o).unwrap());
        rx.recv_timeout(Duration::from_secs(5))
            .expect("the paste reports back")
    }

    #[test]
    fn pastes_at_once_when_the_target_never_left() {
        let host = Host::new(0);
        assert_eq!(outcome(host.clone()), PasteOutcome::Pasted { polls: 1 });
        assert_eq!(host.keystrokes.load(Ordering::SeqCst), 1);
        assert_eq!(host.activations.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn asks_the_target_back_once_then_pastes_when_it_is_frontmost() {
        let host = Host::new(3);
        assert_eq!(outcome(host.clone()), PasteOutcome::Pasted { polls: 4 });
        assert_eq!(host.activations.load(Ordering::SeqCst), 1);
        assert_eq!(host.keystrokes.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn gives_up_without_pasting_when_the_target_never_returns() {
        let host = Host::new(u32::MAX);
        let started = Instant::now();
        assert_eq!(outcome(host.clone()), PasteOutcome::TimedOut);
        assert!(started.elapsed() >= GIVE_UP_AFTER);
        assert_eq!(host.keystrokes.load(Ordering::SeqCst), 0);
    }
}
