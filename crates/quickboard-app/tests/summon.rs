//! Seam B for the Summon panel (M3): the real app headless on the demo core with fake platform
//! pieces, driven like a person drives it (hotkey, typing, arrows, Enter, clicks, Escape) and
//! checked through the panel's element and accessibility trees.

mod support;

use std::sync::atomic::Ordering;

use quickboard_app::app::on_summon_hotkey;
use quickboard_app::demo;
use quickboard_app::state::{AppState, SUMMON};
use quickboard_app::summon::copy;
use quickboard_core::platform::Capture;
use rune::{Key, KeyEvent, Mods, Runtime};
use support::*;

const DT: f64 = 1.0 / 60.0;

/// The demo app with Summon open and settled.
fn open_summon(fakes: &Fakes) -> Runtime<AppState> {
    let mut rt = demo(fakes);
    rt.update(on_summon_hotkey);
    settle(&mut rt);
    wait_for(&mut rt, "thumbnails", |s| s.thumbs.settled());
    in_summon(&mut rt, |w| {
        for _ in 0..30 {
            w.frame(DT);
        }
    });
    rt
}

fn in_summon<R>(rt: &mut Runtime<AppState>, f: impl FnOnce(&mut Runtime<AppState>) -> R) -> R {
    rt.with_window(SUMMON, f).expect("Summon is open")
}

/// Real time passes in every window (the app's poll runs on the board's frames).
fn run_frames(rt: &mut Runtime<AppState>, n: usize) {
    for _ in 0..n {
        rt.frame(DT);
        in_summon(rt, |w| w.frame(DT));
    }
}

fn press(rt: &mut Runtime<AppState>, key: Key, mods: Mods) {
    in_summon(rt, |w| {
        w.key(KeyEvent { key, mods });
        for _ in 0..20 {
            w.frame(DT);
        }
    });
}

fn key(rt: &mut Runtime<AppState>, k: Key) {
    press(rt, k, Mods::default());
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
        key(rt, Key::Text(ch.to_string()));
    }
}

/// The labels of the rows listed, in order, from the panel's accessibility tree.
fn listed(rt: &mut Runtime<AppState>) -> Vec<String> {
    in_summon(rt, |w| {
        w.elements()
            .into_iter()
            .filter(|e| !e.exiting && e.role == "listitem")
            .filter_map(|e| e.label)
            .collect()
    })
}

/// Whether the panel's accessibility tree names a list item `label`.
fn a11y_lists(rt: &mut Runtime<AppState>, label: &str) -> bool {
    in_summon(rt, |w| has_list_item(w, label))
}

/// The element path of the row the selection card sits in.
fn selected_row(rt: &mut Runtime<AppState>) -> Option<String> {
    in_summon(rt, |w| {
        w.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("selection"))
            .and_then(|e| {
                e.path
                    .split('/')
                    .find(|p| p.starts_with("item-") || p.starts_with("clip-"))
                    .map(str::to_owned)
            })
    })
}

fn section_label(rt: &mut Runtime<AppState>) -> String {
    in_summon(rt, |w| {
        w.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("section-label"))
            .and_then(|e| e.label)
            .unwrap_or_default()
    })
}

fn item_id(rt: &Runtime<AppState>, label: &str) -> String {
    rt.state
        .board
        .items
        .iter()
        .find(|i| i.label == label)
        .unwrap_or_else(|| panic!("demo item {label}"))
        .id
        .clone()
}

fn click(rt: &mut Runtime<AppState>, key: &str) {
    in_summon(rt, |w| {
        w.frame(DT);
        let (x, y) = w.find(key).unwrap_or_else(|| panic!("{key} on screen"));
        w.pointer_down(x, y);
        w.pointer_up(x, y);
        for _ in 0..20 {
            w.frame(DT);
        }
    });
}

