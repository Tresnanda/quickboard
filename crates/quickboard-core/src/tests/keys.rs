//! P0-1: a missing key never mints over existing data; a wrong key is told
//! apart; key-store failures abort before the disk is touched.

use super::{copy_dir, tree, Env};
use crate::fakes::{FakeAuth, MemKeys};
use crate::platform::KeyError;
use crate::OpenError;

#[test]
fn first_run_mints_one_key_and_reopens_with_it() {
    let env = Env::new();
    let id = env
        .open()
        .add_text_item("Note", "Home", "Personal", false, "hello")
        .unwrap();
    assert!(env.data().join("quickboard.db").exists());
    let core = env.open();
    assert_eq!(
        core.get_text_value(&id, &FakeAuth::allow()).unwrap(),
        "hello"
    );
    assert_eq!(env.keys.store_calls(), 1);
}

#[test]
fn missing_key_with_v2_data_is_a_recovery_error_and_writes_nothing() {
    let env = Env::new();
    env.open()
        .add_text_item("Note", "Home", "Personal", false, "hello")
        .unwrap();
    let before = tree(env.root.path());

    let lost = Env {
        root: env.root,
        keys: MemKeys::empty(),
    };
    let err = lost.try_open().err().expect("must refuse to open");
    assert!(matches!(err, OpenError::Recovery), "{err}");
    assert_eq!(lost.keys.store_calls(), 0, "no key may be minted");
    assert_eq!(lost.keys.stored(), None);
    assert_eq!(tree(lost.root.path()), before, "nothing on disk may change");
}

#[test]
fn missing_key_with_v025_data_is_a_recovery_error_and_writes_nothing() {
    let env = Env::new();
    copy_dir(&super::migration::fixture_data(), &env.data());
    let before = tree(env.root.path());
    let err = env.try_open().err().expect("must refuse to open");
    assert!(matches!(err, OpenError::Recovery), "{err}");
    assert_eq!(env.keys.store_calls(), 0);
    assert_eq!(tree(env.root.path()), before);
}

#[test]
fn missing_key_with_only_blobs_or_history_is_a_recovery_error() {
    let blobs_only = Env::new();
    std::fs::create_dir_all(blobs_only.blobs()).unwrap();
    std::fs::write(blobs_only.blobs().join("x.bin"), b"ct").unwrap();
    assert!(matches!(blobs_only.try_open(), Err(OpenError::Recovery)));

    let clips_only = Env::new();
    std::fs::create_dir_all(clips_only.data()).unwrap();
    std::fs::write(clips_only.data().join("clips.enc"), b"ct").unwrap();
    assert!(matches!(clips_only.try_open(), Err(OpenError::Recovery)));
    assert_eq!(
        blobs_only.keys.store_calls() + clips_only.keys.store_calls(),
        0
    );
}

#[test]
fn missing_key_with_an_empty_database_is_a_first_run() {
    let env = Env::new();
    std::fs::create_dir_all(env.data()).unwrap();
    env.db()
        .execute_batch(
            "CREATE TABLE items(
               id TEXT PRIMARY KEY, label TEXT, kind TEXT, category TEXT,
               confidential INTEGER, pinned INTEGER, body BLOB,
               created_at INTEGER, updated_at INTEGER, last_used_at INTEGER, use_count INTEGER,
               environment TEXT NOT NULL DEFAULT 'Personal');",
        )
        .unwrap();
    env.open();
    assert_eq!(env.keys.store_calls(), 1);
}

#[test]
fn wrong_key_on_v2_data_is_a_distinct_error() {
    let env = Env::new();
    env.open()
        .add_text_item("Note", "Home", "Personal", false, "hello")
        .unwrap();
    let before = tree(env.root.path());
    let other = Env {
        root: env.root,
        keys: MemKeys::with_key([7u8; 32]),
    };
    let err = other.try_open().err().expect("must refuse to open");
    assert!(matches!(err, OpenError::WrongKey), "{err}");
    assert_eq!(other.keys.store_calls(), 0);
    assert_eq!(tree(other.root.path()), before);
}

#[test]
fn wrong_key_on_v025_data_is_a_distinct_error_before_any_snapshot() {
    let env = Env::with_keys(MemKeys::with_key([7u8; 32]));
    copy_dir(&super::migration::fixture_data(), &env.data());
    let before = tree(env.root.path());
    let err = env.try_open().err().expect("must refuse to open");
    assert!(matches!(err, OpenError::WrongKey), "{err}");
    assert_eq!(tree(env.root.path()), before, "no snapshot, no migration");
}

#[test]
fn key_store_errors_abort_without_touching_disk() {
    for err in [
        KeyError::Unavailable("keychain read failed: locked".into()),
        KeyError::Malformed("bad DEK length".into()),
    ] {
        let env = Env::with_keys(MemKeys::failing(err.clone()));
        let got = env.try_open().err().expect("open must fail");
        assert!(matches!(got, OpenError::Key(ref e) if *e == err));
        assert_eq!(got.to_string(), err.to_string());
        assert!(!env.data().exists());
        assert_eq!(env.keys.store_calls(), 0);
    }
}

#[test]
fn a_failed_key_store_after_minting_aborts() {
    let env =
        Env::with_keys(MemKeys::empty().with_store_error(KeyError::Unavailable("denied".into())));
    assert!(matches!(
        env.try_open(),
        Err(OpenError::Key(KeyError::Unavailable(_)))
    ));
    assert!(!env.data().exists());
}

/// The recovery path writes nothing, the database's `-wal` and `-shm` files
/// included: probing a live WAL database (as a crash or another process
/// leaves it) must not checkpoint, truncate or delete them.
#[test]
fn the_recovery_probe_leaves_wal_and_shm_byte_identical() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("Note", "Home", "Personal", false, "hello")
        .unwrap();
    core.tray_add_text("t", "in the wal", false, None, false)
        .unwrap();
    // Copy the folder while the connection is open: a non-empty -wal with
    // uncheckpointed pages, and its -shm.
    let lost = Env::with_keys(MemKeys::empty());
    copy_dir(&env.data(), &lost.data());
    drop(core);
    let wal = lost.data().join("quickboard.db-wal");
    assert!(
        std::fs::metadata(&wal).unwrap().len() > 0,
        "the copy has a live WAL"
    );
    assert!(lost.data().join("quickboard.db-shm").exists());

    let before = tree(lost.root.path());
    let err = lost.try_open().err().expect("must refuse to open");
    assert!(matches!(err, OpenError::Recovery), "{err}");
    assert_eq!(
        tree(lost.root.path()),
        before,
        "every file, -wal and -shm included"
    );

    // An empty -wal and a stale -shm next to a v3 database: still data,
    // still untouched.
    let checkpointed = Env::with_keys(MemKeys::empty());
    copy_dir(&env.data(), &checkpointed.data());
    std::fs::write(checkpointed.data().join("quickboard.db-wal"), b"").unwrap();
    std::fs::write(checkpointed.data().join("quickboard.db-shm"), [7u8; 64]).unwrap();
    let before = tree(checkpointed.root.path());
    assert!(matches!(checkpointed.try_open(), Err(OpenError::Recovery)));
    assert_eq!(tree(checkpointed.root.path()), before);
}
