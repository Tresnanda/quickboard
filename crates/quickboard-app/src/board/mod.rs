//! The main window (M5): the sidebar, the board (greeting, folders, item lists, a folder's
//! inside, Favorites, the type filter and search), the detail modal, the New/Edit item sheet,
//! the environment modal, the folder editor, the profile editor and cropper, the ⌘K palette,
//! confirm dialogs, toasts, and the banners and notices, ported from v0.2.5's `AppShell.tsx`,
//! `Sidebar.tsx`, `routes/Home.tsx` and the components they mount.
//!
//! State: [`BoardUi`] (in [`AppState::ui`]) holds the board's scope and every open surface; core
//! data comes from [`crate::state::Board`]. Every write goes through core on a Rune task
//! ([`actions`]) and lands back through core's change events, so all three windows stay in step.
//!
//! Keys tests and agents use: `board`, `sidebar`, `new-item`, `quick-find`, `nav-home`,
//! `nav-favorites`, `nav-settings`, `env-all`, `env-<name>`, `env-manage-<name>`, `env-add`,
//! `env-toggle`, `profile-card`, `board-title`, `board-subtitle`, `board-search`,
//! `type-trigger`, `type-menu`, `type-<type>`, `tray-button`, `items` (the scroll body),
//! `folders`, `folder-<name>`, `folder-edit-<name>`, `back`, `item-<id>`, `copy-<id>`,
//! `pin-<id>`, `detail`, `sheet`, `env-modal`, `folder-editor`, `profile-editor`, `cropper`,
//! `confirm`, `palette`, `toasts`, `ax-banner`, `update-banner`, `tray-nudge`,
//! `quarantine-notice`, `recovery-nudge`, `covers-ready`.

pub mod actions;
pub mod covers;
pub mod data;
pub mod detail;
pub mod dialogs;
pub mod folders;
pub mod notices;
pub mod palette;
pub mod rows;
pub mod sheet;
pub mod view;

use std::collections::HashMap;
use std::sync::Arc;

use quickboard_core::appearance::OwnerKind;
use quickboard_core::QuarantineNotice;
use quickboard_theme::board as t;
use quickboard_theme::TintName;
use rune::{Image, Key, KeyEvent, TextEdit, Tx};

use crate::state::{AppState, Page};
use crate::ui::toast::Tone;
use covers::{core_tint, CoverReq, Covers};
use data::ContentType;

/// A deadline on the app's poll clock, started by the first poll after it's set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timer {
    pub seconds: f64,
    pub until: Option<f64>,
}

impl Timer {
    pub fn new(seconds: f64) -> Timer {
        Timer {
            seconds,
            until: None,
        }
    }

    /// Start the clock if it hasn't started; true once it has run out.
    pub fn due(&mut self, now: f64, tx: &mut Tx) -> bool {
        match self.until {
            None => {
                self.until = Some(now + self.seconds);
                tx.wake_after(std::time::Duration::from_secs_f64(self.seconds));
                false
            }
            Some(u) => now >= u,
        }
    }
}

/// The detail modal's state (`DetailModal.tsx`).
pub struct Detail {
    pub id: String,
    /// A non-Confidential text Item's value, once read.
    pub value: Option<String>,
    /// A Confidential value revealed by Touch ID, and when it hides again.
    pub revealed: Option<String>,
    pub reveal_timer: Option<Timer>,
    pub busy: bool,
    /// "Copied" on the Copy button (`COPY_REVERT_MS`).
    pub copied: Option<Timer>,
    pub customize: bool,
    /// The full-photo preview (card on card) is up.
    pub photo: bool,
}

/// Which field a sheet combobox is suggesting for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboField {
    Environment,
    Category,
}

/// The New/Edit item sheet (`NewItemSheet.tsx`).
pub struct Sheet {
    /// Editing this Item; `None` makes a new one.
    pub edit: Option<String>,
    pub kind: ContentType,
    pub label: TextEdit,
    pub value: TextEdit,
    pub file: Option<std::path::PathBuf>,
    pub environment: TextEdit,
    pub category: TextEdit,
    pub confidential: bool,
    pub tint: Option<TintName>,
    pub busy: bool,
    /// "Added to board": closes when this runs out (480 ms).
    pub done: Option<Timer>,
    /// The combobox showing suggestions, and its highlighted option.
    pub combo: Option<(ComboField, Option<usize>)>,
}

