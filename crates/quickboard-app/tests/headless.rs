//! Seam B (spec #7): the real app in Rune's headless runtime, on a real core, with fake
//! platform pieces. Tests act like a user or the OS (hotkeys, menu picks, keys, clicks) and
//! check the windows' element and accessibility trees.

mod support;

use quickboard_app::app::{on_summon_hotkey, on_tray_hotkey};
use quickboard_app::demo;
use quickboard_app::keys::MemoryKeys;
use quickboard_app::launch::DataSource;
use quickboard_app::menu_bar::{self, OPEN, SETTINGS, SHOW_TRAY, SUMMON as MENU_SUMMON};
use quickboard_app::state::{Boot, Page, SUMMON, TRAY};
use quickboard_app::tray::View;
use quickboard_app::views::item_label;
use quickboard_core::{Core, Paths};
use rune::{Key, KeyEvent, Mods, TrayEvent};
use support::*;

#[test]
fn every_window_renders_the_demo_items() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    settle(&mut rt);
    let items = rt.state.board.items.clone();
    assert_eq!(items.len(), demo::ITEMS.len());
    assert!(
        items.iter().any(|i| i.confidential),
        "the demo has a Confidential item"
    );
    assert!(
        items.iter().filter(|i| i.pinned).count() >= 2,
        "the demo has pinned items"
    );
    assert_eq!(rt.state.board.environments.len(), 2);
    assert_eq!(rt.state.board.clips.len(), demo::CLIPS.len());
    assert_eq!(rt.state.board.tray.len(), demo::TRAY_TEXT.len() + 1);

    // The board.
    for item in &items {
        assert!(
            rt.find(&format!("item-{}", item.id)).is_some(),
            "board row for {}",
            item.label
        );
        assert!(
            has_list_item(&rt, &item_label(item)),
            "board a11y item {}",
            item.label
        );
    }

    // Summon and the Tray, opened by their hotkeys.
    rt.update(on_tray_hotkey);
    rt.update(on_summon_hotkey);
    settle(&mut rt);
    let mut open = shown(&rt);
    open.sort();
    assert_eq!(open, [SUMMON, TRAY]);
    // Summon lists the eight most recent.
    let recent = quickboard_core::search::most_recent(&items);
    let (key, shown) = (SUMMON, &recent[..8]);
    {
        rt.with_window(key, |w| {
            w.frame(1.0 / 60.0);
            for item in shown {
                assert!(
                    w.find(&format!("item-{}", item.id)).is_some(),
                    "{key} row {}",
                    item.label
                );
                assert!(
                    has_list_item(w, &item_label(item)),
                    "{key} a11y item {}",
                    item.label
                );
            }
        })
        .expect("window is open");
    }
    // The Tray: its Shelf by default, then the Clipboard and Board views.
    let (entries, clips) = (rt.state.board.tray.clone(), rt.state.board.clips.clone());
    rt.with_window(TRAY, |w| {
        w.frame(1.0 / 60.0);
        for e in &entries {
            assert!(
                w.find(&format!("entry-{}", e.id)).is_some(),
                "shelf entry {}",
                e.label
            );
        }
        // The Clipboard view.
        w.update(|s, _| s.tray_show_view(View::Clipboard));
        for _ in 0..40 {
            w.frame(1.0 / 60.0);
        }
        for c in &clips {
            assert!(
                w.find(&format!("clip-{}", c.id)).is_some(),
                "clip {}",
                c.label
            );
            assert!(has_list_item(w, &c.label), "a11y clip {}", c.label);
        }
        // The Board view, one Environment at a time.
        for env in ["Work", "Personal"] {
            w.update(move |s, _| {
                s.tray_show_view(View::Board);
                s.tray_set_board_env(env.to_owned());
            });
            for _ in 0..40 {
                w.frame(1.0 / 60.0);
            }
            for item in items.iter().filter(|i| i.environment == env) {
                assert!(
                    w.find(&format!("item-{}", item.id)).is_some(),
                    "tray board row {}",
                    item.label
                );
                assert!(
                    has_list_item(w, &item.label),
                    "tray a11y item {}",
                    item.label
                );
            }
        }
    });
}

