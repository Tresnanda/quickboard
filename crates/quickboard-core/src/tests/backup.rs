//! Backup export/import through Core: text only, de-duplicated, atomic.

use super::Env;
use crate::failpoint;

#[test]
fn export_then_import_round_trips_text_and_skips_the_rest() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("API key", "Work", "prod", false, "sk-abc")
        .unwrap();
    core.add_text_item("DB password", "Work", "prod", true, "hunter2")
        .unwrap();
    let src = env.source_file("cert.pem", b"PEM");
    core.add_file_item("cert", "Work", "prod", false, &src)
        .unwrap();
    let path = env.root.path().join("quickboard-backup.json");
    assert_eq!(core.export_backup(&path, Some("0.3.0")).unwrap(), 1);
    let json = std::fs::read_to_string(&path).unwrap();
    assert!(!json.contains("hunter2"), "Confidential values never leave");
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["appVersion"], "0.3.0");
    assert_eq!(
        v["excluded"],
        serde_json::json!({"files": 1, "confidential": 1})
    );
    assert!(
        v["items"][0]["created_at"].as_i64().unwrap() < 10_000_000_000,
        "seconds"
    );

    let preview = core.preview_backup(&path).unwrap();
    assert_eq!((preview.importable, preview.skipped), (1, 2));
    let r = core.import_backup(&path).unwrap();
    assert_eq!(
        (r.imported, r.duplicates, r.skipped),
        (0, 1, 2),
        "already on the board"
    );

    let other = Env::new();
    let fresh = other.open();
    let r = fresh.import_backup(&path).unwrap();
    assert_eq!((r.imported, r.duplicates), (1, 0));
    let it = &fresh.list_items().unwrap()[0];
    assert_eq!(
        (
            it.label.as_str(),
            it.category.as_str(),
            it.environment.as_str()
        ),
        ("API key", "Work", "prod")
    );
}

#[test]
fn an_interrupted_export_leaves_the_previous_file_intact() {
    let env = Env::new();
    let core = env.open();
    let path = env.root.path().join("b.json");
    std::fs::write(&path, b"previous").unwrap();
    failpoint::arm(failpoint::ATOMIC_WRITE_MID);
    assert!(core.export_backup(&path, None).is_err());
    failpoint::disarm();
    assert_eq!(std::fs::read(&path).unwrap(), b"previous");
}
