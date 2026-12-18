//! Settings (M6), ported from v0.2.5's `src/routes/Settings.tsx` plus M1d's recovery key row:
//! every preference, launch at login, data and backup, updates, about, and the recovery key
//! flow. Preferences, backups and the recovery key are core's (`Core::update_settings`,
//! `export_backup`, `create_recovery_key`, …); every call that can block runs on a Rune task and
//! lands through `AppHandle::update`.
//!
//! [`view::settings_page`] is the page M5's shell mounts in its main card;
//! [`view::settings_window`] wraps it in a placeholder shell until then.

pub mod kit;
pub mod updates;
pub mod view;

use std::path::PathBuf;
use std::sync::Arc;

use quickboard_core::{Density, SettingsPatch};
use quickboard_theme::motion::timers;
use quickboard_theme::Icon;
use rune::{FileDialogOptions, Tx};

use crate::state::{AppState, Page};
use kit::{Confirm, Toast, Tone};
use updates::{StubUpdater, UpdateCheck, UpdateState, Updater};

/// Messages, word for word from v0.2.5.
pub mod copy {
    pub const EXPORTED_NONE: &str = "Couldn't save backup";
    pub const SAVE_DIALOG_FAILED: &str = "Couldn't open the save dialog";
    pub const PICKER_FAILED: &str = "Couldn't open the file picker";
    pub const IMPORT_FAILED: &str = "Couldn't finish importing";
    pub const READ_FAILED: &str = "Couldn't read that backup file";
    pub const NO_TEXT_ITEMS: &str = "This backup has no text items";
    pub const CLEARED: &str = "All data cleared";
    pub const KEY_SAVED: &str = "Recovery key saved";
    pub const KEY_FAILED: &str = "Couldn't make a recovery key";
    pub const KEY_RECORD_FAILED: &str = "Couldn't record that. Try again";
    /// `AUTH_FAIL_MESSAGE` (`src/lib/confidential-errors.ts`).
    pub const AUTH_FAILED: &str = "Couldn't unlock. Try again";
    pub const BACKUP_FILE: &str = "quickboard-backup.json";
}

/// "1 text item", "3 text items".
pub fn text_items(n: usize) -> String {
    format!("{n} text {}", if n == 1 { "item" } else { "items" })
}

/// One preference change, applied to the shown settings at once and to core in the background
/// (`setSetting`).
#[derive(Clone, Debug, PartialEq)]
pub enum Setting {
    ConfirmDelete(bool),
    DefaultEnvironment(Option<String>),
    ReduceMotion(bool),
    Density(Density),
    AutoHideSeconds(i64),
    LockOnBlur(bool),
    SoundEffects(bool),
    ClipboardHistory(bool),
}

impl Setting {
    fn apply(&self, s: &mut quickboard_core::Settings) {
        match self.clone() {
            Setting::ConfirmDelete(v) => s.confirm_delete = v,
            Setting::DefaultEnvironment(v) => s.default_environment = v,
            Setting::ReduceMotion(v) => s.reduce_motion = v,
            Setting::Density(v) => s.density = v,
            Setting::AutoHideSeconds(v) => s.auto_hide_seconds = v,
            Setting::LockOnBlur(v) => s.lock_on_blur = v,
            Setting::SoundEffects(v) => s.sound_effects = v,
            Setting::ClipboardHistory(v) => s.clipboard_history = v,
        }
    }

    fn patch(&self) -> SettingsPatch {
        let mut p = SettingsPatch::default();
        match self.clone() {
            Setting::ConfirmDelete(v) => p.confirm_delete = Some(v),
            Setting::DefaultEnvironment(v) => p.default_environment = Some(v),
            Setting::ReduceMotion(v) => p.reduce_motion = Some(v),
            Setting::Density(v) => p.density = Some(v),
            Setting::AutoHideSeconds(v) => p.auto_hide_seconds = Some(v),
            Setting::LockOnBlur(v) => p.lock_on_blur = Some(v),
            Setting::SoundEffects(v) => p.sound_effects = Some(v),
            Setting::ClipboardHistory(v) => p.clipboard_history = Some(v),
        }
        p
    }
}

/// Where an Export or Import stands (SET-06).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Working,
    Done,
}

/// One backup button's flow.
#[derive(Clone, Debug, Default)]
pub struct Backup {
    pub phase: Phase,
    /// Items moved, shown with "Exported"/"Imported".
    pub count: usize,
    /// When Done goes back to Idle (2.6 s), on the poll clock.
    pub done_until: Option<f64>,
}

