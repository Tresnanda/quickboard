//! Seam B for the Tray (M4): the real app headless on the demo core with fake platform pieces,
//! driven like a person drives it (the hotkey, drops, clicks, typing, Escape) and checked
//! through the Tray's element and accessibility trees and through core.

mod support;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use quickboard_app::app::on_tray_hotkey;
use quickboard_app::state::{AppState, TRAY};
use quickboard_app::tray::{copy, Lane, View};
use quickboard_core::{EntryKind, Kind};
use rune::{Key, KeyEvent, Mods, Runtime};
use support::*;

const DT: f64 = 1.0 / 60.0;

/// The demo app with the Tray open and its entrance played.
fn open_tray(fakes: &Fakes) -> Runtime<AppState> {
    let mut rt = demo(fakes);
    rt.update(on_tray_hotkey);
    settle(&mut rt);
    run(&mut rt, 30);
    rt
}

fn in_tray<R>(rt: &mut Runtime<AppState>, f: impl FnOnce(&mut Runtime<AppState>) -> R) -> R {
    rt.with_window(TRAY, f).expect("the Tray is open")
}

/// Frames in the board (where the app's poll runs) and the Tray.
fn run(rt: &mut Runtime<AppState>, n: usize) {
    for _ in 0..n {
        rt.frame(DT);
        if rt.state.tray_open {
            in_tray(rt, |w| w.frame(DT));
        }
    }
}

/// Frames until `done`, with real time passing (core and timers run on threads).
fn run_until(rt: &mut Runtime<AppState>, what: &str, done: impl Fn(&AppState) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !done(&rt.state) {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        run(rt, 1);
        std::thread::sleep(Duration::from_millis(5));
    }
    run(rt, 3);
}

fn click(rt: &mut Runtime<AppState>, key: &str) {
    in_tray(rt, |w| {
        w.frame(DT);
        let (x, y) = w.find(key).unwrap_or_else(|| {
            let keys: Vec<String> = w.elements().into_iter().filter_map(|e| e.key).collect();
            panic!("{key} in the Tray: {keys:?}")
        });
        w.pointer_down(x, y);
        w.pointer_up(x, y);
    });
    run(rt, 20);
}

fn click_main(rt: &mut Runtime<AppState>, key: &str) {
    rt.frame(DT);
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} in the main window"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    run(rt, 20);
}

fn press_key(rt: &mut Runtime<AppState>, key: Key) {
    in_tray(rt, |w| {
        w.key(KeyEvent {
            key,
            mods: Mods::default(),
        })
    });
    run(rt, 10);
}

fn type_in_tray(rt: &mut Runtime<AppState>, s: &str) {
    for ch in s.chars() {
        press_key(rt, Key::Text(ch.to_string()));
    }
}

fn type_in_main(rt: &mut Runtime<AppState>, s: &str) {
    for ch in s.chars() {
        rt.key(KeyEvent {
            key: Key::Text(ch.to_string()),
            mods: Mods::default(),
        });
        run(rt, 2);
    }
}

fn tray_has(rt: &mut Runtime<AppState>, key: &str) -> bool {
    in_tray(rt, |w| {
        w.frame(DT);
        w.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    })
}

fn tray_lists(rt: &mut Runtime<AppState>, label: &str) -> bool {
    in_tray(rt, |w| has_list_item(w, label))
}

fn notice(rt: &mut Runtime<AppState>) -> Option<String> {
    rt.state.tray_ui.notice.as_ref().map(|n| n.text.clone())
}

fn entry_id(rt: &Runtime<AppState>, label: &str) -> String {
    rt.state
        .board
        .tray
        .iter()
        .find(|e| e.label == label)
        .unwrap_or_else(|| panic!("entry {label}"))
        .id
        .clone()
}

