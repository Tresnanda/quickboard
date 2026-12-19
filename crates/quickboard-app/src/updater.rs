//! Updates after v1.0.0: Rune's updater (`rune-update`) against signed GitHub Releases.
//!
//! - **Feed:** `https://github.com/Tresnanda/quickboard/releases/latest/download/`
//!   [`MANIFEST_ASSET`], a `schema: 1` manifest signed with Ed25519. Its name is deliberately
//!   not `latest.json`: that asset is the Tauri updater's feed, which v0.2.5 and v0.3.0 installs
//!   keep reading until they move to v1.0.0.
//! - **Trust:** the manifest must carry a valid signature from [`public_key`] (the key in
//!   `bundle/rune-update.pub`, made once on the release Mac by `scripts/rune-update-keygen.sh`;
//!   the private half never enters the repo) and a sequence higher than any seen before. On macOS
//!   the staged `.app` must also be signed by the owner's Apple Development team (`QB_TEAM_ID`
//!   at build time) with this bundle id and the offered version.
//! - **Install:** macOS swaps the staged bundle in after this process exits and relaunches it
//!   (`rune_update::macos`'s supervisor, reached through `main`'s `--apply-update` check).
//!
//! The release script builds the manifest with the same [`APP`], [`ARTIFACT`] and [`CHANNEL`]
//! (a test checks it does). A build without a public key has no updater: Settings says so.

use std::sync::{Arc, Mutex, OnceLock};

use base64::{engine::general_purpose::STANDARD, Engine};
use rune_update::config::UpdaterConfig;
use rune_update::feed::GitHubReleasesFeed;
use rune_update::machine::Target;
use rune_update::platform::{Platform, StageStep};
use rune_update::trust::{MacTeamPolicy, SignatureMode, TrustPolicy};

use crate::identity::Identity;
use crate::settings::updates::{Installed, UpdateCheck, Updater};

/// The GitHub repository the releases live in.
pub const FEED_OWNER: &str = "Tresnanda";
pub const FEED_REPO: &str = "quickboard";
/// The Rune manifest's asset name in each release. Never `latest.json` (the Tauri feed).
pub const MANIFEST_ASSET: &str = "quickboard-update.json";
/// The manifest's signed identity: app slug, artifact and channel.
pub const APP: &str = "quickboard";
pub const ARTIFACT: &str = "desktop";
pub const CHANNEL: &str = "stable";

/// The Ed25519 public key (base64) the manifest must be signed with: `bundle/rune-update.pub`.
const PUBLIC_KEY_FILE: &str = include_str!("../bundle/rune-update.pub");

/// The embedded manifest key, or why there is none.
pub fn public_key() -> Result<[u8; 32], String> {
    parse_public_key(PUBLIC_KEY_FILE)
}

/// A base64 Ed25519 public key; `#` lines are comments.
pub fn parse_public_key(file: &str) -> Result<[u8; 32], String> {
    let text: String = file
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    if text.is_empty() {
        return Err("this build has no update key".into());
    }
    let bytes = STANDARD
        .decode(text)
        .map_err(|_| "the update key isn't base64".to_owned())?;
    bytes
        .try_into()
        .map_err(|_| "the update key isn't 32 bytes".to_owned())
}

/// The Apple Development team the staged `.app` must be signed by, from `QB_TEAM_ID` at build
/// time (the release script sets it). Not committed: the repo is public.
pub fn team_id() -> Option<&'static str> {
    option_env!("QB_TEAM_ID").filter(|t| !t.trim().is_empty())
}

/// The updater's configuration for `identity` at `version`, trusting `key`.
pub fn config(identity: &Identity, version: &str, key: [u8; 32]) -> UpdaterConfig {
    let mut config = UpdaterConfig::new(identity.name, version);
    config.app_slug = APP.to_owned();
    config.bundle_id = identity.bundle_id.to_owned();
    config.gui_exe_names = vec!["quickboard".to_owned()];
    // The app checks quietly at launch and on demand; nothing installs without a click.
    config.auto_check = false;
    config.auto_install_on_ready = false;
    config.install_on_quit = false;
    config.user_agent = Some(format!("quickboard/{version}"));
    config.trust = TrustPolicy {
        ed25519_public_keys: vec![key],
        signature_mode: SignatureMode::Required,
        enforce_monotonic_sequence: true,
        mac_team: team_id().map_or(MacTeamPolicy::Disabled, MacTeamPolicy::apple_development),
        ..TrustPolicy::default()
    };
    config
}

