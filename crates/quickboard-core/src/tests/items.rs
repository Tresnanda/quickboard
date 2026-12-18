//! Item CRUD, the Confidential gate, staging and timestamps through Core.

use std::path::Path;

use super::{names, now_ms, Env};
use crate::fakes::FakeAuth;
use crate::{Core, Kind};

fn core_is_send_and_sync<T: Send + Sync>() {}

#[test]
fn core_is_shareable_between_threads() {
    core_is_send_and_sync::<Core>();
}

#[test]
fn add_list_and_read_text() {
    let env = Env::new();
    let core = env.open();
    let before = now_ms();
    let id = core
        .add_text_item("BCA IBAN", "Finance", "Personal", false, "ID1234567890")
        .unwrap();
    let items = core.list_items().unwrap();
    assert_eq!(items.len(), 1);
    let it = &items[0];
    assert_eq!(it.label, "BCA IBAN");
    assert_eq!(it.category, "Finance");
    assert_eq!(it.environment, "Personal");
    assert_eq!(it.kind, Kind::Text);
    assert!(!it.pinned && !it.confidential);
    assert_eq!(it.mime, None);
    assert!(
        it.created_at >= before && it.created_at <= now_ms(),
        "milliseconds"
    );
    assert_eq!(
        core.get_text_value(&id, &FakeAuth::deny("unused")).unwrap(),
        "ID1234567890"
    );
}

#[test]
fn labels_and_values_are_not_plaintext_on_disk() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item(
        "Secret label xyz",
        "Home",
        "Personal",
        false,
        "secret value xyz",
    )
    .unwrap();
    drop(core);
    let mut bytes = std::fs::read(env.data().join("quickboard.db")).unwrap();
    bytes.extend(std::fs::read(env.data().join("quickboard.db-wal")).unwrap_or_default());
    let text = String::from_utf8_lossy(&bytes);
    assert!(!text.contains("Secret label xyz"));
    assert!(!text.contains("secret value xyz"));
}

#[test]
fn pin_update_and_delete() {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("Plate", "Home", "Personal", false, "B1234XYZ")
        .unwrap();
    core.set_pinned(&id, true).unwrap();
    assert!(core.list_items().unwrap()[0].pinned);

    core.update_item(
        &id,
        "Car plate",
        "Car",
        "Work",
        false,
        Some("B9999ABC"),
        &FakeAuth::allow(),
    )
    .unwrap();
    let it = &core.list_items().unwrap()[0];
    assert_eq!(
        (
            it.label.as_str(),
            it.category.as_str(),
            it.environment.as_str()
        ),
        ("Car plate", "Car", "Work")
    );
    assert_eq!(
        core.get_text_value(&id, &FakeAuth::allow()).unwrap(),
        "B9999ABC"
    );

    // Keeping the body (None) keeps the value.
    core.update_item(&id, "Plate", "Car", "Work", false, None, &FakeAuth::allow())
        .unwrap();
    assert_eq!(
        core.get_text_value(&id, &FakeAuth::allow()).unwrap(),
        "B9999ABC"
    );

    core.delete_item(&id).unwrap();
    assert!(core.list_items().unwrap().is_empty());
    assert!(core.get_text_value(&id, &FakeAuth::allow()).is_err());
    assert!(core.delete_item(&id).is_err(), "a tombstone is not live");
}

#[test]
fn changing_the_confidential_flag_re_encrypts_text() {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("PIN", "Bank", "Personal", false, "1234")
        .unwrap();
    core.update_item(
        &id,
        "PIN",
        "Bank",
        "Personal",
        true,
        None,
        &FakeAuth::allow(),
    )
    .unwrap();
    let deny = FakeAuth::deny("no");
    assert!(core.get_text_value(&id, &deny).is_err());
    assert_eq!(
        core.get_text_value(&id, &FakeAuth::allow()).unwrap(),
        "1234"
    );
    assert_eq!(core.list_items().unwrap()[0].label, "PIN");

    core.update_item(
        &id,
        "PIN",
        "Bank",
        "Personal",
        false,
        None,
        &FakeAuth::allow(),
    )
    .unwrap();
    assert_eq!(core.get_text_value(&id, &deny).unwrap(), "1234");
}