/// The environment modal (`NewEnvironmentModal.tsx`).
pub struct EnvModal {
    /// Editing this Environment (its id and name when opened); `None` creates one.
    pub edit: Option<(String, String)>,
    pub name: TextEdit,
    pub icon: &'static str,
    pub tint: TintName,
    pub busy: bool,
    /// Bumped per icon pick, so the header icon re-pops (SHT-32).
    pub icon_pops: u64,
}

/// The folder editor (`FolderEditor.tsx`): the folder's name when opened and the rename field.
/// Tint, cover and cover style apply live through core.
pub struct FolderEdit {
    pub name: String,
    pub input: TextEdit,
    pub busy: bool,
}

/// The profile editor (`ProfileEditor.tsx`).
pub struct ProfileEdit {
    pub name: TextEdit,
    pub status: TextEdit,
    pub tint: TintName,
    /// The photo as a `data:` URL.
    pub photo: Option<String>,
}

/// The ⌘K palette.
pub struct Palette {
    pub query: TextEdit,
    pub idx: usize,
}

/// Where a crop goes.
#[derive(Clone, Debug, PartialEq)]
pub enum CropTarget {
    /// A folder's cover image (by folder name, in the scope it was picked in).
    Folder(String),
    /// The profile photo being edited.
    Avatar,
}

/// The image cropper (`ImageCropper.tsx`, written fresh: rune-kit has none).
pub struct Cropper {
    pub target: CropTarget,
    /// The picked image, decoded to at most 2048 px a side.
    pub rgba: Arc<[u8]>,
    pub w: u32,
    pub h: u32,
    /// The image to show, once the decoder is running.
    pub image: Option<Image>,
    /// Width over height of the crop.
    pub aspect: f32,
    pub round: bool,
    /// 1–3.
    pub zoom: f32,
    /// The image's offset from centred, in stage points.
    pub pan: (f32, f32),
    /// The pan when the current drag began.
    pub drag_from: Option<(f32, f32)>,
    pub busy: bool,
}

/// What a confirm dialog's confirm button does.
#[derive(Clone, Debug, PartialEq)]
pub enum ConfirmAction {
    DeleteItem(String),
    DeleteFolder(String),
    /// Delete an Environment (id), moving its Items to the named one.
    DeleteEnvironment(String, String, String),
}

/// A confirm dialog (`ConfirmDialog.tsx`, [`crate::ui::confirm`]).
pub type Confirm = crate::ui::confirm::Confirm<ConfirmAction>;

/// The updater's state as the banner shows it (`useUpdater`). Nothing sets it on fedora; the
/// updater is wired on the Mac.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Update {
    #[default]
    Idle,
    Available(String),
    Downloading(String, f32),
    Ready,
    RestartRequired,
}