#[test]
fn dropped_text_and_files_land_on_the_shelf() {
    let fakes = Fakes::new(true);
    let mut rt = open_tray(&fakes);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("boarding-pass.pdf");
    std::fs::write(&file, b"%PDF-1.4 boarding pass").unwrap();
    let before = rt.state.board.tray.len();

    // A text drag hovers (the overlay shows), then drops.
    in_tray(&mut rt, |w| {
        let (x, y) = w.find("tray-list").unwrap();
        w.drag_text(Some((x, y)));
        w.frame(DT);
    });
    run(&mut rt, 5);
    assert!(rt.state.tray_ui.dropping, "the drop overlay shows");
    assert!(tray_has(&mut rt, "tray-drop"));
    in_tray(&mut rt, |w| {
        let (x, y) = w.find("tray-list").unwrap();
        w.drop_text("Gate B42, boarding 9:40\nSeat 14C", Some((x, y)));
    });
    run_until(&mut rt, "the text entry", |s| {
        s.board
            .tray
            .iter()
            .any(|e| e.label == "Gate B42, boarding 9:40")
    });
    assert!(!rt.state.tray_ui.dropping, "the overlay goes with the drop");

    // A file from Finder.
    in_tray(&mut rt, |w| {
        let (x, y) = w.find("tray-list").unwrap();
        w.drop_files(vec![file.clone()], Some((x, y)));
    });
    run_until(&mut rt, "the file entry", |s| {
        s.board.tray.iter().any(|e| e.label == "boarding-pass.pdf")
    });

    assert_eq!(rt.state.board.tray.len(), before + 2);
    let text = rt
        .state
        .board
        .tray
        .iter()
        .find(|e| e.label == "Gate B42, boarding 9:40")
        .unwrap()
        .clone();
    assert_eq!(text.kind, EntryKind::Text);
    assert_eq!(
        text.value.as_deref(),
        Some("Gate B42, boarding 9:40\nSeat 14C")
    );
    let pdf = entry_id(&rt, "boarding-pass.pdf");
    assert_eq!(
        rt.state.core.as_ref().unwrap().tray_image(&pdf).unwrap().1,
        b"%PDF-1.4 boarding pass"
    );
    for (label, id) in [
        ("Gate B42, boarding 9:40", text.id),
        ("boarding-pass.pdf", pdf),
    ] {
        assert!(tray_has(&mut rt, &format!("entry-{id}")), "row for {label}");
        assert!(tray_lists(&mut rt, label), "a11y row for {label}");
    }
}

#[test]
fn lanes_are_added_renamed_and_removed_and_undo_brings_them_back() {
    let fakes = Fakes::new(true);
    let mut rt = open_tray(&fakes);

    // + opens the field; Enter makes the lane and filters to it.
    click(&mut rt, "lane-add");
    assert!(rt.state.tray_ui.editing.is_some());
    type_in_tray(&mut rt, "Trip");
    press_key(&mut rt, Key::Enter);
    run_until(&mut rt, "the lane", |s| s.board.lanes == ["Trip"]);
    assert_eq!(rt.state.tray_ui.lane, Lane::Named("Trip".into()));
    assert!(tray_has(&mut rt, "lane-Trip"));
    assert!(tray_lists(&mut rt, copy::LANE_EMPTY) || tray_has(&mut rt, "tray-empty"));

    // Move an entry in through the row's Move menu (under All).
    click(&mut rt, "lane-all");
    let draft = entry_id(&rt, "Draft reply");
    click(&mut rt, &format!("move-{draft}"));
    click(&mut rt, "move-to-Trip");
    assert_eq!(notice(&mut rt).as_deref(), Some("Moved to Trip"));
    run_until(&mut rt, "the move", |s| {
        s.board
            .tray
            .iter()
            .any(|e| e.label == "Draft reply" && e.lane.as_deref() == Some("Trip"))
    });

    // ⋯ → Rename.
    click(&mut rt, "lane-Trip");
    click(&mut rt, "lane-dots");
    click(&mut rt, "menu-rename");
    in_tray(&mut rt, |w| {
        w.key(KeyEvent {
            key: Key::Command('a'),
            mods: Mods {
                cmd: true,
                ..Mods::default()
            },
        })
    });
    type_in_tray(&mut rt, "Lisbon");
    press_key(&mut rt, Key::Enter);
    run_until(&mut rt, "the rename", |s| s.board.lanes == ["Lisbon"]);
    assert_eq!(rt.state.tray_ui.lane, Lane::Named("Lisbon".into()));
    assert!(rt
        .state
        .board
        .tray
        .iter()
        .any(|e| e.label == "Draft reply" && e.lane.as_deref() == Some("Lisbon")));

    // ⋯ → Delete: the entry falls back to Unsorted; Undo restores lane and membership.
    click(&mut rt, "lane-dots");
    click(&mut rt, "menu-delete");
    assert_eq!(notice(&mut rt).as_deref(), Some(copy::LANE_DELETED));
    run_until(&mut rt, "the delete", |s| s.board.lanes.is_empty());
    assert_eq!(rt.state.tray_ui.lane, Lane::All);
    assert!(rt.state.board.tray.iter().all(|e| e.lane.is_none()));
    click(&mut rt, "tray-notice-undo");
    assert_eq!(notice(&mut rt).as_deref(), Some(copy::RESTORED));
    run_until(&mut rt, "the lane back", |s| s.board.lanes == ["Lisbon"]);
    assert!(rt
        .state
        .board
        .tray
        .iter()
        .any(|e| e.label == "Draft reply" && e.lane.as_deref() == Some("Lisbon")));

    // Remove an entry, then Undo.
    click(&mut rt, "lane-all");
    let invoice = entry_id(&rt, "Invoice link");
    click(&mut rt, &format!("remove-{invoice}"));
    assert_eq!(notice(&mut rt).as_deref(), Some(copy::REMOVED));
    run_until(&mut rt, "the removal", |s| {
        !s.board.tray.iter().any(|e| e.label == "Invoice link")
    });
    click(&mut rt, "tray-notice-undo");
    run_until(&mut rt, "the entry back", |s| {
        s.board.tray.iter().any(|e| e.label == "Invoice link")
    });
    assert!(tray_has(&mut rt, &format!("entry-{invoice}")));
}

