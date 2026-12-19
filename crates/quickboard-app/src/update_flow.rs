//! The app's side of updating: a quiet check once core opens, "Update now" on the board's
//! banner and "Install & restart" in Settings, both through [`crate::launch::Launch::updater`]
//! (the Rune updater in production). Also the production app's one-time cutover from the Tauri
//! app ([`crate::cutover`]), which starts at the same moment.
//!
//! The banner ([`crate::board::Update`]) and Settings' Updates section
//! ([`crate::settings::updates::UpdateState`]) show the same updater: a found version shows in
//! both. Everything that can block runs on a Rune task and lands through `AppHandle::update`.

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

use quickboard_core::FlagsPatch;
use rune::Tx;

use crate::board::Update;
use crate::settings::updates::{Installed, UpdateCheck, UpdateState};
use crate::state::AppState;
use crate::ui::toast::Tone;

impl AppState {
    /// Once core is open: the launch's quiet update check and the Tauri cutover, if this run
    /// does them.
    pub fn after_core_ready(&mut self) {
        if self.launch.check_updates_at_launch && !self.update_checked_at_launch {
            self.update_checked_at_launch = true;
            self.check_for_update_quietly();
        }
        self.start_cutover();
    }

    /// Check without telling anyone unless there's an update: then the banner offers it.
    pub fn check_for_update_quietly(&mut self) {
        let updater = Arc::clone(&self.settings_ui.updater);
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-update-check", move || {
            if let Ok(UpdateCheck::Available { version }) = updater.check() {
                handle.update(move |s, _| s.update_found(version));
            }
        });
    }

    /// A check (quiet or Settings') found `version`.
    pub fn update_found(&mut self, version: String) {
        if matches!(self.ui.update, Update::Downloading(..) | Update::Ready) {
            return;
        }
        if self.ui.update != Update::Available(version.clone()) {
            self.ui.update_dismissed = false;
        }
        self.ui.update = Update::Available(version.clone());
        self.settings_ui.update = UpdateState::Available { version };
    }

    /// The version a press would install: the banner's, else Settings'.
    fn update_on_offer(&self) -> Option<String> {
        match (&self.ui.update, &self.settings_ui.update) {
            (Update::Available(v), _) | (_, UpdateState::Available { version: v }) => {
                Some(v.clone())
            }
            _ => None,
        }
    }

    /// "Update now" / "Install & restart": download, verify and hand over the update, showing
    /// progress in the banner; then quit so the installer relaunches the new version.
    pub fn install_update(&mut self) {
        if matches!(self.ui.update, Update::Downloading(..) | Update::Ready) {
            return;
        }
        let Some(version) = self.update_on_offer() else {
            return;
        };
        self.ui.update = Update::Downloading(version.clone(), 0.0);
        self.ui.update_dismissed = false;
        let updater = Arc::clone(&self.settings_ui.updater);
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-update-install", move || {
            let shown = AtomicI32::new(-1);
            let progress_handle = handle.clone();
            let progress = move |p: f32| {
                let percent = (p.clamp(0.0, 1.0) * 100.0).round() as i32;
                if shown.swap(percent, Ordering::Relaxed) != percent {
                    progress_handle.update(move |s, _| {
                        if let Update::Downloading(_, at) = &mut s.ui.update {
                            *at = percent as f32 / 100.0;
                        }
                    });
                }
            };
            let result = updater.install(&progress);
            handle.update(move |s, tx| s.update_installed(version, result, tx));
        });
    }

    fn update_installed(
        &mut self,
        version: String,
        result: Result<Installed, String>,
        tx: &mut Tx,
    ) {
        match result {
            Ok(Installed::Relaunch) => {
                self.ui.update = Update::Ready;
                // The installer waits for this process to exit, swaps the app and relaunches.
                self.handle.quit();
            }
            Ok(Installed::NextLaunch) => self.ui.update = Update::RestartRequired,
            Err(e) => {
                self.ui.update = Update::Available(version);
                self.toast(
                    format!("Couldn't install the update \u{2014} {e}"),
                    None,
                    Tone::Rose,
                    tx,
                );
            }
        }
    }

    /// The production app's first launches after the Tauri app: move its login item and sweep
    /// its WebKit leftovers, until core's `tauri_cutover` flag says it's done.
    fn start_cutover(&mut self) {
        let identity = self.launch.identity;
        let (Some(home), Some(core)) = (self.launch.cutover_home.clone(), self.core.clone()) else {
            return;
        };
        if !identity.replaces_tauri || self.board.flags.tauri_cutover || self.cutover_started {
            return;
        }
        self.cutover_started = true;
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-cutover", move || {
            let imported = core.legacy_import_done().unwrap_or(false);
            let login = crate::cutover::SystemLoginItems(identity);
            let outcome = crate::cutover::run(&home, identity.bundle_id, imported, &login);
            if let crate::cutover::LoginMove::Failed(e) = &outcome.login {
                eprintln!("quickboard: moving the Tauri login item: {e}");
            }
            for e in &outcome.sweep.errors {
                eprintln!("quickboard: {e}");
            }
            if let Some(store) = &outcome.sweep.kept_store {
                eprintln!(
                    "quickboard: kept {}: the Tauri app's localStorage was never imported",
                    store.display()
                );
            }
            if outcome.done() {
                let _ = core.update_flags(FlagsPatch {
                    tauri_cutover: Some(true),
                    ..Default::default()
                });
            }
            let moved = outcome.login == crate::cutover::LoginMove::Moved;
            handle.update(move |s, _| {
                s.cutover = Some(outcome);
                if moved {
                    s.read_launch_at_login();
                }
            });
        });
    }
}
