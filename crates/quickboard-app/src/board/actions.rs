//! The board's actions that go through core: copy, pin, delete, reveal, the sheet's submit, the
//! environment and folder editors, the profile, the cropper, backups and drag-out. Each runs core
//! on a Rune task (core may wait for Touch ID) and lands back with `AppHandle::update`; the board
//! itself refreshes from core's change events, never from these replies.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine as _;
use quickboard_core::appearance::{AppearancePatch, OwnerKind};
use quickboard_core::platform::{AuthError, Authorizer};
use quickboard_core::{Core, FlagsPatch, Kind, ProfilePatch, UNCATEGORIZED};
use quickboard_theme::board as t;
use quickboard_theme::{Icon, TintName};
use rune::{DragItem, FileDialogOptions, Tx};

use super::data::{self, ContentType};
use super::{Confirm, ConfirmAction, CropTarget, Cropper, Timer};
use crate::state::AppState;
use crate::summon::is_auth_cancel;
use crate::ui::toast::Tone;

/// `AUTH_FAIL_MESSAGE`.
pub const AUTH_FAIL: &str = "Couldn't unlock. Try again";

/// Refuses every prompt: for reads of non-Confidential Items, which never ask.
pub struct NoPrompt;

impl Authorizer for NoPrompt {
    fn authorize(&self, _reason: &str) -> Result<(), AuthError> {
        Err(AuthError("this read never prompts".into()))
    }
}

/// Where a copy came from: what changes when it lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyFrom {
    /// A row's copy button: the row says "Copied to clipboard".
    Row,
    /// The detail modal's Copy: the button says "Copied".
    Detail,
    /// ⌘K Enter: the palette closes; a failed unlock keeps it open.
    Palette,
}

/// The image types the pickers offer (`ImageCropper` callers).
const IMAGE_EXT: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "heic"];

/// The bytes of a `data:` URL.
pub fn data_url_bytes(url: &str) -> Option<Vec<u8>> {
    let (_, b64) = url.split_once(',')?;
    base64::engine::general_purpose::STANDARD.decode(b64).ok()
}

impl AppState {
    fn spawn_core(
        &self,
        name: &'static str,
        work: impl FnOnce(
                &Core,
                &crate::platform::Platform,
            ) -> Box<dyn FnOnce(&mut AppState, &mut Tx) + Send>
            + Send
            + 'static,
    ) -> bool {
        let Some(core) = self.core.clone() else {
            return false;
        };
        let platform = self.launch.platform.clone();
        let handle = self.handle.clone();
        rune::task::spawn(name, move || {
            let land = work(&core, &platform);
            // The user's action caused this, so it animates (Rune applies task commits at once).
            handle.update(move |s, tx| {
                tx.animated();
                land(s, tx)
            });
        })
        .is_ok()
    }

    // --- Values ----------------------------------------------------------------------------------

    pub(super) fn load_detail_value(&mut self, id: String) {
        self.spawn_core("quickboard-detail-value", move |core, _| {
            let v = core.get_text_value(&id, &NoPrompt).ok();
            Box::new(move |s, _| {
                if let Some(d) = &mut s.ui.detail {
                    if d.id == id {
                        d.value = v;
                    }
                }
            })
        });
    }

    /// The sheet's value when editing a text Item (Touch ID first if it's Confidential).
    pub(super) fn load_sheet_value(&mut self, id: String) {
        self.spawn_core("quickboard-sheet-value", move |core, p| {
            let v = core.get_text_value(&id, &*p.authorizer);
            Box::new(move |s, _| {
                if let Some(sheet) = &mut s.ui.sheet {
                    if sheet.edit.as_deref() == Some(id.as_str()) {
                        if let Ok(v) = v {
                            sheet.value.replace_text(&v);
                        }
                    }
                }
            })
        });
    }

    // --- Copy, pin, delete (ItemRow, DetailModal, use-copy.ts) -----------------------------------

    /// Copy a text Item through core (gated) and record a use, so it leads "most recent".
    pub fn copy_item(&mut self, id: &str, from: CopyFrom) {
        let id = id.to_owned();
        self.spawn_core("quickboard-board-copy", move |core, p| {
            let res = core.copy_item(&id, &*p.authorizer, &*p.pasteboard);
            Box::new(move |s, tx| s.copy_landed(id, from, res, tx))
        });
    }

