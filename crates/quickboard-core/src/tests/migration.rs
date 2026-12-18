//! v0.2.5 → format v2 → format v3 against the committed fixture: everything
//! survives and decrypts, a snapshot is taken first, and a failure or crash
//! at any point leaves the old data (or the finished new data) readable.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{cat_names, copy_dir, env_names, names, pattern, png, tree, Env};
use crate::crypto::v1_decrypt;
use crate::fakes::{FakeAuth, MemKeys};
use crate::{failpoint, Core, Kind, OpenError};

pub(super) fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v025")
}

pub(super) fn fixture_data() -> PathBuf {
    fixture().join("data")
}

fn manifest() -> Value {
    serde_json::from_slice(&std::fs::read(fixture().join("manifest.json")).unwrap()).unwrap()
}

pub(super) fn fixture_key() -> [u8; 32] {
    manifest()["key"]
        .as_str()
        .unwrap()
        .as_bytes()
        .try_into()
        .unwrap()
}

/// A temp data folder holding a copy of the fixture, with its DEK.
pub(super) fn fixture_env() -> Env {
    let env = Env::with_keys(MemKeys::with_key(fixture_key()));
    copy_dir(&fixture_data(), &env.data());
    env
}

fn backups(env: &Env) -> Vec<PathBuf> {
    names(env.root.path())
        .into_iter()
        .filter(|n| n.starts_with("data.backup-"))
        .map(|n| env.root.path().join(n))
        .collect()
}

/// Every Item, label, flag, timestamp, value, file and the clips survive.
pub(super) fn assert_fixture_survived(core: &Core) {
    let m = manifest();
    let expected = m["items"].as_array().unwrap();
    let items = core.list_items().unwrap();
    assert_eq!(items.len(), expected.len());
    let allow = FakeAuth::allow();
    for e in expected {
        let id = e["id"].as_str().unwrap();
        let it = items.iter().find(|i| i.id == id).expect("item survives");
        assert_eq!(it.label, e["label"].as_str().unwrap());
        assert_eq!(it.category, e["category"].as_str().unwrap());
        assert_eq!(it.environment, e["environment"].as_str().unwrap());
        assert_eq!(
            it.confidential,
            e["confidential"].as_bool().unwrap(),
            "{id}"
        );
        assert_eq!(it.pinned, e["pinned"].as_bool().unwrap(), "{id}");
        assert_eq!(it.use_count, e["use_count"].as_i64().unwrap());
        for t in ["created_at", "updated_at", "last_used_at"] {
            let got = match t {
                "created_at" => it.created_at,
                "updated_at" => it.updated_at,
                _ => it.last_used_at,
            };
            assert_eq!(got, e[t].as_i64().unwrap() * 1000, "{t} in milliseconds");
        }
        match e["kind"].as_str().unwrap() {
            "Text" => {
                assert_eq!(it.kind, Kind::Text);
                assert_eq!(it.mime, None);
                assert_eq!(
                    core.get_text_value(id, &allow).unwrap(),
                    e["value"].as_str().unwrap()
                );
            }
            _ => {
                assert_eq!(it.kind, Kind::File);
                let mime = e["mime"].as_str().unwrap();
                let shown = if it.confidential { None } else { Some(mime) };
                assert_eq!(it.mime.as_deref(), shown);
                let (info, mut r) = core.open_file(id, &allow).unwrap();
                assert_eq!(info.filename, e["filename"].as_str().unwrap());
                assert_eq!(info.mime, mime);
                let size = e["size"].as_u64().unwrap();
                assert_eq!(info.size, size);
                let mut bytes = Vec::new();
                r.read_to_end(&mut bytes).unwrap();
                assert!(
                    bytes == pattern(e["seed"].as_u64().unwrap() as u32, size as usize),
                    "file bytes of {id}"
                );
            }
        }
        if it.confidential {
            let deny = FakeAuth::deny("no");
            let gated = match it.kind {
                Kind::Text => core.get_text_value(id, &deny).is_err(),
                Kind::File => core.open_file(id, &deny).is_err(),
            };
            assert!(gated, "{id} is still behind the gate");
        }
    }
    // The Clipboard history, newest first, timestamps in milliseconds.
    let old: Value = serde_json::from_str(m["clips_json"].as_str().unwrap()).unwrap();
    let clips = core.list_clips().unwrap();
    let old = old.as_array().unwrap();
    assert_eq!(clips.len(), old.len());
    for (c, o) in clips.iter().zip(old) {
        assert_eq!(c.id, o["id"].as_str().unwrap());
        assert_eq!(c.label, o["label"].as_str().unwrap());
        assert_eq!(c.value.as_deref(), o["value"].as_str());
        assert_eq!(c.is_url, o["isUrl"].as_bool().unwrap_or(false));
        assert_eq!(c.source_app.as_deref(), o["sourceApp"].as_str());
        assert_eq!(c.captured_at, o["ts"].as_i64().unwrap() * 1000);
    }
    // The image clip kept its thumbnail (its capture file was long gone).
    assert!(clips[0].has_thumb && !clips[0].has_image);

    // Environments and Categories became rows, named as before.
    assert_eq!(env_names(core), ["Personal", "Side project", "Work"]);
    assert_eq!(cat_names(core).len(), 9);
}

