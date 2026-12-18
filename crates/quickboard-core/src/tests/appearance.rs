//! Appearance rows: patched field by field, keyed by owner id, gone with
//! their owner; covers are encrypted blobs.

use super::{cat_id, env_id, find_plaintext, names, png, Env};
use crate::appearance::{AppearancePatch, OwnerKind};
use crate::files::to_data_url;

fn tint(t: &str) -> AppearancePatch {
    AppearancePatch {
        tint: Some(Some(t.into())),
        ..Default::default()
    }
}

#[test]
fn fields_are_set_kept_and_cleared_independently() {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    core.set_appearance(OwnerKind::Item, &id, &tint("rose"))
        .unwrap();
    core.set_appearance(
        OwnerKind::Item,
        &id,
        &AppearancePatch {
            icon: Some(Some("key".into())),
            content_type: Some(Some("code".into())),
            ..Default::default()
        },
    )
    .unwrap();
    let a = core.appearance(OwnerKind::Item, &id).unwrap();
    assert_eq!(
        (
            a.tint.as_deref(),
            a.icon.as_deref(),
            a.content_type.as_deref()
        ),
        (Some("rose"), Some("key"), Some("code"))
    );
    let patch: AppearancePatch = serde_json::from_str(r#"{"tint":null}"#).unwrap();
    core.set_appearance(OwnerKind::Item, &id, &patch).unwrap();
    let a = core.appearance(OwnerKind::Item, &id).unwrap();
    assert_eq!((a.tint, a.icon.as_deref()), (None, Some("key")));

    let list = core.list_appearance().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(
        (list[0].kind, list[0].id.as_str()),
        (OwnerKind::Item, id.as_str())
    );
    let json = serde_json::to_value(&list[0]).unwrap();
    assert_eq!(json["contentType"], "code");
    assert_eq!(json["kind"], "item");
}

#[test]
fn an_unknown_owner_is_refused() {
    let env = Env::new();
    let core = env.open();
    assert!(core
        .set_appearance(OwnerKind::Item, "nope", &tint("rose"))
        .is_err());
    assert!(core
        .set_appearance(OwnerKind::Category, "nope", &tint("rose"))
        .is_err());
    assert!(core.list_appearance().unwrap().is_empty());
}

#[test]
fn deleting_an_item_deletes_its_appearance() {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    core.set_appearance(OwnerKind::Item, &id, &tint("rose"))
        .unwrap();
    core.delete_item(&id).unwrap();
    assert!(core.list_appearance().unwrap().is_empty());
}

#[test]
fn a_cover_is_an_encrypted_blob_replaced_and_removed_cleanly() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    let cat = cat_id(&core, "Work", "Bills");
    let first = png(11, 24, 16);
    core.set_cover(
        OwnerKind::Category,
        &cat,
        Some(&to_data_url("image/png", &first)),
    )
    .unwrap();
    assert_eq!(
        core.cover(OwnerKind::Category, &cat).unwrap(),
        Some(("image/png".to_string(), first.clone()))
    );
    let token = core.list_appearance().unwrap()[0].cover.clone().unwrap();
    assert_eq!(names(&env.blobs()).len(), 1);
    assert!(find_plaintext(&env.data(), &[&first[20..]]).is_empty());

    let second = png(12, 24, 16);
    core.set_cover(
        OwnerKind::Category,
        &cat,
        Some(&to_data_url("image/jpeg", &second)),
    )
    .unwrap();
    let entry = &core.list_appearance().unwrap()[0];
    assert_ne!(
        entry.cover.as_ref(),
        Some(&token),
        "the token changes with the cover"
    );
    assert_eq!(
        core.cover(OwnerKind::Category, &cat).unwrap().unwrap().0,
        "image/jpeg"
    );
    assert_eq!(names(&env.blobs()).len(), 1, "the old cover blob is gone");

    core.set_cover(OwnerKind::Category, &cat, None).unwrap();
    assert_eq!(core.cover(OwnerKind::Category, &cat).unwrap(), None);
    assert!(names(&env.blobs()).is_empty());
    assert!(
        core.list_appearance().unwrap().is_empty(),
        "an empty row goes"
    );
}

#[test]
fn environment_appearance_follows_renames() {
    let env = Env::new();
    let core = env.open();
    let id = core.create_environment("Travel").unwrap();
    core.set_appearance(OwnerKind::Environment, &id, &tint("mint"))
        .unwrap();
    core.rename_environment(&id, "Trips").unwrap();
    let a = core
        .appearance(OwnerKind::Environment, &env_id(&core, "Trips"))
        .unwrap();
    assert_eq!(a.tint.as_deref(), Some("mint"));
}