fn footer_message(rt: &mut Runtime<AppState>) -> Option<String> {
    in_summon(rt, |w| {
        w.elements()
            .into_iter()
            .find(|e| !e.exiting && e.role == "status")
            .and_then(|e| e.label)
    })
}

#[test]
fn opening_lists_recent_items_newest_first_with_the_first_selected() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    assert_eq!(section_label(&mut rt), "Recent");
    assert_eq!(
        listed(&mut rt)[..5],
        [
            "Lisbon itinerary",
            "Q3 signups chart",
            "Moodboard · sunset",
            "Forest trail",
            "Passport number · Confidential",
        ]
    );
    assert_eq!(listed(&mut rt).len(), 8, "eight rows at most");
    let lisbon = item_id(&rt, "Lisbon itinerary");
    assert_eq!(selected_row(&mut rt), Some(format!("item-{lisbon}")));
    assert!(a11y_lists(&mut rt, "Q3 signups chart"));
    // The image Items show their thumbnails.
    let q3 = item_id(&rt, "Q3 signups chart");
    assert!(rt.state.thumbs.get(&q3).is_some());
}

#[test]
fn typing_filters_in_core_and_names_the_count() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    type_text(&mut rt, "tr");
    assert_eq!(section_label(&mut rt), "4 results");
    assert_eq!(
        listed(&mut rt),
        [
            "Wi-Fi · Cabin · Pinned",
            "Flight check-in",
            "Forest trail",
            "Lisbon itinerary"
        ]
    );
    assert!(a11y_lists(&mut rt, "Flight check-in"));
    assert!(!a11y_lists(&mut rt, "Q3 signups chart"));

    type_text(&mut rt, "ip");
    assert_eq!(section_label(&mut rt), "New", "no match offers to save");
    assert!(listed(&mut rt).is_empty());
    in_summon(&mut rt, |w| {
        let save = w.find_by_role("button", "Save \u{201c}trip\u{201d} to board");
        assert!(save.is_ok(), "the save button names the query");
    });

    // A board result and a matching recent copy.
    key(&mut rt, Key::Backspace);
    key(&mut rt, Key::Backspace);
    key(&mut rt, Key::Backspace);
    key(&mut rt, Key::Backspace);
    type_text(&mut rt, "deploy");
    assert_eq!(section_label(&mut rt), "2 results");
    assert_eq!(
        listed(&mut rt),
        ["Deploy command", "ssh deploy@staging.example.com"]
    );
    assert!(in_summon(&mut rt, |w| w.find("recent-copies").is_some()));
}

#[test]
fn scope_chips_drill_into_an_environment_then_a_category_and_back() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    let work = rt
        .state
        .board
        .environments
        .iter()
        .find(|e| e.name == "Work")
        .unwrap()
        .id
        .clone();
    click(&mut rt, "scope-env-Work");
    assert_eq!(rt.state.summon.scope_env.as_deref(), Some(work.as_str()));
    assert!(in_summon(&mut rt, |w| w.find("scope-back").is_some()));
    for cat in ["Clients", "Design", "Engineering", "Rituals"] {
        assert!(
            in_summon(&mut rt, |w| w.find(&format!("scope-cat-{cat}")).is_some()),
            "chip {cat}"
        );
    }
    assert_eq!(
        listed(&mut rt)[..5],
        [
            "Q3 signups chart",
            "Moodboard · sunset",
            "Sprint board",
            "Client kickoff agenda",
            "SQL: weekly actives"
        ]
    );

    click(&mut rt, "scope-cat-Engineering");
    assert_eq!(rt.state.summon.scope_cat.as_deref(), Some("Engineering"));
    let rows = listed(&mut rt);
    assert_eq!(rows[..2], ["SQL: weekly actives", "Deploy command"]);
    // Two Items leave room: the text clips fill it, newest first.
    assert_eq!(rows[2], "Remember: invoices go out on the 1st.");
    assert!(in_summon(&mut rt, |w| w.find("recent-copies").is_some()));

    click(&mut rt, "scope-all");
    assert_eq!(rt.state.summon.scope_cat, None);
    click(&mut rt, "scope-back");
    assert_eq!(rt.state.summon.scope_env, None);
    assert!(in_summon(&mut rt, |w| w.find("scope-back").is_none()));
}

