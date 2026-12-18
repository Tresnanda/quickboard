//! The three screen milestones in one main window: M5's board and shell, M6's Settings,
//! onboarding and recovery screen, and M4's commit sheet and nudge, with one toast stack.

mod support;

use std::sync::Arc;

use quickboard_app::keys::MemoryKeys;
use quickboard_app::launch::DataSource;
use quickboard_app::state::{AppState, Boot, Page};
use quickboard_core::{Core, FlagsPatch, Paths};
use rune::{ElementInfo, Runtime};
use support::*;

/// The live element keyed `key`, or a panic listing what is there.
fn el(rt: &Runtime<AppState>, key: &str) -> ElementInfo {
    live(rt, key).unwrap_or_else(|| {
        let keys: Vec<String> = rt
            .elements()
            .into_iter()
            .filter(|e| !e.exiting)
            .filter_map(|e| e.key)
            .collect();
        panic!("no live {key}: {keys:?}")
    })
}

/// How many live elements are keyed `key`.
fn count(rt: &Runtime<AppState>, key: &str) -> usize {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref() == Some(key))
        .count()
}

/// `inner`'s rectangle lies inside `outer`'s (within half a point).
fn inside(inner: &ElementInfo, outer: &ElementInfo) -> bool {
    let [ix, iy, iw, ih] = inner.rect;
    let [ox, oy, ow, oh] = outer.rect;
    ix >= ox - 0.5 && iy >= oy - 0.5 && ix + iw <= ox + ow + 0.5 && iy + ih <= oy + oh + 0.5
}

#[test]
fn the_sidebar_opens_settings_in_the_board_card_and_home_comes_back() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);
    assert!(live(&rt, "items").is_some(), "the board shows first");

    tap(&mut rt, "nav-settings");
    assert_eq!(rt.state.page, Page::Settings);
    let page = el(&rt, "settings-page");
    let card = el(&rt, "board-card");
    assert!(
        inside(&page, &card),
        "Settings fills M5's main card: {:?} in {:?}",
        page.rect,
        card.rect
    );
    assert!(
        page.path.contains("board-card"),
        "mounted in the card: {}",
        page.path
    );
    // The sidebar stays, with Settings current; M5's placeholder and M6's stand-in shell are gone.
    let nav = el(&rt, "nav-settings");
    assert!(!inside(&nav, &card), "the sidebar sits beside the card");
    assert!(live(&rt, "settings-placeholder").is_none());
    assert!(live(&rt, "sidebar-placeholder").is_none());
    assert!(live(&rt, "main-card").is_none());
    assert_eq!(count(&rt, "settings-title"), 1);
    // Settings' profile card opens M5's profile editor.
    tap(&mut rt, "settings-profile");
    assert!(rt.state.ui.profile.is_some());
    assert!(live(&rt, "profile-editor").is_some());
    rt.update(|s, _| s.close_profile());
    run_for(&mut rt, 0.5);

    tap(&mut rt, "nav-home");
    assert_eq!(rt.state.page, Page::Board);
    run_for(&mut rt, 0.5);
    assert!(live(&rt, "settings-page").is_none());
    assert!(live(&rt, "items").is_some());
}

#[test]
fn onboarding_runs_over_the_board_on_a_first_run() {
    let fakes = Fakes::new(true);
    let mut rt = first_run(&fakes);
    run_for(&mut rt, 0.5);
    let overlay = el(&rt, "onboarding");
    let card = el(&rt, "board-card");
    // M5's board is the layer under it, and the overlay covers the window.
    let window = el(&rt, "main");
    assert!(inside(&card, &overlay));
    assert_eq!(overlay.rect, window.rect);
    assert!(
        live(&rt, "boot-opening").is_none(),
        "the board is open behind"
    );
}

