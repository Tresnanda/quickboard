//! P0-8: ciphertexts are bound to their row, field, confidential flag and
//! kind. Editing the database directly makes the value fail to decrypt.

use std::io::Read;

use super::{pattern, Env};
use crate::fakes::FakeAuth;

#[test]
fn a_flipped_confidential_flag_fails_to_decrypt() {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("API key", "Secrets", "Work", true, "sk-live-123")
        .unwrap();
    drop(core);
    // Clear the flag to dodge the gate.
    env.db()
        .execute("UPDATE items SET confidential=0 WHERE id=?1", [&id])
        .unwrap();

    let core = env.open();
    let deny = FakeAuth::deny("no prompt was answered");
    let err = core.get_text_value(&id, &deny).unwrap_err();
    assert!(err.contains("failed authentication"), "{err}");
    assert!(
        core.list_items().is_err(),
        "the label is bound to the flag too"
    );
}

#[test]
fn a_flipped_flag_on_a_file_fails_to_decrypt_its_blob() {
    let env = Env::new();
    let core = env.open();
    let src = env.source_file("scan.png", &pattern(3, 70_000));
    let id = core
        .add_file_item("Scan", "Docs", "Personal", true, &src)
        .unwrap();
    drop(core);
    env.db()
        .execute("UPDATE items SET confidential=0 WHERE id=?1", [&id])
        .unwrap();
    let core = env.open();
    assert!(core.read_image(&id, &FakeAuth::allow()).is_err());
    assert!(core.open_file(&id, &FakeAuth::allow()).is_err());
}

#[test]
fn a_swapped_body_fails_to_decrypt() {
    let env = Env::new();
    let core = env.open();
    let a = core
        .add_text_item("A", "x", "Personal", false, "alpha")
        .unwrap();
    let b = core
        .add_text_item("B", "x", "Personal", false, "bravo")
        .unwrap();
    drop(core);
    let db = env.db();
    let body = |id: &str| -> Vec<u8> {
        db.query_row("SELECT body FROM items WHERE id=?1", [id], |r| r.get(0))
            .unwrap()
    };
    let (ba, bb) = (body(&a), body(&b));
    db.execute(
        "UPDATE items SET body=?1 WHERE id=?2",
        rusqlite::params![bb, a],
    )
    .unwrap();
    db.execute(
        "UPDATE items SET body=?1 WHERE id=?2",
        rusqlite::params![ba, b],
    )
    .unwrap();
    drop(db);

    let core = env.open();
    let allow = FakeAuth::allow();
    assert!(core.get_text_value(&a, &allow).is_err());
    assert!(core.get_text_value(&b, &allow).is_err());
    // The labels were not touched and still list.
    assert_eq!(core.list_items().unwrap().len(), 2);
}

#[test]
fn a_body_moved_into_another_field_fails_to_decrypt() {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("Label", "x", "Personal", false, "value")
        .unwrap();
    drop(core);
    env.db()
        .execute("UPDATE items SET label=body WHERE id=?1", [&id])
        .unwrap();
    assert!(env.open().list_items().is_err());
}

#[test]
fn a_swapped_blob_fails_to_decrypt() {
    let env = Env::new();
    let core = env.open();
    let one = env.source_file("one.bin", &pattern(1, 1000));
    let two = env.source_file("two.bin", &pattern(2, 1000));
    let a = core
        .add_file_item("one", "x", "Personal", false, &one)
        .unwrap();
    let b = core
        .add_file_item("two", "x", "Personal", false, &two)
        .unwrap();
    drop(core);
    let db = env.db();
    let name = |id: &str| -> String {
        db.query_row("SELECT blob_name FROM items WHERE id=?1", [id], |r| {
            r.get(0)
        })
        .unwrap()
    };
    let (na, nb) = (name(&a), name(&b));
    db.execute(
        "UPDATE items SET blob_name=?1 WHERE id=?2",
        rusqlite::params![nb, a],
    )
    .unwrap();
    db.execute(
        "UPDATE items SET blob_name=?1 WHERE id=?2",
        rusqlite::params![na, b],
    )
    .unwrap();
    drop(db);

    let core = env.open();
    let (_, mut r) = core.open_file(&a, &FakeAuth::allow()).unwrap();
    let mut out = Vec::new();
    assert!(r.read_to_end(&mut out).is_err());
}
