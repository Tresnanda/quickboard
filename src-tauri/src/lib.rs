// Domain logic, persistence and crypto live in the `quickboard-core` crate;
// this crate holds the Tauri/AppKit shell and the macOS platform seams.

// The Touch ID `Authorizer` (LocalAuthentication, ADR 0001).
mod confidential;

// The keyring-backed DEK `KeyProvider`.
pub mod keyring_dek;

// IPC commands: thin wrappers over `quickboard_core::Core`.
pub mod commands;

// The macOS `Pasteboard` core writes through, and the clipboard-history poll.
mod pasteboard;

// Phase 1 "Summon anywhere": macOS focus capture/restore for the panel.
pub mod summon;

use std::sync::atomic::{AtomicBool, Ordering};

/// Set by the tray's "Quit" before `app.exit(0)` so a real quit is let through.
/// Everything else that requests app exit — Cmd+Q, last window closed — means
/// "go to the menu bar," not "die." We can't trust `ExitRequested`'s `code` to
/// tell them apart reliably across macOS/Tauri versions, so we gate on this
/// explicit intent instead.
pub(crate) static WANTS_QUIT: AtomicBool = AtomicBool::new(false);

/// Set by the recovery screen once it has rendered. If it never does (the
/// webview failed to load), the old error dialog is shown instead.
pub(crate) static RECOVERY_UI_READY: AtomicBool = AtomicBool::new(false);

/// How long the recovery screen gets to render before the fallback dialog.
const RECOVERY_UI_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

/// When `run()` started, for the startup timing log.
static LAUNCHED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// One startup timing line on stderr (`quickboard: startup +<ms> <what>`),
/// so a launch can be measured without a profiler. Cheap; always on.
pub(crate) fn startup_mark(what: &str) {
    if let Some(t) = LAUNCHED.get() {
        eprintln!("quickboard: startup +{}ms {what}", t.elapsed().as_millis());
    }
}

/// Times the keychain read, the one startup step that can block on a
/// system prompt (an unsigned or re-signed build asks for keychain access).
struct TimedKeys<'a>(&'a dyn quickboard_core::platform::KeyProvider);

