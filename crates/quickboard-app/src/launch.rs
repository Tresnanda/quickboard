//! How one run of the app is set up: its identity, where its data comes from and which platform
//! pieces it uses. `main` builds one from the command line; tests build their own.

use std::path::PathBuf;
use std::sync::Arc;

use quickboard_core::platform::KeyProvider;
use quickboard_core::{Core, OpenError, Paths};

use crate::identity::Identity;
use crate::keys::{CredentialKeys, MemoryKeys};
use crate::platform::Platform;

/// Where core's data and key come from.
#[derive(Clone)]
pub enum DataSource {
    /// This identity's data folder and keychain entry: the normal app.
    Identity,
    /// A throwaway folder with an in-memory key, seeded with demo data (debug builds' `--demo`,
    /// tests and snapshots).
    Demo,
    /// A given folder and key provider (tests).
    Folder {
        data_dir: PathBuf,
        keys: Arc<dyn KeyProvider + Send + Sync>,
    },
}

pub struct Launch {
    pub identity: Identity,
    pub data: DataSource,
    pub platform: Platform,
    /// Create the menu-bar icon and read the login-item state at startup. Off in headless runs,
    /// which have no menu bar.
    pub menu_bar: bool,
}

impl Launch {
    pub fn new(identity: Identity, data: DataSource, platform: Platform) -> Self {
        Launch {
            identity,
            data,
            platform,
            menu_bar: true,
        }
    }
}

/// An opened core, plus the demo folder it lives in (kept alive as long as the app).
pub struct Opened {
    pub core: Arc<Core>,
    pub demo_dir: Option<tempfile::TempDir>,
}

/// Why core didn't open.
#[derive(Debug)]
pub enum OpenFailure {
    Core(OpenError),
    /// No data folder could be found or made, or the demo couldn't be seeded.
    Setup(String),
}

impl Launch {
    /// Open core. Blocks (keychain prompt, migrations): call it off the UI thread.
    pub fn open_core(&self) -> Result<Opened, OpenFailure> {
        match &self.data {
            DataSource::Identity => {
                let dir = self
                    .identity
                    .data_dir()
                    .ok_or_else(|| OpenFailure::Setup("no home folder to keep data in".into()))?;
                let keys = CredentialKeys::system(
                    self.identity.keychain_service,
                    self.identity.keychain_account,
                );
                let core = Core::open(Paths::new(dir), &keys).map_err(OpenFailure::Core)?;
                Ok(Opened {
                    core: Arc::new(core),
                    demo_dir: None,
                })
            }
            DataSource::Folder { data_dir, keys } => {
                let core =
                    Core::open(Paths::new(data_dir), keys.as_ref()).map_err(OpenFailure::Core)?;
                Ok(Opened {
                    core: Arc::new(core),
                    demo_dir: None,
                })
            }
            DataSource::Demo => {
                let dir = tempfile::Builder::new()
                    .prefix("quickboard-demo-")
                    .tempdir()
                    .map_err(|e| OpenFailure::Setup(format!("demo folder: {e}")))?;
                let core = Core::open(Paths::new(dir.path().join("data")), &MemoryKeys::default())
                    .map_err(OpenFailure::Core)?;
                crate::demo::seed(&core).map_err(OpenFailure::Setup)?;
                Ok(Opened {
                    core: Arc::new(core),
                    demo_dir: Some(dir),
                })
            }
        }
    }
}
