//! The app's one state, shared by all three windows (`App::shared_window`): what core last
//! reported ([`Board`]), how far startup got ([`Boot`]), and which panels are showing.
//!
//! Mutations come from three places, all on the UI thread: window handlers, global shortcuts and
//! `AppHandle::update` closures queued by background work (core events, picks, the menu-bar
//! icon). Nothing here blocks: anything that can (core, the keychain, Touch ID, the pasteboard)
//! runs on a Rune task and lands back through `AppHandle::update`.

use std::collections::HashMap;
use std::sync::Arc;

use quickboard_core::platform::PasteTarget;
use quickboard_core::{
    Appearance, AppearanceEntry, Category, Change, Clip, Core, Environment, Flags, Item, OpenError,
    OwnerKind, Profile, RecoveryStatus, Settings, TrayEntry,
};
use rune::{AppHandle, Tx, WindowHandle};

use crate::launch::Launch;
use crate::motion::{Motion, MotionSet};
use crate::paste::{paste_when_frontmost, PasteOutcome};
use crate::summon::Summon;
use crate::thumbs::Thumbs;

/// Item appearance (content type, tint, icon) by Item id.
pub type ItemLooks = HashMap<String, Appearance>;

/// What the views show of core: Items without bodies, the taxonomy, Item appearance, settings,
/// clips and Tray entries.
#[derive(Clone, Debug, Default)]
pub struct Board {
    pub items: Vec<Item>,
    pub environments: Vec<Environment>,
    pub categories: Vec<Category>,
    pub appearance: ItemLooks,
    pub settings: Settings,
    pub clips: Vec<Clip>,
    pub tray: Vec<TrayEntry>,
    /// Environment and Category appearance rows (tint, icon, cover style, custom cover).
    pub owner_looks: Vec<AppearanceEntry>,
    /// Onboarding and nudge flags, the profile card and the recovery key's status.
    pub flags: Flags,
    pub profile: Profile,
    pub recovery: RecoveryStatus,
    /// The Tray's lane names, in order.
    pub lanes: Vec<String>,
}

/// A refetch of the parts of [`Board`] some changes touched. Built off the UI thread.
#[derive(Debug, Default)]
pub struct BoardPatch {
    pub items: Option<Vec<Item>>,
    pub taxonomy: Option<(Vec<Environment>, Vec<Category>)>,
    pub appearance: Option<ItemLooks>,
    pub settings: Option<Settings>,
    pub clips: Option<Vec<Clip>>,
    pub tray: Option<Vec<TrayEntry>>,
    pub owner_looks: Option<Vec<AppearanceEntry>>,
    pub flags: Option<Flags>,
    pub profile: Option<Profile>,
    pub recovery: Option<RecoveryStatus>,
    pub lanes: Option<Vec<String>>,
}

/// Item appearance by id, and every other owner's appearance row.
fn looks(core: &Core) -> Result<(ItemLooks, Vec<AppearanceEntry>), String> {
    let (items, owners): (Vec<_>, Vec<_>) = core
        .list_appearance()?
        .into_iter()
        .partition(|e| e.kind == OwnerKind::Item);
    Ok((
        items.into_iter().map(|e| (e.id, e.appearance)).collect(),
        owners,
    ))
}

impl Board {
    /// Everything, from core. Blocks on core's lock: call it off the UI thread.
    pub fn load(core: &Core) -> Result<Board, String> {
        let (appearance, owner_looks) = looks(core)?;
        Ok(Board {
            items: core.list_items()?,
            environments: core.list_environments()?,
            categories: core.list_categories()?,
            appearance,
            settings: core.settings()?,
            clips: core.list_clips()?,
            tray: core.tray_entries()?,
            owner_looks,
            flags: core.flags()?,
            profile: core.profile()?,
            recovery: core.recovery_status()?,
            lanes: core.tray_lanes()?,
        })
    }

    /// Refetch what `changes` name. Items carry their Environment and Category names, so a
    /// taxonomy change refetches Items too. Blocks: call it off the UI thread.
    pub fn refetch(core: &Core, changes: &[Change]) -> Result<BoardPatch, String> {
        let any = |f: fn(&Change) -> bool| changes.iter().any(f);
        let taxonomy = any(|c| matches!(c, Change::Taxonomy));
        let mut patch = BoardPatch::default();
        if taxonomy || any(|c| matches!(c, Change::Items { .. })) {
            patch.items = Some(core.list_items()?);
        }
        if taxonomy {
            patch.taxonomy = Some((core.list_environments()?, core.list_categories()?));
        }
        // A taxonomy change can drop a Category's or Environment's appearance with it.
        if taxonomy || any(|c| matches!(c, Change::Appearance)) {
            let (items, owners) = looks(core)?;
            patch.appearance = Some(items);
            patch.owner_looks = Some(owners);
        }
        if any(|c| matches!(c, Change::Settings)) {
            // Settings, profile, flags and the recovery key all report `Change::Settings`.
            patch.settings = Some(core.settings()?);
            patch.flags = Some(core.flags()?);
            patch.profile = Some(core.profile()?);
            patch.recovery = Some(core.recovery_status()?);
        }
        if any(|c| matches!(c, Change::Clips)) {
            patch.clips = Some(core.list_clips()?);
        }
        if any(|c| matches!(c, Change::Tray)) {
            patch.tray = Some(core.tray_entries()?);
            patch.lanes = Some(core.tray_lanes()?);
        }
        Ok(patch)
    }