    fn copy_landed(&mut self, id: String, from: CopyFrom, res: Result<(), String>, tx: &mut Tx) {
        match res {
            Ok(()) => {
                match from {
                    CopyFrom::Row => {
                        self.ui.copied = Some((id, Timer::new(t::row::COPIED_SECONDS)));
                    }
                    CopyFrom::Detail => {
                        if let Some(d) = &mut self.ui.detail {
                            d.copied = Some(Timer::new(t::row::COPIED_SECONDS));
                        }
                    }
                    CopyFrom::Palette => self.ui.palette = None,
                }
                self.toast("Copied to clipboard", Some(Icon::Check), Tone::Green, tx);
            }
            // A deliberate Touch ID cancel stays quiet (the palette closes as usual).
            Err(e) if is_auth_cancel(&e) => {
                if from == CopyFrom::Palette {
                    self.ui.palette = None;
                }
            }
            Err(_) => self.toast(AUTH_FAIL, Some(Icon::Fingerprint), Tone::Rose, tx),
        }
        tx.request_poll();
    }

    /// The star: pin or unpin, with its toast (`FavoriteButton`).
    pub fn toggle_pin(&mut self, id: &str, tx: &mut Tx) {
        let Some(pinned) = self
            .board
            .items
            .iter()
            .find(|i| i.id == id)
            .map(|i| i.pinned)
        else {
            return;
        };
        if pinned {
            self.toast(
                "Removed from favorites",
                Some(Icon::Star),
                Tone::Default,
                tx,
            );
        } else {
            self.toast("Pinned to favorites", Some(Icon::Star), Tone::Gold, tx);
            // BRD-51/52: sparks at the star and confetti from where it was clicked.
            let n = self.ui.sparks.as_ref().map_or(0, |(_, n)| *n) + 1;
            self.ui.sparks = Some((id.to_owned(), n));
            let reduced = self.motion().reduce;
            let (x, y) = self.pointer;
            self.confetti.fire(x, y, 0.0, reduced, tx);
        }
        let id = id.to_owned();
        self.spawn_core("quickboard-pin", move |core, _| {
            let _ = core.set_pinned(&id, !pinned);
            Box::new(|_, _| {})
        });
    }

    /// Delete from the detail modal, asking first when Settings say so.
    pub fn delete_item(&mut self, id: &str) {
        let Some(item) = self.board.items.iter().find(|i| i.id == id) else {
            return;
        };
        let action = ConfirmAction::DeleteItem(id.to_owned());
        if self.board.settings.confirm_delete {
            let message = format!(
                "\u{201c}{}\u{201d} will be permanently removed.",
                item.label
            );
            self.ask_confirm(Confirm {
                title: "Delete this item?".into(),
                message,
                confirm_label: "Delete".into(),
                danger: true,
                action,
            });
        } else {
            self.run_confirmed(action);
        }
    }

    /// The confirm dialog's confirm button.
    pub fn confirm(&mut self) {
        if let Some(c) = self.ui.confirm.take() {
            self.run_confirmed(c.action);
        }
    }

    fn run_confirmed(&mut self, action: ConfirmAction) {
        match action {
            ConfirmAction::DeleteItem(id) => {
                self.spawn_core("quickboard-delete", move |core, _| {
                    let res = core.delete_item(&id);
                    Box::new(move |s, tx| {
                        if res.is_ok() {
                            if s.ui.detail.as_ref().is_some_and(|d| d.id == id) {
                                s.ui.detail = None;
                            }
                            s.toast("Item deleted", Some(Icon::Trash2), Tone::Rose, tx);
                        }
                    })
                });
            }
            ConfirmAction::DeleteFolder(name) => {
                let ids = data::category_ids(self, &name);
                self.ui.folder = None;
                self.spawn_core("quickboard-folder-delete", move |core, _| {
                    let res = core.delete_categories(&ids);
                    Box::new(move |s, tx| {
                        if res.is_ok() {
                            if s.ui.category.as_deref() == Some(name.as_str()) {
                                s.close_folder();
                            }
                            s.toast(
                                "Folder deleted — items moved to Uncategorized",
                                Some(Icon::Trash2),
                                Tone::Rose,
                                tx,
                            );
                        }
                    })
                });
            }
            ConfirmAction::DeleteEnvironment(id, name, target) => {
                if let Some(m) = &mut self.ui.env_modal {
                    m.busy = true;
                }
                self.spawn_core("quickboard-env-delete", move |core, _| {
                    let res = core.delete_environment(&id, &target);
                    Box::new(move |s, tx| {
                        if let Some(m) = &mut s.ui.env_modal {
                            m.busy = false;
                        }
                        match res {
                            Ok(()) => {
                                if s.ui.env.as_deref() == Some(id.as_str()) {
                                    s.go_env(None);
                                }
                                s.ui.env_modal = None;
                                let msg = format!("\u{201c}{name}\u{201d} deleted");
                                s.toast(msg, Some(Icon::Trash2), Tone::Rose, tx);
                            }
                            Err(e) => s.toast(e, None, Tone::Rose, tx),
                        }
                    })
                });
            }
        }
    }

