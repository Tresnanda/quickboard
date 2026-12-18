//! Test-only fault injection. In normal builds [`hit`] is a no-op.
//!
//! A test arms one named point on its own thread; the next time core passes
//! that point it fails with a "simulated crash" error. Code that cleans up on
//! error leaves a simulated crash alone, so the test sees exactly what a
//! process death at that point would leave on disk. [`arm_failure`] instead
//! makes the point fail like an ordinary error (a full disk, say), so the
//! cleanup runs.

use std::io;

pub(crate) const ATOMIC_WRITE_MID: &str = "atomic_write.mid";
pub(crate) const MIGRATE_AFTER_FILES: &str = "migrate.after_files";
pub(crate) const MIGRATE_BEFORE_COMMIT: &str = "migrate.before_commit";
pub(crate) const MIGRATE_AFTER_COMMIT: &str = "migrate.after_commit";
pub(crate) const MIGRATE3_AFTER_FILES: &str = "migrate3.after_files";
pub(crate) const MIGRATE3_BEFORE_COMMIT: &str = "migrate3.before_commit";
pub(crate) const MIGRATE3_AFTER_COMMIT: &str = "migrate3.after_commit";
/// Inside migration 4→5, before it commits.
pub(crate) const MIGRATE5_BEFORE_COMMIT: &str = "migrate5.before_commit";
/// Inside a taxonomy transaction, after its first change.
pub(crate) const TAXONOMY_MID: &str = "taxonomy.mid";
/// Inside a Tray commit, after the first Item is inserted.
pub(crate) const TRAY_COMMIT_MID: &str = "tray_commit.mid";
/// Inside the legacy import, before it commits.
pub(crate) const IMPORT_MID: &str = "import.mid";

const CRASH: &str = "simulated crash at ";
#[cfg(test)]
const FAILURE: &str = "simulated failure at ";

#[cfg(test)]
thread_local! {
    static ARMED: std::cell::RefCell<Option<(&'static str, bool)>> = const { std::cell::RefCell::new(None) };
}

/// Arm `point` for the current thread until [`disarm`] or it fires.
#[cfg(test)]
pub(crate) fn arm(point: &'static str) {
    ARMED.with(|a| *a.borrow_mut() = Some((point, true)));
}

/// Arm `point` to fail with an ordinary (non-crash) error.
#[cfg(test)]
pub(crate) fn arm_failure(point: &'static str) {
    ARMED.with(|a| *a.borrow_mut() = Some((point, false)));
}

#[cfg(test)]
pub(crate) fn disarm() {
    ARMED.with(|a| *a.borrow_mut() = None);
}

#[inline]
pub(crate) fn hit(point: &'static str) -> io::Result<()> {
    #[cfg(test)]
    {
        let fire = ARMED.with(|a| {
            let mut a = a.borrow_mut();
            match *a {
                Some((p, crash)) if p == point => {
                    *a = None;
                    Some(crash)
                }
                _ => None,
            }
        });
        match fire {
            Some(true) => return Err(io::Error::other(format!("{CRASH}{point}"))),
            Some(false) => return Err(io::Error::other(format!("{FAILURE}{point}"))),
            None => {}
        }
    }
    let _ = point;
    Ok(())
}

/// Whether `e` is a simulated crash, which skips error cleanup.
pub(crate) fn is_crash(e: &io::Error) -> bool {
    cfg!(test) && e.to_string().starts_with(CRASH)
}

/// [`is_crash`] for errors already turned into strings.
pub(crate) fn is_crash_msg(e: &str) -> bool {
    cfg!(test) && e.contains(CRASH)
}