    pub fn apply(&mut self, patch: BoardPatch) {
        if let Some(items) = patch.items {
            self.items = items;
        }
        if let Some((environments, categories)) = patch.taxonomy {
            self.environments = environments;
            self.categories = categories;
        }
        if let Some(appearance) = patch.appearance {
            self.appearance = appearance;
        }
        if let Some(settings) = patch.settings {
            self.settings = settings;
        }
        if let Some(clips) = patch.clips {
            self.clips = clips;
        }
        if let Some(tray) = patch.tray {
            self.tray = tray;
        }
        if let Some(owner_looks) = patch.owner_looks {
            self.owner_looks = owner_looks;
        }
        if let Some(flags) = patch.flags {
            self.flags = flags;
        }
        if let Some(profile) = patch.profile {
            self.profile = profile;
        }
        if let Some(recovery) = patch.recovery {
            self.recovery = recovery;
        }
        if let Some(lanes) = patch.lanes {
            self.lanes = lanes;
        }
    }
}

/// How far startup got.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Boot {
    /// Core is opening on a background task (it may be waiting on a keychain prompt).
    Opening,
    Ready,
    /// The keychain has no key but the folder has data (`OpenError::Recovery`): nothing was
    /// minted or changed. The main window shows the recovery screen ([`crate::recovery`]).
    Recovery(String),
    /// Any other open error (locked keychain, wrong key, failed migration). Nothing changed.
    Failed(String),
}

impl Boot {
    pub fn from_open_error(e: &OpenError) -> Boot {
        match e {
            OpenError::Recovery => Boot::Recovery(e.to_string()),
            _ => Boot::Failed(e.to_string()),
        }
    }
}

/// What the main window shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Board,
    /// Settings ([`crate::settings::view::settings_page`]).
    Settings,
}

/// The two panels' window handles (the board is the app's primary window).
#[derive(Clone)]
pub struct Panels {
    pub summon: WindowHandle,
    pub tray: WindowHandle,
}

/// Key of the Summon panel's window.
pub const SUMMON: &str = "summon";
/// Key of the Tray's window.
pub const TRAY: &str = "tray";

pub struct AppState {
    pub handle: AppHandle<AppState>,
    pub panels: Panels,
    pub launch: Arc<Launch>,
    pub boot: Boot,
    /// Core's open was started (setup re-runs after a live code patch; open only once).
    pub core_started: bool,
    pub core: Option<Arc<Core>>,
    pub board: Board,
    /// Core events applied so far (each `AppHandle::update` from the event service).
    pub events_applied: u64,
    pub summon_open: bool,
    pub tray_open: bool,
    pub page: Page,
    /// The app that was frontmost when Summon opened: where a pick pastes.
    pub paste_target: Option<PasteTarget>,
    /// A pick or copy is in flight (it may be showing Touch ID): Summon stays open on blur.
    pub pick_busy: bool,
    /// The Summon panel's own state (query, selection, scope, footer message).
    pub summon: Summon,
    /// Which motion presets the screens animate with.
    pub motion_set: MotionSet,
    /// Decoded thumbnails of image Items.
    pub thumbs: Thumbs,
    /// The last pick or paste result, shown in Summon and the board's footer.
    pub status: Option<String>,
    pub last_paste: Option<PasteOutcome>,
    /// Whether launching at login is on, once known (read off the UI thread at startup).
    pub launch_at_login: Option<bool>,
    /// The menu-bar icon, kept alive here (dropping it removes the icon).
    pub menu_bar: Option<rune::Tray>,
    /// `--demo`: the throwaway data folder, removed when the app quits (`app`'s `on_quit`) or,
    /// after a crash or kill, by the next demo launch ([`crate::launch::DemoDir`]).
    pub demo_dir: Option<crate::launch::DemoDir>,
    /// Settings' own state: confirm, toasts, backup phases, the recovery key flow (M6).
    pub settings_ui: crate::settings::SettingsUi,
    /// The first-run flow over the main window (M6).
    pub onboarding: crate::onboarding::Onboarding,
    /// The recovery screen's code entry (M6).
    pub recovery: crate::recovery::RecoveryUi,
    /// The Tray panel's own state (M4).
    pub tray_ui: crate::tray::TrayUi,
    /// The main window's own state (M5): scope, open surfaces, covers, notices.
    pub ui: crate::board::BoardUi,
    /// Toasts in the main window.
    pub toasts: crate::ui::toast::Toasts,
    /// The launch's quiet update check ran ([`crate::update_flow`]).
    pub update_checked_at_launch: bool,
    /// The Tauri cutover started this run, and what it did once it finished.
    pub cutover_started: bool,
    pub cutover: Option<crate::cutover::Outcome>,
    /// Windows asked to animate a commit no input in them caused ([`crate::motion::Cause`]).
    pub cause: crate::motion::Cause,
    /// The pointer in the main window, in window points: where a click-fired burst starts.
    pub pointer: (f32, f32),
    /// Confetti over the main window (GLB-06).
    pub confetti: crate::ui::confetti::Confetti,
}

