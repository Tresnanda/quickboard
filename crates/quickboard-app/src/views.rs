//! Small view helpers the screens share: how an Item reads, what the board card shows until core
//! is open, the panels' status line, and Summon's blur handler.
//!
//! Keys are stable and the same in every window, so tests and agents find rows by Item id:
//! `item-<id>` (Items), `entry-<id>` (Tray Shelf), `clip-<id>` (Clipboard lane).

use quickboard_core::Item;
use rune::tok::{self, type_, Theme};
use rune::{text, Cx, El, Tx};

use crate::state::{AppState, Boot};

fn note(key: &str, body: String, t: &Theme) -> El {
    text(body)
        .key(key.to_owned())
        .wrap()
        .font(type_::BODY)
        .color(t.text_secondary)
}

/// How an Item reads in a row and to assistive tech.
pub fn item_label(item: &Item) -> String {
    let mut label = item.label.clone();
    if item.pinned {
        label.push_str(" · Pinned");
    }
    if item.confidential {
        label.push_str(" · Confidential");
    }
    label
}

/// What the board card shows until core is open, or instead of the board when it can't open.
/// A missing key never gets here: the recovery screen replaces the whole window
/// ([`crate::main_window`]).
fn boot_state(s: &AppState, t: &Theme) -> Option<El> {
    match &s.boot {
        Boot::Ready | Boot::Recovery(_) => None,
        Boot::Opening => Some(note("boot-opening", "Opening your board…".into(), t)),
        Boot::Failed(message) => Some(note(
            "boot-failed",
            format!("Quickboard couldn't open: {message}"),
            t,
        )),
    }
}

/// What the board shows instead of itself until core is open, or when it can't open.
pub fn boot_page(s: &AppState, cx: &mut Cx<AppState>) -> Option<El> {
    let t = tok::theme(cx.env().system_dark);
    boot_state(s, &t)
}

/// Which panels show, as text for assistive tech, agents and tests ("Summon shown · Tray
/// hidden"), and the last pick or paste result.
pub fn panels_status(s: &AppState) -> String {
    let shown = |open: bool| if open { "shown" } else { "hidden" };
    let mut out = format!(
        "Summon {} · Tray {}",
        shown(s.summon_open),
        shown(s.tray_open)
    );
    if let Some(st) = &s.status {
        out.push_str(" · ");
        out.push_str(st);
    }
    out
}

/// Summon hides when it loses focus, except while a pick is in flight (Touch ID may be up).
pub fn summon_focus(s: &mut AppState, focused: bool, _tx: &mut Tx) {
    if !focused && s.summon_open && !s.pick_busy {
        s.hide_summon();
    }
}
