//! Seam B for onboarding (M6): a fresh data folder starts it; the keyboard and the buttons step
//! through all six beats; the real Summon and Tray hotkeys move it on; Skip and finishing set
//! core's `onboarded` flag, and it doesn't show again; Settings → Replay runs it again.

mod support;

use std::sync::Arc;

use quickboard_app::app::{on_summon_hotkey, on_tray_hotkey};
use quickboard_app::keys::MemoryKeys;
use quickboard_app::onboarding::beat;
use quickboard_app::state::{AppState, SUMMON};
use quickboard_core::{Core, UNCATEGORIZED};
use rune::{Key, KeyEvent, Mods, Runtime};
use support::*;

fn core(rt: &Runtime<AppState>) -> Arc<Core> {
    rt.state.core.clone().expect("core is open")
}

fn beat_now(rt: &Runtime<AppState>) -> usize {
    rt.state.onboarding.beat
}

/// Wait for beat `b` to be on screen and settled (its entrance done).
fn at_beat(rt: &mut Runtime<AppState>, b: usize) {
    wait_for(rt, &format!("beat {b}"), |s| s.onboarding.beat == b);
    run_for(rt, 1.6);
    assert_eq!(
        live(rt, "onb-dots").and_then(|e| e.label).as_deref(),
        Some(format!("Step {} of 6", b + 1).as_str())
    );
}

#[test]
fn a_fresh_folder_starts_onboarding_and_finishing_sets_the_flag_for_good() {
    let dir = tempfile::tempdir().unwrap();
    let keys = Arc::new(MemoryKeys::default());
    let fakes = Fakes::new(true);
    {
        let mut rt = on_folder(dir.path(), &keys, &fakes);
        run_for(&mut rt, 0.2);
        assert!(
            rt.state.onboarding_visible(),
            "a first run shows onboarding"
        );
        assert!(!core(&rt).flags().unwrap().onboarded);
        at_beat(&mut rt, beat::HELLO);
        assert!(shows_text(&rt, "Save anything once."));

        // 0 → 1 with the keyboard: Get started has focus; Return presses it.
        press(&mut rt, Key::Enter);
        at_beat(&mut rt, beat::SAVE);
        // The name field has focus; Tab to the value; Return saves.
        type_in(&mut rt, "Work email");
        press(&mut rt, Key::Tab);
        type_in(&mut rt, "sam.rivera@example.com");
        assert!(
            live(&rt, "onb-preview").is_some(),
            "the card builds as you type"
        );
        press(&mut rt, Key::Enter);
        assert!(rt.state.onboarding.stamping);
        assert!(live(&rt, "onb-stamp").is_some());
        // The stamp lands, then the flow moves on by itself (720 ms).
        at_beat(&mut rt, beat::SUMMON);
        let item = core(&rt)
            .list_items()
            .unwrap()
            .into_iter()
            .find(|i| i.label == "Work email")
            .expect("the first Item is saved");
        assert_eq!(
            (item.environment.as_str(), item.category.as_str()),
            ("Personal", UNCATEGORIZED)
        );
        assert!(shows_text(&rt, "Now summon it"));
        assert!(shows_text(&rt, "\u{201c}Work email\u{201d} will appear"));

        // The real Summon hotkey: "There it is", the card, Got it.
        rt.update(on_summon_hotkey);
        settle(&mut rt);
        assert!(rt.state.summon_open);
        run_for(&mut rt, 1.0);
        assert!(shows_text(&rt, "There it is"));
        assert!(live(&rt, "onb-summoned").is_some());
        rt.with_window(SUMMON, |w| {
            w.key(KeyEvent {
                key: Key::Escape,
                mods: Mods::default(),
            });
            w.frame(1.0 / 60.0);
        });
        settle(&mut rt);
        tap(&mut rt, "onb-got-it");
        at_beat(&mut rt, beat::TRAY);

        // "Show me instead" summons the real Tray.
        assert!(shows_text(&rt, "One more: the tray"));
        tap(&mut rt, "onb-show-me");
        assert!(rt.state.tray_open);
        run_for(&mut rt, 1.0);
        assert!(shows_text(&rt, "There's your tray"));
        rt.update(on_tray_hotkey);
        settle(&mut rt);
        tap(&mut rt, "onb-got-it");
        at_beat(&mut rt, beat::SETUP);

        // A couple of quick switches: clipboard history goes to core.
        assert_eq!(switch_on(&rt, "Remember what you copy"), Some(false));
        tap(&mut rt, "onb-clipboard-history");
        let c = core(&rt);
        wait_for(&mut rt, "history on", move |_| {
            c.clipboard_history_enabled()
        });
        settle(&mut rt);
        assert_eq!(switch_on(&rt, "Remember what you copy"), Some(true));
        tap(&mut rt, "onb-continue");
        at_beat(&mut rt, beat::FINISH);
        assert!(shows_text(&rt, "Open quickboard"));
        assert!(live(&rt, "onb-skip").is_none(), "no Skip on the last beat");

        tap(&mut rt, "onb-open");
        run_for(&mut rt, 0.5);
        assert!(!rt.state.onboarding_visible());
        let c = core(&rt);
        wait_for(&mut rt, "the flag", move |_| c.flags().unwrap().onboarded);
        run_for(&mut rt, 0.6);
        assert!(live(&rt, "onboarding").is_none(), "the overlay has gone");
    }
    // Reopen: onboarding doesn't show again.
    let mut rt = on_folder(dir.path(), &keys, &fakes);
    run_for(&mut rt, 0.5);
    assert!(!rt.state.onboarding_visible());
    assert!(live(&rt, "onboarding").is_none());
}

