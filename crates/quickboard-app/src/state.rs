//! The app's one state, shared by all three windows (`App::shared_window`): what core last
//! reported ([`Board`]), how far startup got ([`Boot`]), and which panels are showing.
//!
//! Mutations come from three places, all on the UI thread: window handlers, global shortcuts and
//! `AppHandle::update` closures queued by background work (core events, picks, the menu-bar
//! icon). Nothing here blocks: anything that can (core, the keychain, Touch ID, the pasteboard)
//! runs on a Rune task and lands back through `AppHandle::update`.

use std::sync::Arc;

use quickboard_core::platform::PasteTarget;
use quickboard_core::{Category, Change, Clip, Core, Environment, Item, OpenError, TrayEntry};
use rune::{Align, AppHandle, DisplayTarget, OverlayPlacement, ScreenEdge, Tx, WindowHandle};

use crate::launch::Launch;
use crate::paste::{paste_when_frontmost, PasteOutcome};

/// What the views show of core: Items without bodies, the taxonomy, clips and Tray entries.
#[derive(Clone, Debug, Default)]
pub struct Board {
    pub items: Vec<Item>,
    pub environments: Vec<Environment>,
    pub categories: Vec<Category>,
    pub clips: Vec<Clip>,
    pub tray: Vec<TrayEntry>,
}

/// A refetch of the parts of [`Board`] some changes touched. Built off the UI thread.
#[derive(Debug, Default)]
pub struct BoardPatch {
    pub items: Option<Vec<Item>>,
    pub taxonomy: Option<(Vec<Environment>, Vec<Category>)>,
    pub clips: Option<Vec<Clip>>,
    pub tray: Option<Vec<TrayEntry>>,
}

