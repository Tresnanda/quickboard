//! The first Mac QA's polish pass, headless: notices that never cover the board's controls,
//! hotkey copy that follows the build's identity, the sidebar's accessibility presses, the board
//! opening at its top, and demo folders that don't outlive the app. Runs on the realistic
//! dataset ([`quickboard_app::real_demo`]) where size matters.

mod support;

use std::sync::Arc;

use quickboard_app::app;
use quickboard_app::identity::{DOGFOOD, PRODUCTION};
use quickboard_app::keys::MemoryKeys;
use quickboard_app::launch::{DataSource, Launch};
use quickboard_app::state::{AppState, Boot};
use quickboard_core::{Core, Paths};
use rune::{Env, Runtime};
use support::*;

/// The app on a folder seeded with the realistic dataset, booted.
fn real(fakes: &Fakes) -> (tempfile::TempDir, Runtime<AppState>) {
    let dir = tempfile::Builder::new()
        .prefix("qb-polish-")
        .tempdir()
        .unwrap();
    let keys = Arc::new(MemoryKeys::default());
    {
        let core = Core::open(Paths::new(dir.path()), keys.as_ref()).unwrap();
        quickboard_app::real_demo::seed(&core).unwrap();
    }
    let rt = on_folder(dir.path(), &keys, fakes);
    (dir, rt)
}

/// The realistic dataset in a main window of `size`, as the identity `identity`, with every
/// notice showing: Accessibility off, an update ready, the Tray's 34 entries waiting, the
/// recovery key unsaved.
fn real_with_notices(
    fakes: &Fakes,
    size: (f32, f32),
    identity: quickboard_app::identity::Identity,
) -> (tempfile::TempDir, Runtime<AppState>) {
    let dir = tempfile::Builder::new()
        .prefix("qb-polish-")
        .tempdir()
        .unwrap();
    let keys = Arc::new(MemoryKeys::default());
    {
        let core = Core::open(Paths::new(dir.path()), keys.as_ref()).unwrap();
        quickboard_app::real_demo::seed(&core).unwrap();
    }
    let data = DataSource::Folder {
        data_dir: dir.path().to_owned(),
        keys: keys.clone(),
    };
    let mut launch = Launch::new(identity, data, fakes.platform());
    launch.menu_bar = false;
    launch.demo_flags.ax_granted = Some(false);
    launch.demo_flags.update = Some("1.0.1".into());
    let mut rt = app::build(launch).headless_runtime(size, Env::new(false, 1.0));
    wait_for(&mut rt, "core to open", |s| s.boot == Boot::Ready);
    run_for(&mut rt, 1.5);
    (dir, rt)
}

fn rect(rt: &Runtime<AppState>, key: &str) -> [f32; 4] {
    live(rt, key).unwrap_or_else(|| panic!("{key} shows")).rect
}

fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// The board's scroll offset, in points.
fn board_scroll(rt: &Runtime<AppState>) -> f64 {
    rt.scroll_offset_f64("items").map_or(0.0, |o| o.1)
}

#[test]
fn the_board_opens_at_its_top_and_every_new_view_starts_there() {
    let fakes = Fakes::new(true);
    let (_dir, mut rt) = real(&fakes);
    run_for(&mut rt, 1.0);
    assert_eq!(board_scroll(&rt), 0.0, "the board opens at its top");
    // Scroll Home well down, as a person reading the list would.
    rt.update(|_: &mut AppState, tx: &mut rune::Tx| tx.scroll_to_y("items", 400.0));
    run_for(&mut rt, 1.0);
    assert!(board_scroll(&rt) > 100.0, "scrolled: {}", board_scroll(&rt));
    // Another Environment is a new view: it starts at its top, not where Home was.
    let env = quickboard_app::real_demo::ENVIRONMENTS[0];
    rt.update(move |s: &mut AppState, _| {
        let id = s
            .board
            .environments
            .iter()
            .find(|e| e.name == env)
            .map(|e| e.id.clone());
        s.go_env(id);
    });
    run_for(&mut rt, 1.0);
    assert_eq!(board_scroll(&rt), 0.0, "a new view starts at its top");
}

/// A press as an assistive client finds the control: by its role and name.
fn press_named(rt: &mut Runtime<AppState>, role: &str, name: &str) -> Result<bool, String> {
    let took = rt
        .accessibility_action_by_role(role, name, rune::a11y::Action::Click, None)
        .map_err(|e| format!("{e:?}"))?;
    run_for(rt, 0.5);
    Ok(took)
}

/// The a11y node with author id `key`.
fn ax_node(rt: &Runtime<AppState>, key: &str) -> Option<rune::a11y::Node> {
    rt.accessibility_tree()
        .nodes
        .into_iter()
        .find(|(_, n)| n.author_id() == Some(key))
        .map(|(_, n)| n)
}