#[test]
fn the_recovery_screen_replaces_the_whole_window_when_the_key_is_missing() {
    let dir = tempfile::Builder::new()
        .prefix("qb-integration-recovery-")
        .tempdir()
        .unwrap();
    {
        let keys = MemoryKeys::default();
        let core = Core::open(Paths::new(dir.path()), &keys).unwrap();
        core.add_text_item("Kept", "Notes", "Personal", false, "safe")
            .unwrap();
        core.tray_add_text("Staged", "a note", false, None, false)
            .unwrap();
        core.update_flags(FlagsPatch {
            onboarded: Some(true),
            ..FlagsPatch::default()
        })
        .unwrap();
    }
    let fakes = Fakes::new(true);
    // A fresh, empty key store: the key is "lost" but the folder has data.
    let mut rt = runtime(
        DataSource::Folder {
            data_dir: dir.path().to_owned(),
            keys: Arc::new(MemoryKeys::default()),
        },
        &fakes,
    );
    wait_for(&mut rt, "core to refuse", |s| {
        matches!(s.boot, Boot::Recovery(_))
    });
    settle(&mut rt);
    assert!(live(&rt, "recovery").is_some());
    for gone in [
        "board",
        "board-card",
        "nav-settings",
        "onboarding",
        "tray-nudge",
        "toasts",
        "commit-sheet",
    ] {
        assert!(
            live(&rt, gone).is_none(),
            "{gone} under the recovery screen"
        );
    }
}

#[test]
fn the_commit_sheet_opens_over_the_board_and_toasts_through_the_shared_stack() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);
    let items_before = rt.state.board.items.len();
    // One nudge: the Tray's pill, placed by the board's notices.
    wait_for(&mut rt, "the nudge", |s| s.tray_nudge_shows());
    run_for(&mut rt, 0.5);
    assert_eq!(count(&rt, "tray-nudge"), 1);
    let nudge = el(&rt, "tray-nudge");
    assert!(nudge.path.contains("top-notices"), "{}", nudge.path);
    assert!(inside(&nudge, &el(&rt, "board-card")));

    tap(&mut rt, "nudge-add");
    wait_for(&mut rt, "the sheet", |s| {
        s.tray_ui.commit.as_ref().is_some_and(|c| c.reveal >= 2)
    });
    run_for(&mut rt, 0.6);
    let sheet = el(&rt, "commit-sheet");
    assert!(
        live(&rt, "board-card").is_some(),
        "the board stays under it"
    );
    assert!(!sheet.path.contains("board-card"), "{}", sheet.path);

    tap(&mut rt, "commit-category");
    type_in(&mut rt, "Inbox");
    tap(&mut rt, "commit-save");
    wait_for(&mut rt, "the commit", |s| {
        s.board.items.len() == items_before + 2
    });
    run_for(&mut rt, 0.2);
    assert_eq!(rt.state.toasts.messages(), ["2 items added to your board"]);
    let toasts = el(&rt, "toasts");
    assert!(
        !toasts.path.contains("board-card"),
        "over every layer: {}",
        toasts.path
    );
    assert!(shows_text(&rt, "2 items added to your board"));
    assert_ne!(
        rt.state.status.as_deref(),
        Some("2 items added to your board"),
        "not the status line"
    );
    wait_for(&mut rt, "the sheet to close", |s| {
        s.tray_ui.commit.is_none()
    });
}

#[test]
fn a_toast_from_settings_shows_in_the_shared_stack() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);
    rt.update(|s, _| s.open_settings());
    run_for(&mut rt, 0.5);
    assert_eq!(rt.state.page, Page::Settings);

    tap(&mut rt, "clear");
    // The confirm dialog is the shared one, Cancel focused first.
    assert!(live(&rt, "confirm").is_some());
    assert!(el(&rt, "confirm-cancel").focused);
    tap(&mut rt, "confirm-ok");
    wait_for(&mut rt, "everything cleared", |s| {
        s.toasts.messages().contains(&"All data cleared")
    });
    run_for(&mut rt, 0.3);
    assert_eq!(count(&rt, "toasts"), 1, "one stack");
    let toast = rt
        .elements()
        .into_iter()
        .find(|e| {
            !e.exiting
                && e.key.as_deref().is_some_and(|k| k.starts_with("toast-"))
                && e.label.as_deref() == Some("All data cleared")
        })
        .expect("the toast's pill");
    assert!(inside(&toast, &el(&rt, "toasts")));
    // It leaves on the shared clock (2.2 s).
    run_for(&mut rt, 3.0);
    assert!(rt.state.toasts.messages().is_empty());
}
