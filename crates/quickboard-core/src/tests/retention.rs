//! Snapshot retention (ADR 0005): the snapshot of a successful migration is
//! deleted at the first open 14 or more days later; a failed migration's
//! snapshot is never deleted automatically.

use std::path::PathBuf;

use super::migration::fixture_env;
use super::{names, Env};
use crate::failpoint;

const DAY: i64 = 24 * 60 * 60 * 1000;
const T0: i64 = 1_800_000_000_000;

fn snapshots(env: &Env) -> Vec<PathBuf> {
    names(env.root.path())
        .into_iter()
        .filter(|n| n.starts_with("data.backup-"))
        .map(|n| env.root.path().join(n))
        .collect()
}

#[test]
fn a_successful_migrations_snapshot_is_deleted_after_14_days() {
    let env = fixture_env();
    drop(env.try_open_at(T0).unwrap());
    assert_eq!(snapshots(&env).len(), 1);

    drop(env.try_open_at(T0 + 13 * DAY).unwrap());
    assert_eq!(snapshots(&env).len(), 1, "kept for 14 days");

    drop(env.try_open_at(T0 + 14 * DAY).unwrap());
    assert!(
        snapshots(&env).is_empty(),
        "deleted at the first launch after"
    );
    drop(env.try_open_at(T0 + 15 * DAY).unwrap());
}

#[test]
fn a_failed_migrations_snapshot_is_never_deleted() {
    let env = fixture_env();
    failpoint::arm_failure(failpoint::MIGRATE_BEFORE_COMMIT);
    assert!(env.try_open_at(T0).is_err());
    failpoint::disarm();
    let failed = snapshots(&env);
    assert_eq!(failed.len(), 1);

    // The retry a day later succeeds with its own snapshot.
    drop(env.try_open_at(T0 + DAY).unwrap());
    assert_eq!(snapshots(&env).len(), 2);

    drop(env.try_open_at(T0 + 400 * DAY).unwrap());
    assert_eq!(snapshots(&env), failed, "only the successful one went");
}

#[test]
fn a_tampered_snapshot_record_never_deletes_another_folder() {
    let env = fixture_env();
    drop(env.try_open_at(T0).unwrap());
    let victim = env.root.path().join("victim");
    std::fs::create_dir_all(&victim).unwrap();
    std::fs::write(victim.join("keep"), b"x").unwrap();
    env.db()
        .execute(
            "INSERT INTO snapshots VALUES ('../victim', 0, 4, 0), ('victim', 0, 4, 0)",
            [],
        )
        .unwrap();
    drop(env.try_open_at(T0 + 30 * DAY).unwrap());
    assert!(victim.join("keep").exists());
    assert!(snapshots(&env).is_empty());
}