#[test]
fn every_sidebar_item_and_board_control_takes_an_accessibility_press() {
    let fakes = Fakes::new(true);
    let (_dir, mut rt) = real(&fakes);
    // As on the Mac QA: Accessibility off, so the banner shows too.
    rt.update(|s: &mut AppState, _| s.ui.ax_granted = false);
    run_for(&mut rt, 0.5);
    let page = |rt: &Runtime<AppState>| (rt.state.page, rt.state.ui.favorites);

    assert_eq!(press_named(&mut rt, "link", "Settings"), Ok(true));
    assert_eq!(
        rt.state.page,
        quickboard_app::state::Page::Settings,
        "Settings opens"
    );
    // The current page is `aria-current`, never a checked link.
    let settings = ax_node(&rt, "nav-settings").unwrap();
    assert_eq!(settings.aria_current(), Some(rune::a11y::AriaCurrent::Page));
    assert_eq!(settings.toggled(), None);
    assert_eq!(ax_node(&rt, "nav-home").unwrap().aria_current(), None);

    assert_eq!(press_named(&mut rt, "link", "Favorites"), Ok(true));
    assert_eq!(page(&rt), (quickboard_app::state::Page::Board, true));
    assert_eq!(press_named(&mut rt, "link", "Home"), Ok(true));
    assert_eq!(page(&rt), (quickboard_app::state::Page::Board, false));
    assert_eq!(
        ax_node(&rt, "nav-home").unwrap().aria_current(),
        Some(rune::a11y::AriaCurrent::Page)
    );

    // Every Environment in the list.
    for (i, env) in quickboard_app::real_demo::ENVIRONMENTS.iter().enumerate() {
        assert_eq!(press_named(&mut rt, "link", env), Ok(true), "{env}");
        let want = rt
            .state
            .board
            .environments
            .iter()
            .find(|e| e.name == *env)
            .map(|e| e.id.clone());
        assert_eq!(rt.state.ui.env, want, "environment {i} scopes the board");
    }
    assert_eq!(press_named(&mut rt, "link", "All environments"), Ok(true));
    assert_eq!(rt.state.ui.env, None);

    // The Environments disclosure is expanded/collapsed, not checked.
    assert_eq!(
        ax_node(&rt, "env-toggle").unwrap().is_expanded(),
        Some(true)
    );
    assert_eq!(press_named(&mut rt, "button", "Environments"), Ok(true));
    assert!(!rt.state.ui.env_list_open);
    assert_eq!(
        ax_node(&rt, "env-toggle").unwrap().is_expanded(),
        Some(false)
    );
    assert_eq!(press_named(&mut rt, "button", "Environments"), Ok(true));
    assert!(rt.state.ui.env_list_open);

    // Buttons that open a surface; Escape closes each.
    for (name, open) in [
        (
            "New item",
            (|s: &AppState| s.ui.sheet.is_some()) as fn(&AppState) -> bool,
        ),
        ("Quick find", |s| s.ui.palette.is_some()),
        ("New environment", |s| s.ui.env_modal.is_some()),
        ("Type filter: All types", |s| s.ui.type_menu),
    ] {
        assert_eq!(press_named(&mut rt, "button", name), Ok(true), "{name}");
        assert!(open(&rt.state), "{name} opens");
        press(&mut rt, rune::Key::Escape);
        run_for(&mut rt, 0.5);
        assert!(!open(&rt.state), "{name} closes on Escape");
    }
    let profile = format!("{}, edit profile", rt.state.board.profile.name);
    assert_eq!(press_named(&mut rt, "button", &profile), Ok(true));
    assert!(rt.state.ui.profile.is_some(), "the profile editor opens");
    press(&mut rt, rune::Key::Escape);
    run_for(&mut rt, 0.5);
    assert_eq!(press_named(&mut rt, "button", "Show tray"), Ok(true));
    assert!(rt.state.tray_open, "the Tray shows");
}

#[test]
fn quitting_deletes_the_demo_folder() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    let dir = rt
        .state
        .demo_dir
        .as_ref()
        .expect("a demo run has a folder")
        .path()
        .to_owned();
    assert!(dir.exists());
    // The menu's Quit and an update's relaunch quit for real (⌘Q only hides).
    let quit = rt.request_quit(rune::QuitReason::Update);
    assert_eq!(quit, rune::QuitResponse::Quit);
    assert!(
        rt.state.demo_dir.is_none(),
        "the quit hook let go of the folder"
    );
    assert!(!dir.exists(), "the demo folder is gone after the quit");
}