    /// Touch ID to reveal, or hide again (`use-reveal.ts`): shown for Settings' auto-hide time.
    pub fn toggle_reveal(&mut self) {
        let Some(d) = &mut self.ui.detail else {
            return;
        };
        if d.revealed.is_some() {
            d.revealed = None;
            d.reveal_timer = None;
            return;
        }
        if d.busy {
            return;
        }
        d.busy = true;
        let id = d.id.clone();
        let seconds = self.board.settings.auto_hide_seconds.max(1) as f64;
        self.spawn_core("quickboard-reveal", move |core, p| {
            let res = core.get_text_value(&id, &*p.authorizer);
            Box::new(move |s, tx| {
                let Some(d) = &mut s.ui.detail else {
                    return;
                };
                if d.id != id {
                    return;
                }
                d.busy = false;
                match res {
                    Ok(v) => {
                        d.revealed = Some(v);
                        d.reveal_timer = Some(Timer::new(seconds));
                        tx.request_poll();
                    }
                    Err(e) if is_auth_cancel(&e) => {}
                    Err(_) => s.toast(AUTH_FAIL, Some(Icon::Fingerprint), Tone::Rose, tx),
                }
            })
        });
    }

    /// The window lost focus: hide a revealed secret when Settings say so (`lockOnBlur`).
    pub fn board_blurred(&mut self) {
        if self.board.settings.lock_on_blur {
            if let Some(d) = &mut self.ui.detail {
                d.revealed = None;
                d.reveal_timer = None;
            }
        }
    }

    /// The Customize popover: tint, icon, or move to another Environment.
    pub fn dress_item(&mut self, id: &str, patch: AppearancePatch) {
        let id = id.to_owned();
        self.spawn_core("quickboard-dress", move |core, _| {
            let _ = core.set_appearance(OwnerKind::Item, &id, &patch);
            Box::new(|_, _| {})
        });
    }

    pub fn move_item(&mut self, id: &str, environment: &str) {
        let (id, env) = (id.to_owned(), environment.to_owned());
        self.spawn_core("quickboard-move", move |core, _| {
            let _ = core.set_environment(&id, &env);
            Box::new(|_, _| {})
        });
    }

    // --- The sheet (NewItemSheet.tsx) --------------------------------------------------------------

    /// Whether the sheet can submit (`canSubmit`).
    pub fn sheet_can_submit(&self) -> bool {
        let Some(sh) = &self.ui.sheet else {
            return false;
        };
        let filled = |e: &rune::TextEdit| !e.text.trim().is_empty();
        filled(&sh.label)
            && filled(&sh.category)
            && filled(&sh.environment)
            && if sh.kind.is_text() {
                filled(&sh.value)
            } else {
                sh.edit.is_some() || sh.file.is_some()
            }
    }

