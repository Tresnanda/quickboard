//! The Updates section's seam: [`crate::updater::RuneUpdater`] in production builds,
//! [`StubUpdater`] in dogfood and demo runs. Tests swap in their own [`Updater`].

/// What a check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateCheck {
    UpToDate,
    Available { version: String },
}

/// How an installed update takes over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Installed {
    /// Quit now: the installer swaps the new version in and relaunches it.
    Relaunch,
    /// In place; the next launch runs it.
    NextLaunch,
}

/// Checks for and installs updates. Both block (network, disk): call them off the UI thread.
pub trait Updater: Send + Sync {
    /// The running version ("1.0.0").
    fn version(&self) -> String;
    fn check(&self) -> Result<UpdateCheck, String>;
    /// Download, verify and hand over the update the last [`Self::check`] found, reporting
    /// progress from 0 to 1.
    fn install(&self, progress: &dyn Fn(f32)) -> Result<Installed, String> {
        let _ = progress;
        Err("this build can't install updates".into())
    }
}

/// No updater: dogfood and demo builds.
pub struct StubUpdater;

impl Updater for StubUpdater {
    fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_owned()
    }

    fn check(&self) -> Result<UpdateCheck, String> {
        Err("this build has no updater".into())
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
