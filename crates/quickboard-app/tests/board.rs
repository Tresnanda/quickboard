//! Seam B for the main window (M5): the real app headless on demo data, driven like a user
//! (clicks, keys, the native file panels answered by the test) and checked in the element tree,
//! the accessibility tree and core.

mod support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use quickboard_app::board::data;
use quickboard_app::state::AppState;
use quickboard_core::platform::{AuthError, Authorizer, Capture};
use quickboard_core::{CoverStyle, OwnerKind};
use rune::{Key, KeyEvent, Mods, Runtime};
use support::*;

const DT: f64 = 1.0 / 60.0;

/// Touch ID that always says yes, for reading back what a test wrote.
struct Allow;

impl Authorizer for Allow {
    fn authorize(&self, _reason: &str) -> Result<(), AuthError> {
        Ok(())
    }
}

fn frames(rt: &mut Runtime<AppState>, n: usize) {
    for _ in 0..n {
        rt.frame(DT);
    }
}

fn click(rt: &mut Runtime<AppState>, key: &str) {
    // Bring it on screen first, as a user would scroll to it.
    let k = key.to_owned();
    rt.update(move |_: &mut AppState, tx: &mut rune::Tx| tx.scroll_into_view(k));
    frames(rt, 30);
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} on screen"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    frames(rt, 20);
}

fn press(rt: &mut Runtime<AppState>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    frames(rt, 20);
}

fn cmd() -> Mods {
    Mods {
        cmd: true,
        ctrl: !cfg!(target_os = "macos"),
        logo: cfg!(target_os = "macos"),
        ..Mods::default()
    }
}

fn type_text(rt: &mut Runtime<AppState>, s: &str) {
    for ch in s.chars() {
        rt.key(KeyEvent {
            key: Key::Text(ch.to_string()),
            mods: Mods::default(),
        });
        rt.frame(DT);
    }
    frames(rt, 5);
}

/// Select everything in the focused field and type over it.
fn retype(rt: &mut Runtime<AppState>, s: &str) {
    press(rt, Key::Text("a".into()), cmd());
    press(rt, Key::Backspace, Mods::default());
    type_text(rt, s);
}

fn item_id(rt: &Runtime<AppState>, label: &str) -> String {
    rt.state
        .board
        .items
        .iter()
        .find(|i| i.label == label)
        .unwrap_or_else(|| panic!("item {label}"))
        .id
        .clone()
}

fn core(rt: &Runtime<AppState>) -> std::sync::Arc<quickboard_core::Core> {
    rt.state.core.clone().expect("core is open")
}

/// The board's visible rows, top to bottom (by Item id).
fn rows(rt: &Runtime<AppState>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.role == "listitem")
        .filter_map(|e| e.key)
        .filter_map(|k| k.strip_prefix("item-").map(str::to_owned))
        .collect()
}