#[test]
fn notices_never_cover_the_board_or_each_other() {
    let fakes = Fakes::new(true);
    for size in [app::BOARD_SIZE, app::BOARD_MIN] {
        let (_dir, rt) = real_with_notices(&fakes, size, DOGFOOD);
        let notices = ["ax-banner", "update-banner", "tray-nudge", "recovery-nudge"];
        let controls = [
            "board-subtitle",
            "search-box",
            "type-trigger",
            "tray-button",
            "items",
            "sidebar",
        ];
        let card = rect(&rt, "board-card");
        for (i, n) in notices.iter().enumerate() {
            let r = rect(&rt, n);
            // Inside the card, whole.
            assert!(
                r[0] >= card[0] && r[0] + r[2] <= card[0] + card[2] + 0.5,
                "{n} fits the card's width at {size:?}: {r:?} in {card:?}"
            );
            assert!(
                r[1] >= card[1] && r[1] + r[3] <= card[1] + card[3] + 0.5,
                "{n} at {size:?}"
            );
            for c in controls {
                assert!(!overlap(r, rect(&rt, c)), "{n} covers {c} at {size:?}");
            }
            for m in &notices[i + 1..] {
                assert!(!overlap(r, rect(&rt, m)), "{n} covers {m} at {size:?}");
            }
        }
        // The title's line too (its key carries a hash of the greeting).
        let title = rt
            .elements()
            .into_iter()
            .find(|e| {
                !e.exiting
                    && e.role == "heading"
                    && e.key
                        .as_deref()
                        .is_some_and(|k| k.starts_with("board-title-"))
            })
            .expect("the board's title");
        for n in notices {
            assert!(
                !overlap(rect(&rt, n), title.rect),
                "{n} covers the title at {size:?}"
            );
        }
        // Every control still takes a press where it's drawn.
        for c in ["search-box", "type-trigger", "tray-button"] {
            let r = rect(&rt, c);
            assert!(r[1] + r[3] <= size.1, "{c} is on screen at {size:?}");
        }
    }
}

#[test]
fn hotkey_copy_follows_the_builds_identity() {
    let fakes = Fakes::new(true);
    for (identity, summon, tray) in [
        (
            DOGFOOD,
            "\u{2303}\u{2325}Space",
            "\u{2303}\u{2325}\u{21e7}Space",
        ),
        (PRODUCTION, "\u{2325}Space", "\u{2325}\u{21e7}Space"),
    ] {
        let (_dir, mut rt) = real_with_notices(&fakes, app::BOARD_SIZE, identity);
        let banner = live(&rt, "ax-banner").unwrap();
        assert_eq!(
            banner.label.as_deref(),
            Some(format!("Turn on Accessibility so {summon} can paste at your cursor").as_str())
        );
        // The banner's words, however they wrap, name the same hotkey.
        assert!(shows_text(&rt, summon));
        let help = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tray-button"))
            .and_then(|e| e.help)
            .expect("the Tray button's tooltip");
        assert_eq!(help, format!("Show tray ({tray})"));
        // Settings' Launch at login hint.
        rt.update(|s: &mut AppState, _| s.go_settings());
        run_for(&mut rt, 0.6);
        assert!(shows_text(
            &rt,
            &format!("Run quietly in the background so {summon} works without opening the app.")
        ));
        // Dogfood never names the production hotkey on its own.
        if identity == DOGFOOD {
            assert!(!shows_text(&rt, "so \u{2325}Space"));
        }
    }
}

#[test]
fn the_commit_sheet_fits_the_window_with_every_staged_entry() {
    let fakes = Fakes::new(true);
    for size in [app::BOARD_SIZE, app::BOARD_MIN] {
        let (_dir, mut rt) = real_with_notices(&fakes, size, DOGFOOD);
        rt.update(|s: &mut AppState, tx: &mut rune::Tx| {
            s.open_commit(Vec::new(), String::new(), tx)
        });
        run_for(&mut rt, 1.5);
        assert!(rt.state.commit_pending().len() > 20, "a real-size Shelf");
        for key in [
            "commit-sheet",
            "commit-close",
            "commit-env",
            "commit-category",
            "commit-save",
        ] {
            let r = rect(&rt, key);
            assert!(
                r[1] >= 0.0 && r[1] + r[3] <= size.1 && r[0] >= 0.0 && r[0] + r[2] <= size.0,
                "{key} is inside the {size:?} window: {r:?}"
            );
        }
        // The rows scroll inside the sheet instead of pushing it off the window.
        let max = rt.scroll_max_f64("commit-rows").map_or(0.0, |m| m.1);
        assert!(max > 0.0, "the staged rows scroll at {size:?}");
        // The Category suggestions hang under their field, as wide as it.
        rt.update(|_: &mut AppState, tx: &mut rune::Tx| tx.focus("commit-category", false));
        run_for(&mut rt, 0.2);
        type_in(&mut rt, "e");
        run_for(&mut rt, 0.5);
        let field = rect(&rt, "commit-category");
        let list = rect(&rt, "commit-category-suggestions");
        assert!((list[0] - field[0]).abs() < 1.0, "{list:?} under {field:?}");
        assert!(
            (list[2] - field[2]).abs() < 1.0,
            "as wide: {list:?} vs {field:?}"
        );
        assert!(list[1] >= field[1] + field[3], "below the field");
        assert!(list[1] + list[3] <= size.1, "inside the window");
        press(&mut rt, rune::Key::Escape);
        press(&mut rt, rune::Key::Escape);
    }
}