    /// "Choose a file…": the native open panel.
    pub fn pick_sheet_file(&mut self, tx: &mut Tx) {
        tx.open_file(FileDialogOptions::new(), |s: &mut AppState, res, _tx| {
            if let (Ok(Some(path)), Some(sheet)) = (res, &mut s.ui.sheet) {
                if sheet.label.text.trim().is_empty() {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        sheet.label.replace_text(name);
                    }
                }
                sheet.file = Some(path);
            }
        });
    }

    /// "Add to board" / "Save changes".
    pub fn submit_sheet(&mut self) {
        if !self.sheet_can_submit() {
            return;
        }
        let Some(sh) = &mut self.ui.sheet else {
            return;
        };
        if sh.busy || sh.done.is_some() {
            return;
        }
        sh.busy = true;
        let edit = sh.edit.clone();
        let kind = sh.kind;
        let label = sh.label.text.trim().to_owned();
        let category = sh.category.text.trim().to_owned();
        let environment = sh.environment.text.trim().to_owned();
        let confidential = sh.confidential;
        let value = sh.value.text.clone();
        let file = sh.file.clone();
        let tint = sh.tint;
        self.spawn_core("quickboard-sheet-submit", move |core, p| {
            let res = (|| -> Result<Option<String>, String> {
                let id = match &edit {
                    Some(id) => {
                        let v = kind.is_text().then_some(value.as_str());
                        core.update_item(
                            id,
                            &label,
                            &category,
                            &environment,
                            confidential,
                            v,
                            &*p.authorizer,
                        )?;
                        None
                    }
                    None if kind.is_text() => Some(core.add_text_item(
                        &label,
                        &category,
                        &environment,
                        confidential,
                        &value,
                    )?),
                    None => {
                        let path = file.as_ref().ok_or("no file chosen")?;
                        Some(core.add_file_item(
                            &label,
                            &category,
                            &environment,
                            confidential,
                            &path.to_string_lossy(),
                        )?)
                    }
                };
                let target = id.clone().or(edit.clone()).unwrap_or_default();
                let patch = AppearancePatch {
                    content_type: Some(Some(kind.key().to_owned())),
                    tint: tint.map(|t| Some(t.key().to_owned())),
                    ..AppearancePatch::default()
                };
                core.set_appearance(OwnerKind::Item, &target, &patch)?;
                Ok(id)
            })();
            Box::new(move |s, tx| s.sheet_landed(edit.is_some(), res, tx))
        });
    }

    fn sheet_landed(&mut self, editing: bool, res: Result<Option<String>, String>, tx: &mut Tx) {
        let Some(sh) = &mut self.ui.sheet else {
            return;
        };
        sh.busy = false;
        match res {
            Ok(new_id) => {
                sh.done = Some(Timer::new(0.48));
                if let Some(id) = new_id {
                    if !self.ui_reduced() {
                        self.ui.minted = Some((id, Timer::new(1.5)));
                    }
                }
                let (msg, icon) = if editing {
                    ("Changes saved", Icon::Check)
                } else {
                    ("Added to your board", Icon::Sparkles)
                };
                self.toast(msg, Some(icon), Tone::Green, tx);
            }
            // Editing a Confidential Item asks for Touch ID; a cancel keeps the sheet open quietly.
            Err(e) if is_auth_cancel(&e) => {}
            Err(e) => {
                let auth = e.starts_with("biometric") || e.contains("Authentication");
                let msg = if auth {
                    AUTH_FAIL
                } else if editing {
                    "Couldn't save changes"
                } else {
                    "Couldn't add that"
                };
                let icon = auth.then_some(Icon::Fingerprint);
                self.status = Some(e);
                self.toast(msg, icon, Tone::Rose, tx);
            }
        }
        tx.request_poll();
    }

    fn ui_reduced(&self) -> bool {
        self.board.settings.reduce_motion
    }

    // --- Environments (NewEnvironmentModal.tsx) -----------------------------------------------------

    /// The name is taken by another Environment (ignoring case).
    pub fn env_name_taken(&self) -> bool {
        let Some(m) = &self.ui.env_modal else {
            return false;
        };
        let name = m.name.text.trim().to_lowercase();
        self.board.environments.iter().any(|e| {
            e.name.to_lowercase() == name && m.edit.as_ref().is_none_or(|(id, _)| &e.id != id)
        })
    }

    pub fn save_env(&mut self) {
        let taken = self.env_name_taken();
        let Some(m) = &mut self.ui.env_modal else {
            return;
        };
        let name = m.name.text.trim().to_owned();
        if name.is_empty() || taken || m.busy {
            return;
        }
        m.busy = true;
        let edit = m.edit.clone();
        let patch = AppearancePatch {
            icon: Some(Some(m.icon.to_owned())),
            tint: Some(Some(m.tint.key().to_owned())),
            ..AppearancePatch::default()
        };
        self.spawn_core("quickboard-env-save", move |core, _| {
            let res = (|| -> Result<String, String> {
                let id = match &edit {
                    Some((id, old)) => {
                        if *old != name {
                            core.rename_environment(id, &name)?;
                        }
                        id.clone()
                    }
                    None => core.create_environment(&name)?,
                };
                core.set_appearance(OwnerKind::Environment, &id, &patch)?;
                Ok(id)
            })();
            Box::new(move |s, tx| {
                if let Some(m) = &mut s.ui.env_modal {
                    m.busy = false;
                }
                match res {
                    Ok(id) => {
                        s.ui.env_modal = None;
                        let msg = if edit.is_some() {
                            format!("\u{201c}{name}\u{201d} updated")
                        } else {
                            s.go_env(Some(id));
                            format!("\u{201c}{name}\u{201d} environment created")
                        };
                        s.toast(msg, Some(Icon::Check), Tone::Green, tx);
                    }
                    Err(e) => s.toast(e, None, Tone::Rose, tx),
                }
            })
        });
    }

    /// "Delete environment": always confirms; its Items move to Personal (or the first other).
    pub fn delete_env(&mut self) {
        let Some((id, name)) = self.ui.env_modal.as_ref().and_then(|m| m.edit.clone()) else {
            return;
        };
        let count = self
            .board
            .items
            .iter()
            .filter(|i| i.environment_id == id)
            .count();
        let others: Vec<&str> = self
            .board
            .environments
            .iter()
            .filter(|e| e.id != id)
            .map(|e| e.name.as_str())
            .collect();
        let target = if others.contains(&"Personal") {
            "Personal".to_owned()
        } else {
            others.first().copied().unwrap_or("Personal").to_owned()
        };
        let message = if count > 0 {
            format!(
                "Its {count} item{} will move to \u{201c}{target}\u{201d}.",
                if count == 1 { "" } else { "s" }
            )
        } else {
            "This environment is empty.".to_owned()
        };
        self.ask_confirm(Confirm {
            title: format!("Delete \u{201c}{name}\u{201d}?"),
            message,
            confirm_label: "Delete".into(),
            danger: true,
            action: ConfirmAction::DeleteEnvironment(id, name, target),
        });
    }

    // --- Folders (FolderEditor.tsx) ---------------------------------------------------------------

    /// Dress the folder being edited, live: every Category it stands for.
    pub fn dress_folder(&mut self, patch: AppearancePatch) {
        let Some(f) = &self.ui.folder else {
            return;
        };
        let ids = data::category_ids(self, &f.name);
        self.spawn_core("quickboard-folder-dress", move |core, _| {
            for id in &ids {
                let _ = core.set_appearance(OwnerKind::Category, id, &patch);
            }
            Box::new(|_, _| {})
        });
    }

    /// Set or clear the folder's cover image (a cropped `data:` URL).
    pub fn set_folder_cover(&mut self, name: &str, data_url: Option<String>) {
        let ids = data::category_ids(self, name);
        self.spawn_core("quickboard-folder-cover", move |core, _| {
            for id in &ids {
                let _ = core.set_cover(OwnerKind::Category, id, data_url.as_deref());
            }
            Box::new(|_, _| {})
        });
    }

    /// "Save changes": rename if the name changed, then close.
    pub fn save_folder(&mut self) {
        let Some(f) = &mut self.ui.folder else {
            return;
        };
        let next = f.input.text.trim().to_owned();
        if next.is_empty() || next == f.name {
            self.ui.folder = None;
            return;
        }
        if f.busy {
            return;
        }
        f.busy = true;
        let old = f.name.clone();
        let ids = data::category_ids(self, &old);
        self.spawn_core("quickboard-folder-rename", move |core, _| {
            let res = core.rename_categories(&ids, &next);
            Box::new(move |s, tx| {
                s.ui.folder = None;
                if res.is_ok() {
                    if s.ui.category.as_deref() == Some(old.as_str()) {
                        s.ui.category = Some(next);
                    }
                    s.toast("Folder renamed", Some(Icon::Check), Tone::Green, tx);
                }
            })
        });
    }

    pub fn delete_folder(&mut self) {
        let Some(name) = self.ui.folder.as_ref().map(|f| f.name.clone()) else {
            return;
        };
        let action = ConfirmAction::DeleteFolder(name.clone());
        if self.board.settings.confirm_delete {
            self.ask_confirm(Confirm {
                title: "Delete this folder?".into(),
                message: format!("Items in \u{201c}{name}\u{201d} will move to {UNCATEGORIZED}."),
                confirm_label: "Delete".into(),
                danger: true,
                action,
            });
        } else {
            self.run_confirmed(action);
        }
    }

    // --- Profile (ProfileEditor.tsx) --------------------------------------------------------------

    pub fn save_profile(&mut self, tx: &mut Tx) {
        let Some(p) = self.ui.profile.take() else {
            return;
        };
        let name = p.name.text.trim();
        let status = p.status.text.trim();
        let patch = ProfilePatch {
            name: Some(if name.is_empty() {
                "you".into()
            } else {
                name.to_owned()
            }),
            tint: Some(p.tint.key().to_owned()),
            photo: Some(p.photo.clone()),
            status: Some((!status.is_empty()).then(|| status.to_owned())),
            ..ProfilePatch::default()
        };
        self.toast("Profile updated", Some(Icon::Check), Tone::Green, tx);
        self.spawn_core("quickboard-profile", move |core, _| {
            let _ = core.update_profile(patch);
            Box::new(|_, _| {})
        });
    }

    // --- Pictures: pick, crop (ImageCropper.tsx) ----------------------------------------------------

    /// "Choose image" / "Choose photo": the open panel, then the cropper.
    pub fn pick_image(&mut self, target: CropTarget, tx: &mut Tx) {
        let options = FileDialogOptions::new().filter("Image", &IMAGE_EXT);
        tx.open_file(options, move |s: &mut AppState, res, _tx| {
            if let Ok(Some(path)) = res {
                s.open_cropper(target.clone(), path);
            }
        });
    }

    /// Decode `path` off the UI thread and open the cropper on it.
    pub fn open_cropper(&mut self, target: CropTarget, path: PathBuf) {
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-crop-decode", move || {
            let decoded = std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|bytes| {
                    rune::image::raster_rgba_contain(&bytes, 2048, 2048, Default::default())
                        .map_err(|e| e.to_string())
                });
            handle.update(move |s, tx| {
                // The picked file decodes off the UI thread; the cropper still opens on its
                // spring (SHT-40).
                tx.animated();
                match decoded {
                    Ok((w, h, rgba)) => s.show_cropper(target, w, h, rgba),
                    Err(e) => s.toast(
                        format!("Couldn't open that image: {e}"),
                        None,
                        Tone::Rose,
                        tx,
                    ),
                }
            });
        });
    }

    /// Open the cropper on decoded RGBA pixels.
    pub fn show_cropper(&mut self, target: CropTarget, w: u32, h: u32, rgba: Vec<u8>) {
        let rgba: Arc<[u8]> = rgba.into();
        let (aspect, round) = match target {
            CropTarget::Folder(_) => (t::cropper::FOLDER_ASPECT, false),
            CropTarget::Avatar => (t::cropper::AVATAR_ASPECT, true),
        };
        let image = self.ui.covers.rgba(w, h, rgba.clone());
        self.ui.cropper = Some(Cropper {
            target,
            rgba,
            w,
            h,
            image,
            aspect,
            round,
            zoom: 1.0,
            pan: (0.0, 0.0),
            drag_from: None,
            busy: false,
        });
    }

    /// "Use image": crop, scale to at most 640 px, encode JPEG (quality 82), hand it on.
    pub fn use_crop(&mut self, stage: (f32, f32)) {
        let Some(c) = &mut self.ui.cropper else {
            return;
        };
        if c.busy {
            return;
        }
        c.busy = true;
        let geo = crop_geometry(c, stage);
        let (rgba, w, h, target) = (c.rgba.clone(), c.w, c.h, c.target.clone());
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-crop", move || {
            let url = crop_jpeg(&rgba, w, h, geo.source_rect());
            handle.update(move |s, tx| {
                // "Use image" closes the cropper on its exit, from the crop task.
                tx.animated();
                s.ui.cropper = None;
                match url {
                    Ok(url) => match target {
                        CropTarget::Folder(name) => s.set_folder_cover(&name, Some(url)),
                        CropTarget::Avatar => {
                            if let Some(p) = &mut s.ui.profile {
                                p.photo = Some(url);
                            }
                        }
                    },
                    Err(e) => s.toast(format!("Couldn't crop: {e}"), None, Tone::Rose, tx),
                }
            });
        });
    }

    // --- The Tray button and notices ----------------------------------------------------------------

    /// The board's Tray button: show the Tray; the first use ends the pulse.
    pub fn board_show_tray(&mut self) {
        if self.ui.tray_pulse == Some(true) {
            self.ui.tray_pulse = Some(false);
            self.spawn_core("quickboard-flag", |core, _| {
                let _ = core.update_flags(FlagsPatch {
                    tray_seen: Some(true),
                    ..FlagsPatch::default()
                });
                Box::new(|_, _| {})
            });
        }
        if !self.tray_open {
            self.show_tray(None);
        }
    }

    /// The recovery-key nudge: dismissed for good either way.
    pub fn recovery_nudged(&mut self) {
        self.spawn_core("quickboard-flag", |core, _| {
            let _ = core.update_flags(FlagsPatch {
                recovery_nudged: Some(true),
                ..FlagsPatch::default()
            });
            Box::new(|_, _| {})
        });
    }

    // --- Backups (Settings → Data & Backup; M6 wires the buttons) --------------------------------

    /// Export every Item to `path` (core writes the backup), with a toast.
    pub fn export_backup_to(&mut self, path: PathBuf) {
        self.spawn_core("quickboard-export", move |core, _| {
            let res = core.export_backup(&path, Some(env!("CARGO_PKG_VERSION")));
            Box::new(move |s, tx| match res {
                Ok(n) => s.toast(
                    format!("Exported {}", data::plural(n, "item", "items")),
                    Some(Icon::Check),
                    Tone::Green,
                    tx,
                ),
                Err(e) => s.toast(format!("Couldn't export: {e}"), None, Tone::Rose, tx),
            })
        });
    }

    /// Import a backup from `path` (core adds what isn't there), with a toast.
    pub fn import_backup_from(&mut self, path: PathBuf) {
        self.spawn_core("quickboard-import", move |core, _| {
            let res = core.import_backup(&path);
            Box::new(move |s, tx| match res {
                Ok(r) => s.toast(
                    format!("Imported {}", data::plural(r.imported, "item", "items")),
                    Some(Icon::Check),
                    Tone::Green,
                    tx,
                ),
                Err(e) => s.toast(format!("Couldn't import: {e}"), None, Tone::Rose, tx),
            })
        });
    }

    /// Export through the native save panel.
    pub fn export_backup(&mut self, tx: &mut Tx) {
        let options = FileDialogOptions {
            file_name: Some("quickboard-backup.json".into()),
            ..FileDialogOptions::new()
        };
        tx.save_file(options, |s: &mut AppState, res, _| {
            if let Ok(Some(path)) = res {
                s.export_backup_to(path);
            }
        });
    }

    /// Import through the native open panel.
    pub fn import_backup(&mut self, tx: &mut Tx) {
        let options = FileDialogOptions::new().filter("Backup", &["json"]);
        tx.open_file(options, |s: &mut AppState, res, _| {
            if let Ok(Some(path)) = res {
                s.import_backup_from(path);
            }
        });
    }
}