#[test]
fn arrows_and_jumps_move_the_selection_and_wrap() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    let forest = item_id(&rt, "Forest trail");
    key(&mut rt, Key::Down);
    key(&mut rt, Key::Down);
    key(&mut rt, Key::Down);
    assert_eq!(rt.state.summon.idx, 3);
    assert_eq!(selected_row(&mut rt), Some(format!("item-{forest}")));
    // Only the active row carries the hint.
    assert!(in_summon(&mut rt, |w| w
        .find(&format!("item-{forest}/hint"))
        .is_some()));

    key(&mut rt, Key::Up);
    assert_eq!(rt.state.summon.idx, 2);
    key(&mut rt, Key::Home);
    assert_eq!(rt.state.summon.idx, 0);
    key(&mut rt, Key::Up);
    assert_eq!(
        rt.state.summon.idx, 7,
        "↑ on the first row wraps to the last"
    );
    key(&mut rt, Key::Down);
    assert_eq!(
        rt.state.summon.idx, 0,
        "↓ on the last row wraps to the first"
    );
    key(&mut rt, Key::PageDown);
    assert_eq!(rt.state.summon.idx, 5);
    key(&mut rt, Key::PageDown);
    assert_eq!(rt.state.summon.idx, 7, "PgDn clamps");
    press(&mut rt, Key::Up, cmd());
    assert_eq!(rt.state.summon.idx, 0, "⌘↑ to the top");
    press(&mut rt, Key::Down, cmd());
    assert_eq!(rt.state.summon.idx, 7, "⌘↓ to the bottom");
    key(&mut rt, Key::End);
    key(&mut rt, Key::Home);
    assert_eq!(rt.state.summon.idx, 0);
    let ctrl = Mods {
        ctrl: true,
        cmd: !cfg!(target_os = "macos"),
        ..Mods::default()
    };
    press(&mut rt, Key::Command('n'), ctrl);
    assert_eq!(rt.state.summon.idx, 1, "⌃N moves down");
    press(&mut rt, Key::Command('p'), ctrl);
    assert_eq!(rt.state.summon.idx, 0, "⌃P moves up");
    // Typing goes back to the first row.
    key(&mut rt, Key::Down);
    type_text(&mut rt, "o");
    assert_eq!(rt.state.summon.idx, 0);
}

#[test]
fn enter_pastes_into_the_previous_app_and_the_item_leads_recents_next_time() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    type_text(&mut rt, "deploy");
    key(&mut rt, Key::Enter);
    wait_for(&mut rt, "the paste", |s| s.last_paste.is_some());

    assert!(!rt.state.summon_open, "Summon hid before pasting");
    assert_eq!(
        *fakes.pasteboard.writes.lock().unwrap(),
        [Capture::Text("./scripts/release.sh --publish".into())]
    );
    assert_eq!(fakes.host.keystrokes.load(Ordering::SeqCst), 1, "one ⌘V");
    assert_eq!(fakes.auth.asked.load(Ordering::SeqCst), 0);
    wait_for(&mut rt, "the use to land", |s| {
        s.board
            .items
            .iter()
            .any(|i| i.label == "Deploy command" && i.use_count == 1)
    });

    // Next open: it's the most recent.
    rt.update(on_summon_hotkey);
    settle(&mut rt);
    in_summon(&mut rt, |w| w.frame(DT));
    assert_eq!(section_label(&mut rt), "Recent");
    assert_eq!(listed(&mut rt)[0], "Deploy command");
    assert_eq!(rt.state.summon.query_text(), "", "a fresh session");
}