/// The live blobs are exactly the v2 blobs the rows name (four files and the
/// image clip's thumbnail): the v1 `.bin` files and every leftover of an
/// interrupted attempt are gone, and so is every plaintext file a migration
/// imported.
fn assert_only_live_blobs(env: &Env) {
    let blobs = names(&env.blobs());
    assert_eq!(blobs.len(), 5, "{blobs:?}");
    assert!(blobs.iter().all(|n| n.ends_with(".qb2")), "{blobs:?}");
    assert!(!env.data().join("clips.enc.v2").exists());
    assert!(!env.data().join("clips.enc").exists());
}

fn user_version(db: &Path) -> i64 {
    rusqlite::Connection::open(db)
        .unwrap()
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap()
}

/// The data folder is still a readable v0.2.5 folder: schema 0, ten rows,
/// every v1 body, blob and the clips file decrypt under the old key.
fn assert_still_v025(env: &Env) {
    let key = crate::crypto::DataKey::from_bytes(fixture_key());
    let db = env.db();
    assert_eq!(user_version(&env.data().join("quickboard.db")), 0);
    let bodies: Vec<(String, String, Vec<u8>)> = db
        .prepare("SELECT id, kind, body FROM items")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(bodies.len(), 10);
    for (id, kind, body) in bodies {
        v1_decrypt(&key, &body).unwrap();
        if kind == "File" {
            let blob = std::fs::read(env.blobs().join(format!("{id}.bin"))).unwrap();
            v1_decrypt(&key, &blob).unwrap();
        }
    }
    v1_decrypt(&key, &std::fs::read(env.data().join("clips.enc")).unwrap()).unwrap();
}

#[test]
fn the_v025_fixture_migrates_fully() {
    let env = fixture_env();
    let original = tree(&env.data());
    let core = env.open();
    assert_fixture_survived(&core);
    assert_only_live_blobs(&env);
    assert_eq!(env.keys.store_calls(), 0, "the existing DEK is kept");

    // The snapshot is a complete copy of the v0.2.5 folder.
    let snaps = backups(&env);
    assert_eq!(snaps.len(), 1);
    let snap = &snaps[0];
    assert!(snap
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("data.backup-v0-"));
    let copied = tree(snap);
    for (rel, bytes) in &original {
        if rel != "quickboard.db" {
            assert!(copied.get(rel) == Some(bytes), "{rel} copied verbatim");
        }
    }
    let snap_db = rusqlite::Connection::open(snap.join("quickboard.db")).unwrap();
    let n: i64 = snap_db
        .query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 10);
    assert_eq!(user_version(&snap.join("quickboard.db")), 0);

    // The live database is v4, in WAL mode, with no plaintext labels.
    drop(core);
    assert_eq!(user_version(&env.data().join("quickboard.db")), 4);
    let mode: String = env
        .db()
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
    let db_bytes = std::fs::read(env.data().join("quickboard.db")).unwrap();
    let db_text = String::from_utf8_lossy(&db_bytes);
    for e in manifest()["items"].as_array().unwrap() {
        assert!(!db_text.contains(e["label"].as_str().unwrap()));
        assert!(!db_text.contains(e["category"].as_str().unwrap()));
    }
    assert!(!db_text.contains("Side project"));

    // Reopening neither migrates nor snapshots again.
    let core = env.open();
    assert_fixture_survived(&core);
    assert_eq!(backups(&env).len(), 1);
}

