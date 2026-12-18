//! Seam B for the recovery screen (M6): existing data and no key shows it; a typo is flagged as
//! soon as the last symbol is typed; a wrong code shows core's error; the right code restores
//! the key and the app opens onto the board.

mod support;

use std::sync::Arc;

use quickboard_app::keys::MemoryKeys;
use quickboard_app::recovery::{format_code, Phase};
use quickboard_app::state::{AppState, Boot};
use quickboard_core::platform::KeyProvider;
use quickboard_core::{Core, Paths, RecoveryError};
use rune::{Key, Runtime};
use support::*;

/// A folder with an Item and a saved recovery key, opened once with `keys`; returns the code.
fn data_with_a_key(dir: &std::path::Path, keys: &MemoryKeys) -> String {
    let core = Core::open(Paths::new(dir), keys).unwrap();
    core.add_text_item("Kept", "Notes", "Personal", false, "safe")
        .unwrap();
    core.update_flags(quickboard_core::FlagsPatch {
        onboarded: Some(true),
        ..Default::default()
    })
    .unwrap();
    let code = core
        .create_recovery_key(&FakeAuth {
            allow: true,
            asked: Default::default(),
        })
        .unwrap();
    core.confirm_recovery_key().unwrap();
    code
}

fn message(rt: &Runtime<AppState>) -> String {
    rt.elements()
        .into_iter()
        .filter(|e| {
            !e.exiting
                && e.key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("recovery-message-"))
        })
        .filter_map(|e| e.text)
        .next_back()
        .unwrap_or_default()
}

fn clear_field(rt: &mut Runtime<AppState>) {
    rt.update(|s, _| {
        s.recovery.code.replace_text("");
        s.recovery.code.set_caret(0);
    });
    run_for(rt, 0.1);
}

#[test]
fn the_recovery_screen_checks_typos_refuses_a_wrong_code_and_restores_with_the_right_one() {
    let dir = tempfile::tempdir().unwrap();
    let right = data_with_a_key(dir.path(), &MemoryKeys::default());
    // Another folder's valid code: well formed, wrong for this data.
    let other_dir = tempfile::tempdir().unwrap();
    let wrong = data_with_a_key(other_dir.path(), &MemoryKeys::default());

    // This Mac's keychain lost the key: an empty key store over existing data.
    let keys = Arc::new(MemoryKeys::default());
    let fakes = Fakes::new(true);
    let mut rt = runtime(
        quickboard_app::launch::DataSource::Folder {
            data_dir: dir.path().to_owned(),
            keys: keys.clone(),
        },
        &fakes,
    );
    wait_for(&mut rt, "the recovery screen", |s| {
        matches!(s.boot, Boot::Recovery(_))
    });
    run_for(&mut rt, 0.8);
    assert!(live(&rt, "recovery").is_some());
    assert!(shows_text(&rt, "Unlock your data"));
    assert!(message(&rt).starts_with("28 letters and numbers"));
    assert!(live(&rt, "recovery-unlock").unwrap().disabled);

    // Forgiving input: lower case and spaces become groups of four.
    tap(&mut rt, "recovery-code");
    type_in(&mut rt, "abcd efgh");
    assert_eq!(rt.state.recovery.code.text, "ABCD-EFGH");
    clear_field(&mut rt);

    // One wrong symbol: the typo shows as soon as the code is complete, before any unlock.
    let mut typo: Vec<char> = right.chars().collect();
    typo[0] = if typo[0] == 'A' { 'B' } else { 'A' };
    let typo: String = typo.into_iter().collect();
    type_in(&mut rt, &typo.to_lowercase().replace('-', " "));
    run_for(&mut rt, 0.5);
    assert_eq!(rt.state.recovery.code.text, format_code(&typo));
    assert_eq!(message(&rt), RecoveryError::Typo.to_string());
    assert!(live(&rt, "recovery-unlock").unwrap().disabled);
    press(&mut rt, Key::Enter);
    assert_eq!(
        rt.state.recovery.phase,
        Phase::Idle,
        "Return does nothing on a typo"
    );
    clear_field(&mut rt);

    // A well-formed code for other data: core's error, and the field shakes.
    type_in(&mut rt, &wrong);
    assert!(!live(&rt, "recovery-unlock").unwrap().disabled);
    press(&mut rt, Key::Enter);
    wait_for(&mut rt, "the wrong code to fail", |s| {
        s.recovery.error.is_some()
    });
    run_for(&mut rt, 0.5);
    assert_eq!(message(&rt), RecoveryError::WrongCode.to_string());
    assert_eq!(rt.state.recovery.shake, 1);
    assert!(keys.load().unwrap().is_none(), "nothing was stored");

    // The right code: "Unlocked", then core opens onto the board.
    clear_field(&mut rt);
    type_in(&mut rt, &right);
    tap(&mut rt, "recovery-unlock");
    wait_for(&mut rt, "unlocked", |s| {
        s.recovery.phase == Phase::Done || s.boot == Boot::Ready
    });
    wait_for(&mut rt, "core to open", |s| s.boot == Boot::Ready);
    run_for(&mut rt, 0.5);
    assert!(live(&rt, "recovery").is_none());
    assert!(rt.state.board.items.iter().any(|i| i.label == "Kept"));
    assert!(
        keys.load().unwrap().is_some(),
        "the key is back in the key store"
    );
}

#[test]
fn quit_is_offered() {
    let dir = tempfile::tempdir().unwrap();
    data_with_a_key(dir.path(), &MemoryKeys::default());
    let fakes = Fakes::new(true);
    let mut rt = runtime(
        quickboard_app::launch::DataSource::Folder {
            data_dir: dir.path().to_owned(),
            keys: Arc::new(MemoryKeys::default()),
        },
        &fakes,
    );
    wait_for(&mut rt, "the recovery screen", |s| {
        matches!(s.boot, Boot::Recovery(_))
    });
    run_for(&mut rt, 0.5);
    assert!(live(&rt, "recovery-quit").is_some());
    assert!(shows_text(&rt, "No recovery key?"));
}
