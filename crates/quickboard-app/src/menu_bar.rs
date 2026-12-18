//! The menu-bar (tray) icon and its menu: Open Quickboard, Summon, Show Tray, Settings, Open at
//! Login, Quit.
//!
//! The icon is created on the main thread (`App::on_ready`; macOS requires it) and kept alive in
//! [`AppState::menu_bar`]. Its callback runs on Rune's tray thread, so every event is handed to the
//! UI thread with `AppHandle::update` ([`on_event`]), which is also how tests drive the menu.

use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec, Tx};

use crate::state::{AppState, Page};

pub const OPEN: &str = "open";
pub const SUMMON: &str = "summon";
pub const SHOW_TRAY: &str = "show-tray";
pub const SETTINGS: &str = "settings";
pub const LOGIN: &str = "open-at-login";
pub const QUIT: &str = "quit";

/// The menu, with "Open at Login" checked when it is on.
pub fn menu(launch_at_login: bool) -> Vec<TrayItem> {
    vec![
        TrayItem::action(OPEN, "Open Quickboard"),
        TrayItem::action(SUMMON, "Summon"),
        TrayItem::action(SHOW_TRAY, "Show Tray"),
        TrayItem::Separator,
        TrayItem::action(SETTINGS, "Settings…"),
        TrayItem::check(LOGIN, "Open at Login", launch_at_login),
        TrayItem::Separator,
        TrayItem::action(QUIT, "Quit Quickboard"),
    ]
}

/// Create the icon. Call on the main thread.
pub fn create(handle: AppHandle<AppState>, tooltip: &str) -> Result<Tray, String> {
    let spec = TraySpec::new("quickboard", tooltip, icon())
        .tooltip(tooltip)
        .menu(menu(false));
    Tray::new(spec, move |event| on_event(&handle, event)).map_err(|e| e.to_string())
}

/// Hand a tray event to the UI thread.
pub fn on_event(handle: &AppHandle<AppState>, event: TrayEvent) {
    match event {
        // A left click opens the board, like the Tauri app's icon.
        TrayEvent::Activate { .. } => handle.update(|s, _| s.open_board(Page::Board)),
        TrayEvent::Menu(id) => handle.update(move |s, tx| menu_pick(s, &id, tx)),
        _ => {}
    }
}

/// A menu item was picked.
pub fn menu_pick(s: &mut AppState, id: &str, tx: &mut Tx) {
    match id {
        OPEN => s.open_board(Page::Board),
        SUMMON => s.toggle_summon(tx),
        SHOW_TRAY => s.show_tray(None),
        SETTINGS => s.open_board(Page::Settings),
        LOGIN => s.set_launch_at_login(!s.launch_at_login.unwrap_or(false)),
        QUIT => s.handle.quit(),
        _ => {}
    }
}

/// A 22×22 template glyph (a rounded board with two rows), drawn in code until the theme crate's
/// icon lands. Template icons are tinted by macOS for light and dark menu bars.
fn icon() -> TrayIcon {
    const N: u32 = 22;
    let mut px = vec![0u8; (N * N * 4) as usize];
    for y in 0..N {
        for x in 0..N {
            let edge = x == 3 || x == 18 || y == 4 || y == 17;
            let inside = (3..=18).contains(&x) && (4..=17).contains(&y);
            let corner = (x == 3 || x == 18) && (y == 4 || y == 17);
            let bar = (6..=15).contains(&x) && (y == 8 || y == 9 || y == 12 || y == 13);
            if (inside && edge && !corner) || bar {
                let i = ((y * N + x) * 4) as usize;
                px[i..i + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }
    }
    TrayIcon::rgba(N, N, px)
        .point_size(18.0, 18.0)
        .template(true)
}
