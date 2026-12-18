//! ADR 0005 refinement: a row or blob a migration can't decrypt is set aside
//! in `quarantine/`, the rest migrates, and the UI is told once.

use std::path::Path;

use serde_json::Value;

use super::migration::fixture_env;
use super::{names, Env};
use crate::failpoint;
use crate::fakes::FakeAuth;

fn manifest_items() -> Vec<Value> {
    let p = super::migration::fixture().join("manifest.json");
    let m: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    m["items"].as_array().unwrap().clone()
}

fn id_of(filter: impl Fn(&Value) -> bool) -> String {
    manifest_items().into_iter().find(filter).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string()
}

/// The fixture with one corrupted file blob and one corrupted text row.
fn corrupted_fixture() -> (Env, String, String, Vec<u8>) {
    let env = fixture_env();
    let file = id_of(|e| e["filename"] == "dataset.bin");
    let text = id_of(|e| e["kind"] == "Text" && e["confidential"] == false);
    let blob = env.blobs().join(format!("{file}.bin"));
    let mut bytes = std::fs::read(&blob).unwrap();
    bytes[1000] ^= 0x55;
    std::fs::write(&blob, &bytes).unwrap();
    let db = env.db();
    let mut body: Vec<u8> = db
        .query_row("SELECT body FROM items WHERE id=?1", [&text], |r| r.get(0))
        .unwrap();
    let last = body.len() - 1;
    body[last] ^= 0x01;
    db.execute(
        "UPDATE items SET body=?1 WHERE id=?2",
        rusqlite::params![body, text],
    )
    .unwrap();
    (env, file, text, bytes)
}

fn quarantine_folder(data: &Path) -> std::path::PathBuf {
    let q = data.join("quarantine");
    let folders = names(&q);
    assert_eq!(folders.len(), 1, "{folders:?}");
    q.join(&folders[0])
}

#[test]
fn unreadable_rows_and_blobs_are_quarantined_and_the_rest_migrates() {
    let (env, file, text, corrupted) = corrupted_fixture();
    let core = env.open();

    // Everything else migrated and opens.
    let items = core.list_items().unwrap();
    assert_eq!(items.len(), manifest_items().len() - 2);
    assert!(items.iter().all(|i| i.id != file && i.id != text));
    let allow = FakeAuth::allow();
    for it in &items {
        match it.kind {
            crate::Kind::Text => drop(core.get_text_value(&it.id, &allow).unwrap()),
            crate::Kind::File => drop(core.open_file(&it.id, &allow).unwrap()),
        }
    }
    assert_eq!(core.list_clips().unwrap().len(), 3);

    // The folder: a manifest naming both, the sealed rows, the raw blob.
    let dir = quarantine_folder(&env.data());
    assert!(dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .ends_with("-v0-v2"));
    let m: Value =
        serde_json::from_slice(&std::fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    assert_eq!((m["from"].as_i64(), m["to"].as_i64()), (Some(0), Some(2)));
    let entries = m["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    let ids: Vec<&str> = entries
        .iter()
        .map(|e| e["item_id"].as_str().unwrap())
        .collect();
    assert!(ids.contains(&file.as_str()) && ids.contains(&text.as_str()));
    let file_entry = entries
        .iter()
        .find(|e| e["item_id"] == file.as_str())
        .unwrap();
    let blob_copy = file_entry["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f.as_str().unwrap())
        .find(|f| f.ends_with(".blob"))
        .unwrap();
    assert_eq!(std::fs::read(dir.join(blob_copy)).unwrap(), corrupted);
    // No plaintext label of the quarantined rows lands on disk outside the
    // snapshot.
    let labels: Vec<String> = manifest_items()
        .iter()
        .filter(|e| e["id"] == file.as_str() || e["id"] == text.as_str())
        .map(|e| e["label"].as_str().unwrap().to_string())
        .collect();
    let needles: Vec<&[u8]> = labels.iter().map(|l| l.as_bytes()).collect();
    let hits = super::find_plaintext(&env.data().join("quarantine"), &needles);
    assert!(hits.is_empty(), "{hits:?}");

    // One notice, shown once.
    let n = core.quarantine_notice().unwrap();
    assert_eq!(n.count, 2);
    core.dismiss_quarantine_notice().unwrap();
    assert_eq!(core.quarantine_notice(), None);
    drop(core);
    assert_eq!(env.open().quarantine_notice(), None);
}

#[test]
fn a_crash_before_the_commit_leaves_no_quarantine_and_the_retry_makes_one() {
    let (env, _, _, _) = corrupted_fixture();
    failpoint::arm(failpoint::MIGRATE_BEFORE_COMMIT);
    assert!(env.try_open().is_err());
    failpoint::disarm();
    // The crash left a `.partial` folder; the original rows are still v0.2.5.
    let q = env.data().join("quarantine");
    assert!(names(&q).iter().all(|n| n.ends_with(".partial")));

    let core = env.open();
    let dir = quarantine_folder(&env.data());
    assert!(!dir.to_string_lossy().ends_with(".partial"));
    assert_eq!(core.quarantine_notice().unwrap().count, 2);
}

#[test]
fn a_crash_after_the_commit_keeps_the_quarantine() {
    let (env, _, _, _) = corrupted_fixture();
    failpoint::arm(failpoint::MIGRATE_AFTER_COMMIT);
    assert!(env.try_open().is_err());
    failpoint::disarm();
    let core = env.open();
    let dir = quarantine_folder(&env.data());
    assert!(!dir.to_string_lossy().ends_with(".partial"));
    assert_eq!(core.quarantine_notice().unwrap().count, 2);
    assert_eq!(core.list_items().unwrap().len(), manifest_items().len() - 2);
}