#[test]
fn a_denied_confidential_pick_copies_nothing_keeps_the_panel_and_says_why() {
    let fakes = Fakes::new(false);
    let mut rt = open_summon(&fakes);
    type_text(&mut rt, "passport");
    assert!(a11y_lists(&mut rt, "Passport number · Confidential"));
    key(&mut rt, Key::Enter);
    assert!(rt.state.pick_busy || rt.state.summon.flash.is_some());
    wait_for(&mut rt, "the pick to finish", |s| {
        !s.pick_busy && s.summon.flash.is_some()
    });
    in_summon(&mut rt, |w| {
        for _ in 0..40 {
            w.frame(DT);
        }
    });

    assert_eq!(fakes.auth.asked.load(Ordering::SeqCst), 1, "Touch ID asked");
    assert!(fakes.pasteboard.writes.lock().unwrap().is_empty());
    assert_eq!(fakes.host.keystrokes.load(Ordering::SeqCst), 0);
    assert!(rt.state.summon_open, "the panel stays open");
    assert_eq!(
        footer_message(&mut rt).as_deref(),
        Some(copy::UNLOCK_FAILED)
    );
    // The message goes after 1.5 s and the hints come back.
    run_frames(&mut rt, 120);
    assert_eq!(rt.state.summon.flash, None);
    assert!(in_summon(&mut rt, |w| w.find("footer-hints").is_some()));
}

#[test]
fn the_panel_stays_up_while_touch_id_is_up_even_if_it_loses_focus() {
    let fakes = Fakes::new(false);
    let mut rt = open_summon(&fakes);
    type_text(&mut rt, "passport");
    // Enter starts the pick; the system prompt takes focus before it answers.
    in_summon(&mut rt, |w| {
        w.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        w.frame(DT);
    });
    assert!(rt.state.pick_busy, "the pick is in flight");
    in_summon(&mut rt, |w| {
        w.window_focus(false);
        w.frame(DT);
    });
    assert!(
        rt.state.summon_open,
        "blur doesn't dismiss during the prompt"
    );
    wait_for(&mut rt, "the pick to finish", |s| !s.pick_busy);
    assert!(rt.state.summon_open);
}

#[test]
fn save_to_board_creates_an_item_in_core() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    type_text(&mut rt, "trip");
    click(&mut rt, "summon-save");
    wait_for(&mut rt, "the new item", |s| {
        s.board.items.iter().any(|i| i.label == "trip")
    });
    let core = rt.state.core.clone().unwrap();
    let saved = core
        .list_items()
        .unwrap()
        .into_iter()
        .find(|i| i.label == "trip")
        .unwrap();
    assert_eq!(saved.category, quickboard_core::UNCATEGORIZED);
    assert_eq!(saved.environment, "Personal");
    assert_eq!(
        core.get_text_value(&saved.id, &*fakes.platform().authorizer)
            .unwrap(),
        "trip"
    );
    wait_for(&mut rt, "the message", |s| s.summon.flash.is_some());
    assert_eq!(rt.state.summon.flash.as_ref().unwrap().text, copy::SAVED);
    assert_eq!(rt.state.summon.query_text(), "", "the query clears");

    // ⌘↵ saves a URL as a link.
    assert_eq!(
        in_summon(&mut rt, |w| w.presented_focus_key().map(str::to_owned)).as_deref(),
        Some("summon-query"),
        "a click keeps the caret in the search field"
    );
    type_text(&mut rt, "https://example.com/x");
    assert_eq!(rt.state.summon.query_text(), "https://example.com/x");
    press(&mut rt, Key::Enter, cmd());
    wait_for(&mut rt, "the link", |s| {
        s.board
            .items
            .iter()
            .any(|i| i.label == "https://example.com/x")
    });
    let link = item_id(&rt, "https://example.com/x");
    wait_for(&mut rt, "its appearance", |s| {
        s.board
            .appearance
            .get(&link)
            .and_then(|a| a.content_type.as_deref())
            == Some("link")
    });
}