impl quickboard_core::platform::KeyProvider for TimedKeys<'_> {
    fn load(&self) -> Result<Option<quickboard_core::crypto::DataKey>, quickboard_core::platform::KeyError> {
        startup_mark("keychain read start");
        let r = self.0.load();
        startup_mark("keychain read done");
        r
    }

    fn store(&self, key: &quickboard_core::crypto::DataKey) -> Result<(), quickboard_core::platform::KeyError> {
        self.0.store(key)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = LAUNCHED.set(std::time::Instant::now());
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Launch-at-login so the global summon works without opening the app first.
        // The login item launches with `--hidden` → no main window pops up at login.
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        // Drag plugin: used by the real app for file drag-out from items.
        .plugin(tauri_plugin_drag::init())
        // Plan 2, Task 6: native file picker for the Add-item dialog.
        .plugin(tauri_plugin_dialog::init())
        // In-app auto-update: checks GitHub Releases and self-installs. `process`
        // backs the JS relaunch() after an update is applied.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        // Phase 1 "Summon anywhere": a global hotkey toggles the quick-find panel.
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    use tauri_plugin_global_shortcut::{Code, Modifiers, ShortcutState};
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    if shortcut.matches(Modifiers::ALT | Modifiers::SHIFT, Code::Space) {
                        toggle_tray(app);
                    } else if shortcut.matches(Modifiers::ALT, Code::Space) {
                        toggle_summon(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            use tauri::Manager;
            startup_mark("setup (plugins and windows created)");
            // Resolve the app data + temp directories core keeps its files in.
            let paths = quickboard_core::Paths {
                data_dir: app.path().app_data_dir()
                    .map_err(|e| Box::<dyn std::error::Error>::from(e.to_string()))?,
                temp_dir: app.path().temp_dir()
                    .map_err(|e| Box::<dyn std::error::Error>::from(e.to_string()))?,
            };

            // Open the core: load the DEK from the OS keyring (core mints one
            // ONLY on "no entry" with an empty data folder), check it against the
            // data, snapshot + migrate the format, open the encrypted store.
            let opened = keyring_dek::KeyringKeyProvider::new(keyring_dek::SERVICE)
                .map_err(quickboard_core::OpenError::Key)
                .and_then(|keys| quickboard_core::Core::open(paths.clone(), &TimedKeys(&keys)));
            startup_mark("core open done");
            let core = match opened {
                Ok(core) => core,
                Err(quickboard_core::OpenError::Recovery) => {
                    // The keychain lost the key but the data is here: show the
                    // recovery screen in the main window (enter the recovery
                    // key, or quit). Nothing else starts. The error dialog is
                    // the fallback if that screen never renders.
                    let message = quickboard_core::OpenError::Recovery.to_string();
                    eprintln!("quickboard: cannot open data: {message}");
                    app.manage(commands::Startup::Recovery { paths });
                    enter_recovery_mode(app, message)?;
                    return Ok(());
                }
                Err(e) => {
                    // Refuse to start: a wrong key, a keychain failure or a
                    // failed migration. Core changed nothing; show why and
                    // quit when dismissed.
                    let message = e.to_string();
                    eprintln!("quickboard: cannot open data: {message}");
                    show_fatal_dialog(app.handle(), message);
                    return Ok(());
                }
            };
            app.manage(commands::Startup::Ready);

            // Forward core's change events to every window as `core:<name>`
            // (core:items, core:taxonomy, core:appearance, core:clips,
            // core:tray, core:settings). They replace the webviews' own
            // broadcasts: each window refetches what it shows.
            {
                use tauri::Emitter;
                let handle = app.handle().clone();
                core.subscribe(move |change| {
                    let _ = handle.emit(&format!("core:{}", change.name()), change);
                });
            }

            // Register the core as managed state; commands share it via the Arc.
            let core = std::sync::Arc::new(core);
            app.manage(core.clone());

            // Global hotkey: ⌥Space summons the quick-find panel over any app.
            #[cfg(desktop)]
            {
                use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
                let summon = Shortcut::new(Some(Modifiers::ALT), Code::Space);
                let _ = app.global_shortcut().register(summon);
                let tray = Shortcut::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::Space);
                let _ = app.global_shortcut().register(tray);
            }

            // Turn the panel into a non-activating NSPanel (floats over all spaces /
            // fullscreen, receives keyboard without activating the app).
            if let Some(summon) = app.get_webview_window("summon") {
                crate::summon::make_panel(&summon);
            }
            // The floating tray is a non-KEY panel so clicking it never steals focus.
            if let Some(tray) = app.get_webview_window("tray") {
                crate::summon::make_float_panel(&tray);
            }

            // Background clipboard-history watcher (idle until the opt-in setting
            // turns it on); capture, dedupe and self-write skipping are core's.
            crate::pasteboard::start_clipboard_watch(app.handle().clone(), core.clone());

            // Inset the traffic lights so they sit roomily in the sidebar card, and
            // keep them there across resizes (macOS re-lays them out otherwise).
            if let Some(main) = app.get_webview_window("main") {
                crate::summon::position_traffic_lights(&main, 18.0, 18.0);
                let mw = main.clone();
                main.on_window_event(move |event| {
                    if matches!(event, tauri::WindowEvent::Resized(_)) {
                        crate::summon::position_traffic_lights(&mw, 18.0, 18.0);
                    }
                });
            }

            // Menu-bar tray — quickboard lives here as a background utility.
            {
                use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
                use tauri::tray::TrayIconBuilder;
                let open_i = MenuItem::with_id(app, "tray_open", "Open quickboard", true, None::<&str>)?;
                let summon_i = MenuItem::with_id(app, "tray_summon", "Summon  (⌥Space)", true, None::<&str>)?;
                let shelf_i = MenuItem::with_id(app, "tray_shelf", "Show tray  (⌥⇧Space)", true, None::<&str>)?;
                let quit_i = MenuItem::with_id(app, "tray_quit", "Quit quickboard", true, None::<&str>)?;
                let menu = Menu::with_items(app, &[&open_i, &summon_i, &shelf_i, &PredefinedMenuItem::separator(app)?, &quit_i])?;
                let mut tray = TrayIconBuilder::with_id("main")
                    .tooltip("quickboard")
                    .menu(&menu)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "tray_open" => {
                            // Reopening from the menu bar brings the dock icon back.
                            #[cfg(target_os = "macos")]
                            let _ = app.set_dock_visibility(true);
                            if let Some(main) = app.get_webview_window("main") {
                                let _ = main.show();
                                let _ = main.set_focus();
                            }
                        }
                        "tray_summon" => toggle_summon(app),
                        "tray_shelf" => {
                            let _ = commands::show_tray(app.clone());
                        }
                        "tray_quit" => {
                            WANTS_QUIT.store(true, Ordering::SeqCst);
                            app.exit(0);
                        }
                        _ => {}
                    });
                if let Some(icon) = app.default_window_icon() {
                    tray = tray.icon(icon.clone());
                }
                let _tray = tray.build(app)?;
            }

            // App menu. macOS routes Cmd+Q through the menu's Quit item, which
            // terminates WITHOUT firing RunEvent::ExitRequested — so prevent_exit()
            // never runs. Own the menu instead: a custom Quit that HIDES to the menu
            // bar (⌥Space + tray stay alive), plus the standard Edit items so
            // Cmd+C/V/X/A keep working in text fields. A real quit is the tray's "Quit".
            {
                use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
                let quit_hide = MenuItem::with_id(app, "app_quit_hide", "Quit quickboard", true, Some("CmdOrCtrl+Q"))?;
                let app_menu = Submenu::with_items(
                    app,
                    "quickboard",
                    true,
                    &[
                        &PredefinedMenuItem::hide(app, None)?,
                        &PredefinedMenuItem::hide_others(app, None)?,
                        &PredefinedMenuItem::show_all(app, None)?,
                        &PredefinedMenuItem::separator(app)?,
                        &quit_hide,
                    ],
                )?;
                let edit_menu = Submenu::with_items(
                    app,
                    "Edit",
                    true,
                    &[
                        &PredefinedMenuItem::undo(app, None)?,
                        &PredefinedMenuItem::redo(app, None)?,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::cut(app, None)?,
                        &PredefinedMenuItem::copy(app, None)?,
                        &PredefinedMenuItem::paste(app, None)?,
                        &PredefinedMenuItem::select_all(app, None)?,
                    ],
                )?;
                let window_menu = Submenu::with_items(
                    app,
                    "Window",
                    true,
                    &[&PredefinedMenuItem::minimize(app, None)?, &PredefinedMenuItem::close_window(app, None)?],
                )?;
                app.set_menu(Menu::with_items(app, &[&app_menu, &edit_menu, &window_menu])?)?;
                app.on_menu_event(|app, event| {
                    if event.id() == "app_quit_hide" {
                        use tauri::Manager;
                        if let Some(main) = app.get_webview_window("main") {
                            let _ = main.hide();
                        }
                        #[cfg(target_os = "macos")]
                        let _ = app.set_dock_visibility(false);
                    }
                });
            }

            // Background-app behavior: the main window starts hidden (config) so a
            // login launch is silent. Show it on a normal launch; closing it just
            // hides it (the app keeps running so the summon stays available).
            if let Some(main) = app.get_webview_window("main") {
                let hidden_launch = std::env::args().any(|a| a == "--hidden");
                let m = main.clone();
                main.on_window_event(move |e| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                        api.prevent_close();
                        let _ = m.hide();
                    }
                });
                if !hidden_launch {
                    let _ = main.show();
                    let _ = main.set_focus();
                } else {
                    // Silent login launch: no window is shown, so live in the menu bar
                    // only (no dock icon) until the user opens quickboard.
                    #[cfg(target_os = "macos")]
                    let _ = app.handle().set_dock_visibility(false);
                }
            }
            startup_mark("setup done");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Items
            commands::list_items,
            commands::add_text_item,
            commands::add_file_item,
            commands::update_item,
            commands::set_pinned,
            commands::delete_item,
            commands::set_environment,
            commands::get_text_value,
            commands::get_image_data_url,
            commands::copy_item,
            commands::file_to_temp,
            commands::read_image_as_data_url,
            // Environments, Categories, appearance
            commands::list_environments,
            commands::list_categories,
            commands::create_environment,
            commands::rename_environment,
            commands::delete_environment,
            commands::rename_categories,
            commands::delete_categories,
            commands::list_appearance,
            commands::set_appearance,
            commands::set_cover,
            commands::get_cover,
            // Settings, profile, flags, one-time localStorage import
            commands::get_settings,
            commands::update_settings,
            commands::get_profile,
            commands::update_profile,
            commands::get_flags,
            commands::update_flags,
            commands::import_legacy,
            // Clipboard history
            commands::list_clips,
            commands::remove_clips,
            commands::clear_clips,
            commands::restore_clips,
            commands::clip_thumbnail,
            commands::clip_image,
            commands::clip_to_temp,
            commands::copy_clip,
            // Tray
            commands::tray_entries,
            commands::tray_lanes,
            commands::tray_add_item,
            commands::tray_add_text,
            commands::tray_add_data_url,
            commands::tray_add_clip,
            commands::tray_remove,
            commands::tray_clear,
            commands::tray_restore,
            commands::tray_move,
            commands::tray_add_lane,
            commands::tray_rename_lane,
            commands::tray_remove_lane,
            commands::tray_discard,
            commands::tray_commit,
            commands::tray_image,
            commands::tray_file_to_temp,
            commands::release_drag_files,
            // Backup
            commands::export_backup,
            commands::preview_backup,
            commands::import_backup,
            // Windows, paste-at-cursor, drag-out, system
            commands::summon_paste_item,
            commands::summon_paste_clip,
            commands::summon_hide,
            commands::tray_paste_entry,
            commands::tray_paste_item,
            commands::tray_paste_clip,
            commands::set_autostart,
            commands::get_autostart,
            commands::write_drag_icon,
            commands::stage_text_file,
            commands::start_multi_drag,
            commands::show_tray,
            commands::open_commit,
            commands::hide_tray,
            commands::accessibility_trusted,
            commands::open_accessibility_settings,
            // Startup mode, recovery key, quarantine notice
            commands::startup_state,
            commands::recovery_screen_shown,
            commands::restore_recovery_key,
            commands::recovery_status,
            commands::create_recovery_key,
            commands::confirm_recovery_key,
            commands::quarantine_notice,
            commands::dismiss_quarantine_notice,
            commands::quit_app,
            commands::restart_app,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            use tauri::Manager;
            match event {
                // Clicking the dock icon (with the main window hidden) re-opens it.
                tauri::RunEvent::Reopen { .. } => {
                    #[cfg(target_os = "macos")]
                    let _ = app.set_dock_visibility(true);
                    if let Some(main) = app.get_webview_window("main") {
                        let _ = main.show();
                        let _ = main.set_focus();
                    }
                }
                // Background menu-bar utility: Cmd+Q (and last-window-closed) request an
                // app exit, but we keep the process alive — just hide the main window —
                // so the ⌥Space summon and the tray stay available. Only the tray's
                // "Quit quickboard" (which sets WANTS_QUIT) is a real quit; everything
                // else is prevented.
                // Defensive: the tray's "Quit" sets WANTS_QUIT before app.exit(0) (a
                // real quit, let through). Anything else that reaches an app-level exit
                // request — e.g. the last window closing — is kept alive. (Cmd+Q no
                // longer lands here; the app menu hides instead — see setup.)
                tauri::RunEvent::ExitRequested { api, .. } => {
                    if !WANTS_QUIT.load(Ordering::SeqCst) {
                        api.prevent_exit();
                        if let Some(main) = app.get_webview_window("main") {
                            let _ = main.hide();
                        }
                        #[cfg(target_os = "macos")]
                        let _ = app.set_dock_visibility(false);
                    }
                }
                _ => {}
            }
        });
}