/// The feed: [`MANIFEST_ASSET`] of the latest release of `Tresnanda/quickboard`, or of the
/// repository [`REPO_OVERRIDE_ENV`] names.
pub fn feed() -> GitHubReleasesFeed {
    feed_from(repo_override(
        std::env::var(REPO_OVERRIDE_ENV).ok().as_deref(),
    ))
}

/// `owner/repo` of a public test repository to update from instead (the M7 install test,
/// `docs/m7-cutover.md`). Manifests from it still need the embedded key's signature and the
/// team's code signature, so it can't install anything this build wouldn't.
pub const REPO_OVERRIDE_ENV: &str = "QB_UPDATE_REPO";

/// A well-formed `owner/repo`, else `None` (the real feed).
pub fn repo_override(value: Option<&str>) -> Option<(String, String)> {
    let (owner, repo) = value?.trim().split_once('/')?;
    let ok = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    };
    (ok(owner) && ok(repo) && !repo.contains("..")).then(|| (owner.into(), repo.into()))
}

/// The feed on `repo` (`None`: the real one).
pub fn feed_from(repo: Option<(String, String)>) -> GitHubReleasesFeed {
    let (owner, name) = repo.unwrap_or_else(|| (FEED_OWNER.into(), FEED_REPO.into()));
    if owner != FEED_OWNER || name != FEED_REPO {
        eprintln!("quickboard: updates come from {owner}/{name} ({REPO_OVERRIDE_ENV})");
    }
    GitHubReleasesFeed::latest_download(owner, name).with_asset_name(MANIFEST_ASSET)
}

/// Builds the platform backend; runs once, off the UI thread (it inspects the bundle and sweeps
/// old stages).
pub type MakePlatform = Box<dyn Fn() -> Result<Arc<dyn Platform>, String> + Send + Sync>;

/// [`Updater`] over a `rune-update` platform backend.
pub struct RuneUpdater {
    version: String,
    make: MakePlatform,
    platform: OnceLock<Result<Arc<dyn Platform>, String>>,
    /// What the last check found.
    found: Mutex<Option<Target>>,
}

impl RuneUpdater {
    /// The updater for this running build of `identity`.
    pub fn system(identity: Identity) -> RuneUpdater {
        let version = env!("CARGO_PKG_VERSION").to_owned();
        let v = version.clone();
        RuneUpdater::new(version, Box::new(move || native_platform(&identity, &v)))
    }

    /// An updater over the backend `make` builds (tests pass their own).
    pub fn new(version: String, make: MakePlatform) -> RuneUpdater {
        RuneUpdater {
            version,
            make,
            platform: OnceLock::new(),
            found: Mutex::new(None),
        }
    }

    fn platform(&self) -> Result<Arc<dyn Platform>, String> {
        self.platform.get_or_init(|| (self.make)()).clone()
    }
}

impl Updater for RuneUpdater {
    fn version(&self) -> String {
        self.version.clone()
    }

    fn check(&self) -> Result<UpdateCheck, String> {
        let found = self.platform()?.check()?;
        let check = match &found {
            None => UpdateCheck::UpToDate,
            Some(Target::Restart(v) | Target::Installed(v)) => {
                UpdateCheck::Available { version: v.clone() }
            }
            Some(Target::External { version, .. }) => {
                return Err(format!("version {version} has to be installed by hand"))
            }
        };
        *self.found.lock().unwrap_or_else(|e| e.into_inner()) = found;
        Ok(check)
    }

    fn install(&self, progress: &dyn Fn(f32)) -> Result<Installed, String> {
        let platform = self.platform()?;
        let found = self.found.lock().unwrap_or_else(|e| e.into_inner()).clone();
        match found {
            None => Err("there's no update to install".into()),
            // Already in place; this process runs the old copy.
            Some(Target::Installed(_)) => Ok(Installed::NextLaunch),
            Some(Target::External { .. }) => Err("this update has to be installed by hand".into()),
            Some(Target::Restart(_)) => {
                let report = |_step: StageStep, done: u64, total: u64| {
                    if total > 0 {
                        progress((done.min(total) as f64 / total as f64) as f32);
                    }
                };
                platform.stage(&report)?;
                progress(1.0);
                // macOS: spawns the staged copy's `--apply-update` supervisor, which waits for
                // this process to exit, swaps the bundle and relaunches it. So the app quits
                // next (what `UpdaterService` does on `Plan::Quitting`), whatever
                // `Platform::relaunches` says (that's for in-process relaunches).
                platform.install()?;
                Ok(Installed::Relaunch)
            }
        }
    }
}

