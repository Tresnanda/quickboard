//! Seam B for Settings (M6): the real app headless, driven by clicks and keys like a person,
//! checked against core and the window's element and accessibility trees.

mod support;

use std::sync::Arc;

use quickboard_app::keys::MemoryKeys;
use quickboard_app::settings::updates::{UpdateCheck, Updater};
use quickboard_app::settings::Phase;
use quickboard_app::state::{AppState, Page};
use quickboard_core::{Core, Density, FlagsPatch, Paths, RecoveryError};
use rune::Runtime;
use support::*;

/// A folder that has been through onboarding, with Work and Personal, and its key.
fn onboarded_folder() -> (tempfile::TempDir, Arc<MemoryKeys>) {
    let dir = tempfile::Builder::new()
        .prefix("qb-m6-settings-")
        .tempdir()
        .unwrap();
    let keys = Arc::new(MemoryKeys::default());
    let core = Core::open(Paths::new(dir.path()), keys.as_ref()).unwrap();
    core.update_flags(FlagsPatch {
        onboarded: Some(true),
        ..FlagsPatch::default()
    })
    .unwrap();
    core.create_environment("Work").unwrap();
    core.add_text_item("Wi-Fi", "Home", "Personal", false, "sunflower")
        .unwrap();
    (dir, keys)
}

fn to_settings(rt: &mut Runtime<AppState>) {
    rt.update(|s, _| s.open_settings());
    settle(rt);
    wait_for(rt, "Settings", |s| s.page == Page::Settings);
    run_for(rt, 0.3);
}

fn core(rt: &Runtime<AppState>) -> Arc<Core> {
    rt.state.core.clone().expect("core is open")
}

/// Let background writes land: wait until core agrees with `check`.
fn wait_core(rt: &mut Runtime<AppState>, what: &str, check: impl Fn(&Core) -> bool) {
    let c = core(rt);
    wait_for(rt, what, move |_| check(&c));
    settle(rt);
}

#[test]
fn every_setting_persists_in_core_and_survives_a_reopen() {
    let (dir, keys) = onboarded_folder();
    let fakes = Fakes::new(true);
    {
        let mut rt = on_folder(dir.path(), &keys, &fakes);
        to_settings(&mut rt);
        let before = core(&rt).settings().unwrap();
        assert!(before.confirm_delete && !before.reduce_motion && before.sound_effects);
        assert_eq!(switch_on(&rt, "Confirm before deleting"), Some(true));

        tap(&mut rt, "confirm-delete");
        tap(&mut rt, "density-compact");
        tap(&mut rt, "tactile-sounds");
        tap(&mut rt, "clipboard-history");
        tap(&mut rt, "auto-hide-60");
        tap(&mut rt, "lock-on-blur");
        // The Launch environment select: open it, pick Work.
        tap(&mut rt, "launch-env");
        assert!(live(&rt, "launch-env-menu").is_some(), "the menu opens");
        tap(&mut rt, "launch-env-option-Work");
        assert!(live(&rt, "launch-env-menu").is_none(), "picking closes it");
        // Reduce motion last: everything after it lands at once.
        tap(&mut rt, "reduce-motion");
        // Launch at login (Rune's in-memory login item in headless runs).
        tap(&mut rt, "launch-at-login");
        wait_for(&mut rt, "login item", |s| s.launch_at_login == Some(true));
        let dogfood = quickboard_app::identity::DOGFOOD;
        assert!(quickboard_app::login::status(&dogfood).is_enabled());

        wait_core(&mut rt, "settings to reach core", |c| {
            let s = c.settings().unwrap();
            !s.confirm_delete
                && s.density == Density::Compact
                && !s.sound_effects
                && s.clipboard_history
                && s.auto_hide_seconds == 60
                && !s.lock_on_blur
                && s.default_environment.as_deref() == Some("Work")
                && s.reduce_motion
        });
        assert!(core(&rt).clipboard_history_enabled());
        assert_eq!(switch_on(&rt, "Confirm before deleting"), Some(false));
        assert_eq!(switch_on(&rt, "Reduce motion"), Some(true));
        quickboard_app::login::set_enabled(&dogfood, false).unwrap();
    }
    // Reopen on the same folder: Settings shows what core kept.
    let mut rt = on_folder(dir.path(), &keys, &fakes);
    to_settings(&mut rt);
    let s = &rt.state.board.settings;
    assert!(!s.confirm_delete && s.reduce_motion && s.clipboard_history);
    assert_eq!(s.density, Density::Compact);
    assert_eq!(s.auto_hide_seconds, 60);
    assert_eq!(switch_on(&rt, "Confirm before deleting"), Some(false));
    assert_eq!(switch_on(&rt, "Tactile sounds"), Some(false));
    assert_eq!(switch_on(&rt, "Lock on focus loss"), Some(false));
    assert!(shows_text(&rt, "Launch environment: Work"));
}