#[test]
fn back_and_skip() {
    let fakes = Fakes::new(true);
    let mut rt = first_run(&fakes);
    at_beat(&mut rt, beat::HELLO);
    assert!(live(&rt, "onb-back").is_none(), "no Back on the first beat");
    tap(&mut rt, "onb-get-started");
    at_beat(&mut rt, beat::SAVE);
    // Save it with no value does nothing.
    tap(&mut rt, "onb-save");
    assert_eq!(beat_now(&rt), beat::SAVE);
    assert!(!rt.state.onboarding.stamping);
    tap(&mut rt, "onb-back");
    at_beat(&mut rt, beat::HELLO);
    tap(&mut rt, "onb-get-started");
    at_beat(&mut rt, beat::SAVE);

    // Skip finishes from any beat before the last: the flag is set and it leaves.
    tap(&mut rt, "onb-skip");
    assert!(!rt.state.onboarding_visible());
    let c = core(&rt);
    wait_for(&mut rt, "the flag", move |_| c.flags().unwrap().onboarded);
    run_for(&mut rt, 0.6);
    assert!(live(&rt, "onboarding").is_none());
    assert!(
        core(&rt).list_items().unwrap().is_empty(),
        "skipping saves nothing"
    );
}

#[test]
fn replay_from_settings_runs_it_again() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    run_for(&mut rt, 0.3);
    assert!(!rt.state.onboarding_visible(), "the demo is onboarded");
    rt.update(|s, _| s.open_settings());
    run_for(&mut rt, 0.4);
    tap(&mut rt, "replay-onboarding");
    assert!(rt.state.onboarding_visible());
    at_beat(&mut rt, beat::HELLO);
    assert!(live(&rt, "onb-get-started").is_some());
    // Return steps through, Back goes back.
    press(&mut rt, Key::Enter);
    at_beat(&mut rt, beat::SAVE);
    tap(&mut rt, "onb-skip");
    assert!(!rt.state.onboarding_visible());
    run_for(&mut rt, 0.6);
    assert!(core(&rt).flags().unwrap().onboarded);
    // Replay again: from the first beat, with nothing remembered.
    tap(&mut rt, "replay-onboarding");
    at_beat(&mut rt, beat::HELLO);
    assert!(rt.state.onboarding.saved.is_none());
}

#[test]
fn the_summon_beat_waits_for_the_real_hotkey_and_skip_for_now_moves_on() {
    let fakes = Fakes::new(true);
    let mut rt = first_run(&fakes);
    at_beat(&mut rt, beat::HELLO);
    tap(&mut rt, "onb-get-started");
    at_beat(&mut rt, beat::SAVE);
    type_in(&mut rt, "Home");
    press(&mut rt, Key::Tab);
    type_in(&mut rt, "https://example.com");
    tap(&mut rt, "onb-save");
    at_beat(&mut rt, beat::SUMMON);
    run_for(&mut rt, 2.0);
    assert!(
        !rt.state.onboarding.summoned,
        "nothing happens without the hotkey"
    );
    tap(&mut rt, "onb-skip-for-now");
    at_beat(&mut rt, beat::TRAY);
    tap(&mut rt, "onb-skip-for-now");
    at_beat(&mut rt, beat::SETUP);
    tap(&mut rt, "onb-continue");
    wait_for(&mut rt, "the last beat", |s| {
        s.onboarding.beat == beat::FINISH
    });
    // The LoopingCard types the saved Item first: "Home", then its link.
    assert_eq!(rt.state.onboarding.loop_items()[0].0, "Home");
    run_for(&mut rt, 0.6);
    let card = &rt.state.onboarding.card;
    assert_eq!(card.index, 0);
    assert!(card.name_len > 0, "it is typing");
    run_for(&mut rt, 1.0);
    assert!(rt.state.onboarding.card.value_len > 0);
}