fn toasts(rt: &Runtime<AppState>) -> Vec<String> {
    rt.state
        .toasts
        .messages()
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[test]
fn an_item_is_made_edited_and_deleted_through_the_sheet() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);

    // ⌘N opens the sheet with the label focused.
    press(&mut rt, Key::Text("n".into()), cmd());
    assert!(rt.state.ui.sheet.is_some(), "⌘N opens the sheet");
    assert!(rt.find("sheet").is_some());
    click(&mut rt, "sheet-label");
    type_text(&mut rt, "Garage remote");
    click(&mut rt, "sheet-value");
    type_text(&mut rt, "4711#");
    click(&mut rt, "sheet-category");
    type_text(&mut rt, "Home");
    // The live preview writes the item on the cover.
    assert!(rt.find("sheet-preview-title").is_some());
    assert_eq!(
        rt.state.ui.sheet.as_ref().unwrap().label.text,
        "Garage remote"
    );
    click(&mut rt, "sheet-submit");
    wait_for(&mut rt, "the new item in core", |s| {
        s.board.items.iter().any(|i| i.label == "Garage remote")
    });
    let id = item_id(&rt, "Garage remote");
    let item = rt
        .state
        .board
        .items
        .iter()
        .find(|i| i.id == id)
        .unwrap()
        .clone();
    assert_eq!(item.category, "Home");
    assert_eq!(item.environment, "Personal");
    assert_eq!(core(&rt).get_text_value(&id, &Allow).unwrap(), "4711#");
    // "Added to board", then the sheet closes and the row is on the board.
    wait_for(&mut rt, "the sheet to close", |s| s.ui.sheet.is_none());
    settle(&mut rt);
    assert!(
        rt.find(&format!("item-{id}")).is_some(),
        "the new row shows"
    );
    assert!(toasts(&rt).iter().any(|t| t == "Added to your board"));

    // Edit: the row opens the detail, Edit opens the sheet with the value read back.
    click(&mut rt, &format!("item-{id}"));
    assert!(rt.find("detail").is_some());
    wait_for(&mut rt, "the detail value", |s| {
        s.ui.detail
            .as_ref()
            .is_some_and(|d| d.value.as_deref() == Some("4711#"))
    });
    click(&mut rt, "detail-edit");
    wait_for(&mut rt, "the sheet's value", |s| {
        s.ui.sheet
            .as_ref()
            .is_some_and(|sh| sh.value.text == "4711#")
    });
    click(&mut rt, "sheet-label");
    retype(&mut rt, "Garage remote (new)");
    click(&mut rt, "sheet-submit");
    wait_for(&mut rt, "the rename in core", |s| {
        s.board
            .items
            .iter()
            .any(|i| i.label == "Garage remote (new)")
    });
    assert_eq!(item_id(&rt, "Garage remote (new)"), id, "edited in place");
    wait_for(&mut rt, "the sheet to close", |s| s.ui.sheet.is_none());

    // Delete from the detail, through the confirm dialog.
    settle(&mut rt);
    click(&mut rt, &format!("item-{id}"));
    click(&mut rt, "detail-delete");
    assert!(rt.find("confirm").is_some(), "deleting asks first");
    click(&mut rt, "confirm-ok");
    wait_for(&mut rt, "the delete in core", |s| {
        s.board.items.iter().all(|i| i.id != id)
    });
    assert!(core(&rt).list_items().unwrap().iter().all(|i| i.id != id));
    settle(&mut rt);
    assert!(rt.find(&format!("item-{id}")).is_none());
    assert!(rt.state.ui.detail.is_none());
    assert!(toasts(&rt).iter().any(|t| t == "Item deleted"));
}

#[test]
fn unticking_confidential_with_a_denying_authorizer_changes_nothing() {
    let fakes = Fakes::new(false);
    let mut rt = demo(&fakes);
    settle(&mut rt);
    let item = rt
        .state
        .board
        .items
        .iter()
        .find(|i| i.confidential && i.kind == quickboard_core::Kind::Text)
        .expect("a Confidential text demo item")
        .clone();
    let before = core(&rt).get_text_value(&item.id, &Allow).unwrap();

    click(&mut rt, &format!("item-{}", item.id));
    // Masked, with Touch ID to reveal; a denied reveal shows nothing.
    assert!(rt.find("dots").is_some());
    click(&mut rt, "detail-reveal");
    wait_for(&mut rt, "the reveal to fail", |s| {
        s.ui.detail.as_ref().is_some_and(|d| !d.busy)
    });
    assert!(rt.state.ui.detail.as_ref().unwrap().revealed.is_none());
    click(&mut rt, "detail-edit");
    frames(&mut rt, 30);
    let sheet = rt.state.ui.sheet.as_ref().expect("the edit sheet");
    assert!(sheet.confidential);
    assert!(
        sheet.value.text.is_empty(),
        "a denied read leaves the value empty"
    );

    // Untick, give it a new value, save: core asks Touch ID, which says no.
    click(&mut rt, "sheet-confidential");
    assert!(!rt.state.ui.sheet.as_ref().unwrap().confidential);
    click(&mut rt, "sheet-value");
    type_text(&mut rt, "plain now");
    let asked = fakes.auth.asked.load(Ordering::SeqCst);
    click(&mut rt, "sheet-submit");
    wait_for(&mut rt, "the save to come back", |s| {
        s.ui.sheet.as_ref().is_some_and(|sh| !sh.busy)
    });
    frames(&mut rt, 10);
    assert!(
        fakes.auth.asked.load(Ordering::SeqCst) > asked,
        "core asked Touch ID"
    );

    let after = core(&rt)
        .list_items()
        .unwrap()
        .into_iter()
        .find(|i| i.id == item.id)
        .unwrap();
    assert!(after.confidential, "still Confidential");
    assert_eq!(after.label, item.label);
    assert_eq!(
        core(&rt).get_text_value(&item.id, &Allow).unwrap(),
        before,
        "value unchanged"
    );
    assert!(rt.state.ui.sheet.is_some(), "the sheet stays open");
}

