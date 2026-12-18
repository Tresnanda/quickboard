//! The main window's layers (M6): the recovery screen instead of everything when core needs the
//! recovery key; otherwise the board ([`crate::views::board_view`], M5's) with onboarding over
//! it while it runs, and Settings' dialogs and toasts on top.

use rune::{col, Cx, El};

use crate::state::{AppState, Boot};

/// The main window's view (`AppSpec::view`).
pub fn main_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    if matches!(s.boot, Boot::Recovery(_)) {
        return crate::recovery::view::recovery_screen(s, cx);
    }
    let board = crate::views::board_view(s, cx);
    let mut root = col().key("main").w_full().h_full().child(board);
    if let Some(onboarding) = crate::onboarding::view::overlay(s, cx) {
        root = root.child(onboarding);
    }
    root.children(crate::settings::view::settings_overlays(s, cx))
}
