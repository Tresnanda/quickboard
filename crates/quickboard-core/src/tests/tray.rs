//! The Tray's Shelf: staging, lanes, Undo, and an all-or-nothing commit.

use std::io::Read;

use super::{find_plaintext, names, png, Env};
use crate::appearance::OwnerKind;
use crate::fakes::{FakeAuth, FakePasteboard};
use crate::files::to_data_url;
use crate::kv::SettingsPatch;
use crate::platform::Capture;
use crate::tray::{CommitEntry, EntryKind};
use crate::{failpoint, Core};

fn labels(core: &Core) -> Vec<(String, Option<String>)> {
    core.tray_entries()
        .unwrap()
        .into_iter()
        .map(|e| (e.label, e.lane))
        .collect()
}

fn l(label: &str, lane: Option<&str>) -> (String, Option<String>) {
    (label.to_string(), lane.map(str::to_string))
}

#[test]
fn entries_of_every_kind_are_staged_in_order() {
    let env = Env::new();
    let core = env.open();
    let item = core
        .add_text_item("Standup", "Meetings", "Work", false, "https://meet")
        .unwrap();
    assert!(core.tray_add_item(&item, "Standup").unwrap().is_some());
    assert_eq!(
        core.tray_add_item(&item, "Standup").unwrap(),
        None,
        "no duplicates"
    );
    core.tray_add_text("note", "buy oat milk", false, Some("Errands"), false)
        .unwrap();
    let img = png(9, 20, 10);
    let f = core
        .tray_add_data_url(&to_data_url("image/png", &img), "shot", "shot", None)
        .unwrap();

    let entries = core.tray_entries().unwrap();
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].kind, EntryKind::Item);
    assert_eq!(entries[0].item_id.as_deref(), Some(item.as_str()));
    assert_eq!(entries[1].value.as_deref(), Some("buy oat milk"));
    assert_eq!(entries[1].lane.as_deref(), Some("Errands"));
    assert_eq!(entries[2].kind, EntryKind::File);
    assert_eq!(entries[2].filename.as_deref(), Some("shot.png"));
    assert_eq!(entries[2].mime.as_deref(), Some("image/png"));
    assert_eq!(entries[2].size, Some(img.len() as u64));
    assert_eq!(core.tray_lanes().unwrap(), ["Errands"]);
    assert_eq!(
        core.tray_image(&f).unwrap(),
        ("image/png".to_string(), img.clone())
    );

    drop(core);
    assert!(find_plaintext(&env.data(), &[b"buy oat milk", b"Errands", &img[20..50]]).is_empty());
}

#[test]
fn lanes_rename_merge_and_delete_without_losing_entries() {
    let env = Env::new();
    let core = env.open();
    core.tray_add_text("a", "a", false, Some("One"), false)
        .unwrap();
    core.tray_add_text("b", "b", false, Some("Two"), false)
        .unwrap();
    core.tray_add_lane("Empty").unwrap();
    core.tray_rename_lane("One", "Uno").unwrap();
    assert_eq!(core.tray_lanes().unwrap(), ["Uno", "Two", "Empty"]);
    core.tray_rename_lane("Uno", "Two").unwrap();
    assert_eq!(core.tray_lanes().unwrap(), ["Two", "Empty"]);
    assert_eq!(labels(&core), [l("a", Some("Two")), l("b", Some("Two"))]);
    core.tray_remove_lane("Two").unwrap();
    assert_eq!(labels(&core), [l("a", None), l("b", None)]);
    let ids: Vec<String> = core
        .tray_entries()
        .unwrap()
        .into_iter()
        .map(|e| e.id)
        .collect();
    core.tray_move(&ids[..1], Some("Fresh")).unwrap();
    assert_eq!(labels(&core), [l("a", Some("Fresh")), l("b", None)]);
    assert_eq!(core.tray_lanes().unwrap(), ["Empty", "Fresh"]);
}