#[test]
fn an_environment_is_created_renamed_and_deleted_with_its_items_moved() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);

    click(&mut rt, "env-add");
    assert!(rt.find("env-modal").is_some());
    click(&mut rt, "env-name");
    type_text(&mut rt, "Side");
    click(&mut rt, "env-icon-terminal");
    click(&mut rt, "env-tint-mint");
    click(&mut rt, "env-save");
    wait_for(&mut rt, "the new environment", |s| {
        s.board.environments.iter().any(|e| e.name == "Side")
    });
    let side = rt
        .state
        .board
        .environments
        .iter()
        .find(|e| e.name == "Side")
        .unwrap()
        .id
        .clone();
    wait_for(&mut rt, "its look", |s| {
        data::look(s, OwnerKind::Environment, &side)
            .is_some_and(|l| l.appearance.icon.as_deref() == Some("terminal"))
    });
    settle(&mut rt);
    assert!(rt.find("env-Side").is_some(), "the sidebar lists it");

    // A name that's taken can't be saved.
    click(&mut rt, "env-manage-Side");
    assert!(rt.find("env-modal").is_some());
    click(&mut rt, "env-name");
    retype(&mut rt, "work");
    assert!(rt.find("env-taken").is_some());
    retype(&mut rt, "Hobby");
    assert!(rt.find("env-taken").is_none());
    click(&mut rt, "env-save");
    wait_for(&mut rt, "the rename", |s| {
        s.board
            .environments
            .iter()
            .any(|e| e.id == side && e.name == "Hobby")
    });
    wait_for(&mut rt, "the modal to close", |s| s.ui.env_modal.is_none());

    // Move an Item in, then delete the Environment: the Item moves to Personal.
    let moved = rt
        .state
        .board
        .items
        .iter()
        .find(|i| i.environment == "Work")
        .unwrap()
        .id
        .clone();
    core(&rt).set_environment(&moved, "Hobby").unwrap();
    wait_for(&mut rt, "the move", |s| {
        s.board
            .items
            .iter()
            .any(|i| i.id == moved && i.environment == "Hobby")
    });
    settle(&mut rt);
    click(&mut rt, "env-Hobby");
    assert_eq!(rt.state.ui.env.as_deref(), Some(side.as_str()));
    click(&mut rt, "env-manage-Hobby");
    click(&mut rt, "env-delete");
    let message = rt
        .state
        .ui
        .confirm
        .as_ref()
        .expect("a confirm")
        .message
        .clone();
    assert!(message.contains("Personal"), "{message}");
    click(&mut rt, "confirm-ok");
    wait_for(&mut rt, "the delete", |s| {
        s.board.environments.iter().all(|e| e.id != side)
    });
    let item = core(&rt)
        .list_items()
        .unwrap()
        .into_iter()
        .find(|i| i.id == moved)
        .unwrap();
    assert_eq!(item.environment, "Personal");
    assert_eq!(rt.state.ui.env, None, "the board leaves the deleted scope");
    wait_for(&mut rt, "the modal to close", |s| s.ui.env_modal.is_none());
}