// --- Drag-out (use-drag-out.ts) -------------------------------------------------------------------

/// What a file row carries when dragged out: a promised file, decrypted by core into the drop
/// target (Touch ID first for a Confidential Item) only after the drop, recording a use.
pub fn drag_item(s: &AppState, id: &str) -> Option<DragItem> {
    let item = s.board.items.iter().find(|i| i.id == id)?;
    if item.kind != Kind::File {
        return None;
    }
    let core = s.core.clone()?;
    let auth = s.launch.platform.authorizer.clone();
    let name = drag_name(&item.label, item.mime.as_deref());
    let id = item.id.clone();
    Some(DragItem::new().promise(name, move |dest: &Path| {
        core.write_file_to(&id, &*auth, dest)
            .map_err(std::io::Error::other)
    }))
}

/// The dropped file's name: the label, with an extension from the mime when it has none.
pub fn drag_name(label: &str, mime: Option<&str>) -> String {
    if !data::file_ext(label).is_empty() {
        return label.to_owned();
    }
    let ext = match mime.unwrap_or("") {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/heic" => "heic",
        "application/pdf" => "pdf",
        "text/plain" => "txt",
        _ => "",
    };
    if ext.is_empty() {
        label.to_owned()
    } else {
        format!("{label}.{ext}")
    }
}