/// The board's own state.
pub struct BoardUi {
    /// The active Environment's id (`None`: All environments).
    pub env: Option<String>,
    /// The launch Environment was applied once core opened.
    pub env_init: bool,
    /// Inside this folder (by name).
    pub category: Option<String>,
    pub favorites: bool,
    pub type_filter: Option<ContentType>,
    pub query: TextEdit,
    pub type_menu: bool,
    pub env_list_open: bool,
    /// Bumped on every view change (Home, a folder, Favorites), keying the zoom (BRD-30).
    pub view_gen: u64,
    /// The view generation the board's list was last put at its top for. The scroll viewport
    /// (`items`) outlives the views inside it, so without this a new view opened where the
    /// last one was scrolled to.
    pub top_for: Option<u64>,
    /// Where a folder zoom starts, in units of the view (BRD-31).
    pub zoom_origin: (f32, f32),
    pub detail: Option<Detail>,
    pub sheet: Option<Sheet>,
    pub env_modal: Option<EnvModal>,
    pub folder: Option<FolderEdit>,
    pub profile: Option<ProfileEdit>,
    pub palette: Option<Palette>,
    pub confirm: Option<Confirm>,
    pub cropper: Option<Cropper>,
    /// A row's "Copied to clipboard" line.
    pub copied: Option<(String, Timer)>,
    /// The newest Item, highlighted as it mints in (BRD-55).
    pub minted: Option<(String, Timer)>,
    /// Masked one-line previews of non-Confidential text Items, by id, with the `updated_at`
    /// they were read at.
    pub previews: HashMap<String, (i64, String)>,
    previews_pending: bool,
    pub covers: Covers,
    /// Accessibility (paste at cursor) is granted; checked at launch and polled until it is.
    pub ax_granted: bool,
    pub ax_dismissed: bool,
    ax_check: Option<Timer>,
    pub update: Update,
    pub update_dismissed: bool,
    pub quarantine: Option<QuarantineNotice>,
    quarantine_checked: bool,
    /// The Tray button's first-run pulse.
    pub tray_pulse: Option<bool>,
    /// The folder card under the pointer (it lifts, BRD-42), and its tilt (BRD-40).
    pub folder_hover: Option<String>,
    /// Each hovered folder card's tilt and spotlight (BRD-40, BRD-41), as Live values the
    /// pointer moves without rebuilding the board.
    pub folder_fx: std::collections::HashMap<String, folders::FolderFx>,
    /// The star just pinned and its spark burst's number (BRD-51).
    pub sparks: Option<(String, u64)>,
    /// The button whose `.qb-shine` sheen is swept in (BRD-09, BRD-38).
    pub sheen_hover: Option<&'static str>,
    /// "New item"'s magnetic pull toward the pointer (BRD-07), moved without a rebuild.
    pub new_pull: rune::Live<[f32; 2]>,
    /// Where an edit lands if its surface closed first (text fields bind through `on_edit`).
    pub spare_edit: TextEdit,
    /// Every picture on screen had decoded at the last poll (decodes only redraw; the view
    /// rebuilds when this flips so `covers-ready` tracks it).
    settled_seen: bool,
}

impl Default for BoardUi {
    fn default() -> Self {
        BoardUi {
            env: None,
            env_init: false,
            category: None,
            favorites: false,
            type_filter: None,
            query: TextEdit::new(""),
            type_menu: false,
            env_list_open: true,
            view_gen: 0,
            top_for: None,
            zoom_origin: (0.5, t::zoom::HOME_ORIGIN_Y),
            detail: None,
            sheet: None,
            env_modal: None,
            folder: None,
            profile: None,
            palette: None,
            confirm: None,
            cropper: None,
            copied: None,
            minted: None,
            previews: HashMap::new(),
            previews_pending: false,
            covers: Covers::default(),
            ax_granted: true,
            ax_dismissed: false,
            ax_check: None,
            update: Update::Idle,
            update_dismissed: false,
            quarantine: None,
            quarantine_checked: false,
            tray_pulse: None,
            folder_hover: None,
            folder_fx: Default::default(),
            sparks: None,
            sheen_hover: None,
            new_pull: rune::Live::new([0.0, 0.0]),
            spare_edit: TextEdit::new(""),
            settled_seen: false,
        }
    }
}

impl BoardUi {
    /// Any modal surface is up.
    pub fn modal_open(&self) -> bool {
        self.detail.is_some()
            || self.sheet.is_some()
            || self.env_modal.is_some()
            || self.folder.is_some()
            || self.profile.is_some()
            || self.palette.is_some()
            || self.confirm.is_some()
            || self.cropper.is_some()
    }
}

/// The cover sizes the board draws, in pixels (2×).
pub mod px {
    pub const FOLDER: (u32, u32) = quickboard_theme::board::folder::COVER_PX;
    pub const AVATAR: (u32, u32) = (62, 62);
    pub const AVATAR_LARGE: (u32, u32) = (120, 120);
    pub const SHEET: (u32, u32) = (900, 300);
    pub const ENV: (u32, u32) = (768, 300);
    pub const FOLDER_HEADER: (u32, u32) = (808, 200);
    pub const DETAIL: (u32, u32) = (752, 184);
}