#[test]
fn a_failed_migration_leaves_the_original_untouched() {
    let env = fixture_env();
    // Corrupt the largest file's blob (so a quarantine is under way too),
    // then make the migration itself fail just before its commit, after
    // every new file was written.
    let big = manifest()["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["filename"] == "dataset.bin")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let big_path = env.blobs().join(format!("{big}.bin"));
    let mut bytes = std::fs::read(&big_path).unwrap();
    bytes[1000] ^= 0x55;
    std::fs::write(&big_path, &bytes).unwrap();
    let before = tree(&env.data());

    failpoint::arm_failure(failpoint::MIGRATE_BEFORE_COMMIT);
    let err = env.try_open().err().expect("migration must fail");
    failpoint::disarm();
    let OpenError::Migration {
        from, to, backup, ..
    } = &err
    else {
        panic!("expected a migration error, got {err}");
    };
    assert_eq!((*from, *to), (0, 4));
    assert!(backup.as_ref().unwrap().exists(), "the snapshot is kept");
    assert!(err.to_string().contains("left as it was"));
    assert_eq!(
        tree(&env.data()),
        before,
        "the original folder is byte-for-byte unchanged"
    );
    assert!(
        !env.data().join("quarantine").exists(),
        "nothing stays quarantined"
    );

    // With the blob repaired, the next launch migrates everything.
    std::fs::copy(
        fixture_data().join("blobs").join(format!("{big}.bin")),
        &big_path,
    )
    .unwrap();
    let core = env.open();
    assert_fixture_survived(&core);
    assert_only_live_blobs(&env);
}

#[test]
fn a_crash_before_the_commit_leaves_the_original_readable() {
    for point in [
        failpoint::MIGRATE_AFTER_FILES,
        failpoint::MIGRATE_BEFORE_COMMIT,
    ] {
        let env = fixture_env();
        let db_before = std::fs::read(env.data().join("quickboard.db")).unwrap();

        failpoint::arm(point);
        let err = env.try_open().err().expect("simulated crash");
        failpoint::disarm();
        assert!(matches!(err, OpenError::Migration { .. }), "{err}");

        // The transaction rolled back; the old files are intact. The new
        // blobs written before the crash are unreferenced leftovers.
        assert_eq!(
            std::fs::read(env.data().join("quickboard.db")).unwrap(),
            db_before
        );
        assert_still_v025(&env);
        assert!(names(&env.blobs()).iter().any(|n| n.ends_with(".qb2")));

        // The next launch migrates from scratch and sweeps the leftovers.
        let core = env.open();
        assert_fixture_survived(&core);
        assert_only_live_blobs(&env);
    }
}

#[test]
fn a_crash_after_the_commit_is_finished_on_the_next_open() {
    let env = fixture_env();
    failpoint::arm(failpoint::MIGRATE_AFTER_COMMIT);
    let err = env.try_open().err().expect("simulated crash");
    failpoint::disarm();
    assert!(matches!(err, OpenError::Migration { .. }), "{err}");

    // Committed: the database is v2, the converted history waits beside the
    // old file, and the old blobs are still there.
    assert_eq!(user_version(&env.data().join("quickboard.db")), 2);
    assert!(env.data().join("clips.enc.v2").exists());
    assert!(names(&env.blobs()).iter().any(|n| n.ends_with(".bin")));

    let core = env.open();
    assert_fixture_survived(&core);
    assert_only_live_blobs(&env);
}

#[test]
fn a_database_older_than_environments_migrates_into_personal() {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Key, Nonce};

    let key = [3u8; 32];
    let env = Env::with_keys(MemKeys::with_key(key));
    std::fs::create_dir_all(env.data()).unwrap();
    let nonce = [9u8; 12];
    let mut body = nonce.to_vec();
    body.extend(
        Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key))
            .encrypt(Nonce::from_slice(&nonce), &b"old value"[..])
            .unwrap(),
    );
    env.db()
        .execute_batch(
            "CREATE TABLE items(
               id TEXT PRIMARY KEY, label TEXT, kind TEXT, category TEXT,
               confidential INTEGER, pinned INTEGER, body BLOB,
               created_at INTEGER, updated_at INTEGER, last_used_at INTEGER, use_count INTEGER);",
        )
        .unwrap();
    env.db()
        .execute(
            "INSERT INTO items VALUES ('legacy-1', 'Old note', 'Text', 'Uncategorized', 0, 0, ?1,
               1700000000, 1700000000, 1700000000, 0)",
            [body],
        )
        .unwrap();

    let core = env.open();
    let items = core.list_items().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].environment, "Personal");
    assert_eq!(items[0].label, "Old note");
    assert_eq!(items[0].created_at, 1_700_000_000_000);
    assert_eq!(
        core.get_text_value("legacy-1", &FakeAuth::allow()).unwrap(),
        "old value"
    );
}