// --- Crop geometry --------------------------------------------------------------------------------

/// How the picked image sits in the stage: the crop window (centred, the largest of its aspect
/// that fits the stage less its margin) and the image under it, covering the window at zoom 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CropGeometry {
    /// The crop window, in stage points: `(x, y, w, h)`.
    pub window: (f32, f32, f32, f32),
    /// The image's drawn rect, in stage points.
    pub image: (f32, f32, f32, f32),
    /// Source pixels per stage point.
    pub px_per_pt: f32,
    pub src: (u32, u32),
}

impl CropGeometry {
    /// The crop window in source pixels: `(x, y, w, h)`, clamped to the image.
    pub fn source_rect(&self) -> (u32, u32, u32, u32) {
        let (wx, wy, ww, wh) = self.window;
        let (ix, iy, _, _) = self.image;
        let x = ((wx - ix) * self.px_per_pt).round().max(0.0) as u32;
        let y = ((wy - iy) * self.px_per_pt).round().max(0.0) as u32;
        let w =
            ((ww * self.px_per_pt).round() as u32).clamp(1, self.src.0.saturating_sub(x).max(1));
        let h =
            ((wh * self.px_per_pt).round() as u32).clamp(1, self.src.1.saturating_sub(y).max(1));
        (x, y, w, h)
    }
}

