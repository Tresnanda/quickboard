//! Test-only fault injection. In normal builds [`hit`] is a no-op.
//!
//! A test arms one named point on its own thread; the next time core passes
//! that point it fails with a "simulated crash" error. Code that cleans up on
//! error leaves a simulated crash alone, so the test sees exactly what a
//! process death at that point would leave on disk.

use std::io;

pub(crate) const ATOMIC_WRITE_MID: &str = "atomic_write.mid";
pub(crate) const MIGRATE_AFTER_FILES: &str = "migrate.after_files";
pub(crate) const MIGRATE_BEFORE_COMMIT: &str = "migrate.before_commit";
pub(crate) const MIGRATE_AFTER_COMMIT: &str = "migrate.after_commit";

const CRASH: &str = "simulated crash at ";

#[cfg(test)]
thread_local! {
    static ARMED: std::cell::RefCell<Option<&'static str>> = const { std::cell::RefCell::new(None) };
}

/// Arm `point` for the current thread until [`disarm`] or it fires.
#[cfg(test)]
pub(crate) fn arm(point: &'static str) {
    ARMED.with(|a| *a.borrow_mut() = Some(point));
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
            if *a == Some(point) {
                *a = None;
                true
            } else {
                false
            }
        });
        if fire {
            return Err(io::Error::other(format!("{CRASH}{point}")));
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