/// The old "can't open your data" dialog: quit when dismissed.
fn show_fatal_dialog(handle: &tauri::AppHandle, message: String) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
    let h = handle.clone();
    handle
        .dialog()
        .message(message)
        .title("Quickboard can't open your data")
        .kind(MessageDialogKind::Error)
        .show(move |_| {
            WANTS_QUIT.store(true, Ordering::SeqCst);
            h.exit(1);
        });
}

/// Start in recovery mode: only the main window, showing the recovery screen
/// (`src/components/RecoveryScreen.tsx`). No hotkeys, panels, tray icon or
/// clipboard watch, since there is no core. Closing the window or ⌘Q quits.
fn enter_recovery_mode(app: &mut tauri::App, message: String) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::menu::{Menu, PredefinedMenuItem, Submenu};
    use tauri::Manager;

    // The Edit items make ⌘V work in the code field.
    let app_menu = Submenu::with_items(app, "quickboard", true, &[&PredefinedMenuItem::quit(app, None)?])?;
    let edit_menu = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    app.set_menu(Menu::with_items(app, &[&app_menu, &edit_menu])?)?;

    if let Some(main) = app.get_webview_window("main") {
        crate::summon::position_traffic_lights(&main, 18.0, 18.0);
        let handle = app.handle().clone();
        main.on_window_event(move |e| {
            if let tauri::WindowEvent::CloseRequested { .. } = e {
                WANTS_QUIT.store(true, Ordering::SeqCst);
                handle.exit(0);
            }
        });
        #[cfg(target_os = "macos")]
        let _ = app.handle().set_dock_visibility(true);
        let _ = main.show();
        let _ = main.set_focus();
    }

    // Fallback: if the screen hasn't rendered in time, the webview is broken;
    // show the old dialog so the user still learns why and can quit.
    let handle = app.handle().clone();
    std::thread::spawn(move || {
        std::thread::sleep(RECOVERY_UI_TIMEOUT);
        if !RECOVERY_UI_READY.load(Ordering::SeqCst) {
            eprintln!("quickboard: recovery screen did not load; showing the fallback dialog");
            let h = handle.clone();
            let _ = handle.run_on_main_thread(move || show_fatal_dialog(&h, message));
        }
    });
    Ok(())
}