#[test]
fn a_fresh_folder_needs_no_snapshot() {
    let env = Env::new();
    env.open();
    assert!(backups(&env).is_empty());
    assert_eq!(user_version(&env.data().join("quickboard.db")), 4);
}

// ---------------------------------------------------------------------------
// 2 → 3: plaintext history, staged Tray files and clip captures
// ---------------------------------------------------------------------------

/// Encrypt like v0.2.5 did: `nonce || ct+tag`, no AAD.
fn v1_encrypt(key: &[u8; 32], pt: &[u8]) -> Vec<u8> {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Key, Nonce};
    let nonce = [5u8; 12];
    let mut out = nonce.to_vec();
    out.extend(
        Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key))
            .encrypt(Nonce::from_slice(&nonce), pt)
            .unwrap(),
    );
    out
}

pub(super) fn receipt_png() -> Vec<u8> {
    png(21, 32, 32)
}

pub(super) fn capture_png() -> Vec<u8> {
    png(22, 40, 30)
}

pub(super) const RECEIPT: &str = "staged/18f0a/receipt-fixture.png";
pub(super) const CAPTURE: &str = "quickboard-clip/18f0b/clip.png";

/// The fixture plus what a real v0.2.x install also had on disk: a staged
/// Tray file, a clipboard image capture in the temp folder, and a history
/// whose image clip still points at that capture.
pub(super) fn full_fixture_env() -> Env {
    let env = fixture_env();
    let receipt = env.data().join(RECEIPT);
    std::fs::create_dir_all(receipt.parent().unwrap()).unwrap();
    std::fs::write(&receipt, receipt_png()).unwrap();
    let capture = env.paths().temp_dir.join(CAPTURE);
    std::fs::create_dir_all(capture.parent().unwrap()).unwrap();
    std::fs::write(&capture, capture_png()).unwrap();
    let json = manifest()["clips_json"].as_str().unwrap().replace(
        "/var/folders/xx/T/quickboard-clip/18f0/clip.png",
        &capture.to_string_lossy(),
    );
    std::fs::write(
        env.data().join("clips.enc"),
        v1_encrypt(&fixture_key(), json.as_bytes()),
    )
    .unwrap();
    env
}

