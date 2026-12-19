//! The main window's layers (M6): the recovery screen instead of everything when core needs the
//! recovery key; otherwise the board ([`crate::board::view::board_view`], M5's shell, with
//! Settings in its main card) with onboarding over it while it runs, and Settings' dialogs on
//! top. `app` lays the Tray's commit sheet over all of it ([`crate::tray::main_overlays`]).

use rune::{col, Cx, El};

use crate::state::{AppState, Boot};

/// The main window's view (`AppSpec::view`).
pub fn main_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    if matches!(s.boot, Boot::Recovery(_)) {
        return crate::recovery::view::recovery_screen(s, cx);
    }
    let board = crate::board::view::board_view(s, cx);
    let mut root = col()
        .key("main")
        .w_full()
        .h_full()
        .child(board)
        // Where the pointer is, for bursts fired from a click (the view doesn't read it).
        .on_pointer_move_local(
            |s: &mut AppState, p: rune::PointerEvent, tx: &mut rune::Tx| {
                s.pointer = (p.x, p.y);
                tx.live_only();
            },
        );
    if let Some(onboarding) = crate::onboarding::view::overlay(s, cx) {
        root = root.child(onboarding);
    }
    root = root.children(crate::settings::view::settings_overlays(s, cx));
    // Confetti flies over everything in the window (z-400 in v0.2.5).
    let size = cx.window_size();
    if let Some(confetti) = s.confetti.view(size) {
        root = root.child(confetti);
    }
    root
}