#[test]
fn a_folder_is_recoloured_restyled_and_given_a_cropped_cover() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);
    let folder = data::folders(&rt.state)[0].0.clone();
    let key_now = |rt: &Runtime<AppState>| {
        rt.state
            .folder_cover(&folder, quickboard_app::board::px::FOLDER)
            .unwrap()
            .0
    };
    let first = key_now(&rt);

    click(&mut rt, &format!("folder-edit-{folder}"));
    assert!(rt.find("folder-editor").is_some());
    click(&mut rt, "folder-tint-rose");
    wait_for(&mut rt, "the tint", |s| {
        data::folder_tint(s, &folder) == quickboard_theme::TintName::Rose
    });
    let tinted = key_now(&rt);
    assert_ne!(tinted, first, "the cover follows the tint");

    click(&mut rt, "folder-style-dither");
    wait_for(&mut rt, "the style", |s| {
        data::folder_style(s, &folder) == CoverStyle::Dither
    });
    let dithered = key_now(&rt);
    assert_ne!(dithered, tinted, "the cover follows the style");
    wait_for(&mut rt, "the dithered cover", |s| {
        s.ui.covers.get(&dithered).is_some()
    });

    // A cover image: the open panel, the cropper, "Use image".
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("cover.png");
    let (w, h) = (300u32, 200u32);
    let rgba: Vec<u8> = (0..w * h)
        .flat_map(|i| [(i % 251) as u8, 120, 200, 255])
        .collect();
    std::fs::write(
        &png,
        quickboard_core::covers::encode_png(w, h, &rgba).unwrap(),
    )
    .unwrap();
    click(&mut rt, "folder-choose-image");
    let _ = rt.resolve_file_dialog(Some(png));
    wait_for(&mut rt, "the cropper", |s| s.ui.cropper.is_some());
    frames(&mut rt, 20);
    assert!(rt.find("cropper").is_some());
    click(&mut rt, "crop-zoom-in");
    assert!((rt.state.ui.cropper.as_ref().unwrap().zoom - 1.2).abs() < 1e-4);
    click(&mut rt, "crop-use");
    wait_for(&mut rt, "the cover image", |s| {
        data::folder_look(s, &folder)
            .1
            .is_some_and(|l| l.cover.is_some())
    });
    let covered = key_now(&rt);
    assert_ne!(covered, dithered);
    let (cat, _) = data::folder_look(&rt.state, &folder);
    let (mime, bytes) = core(&rt)
        .cover(OwnerKind::Category, &cat.unwrap())
        .unwrap()
        .expect("a cover");
    assert_eq!(mime, "image/jpeg", "the cropper saves a JPEG");
    let (cw, ch, _) =
        rune::image::raster_rgba_contain(&bytes, 4096, 4096, Default::default()).unwrap();
    assert!(
        (cw as f32 / ch as f32 - 1.5).abs() < 0.02,
        "the folder crop is 3:2, got {cw}x{ch}"
    );

    // Removing it goes back to the generated cover.
    click(&mut rt, "folder-remove-image");
    wait_for(&mut rt, "the cover removed", |s| {
        data::folder_look(s, &folder)
            .1
            .is_some_and(|l| l.cover.is_none())
    });
    assert_eq!(key_now(&rt), dithered);
}

