//! The app: one Rune `App` whose primary window is the board, with the Summon and Tray panels
//! as shared windows over the same [`AppState`], the global shortcuts, and the menu-bar icon.

use std::sync::Arc;

use rune::{
    App, AppSpec, KeyEvent, QuitReason, QuitResponse, SharedWindowSpec, Tx, Waker, WindowOptions,
};

use crate::launch::Launch;
use crate::motion::Win;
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
    let mut app = App::new(spec);
    if launch.hidden {
        // A login launch (`--hidden`): the board waits in the menu bar until it's opened, with no
        // native window until then (`AppHandle::open` creates it, shown and focused). A primary
        // window created hidden instead (`visible(false)`) kept one core busy on macOS until it
        // showed; with no window, Rune has nothing of the board's to redraw or wake for.
        app = app.windowless();
    }
    let mut app = app
        // Closing the board hides it; the menu-bar icon and the panels keep the app running.
        .keep_running()
        // ⌘Q hides the board and the Dock icon, like the Tauri app; the menu's Quit quits.
        .on_quit_request_with_reason(quit_request)
        // Reopening (Finder, Spotlight, the Dock) brings the board back.
        .on_reopen(reopen)
        // Rune ends the process without running destructors: drop the demo folder here.
        .on_quit(|s: &mut AppState, _| drop(s.demo_dir.take()))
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
            .poll(summon_window_poll)
            .on_focus(summon_focus)
            .on_close(|s: &mut AppState, _| s.summon_open = false),
    );
    let tray = app.shared_window(
        SharedWindowSpec::new(TRAY, "Tray", TRAY_SIZE, tray_view)
            .options(tray_options())
            .keep_running()
            .on_key(|s: &mut AppState, ev: &KeyEvent, tx: &mut Tx| s.tray_key(ev, tx))
            .poll(tray_window_poll)
            .on_close(|s: &mut AppState, _| s.tray_open = false),
    );
    let handle = app.handle();
    let panels = Panels { summon, tray };
    let state_launch = Arc::clone(&launch);
    let app = app.init(move || AppState::new(handle, panels, state_launch));
    let handle = app.handle();
    let started = Started {
        handle: handle.clone(),
        name: identity.name,
        hidden: launch.hidden,
        menu_bar: launch.menu_bar,
        cycle: launch.demo_flags.cycle.clone(),
    };
    if launch.hidden {
        // No window, so no `on_ready`: an update queued before `run` runs on the main thread as
        // the event loop starts (`Resumed`), before any frame.
        handle.update(move |_, _| started.run());
        app
    } else {
        // `on_ready` runs once per native window creation; the board is only created once
        // here, as it hides rather than closes.
        let mut started = Some(started);
        app.on_ready(move |_| {
            if let Some(started) = started.take() {
                started.run();
            }
        })
    }
}

/// What runs once the app has started, on the main thread: the board's first frame, or for a
/// hidden launch the event loop's start.
struct Started {
    handle: rune::AppHandle<AppState>,
    name: &'static str,
    hidden: bool,
    menu_bar: bool,
    cycle: Vec<f64>,
}

impl Started {
    fn run(self) {
        let handle = self.handle;
        if !self.cycle.is_empty() {
            demo_cycle(handle.clone(), self.cycle);
        }
        // A relaunch after an update reports in to the supervisor that started it.
        rune::handoff::signal_ready();
        if self.hidden {
            // macOS: menu bar only (accessory) until the board opens, like the Tauri app.
            handle.set_dock_icon(false);
        }
        if self.menu_bar {
            match crate::menu_bar::create(handle.clone(), self.name) {
                Ok(tray) => handle.update(move |s, _| {
                    s.menu_bar = Some(tray);
                    s.read_launch_at_login();
                }),
                Err(e) => eprintln!("quickboard: menu-bar icon: {e}"),
            }
        }
    }
}

/// `QUICKBOARD_DEMO_CYCLE`: open the board at the first time, close it at the next, and so on.
fn demo_cycle(handle: rune::AppHandle<AppState>, at: Vec<f64>) {
    let _ = std::thread::Builder::new()
        .name("quickboard-demo-cycle".into())
        .spawn(move || {
            let start = std::time::Instant::now();
            for (i, t) in at.into_iter().enumerate() {
                let wait = std::time::Duration::from_secs_f64(t.max(0.0));
                std::thread::sleep(wait.saturating_sub(start.elapsed()));
                handle.update(move |s, _| {
                    if i % 2 == 0 {
                        s.open_board(s.page);
                    } else {
                        s.handle.hide();
                    }
                });
            }
        });
}

/// ⌘Q (a person's quit) hides the board and the Dock icon and keeps the app in the menu bar,
/// as the Tauri app's "Quit" menu item did. The menu bar's Quit, an update's relaunch and a
/// logout quit for real (the first two through `AppHandle::quit`, which skips this hook).
fn quit_request(s: &mut AppState, reason: QuitReason, tx: &mut Tx) -> QuitResponse {
    if reason != QuitReason::User {
        return QuitResponse::Quit;
    }
    s.hide_to_menu_bar();
    tx.cancel_quit();
    QuitResponse::Defer
}

/// The app was opened again while it runs: with nothing on screen, show the board (and the
/// Dock icon).
fn reopen(s: &mut AppState, has_visible_windows: bool, _tx: &mut Tx) -> bool {
    if has_visible_windows {
        return false;
    }
    s.open_board(s.page);
    true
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

/// The main window: [`crate::main_window::main_view`]'s layers, then the Tray's commit sheet (M4),
/// then the app's toasts over everything.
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
    if s.cause.take(Win::Main) {
        tx.animated();
    }
    let summon = s.summon_poll(now, tx);
    let m6 = s.m6_poll(now, tx);
    let tray = s.tray_poll(now, tx);
    let board = s.board_poll(now, tx);
    let confetti = s.confetti.poll(now, tx);
    summon || m6 || tray || board || confetti
}

/// The Summon window's own poll: animate a commit another window or a task caused there
/// ([`crate::motion::Cause`]).
fn summon_window_poll(s: &mut AppState, _now: f64, tx: &mut Tx) -> bool {
    if s.cause.take(Win::Summon) {
        tx.animated();
    }
    false
}

/// The Tray window's own poll, as [`summon_window_poll`].
fn tray_window_poll(s: &mut AppState, _now: f64, tx: &mut Tx) -> bool {
    if s.cause.take(Win::Tray) {
        tx.animated();
    }
    false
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

/// Runs once before the first frame, in every mode (desktop and headless): start the picture
/// decoders on one queue and start opening core.
fn setup(s: &mut AppState, waker: Waker) {
    let images = crate::images::ImageQueue::default();
    s.tray_ui.thumbs.start(waker.clone(), images.clone());
    s.thumbs.start(waker.clone(), images.clone());
    s.ui.covers.start(waker, images);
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
