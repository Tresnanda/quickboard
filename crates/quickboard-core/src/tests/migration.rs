//! v0.2.5 → format v2 against the committed fixture: everything survives and
//! decrypts, a snapshot is taken first, and a failure or crash at any point
//! leaves the old data (or the finished new data) readable.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{copy_dir, names, pattern, tree, Env};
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

fn fixture_key() -> [u8; 32] {
    manifest()["key"]
        .as_str()
        .unwrap()
        .as_bytes()
        .try_into()
        .unwrap()
}

/// A temp data folder holding a copy of the fixture, with its DEK.
fn fixture_env() -> Env {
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
fn assert_fixture_survived(core: &Core) {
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
    assert_eq!(
        core.load_clip_history().unwrap(),
        m["clips_json"].as_str().unwrap()
    );
}

/// The live blobs are exactly the v2 blobs the rows name: the v1 `.bin`
/// files and every leftover of an interrupted attempt are gone.
fn assert_only_live_blobs(env: &Env) {
    let blobs = names(&env.blobs());
    assert_eq!(blobs.len(), 4, "{blobs:?}");
    assert!(blobs.iter().all(|n| n.ends_with(".qb2")), "{blobs:?}");
    assert!(!env.data().join("clips.enc.v2").exists());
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
    let key = fixture_key();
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

    // The live database is v2, in WAL mode, with no plaintext labels.
    drop(core);
    assert_eq!(user_version(&env.data().join("quickboard.db")), 2);
    let mode: String = env
        .db()
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
    let db_bytes = std::fs::read(env.data().join("quickboard.db")).unwrap();
    let db_text = String::from_utf8_lossy(&db_bytes);
    for e in manifest()["items"].as_array().unwrap() {
        assert!(!db_text.contains(e["label"].as_str().unwrap()));
    }

    // Reopening neither migrates nor snapshots again.
    let core = env.open();
    assert_fixture_survived(&core);
    assert_eq!(backups(&env).len(), 1);
}

#[test]
fn a_failed_migration_leaves_the_original_untouched() {
    let env = fixture_env();
    // Corrupt the largest file's blob: the migration fails part-way through
    // re-encrypting files, after others were already written.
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

    let err = env.try_open().err().expect("migration must fail");
    let OpenError::Migration {
        from, to, backup, ..
    } = &err
    else {
        panic!("expected a migration error, got {err}");
    };
    assert_eq!((*from, *to), (0, 2));
    assert!(backup.as_ref().unwrap().exists(), "the snapshot is kept");
    assert!(err.to_string().contains("left as it was"));
    assert_eq!(
        tree(&env.data()),
        before,
        "the original folder is byte-for-byte unchanged"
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
    assert_eq!(user_version(&env.data().join("quickboard.db")), 2);
}