impl AppState {
    pub fn new(handle: AppHandle<AppState>, panels: Panels, launch: Arc<Launch>) -> Self {
        let settings_ui = crate::settings::SettingsUi {
            updater: Arc::clone(&launch.updater),
            ..Default::default()
        };
        AppState {
            handle,
            panels,
            launch,
            boot: Boot::Opening,
            core_started: false,
            core: None,
            board: Board::default(),
            events_applied: 0,
            summon_open: false,
            tray_open: false,
            page: Page::Board,
            paste_target: None,
            pick_busy: false,
            summon: Summon::default(),
            motion_set: MotionSet::from_env(),
            thumbs: Thumbs::default(),
            status: None,
            last_paste: None,
            launch_at_login: None,
            menu_bar: None,
            demo_dir: None,
            settings_ui,
            onboarding: crate::onboarding::Onboarding::default(),
            recovery: crate::recovery::RecoveryUi::default(),
            tray_ui: crate::tray::TrayUi::default(),
            ui: crate::board::BoardUi::default(),
            toasts: crate::ui::toast::Toasts::default(),
            update_checked_at_launch: false,
            cutover_started: false,
            cutover: None,
            cause: crate::motion::Cause::default(),
            confetti: crate::ui::confetti::Confetti::default(),
            pointer: (0.0, 0.0),
        }
    }

    // --- Core --------------------------------------------------------------

    /// Core opened: keep it and its first snapshot.
    pub fn core_ready(
        &mut self,
        core: Arc<Core>,
        board: Board,
        demo_dir: Option<crate::launch::DemoDir>,
    ) {
        crate::tray::watch::start(
            Arc::clone(&core),
            self.launch.platform.pasteboard.clone(),
            self.launch.platform.paste.clone(),
        );
        self.core = Some(core);
        self.board = board;
        self.boot = Boot::Ready;
        self.demo_dir = demo_dir;
        self.board_changed();
        self.after_core_ready();
    }

    /// A refetch after core events landed.
    pub fn apply_patch(&mut self, patch: Result<BoardPatch, String>) {
        self.events_applied += 1;
        match patch {
            Ok(p) => {
                self.board.apply(p);
                self.board_changed();
            }
            Err(e) => self.status = Some(format!("Couldn't refresh: {e}")),
        }
    }

    fn board_changed(&mut self) {
        self.summon_fix_scope();
        if let Some(core) = &self.core {
            self.thumbs.refresh(&self.board.items, core, &self.handle);
        }
        self.tray_board_changed();
    }

    /// The motion the views build with now.
    pub fn motion(&self) -> Motion {
        Motion::new(self.motion_set, self.board.settings.reduce_motion)
    }

    // --- Panels ------------------------------------------------------------

    /// ⌥Space (dogfood ⌃⌥Space) and the menu's Summon: show or hide the Summon panel.
    pub fn toggle_summon(&mut self, tx: &mut Tx) {
        if self.summon_open {
            self.hide_summon();
        } else {
            self.show_summon(tx.activation_token().map(str::to_owned));
            tx.request_poll();
        }
    }

    /// Remember the frontmost app (where a pick pastes), start a fresh session, place the panel
    /// on the pointer's screen with its top a third of the free height down (SUM-02), and show
    /// it without activating the app.
    pub fn show_summon(&mut self, activation_token: Option<String>) {
        self.paste_target = self.launch.platform.paste.remember_foreground();
        self.status = None;
        self.summon.reset();
        let (display, placement) =
            crate::placement::summon(&rune::displays(), crate::platform::pointer_display());
        self.panels.summon.place(display, placement);
        match activation_token {
            Some(token) => self.panels.summon.activate(token),
            None => self.panels.summon.open(),
        }
        self.summon_open = true;
        if self.onboarding.saw_summon() {
            // Onboarding's beat reacts in the main window, which no input there caused.
            self.cause.ask(crate::motion::Win::Main);
        }
    }