/// What a confirm's Confirm button does.
#[derive(Clone, Debug, PartialEq)]
pub enum ConfirmAction {
    ClearAll,
    Import(PathBuf),
    ReplaceKey,
}

/// The recovery key row's flow: making a key, showing it once, confirming it was saved.
#[derive(Clone, Debug, Default)]
pub struct KeyFlow {
    /// The code to show once; `None` once the dialog closes.
    pub code: Option<String>,
    /// "I've saved my recovery key…" is ticked for this code.
    pub ticked: bool,
    /// A key is being made (Touch ID, then the derivation).
    pub working: bool,
    /// "Done" is recording the confirmation.
    pub confirming: bool,
}

/// Settings' own state.
pub struct SettingsUi {
    pub confirm: Option<Confirm>,
    pub toasts: Vec<Toast>,
    toast_ids: u64,
    pub export: Backup,
    pub import: Backup,
    /// Clear all data is running.
    pub clearing: bool,
    /// The Launch environment menu is open.
    pub env_menu_open: bool,
    pub key: KeyFlow,
    pub update: UpdateState,
    pub updater: Arc<dyn Updater>,
    /// The recovery key row is tinted until then (arriving from the upgrade nudge).
    pub highlight_until: Option<f64>,
    /// The profile card was pressed: M5's profile editor opens from here.
    pub profile_editor_requested: bool,
    /// The avatar's generated cover, cached per (tint, style).
    pub avatar: Option<(String, rune::Pixels)>,
}

impl Default for SettingsUi {
    fn default() -> Self {
        SettingsUi {
            confirm: None,
            toasts: Vec::new(),
            toast_ids: 0,
            export: Backup::default(),
            import: Backup::default(),
            clearing: false,
            env_menu_open: false,
            key: KeyFlow::default(),
            update: UpdateState::Idle,
            updater: Arc::new(StubUpdater),
            highlight_until: None,
            profile_editor_requested: false,
            avatar: None,
        }
    }
}

impl SettingsUi {
    fn push_toast(&mut self, text: impl Into<String>, icon: Option<Icon>, tone: Tone) {
        self.toast_ids += 1;
        self.toasts.push(Toast {
            id: self.toast_ids,
            text: text.into(),
            icon,
            tone,
            until: None,
        });
        let excess = self.toasts.len().saturating_sub(timers::TOAST_MAX);
        self.toasts.drain(..excess);
    }
}

impl AppState {
    /// Open Settings in the main window (the sidebar's Settings, the menu's Settings…).
    pub fn open_settings(&mut self) {
        self.open_board(Page::Settings);
        if self.launch_at_login.is_none() {
            self.read_launch_at_login();
        }
    }

    /// Open Settings at the recovery key row, tinted briefly (the upgrade nudge's link).
    pub fn open_recovery_key_settings(&mut self, tx: &mut Tx) {
        self.open_settings();
        self.settings_ui.highlight_until = Some(tx.clock() + timers_highlight());
        tx.scroll_into_view(view::RECOVERY_ROW);
        tx.wake_after(std::time::Duration::from_secs_f64(timers_highlight()));
    }

    fn toast(&mut self, text: impl Into<String>, icon: Option<Icon>, tone: Tone, tx: &mut Tx) {
        self.settings_ui.push_toast(text, icon, tone);
        tx.request_poll();
    }

    // --- Preferences -----------------------------------------------------------------------

    /// Change one preference: shown at once, written to core in the background. If core refuses,
    /// the shown settings go back to core's.
    pub fn set_setting(&mut self, setting: Setting) {
        setting.apply(&mut self.board.settings);
        let Some(core) = self.core.clone() else {
            return;
        };
        let handle = self.handle.clone();
        let patch = setting.patch();
        let _ = rune::task::spawn("quickboard-settings", move || {
            if let Err(e) = core.update_settings(patch) {
                let current = core.settings();
                handle.update(move |s, _| {
                    s.status = Some(format!("Couldn't save that setting: {e}"));
                    if let Ok(settings) = current {
                        s.board.settings = settings;
                    }
                });
            }
        });
    }

    /// Launch at login, optimistically (SET-03 note): flips at once and flips back if the
    /// system refuses, with no toast.
    pub fn settings_set_login_item(&mut self, on: bool) {
        let before = self.launch_at_login;
        self.launch_at_login = Some(on);
        let handle = self.handle.clone();
        let spawned = rune::task::spawn("quickboard-login-item", move || {
            let result = rune::login_item::set_enabled(on);
            handle.update(move |s, _| match result {
                Ok(status) => s.launch_at_login = Some(status.is_enabled()),
                Err(_) => s.launch_at_login = before,
            });
        });
        if spawned.is_err() {
            self.launch_at_login = before;
        }
    }

