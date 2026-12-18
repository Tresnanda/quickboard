//! The Updates section's seam. M7 brings the Rune updater; until then [`StubUpdater`] knows the
//! version and says checking isn't available yet. Tests swap in their own [`Updater`].

/// What a check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateCheck {
    UpToDate,
    Available { version: String },
}

/// Checks for and reports updates. Checking may block (network): call it off the UI thread.
pub trait Updater: Send + Sync {
    /// The running version ("0.3.0").
    fn version(&self) -> String;
    fn check(&self) -> Result<UpdateCheck, String>;
}

/// No updater yet (M7).
pub struct StubUpdater;

impl Updater for StubUpdater {
    fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_owned()
    }

    fn check(&self) -> Result<UpdateCheck, String> {
        Err("this build has no updater yet".into())
    }
}

/// The Updates section's state (SET-12).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UpdateState {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available {
        version: String,
    },
    Error(String),
}