#[test]
fn changing_the_confidential_flag_re_encrypts_the_file_and_drops_the_old_blob() {
    let env = Env::new();
    let core = env.open();
    let src = env.source_file("scan.png", &super::pattern(9, 150_000));
    let id = core
        .add_file_item("Scan", "Docs", "Personal", false, &src)
        .unwrap();
    assert_eq!(
        core.list_items().unwrap()[0].mime.as_deref(),
        Some("image/png")
    );
    let first = names(&env.blobs());
    assert_eq!(first.len(), 1);

    core.update_item(
        &id,
        "Scan",
        "Docs",
        "Personal",
        true,
        None,
        &FakeAuth::allow(),
    )
    .unwrap();
    let second = names(&env.blobs());
    assert_eq!(second.len(), 1, "the old blob is removed after the commit");
    assert_ne!(first, second);
    assert_eq!(
        core.list_items().unwrap()[0].mime,
        None,
        "confidential hides the mime"
    );
    assert!(core.read_image(&id, &FakeAuth::deny("no")).is_err());
    assert_eq!(
        core.read_image(&id, &FakeAuth::allow()).unwrap(),
        super::pattern(9, 150_000)
    );

    core.update_item(
        &id,
        "Scan",
        "Docs",
        "Personal",
        false,
        None,
        &FakeAuth::allow(),
    )
    .unwrap();
    assert_eq!(
        core.list_items().unwrap()[0].mime.as_deref(),
        Some("image/png")
    );
    assert_eq!(
        core.read_image(&id, &FakeAuth::deny("unused")).unwrap(),
        super::pattern(9, 150_000)
    );
}

#[test]
fn confidential_text_needs_auth() {
    let env = Env::new();
    let core = env.open();
    let secret = core
        .add_text_item("KTP number", "Identity", "Personal", true, "1234567890")
        .unwrap();
    let plain = core
        .add_text_item("Nickname", "Personal", "Personal", false, "hi")
        .unwrap();

    let deny = FakeAuth::deny("biometric auth failed: UserCanceled");
    assert_eq!(
        core.get_text_value(&secret, &deny),
        Err("biometric auth failed: UserCanceled".to_string())
    );
    assert_eq!(core.get_text_value(&plain, &deny).unwrap(), "hi");
    assert_eq!(deny.calls(), 1, "only the confidential read prompted");
    assert_eq!(
        core.get_text_value(&secret, &FakeAuth::allow()).unwrap(),
        "1234567890"
    );
}

#[test]
fn file_egress_is_gated_and_writes_drag_temp() {
    let env = Env::new();
    let core = env.open();
    let src = env.source_file("ktp.png", b"PNGBYTES");
    let id = core
        .add_file_item("KTP", "Identity", "Personal", true, &src)
        .unwrap();
    assert_eq!(core.list_items().unwrap()[0].mime, None);

    let deny = FakeAuth::deny("no");
    assert!(core.file_to_temp(&id, &deny).is_err());
    assert!(core.image_data_url(&id, &deny).is_err());
    assert!(core.read_image(&id, &deny).is_err());
    assert!(core.open_file(&id, &deny).is_err());
    assert!(!env.root.path().join("tmp").join("quickboard-drag").exists());

    let allow = FakeAuth::allow();
    let p = core.file_to_temp(&id, &allow).unwrap();
    assert_eq!(
        Path::new(&p),
        env.root
            .path()
            .join("tmp")
            .join("quickboard-drag")
            .join("ktp.png")
    );
    assert_eq!(std::fs::read(&p).unwrap(), b"PNGBYTES");
    assert_eq!(
        core.image_data_url(&id, &allow).unwrap(),
        crate::files::to_data_url("image/png", b"PNGBYTES")
    );
    assert_eq!(core.read_image(&id, &allow).unwrap(), b"PNGBYTES");
}

#[test]
fn read_image_rejects_non_images() {
    let env = Env::new();
    let core = env.open();
    let src = env.source_file("doc.pdf", b"%PDF");
    let id = core
        .add_file_item("Doc", "Work", "Personal", false, &src)
        .unwrap();
    assert_eq!(
        core.list_items().unwrap()[0].mime.as_deref(),
        Some("application/pdf")
    );
    assert_eq!(
        core.read_image(&id, &FakeAuth::allow()),
        Err("item is not an image".to_string())
    );
}

#[test]
fn drag_out_temp_files_live_only_until_released() {
    let env = Env::new();
    let core = env.open();
    let root = env.root.path();
    let drag = root.join("tmp").join("quickboard-drag");
    let src = env.source_file("My File (1).pdf", b"%PDF");
    let id = core
        .add_file_item("Doc", "Work", "Personal", false, &src)
        .unwrap();
    let p = core.file_to_temp(&id, &FakeAuth::allow()).unwrap();
    assert_eq!(
        Path::new(&p),
        drag.join("My File (1).pdf"),
        "the real filename"
    );
    let note = core.stage_text_file("Hello", "world").unwrap();
    assert_eq!(Path::new(&note), drag.join("Hello.txt"));
    let icon = core
        .write_drag_icon(&crate::files::to_data_url("image/png", b"I"))
        .unwrap();
    assert!(icon.ends_with("drag-icon.png"));

    let outside = env.source_file("keep.txt", b"x");
    assert_eq!(
        core.release_drag_files(&[p.clone(), note.clone(), outside.clone()]),
        2
    );
    assert!(!Path::new(&p).exists() && !Path::new(&note).exists());
    assert!(
        Path::new(&outside).exists(),
        "only drag-folder files are released"
    );
}