/// The geometry for cropper `c` in a stage of `stage` points.
pub fn crop_geometry(c: &Cropper, stage: (f32, f32)) -> CropGeometry {
    let margin = t::cropper::STAGE_MARGIN;
    let (sw, sh) = (
        (stage.0 - 2.0 * margin).max(1.0),
        (stage.1 - 2.0 * margin).max(1.0),
    );
    let (ww, wh) = if sw / sh > c.aspect {
        (sh * c.aspect, sh)
    } else {
        (sw, sw / c.aspect)
    };
    let window = ((stage.0 - ww) / 2.0, (stage.1 - wh) / 2.0, ww, wh);
    // At zoom 1 the image covers the window; zoom scales it about the window's centre.
    let (iw0, ih0) = (c.w as f32, c.h as f32);
    let cover = (ww / iw0).max(wh / ih0) * c.zoom;
    let (iw, ih) = (iw0 * cover, ih0 * cover);
    let pan = clamp_pan(c.pan, (iw, ih), (ww, wh));
    let image = (
        stage.0 / 2.0 - iw / 2.0 + pan.0,
        stage.1 / 2.0 - ih / 2.0 + pan.1,
        iw,
        ih,
    );
    CropGeometry {
        window,
        image,
        px_per_pt: 1.0 / cover,
        src: (c.w, c.h),
    }
}

/// Keep the image covering the window: pan at most half the overhang each way.
pub fn clamp_pan(pan: (f32, f32), image: (f32, f32), window: (f32, f32)) -> (f32, f32) {
    let mx = ((image.0 - window.0) / 2.0).max(0.0);
    let my = ((image.1 - window.1) / 2.0).max(0.0);
    (pan.0.clamp(-mx, mx), pan.1.clamp(-my, my))
}