#[test]
fn committing_a_lane_saves_every_entry_in_one_transaction() {
    let fakes = Fakes::new(true);
    let mut rt = open_tray(&fakes);
    let items_before = rt.state.board.items.len();
    let staged: Vec<String> = rt
        .state
        .board
        .tray
        .iter()
        .filter(|e| e.kind != EntryKind::Item)
        .map(|e| e.label.clone())
        .collect();
    assert_eq!(staged.len(), 2, "the demo stages two text entries");

    click(&mut rt, "tray-save");
    // The Tray hides at once and the board shows the sheet.
    assert!(!rt.state.tray_open);
    assert!(rt.state.tray_ui.commit.is_some());
    run(&mut rt, 30);
    assert!(rt.find("commit-sheet").is_some());
    assert!(!rt.state.commit_can_submit(), "a Category is needed");

    click_main(&mut rt, "commit-category");
    type_in_main(&mut rt, "Inbox");
    assert!(rt.state.commit_can_submit());
    click_main(&mut rt, "commit-save");
    run_until(&mut rt, "the commit", |s| {
        s.board.items.len() == items_before + 2
    });

    // Every entry became an Item and left the Shelf, together.
    for label in &staged {
        let item = rt
            .state
            .board
            .items
            .iter()
            .find(|i| &i.label == label)
            .unwrap_or_else(|| panic!("item {label}"));
        assert_eq!(item.category, "Inbox");
        assert_eq!(item.kind, Kind::Text);
        assert!(!rt.state.board.tray.iter().any(|e| &e.label == label));
    }
    let core = rt.state.core.clone().unwrap();
    let link = rt
        .state
        .board
        .items
        .iter()
        .find(|i| i.label == "Invoice link")
        .unwrap()
        .id
        .clone();
    assert_eq!(
        rt.state.board.appearance[&link].content_type.as_deref(),
        Some("link")
    );
    assert!(core
        .get_text_value(&link, &*fakes.auth)
        .unwrap()
        .starts_with("https://billing"));
    // Its toast is the app's one stack (M5's `Toasts`), not the status line.
    assert_eq!(rt.state.toasts.messages(), ["2 items added to your board"]);
    assert!(rt.find("toasts").is_some());
    // The sheet shows "Added to board", then closes after 520 ms.
    run_until(&mut rt, "the sheet to close", |s| {
        s.tray_ui.commit.is_none()
    });

    // Reopened after that native hide, the Tray plays its entrance again (Surprise 1 fixed).
    rt.update(on_tray_hotkey);
    assert_eq!(rt.state.tray_ui.stage, quickboard_app::tray::Stage::Due);
    run(&mut rt, 1);
    assert_ne!(rt.state.tray_ui.stage, quickboard_app::tray::Stage::Open);
    run(&mut rt, 3);
    assert_eq!(rt.state.tray_ui.stage, quickboard_app::tray::Stage::Open);
}

