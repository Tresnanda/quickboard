//! The app: one Rune `App` whose primary window is the board, with the Summon and Tray panels
//! as shared windows over the same [`AppState`], the global shortcuts, and the menu-bar icon.

use std::sync::Arc;

use rune::{App, AppSpec, KeyEvent, SharedWindowSpec, Tx, Waker, WindowOptions};

use crate::launch::Launch;
use crate::state::{AppState, Page, Panels, SUMMON, TRAY};
use crate::summon::view::summon_view;
use crate::tray::view::tray_view;
use crate::views::summon_focus;

/// The board's size and minimum, from `reference/m0/motion-catalog.md` ("Windows: sizes and
/// positions").
pub const BOARD_SIZE: (f32, f32) = (800.0, 600.0);
pub const BOARD_MIN: (f32, f32) = (640.0, 480.0);
pub const SUMMON_SIZE: (f32, f32) = (
    quickboard_theme::window::SUMMON.width,
    quickboard_theme::window::SUMMON.height,
);
pub const TRAY_SIZE: (f32, f32) = (404.0, 600.0);

/// `NSFloatingWindowLevel`: both panels float like the Tauri app's (`alwaysOnTop`).
const FLOATING_LEVEL: isize = 3;

/// Build the app for `launch`. `App::run` it, or drive it with `App::headless_runtime`.
pub fn build(launch: Launch) -> App<AppState> {
    let launch = Arc::new(launch);
    let identity = launch.identity;
    let spec = AppSpec::<AppState> {
        min_size: Some(BOARD_MIN),
        setup: Some(setup),
        poll: Some(poll),
        // `--scene settings`: open on Settings (snapshots and parity scripts).
        scenes: &[("settings", |s: &mut AppState| s.page = Page::Settings)],
        // Plus Jakarta Sans at its five weights, bundled (the theme crate's copy); the system
        // monospace for key caps, as WebKit gave `<kbd>`.
        fonts: quickboard_theme::font::FONTS,
        families: (
            quickboard_theme::font::FAMILY,
            quickboard_theme::typography::MONO,
        ),
        ..AppSpec::without_init(identity.name, BOARD_SIZE, main_view)
    };
    let mut app = App::new(spec)
        // Closing the board hides it; the menu-bar icon and the panels keep the app running.
        .keep_running()
        // The board draws under a transparent titlebar, with the traffic lights where the Tauri
        // app put them; only `.window_drag()` strips move the window (M5).
        .chrome(rune::Chrome {
            full_size_content: true,
            traffic_lights: Some(quickboard_theme::board::shell::TRAFFIC_LIGHTS),
            drag_regions: true,
        })
        .on_key_capture(board_key)
        .on_focus(board_focus)
        .app_id(identity.bundle_id)
        .global_shortcut_named(
            identity.summon_hotkey,
            "summon",
            "Show or hide Summon",
            on_summon_hotkey,
        )
        .global_shortcut_named(
            identity.tray_hotkey,
            "tray",
            "Show or hide the Tray",
            on_tray_hotkey,
        );
    // A panel closed by the OS (⌘W, the window manager) only hides (`keep_running`).
    let summon = app.shared_window(
        SharedWindowSpec::new(SUMMON, "Summon", SUMMON_SIZE, summon_view)
            .options(summon_options())
            .keep_running()
            .on_key(summon_key)
            .on_focus(summon_focus)
            .on_close(|s: &mut AppState, _| s.summon_open = false),
    );
    let tray = app.shared_window(
        SharedWindowSpec::new(TRAY, "Tray", TRAY_SIZE, tray_view)
            .options(tray_options())
            .keep_running()
            .on_key(|s: &mut AppState, ev: &KeyEvent, tx: &mut Tx| s.tray_key(ev, tx))
            .on_close(|s: &mut AppState, _| s.tray_open = false),
    );
    let handle = app.handle();
    let panels = Panels { summon, tray };
    let state_launch = Arc::clone(&launch);
    let mut app = app.init(move || AppState::new(handle, panels, state_launch));
    if launch.menu_bar {
        let handle = app.handle();
        app = app.on_ready(
            move |_| match crate::menu_bar::create(handle.clone(), identity.name) {
                Ok(tray) => handle.update(move |s, _| {
                    s.menu_bar = Some(tray);
                    s.read_launch_at_login();
                }),
                Err(e) => eprintln!("quickboard: menu-bar icon: {e}"),
            },
        );
    }
    app
}