    pub fn hide_summon(&mut self) {
        self.panels.summon.hide();
        self.summon_open = false;
    }

    /// ⌥⇧Space (dogfood ⌃⌥⇧Space) and the menu's Show Tray.
    pub fn toggle_tray(&mut self, tx: &mut Tx) {
        if self.tray_open {
            // Plays the exit, then hides (TRY-08).
            self.tray_close(tx);
        } else {
            self.show_tray(tx.activation_token().map(str::to_owned));
        }
    }

    /// Show the Tray at the top-right of the pointer's screen. Re-placed on every show, like the
    /// Tauri app (TRY-02).
    pub fn show_tray(&mut self, activation_token: Option<String>) {
        self.tray_will_show();
        let (display, placement) = crate::placement::tray();
        self.panels.tray.place(display, placement);
        match activation_token {
            Some(token) => self.panels.tray.activate(token),
            None => self.panels.tray.open(),
        }
        self.tray_open = true;
        if self.onboarding.saw_tray() {
            self.cause.ask(crate::motion::Win::Main);
        }
    }

    /// Show the Tray beside Summon without taking focus from it, as the Tauri app's `show_tray`
    /// did (`show` + `order_front`): Summon keeps its keys, so its blur handler doesn't hide it
    /// and its "Added to tray" footer stays in view (SUM-38).
    pub fn show_tray_behind_summon(&mut self) {
        self.tray_will_show();
        let (display, placement) = crate::placement::tray();
        self.panels.tray.place(display, placement);
        self.panels.tray.show();
        self.tray_open = true;
        if self.onboarding.saw_tray() {
            self.cause.ask(crate::motion::Win::Main);
        }
    }

    pub fn hide_tray(&mut self) {
        self.panels.tray.hide();
        self.tray_open = false;
    }

    /// Bring the main board forward (menu: Open Quickboard), with its Dock icon (macOS).
    pub fn open_board(&mut self, page: Page) {
        self.page = page;
        self.handle.set_dock_icon(true);
        self.handle.open();
        self.handle.focus();
    }

    /// ⌘Q: hide the board and the Dock icon; Summon, the Tray and the menu-bar icon stay.
    pub fn hide_to_menu_bar(&mut self) {
        self.handle.hide();
        self.handle.set_dock_icon(false);
    }

    // --- Launch at login --------------------------------------------------

    /// Read whether launching at login is on (off the UI thread: it may ask an OS daemon).
    pub fn read_launch_at_login(&self) {
        let handle = self.handle.clone();
        let identity = self.launch.identity;
        let _ = rune::task::spawn("quickboard-login-item", move || {
            let on = crate::login::status(&identity).is_enabled();
            handle.update(move |s, _| s.login_item_known(on));
        });
    }

    /// Turn launching at login on or off (the menu's Open at Login). Off unless the person turns
    /// it on.
    pub fn set_launch_at_login(&mut self, on: bool) {
        let handle = self.handle.clone();
        let identity = self.launch.identity;
        let spawned = rune::task::spawn("quickboard-login-item", move || {
            let result = crate::login::set_enabled(&identity, on);
            handle.update(move |s, _| match result {
                Ok(status) => s.login_item_known(status.is_enabled()),
                Err(e) => s.status = Some(format!("Couldn't change Open at Login: {e}")),
            });
        });
        if let Err(e) = spawned {
            self.status = Some(format!("Couldn't change Open at Login: {e}"));
        }
    }

    fn login_item_known(&mut self, on: bool) {
        self.launch_at_login = Some(on);
        if let Some(tray) = &self.menu_bar {
            tray.set_menu(crate::menu_bar::menu(on));
        }
    }

    // --- Paste -------------------------------------------------------------------------------

    /// What's on the pasteboard goes to the app Summon opened over: hide the panel, wait for
    /// that app to be frontmost on Rune's timer thread, send ⌘V (SUM-04, story 48).
    pub fn paste_after_copy(&mut self, target: Option<PasteTarget>) {
        self.hide_summon();
        let Some(target) = target else {
            self.status = Some("Copied".into());
            return;
        };
        self.status = Some("Pasting…".into());
        let handle = self.handle.clone();
        paste_when_frontmost(self.launch.platform.paste.clone(), target, move |outcome| {
            handle.update(move |s, _| s.paste_done(outcome));
        });
    }

    fn paste_done(&mut self, outcome: PasteOutcome) {
        self.status = Some(match &outcome {
            PasteOutcome::Pasted { .. } => "Pasted".into(),
            PasteOutcome::TimedOut => "Copied (the previous app didn't come back)".into(),
            PasteOutcome::Failed(e) => format!("Copied, but couldn't paste: {e}"),
        });
        self.last_paste = Some(outcome);
    }
}
