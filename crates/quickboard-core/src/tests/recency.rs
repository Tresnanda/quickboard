//! "Most recent" means most recently used: every copy, paste and drag-out of
//! an Item stamps `last_used_at` and bumps `use_count`.

use super::Env;
use crate::fakes::{FakeAuth, FakePasteboard};

/// Two Items, `a` created before `b`, with their timestamps pinned to known
/// values (ms): a = 1_000, b = 2_000.
fn two_items(env: &Env) -> (String, String) {
    let core = env.open();
    let a = core
        .add_text_item("A", "Home", "Personal", false, "alpha")
        .unwrap();
    let src = env.source_file("b.png", &super::png(3, 8, 8));
    let b = core
        .add_file_item("B", "Home", "Personal", false, &src)
        .unwrap();
    drop(core);
    let db = env.db();
    for (id, t) in [(&a, 1_000), (&b, 2_000)] {
        db.execute(
            "UPDATE items SET created_at=?1, updated_at=?1, last_used_at=?1 WHERE id=?2",
            rusqlite::params![t, id],
        )
        .unwrap();
    }
    (a, b)
}

fn stamp(core: &crate::Core, id: &str) -> (i64, i64, i64) {
    let it = core
        .list_items()
        .unwrap()
        .into_iter()
        .find(|i| i.id == id)
        .unwrap();
    (it.last_used_at, it.use_count, it.updated_at)
}

/// The order the board shows: `last_used_at || created_at`, newest first.
fn recent(core: &crate::Core) -> Vec<String> {
    let mut items = core.list_items().unwrap();
    items.sort_by_key(|i| {
        std::cmp::Reverse(if i.last_used_at != 0 {
            i.last_used_at
        } else {
            i.created_at
        })
    });
    items.into_iter().map(|i| i.label).collect()
}

#[test]
fn copying_or_pasting_an_item_makes_it_the_most_recent() {
    let env = Env::new();
    let (a, _b) = two_items(&env);
    let core = env.open();
    assert_eq!(recent(&core), ["B", "A"], "newest created first");

    let pb = FakePasteboard::new();
    core.copy_item(&a, &FakeAuth::allow(), &pb).unwrap();
    assert_eq!(recent(&core), ["A", "B"]);
    let (used, count, updated) = stamp(&core, &a);
    assert!(used > 2_000);
    assert_eq!(count, 1);
    assert_eq!(updated, 1_000, "a use is not an edit");
}

#[test]
fn drag_out_and_tray_paste_record_a_use_too() {
    let env = Env::new();
    let (a, b) = two_items(&env);
    let core = env.open();
    core.file_to_temp(&b, &FakeAuth::allow()).unwrap();
    assert_eq!(stamp(&core, &b).1, 1);

    let entry = core.tray_add_item(&a, "A").unwrap().unwrap();
    core.copy_tray_entry(&entry, &FakeAuth::allow(), &FakePasteboard::new())
        .unwrap();
    assert_eq!(stamp(&core, &a).1, 1);
    assert_eq!(recent(&core)[0], "A");
}

#[test]
fn a_denied_or_failed_egress_records_nothing() {
    let env = Env::new();
    let core = env.open();
    let secret = core
        .add_text_item("PIN", "Bank", "Personal", true, "1234")
        .unwrap();
    let before = stamp(&core, &secret);
    let pb = FakePasteboard::new();
    assert!(core
        .copy_item(&secret, &FakeAuth::deny("cancelled"), &pb)
        .is_err());
    assert!(
        core.file_to_temp(&secret, &FakeAuth::allow()).is_err(),
        "not a file"
    );
    assert_eq!(stamp(&core, &secret), before);
}

#[test]
fn writing_a_file_to_a_drop_target_records_a_use() {
    let env = Env::new();
    let (_a, b) = two_items(&env);
    let core = env.open();
    let dest_dir = tempfile::tempdir().unwrap();
    let dest = dest_dir.path().join("b.png");
    core.write_file_to(&b, &FakeAuth::allow(), &dest).unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), super::png(3, 8, 8));
    assert_eq!(stamp(&core, &b).1, 1);
    assert_eq!(recent(&core)[0], "B");
    // Only the file landed: no temp file next to it.
    assert_eq!(std::fs::read_dir(dest_dir.path()).unwrap().count(), 1);
}

#[test]
fn a_denied_drop_writes_nothing_and_records_nothing() {
    let env = Env::new();
    let core = env.open();
    let src = env.source_file("s.png", &super::png(5, 8, 8));
    let secret = core
        .add_file_item("Scan", "Docs", "Personal", true, &src)
        .unwrap();
    let before = stamp(&core, &secret);
    let dest_dir = tempfile::tempdir().unwrap();
    let dest = dest_dir.path().join("s.png");
    assert!(core
        .write_file_to(&secret, &FakeAuth::deny("cancelled"), &dest)
        .is_err());
    assert!(!dest.exists());
    assert_eq!(std::fs::read_dir(dest_dir.path()).unwrap().count(), 0);
    assert_eq!(stamp(&core, &secret), before);
    core.write_file_to(&secret, &FakeAuth::allow(), &dest)
        .unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), super::png(5, 8, 8));
}