impl AppState {
    // --- Navigation (Sidebar.tsx, Home.tsx) -----------------------------------------------------

    fn new_view(&mut self) {
        self.ui.view_gen += 1;
        self.ui.type_menu = false;
    }

    /// Home: every folder and item in the active Environment.
    pub fn go_home(&mut self) {
        self.page = Page::Board;
        self.ui.favorites = false;
        self.ui.category = None;
        self.ui.type_filter = None;
        self.ui.zoom_origin = (0.5, t::zoom::HOME_ORIGIN_Y);
        self.new_view();
    }

    pub fn go_favorites(&mut self) {
        self.page = Page::Board;
        self.ui.favorites = true;
        self.ui.category = None;
        self.ui.type_filter = None;
        self.ui.zoom_origin = (0.5, t::zoom::HOME_ORIGIN_Y);
        self.new_view();
    }

    /// Scope the board to an Environment (by id), or to all of them.
    pub fn go_env(&mut self, env: Option<String>) {
        self.page = Page::Board;
        self.ui.env = env;
        self.ui.category = None;
        self.ui.favorites = false;
        self.ui.type_filter = None;
        self.new_view();
    }

    /// The Settings route: [`crate::settings::view::settings_page`] in the board card.
    pub fn go_settings(&mut self) {
        self.page = Page::Settings;
        self.ui.type_menu = false;
    }

    /// Open a folder, zooming from `origin` (units of the view).
    pub fn open_folder(&mut self, name: String, origin: Option<(f32, f32)>) {
        self.ui.favorites = false;
        self.ui.category = Some(name);
        if let Some(o) = origin {
            self.ui.zoom_origin = o;
        }
        self.new_view();
    }

    /// The back arrow: out of the folder.
    pub fn close_folder(&mut self) {
        self.ui.category = None;
        self.new_view();
    }

    pub fn set_type_filter(&mut self, t: Option<ContentType>) {
        self.ui.type_filter = t;
        self.ui.type_menu = false;
    }

    // --- Surfaces -------------------------------------------------------------------------------

    /// ⌘N and "New item": a fresh sheet in the active Environment.
    pub fn open_new_item(&mut self, tx: &mut Tx) {
        let env = data::env_name(self).unwrap_or_else(|| "Personal".into());
        self.ui.palette = None;
        self.ui.sheet = Some(Sheet {
            edit: None,
            kind: ContentType::Note,
            label: TextEdit::new(""),
            value: TextEdit::new(""),
            file: None,
            environment: TextEdit::new(env),
            category: TextEdit::new(""),
            confidential: false,
            tint: None,
            busy: false,
            done: None,
            combo: None,
        });
        tx.focus_when_shown("sheet-label", true);
    }

    /// The detail modal's Edit: the sheet for Item `id`, its value read through core (Touch ID
    /// first for a Confidential Item, like the TS sheet).
    pub fn open_edit_item(&mut self, id: &str, tx: &mut Tx) {
        let Some(item) = self.board.items.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        let tint = self
            .board
            .appearance
            .get(id)
            .and_then(|a| a.tint.as_deref())
            .and_then(TintName::from_key);
        self.ui.sheet = Some(Sheet {
            edit: Some(item.id.clone()),
            kind: data::content_type(self, &item),
            label: TextEdit::new(item.label.clone()),
            value: TextEdit::new(""),
            file: None,
            environment: TextEdit::new(item.environment.clone()),
            category: TextEdit::new(item.category.clone()),
            confidential: item.confidential,
            tint,
            busy: false,
            done: None,
            combo: None,
        });
        self.ui.detail = None;
        if item.kind == quickboard_core::Kind::Text {
            self.load_sheet_value(item.id.clone());
        }
        tx.focus_when_shown("sheet-label", true);
    }

    pub fn close_sheet(&mut self) {
        self.ui.sheet = None;
    }