impl Board {
    /// Everything, from core. Blocks on core's lock: call it off the UI thread.
    pub fn load(core: &Core) -> Result<Board, String> {
        Ok(Board {
            items: core.list_items()?,
            environments: core.list_environments()?,
            categories: core.list_categories()?,
            clips: core.list_clips()?,
            tray: core.tray_entries()?,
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
        if any(|c| matches!(c, Change::Clips)) {
            patch.clips = Some(core.list_clips()?);
        }
        if any(|c| matches!(c, Change::Tray)) {
            patch.tray = Some(core.tray_entries()?);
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
        if let Some(clips) = patch.clips {
            self.clips = clips;
        }
        if let Some(tray) = patch.tray {
            self.tray = tray;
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
    /// minted or changed. M6 replaces the placeholder screen with the recovery-key flow.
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
    /// Placeholder until M6.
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
    /// A pick is in flight (it may be showing Touch ID): Summon stays open on blur.
    pub pick_busy: bool,
    /// The last pick or paste result, shown in Summon and the board's footer.
    pub status: Option<String>,
    pub last_paste: Option<PasteOutcome>,
    /// Whether launching at login is on, once known (read off the UI thread at startup).
    pub launch_at_login: Option<bool>,
    /// The menu-bar icon, kept alive here (dropping it removes the icon).
    pub menu_bar: Option<rune::Tray>,
    /// `--demo`: the throwaway data folder, removed when the app exits.
    pub demo_dir: Option<tempfile::TempDir>,
}

impl AppState {
    pub fn new(handle: AppHandle<AppState>, panels: Panels, launch: Arc<Launch>) -> Self {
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
            status: None,
            last_paste: None,
            launch_at_login: None,
            menu_bar: None,
            demo_dir: None,
        }
    }

    // --- Core --------------------------------------------------------------

    /// Core opened: keep it and its first snapshot.
    pub fn core_ready(
        &mut self,
        core: Arc<Core>,
        board: Board,
        demo_dir: Option<tempfile::TempDir>,
    ) {
        self.core = Some(core);
        self.board = board;
        self.boot = Boot::Ready;
        self.demo_dir = demo_dir;
    }

    /// A refetch after core events landed.
    pub fn apply_patch(&mut self, patch: Result<BoardPatch, String>) {
        self.events_applied += 1;
        match patch {
            Ok(p) => self.board.apply(p),
            Err(e) => self.status = Some(format!("Couldn't refresh: {e}")),
        }
    }

    // --- Panels ------------------------------------------------------------

    /// ⌥Space (dogfood ⌃⌥Space) and the menu's Summon: show or hide the Summon panel.
    pub fn toggle_summon(&mut self, tx: &mut Tx) {
        if self.summon_open {
            self.hide_summon();
        } else {
            self.show_summon(tx.activation_token().map(str::to_owned));
        }
    }

    /// Remember the frontmost app (where a pick pastes), place the panel on the pointer's
    /// screen, a third of the way down, and show it without activating the app.
    pub fn show_summon(&mut self, activation_token: Option<String>) {
        self.paste_target = self.launch.platform.paste.remember_foreground();
        self.status = None;
        self.panels.summon.place(
            DisplayTarget::UnderPointer,
            OverlayPlacement::Edge {
                edge: ScreenEdge::Top,
                margin: SUMMON_TOP,
                align: Align::Center,
                inset: 0.0,
            },
        );
        match activation_token {
            Some(token) => self.panels.summon.activate(token),
            None => self.panels.summon.open(),
        }
        self.summon_open = true;
    }

    pub fn hide_summon(&mut self) {
        self.panels.summon.hide();
        self.summon_open = false;
    }

    /// ⌥⇧Space (dogfood ⌃⌥⇧Space) and the menu's Show Tray.
    pub fn toggle_tray(&mut self, tx: &mut Tx) {
        if self.tray_open {
            self.hide_tray();
        } else {
            self.show_tray(tx.activation_token().map(str::to_owned));
        }
    }

    /// Show the Tray at the top-right of the pointer's screen. Re-placed on every show, like the
    /// Tauri app (TRY-02).
    pub fn show_tray(&mut self, activation_token: Option<String>) {
        self.panels.tray.place(
            DisplayTarget::UnderPointer,
            OverlayPlacement::Edge {
                edge: ScreenEdge::Top,
                margin: TRAY_MARGIN,
                align: Align::End,
                inset: TRAY_MARGIN,
            },
        );
        match activation_token {
            Some(token) => self.panels.tray.activate(token),
            None => self.panels.tray.open(),
        }
        self.tray_open = true;
    }

    pub fn hide_tray(&mut self) {
        self.panels.tray.hide();
        self.tray_open = false;
    }

    /// Bring the main board forward (menu: Open Quickboard).
    pub fn open_board(&mut self, page: Page) {
        self.page = page;
        self.handle.open();
        self.handle.focus();
    }

    // --- Launch at login --------------------------------------------------

    /// Read whether launching at login is on (off the UI thread: it may ask an OS daemon).
    pub fn read_launch_at_login(&self) {
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-login-item", move || {
            let on = rune::login_item::status().is_enabled();
            handle.update(move |s, _| s.login_item_known(on));
        });
    }

    /// Turn launching at login on or off (the menu's Open at Login). Off unless the person turns
    /// it on.
    pub fn set_launch_at_login(&mut self, on: bool) {
        let handle = self.handle.clone();
        let spawned = rune::task::spawn("quickboard-login-item", move || {
            let result = rune::login_item::set_enabled(on);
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

    // --- Pick and paste ----------------------------------------------------

    /// Summon's pick: put the Item on the pasteboard through core (Touch ID first when it's
    /// Confidential), then hide the panel and paste into the remembered app. The copy runs on a
    /// Rune task because the gate can block on the system prompt; the panel stays open meanwhile.
    pub fn pick(&mut self, id: String) {
        let (Some(core), false) = (self.core.clone(), self.pick_busy) else {
            return;
        };
        self.pick_busy = true;
        let platform = self.launch.platform.clone();
        let handle = self.handle.clone();
        let target = self.paste_target;
        let spawned = rune::task::spawn("quickboard-pick", move || {
            let copied = core.copy_item(&id, &*platform.authorizer, &*platform.pasteboard);
            handle.update(move |s, _| s.after_copy(copied, target));
        });
        if let Err(e) = spawned {
            self.pick_busy = false;
            self.status = Some(format!("Couldn't copy: {e}"));
        }
    }

    fn after_copy(&mut self, copied: Result<(), String>, target: Option<PasteTarget>) {
        self.pick_busy = false;
        if let Err(e) = copied {
            // The panel stays open so the person keeps their place (spec #7, story 50).
            self.status = Some(format!("Couldn't copy: {e}"));
            return;
        }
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

/// Summon's distance from the top of the screen. The Tauri panel sat `(screen.h − 540) / 3`
/// down (SUM-01); M3 derives it from the display.
const SUMMON_TOP: f32 = 147.0;
/// The Tray's margin from the screen's top-right corner (TRY-02).
const TRAY_MARGIN: f32 = 22.0;
