//! The Rune updater, headless, against a fake GitHub feed: the app's own feed (asset name,
//! URL), configuration and trust policy, a manifest signed the way `scripts/release-rune.sh`
//! signs it (with a throwaway key), and an in-memory transport. Only the OS install step is a
//! fake: it records that install was requested.

mod support;

use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use quickboard_app::board::Update;
use quickboard_app::identity::PRODUCTION;
use quickboard_app::launch::{DataSource, Launch};
use quickboard_app::settings::updates::UpdateState;
use quickboard_app::state::{AppState, Boot};
use quickboard_app::updater::{self, RuneUpdater, APP, ARTIFACT, CHANNEL};
use quickboard_app::{app, identity::DOGFOOD};
use rune::{Env, Runtime};
use rune_update::engine::UpdateEngine;
use rune_update::feed::FeedOutcome;
use rune_update::machine::Target;
use rune_update::model::{InstallKind, Payload, StagePhase, TargetArch, TargetOs, TargetPlatform};
use rune_update::packaging::manifest::{
    build_and_sign_manifest, generate_keypair, sha256_checksum, ManifestBuildInput,
    TargetArtifactInput,
};
use rune_update::platform::{Platform, Report, StageStep};
use rune_update::store::MemoryUpdateStore;
use rune_update::transport::{HttpRequest, HttpResponse, Transport, TransportError};
use support::*;

const MANIFEST_URL: &str =
    "https://github.com/Tresnanda/quickboard/releases/latest/download/quickboard-update.json";
const PAYLOAD_URL: &str =
    "https://github.com/Tresnanda/quickboard/releases/download/v1.0.1/quickboard_1.0.1_aarch64.app.zip";

/// GitHub, in memory: the manifest and the payload, and every URL asked for.
struct FakeGitHub {
    manifest: Vec<u8>,
    payload: Vec<u8>,
    asked: Mutex<Vec<String>>,
}

impl Transport for FakeGitHub {
    fn get(&self, req: &HttpRequest) -> Result<HttpResponse, TransportError> {
        self.asked.lock().unwrap().push(req.url.clone());
        let body = match req.url.as_str() {
            MANIFEST_URL => self.manifest.clone(),
            PAYLOAD_URL => self.payload.clone(),
            _ => {
                return Ok(HttpResponse {
                    status: 404,
                    headers: Vec::new(),
                    body: Box::new(Cursor::new(Vec::new())),
                })
            }
        };
        Ok(HttpResponse {
            status: 200,
            headers: vec![("Content-Length".into(), body.len().to_string())],
            body: Box::new(Cursor::new(body)),
        })
    }
}

/// A release of `version` whose manifest is signed by `signer`.
fn release(version: &str, signer: &[u8; 32]) -> Arc<FakeGitHub> {
    let payload: Vec<u8> = (0..32 * 1024).map(|i| (i * 7 % 251) as u8).collect();
    let manifest = build_and_sign_manifest(
        &ManifestBuildInput {
            app: APP.into(),
            artifact: ARTIFACT.into(),
            channel: CHANNEL.into(),
            sequence: 1_000_001,
            version: version.into(),
            rollout_percent: 100,
            required: false,
            notes: None,
            targets: vec![TargetArtifactInput {
                target_key: "darwin-aarch64".into(),
                url: PAYLOAD_URL.into(),
                size: payload.len() as u64,
                checksum: sha256_checksum(&payload),
                patches: Vec::new(),
            }],
        },
        Some(signer),
    )
    .unwrap();
    Arc::new(FakeGitHub {
        manifest: manifest.into_bytes(),
        payload,
        asked: Mutex::new(Vec::new()),
    })
}

/// The macOS backend's job, minus the bundle swap: check the app's feed, download and verify
/// the payload, and record the install request.
struct FeedPlatform {
    engine: UpdateEngine,
    offered: Mutex<Option<Payload>>,
    staging: tempfile::TempDir,
    staged: Mutex<Option<PathBuf>>,
    installs: AtomicU32,
}

impl Platform for FeedPlatform {
    fn version(&self) -> &str {
        "1.0.0"
    }

    fn check(&self) -> Result<Option<Target>, String> {
        let mac = TargetPlatform {
            os: TargetOs::Macos,
            arch: TargetArch::Aarch64,
            install: InstallKind::MacosApp,
        };
        match self
            .engine
            .check_feed(mac, &[])
            .map_err(|e| e.to_string())?
        {
            FeedOutcome::Available(cand) => {
                *self.offered.lock().unwrap() = cand.offer.payload.clone();
                Ok(Some(Target::Restart(cand.offer.version)))
            }
            _ => Ok(None),
        }
    }