#[test]
fn the_clipboard_records_other_apps_copies_but_not_its_own() {
    let fakes = Fakes::new(true);
    let mut rt = open_tray(&fakes);
    click(&mut rt, "tab-clipboard");
    assert_eq!(rt.state.tray_ui.view, View::Clipboard);
    // History is off in the demo: Resume it from the footer.
    assert!(!rt.state.board.settings.clipboard_history);
    click(&mut rt, "history-toggle");
    run_until(&mut rt, "history on", |s| {
        s.board.settings.clipboard_history
    });
    // The watcher's first poll only notes what's there; give it one.
    std::thread::sleep(Duration::from_millis(700));
    let before = rt.state.board.clips.len();

    fakes
        .pasteboard
        .copy_from_other_app("Meeting moved to Thursday 3pm");
    run_until(&mut rt, "the capture", |s| {
        s.board
            .clips
            .iter()
            .any(|c| c.label == "Meeting moved to Thursday 3pm")
    });
    assert_eq!(rt.state.board.clips.len(), before + 1);
    let new = rt.state.board.clips[0].id.clone();
    assert!(
        tray_has(&mut rt, &format!("clip-{new}")),
        "it arrives at the top"
    );

    // Pasting a clip writes the pasteboard; the watcher must not record that write.
    let ssh = rt
        .state
        .board
        .clips
        .iter()
        .find(|c| c.label.starts_with("ssh deploy"))
        .unwrap()
        .id
        .clone();
    click(&mut rt, &format!("paste-{ssh}"));
    run_until(&mut rt, "the paste", |s| s.last_paste.is_some());
    assert_eq!(
        fakes.pasteboard.last_text().as_deref(),
        Some("ssh deploy@staging.example.com")
    );
    assert_eq!(
        rt.state.tray_ui.flash.as_ref().map(|f| f.id.as_str()),
        Some(ssh.as_str())
    );
    assert!(rt.state.tray_open, "a text paste leaves the Tray open");
    std::thread::sleep(Duration::from_millis(1400));
    run(&mut rt, 10);
    assert_eq!(rt.state.board.clips.len(), before + 1, "no self-capture");

    // Clear ▾ → Last hour removes the recent clips; Undo brings them back.
    let all = rt.state.board.clips.len();
    click(&mut rt, "clear-clips");
    click(&mut rt, "clear-1h");
    run_until(&mut rt, "the clear", |s| {
        s.board.clips.len() < all && s.tray_ui.notice.is_some()
    });
    let cleared = all - rt.state.board.clips.len();
    assert!(cleared >= 1);
    let expect = format!(
        "{cleared} clip{} cleared",
        if cleared == 1 { "" } else { "s" }
    );
    assert_eq!(notice(&mut rt).as_deref(), Some(expect.as_str()));
    click(&mut rt, "tray-notice-undo");
    run_until(&mut rt, "the clips back", |s| s.board.clips.len() == all);
}

