//! How one run of the app is set up: its identity, where its data comes from and which platform
//! pieces it uses. `main` builds one from the command line; tests build their own.

use std::path::PathBuf;
use std::sync::Arc;

use quickboard_core::crypto::DataKey;
use quickboard_core::platform::KeyProvider;
use quickboard_core::{Core, OpenError, Paths};

use crate::identity::Identity;
use crate::keys::{CredentialKeys, MemoryKeys};
use crate::platform::Platform;
use crate::settings::updates::{StubUpdater, Updater};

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
    /// Seed [`DataSource::Demo`] with the demo data; off for a first run on an empty folder
    /// (`--first-run`, onboarding parity).
    pub demo_seed: bool,
    /// Stand-ins for what Linux can't report, so demo runs and tests can show the banners.
    pub demo_flags: DemoFlags,
    /// Start in the menu bar: no board window and (macOS) no Dock icon, as a login launch does
    /// (`--hidden`, the Tauri app's flag).
    pub hidden: bool,
    /// Checks for and installs updates ([`StubUpdater`] unless `main` gives the Rune updater).
    pub updater: Arc<dyn Updater>,
    /// Check for an update quietly once core has opened (production runs).
    pub check_updates_at_launch: bool,
    /// Run the one-time cutover from the Tauri app ([`crate::cutover`]) under this home folder
    /// once core has opened, if the identity replaces the Tauri app. `None`: never (dogfood,
    /// demo, most tests).
    pub cutover_home: Option<PathBuf>,
}

/// Overrides for platform state the board's banners read (`--demo` and tests only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DemoFlags {
    /// Accessibility granted or not, instead of asking the OS.
    pub ax_granted: Option<bool>,
    /// Show the update banner offering this version.
    pub update: Option<String>,
    /// The local hour the greeting uses (snapshots pin it).
    pub hour: Option<u32>,
    /// Seed the board-sized dataset ([`crate::demo::heavy`]) instead of the reference demo.
    pub heavy: bool,
    /// Keep the demo data in this folder (with a fixed key) and reopen it on the next run,
    /// instead of a throwaway folder: seeding the heavy dataset takes a while.
    pub dir: Option<PathBuf>,
    /// Seconds after launch at which the board opens, closes, opens again, and so on: measures
    /// a hidden launch, an open and a reopen without a menu-bar icon to click.
    pub cycle: Vec<f64>,
}

impl DemoFlags {
    /// From `QUICKBOARD_DEMO_AX` (`on` / `off`), `QUICKBOARD_DEMO_UPDATE` (a version),
    /// `QUICKBOARD_DEMO_HOUR` (0–23), `QUICKBOARD_DEMO=heavy`, `QUICKBOARD_DEMO_DIR` (a folder)
    /// and `QUICKBOARD_DEMO_CYCLE` (seconds, comma-separated).
    pub fn from_env() -> DemoFlags {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        DemoFlags {
            ax_granted: var("QUICKBOARD_DEMO_AX").map(|v| v != "off"),
            update: var("QUICKBOARD_DEMO_UPDATE"),
            hour: var("QUICKBOARD_DEMO_HOUR").and_then(|h| h.parse().ok()),
            heavy: var("QUICKBOARD_DEMO").as_deref() == Some("heavy"),
            dir: var("QUICKBOARD_DEMO_DIR").map(PathBuf::from),
            cycle: var("QUICKBOARD_DEMO_CYCLE")
                .map(|v| v.split(',').filter_map(|t| t.trim().parse().ok()).collect())
                .unwrap_or_default(),
        }
    }
}

impl Launch {
    pub fn new(identity: Identity, data: DataSource, platform: Platform) -> Self {
        Launch {
            identity,
            data,
            platform,
            menu_bar: true,
            demo_seed: true,
            demo_flags: DemoFlags::default(),
            hidden: false,
            updater: Arc::new(StubUpdater),
            check_updates_at_launch: false,
            cutover_home: None,
        }
    }

    /// Where a recovery code restores the key: this run's data folder and key provider. `None`
    /// for the demo, whose folder and in-memory key go away with the app.
    pub fn recovery_target(&self) -> Option<(Paths, Arc<dyn KeyProvider + Send + Sync>)> {
        match &self.data {
            DataSource::Identity => {
                let dir = self.identity.data_dir()?;
                let keys = CredentialKeys::system(
                    self.identity.keychain_service,
                    self.identity.keychain_account,
                );
                Some((Paths::new(dir), Arc::new(keys)))
            }
            DataSource::Folder { data_dir, keys } => Some((Paths::new(data_dir), Arc::clone(keys))),
            DataSource::Demo => None,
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
            DataSource::Demo if self.demo_flags.dir.is_some() => {
                let dir = self.demo_flags.dir.clone().unwrap_or_default();
                let keys = MemoryKeys::holding(DataKey::from_bytes(DEMO_KEY));
                let core = Core::open(Paths::new(dir), &keys).map_err(OpenFailure::Core)?;
                let empty = core.list_items().map_err(OpenFailure::Setup)?.is_empty();
                if empty && self.demo_seed {
                    self.seed_demo(&core)?;
                }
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
                if self.demo_seed {
                    self.seed_demo(&core)?;
                }
                Ok(Opened {
                    core: Arc::new(core),
                    demo_dir: Some(dir),
                })
            }
        }
    }
}

impl Launch {
    fn seed_demo(&self, core: &Core) -> Result<(), OpenFailure> {
        if self.demo_flags.heavy {
            crate::demo::heavy::seed(core)
        } else {
            crate::demo::seed(core)
        }
        .map_err(OpenFailure::Setup)
    }
}

/// The key of a demo folder kept between runs. Demo data only: never a real one.
const DEMO_KEY: [u8; 32] = [0x51; 32];