    // --- Confirm ---------------------------------------------------------------------------

    fn ask(&mut self, confirm: Confirm) {
        self.settings_ui.confirm = Some(confirm);
    }

    /// The confirm dialog's answer.
    pub fn settings_answer(&mut self, ok: bool, tx: &mut Tx) {
        let Some(req) = self.settings_ui.confirm.take() else {
            return;
        };
        if !ok {
            return;
        }
        match req.action {
            ConfirmAction::ClearAll => self.settings_clear_now(tx),
            ConfirmAction::Import(path) => self.settings_import_now(path),
            ConfirmAction::ReplaceKey => self.settings_make_key(),
        }
    }

    // --- Export (SET-06, SET-09) -------------------------------------------------------------

    /// "Export…": the save dialog, then core writes the file.
    pub fn settings_export(&mut self, tx: &mut Tx) {
        if self.settings_ui.clearing || self.settings_ui.export.phase == Phase::Working {
            return;
        }
        let options = FileDialogOptions {
            title: "Export text items".into(),
            file_name: Some(copy::BACKUP_FILE.into()),
            ..Default::default()
        }
        .filter("JSON", &["json"]);
        tx.save_file(options, |s: &mut AppState, result, tx| match result {
            Ok(Some(path)) => s.settings_export_to(path),
            Ok(None) => {}
            Err(_) => s.toast(copy::SAVE_DIALOG_FAILED, None, Tone::Rose, tx),
        });
    }