#[test]
fn a_clip_stages_and_a_board_item_pastes_through_the_paster() {
    let fakes = Fakes::new(true);
    let mut rt = open_tray(&fakes);

    // Stage a clip from the Clipboard view.
    click(&mut rt, "tab-clipboard");
    let clip = rt
        .state
        .board
        .clips
        .iter()
        .find(|c| c.label == "#7a68c0")
        .unwrap()
        .id
        .clone();
    let shelf = rt.state.board.tray.len();
    click(&mut rt, &format!("stage-{clip}"));
    run_until(&mut rt, "the staged clip", |s| {
        s.board.tray.len() == shelf + 1 && s.tray_ui.notice.is_some()
    });
    assert_eq!(notice(&mut rt).as_deref(), Some(copy::STAGED));
    assert!(rt
        .state
        .board
        .tray
        .iter()
        .any(|e| e.value.as_deref() == Some("#7a68c0") && !e.transient));

    // Paste a Board item: core writes it, then ⌘V goes to the app the Tray opened over.
    click(&mut rt, "tab-board");
    rt.update(|s, _| s.tray_set_board_env("Work".into()));
    run(&mut rt, 30);
    let deploy = rt
        .state
        .board
        .items
        .iter()
        .find(|i| i.label == "Deploy command")
        .unwrap()
        .id
        .clone();
    let keystrokes = fakes.host.keystrokes.load(Ordering::SeqCst);
    click(&mut rt, &format!("item-{deploy}"));
    run_until(&mut rt, "the paste", |s| {
        matches!(
            s.last_paste,
            Some(quickboard_app::paste::PasteOutcome::Pasted { .. })
        )
    });
    assert_eq!(
        fakes.pasteboard.last_text().as_deref(),
        Some("./scripts/release.sh --publish")
    );
    assert_eq!(fakes.host.keystrokes.load(Ordering::SeqCst), keystrokes + 1);
    assert!(rt.state.tray_open);
    // The row flashes green, then the flash clears after 950 ms.
    assert!(tray_has(&mut rt, "row-end"));
    run_until(&mut rt, "the flash to clear", |s| s.tray_ui.flash.is_none());

    // A file Item doesn't paste as text: a click does nothing.
    let forest = rt
        .state
        .board
        .items
        .iter()
        .find(|i| i.label == "Lisbon itinerary")
        .unwrap()
        .id
        .clone();
    rt.update(|s, _| s.tray_set_board_env("Personal".into()));
    run(&mut rt, 20);
    let writes = fakes.pasteboard.writes.lock().unwrap().len();
    click(&mut rt, &format!("item-{forest}"));
    run(&mut rt, 20);
    assert_eq!(fakes.pasteboard.writes.lock().unwrap().len(), writes);
}

#[test]
fn escape_closes_a_menu_first_then_the_tray_and_the_toggle_hides_it() {
    let fakes = Fakes::new(true);
    let mut rt = open_tray(&fakes);
    click(&mut rt, "tab-board");
    click(&mut rt, "env-picker");
    assert!(rt.state.tray_ui.menu.is_some());
    assert!(tray_has(&mut rt, "env-menu"));
    press_key(&mut rt, Key::Escape);
    assert!(rt.state.tray_ui.menu.is_none());
    assert!(rt.state.tray_open, "Escape closed only the menu");

    press_key(&mut rt, Key::Escape);
    assert!(matches!(
        rt.state.tray_ui.stage,
        quickboard_app::tray::Stage::Closing { .. }
    ));
    run_until(&mut rt, "the Tray to hide", |s| !s.tray_open);
    assert!(shown(&rt).is_empty());

    // The hotkey shows it again with its entrance, and hides it after the exit.
    rt.update(on_tray_hotkey);
    run(&mut rt, 20);
    assert!(rt.state.tray_open);
    assert_eq!(rt.state.tray_ui.stage, quickboard_app::tray::Stage::Open);
    rt.update(on_tray_hotkey);
    assert!(rt.state.tray_open, "the exit plays first");
    run_until(&mut rt, "the Tray to hide", |s| !s.tray_open);

    // The close button does the same.
    rt.update(on_tray_hotkey);
    run(&mut rt, 20);
    click(&mut rt, "tray-close");
    run_until(&mut rt, "the Tray to hide", |s| !s.tray_open);
}