/// The OS backend for the running bundle. macOS only for now: Windows and Linux ship later.
#[cfg(target_os = "macos")]
fn native_platform(identity: &Identity, version: &str) -> Result<Arc<dyn Platform>, String> {
    use rune_update::engine::UpdateEngine;
    use rune_update::hooks::DefaultHooks;
    use rune_update::macos::{MacPlatform, MacUpdateConfig};
    use rune_update::store::{FileUpdateStore, UpdateStore};
    use rune_update::transport::UreqTransport;

    let key = public_key()?;
    let config = config(identity, version, key);
    let updates_dir = rune_update::macos::receipt::default_updates_dir(identity.bundle_id);
    let store: Arc<dyn UpdateStore> =
        Arc::new(FileUpdateStore::new(updates_dir.join("updater-store.json")));
    let engine = UpdateEngine::new(
        config.clone(),
        Arc::new(feed()),
        Arc::new(UreqTransport::new()),
        store,
    );
    let exe = std::env::current_exe().map_err(|e| format!("can't find the app: {e}"))?;
    let mac = MacUpdateConfig {
        // Not notarized (no Developer ID): the Apple Development team check stands in.
        require_gatekeeper: Some(false),
        ..MacUpdateConfig::default()
    };
    MacPlatform::with_engine(&exe, config, mac, Arc::new(engine), Arc::new(DefaultHooks))
        .map(|p| Arc::new(p) as Arc<dyn Platform>)
        .ok_or_else(|| "updates need the installed quickboard.app".to_owned())
}

#[cfg(not(target_os = "macos"))]
fn native_platform(_identity: &Identity, _version: &str) -> Result<Arc<dyn Platform>, String> {
    Err("updates aren't available on this platform yet".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::PRODUCTION;

    #[test]
    fn the_rune_feed_never_reads_the_tauri_feed() {
        assert_ne!(MANIFEST_ASSET, "latest.json");
        assert_eq!(
            feed_from(None).latest_download_url().as_deref(),
            Some(
                "https://github.com/Tresnanda/quickboard/releases/latest/download/\
                 quickboard-update.json"
            )
        );
    }

    #[test]
    fn a_test_repository_can_stand_in_for_the_feed() {
        let test = repo_override(Some("Tresnanda/quickboard-update-test"));
        assert_eq!(
            feed_from(test).latest_download_url().as_deref(),
            Some(
                "https://github.com/Tresnanda/quickboard-update-test/releases/latest/download/\
                 quickboard-update.json"
            )
        );
        for bad in ["", "nope", "a/", "/b", "a/b/c", "a/..", "a b/c", "a/b?x"] {
            assert_eq!(repo_override(Some(bad)), None, "{bad:?}");
        }
        assert_eq!(repo_override(None), None);
    }

    #[test]
    fn keys_parse_strictly() {
        let key = STANDARD.encode([9u8; 32]);
        assert_eq!(
            parse_public_key(&format!("# comment\n{key}\n")),
            Ok([9u8; 32])
        );
        assert!(parse_public_key("# nothing yet\n").is_err());
        assert!(parse_public_key("not base64!").is_err());
        assert!(parse_public_key(&STANDARD.encode([1u8; 16])).is_err());
    }

    #[test]
    fn the_config_requires_a_signed_monotonic_manifest_and_never_installs_by_itself() {
        let c = config(&PRODUCTION, "1.0.0", [3u8; 32]);
        assert_eq!(c.bundle_id, "tech.treshnanda.quickboard");
        assert_eq!(c.app_slug, APP);
        assert_eq!(c.current_version, "1.0.0");
        assert_eq!(c.trust.ed25519_public_keys, vec![[3u8; 32]]);
        assert_eq!(c.trust.signature_mode, SignatureMode::Required);
        assert!(c.trust.enforce_monotonic_sequence);
        assert!(!c.auto_check && !c.auto_install_on_ready && !c.install_on_quit);
        assert!(c.validate().is_ok(), "{:?}", c.validate());
    }

    /// The release script signs the manifest with the identity the app verifies.
    #[test]
    fn the_release_script_signs_what_the_app_expects() {
        let script = include_str!("../../../scripts/release-rune.sh");
        for needle in [
            format!("--app {APP}"),
            format!("--artifact {ARTIFACT}"),
            format!("--channel {CHANNEL}"),
            format!("MANIFEST_ASSET=\"{MANIFEST_ASSET}\""),
            format!("REPO=\"${{QB_RELEASE_REPO:-{FEED_OWNER}/{FEED_REPO}}}\""),
        ] {
            assert!(script.contains(&needle), "release-rune.sh lacks {needle}");
        }
    }
}
