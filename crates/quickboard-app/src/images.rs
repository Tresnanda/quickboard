//! One queue for every picture the app reads and decodes: Summon's and the board's thumbnails
//! ([`crate::thumbs`]), the Tray's ([`crate::tray::thumbs`]) and the board's covers and photos
//! ([`crate::board::covers`]).
//!
//! A picture is read from core (decrypting a blob of up to a few MB), then decoded by Rune
//! (a PNG decodes whole before it's scaled down: 16 MB for a 4 MP screenshot). Started all at
//! once, as each cache used to, launch read and decoded some 40 of them together on as many
//! threads, and the allocator kept the hundreds of MB that burst touched long after the pictures
//! shrank to thumbnails. Here one job runs at a time, and waits for its decode, so the burst
//! costs one picture's worth; once the queue has drained and stayed quiet a moment, the freed
//! memory goes back to the system ([`release_free_memory`]).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Job = Box<dyn FnOnce() + Send>;

/// How long the queue stays empty before the freed memory is given back.
const QUIET: Duration = Duration::from_millis(500);

/// A handle to the queue; clones share it.
#[derive(Clone, Default)]
pub struct ImageQueue {
    inner: Arc<Mutex<Inner>>,
}

#[derive(Default)]
struct Inner {
    jobs: VecDeque<Job>,
    running: bool,
    /// Bumped by every job, so a release waits for a quiet spell.
    generation: u64,
}

impl ImageQueue {
    /// Run `job` off the UI thread after every job queued before it. A job reads a picture and
    /// decodes it, and returns once the decode has finished (`Image::wait`).
    pub fn push(&self, job: impl FnOnce() + Send + 'static) {
        let mut inner = self.lock();
        inner.jobs.push_back(Box::new(job));
        inner.generation += 1;
        if inner.running {
            return;
        }
        inner.running = true;
        drop(inner);
        let queue = self.clone();
        if rune::task::spawn("quickboard-images", move || queue.drain()).is_err() {
            // No thread to be had: run it here rather than lose the picture.
            self.drain();
        }
    }

    /// Whether nothing is queued or running.
    pub fn idle(&self) -> bool {
        let inner = self.lock();
        !inner.running && inner.jobs.is_empty()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn drain(&self) {
        loop {
            let job = {
                let mut inner = self.lock();
                match inner.jobs.pop_front() {
                    Some(job) => job,
                    None => {
                        inner.running = false;
                        break;
                    }
                }
            };
            job();
        }
        let generation = self.lock().generation;
        let queue = self.clone();
        let _ = rune::task::spawn_after("quickboard-images-release", QUIET, move || {
            let quiet = {
                let inner = queue.lock();
                !inner.running && inner.generation == generation
            };
            if quiet {
                release_free_memory();
            }
        });
    }
}

/// Give the memory the allocator holds free back to the system: glibc's `malloc_trim` on Linux,
/// `malloc_zone_pressure_relief` on macOS (what Rune runs when a window rests; a hidden app's
/// pictures decode with no window to rest). Elsewhere nothing. Runs off the UI thread.
pub fn release_free_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        // SAFETY: `malloc_trim` only walks glibc's own arenas, under their locks.
        unsafe {
            libc::malloc_trim(0);
        }
    }
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
        }
        // SAFETY: a null zone means every zone; a goal of 0 means as much as it can.
        unsafe {
            malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn jobs_run_one_at_a_time_in_order() {
        let queue = ImageQueue::default();
        let running = Arc::new(AtomicUsize::new(0));
        let most = Arc::new(AtomicUsize::new(0));
        let order = Arc::new(Mutex::new(Vec::new()));
        for i in 0..8 {
            let (running, most, order) = (running.clone(), most.clone(), order.clone());
            queue.push(move || {
                let now = running.fetch_add(1, Ordering::SeqCst) + 1;
                most.fetch_max(now, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(5));
                order.lock().unwrap().push(i);
                running.fetch_sub(1, Ordering::SeqCst);
            });
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !queue.idle() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(queue.idle());
        assert_eq!(most.load(Ordering::SeqCst), 1, "never two at once");
        assert_eq!(*order.lock().unwrap(), (0..8).collect::<Vec<_>>());
    }
}