    /// A row's press: the detail modal.
    pub fn open_detail(&mut self, id: &str) {
        let Some(item) = self.board.items.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        self.ui.detail = Some(Detail {
            id: item.id.clone(),
            value: None,
            revealed: None,
            reveal_timer: None,
            busy: false,
            copied: None,
            customize: false,
            photo: false,
        });
        if !item.confidential && item.kind == quickboard_core::Kind::Text {
            self.load_detail_value(item.id);
        }
    }

    pub fn close_detail(&mut self) {
        self.ui.detail = None;
    }

    /// ⌘K and "Quick find".
    pub fn open_palette(&mut self, tx: &mut Tx) {
        let mut query = TextEdit::new("");
        query.focused = true;
        self.ui.palette = Some(Palette { query, idx: 0 });
        tx.focus_when_shown("palette-query", false);
    }

    pub fn close_palette(&mut self) {
        self.ui.palette = None;
    }

    /// The sidebar's + (new) or a row's … (edit, by id).
    pub fn open_env_modal(&mut self, edit: Option<String>, tx: &mut Tx) {
        let found = edit
            .as_deref()
            .and_then(|id| self.board.environments.iter().find(|e| e.id == id))
            .map(|e| (e.id.clone(), e.name.clone()));
        let (icon, tint) = match &found {
            Some((id, _)) => {
                let a = data::look(self, OwnerKind::Environment, id).map(|l| &l.appearance);
                (
                    a.and_then(|a| a.icon.as_deref())
                        .and_then(|n| {
                            quickboard_theme::icons::PICKER
                                .iter()
                                .find(|(k, _)| *k == n)
                        })
                        .map(|(k, _)| *k)
                        .unwrap_or("briefcase"),
                    a.and_then(|a| a.tint.as_deref())
                        .and_then(TintName::from_key)
                        .unwrap_or(TintName::Violet),
                )
            }
            None => ("briefcase", TintName::Violet),
        };
        let name = found.as_ref().map(|f| f.1.clone()).unwrap_or_default();
        self.ui.env_modal = Some(EnvModal {
            edit: found,
            name: TextEdit::new(name),
            icon,
            tint,
            busy: false,
            icon_pops: 0,
        });
        tx.focus_when_shown("env-name", true);
    }

    pub fn close_env_modal(&mut self) {
        self.ui.env_modal = None;
    }

    /// A folder card's … button.
    pub fn open_folder_editor(&mut self, name: &str, tx: &mut Tx) {
        self.ui.folder = Some(FolderEdit {
            name: name.to_owned(),
            input: TextEdit::new(name),
            busy: false,
        });
        tx.focus_when_shown("folder-name", true);
    }

    pub fn close_folder_editor(&mut self) {
        self.ui.folder = None;
    }

    /// The profile card.
    pub fn open_profile(&mut self, tx: &mut Tx) {
        let p = &self.board.profile;
        let name = if p.name == "you" { "" } else { p.name.as_str() };
        self.ui.profile = Some(ProfileEdit {
            name: TextEdit::new(name),
            status: TextEdit::new(p.status.clone().unwrap_or_default()),
            tint: TintName::from_key(&p.tint).unwrap_or(TintName::Violet),
            photo: p.photo.clone(),
        });
        tx.focus_when_shown("profile-name", true);
    }

    pub fn close_profile(&mut self) {
        self.ui.profile = None;
    }

    pub fn ask_confirm(&mut self, c: Confirm) {
        self.ui.confirm = Some(c);
    }

    pub fn cancel_confirm(&mut self) {
        self.ui.confirm = None;
    }

    pub fn close_cropper(&mut self) {
        self.ui.cropper = None;
    }

    /// Close the topmost surface (Escape with nothing focused that wants it).
    pub fn close_top(&mut self) -> bool {
        let ui = &mut self.ui;
        if ui.cropper.take().is_some() || ui.confirm.take().is_some() {
            return true;
        }
        if let Some(d) = &mut ui.detail {
            if d.photo {
                d.photo = false;
                return true;
            }
            if d.customize {
                d.customize = false;
                return true;
            }
        }
        if ui.type_menu {
            ui.type_menu = false;
            return true;
        }
        ui.palette.take().is_some()
            || ui.sheet.take().is_some()
            || ui.detail.take().is_some()
            || ui.env_modal.take().is_some()
            || ui.folder.take().is_some()
            || ui.profile.take().is_some()
    }