#[test]
fn escape_hides_and_the_next_open_starts_fresh() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    type_text(&mut rt, "cabin");
    key(&mut rt, Key::Escape);
    settle(&mut rt);
    assert!(!rt.state.summon_open);
    assert!(shown(&rt).is_empty());
    rt.update(on_summon_hotkey);
    run_frames(&mut rt, 3);
    assert_eq!(rt.state.summon.query_text(), "");
    assert_eq!(section_label(&mut rt), "Recent");
}

/// SUM-06: the card remounts a frame after every open (the reveal itself lands all motion), so
/// its entrance plays each time; until then it draws transparent rather than unanimated.
#[test]
fn the_card_remounts_after_every_open_so_its_entrance_replays() {
    use quickboard_app::summon::Entrance;
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    let first = rt.state.summon.entrance;
    assert_eq!(rt.state.summon.entrance_stage, Entrance::Played);
    assert!(in_summon(&mut rt, |w| w
        .find(&format!("summon-card-{first}"))
        .is_some()));
    key(&mut rt, Key::Escape);
    settle(&mut rt);
    rt.update(on_summon_hotkey);
    assert_eq!(rt.state.summon.entrance_stage, Entrance::Due);
    run_frames(&mut rt, 3);
    assert_eq!(rt.state.summon.entrance_stage, Entrance::Played);
    assert_eq!(rt.state.summon.entrance, first + 1);
    assert!(in_summon(&mut rt, |w| w
        .find(&format!("summon-card-{}", first + 1))
        .is_some()));
}

#[test]
fn a_recent_copy_pastes() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    type_text(&mut rt, "invoices");
    assert_eq!(listed(&mut rt), ["Remember: invoices go out on the 1st."]);
    let clip = rt
        .state
        .board
        .clips
        .iter()
        .find(|c| c.label.starts_with("Remember"))
        .unwrap()
        .id
        .clone();
    assert_eq!(selected_row(&mut rt), Some(format!("clip-{clip}")));
    key(&mut rt, Key::Enter);
    wait_for(&mut rt, "the paste", |s| s.last_paste.is_some());
    assert!(!rt.state.summon_open);
    assert_eq!(
        *fakes.pasteboard.writes.lock().unwrap(),
        [Capture::Text(demo::CLIPS[3].0.into())]
    );
    assert_eq!(fakes.host.keystrokes.load(Ordering::SeqCst), 1);
}

#[test]
fn copy_and_stage_keep_the_panel_open() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    type_text(&mut rt, "deploy");
    press(&mut rt, Key::Command('c'), cmd());
    wait_for(&mut rt, "the copy", |s| s.summon.flash.is_some());
    assert_eq!(rt.state.summon.flash.as_ref().unwrap().text, copy::COPIED);
    assert_eq!(
        *fakes.pasteboard.writes.lock().unwrap(),
        [Capture::Text("./scripts/release.sh --publish".into())]
    );
    assert!(rt.state.summon_open);
    assert_eq!(fakes.host.keystrokes.load(Ordering::SeqCst), 0, "no ⌘V");

    let before = rt.state.board.tray.len();
    key(&mut rt, Key::Tab);
    wait_for(&mut rt, "the Tray entry", |s| {
        s.board.tray.len() == before + 1
    });
    assert!(rt.state.tray_open, "the Tray shows");
    assert!(rt.state.summon_open);
    assert_eq!(
        rt.state.summon.flash.as_ref().unwrap().text,
        copy::ADDED_TO_TRAY
    );
}