fn legacy_file_rows(env: &Env) -> i64 {
    env.db()
        .query_row("SELECT COUNT(*) FROM legacy_files", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn plaintext_history_staged_files_and_captures_become_encrypted() {
    let env = full_fixture_env();
    let core = env.open();
    let clips = core.list_clips().unwrap();
    assert_eq!(clips.len(), 3);
    assert!(clips[0].has_image, "the capture was still there");
    assert_eq!(core.clip_image(&clips[0].id).unwrap().1, capture_png());
    assert_eq!(clips[0].label, "Image 1");

    // Every plaintext file is gone; the snapshot has them all.
    assert!(!env.data().join("staged").exists());
    assert!(!env.paths().temp_dir.join("quickboard-clip").exists());
    assert!(!env.data().join("clips.enc").exists());
    let snap = &backups(&env)[0];
    assert_eq!(std::fs::read(snap.join(RECEIPT)).unwrap(), receipt_png());
    assert_eq!(std::fs::read(snap.join(CAPTURE)).unwrap(), capture_png());

    // The staged files wait, encrypted, for the localStorage import.
    drop(core);
    assert_eq!(legacy_file_rows(&env), 2);
    let core = env.open();
    assert_fixture_survived_with_capture(&core);
}

fn assert_fixture_survived_with_capture(core: &Core) {
    assert_eq!(core.list_items().unwrap().len(), 10);
    assert_eq!(core.list_clips().unwrap().len(), 3);
    assert_eq!(env_names(core), ["Personal", "Side project", "Work"]);
}

#[test]
fn a_crash_before_the_v3_commit_leaves_v2_and_its_files_readable() {
    for point in [
        failpoint::MIGRATE3_AFTER_FILES,
        failpoint::MIGRATE3_BEFORE_COMMIT,
    ] {
        let env = full_fixture_env();
        failpoint::arm(point);
        let err = env.try_open().err().expect("simulated crash");
        failpoint::disarm();
        assert!(
            matches!(err, OpenError::Migration { from: 0, to: 4, .. }),
            "{err}"
        );
        assert_eq!(user_version(&env.data().join("quickboard.db")), 2);
        assert_eq!(
            std::fs::read(env.data().join(RECEIPT)).unwrap(),
            receipt_png()
        );
        assert!(env.paths().temp_dir.join(CAPTURE).exists());
        assert!(env.data().join("clips.enc").exists());

        let core = env.open();
        assert_fixture_survived_with_capture(&core);
        assert_eq!(backups(&env).len(), 2, "a v0 and a v2 snapshot");
        assert!(!env.data().join("staged").exists());
    }
}

#[test]
fn a_crash_after_the_v3_commit_deletes_the_plaintext_on_the_next_open() {
    let env = full_fixture_env();
    failpoint::arm(failpoint::MIGRATE3_AFTER_COMMIT);
    assert!(env.try_open().is_err());
    failpoint::disarm();
    assert_eq!(user_version(&env.data().join("quickboard.db")), 3);
    assert!(env.data().join(RECEIPT).exists(), "not yet deleted");
    let core = env.open();
    assert!(!env.data().join("staged").exists());
    assert!(!env.paths().temp_dir.join("quickboard-clip").exists());
    assert!(!env.data().join("clips.enc").exists());
    assert_fixture_survived_with_capture(&core);
}

#[test]
fn an_unreadable_v2_history_is_quarantined_and_the_upgrade_goes_on() {
    let env = full_fixture_env();
    failpoint::arm(failpoint::MIGRATE3_AFTER_FILES);
    assert!(env.try_open().is_err());
    failpoint::disarm();
    let garbage = b"QBF\x02 definitely not a ciphertext".to_vec();
    std::fs::write(env.data().join("clips.enc"), &garbage).unwrap();

    let core = env.open();
    assert!(core.list_clips().unwrap().is_empty());
    assert!(!env.data().join("clips.enc").exists());
    let q = env.data().join("quarantine");
    let folders = names(&q);
    assert_eq!(folders.len(), 1, "{folders:?}");
    assert!(folders[0].ends_with("-v2-v3"), "{folders:?}");
    let copies: Vec<_> = names(&q.join(&folders[0]))
        .into_iter()
        .filter(|n| n.ends_with(".clips"))
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(
        std::fs::read(q.join(&folders[0]).join(&copies[0])).unwrap(),
        garbage
    );
    assert_eq!(core.quarantine_notice().unwrap().count, 1);
    assert_eq!(core.list_items().unwrap().len(), 10);
}