#[test]
fn hotkeys_menu_and_escape_toggle_the_panels() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    assert!(shown(&rt).is_empty(), "both panels start hidden");

    rt.update(on_summon_hotkey);
    settle(&mut rt);
    assert!(rt.state.summon_open);
    assert_eq!(shown(&rt), [SUMMON]);
    rt.update(on_summon_hotkey);
    settle(&mut rt);
    assert!(!rt.state.summon_open);
    assert!(shown(&rt).is_empty());

    rt.update(on_tray_hotkey);
    settle(&mut rt);
    assert!(rt.state.tray_open);
    assert_eq!(shown(&rt), [TRAY]);
    // The hotkey closes the Tray after its 180 ms exit (TRY-08).
    rt.update(on_tray_hotkey);
    wait_for(&mut rt, "the Tray to hide", |s| !s.tray_open);
    assert!(shown(&rt).is_empty());

    // The menu-bar icon's menu, through the same path its callback uses.
    let handle = rt.state.handle.clone();
    menu_bar::on_event(&handle, TrayEvent::Menu(SHOW_TRAY.into()));
    settle(&mut rt);
    assert_eq!(shown(&rt), [TRAY]);
    menu_bar::on_event(&handle, TrayEvent::Menu(MENU_SUMMON.into()));
    settle(&mut rt);
    assert!(rt.state.summon_open);
    assert!(shown(&rt).contains(&SUMMON.to_owned()));

    // Escape hides each panel.
    rt.with_window(SUMMON, |w| {
        w.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
        w.frame(1.0 / 60.0);
    });
    settle(&mut rt);
    assert!(!rt.state.summon_open);
    rt.with_window(TRAY, |w| {
        w.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
        w.frame(1.0 / 60.0);
    });
    wait_for(&mut rt, "the Tray to hide", |s| !s.tray_open);
    assert!(shown(&rt).is_empty());

    // Settings (placeholder) and Open Quickboard switch the board's page.
    menu_bar::on_event(&handle, TrayEvent::Menu(SETTINGS.into()));
    settle(&mut rt);
    assert_eq!(rt.state.page, Page::Settings);
    assert!(rt.find("settings-placeholder").is_some());
    menu_bar::on_event(&handle, TrayEvent::Menu(OPEN.into()));
    settle(&mut rt);
    assert_eq!(rt.state.page, Page::Board);
    assert!(rt.find("items").is_some());
}

#[test]
fn a_core_change_reaches_all_three_windows() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    rt.update(on_tray_hotkey);
    rt.update(on_summon_hotkey);
    settle(&mut rt);
    let before = rt.state.events_applied;

    // Another part of the app (or a later window) writes through core, off the UI thread.
    let core = rt.state.core.clone().expect("core is open");
    let id = std::thread::spawn(move || {
        core.add_text_item(
            "Fresh idea",
            "Notes",
            "Personal",
            false,
            "Write the M3 brief",
        )
        .unwrap()
    })
    .join()
    .unwrap();
    wait_for(&mut rt, "the change to land", |s| {
        s.board.items.iter().any(|i| i.id == id)
    });
    assert!(rt.state.events_applied > before);
    settle(&mut rt);

    let key = format!("item-{id}");
    assert!(rt.find(&key).is_some(), "board shows the new item");
    assert!(has_list_item(&rt, "Fresh idea"));
    // The Tray lists it in its Board view, in its Environment.
    rt.update(|s, _| {
        s.tray_show_view(View::Board);
        s.tray_set_board_env("Personal".into());
    });
    settle(&mut rt);
    for window in [SUMMON, TRAY] {
        rt.with_window(window, |w| {
            for _ in 0..30 {
                w.frame(1.0 / 60.0);
            }
            w.frame(1.0 / 60.0);
            assert!(w.find(&key).is_some(), "{window} shows the new item");
            assert!(
                has_list_item(w, "Fresh idea"),
                "{window} a11y has the new item"
            );
        })
        .expect("window is open");
    }
}

#[test]
fn a_missing_key_with_existing_data_shows_the_recovery_screen() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    {
        let core = Core::open(Paths::new(&data_dir), &MemoryKeys::default()).unwrap();
        core.add_text_item("Kept", "Notes", "Personal", false, "safe")
            .unwrap();
    }
    let fakes = Fakes::new(true);
    // A fresh, empty key store: the key is "lost" but the folder has data.
    let data = DataSource::Folder {
        data_dir,
        keys: std::sync::Arc::new(MemoryKeys::default()),
    };
    let mut rt = runtime(data, &fakes);
    wait_for(&mut rt, "core to refuse", |s| {
        matches!(s.boot, Boot::Recovery(_))
    });
    settle(&mut rt);
    assert!(rt.find("recovery").is_some());
    assert!(rt.find("items").is_none());
    rt.update(on_summon_hotkey);
    settle(&mut rt);
    rt.with_window(SUMMON, |w| {
        w.frame(1.0 / 60.0);
        assert!(
            w.find("recovery").is_some(),
            "Summon shows the recovery state too"
        );
    })
    .expect("Summon is open");
    assert!(rt.state.core.is_none());
}