#[test]
fn select_all_save_and_clear_follow_the_shelf() {
    let fakes = Fakes::new(true);
    let mut rt = open_tray(&fakes);
    let n = rt.state.board.tray.len();
    // Select one row: Save names the count.
    let draft = entry_id(&rt, "Draft reply");
    click(&mut rt, &format!("check-{draft}"));
    assert!(rt.state.tray_ui.selected.contains(&draft));
    assert!(tray_lists(&mut rt, "Draft reply"));
    in_tray(&mut rt, |w| {
        assert!(w
            .elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("tray-save")
                && e.label.as_deref() == Some("Save 1 to board")));
    });
    // Select all, then deselect all.
    click(&mut rt, "select-all");
    assert_eq!(rt.state.tray_ui.selected.len(), n);
    click(&mut rt, "select-all");
    assert!(rt.state.tray_ui.selected.is_empty());
    // Clear empties the Shelf with Undo.
    click(&mut rt, "tray-clear");
    let expect = format!("{n} items cleared");
    assert_eq!(notice(&mut rt).as_deref(), Some(expect.as_str()));
    run_until(&mut rt, "the clear", |s| s.board.tray.is_empty());
    assert!(tray_has(&mut rt, "tray-empty"));
    click(&mut rt, "tray-notice-undo");
    run_until(&mut rt, "the entries back", |s| s.board.tray.len() == n);
}

/// A tap that removes or restores rows changes the Shelf in its own commit, before core
/// answers: in the app, only a commit an input in this window caused animates, so the rows
/// leave and come back on their springs rather than with the later refresh.
#[test]
fn a_removed_row_leaves_with_the_tap_and_undo_brings_it_back_at_once() {
    let fakes = Fakes::new(true);
    let mut rt = open_tray(&fakes);
    let draft = entry_id(&rt, "Draft reply");
    let tap = |rt: &mut Runtime<AppState>, key: &str| {
        in_tray(rt, |w| {
            w.frame(DT);
            let (x, y) = w.find(key).unwrap_or_else(|| panic!("{key} in the Tray"));
            w.pointer_down(x, y);
            w.pointer_up(x, y);
            // The press's own frame; core's thread hasn't been waited for.
            w.frame(DT);
        });
    };
    tap(&mut rt, &format!("remove-{draft}"));
    assert!(
        !rt.state.board.tray.iter().any(|e| e.id == draft),
        "gone with the tap"
    );
    assert_eq!(notice(&mut rt).as_deref(), Some(copy::REMOVED));
    // Core agrees once its refresh lands.
    run_until(&mut rt, "the removal", |s| {
        s.core.as_ref().is_some_and(|c| {
            c.tray_entries()
                .is_ok_and(|l| !l.iter().any(|e| e.id == draft))
        })
    });
    tap(&mut rt, "tray-notice-undo");
    assert!(
        rt.state.board.tray.iter().any(|e| e.id == draft),
        "back with the tap"
    );
    run_until(&mut rt, "the restore", |s| {
        s.core.as_ref().is_some_and(|c| {
            c.tray_entries()
                .is_ok_and(|l| l.iter().any(|e| e.id == draft))
        })
    });
    run(&mut rt, 20);
    assert!(tray_lists(&mut rt, "Draft reply"));
}

#[test]
fn the_category_suggestions_draw_over_the_staged_rows() {
    // On the Mac the list hung below the fields card *under* the staged-rows card, only its top
    // edge and last option showing. It must draw above everything in the sheet.
    let fakes = Fakes::new(true);
    let mut rt = open_tray(&fakes);
    click(&mut rt, "tray-save");
    run(&mut rt, 30);
    click_main(&mut rt, "commit-category");
    run(&mut rt, 30);
    let list = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("commit-category-suggestions"))
        .expect("the Category field suggests the board's Categories");
    let rows = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("commit-rows"))
        .expect("the staged rows")
        .rect;
    let l = list.rect;
    assert!(
        l[1] + l[3] > rows[1],
        "the list reaches over the rows card (else this test proves nothing): {l:?} {rows:?}"
    );
    let over = rt.drawn_above("commit-category-suggestions");
    let covering: Vec<_> = over
        .iter()
        .filter(|o| {
            let [x, y, w, h] = o.rect;
            (x + w).min(l[0] + l[2]) > x.max(l[0]) && (y + h).min(l[1] + l[3]) > y.max(l[1])
        })
        .collect();
    assert!(
        covering.is_empty(),
        "drawn over the suggestions: {covering:?}"
    );
}