#[test]
fn the_board_filters_searches_and_opens_the_palette() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);
    let all = rows(&rt).len();
    assert_eq!(all, rt.state.board.items.len());

    // The type filter.
    click(&mut rt, "type-trigger");
    assert!(rt.find("type-menu").is_some());
    click(&mut rt, "type-image");
    assert_eq!(rt.state.ui.type_filter, Some(data::ContentType::Image));
    let links = rows(&rt);
    assert!(!links.is_empty() && links.len() < all);
    for id in &links {
        let item = rt.state.board.items.iter().find(|i| &i.id == id).unwrap();
        assert_eq!(
            data::content_type(&rt.state, item),
            data::ContentType::Image
        );
    }
    assert!(rt.find("type-menu").is_none(), "picking closes the menu");
    click(&mut rt, "type-trigger");
    click(&mut rt, "type-all");

    // Search.
    click(&mut rt, "board-search");
    type_text(&mut rt, "travel");
    assert_eq!(rt.state.ui.query.text, "travel");
    let found = rows(&rt);
    assert!(
        !found.is_empty() && found.len() < all,
        "{} of {all}",
        found.len()
    );
    for id in &found {
        let item = rt.state.board.items.iter().find(|i| &i.id == id).unwrap();
        assert!(
            item.label.to_lowercase().contains("travel")
                || item.category.to_lowercase().contains("travel"),
            "{} matches",
            item.label
        );
    }
    retype(&mut rt, "zzzz no such");
    assert!(
        rt.find("empty").is_some(),
        "nothing matches: the empty state"
    );
    retype(&mut rt, "");

    // A folder, then back.
    let folder = data::folders(&rt.state)[0].0.clone();
    click(&mut rt, &format!("folder-{folder}"));
    assert_eq!(rt.state.ui.category.as_deref(), Some(folder.as_str()));
    let inside = rows(&rt);
    assert!(inside.iter().all(|id| rt
        .state
        .board
        .items
        .iter()
        .any(|i| &i.id == id && i.category == folder)));
    click(&mut rt, "back");
    assert_eq!(rt.state.ui.category, None);

    // Favorites.
    click(&mut rt, "nav-favorites");
    assert!(rt.state.ui.favorites);
    let favs = rows(&rt);
    assert!(!favs.is_empty());
    assert!(favs
        .iter()
        .all(|id| rt.state.board.items.iter().any(|i| &i.id == id && i.pinned)));
    click(&mut rt, "nav-home");

    // ⌘K: the palette, filtered as you type; Escape closes it.
    press(&mut rt, Key::Text("k".into()), cmd());
    assert!(rt.find("palette").is_some());
    type_text(&mut rt, "passport");
    let shown: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.role == "option")
        .filter_map(|e| e.label)
        .collect();
    assert!(!shown.is_empty());
    assert!(shown.iter().all(|l| l.to_lowercase().contains("passport")
        || rt.state.board.items.iter().any(|i| &i.label == l)));
    press(&mut rt, Key::Escape, Mods::default());
    assert!(rt.state.ui.palette.is_none());
    assert!(
        rt.find("palette").is_none(),
        "the palette closes at once (CMD-01)"
    );
}

#[test]
fn copying_records_a_use_and_a_toast_comes_and_goes() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);
    // The least recent unpinned text item.
    let target = rows(&rt)
        .into_iter()
        .rev()
        .find(|id| {
            rt.state.board.items.iter().any(|i| {
                &i.id == id && !i.pinned && !i.confidential && i.kind == quickboard_core::Kind::Text
            })
        })
        .unwrap();
    let before = rows(&rt).iter().position(|id| *id == target).unwrap();
    assert!(before > 0);

    rt.frame(DT);
    let (x, y) = rt.find(&format!("item-{target}")).unwrap();
    rt.pointer_move(x, y);
    frames(&mut rt, 10);
    click(&mut rt, &format!("copy-{target}"));
    wait_for(&mut rt, "the copy", |s| s.ui.copied.is_some());
    let value = core(&rt).get_text_value(&target, &Allow).unwrap();
    assert!(fakes
        .pasteboard
        .writes
        .lock()
        .unwrap()
        .iter()
        .any(|w| matches!(w, Capture::Text(t) if *t == value)));
    assert!(
        rt.find("copied").is_some(),
        "the row says Copied to clipboard"
    );
    assert!(
        rt.state.ui.detail.is_none(),
        "the copy button doesn't open the row"
    );

    // The use moves it to the top of the most-recent list.
    wait_for(&mut rt, "the use to land", |s| {
        s.board
            .items
            .iter()
            .any(|i| i.id == target && i.use_count > 0)
    });
    settle(&mut rt);
    let unpinned: Vec<String> = rows(&rt)
        .into_iter()
        .filter(|id| {
            rt.state
                .board
                .items
                .iter()
                .any(|i| &i.id == id && !i.pinned)
        })
        .collect();
    assert_eq!(unpinned.first(), Some(&target), "most recent first");

    // The toast shows, then leaves after 2.2 s.
    assert!(toasts(&rt).iter().any(|t| t == "Copied to clipboard"));
    assert!(rt
        .elements()
        .iter()
        .any(|e| e.key.as_deref().is_some_and(|k| k.starts_with("toast-"))));
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while !toasts(&rt).is_empty() {
        rt.frame(DT);
        std::thread::sleep(Duration::from_millis(2));
        assert!(std::time::Instant::now() < deadline, "the toast leaves");
    }
    frames(&mut rt, 60);
    assert!(!rt
        .elements()
        .iter()
        .any(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("toast-"))));
}