    fn stage(&self, report: Report<'_>) -> Result<(), String> {
        let payload = self
            .offered
            .lock()
            .unwrap()
            .clone()
            .ok_or("nothing offered")?;
        let path = self
            .engine
            .download_verified_payload(&payload, self.staging.path(), "update.zip", |phase| {
                if let StagePhase::Downloading { downloaded, total } = phase {
                    report(
                        StageStep::Downloading { delta: false },
                        downloaded,
                        total.unwrap_or(payload.size),
                    );
                }
            })
            .map_err(|e| e.to_string())?;
        *self.staged.lock().unwrap() = Some(path);
        Ok(())
    }

    fn install(&self) -> Result<(), String> {
        assert!(
            self.staged.lock().unwrap().is_some(),
            "install before stage"
        );
        self.installs.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    /// As `MacPlatform`: the supervisor relaunches after this process quits, not in-process.
    fn relaunches(&self) -> bool {
        false
    }
}

/// The app's updater over `github`, trusting `trusted`.
fn updater_over(github: Arc<FakeGitHub>, trusted: [u8; 32]) -> (RuneUpdater, Arc<FeedPlatform>) {
    let config = updater::config(&PRODUCTION, "1.0.0", trusted);
    let engine = UpdateEngine::new(
        config,
        Arc::new(updater::feed()),
        github,
        Arc::new(MemoryUpdateStore::default()),
    );
    let platform = Arc::new(FeedPlatform {
        engine,
        offered: Mutex::new(None),
        staging: tempfile::tempdir().unwrap(),
        staged: Mutex::new(None),
        installs: AtomicU32::new(0),
    });
    let p = Arc::clone(&platform);
    let rune_updater = RuneUpdater::new(
        "1.0.0".into(),
        Box::new(move || Ok(Arc::clone(&p) as Arc<dyn Platform>)),
    );
    (rune_updater, platform)
}

/// The demo app with `updater`, checking at launch like a production run.
fn app_with(updater: RuneUpdater, fakes: &Fakes) -> Runtime<AppState> {
    let mut launch = Launch::new(DOGFOOD, DataSource::Demo, fakes.platform());
    launch.menu_bar = false;
    launch.updater = Arc::new(updater);
    launch.check_updates_at_launch = true;
    let mut rt = app::build(launch).headless_runtime(app::BOARD_SIZE, Env::new(false, 1.0));
    wait_for(&mut rt, "core to open", |s| s.boot == Boot::Ready);
    rt
}

#[test]
fn a_signed_update_shows_the_banner_and_update_now_installs_it() {
    let key = generate_keypair().unwrap();
    let github = release("1.0.1", key.secret_key());
    let (updater, platform) = updater_over(Arc::clone(&github), key.public_key);
    let fakes = Fakes::new(true);
    let mut rt = app_with(updater, &fakes);

    wait_for(&mut rt, "the launch check", |s| {
        s.ui.update == Update::Available("1.0.1".into())
    });
    run_for(&mut rt, 0.5);
    assert!(live(&rt, "update-banner").is_some(), "the banner shows");
    assert!(shows_text(&rt, "Version 1.0.1 is ready"));
    assert_eq!(
        rt.state.settings_ui.update,
        UpdateState::Available {
            version: "1.0.1".into()
        },
        "Settings offers it too"
    );
    assert_eq!(
        platform.installs.load(Ordering::SeqCst),
        0,
        "nothing installs unasked"
    );

    tap(&mut rt, "update-install");
    wait_for(&mut rt, "install to be requested", |_| {
        platform.installs.load(Ordering::SeqCst) == 1
    });
    // "Restarting into the new version…": set only on the path that quits the app for the
    // installer.
    wait_for(&mut rt, "the restart state", |s| {
        s.ui.update == Update::Ready
    });

    let asked = github.asked.lock().unwrap().clone();
    assert_eq!(asked.first().map(String::as_str), Some(MANIFEST_URL));
    assert!(asked.iter().any(|u| u == PAYLOAD_URL), "{asked:?}");
    assert!(
        !asked.iter().any(|u| u.ends_with("/latest.json")),
        "never the Tauri feed: {asked:?}"
    );
}

#[test]
fn a_manifest_signed_by_another_key_offers_nothing() {
    let ours = generate_keypair().unwrap();
    let theirs = generate_keypair().unwrap();
    let github = release("1.0.1", theirs.secret_key());
    let (updater, platform) = updater_over(Arc::clone(&github), ours.public_key);
    let fakes = Fakes::new(true);
    let mut rt = app_with(updater, &fakes);

    // The quiet check fails quietly; Settings' check says why.
    wait_for(&mut rt, "the launch check", |_| {
        !github.asked.lock().unwrap().is_empty()
    });
    run_for(&mut rt, 0.5);
    assert_eq!(rt.state.ui.update, Update::Idle);
    assert!(live(&rt, "update-banner").is_none());
    rt.update(|s, _| s.open_settings());
    run_for(&mut rt, 0.5);
    tap(&mut rt, "check-updates");
    wait_for(&mut rt, "Settings' check", |s| {
        matches!(s.settings_ui.update, UpdateState::Error(_))
    });
    assert_eq!(platform.installs.load(Ordering::SeqCst), 0);
}