/// The Summon hotkey's handler (⌥Space; ⌃⌥Space in dogfood).
pub fn on_summon_hotkey(s: &mut AppState, tx: &mut Tx) {
    s.toggle_summon(tx);
}

/// The Tray hotkey's handler (⌥⇧Space; ⌃⌥⇧Space in dogfood).
pub fn on_tray_hotkey(s: &mut AppState, tx: &mut Tx) {
    s.toggle_tray(tx);
}

/// Summon's keys when no control has focus (the search field normally has it, and the panel's
/// key preview runs first).
fn summon_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.summon_key(ev, tx)
}

/// The main window: [`crate::main_window::main_view`]'s layers, then the Tray's nudge and commit
/// sheet (M4), then the app's toasts over everything.
fn main_view(s: &AppState, cx: &mut rune::Cx<AppState>) -> rune::El {
    let main = crate::main_window::main_view(s, cx);
    if matches!(s.boot, crate::state::Boot::Recovery(_)) {
        return main;
    }
    let main = crate::tray::main_overlays(main, s, cx);
    let fx = crate::ui::Fx::new(s, cx);
    main.child(s.toasts.view(fx))
}

/// Every frame: expire Summon's footer message; Settings', onboarding's and the recovery
/// screen's timers; the Tray's timers; the board's toasts, timers and pictures.
fn poll(s: &mut AppState, now: f64, tx: &mut Tx) -> bool {
    let summon = s.summon_poll(now, tx);
    let m6 = s.m6_poll(now, tx);
    let tray = s.tray_poll(now, tx);
    let board = s.board_poll(now, tx);
    summon || m6 || tray || board
}

/// ⌘K and ⌘N anywhere in the board window, ahead of its fields.
fn board_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    s.board_key(ev, tx)
}

/// The board window lost focus: hide a revealed Confidential value.
fn board_focus(s: &mut AppState, focused: bool, _tx: &mut Tx) {
    if !focused {
        s.board_blurred();
    }
}

/// Runs once before the first frame, in every mode (desktop and headless): start the thumbnail
/// decoder and start opening core.
fn setup(s: &mut AppState, waker: Waker) {
    s.tray_ui.thumbs.start(waker.clone());
    s.thumbs.start(waker.clone());
    s.ui.covers.start(waker);
    if !s.core_started {
        s.core_started = true;
        crate::core_link::start(s.handle.clone(), Arc::clone(&s.launch));
    }
}

/// The Summon panel: Rune's launcher preset (hidden, borderless, transparent; on macOS a
/// non-activating `NSPanel` that moves to the active Space, full-screen Spaces included), at the
/// floating level with no shadow (SUM-01). Kept out of the Linux taskbar.
pub fn summon_options() -> WindowOptions {
    WindowOptions::launcher_panel()
        .always_on_top(true)
        .macos(|m| m.shadow(false).level(FLOATING_LEVEL))
        .linux(|l| l.skip_taskbar(true))
}

/// The Tray panel: hidden, borderless, transparent, floating; a non-activating panel on macOS
/// (TRY-01). It doesn't hide on blur, unlike Summon.
pub fn tray_options() -> WindowOptions {
    WindowOptions::default()
        .visible(false)
        .borderless(true)
        .transparent(true)
        .resizable(false)
        .always_on_top(true)
        .min_size((0.0, 0.0))
        .macos(|m| {
            m.nonactivating_panel(true)
                .shadow(false)
                .level(FLOATING_LEVEL)
        })
        .linux(|l| l.skip_taskbar(true))
}