    /// Write a backup to `path` (the save dialog's answer).
    pub fn settings_export_to(&mut self, path: PathBuf) {
        let Some(core) = self.core.clone() else {
            return;
        };
        self.settings_ui.export.phase = Phase::Working;
        let version = self.settings_ui.updater.version();
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-export", move || {
            let written = core.export_backup(&path, Some(&version));
            handle.update(move |s, tx| match written {
                Ok(n) => {
                    s.backup_done(false, n, tx);
                    s.toast(
                        format!("Exported {}", text_items(n)),
                        Some(Icon::Check),
                        Tone::Green,
                        tx,
                    );
                }
                Err(_) => {
                    s.settings_ui.export.phase = Phase::Idle;
                    s.toast(copy::EXPORTED_NONE, None, Tone::Rose, tx);
                }
            });
        });
    }

    fn backup_done(&mut self, import: bool, n: usize, tx: &mut Tx) {
        let b = if import {
            &mut self.settings_ui.import
        } else {
            &mut self.settings_ui.export
        };
        b.phase = Phase::Done;
        b.count = n;
        b.done_until = Some(tx.clock() + timers::BACKUP_DONE_TO_IDLE);
        tx.wake_after(std::time::Duration::from_secs_f64(
            timers::BACKUP_DONE_TO_IDLE,
        ));
    }

    // --- Import (SET-10) ---------------------------------------------------------------------

    /// "Import…": the file picker, a preview, a confirm, then core imports.
    pub fn settings_import(&mut self, tx: &mut Tx) {
        if self.settings_ui.clearing || self.settings_ui.import.phase == Phase::Working {
            return;
        }
        let options = FileDialogOptions {
            title: "Import backup".into(),
            ..Default::default()
        }
        .filter("JSON", &["json"]);
        tx.open_file(options, |s: &mut AppState, result, tx| match result {
            Ok(Some(path)) => s.settings_import_from(path),
            Ok(None) => {}
            Err(_) => s.toast(copy::PICKER_FAILED, None, Tone::Rose, tx),
        });
    }

    /// Preview `path` (the picker's answer) and ask before importing.
    pub fn settings_import_from(&mut self, path: PathBuf) {
        let Some(core) = self.core.clone() else {
            return;
        };
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-import-preview", move || {
            let preview = core.preview_backup(&path);
            handle.update(move |s, tx| match preview {
                Err(e) => {
                    let msg = if e.is_empty() {
                        copy::READ_FAILED.into()
                    } else {
                        e
                    };
                    s.toast(msg, None, Tone::Rose, tx);
                }
                Ok(p) if p.importable == 0 => {
                    let msg = if p.skipped > 0 {
                        format!(
                            "Nothing to import \u{2014} {} {}",
                            p.skipped,
                            if p.skipped == 1 {
                                "entry is a file or confidential item"
                            } else {
                                "entries are files or confidential items"
                            }
                        )
                    } else {
                        copy::NO_TEXT_ITEMS.into()
                    };
                    s.toast(msg, None, Tone::Rose, tx);
                }
                Ok(p) => {
                    let mut message = format!("Import {}?", text_items(p.importable));
                    if p.skipped > 0 {
                        message.push_str(&format!(
                            " {} {} will be skipped (files and confidential items).",
                            p.skipped,
                            if p.skipped == 1 { "entry" } else { "entries" }
                        ));
                    }
                    s.ask(Confirm {
                        title: "Import backup?".into(),
                        message,
                        confirm_label: "Import".into(),
                        danger: false,
                        action: ConfirmAction::Import(path),
                    });
                }
            });
        });
    }

    fn settings_import_now(&mut self, path: PathBuf) {
        let Some(core) = self.core.clone() else {
            return;
        };
        self.settings_ui.import.phase = Phase::Working;
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-import", move || {
            let imported = core.import_backup(&path);
            handle.update(move |s, tx| match imported {
                Ok(r) => {
                    s.backup_done(true, r.imported, tx);
                    let mut parts = vec![format!("Imported {}", text_items(r.imported))];
                    if r.duplicates > 0 {
                        parts.push(format!(
                            "{} duplicate{} skipped",
                            r.duplicates,
                            if r.duplicates == 1 { "" } else { "s" }
                        ));
                    }
                    if r.skipped > 0 {
                        parts.push(format!("{} not importable", r.skipped));
                    }
                    s.toast(parts.join(" \u{b7} "), Some(Icon::Check), Tone::Green, tx);
                }
                Err(_) => {
                    s.settings_ui.import.phase = Phase::Idle;
                    s.toast(copy::IMPORT_FAILED, None, Tone::Rose, tx);
                }
            });
        });
    }

    // --- Clear all data (SET-11) ---------------------------------------------------------------

    /// "Clear…": ask (danger), then delete every Item.
    pub fn settings_clear(&mut self) {
        if self.settings_ui.clearing || self.board.items.is_empty() {
            return;
        }
        self.ask(Confirm {
            title: "Clear all data?".into(),
            message: "Every item will be permanently deleted. This can't be undone.".into(),
            confirm_label: "Delete everything".into(),
            danger: true,
            action: ConfirmAction::ClearAll,
        });
    }

    fn settings_clear_now(&mut self, _tx: &mut Tx) {
        let Some(core) = self.core.clone() else {
            return;
        };
        self.settings_ui.clearing = true;
        let ids: Vec<String> = self.board.items.iter().map(|i| i.id.clone()).collect();
        let handle = self.handle.clone();
        let spawned = rune::task::spawn("quickboard-clear", move || {
            for id in &ids {
                // Best-effort, like v0.2.5: one failure doesn't stop the rest.
                let _ = core.delete_item(id);
            }
            handle.update(move |s, tx| {
                s.settings_ui.clearing = false;
                s.toast(copy::CLEARED, Some(Icon::Trash2), Tone::Rose, tx);
            });
        });
        if spawned.is_err() {
            self.settings_ui.clearing = false;
        }
    }

    // --- Recovery key (M1d) --------------------------------------------------------------------

    /// "Create…" / "Replace…": replacing asks first, since the old code stops working.
    pub fn settings_recovery_key(&mut self) {
        if self.settings_ui.key.working {
            return;
        }
        if self.board.recovery.created {
            self.ask(Confirm {
                title: "Replace your recovery key?".into(),
                message:
                    "Your current recovery key will stop working. You'll see the new one once."
                        .into(),
                confirm_label: "Replace".into(),
                danger: false,
                action: ConfirmAction::ReplaceKey,
            });
        } else {
            self.settings_make_key();
        }
    }

    /// Make a key: Touch ID, then core derives and stores it; the code shows once.
    fn settings_make_key(&mut self) {
        let Some(core) = self.core.clone() else {
            return;
        };
        self.settings_ui.key.working = true;
        let auth = self.launch.platform.authorizer.clone();
        let handle = self.handle.clone();
        let spawned = rune::task::spawn("quickboard-recovery-key", move || {
            let made = core.create_recovery_key(&*auth);
            handle.update(move |s, tx| {
                s.settings_ui.key.working = false;
                match made {
                    Ok(code) => {
                        s.settings_ui.key.code = Some(code);
                        s.settings_ui.key.ticked = false;
                    }
                    Err(e) if crate::summon::is_auth_cancel(&e) => {}
                    Err(e) => {
                        let auth_failed = e.starts_with("biometric")
                            || e.to_ascii_lowercase().contains("authenticat")
                            || e.to_ascii_lowercase().contains("unlock");
                        let msg = if auth_failed {
                            copy::AUTH_FAILED
                        } else {
                            copy::KEY_FAILED
                        };
                        s.toast(msg, None, Tone::Rose, tx);
                    }
                }
            });
        });
        if spawned.is_err() {
            self.settings_ui.key.working = false;
        }
    }

    /// "I've saved my recovery key…": the tick belongs to the code on screen.
    pub fn settings_key_tick(&mut self) {
        self.settings_ui.key.ticked = !self.settings_ui.key.ticked;
    }

    /// "Not now": close without confirming; Settings then says the key isn't confirmed.
    pub fn settings_key_close(&mut self) {
        self.settings_ui.key.code = None;
        self.settings_ui.key.ticked = false;
    }

    /// "Done": record that the code was saved.
    pub fn settings_key_done(&mut self) {
        let k = &self.settings_ui.key;
        if k.code.is_none() || !k.ticked || k.confirming {
            return;
        }
        let Some(core) = self.core.clone() else {
            return;
        };
        self.settings_ui.key.confirming = true;
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-recovery-confirm", move || {
            let confirmed = core.confirm_recovery_key();
            handle.update(move |s, tx| {
                s.settings_ui.key.confirming = false;
                match confirmed {
                    Ok(status) => {
                        s.board.recovery = status;
                        s.settings_key_close();
                        s.toast(copy::KEY_SAVED, Some(Icon::Check), Tone::Green, tx);
                    }
                    Err(_) => s.toast(copy::KEY_RECORD_FAILED, None, Tone::Rose, tx),
                }
            });
        });
    }

    // --- Updates (SET-12) ----------------------------------------------------------------------

    /// "Check for updates".
    pub fn settings_check_updates(&mut self) {
        if self.settings_ui.update == UpdateState::Checking {
            return;
        }
        self.settings_ui.update = UpdateState::Checking;
        let updater = Arc::clone(&self.settings_ui.updater);
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-update-check", move || {
            let found = updater.check();
            handle.update(move |s, _| {
                s.settings_ui.update = match found {
                    Ok(UpdateCheck::UpToDate) => UpdateState::UpToDate,
                    Ok(UpdateCheck::Available { version }) => UpdateState::Available { version },
                    Err(e) => UpdateState::Error(e),
                }
            });
        });
    }

    // --- Timers --------------------------------------------------------------------------------

    /// Settings' timers: toasts, backup Done → Idle, the row tint. True when something changed.
    pub fn settings_poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let ui = &mut self.settings_ui;
        let mut changed = false;
        for t in &mut ui.toasts {
            if t.until.is_none() {
                t.until = Some(now + timers::TOAST_DISMISS);
                tx.wake_at(now + timers::TOAST_DISMISS);
            }
        }
        let before = ui.toasts.len();
        ui.toasts.retain(|t| t.until.is_none_or(|u| now < u));
        changed |= ui.toasts.len() != before;
        for b in [&mut ui.export, &mut ui.import] {
            if let Some(until) = b.done_until {
                if now >= until {
                    b.done_until = None;
                    b.phase = Phase::Idle;
                    changed = true;
                } else {
                    tx.wake_at(until);
                }
            }
        }
        if let Some(until) = ui.highlight_until {
            if now >= until {
                ui.highlight_until = None;
                changed = true;
            }
        }
        changed
    }

    /// Every M6 timer (Settings, onboarding, recovery screen), from the app's poll.
    pub fn m6_poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let settings = self.settings_poll(now, tx);
        let onboarding = self.onboarding_poll(now, tx);
        let recovery = self.recovery_poll(now, tx);
        settings || onboarding || recovery
    }
}

fn timers_highlight() -> f64 {
    quickboard_theme::settings::HIGHLIGHT_HOLD
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_apply_and_patch_agree() {
        let mut s = quickboard_core::Settings::default();
        for setting in [
            Setting::ConfirmDelete(false),
            Setting::DefaultEnvironment(Some("Work".into())),
            Setting::ReduceMotion(true),
            Setting::Density(Density::Compact),
            Setting::AutoHideSeconds(60),
            Setting::LockOnBlur(false),
            Setting::SoundEffects(false),
            Setting::ClipboardHistory(true),
        ] {
            setting.apply(&mut s);
            assert!(format!("{:?}", setting.patch()).contains("Some("));
        }
        assert!(!s.confirm_delete && s.reduce_motion && s.clipboard_history);
        assert_eq!(s.auto_hide_seconds, 60);
        assert_eq!(text_items(1), "1 text item");
        assert_eq!(text_items(3), "3 text items");
    }
}