#[test]
fn the_clipboard_history_switch_drives_cores_watcher() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    to_settings(&mut rt);
    let was = core(&rt).clipboard_history_enabled();
    assert_eq!(switch_on(&rt, "Clipboard history"), Some(was));
    tap(&mut rt, "clipboard-history");
    wait_core(&mut rt, "the watcher to flip", move |c| {
        c.clipboard_history_enabled() != was
    });
    assert_eq!(switch_on(&rt, "Clipboard history"), Some(!was));
    tap(&mut rt, "clipboard-history");
    wait_core(&mut rt, "the watcher to flip back", move |c| {
        c.clipboard_history_enabled() == was
    });
    assert_eq!(switch_on(&rt, "Clipboard history"), Some(was));
}

#[test]
fn export_then_import_a_backup_into_another_folder() {
    let fakes = Fakes::new(true);
    let out = tempfile::tempdir().unwrap();
    let file = out.path().join("quickboard-backup.json");

    // Export from the demo: the save dialog, then the file and a green toast.
    let mut rt = demo(&fakes);
    to_settings(&mut rt);
    tap(&mut rt, "export");
    rt.resolve_file_dialog(Some(file.clone()))
        .expect("Export… shows a save dialog");
    wait_for(&mut rt, "the export", |s| {
        s.settings_ui.export.phase == Phase::Done
    });
    let exported = rt.state.settings_ui.export.count;
    // Text Items only: no files, nothing Confidential.
    let text_items = rt
        .state
        .board
        .items
        .iter()
        .filter(|i| i.kind == quickboard_core::Kind::Text && !i.confidential)
        .count();
    assert_eq!(exported, text_items);
    run_for(&mut rt, 0.6);
    assert!(shows_text(&rt, &format!("Exported {exported} text items")));
    assert!(live(&rt, "export")
        .unwrap()
        .label
        .unwrap()
        .starts_with("Exported"));
    assert!(std::fs::metadata(&file).unwrap().len() > 0);
    // The button goes back to Export… after 2.6 s.
    run_for(&mut rt, 2.8);
    assert_eq!(rt.state.settings_ui.export.phase, Phase::Idle);
    drop(rt);

    // Import into a folder with one Item: the picker, the preview's confirm, then the Items.
    let (dir, keys) = onboarded_folder();
    let mut rt = on_folder(dir.path(), &keys, &fakes);
    to_settings(&mut rt);
    tap(&mut rt, "import");
    rt.resolve_file_dialog(Some(file.clone()))
        .expect("Import… shows a file picker");
    wait_for(&mut rt, "the import confirm", |s| {
        s.settings_ui.confirm.is_some()
    });
    run_for(&mut rt, 0.3);
    assert!(shows_text(&rt, "Import backup?"));
    assert!(shows_text(&rt, &format!("Import {exported} text items?")));
    tap(&mut rt, "confirm-ok");
    wait_for(&mut rt, "the import", |s| {
        s.settings_ui.import.phase == Phase::Done
    });
    wait_for(&mut rt, "the board to refresh", |s| {
        s.board.items.len() == exported + 1
    });
    run_for(&mut rt, 0.5);
    assert!(shows_text(&rt, &format!("Imported {exported} text items")));
    assert_eq!(core(&rt).list_items().unwrap().len(), exported + 1);
}

#[test]
fn clear_all_data_asks_for_confirmation_first() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    to_settings(&mut rt);
    let n = rt.state.board.items.len();
    assert!(n > 0);

    tap(&mut rt, "clear");
    assert!(shows_text(&rt, "Clear all data?"));
    assert!(shows_text(&rt, "Every item will be permanently deleted"));
    // Cancel keeps everything.
    tap(&mut rt, "confirm-cancel");
    assert!(rt.state.settings_ui.confirm.is_none());
    run_for(&mut rt, 0.5);
    assert_eq!(core(&rt).list_items().unwrap().len(), n);
    // So does Escape.
    tap(&mut rt, "clear");
    press(&mut rt, rune::Key::Escape);
    assert!(rt.state.settings_ui.confirm.is_none());
    assert_eq!(core(&rt).list_items().unwrap().len(), n);

    // "Delete everything" deletes every Item.
    tap(&mut rt, "clear");
    tap(&mut rt, "confirm-ok");
    wait_core(&mut rt, "everything gone", |c| {
        c.list_items().unwrap().is_empty()
    });
    wait_for(&mut rt, "the board to refresh", |s| {
        s.board.items.is_empty()
    });
    run_for(&mut rt, 0.3);
    assert!(shows_text(&rt, "All data cleared"));
    assert!(
        live(&rt, "clear").unwrap().disabled,
        "nothing left to clear"
    );
    assert_eq!(
        live(&rt, "stat-items").unwrap().label.as_deref(),
        Some("Items: 0")
    );
}