    // --- Keys (AppShell.tsx) --------------------------------------------------------------------

    /// ⌘K and ⌘N anywhere in the main window, ahead of text fields.
    pub fn board_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let primary = ev.mods.cmd || (ev.mods.ctrl && !cfg!(target_os = "macos"));
        if !primary {
            return false;
        }
        let ch = match &ev.key {
            Key::Command(c) => c.to_ascii_lowercase(),
            Key::Text(t) if t.len() == 1 => t.chars().next().unwrap_or(' ').to_ascii_lowercase(),
            _ => return false,
        };
        match ch {
            'k' if self.boot_ready() => {
                self.open_palette(tx);
                true
            }
            'n' if self.boot_ready() => {
                self.open_new_item(tx);
                true
            }
            _ => false,
        }
    }

    fn boot_ready(&self) -> bool {
        self.boot == crate::state::Boot::Ready
    }

    // --- Feedback --------------------------------------------------------------------------------

    /// A toast (`useToast`).
    pub fn toast(
        &mut self,
        message: impl Into<String>,
        icon: Option<quickboard_theme::Icon>,
        tone: Tone,
        tx: &mut Tx,
    ) {
        self.toasts.push(message, icon, tone, tx);
    }

    // --- Poll ------------------------------------------------------------------------------------

    /// The board's part of the app's poll: toasts and timers, the launch Environment, and the
    /// pictures, previews and notices it needs. True when something visible changed.
    pub fn board_poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let changed = self.board_timers(now, tx);
        if changed {
            // Timers the user started (a toast, "Copied", "Added to board") end with their exit
            // motion; a poll's commit would otherwise unmount at once.
            tx.animated();
        }
        let changed = self.board_pictures(changed);
        // The first board, and every new view, starts at its top.
        if self.ui.env_init && self.page == Page::Board && self.ui.top_for != Some(self.ui.view_gen)
        {
            self.ui.top_for = Some(self.ui.view_gen);
            tx.scroll_to_y("items", 0.0);
        }
        changed
    }

    /// Toasts, timers and the launch scope. True when something visible changed.
    fn board_timers(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = self.toasts.poll(now, tx);
        if self.core.is_none() {
            return changed;
        }
        if let Some((_, timer)) = &mut self.ui.copied {
            if timer.due(now, tx) {
                self.ui.copied = None;
                changed = true;
            }
        }
        if let Some((_, timer)) = &mut self.ui.minted {
            if timer.due(now, tx) {
                self.ui.minted = None;
                changed = true;
            }
        }
        if let Some(d) = &mut self.ui.detail {
            if let Some(timer) = &mut d.copied {
                if timer.due(now, tx) {
                    d.copied = None;
                    changed = true;
                }
            }
            if let Some(timer) = &mut d.reveal_timer {
                if timer.due(now, tx) {
                    d.revealed = None;
                    d.reveal_timer = None;
                    changed = true;
                }
            }
        }
        if let Some(sheet) = &mut self.ui.sheet {
            if let Some(timer) = &mut sheet.done {
                if timer.due(now, tx) {
                    self.ui.sheet = None;
                    changed = true;
                }
            }
        }
        if !self.ui.ax_granted && !self.ui.ax_dismissed {
            let timer = self
                .ui
                .ax_check
                .get_or_insert_with(|| Timer::new(t::banner::AX_POLL_SECONDS));
            if timer.due(now, tx) {
                self.ui.ax_check = None;
                if self.accessibility_trusted() {
                    self.ui.ax_granted = true;
                    changed = true;
                }
            }
        }
        changed
    }

    /// Previews and covers the board shows now; `changed` passes through.
    fn board_pictures(&mut self, mut changed: bool) -> bool {
        if self.core.is_none() {
            return changed;
        }
        // The launch scope and notices land as the first board shows, without motion.
        if !self.ui.env_init {
            self.ui.env_init = true;
            self.ui.env = self
                .board
                .settings
                .default_environment
                .as_deref()
                .and_then(|n| self.board.environments.iter().find(|e| e.name == n))
                .map(|e| e.id.clone());
            self.ui.tray_pulse = Some(!self.board.flags.tray_seen);
            self.check_notices();
            changed = true;
        }
        self.refresh_previews();
        self.refresh_covers();
        let settled = self.ui.covers.settled() && self.thumbs.settled();
        if settled != self.ui.settled_seen {
            self.ui.settled_seen = settled;
            changed = true;
        }
        changed
    }

    /// Whether Accessibility is granted: the OS's answer, or the demo run's stand-in.
    fn accessibility_trusted(&self) -> bool {
        self.launch
            .demo_flags
            .ax_granted
            .unwrap_or_else(crate::platform::accessibility_trusted)
    }

    /// Accessibility, the quarantine notice: read once core is open.
    fn check_notices(&mut self) {
        self.ui.ax_granted = self.accessibility_trusted();
        if let Some(u) = &self.launch.demo_flags.update {
            self.ui.update = Update::Available(u.clone());
        }
        if self.ui.quarantine_checked {
            return;
        }
        self.ui.quarantine_checked = true;
        let Some(core) = self.core.clone() else {
            return;
        };
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-quarantine", move || {
            // Marked seen as soon as it shows, so it appears once (`UpgradeNotices`).
            let notice = core.quarantine_notice();
            if notice.is_some() {
                let _ = core.dismiss_quarantine_notice();
            }
            handle.update(move |s, _| s.ui.quarantine = notice);
        });
    }

    /// Read masked previews for text Items that lack a current one.
    fn refresh_previews(&mut self) {
        if self.ui.previews_pending {
            return;
        }
        let want: Vec<(String, i64)> = self
            .board
            .items
            .iter()
            .filter(|i| !i.confidential && i.kind == quickboard_core::Kind::Text)
            .filter(|i| {
                self.ui
                    .previews
                    .get(&i.id)
                    .is_none_or(|(at, _)| *at != i.updated_at)
            })
            .map(|i| (i.id.clone(), i.updated_at))
            .collect();
        let live: std::collections::HashSet<&str> =
            self.board.items.iter().map(|i| i.id.as_str()).collect();
        self.ui.previews.retain(|id, _| live.contains(id.as_str()));
        if want.is_empty() {
            return;
        }
        let Some(core) = self.core.clone() else {
            return;
        };
        self.ui.previews_pending = true;
        let handle = self.handle.clone();
        let spawned = rune::task::spawn("quickboard-previews", move || {
            let got: Vec<(String, i64, String)> = want
                .into_iter()
                .filter_map(|(id, at)| {
                    let v = core.get_text_value(&id, &actions::NoPrompt).ok()?;
                    Some((id, at, data::mask_preview(&v, t::row::PREVIEW_HEAD)))
                })
                .collect();
            handle.update(move |s, _| {
                s.ui.previews_pending = false;
                for (id, at, p) in got {
                    s.ui.previews.insert(id, (at, p));
                }
            });
        });
        if spawned.is_err() {
            self.ui.previews_pending = false;
        }
    }

    /// Ask for every picture the board shows now.
    fn refresh_covers(&mut self) {
        let Some(core) = self.core.clone() else {
            return;
        };
        let handle = self.handle.clone();
        for (key, req) in self.wanted_covers() {
            self.ui.covers.want(&key, req, &core, &handle);
        }
        self.ui.covers.retain_asked();
    }

    /// The pictures on screen now, with their keys.
    pub fn wanted_covers(&self) -> Vec<(String, CoverReq)> {
        let mut out = Vec::new();
        // The avatar in the sidebar.
        out.push(self.avatar_cover(px::AVATAR));
        // Folder cards on Home.
        if self.ui.category.is_none() && !self.ui.favorites {
            for (name, _) in data::folders(self) {
                if let Some(c) = self.folder_cover(&name, px::FOLDER) {
                    out.push(c);
                }
            }
        }
        if let Some(sheet) = &self.ui.sheet {
            let tint = sheet
                .tint
                .unwrap_or_else(|| quickboard_theme::tint::category_tint(&sheet.category.text));
            out.push(render_cover("mint", tint, px::SHEET));
        }
        if let Some(m) = &self.ui.env_modal {
            let style = m
                .edit
                .as_ref()
                .and_then(|(id, _)| data::look(self, OwnerKind::Environment, id))
                .and_then(|l| l.appearance.cover_style)
                .unwrap_or_default();
            out.push(render_cover_styled("environment", m.tint, style, px::ENV));
        }
        if let Some(f) = &self.ui.folder {
            if let Some(c) = self.folder_cover(&f.name, px::FOLDER_HEADER) {
                out.push(c);
            }
        }
        if let Some(d) = &self.ui.detail {
            if let Some(item) = self.board.items.iter().find(|i| i.id == d.id) {
                if data::content_type(self, item) == ContentType::Image && !item.confidential {
                    out.push((
                        format!("photo:{}", item.id),
                        CoverReq::ItemPhoto {
                            id: item.id.clone(),
                        },
                    ));
                } else {
                    out.push(render_cover(
                        &item.id,
                        data::item_tint(self, item),
                        px::DETAIL,
                    ));
                }
            }
        }
        if let Some(p) = &self.ui.profile {
            match &p.photo {
                Some(url) => {
                    if let Some(bytes) = actions::data_url_bytes(url) {
                        out.push((
                            format!("bytes:{}", covers::hash(url)),
                            CoverReq::Bytes(bytes.into()),
                        ));
                    }
                }
                None => {
                    let style = self.board.profile.cover_style.unwrap_or_default();
                    out.push(render_cover_styled(
                        "avatar",
                        p.tint,
                        style,
                        px::AVATAR_LARGE,
                    ));
                }
            }
        }
        out
    }

    /// The key and request of a folder's cover at `size`.
    pub fn folder_cover(&self, name: &str, size: (u32, u32)) -> Option<(String, CoverReq)> {
        let (id, look) = data::folder_look(self, name);
        let id = id?;
        let a = look.map(|l| &l.appearance);
        let key = format!(
            "cat:{id}:{}x{}:{}:{:?}:{:?}:{}:{}",
            size.0,
            size.1,
            a.and_then(|a| a.tint.clone()).unwrap_or_default(),
            a.and_then(|a| a.cover_style),
            a.and_then(|a| a.cover_hue),
            look.and_then(|l| l.cover.clone()).unwrap_or_default(),
            covers::hash(name),
        );
        Some((
            key,
            CoverReq::Owner {
                kind: OwnerKind::Category,
                id,
                w: size.0,
                h: size.1,
            },
        ))
    }

    /// The key and request of the saved avatar.
    pub fn avatar_cover(&self, size: (u32, u32)) -> (String, CoverReq) {
        let p = &self.board.profile;
        let key = format!(
            "avatar:{}x{}:{}:{:?}:{}",
            size.0,
            size.1,
            p.tint,
            p.cover_style,
            p.photo.as_deref().map(covers::hash).unwrap_or(0)
        );
        (
            key,
            CoverReq::Avatar {
                w: size.0,
                h: size.1,
            },
        )
    }
}

/// A Silk header preview seeded by `seed`.
pub fn render_cover(seed: &str, tint: TintName, size: (u32, u32)) -> (String, CoverReq) {
    render_cover_styled(seed, tint, quickboard_core::CoverStyle::Silk, size)
}

/// A header preview in `style`.
pub fn render_cover_styled(
    seed: &str,
    tint: TintName,
    style: quickboard_core::CoverStyle,
    size: (u32, u32),
) -> (String, CoverReq) {
    (
        format!(
            "render:{}:{}:{:?}:{}x{}",
            covers::hash(seed),
            tint.key(),
            style,
            size.0,
            size.1
        ),
        CoverReq::Render {
            style,
            tint: core_tint(tint),
            seed: seed.to_owned(),
            w: size.0,
            h: size.1,
        },
    )
}