#[test]
fn remove_and_clear_can_be_undone() {
    let env = Env::new();
    let core = env.open();
    core.tray_add_text("a", "a", false, Some("L"), false)
        .unwrap();
    core.tray_add_text("b", "b", false, None, false).unwrap();
    let ids: Vec<String> = core
        .tray_entries()
        .unwrap()
        .into_iter()
        .map(|e| e.id)
        .collect();
    core.tray_remove(&ids[1..]).unwrap();
    assert_eq!(labels(&core), [l("a", Some("L"))]);
    core.tray_restore(&ids[1..], None, &[]).unwrap();
    assert_eq!(labels(&core), [l("a", Some("L")), l("b", None)]);

    let removed = core.tray_clear().unwrap();
    assert!(core.tray_entries().unwrap().is_empty() && core.tray_lanes().unwrap().is_empty());
    core.tray_restore(
        &removed,
        Some(&["L".to_string()]),
        &[(ids[0].clone(), Some("L".into()))],
    )
    .unwrap();
    assert_eq!(labels(&core), [l("a", Some("L")), l("b", None)]);
    assert_eq!(core.tray_lanes().unwrap(), ["L"]);
}

#[test]
fn a_clip_staged_on_the_shelf_is_a_copy() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = env.open();
    core.update_settings(SettingsPatch {
        clipboard_history: Some(true),
        ..Default::default()
    })
    .unwrap();
    core.poll_clipboard(&pb, None).unwrap();
    let img = png(3, 16, 16);
    pb.copy_image(&img);
    let clip = core.poll_clipboard(&pb, None).unwrap().unwrap();
    let e = core.tray_add_clip(&clip, None, false).unwrap();
    core.remove_clips(&[clip]).unwrap();
    let entry = &core.tray_entries().unwrap()[0];
    assert_eq!(
        (entry.label.as_str(), entry.kind),
        ("Pasted image 1", EntryKind::File)
    );
    assert_eq!(core.tray_image(&e).unwrap().1, img);
    let p = core.tray_file_to_temp(&e).unwrap();
    assert_eq!(std::fs::read(&p).unwrap(), img);
    core.release_drag_files(&[p]);
}

#[test]
fn pasting_an_entry_writes_its_text_gated_and_skipped_by_history() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = env.open();
    let secret = core
        .add_text_item("PIN", "Bank", "Personal", true, "9999")
        .unwrap();
    let e1 = core.tray_add_item(&secret, "PIN").unwrap().unwrap();
    let e2 = core
        .tray_add_text("t", "plain", false, None, false)
        .unwrap();
    assert!(core
        .copy_tray_entry(&e1, &FakeAuth::deny("cancelled"), &pb)
        .is_err());
    core.copy_tray_entry(&e1, &FakeAuth::allow(), &pb).unwrap();
    core.copy_tray_entry(&e2, &FakeAuth::deny("unused"), &pb)
        .unwrap();
    assert_eq!(
        pb.writes(),
        [Capture::Text("9999".into()), Capture::Text("plain".into())]
    );
}

fn commit_fixture(env: &Env) -> (Core, Vec<CommitEntry>, Vec<u8>) {
    let core = env.open();
    let img = png(7, 30, 20);
    let t = core
        .tray_add_text("link", "https://example.com", true, None, false)
        .unwrap();
    let f = core
        .tray_add_data_url(
            &to_data_url("image/png", &img),
            "photo.png",
            "photo.png",
            None,
        )
        .unwrap();
    let entries = vec![
        CommitEntry {
            id: t,
            title: "Example".into(),
            content_type: Some("link".into()),
        },
        CommitEntry {
            id: f,
            title: "Photo".into(),
            content_type: Some("image".into()),
        },
    ];
    (core, entries, img)
}

