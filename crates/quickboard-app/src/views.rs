//! Placeholder views for the board and the Tray (M2): a title and the Items from core, keyed and
//! accessible, plus startup and recovery states. M4–M6 replace them with the real screens; the
//! Summon panel is [`crate::summon::view`] (M3).
//!
//! Keys are stable and the same in every window, so tests and agents find rows by Item id:
//! `item-<id>` (Items), `entry-<id>` (Tray Shelf), `clip-<id>` (Clipboard lane).

use quickboard_core::Item;
use rune::tok::{self, type_, Theme};
use rune::{col, row, text, Cx, El, Key, KeyEvent, ScrollSpec, Tx};

use crate::state::{AppState, Boot};

fn theme(cx: &Cx<AppState>) -> Theme {
    tok::theme(cx.env().system_dark)
}

fn title(label: &str, t: &Theme) -> El {
    text(label.to_owned())
        .key("title")
        .role("heading")
        .font(type_::TITLE)
        .color(t.text)
}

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

fn item_row(item: &Item, t: &Theme) -> El {
    let place = if item.category.is_empty() {
        item.environment.clone()
    } else {
        format!("{} / {}", item.environment, item.category)
    };
    row()
        .key(format!("item-{}", item.id))
        .role("listitem")
        .label(item_label(item))
        .h(36.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .radius(8.0)
        .fill(t.card)
        .child(
            text(item_label(item))
                .font(type_::BODY)
                .color(t.text)
                .grow(1.0)
                .truncate(),
        )
        .child(text(place).font(type_::LABEL).color(t.text_secondary))
}

fn item_list(items: &[Item], t: &Theme) -> El {
    let mut list = col().key("items").role("list").label("Items").gap(4.0);
    for item in items {
        list = list.child(item_row(item, t));
    }
    list
}

/// What every window shows until core is open, or instead of it when it can't open.
fn boot_state(s: &AppState, t: &Theme) -> Option<El> {
    match &s.boot {
        Boot::Ready => None,
        Boot::Opening => Some(note("boot-opening", "Opening your board…".into(), t)),
        Boot::Recovery(message) => Some(
            col()
                .key("recovery")
                .role("group")
                .label("Recovery needed")
                .gap(8.0)
                .child(
                    text("Recovery needed")
                        .key("recovery-title")
                        .role("heading")
                        .font(type_::TITLE)
                        .color(t.text),
                )
                .child(note("recovery-message", message.clone(), t))
                .child(note(
                    "recovery-next",
                    "Nothing was changed. Recovery with your recovery key arrives in a later \
                     milestone."
                        .into(),
                    t,
                )),
        ),
        Boot::Failed(message) => Some(note(
            "boot-failed",
            format!("Quickboard couldn't open: {message}"),
            t,
        )),
    }
}

fn window(key: &str, t: &Theme) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(12.0)
        .fill(t.bg)
}

fn scroll(list: El) -> El {
    list.scroll(ScrollSpec::default()).shrink().min_h(0.0)
}

/// The main board window: [`crate::board`] (M5).
pub fn board_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    crate::board::view::board_view(s, cx)
}

/// What the board shows instead of itself until core is open, or when it can't open (the
/// recovery screen is M6's).
pub fn boot_page(s: &AppState, cx: &mut Cx<AppState>) -> Option<El> {
    let t = theme(cx);
    boot_state(s, &t)
}

/// The Settings route's placeholder inside the board card. M6 replaces this function with the
/// real page; the sidebar, `Page::Settings` and [`AppState::go_settings`] stay as they are.
pub fn settings_page(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let t = theme(cx);
    let login = match s.launch_at_login {
        Some(true) => "Open at login: on",
        Some(false) => "Open at login: off",
        None => "Open at login: unknown",
    };
    window("settings", &t)
        .child(title("Settings", &t))
        .child(note(
            "settings-placeholder",
            "Settings arrive in M6.".into(),
            &t,
        ))
        .child(note("settings-login", login.into(), &t))
        .child(
            text("Back to the board")
                .key("settings-back")
                .role("button")
                .font(type_::LABEL)
                .color(tok::accent(0, true))
                .on_press(|s: &mut AppState| s.go_home()),
        )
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

/// The Tray panel: the Shelf, the Clipboard lane and the board's Items.
pub fn tray_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let t = theme(cx);
    let root = window("tray", &t).child(title("Tray", &t));
    if let Some(boot) = boot_state(s, &t) {
        return root.child(boot);
    }
    let mut shelf = col().key("shelf").role("list").label("Shelf").gap(4.0);
    for e in &s.board.tray {
        shelf = shelf.child(
            row()
                .key(format!("entry-{}", e.id))
                .role("listitem")
                .label(e.label.clone())
                .h(32.0)
                .px(12.0)
                .center_y()
                .radius(8.0)
                .fill(t.card)
                .child(
                    text(e.label.clone())
                        .font(type_::BODY)
                        .color(t.text)
                        .truncate(),
                ),
        );
    }
    let mut clips = col().key("clips").role("list").label("Clipboard").gap(4.0);
    for c in &s.board.clips {
        clips = clips.child(
            row()
                .key(format!("clip-{}", c.id))
                .role("listitem")
                .label(c.label.clone())
                .h(32.0)
                .px(12.0)
                .center_y()
                .radius(8.0)
                .fill(t.card)
                .child(
                    text(c.label.clone())
                        .font(type_::BODY)
                        .color(t.text)
                        .truncate(),
                ),
        );
    }
    let section = |label: &str| {
        text(label.to_owned())
            .font(type_::LABEL)
            .color(t.text_secondary)
    };
    let body = col()
        .gap(8.0)
        .child(section("Shelf"))
        .child(shelf)
        .child(section("Clipboard"))
        .child(clips)
        .child(section("Board"))
        .child(item_list(&s.board.items, &t));
    root.child(scroll(body))
}

/// The Tray's keys: Escape hides it.
pub fn tray_key(s: &mut AppState, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if ev.key == Key::Escape {
        s.hide_tray();
        return true;
    }
    false
}

/// Summon hides when it loses focus, except while a pick is in flight (Touch ID may be up).
pub fn summon_focus(s: &mut AppState, focused: bool, _tx: &mut Tx) {
    if !focused && s.summon_open && !s.pick_busy {
        s.hide_summon();
    }
}