#[test]
fn hover_selects_only_after_the_pointer_really_moves() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    let forest = format!("item-{}", item_id(&rt, "Forest trail"));
    let passport = format!("item-{}", item_id(&rt, "Passport number"));
    in_summon(&mut rt, |w| {
        let (x, y) = w.find(&forest).unwrap();
        // The panel opening under a still pointer: the first move only calibrates.
        w.pointer_move(x, y);
        for _ in 0..5 {
            w.frame(DT);
        }
    });
    assert_eq!(rt.state.summon.idx, 0, "a still pointer doesn't select");
    in_summon(&mut rt, |w| {
        let (x, y) = w.find(&forest).unwrap();
        // A real move inside the row it's already in: still nothing (selection follows entry).
        w.pointer_move(x + 20.0, y);
        w.frame(DT);
    });
    assert_eq!(rt.state.summon.idx, 0);
    in_summon(&mut rt, |w| {
        let (x, y) = w.find(&passport).unwrap();
        w.pointer_move(x, y);
        for _ in 0..5 {
            w.frame(DT);
        }
    });
    assert_eq!(
        rt.state.summon.idx, 4,
        "entering a row after a real move selects it"
    );
    key(&mut rt, Key::Up);
    assert_eq!(rt.state.summon.idx, 3);
    assert!(
        !rt.state.summon.pointer_moved,
        "keys freeze hover until the next move"
    );
}

#[test]
fn reduced_motion_lands_the_selection_at_once() {
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    let core = rt.state.core.clone().unwrap();
    std::thread::spawn(move || {
        core.update_settings(quickboard_core::SettingsPatch {
            reduce_motion: Some(true),
            ..Default::default()
        })
        .unwrap()
    })
    .join()
    .unwrap();
    wait_for(&mut rt, "the setting", |s| s.board.settings.reduce_motion);
    let target = in_summon(&mut rt, |w| {
        w.frame(DT);
        let q3 = w
            .elements()
            .into_iter()
            .find(|e| e.role == "listitem" && e.label.as_deref() == Some("Q3 signups chart"));
        w.presented(&q3.unwrap().path).unwrap().0
    });
    in_summon(&mut rt, |w| {
        w.key(KeyEvent {
            key: Key::Down,
            mods: Mods::default(),
        });
        w.frame(DT);
        w.frame(DT);
        let (rect, _) = w.presented("selection").unwrap();
        assert!(
            (rect[1] - target[1]).abs() < 0.5,
            "the cursor is on the new row within two frames: {rect:?} vs {target:?}"
        );
    });
}

#[test]
fn the_gliding_selection_stays_under_the_rows_text() {
    // On the Mac the white card covered the row it glided to (and from) until its spring settled,
    // hiding that row's title for ~0.3 s: matched flights draw above the whole window unless
    // kept in place. It must stay in the rows' paint order, as at rest.
    let fakes = Fakes::new(true);
    let mut rt = open_summon(&fakes);
    key(&mut rt, Key::Down);
    run_frames(&mut rt, 60);
    let second = selected_row(&mut rt).expect("a row is selected");
    let row = in_summon(&mut rt, |w| live(w, &second).expect("the row").rect);

    // ↑: the card flies from the second row back to the first. Mid-flight, nothing may be drawn
    // over the second row's area (its text sits on it).
    in_summon(&mut rt, |w| {
        w.key(KeyEvent {
            key: Key::Up,
            mods: Mods::default(),
        });
        for _ in 0..3 {
            w.frame(DT);
        }
    });
    assert_ne!(selected_row(&mut rt).as_deref(), Some(second.as_str()));
    let over = in_summon(&mut rt, |w| w.drawn_above(&second));
    let covering: Vec<_> = over
        .iter()
        .filter(|o| {
            let [x, y, w, h] = o.rect;
            let ix = (x + w).min(row[0] + row[2]) - x.max(row[0]);
            let iy = (y + h).min(row[1] + row[3]) - y.max(row[1]);
            ix > 0.0 && iy > 0.0 && ix * iy > 0.25 * row[2] * row[3]
        })
        .collect();
    assert!(
        covering.is_empty(),
        "drawn over the row the card left: {covering:?}"
    );
}