#[test]
fn committing_entries_to_the_board_is_all_or_nothing() {
    let env = Env::new();
    let (core, entries, img) = commit_fixture(&env);
    let blobs_before = names(&env.blobs());

    failpoint::arm(failpoint::TRAY_COMMIT_MID);
    let err = core.tray_commit(&entries, "Work", "Inbox").unwrap_err();
    failpoint::disarm();
    assert!(err.contains("simulated crash"), "{err}");
    assert!(core.list_items().unwrap().is_empty(), "no Item was added");
    assert!(
        core.list_environments().unwrap().is_empty(),
        "no Environment either"
    );
    assert!(core.list_appearance().unwrap().is_empty());
    assert_eq!(core.tray_entries().unwrap().len(), 2, "the Shelf is intact");
    assert_eq!(
        names(&env.blobs()),
        blobs_before,
        "new blobs were cleaned up"
    );

    let ids = core.tray_commit(&entries, "Work", "Inbox").unwrap();
    assert!(core.tray_entries().unwrap().is_empty());
    let items = core.list_items().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].label, "Example");
    assert_eq!(
        (items[0].environment.as_str(), items[0].category.as_str()),
        ("Work", "Inbox")
    );
    assert_eq!(
        core.get_text_value(&ids[0], &FakeAuth::deny("unused"))
            .unwrap(),
        "https://example.com"
    );
    let (info, mut r) = core.open_file(&ids[1], &FakeAuth::deny("unused")).unwrap();
    assert_eq!(
        (info.filename.as_str(), info.mime.as_str()),
        ("photo.png", "image/png")
    );
    let mut bytes = Vec::new();
    r.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, img);
    assert_eq!(
        core.appearance(OwnerKind::Item, &ids[0])
            .unwrap()
            .content_type
            .as_deref(),
        Some("link")
    );
    assert_eq!(
        names(&env.blobs()).len(),
        1,
        "only the new Item's blob remains"
    );
}

#[test]
fn a_commit_with_a_missing_entry_or_title_changes_nothing() {
    let env = Env::new();
    let (core, mut entries, _) = commit_fixture(&env);
    entries[1].title = "  ".into();
    assert!(core.tray_commit(&entries, "Work", "Inbox").is_err());
    entries[1].title = "Photo".into();
    entries.push(CommitEntry {
        id: "gone".into(),
        title: "x".into(),
        content_type: None,
    });
    assert!(core.tray_commit(&entries, "Work", "Inbox").is_err());
    assert!(core.list_items().unwrap().is_empty());
    assert_eq!(core.tray_entries().unwrap().len(), 2);
    assert_eq!(names(&env.blobs()).len(), 1);
}

#[test]
fn transient_entries_are_discarded_with_their_bytes() {
    let env = Env::new();
    let core = env.open();
    let keep = core.tray_add_text("k", "k", false, None, false).unwrap();
    let t = core.tray_add_text("t", "t", false, None, true).unwrap();
    assert!(core.tray_entries().unwrap()[1].transient);
    core.tray_discard(&[keep.clone(), t]).unwrap();
    let left: Vec<String> = core
        .tray_entries()
        .unwrap()
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(left, [keep], "only transient entries are discarded");
}

#[test]
fn deleting_an_item_drops_its_shelf_reference() {
    let env = Env::new();
    let core = env.open();
    let id = core.add_text_item("a", "b", "c", false, "d").unwrap();
    core.tray_add_item(&id, "a").unwrap();
    core.delete_item(&id).unwrap();
    assert!(core.tray_entries().unwrap().is_empty());
}

#[test]
fn a_dropped_file_is_staged_from_disk_encrypted() {
    let env = Env::new();
    let core = env.open();
    let img = png(9, 20, 10);
    let path = env.source_file("drop me.png", &img);
    let id = core
        .tray_add_path(std::path::Path::new(&path), "drop me.png", Some("Trip"))
        .unwrap();
    let e = core.tray_entries().unwrap().pop().unwrap();
    assert_eq!(e.id, id);
    assert_eq!(e.kind, EntryKind::File);
    assert_eq!(e.label, "drop me.png");
    assert_eq!(e.mime.as_deref(), Some("image/png"));
    assert_eq!(e.size, Some(img.len() as u64));
    assert_eq!(e.lane.as_deref(), Some("Trip"));
    assert_eq!(core.tray_image(&id).unwrap().1, img);
    // A file of unknown type keeps no mime; folders and missing files are refused.
    let txt = env.source_file("notes.weird", b"secret drop body");
    let t = core
        .tray_add_path(std::path::Path::new(&txt), "notes.weird", None)
        .unwrap();
    let e = core
        .tray_entries()
        .unwrap()
        .into_iter()
        .find(|e| e.id == t)
        .unwrap();
    assert_eq!(e.mime, None);
    assert!(core.tray_add_path(env.root.path(), "folder", None).is_err());
    assert!(core
        .tray_add_path(std::path::Path::new("/no/such/file"), "x", None)
        .is_err());
    drop(core);
    assert!(find_plaintext(&env.data(), &[b"secret drop body"]).is_empty());
}