/// Crop `rect` out of `rgba` (`w`×`h`), scale it to at most 640 px a side, and return it as a
/// JPEG `data:` URL (`cropToDataUrl`).
pub fn crop_jpeg(
    rgba: &[u8],
    w: u32,
    h: u32,
    rect: (u32, u32, u32, u32),
) -> Result<String, String> {
    let (x, y, cw, ch) = rect;
    if cw == 0 || ch == 0 || x + cw > w || y + ch > h {
        return Err("the crop is outside the image".into());
    }
    let max = t::cropper::OUT_MAX as f32;
    let scale = (max / cw.max(ch) as f32).min(1.0);
    let ow = ((cw as f32 * scale).round() as u32).max(1);
    let oh = ((ch as f32 * scale).round() as u32).max(1);
    // Box-filter each output pixel from its source area, flattened onto white (JPEG has no alpha).
    let mut rgb = Vec::with_capacity((ow * oh * 3) as usize);
    for oy in 0..oh {
        let sy0 = y + (oy * ch) / oh;
        let sy1 = (y + ((oy + 1) * ch) / oh).max(sy0 + 1);
        for ox in 0..ow {
            let sx0 = x + (ox * cw) / ow;
            let sx1 = (x + ((ox + 1) * cw) / ow).max(sx0 + 1);
            let (mut acc, mut n) = ([0u32; 3], 0u32);
            for sy in sy0..sy1 {
                for sx in sx0..sx1 {
                    let i = ((sy * w + sx) * 4) as usize;
                    let a = u32::from(rgba[i + 3]);
                    for (k, slot) in acc.iter_mut().enumerate() {
                        *slot += (u32::from(rgba[i + k]) * a + 255 * (255 - a)) / 255;
                    }
                    n += 1;
                }
            }
            rgb.extend(acc.iter().map(|v| (v / n.max(1)) as u8));
        }
    }
    let jpeg = rune::image::encode_jpeg_rgb8(ow, oh, &rgb, t::cropper::JPEG_QUALITY)
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "data:image/jpeg;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(jpeg)
    ))
}

/// The tint swatch keys a dress patch uses.
pub fn tint_patch(t: TintName) -> AppearancePatch {
    AppearancePatch {
        tint: Some(Some(t.key().to_owned())),
        ..AppearancePatch::default()
    }
}

/// A content type patch, for tests and the Customize popover.
pub fn type_patch(t: ContentType) -> AppearancePatch {
    AppearancePatch {
        content_type: Some(Some(t.key().to_owned())),
        ..AppearancePatch::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cropper(w: u32, h: u32, aspect: f32) -> Cropper {
        let rgba: Arc<[u8]> = vec![255u8; (w * h * 4) as usize].into();
        Cropper {
            target: CropTarget::Avatar,
            image: None,
            rgba,
            w,
            h,
            aspect,
            round: false,
            zoom: 1.0,
            pan: (0.0, 0.0),
            drag_from: None,
            busy: false,
        }
    }

    #[test]
    fn the_crop_window_covers_the_middle_at_zoom_one() {
        // A 1000 × 500 image in a 436 × 290 stage with a 1.5 crop: the window is 363 × 242
        // (the stage less 24 pt a side, height-bound), the image covers it.
        let c = cropper(1000, 500, 1.5);
        let g = crop_geometry(&c, (436.0, 290.0));
        assert!((g.window.3 - 242.0).abs() < 1e-3, "{g:?}");
        assert!((g.window.2 - 363.0).abs() < 1e-3);
        let (x, y, w, h) = g.source_rect();
        // Height-bound: the crop takes the full height, centred horizontally.
        assert_eq!((y, h), (0, 500));
        assert_eq!(w, 750);
        assert_eq!(x, 125);
    }

    #[test]
    fn zoom_and_pan_move_the_crop_and_stay_inside() {
        let mut c = cropper(1000, 1000, 1.0);
        c.zoom = 2.0;
        c.pan = (10_000.0, 0.0);
        let g = crop_geometry(&c, (436.0, 290.0));
        let (x, _, w, _) = g.source_rect();
        // Panned fully right shows the image's left edge.
        assert_eq!(x, 0);
        assert_eq!(w, 500);
    }

    #[test]
    fn crops_encode_as_a_small_jpeg_data_url() {
        let (w, h) = (1600, 1200);
        let rgba: Vec<u8> = (0..w * h)
            .flat_map(|i| [(i % 255) as u8, 80, 160, 255])
            .collect();
        let url = crop_jpeg(&rgba, w, h, (100, 100, 1200, 800)).unwrap();
        assert!(url.starts_with("data:image/jpeg;base64,"));
        let bytes = data_url_bytes(&url).unwrap();
        let (ow, oh, _) =
            rune::image::raster_rgba_contain(&bytes, 4096, 4096, Default::default()).unwrap();
        assert_eq!((ow, oh), (640, 427));
        assert!(crop_jpeg(&rgba, w, h, (1500, 0, 200, 10)).is_err());
    }

    #[test]
    fn dragged_files_keep_or_gain_an_extension() {
        assert_eq!(drag_name("trip.pdf", Some("application/pdf")), "trip.pdf");
        assert_eq!(
            drag_name("Forest trail", Some("image/png")),
            "Forest trail.png"
        );
        assert_eq!(drag_name("Scan", None), "Scan");
    }
}
