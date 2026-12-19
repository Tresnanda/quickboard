//! Checks a release folder the way the two updaters will read it. Ignored by default;
//! `scripts/release-rune.sh` runs it on what it just assembled:
//!
//! ```sh
//! QB_RELEASE_DIR=release/rune cargo test -p quickboard-app --test release_check -- --ignored
//! ```
//!
//! - The bridge (`latest.json` + `quickboard.app.tar.gz`): `minisign-verify` 0.2.5, called as
//!   `tauri-plugin-updater` 2.10.1's `verify_signature` calls it, with the public key from
//!   `src-tauri/tauri.conf.json` (`QB_TAURI_PUBKEY_FILE` overrides it with a `.key.pub` file;
//!   set it empty to skip, as a dry run without the Tauri CLI does).
//! - The Rune manifest: the app's own feed, configuration and trust policy, with the public key
//!   the app embeds (`QB_RUNE_PUBKEY_FILE` overrides it), then a verified download of the payload.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::{engine::general_purpose::STANDARD, Engine};
use quickboard_app::identity::PRODUCTION;
use quickboard_app::updater::{self, MANIFEST_ASSET};
use rune_update::engine::UpdateEngine;
use rune_update::feed::FeedOutcome;
use rune_update::model::{InstallKind, TargetArch, TargetOs, TargetPlatform};
use rune_update::store::MemoryUpdateStore;
use rune_update::transport::{HttpRequest, HttpResponse, Transport, TransportError};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The repository the assets point at: the real one, or `QB_RELEASE_REPO`'s test repository.
fn repo_url() -> String {
    let repo = std::env::var("QB_RELEASE_REPO").unwrap_or_else(|_| "Tresnanda/quickboard".into());
    format!("https://github.com/{repo}")
}

fn release_dir() -> PathBuf {
    std::env::var_os("QB_RELEASE_DIR")
        .map(PathBuf::from)
        .expect("set QB_RELEASE_DIR to the folder release-rune.sh assembled")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The string value of the first `"key": "…"` in `json`.
fn json_str<'a>(json: &'a str, key: &str) -> &'a str {
    let at = json
        .find(&format!("\"{key}\""))
        .unwrap_or_else(|| panic!("no {key}"));
    let rest = &json[at + key.len() + 2..];
    let rest = &rest[rest.find('"').expect("a string value") + 1..];
    &rest[..rest.find('"').expect("a closed string")]
}

#[test]
#[ignore = "checks a release folder: QB_RELEASE_DIR=… (scripts/release-rune.sh runs it)"]
fn the_bridge_verifies_like_the_tauri_updater() {
    let dir = release_dir();
    let feed = dir.join("latest.json");
    if !feed.exists() {
        eprintln!("no latest.json: not a bridge release");
        return;
    }
    let pubkey = match std::env::var("QB_TAURI_PUBKEY_FILE") {
        Ok(p) if p.is_empty() => {
            eprintln!("QB_TAURI_PUBKEY_FILE is empty: skipping the bridge signature");
            return;
        }
        Ok(p) => std::fs::read_to_string(p).unwrap().trim().to_owned(),
        Err(_) => {
            let conf = std::fs::read_to_string(repo_root().join("src-tauri/tauri.conf.json"))
                .expect("src-tauri/tauri.conf.json (the installed apps' updater key)");
            json_str(&conf, "pubkey").to_owned()
        }
    };
    let feed = std::fs::read_to_string(feed).unwrap();
    assert_eq!(json_str(&feed, "version"), VERSION);
    assert!(
        feed.contains("\"darwin-aarch64\""),
        "the Apple Silicon entry"
    );
    assert_eq!(
        json_str(&feed, "url"),
        format!(
            "{}/releases/download/v{VERSION}/quickboard.app.tar.gz",
            repo_url()
        )
    );
    let tarball = std::fs::read(dir.join("quickboard.app.tar.gz")).unwrap();

    // tauri-plugin-updater's verify_signature, line for line.
    let text = |b64: &str| String::from_utf8(STANDARD.decode(b64).unwrap()).unwrap();
    let key = minisign_verify::PublicKey::decode(&text(&pubkey)).expect("the updater key");
    let sig = minisign_verify::Signature::decode(&text(json_str(&feed, "signature")))
        .expect("a minisign signature");
    key.verify(&tarball, &sig, true)
        .expect("the bridge must verify against the installed apps' updater key");
}

/// GitHub, served from the release folder.
struct Folder {
    manifest: Vec<u8>,
    payload_url: String,
    payload: Vec<u8>,
}

impl Transport for Folder {
    fn get(&self, req: &HttpRequest) -> Result<HttpResponse, TransportError> {
        let latest = format!("{}/releases/latest/download/{MANIFEST_ASSET}", repo_url());
        let body = if req.url == latest {
            self.manifest.clone()
        } else if req.url == self.payload_url {
            self.payload.clone()
        } else {
            return Err(TransportError::Network(format!(
                "unexpected URL {}",
                req.url
            )));
        };
        Ok(HttpResponse {
            status: 200,
            headers: vec![("Content-Length".into(), body.len().to_string())],
            body: Box::new(Cursor::new(body)),
        })
    }
}

#[test]
#[ignore = "checks a release folder: QB_RELEASE_DIR=… (scripts/release-rune.sh runs it)"]
fn the_rune_manifest_verifies_like_the_app() {
    let dir = release_dir();
    let key = match std::env::var("QB_RUNE_PUBKEY_FILE") {
        Ok(p) => updater::parse_public_key(&std::fs::read_to_string(p).unwrap()).unwrap(),
        Err(_) => updater::public_key().expect("the app embeds a public key"),
    };
    let zip = format!("quickboard_{VERSION}_aarch64.app.zip");
    let folder = Folder {
        manifest: std::fs::read(dir.join(MANIFEST_ASSET)).unwrap(),
        payload_url: format!("{}/releases/download/v{VERSION}/{zip}", repo_url()),
        payload: std::fs::read(dir.join(&zip)).unwrap(),
    };
    // A build older than this release asks, on the feed the app would read.
    let repo = std::env::var("QB_RELEASE_REPO").ok();
    let engine = UpdateEngine::new(
        updater::config(&PRODUCTION, "0.0.1", key),
        Arc::new(updater::feed_from(updater::repo_override(repo.as_deref()))),
        Arc::new(folder),
        Arc::new(MemoryUpdateStore::default()),
    );
    let mac = TargetPlatform {
        os: TargetOs::Macos,
        arch: TargetArch::Aarch64,
        install: InstallKind::MacosApp,
    };
    let candidate = match engine.check_feed(mac, &[]).expect("the manifest verifies") {
        FeedOutcome::Available(c) => c,
        other => panic!("expected an update, got {other:?}"),
    };
    assert_eq!(candidate.offer.version, VERSION);
    let payload = candidate
        .offer
        .payload
        .expect("a payload for darwin-aarch64");
    let staging = tempfile::tempdir().unwrap();
    engine
        .download_verified_payload(&payload, staging.path(), "update.zip", |_| {})
        .expect("the payload matches the manifest's size and SHA-256");
}