/// Show/hide the floating tray (shelf) window.
fn toggle_tray(app: &tauri::AppHandle) {
    use tauri::Manager;
    if let Some(win) = app.get_webview_window("tray") {
        if win.is_visible().unwrap_or(false) {
            // ask the webview to animate out; it hides the window when done
            use tauri::Emitter;
            let _ = win.emit("tray:close", ());
        } else {
            let _ = commands::show_tray(app.clone());
        }
    }
}

/// Show/hide the always-available quick-find panel window.
fn toggle_summon(app: &tauri::AppHandle) {
    use tauri::Manager;
    if let Some(win) = app.get_webview_window("summon") {
        if win.is_visible().unwrap_or(false) {
            let _ = win.hide();
        } else {
            // Remember the app the user is in (safety net for the paste).
            crate::summon::capture_frontmost();
            // AppKit must be touched on the main thread: position on the cursor's
            // screen, show as a key panel WITHOUT activating the app, then reset.
            let w = win.clone();
            let _ = app.run_on_main_thread(move || {
                use tauri::{Emitter, Manager};
                crate::summon::position_on_cursor_screen(&w);
                let _ = w.show();
                crate::summon::make_key(&w);
                // global emit so the onboarding (main window) can react to the summon too
                let _ = w.app_handle().emit("summon:open", ());
            });
        }
    }
}