#[test]
fn a_backup_exports_and_imports_through_the_file_panels() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("backup.json");

    rt.update(|s: &mut AppState, tx: &mut rune::Tx| s.export_backup(tx));
    frames(&mut rt, 2);
    let _ = rt.resolve_file_dialog(Some(path.clone()));
    let n = rt.state.board.items.len();
    // Confidential Items and files stay out of a backup.
    let plain = rt
        .state
        .board
        .items
        .iter()
        .filter(|i| !i.confidential && i.kind == quickboard_core::Kind::Text)
        .count();
    wait_for(&mut rt, "the export", |s| {
        s.toasts
            .messages()
            .iter()
            .any(|t| t.starts_with("Exported"))
    });
    assert!(
        toasts(&rt)
            .iter()
            .any(|t| *t == format!("Exported {plain} items")),
        "{:?}",
        toasts(&rt)
    );
    assert!(path.exists());

    // Lose one Item, import the backup: it comes back.
    let lost = rt
        .state
        .board
        .items
        .iter()
        .find(|i| !i.confidential && i.kind == quickboard_core::Kind::Text)
        .unwrap()
        .clone();
    core(&rt).delete_item(&lost.id).unwrap();
    wait_for(&mut rt, "the delete", |s| s.board.items.len() == n - 1);
    rt.update(|s: &mut AppState, tx: &mut rune::Tx| s.import_backup(tx));
    frames(&mut rt, 2);
    let _ = rt.resolve_file_dialog(Some(path));
    wait_for(&mut rt, "the import", |s| {
        s.toasts
            .messages()
            .iter()
            .any(|t| t.starts_with("Imported"))
    });
    assert!(toasts(&rt).iter().any(|t| t == "Imported 1 item"));
    wait_for(&mut rt, "the item back", |s| {
        s.board.items.iter().any(|i| i.label == lost.label)
    });
}

#[test]
fn covers_settle_and_banners_sit_centred() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while rt.find("covers-ready").is_none() {
        rt.frame(DT);
        std::thread::sleep(Duration::from_millis(5));
        assert!(
            std::time::Instant::now() < deadline,
            "covers settle; waiting on {:?}, thumbs settled: {}",
            rt.state.ui.covers.unsettled(),
            rt.state.thumbs.settled()
        );
    }
    // Every folder card has its cover.
    for (name, _) in data::folders(&rt.state) {
        let key = rt
            .state
            .folder_cover(&name, quickboard_app::board::px::FOLDER)
            .unwrap()
            .0;
        assert!(rt.state.ui.covers.get(&key).is_some(), "{name}'s cover");
    }
    // The tray nudge (the demo has Tray entries) is centred over the board card.
    let card = rt.find("board-card").unwrap();
    let nudge = rt.find("tray-nudge").unwrap();
    assert!(
        (card.0 - nudge.0).abs() < 1.0,
        "nudge centred: {nudge:?} vs {card:?}"
    );
}