#[test]
fn a_recovery_key_shows_once_confirms_and_replacing_retires_the_old_code() {
    let (dir, keys) = onboarded_folder();
    let fakes = Fakes::new(true);
    let mut rt = on_folder(dir.path(), &keys, &fakes);
    to_settings(&mut rt);
    assert!(shows_text(&rt, "Not set up yet."));

    // Create… asks Touch ID (the fake allows), then shows the code once.
    tap(&mut rt, "recovery-key");
    wait_for(&mut rt, "a code", |s| s.settings_ui.key.code.is_some());
    run_for(&mut rt, 0.6);
    assert_eq!(
        fakes.auth.asked.load(std::sync::atomic::Ordering::SeqCst),
        1
    );
    let first = rt.state.settings_ui.key.code.clone().unwrap();
    assert_eq!(first.len(), 34, "seven groups of four");
    let grid = live(&rt, "key-code").unwrap();
    assert_eq!(grid.label.unwrap(), format!("Recovery key {first}"));
    // Done waits for the tick.
    assert!(live(&rt, "key-done").unwrap().disabled);
    tap(&mut rt, "key-done");
    assert!(rt.state.settings_ui.key.code.is_some());
    tap(&mut rt, "key-saved");
    assert!(!live(&rt, "key-done").unwrap().disabled);
    tap(&mut rt, "key-done");
    wait_for(&mut rt, "saved", |s| s.board.recovery.saved);
    run_for(&mut rt, 0.6);
    assert!(rt.state.settings_ui.key.code.is_none(), "the code is gone");
    assert!(live(&rt, "key-dialog").is_none());
    assert!(shows_text(&rt, "Recovery key saved"));
    let hint = live(&rt, "row-recovery-key-hint").unwrap().text.unwrap();
    assert!(hint.starts_with("Saved on "), "{hint}");
    assert!(core(&rt).recovery_status().unwrap().saved);

    // Replace… asks first, then makes a new code; the old one stops working.
    tap(&mut rt, "recovery-key");
    assert!(shows_text(&rt, "Replace your recovery key?"));
    tap(&mut rt, "confirm-ok");
    wait_for(&mut rt, "a new code", |s| {
        s.settings_ui.key.code.as_ref().is_some_and(|c| c != &first)
    });
    let second = rt.state.settings_ui.key.code.clone().unwrap();
    // Not now: made but not confirmed.
    tap(&mut rt, "key-later");
    wait_for(&mut rt, "status", |s| {
        s.board.recovery.created && !s.board.recovery.saved
    });
    run_for(&mut rt, 0.3);
    assert!(shows_text(&rt, "Made, but not confirmed as saved."));
    drop(rt);

    let paths = Paths::new(dir.path());
    let old = Core::restore_from_recovery_key(&paths, &MemoryKeys::default(), &first);
    assert!(matches!(old, Err(RecoveryError::WrongCode)), "{old:?}");
    let fresh = MemoryKeys::default();
    Core::restore_from_recovery_key(&paths, &fresh, &second).expect("the new code restores");
}

#[test]
fn a_denied_touch_id_makes_no_key() {
    let (dir, keys) = onboarded_folder();
    let fakes = Fakes::new(false);
    let mut rt = on_folder(dir.path(), &keys, &fakes);
    to_settings(&mut rt);
    tap(&mut rt, "recovery-key");
    wait_for(&mut rt, "the attempt", |s| !s.settings_ui.key.working);
    run_for(&mut rt, 0.3);
    assert!(rt.state.settings_ui.key.code.is_none());
    assert!(!core(&rt).recovery_status().unwrap().created);
}

struct FakeUpdater;

impl Updater for FakeUpdater {
    fn version(&self) -> String {
        "0.3.0".into()
    }
    fn check(&self) -> Result<UpdateCheck, String> {
        Ok(UpdateCheck::UpToDate)
    }
}

#[test]
fn updates_show_the_version_and_check_through_the_updater() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    rt.state.settings_ui.updater = Arc::new(FakeUpdater);
    to_settings(&mut rt);
    assert!(shows_text(&rt, "quickboard 0.3.0"));
    tap(&mut rt, "check-updates");
    wait_for(&mut rt, "the check", |s| {
        s.settings_ui.update == quickboard_app::settings::updates::UpdateState::UpToDate
    });
    run_for(&mut rt, 0.2);
    assert!(shows_text(&rt, "You're on the latest version."));
}

#[test]
fn counts_use_tabular_figures() {
    // Rune only reads quoted feature tags ('tnum' 1); a bare "tnum" left every count in
    // proportional figures, "1" 4 pt narrower than "6". The stat digits are one text each.
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    to_settings(&mut rt);
    let digits: Vec<(String, f32)> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.path.contains("/stat-"))
        .filter_map(|e| {
            let t = e.text.clone()?;
            (t.len() == 1 && t.chars().all(|c| c.is_ascii_digit())).then_some((t, e.rect[2]))
        })
        .collect();
    let distinct: std::collections::HashSet<&str> =
        digits.iter().map(|(t, _)| t.as_str()).collect();
    assert!(
        distinct.len() >= 2,
        "the demo's stats show two different digits: {digits:?}"
    );
    let w = digits[0].1;
    assert!(
        digits.iter().all(|(_, dw)| (dw - w).abs() < 0.01),
        "every digit has the same advance: {digits:?}"
    );
}
