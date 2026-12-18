//! The confirm dialog (`ConfirmDialog.tsx`, SHT-42/43): a 360 pt card (radius 20, `p-5`) with a
//! title, a message and Cancel plus an ink or danger confirm button, on a black/40 scrim with a
//! 3 pt blur. Escape and a click outside cancel.
//!
//! Keys: `confirm` (the card), `confirm-scrim`, `confirm-layer`, `confirm-title`,
//! `confirm-message`, `confirm-cancel`, `confirm-ok`.

use quickboard_theme::board::{button as b, modal as m, text as tx};
use quickboard_theme::color::{self as c, overlay};
use quickboard_theme::shadow;
use rune::{col, row, text, El, Tx};

use super::button::{Button, Variant};
use super::modal::{modal, ModalSpec};
use super::Fx;
use crate::state::AppState;
use crate::style::{color, font, shadow as with_shadow};

/// A confirm request: what it says, and what confirming does (`A`, the screen's own action).
#[derive(Clone, Debug, PartialEq)]
pub struct Confirm<A> {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub danger: bool,
    pub action: A,
}

/// Which button takes focus when the dialog opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    /// Cancel (Radix `AlertDialog`'s default; Settings).
    Cancel,
    /// The confirm button (the board's deletes).
    Confirm,
}

/// The scrim and the card layer for `req` in a `window` (w, h). `cancel` runs on Cancel, Escape
/// and a click outside; `ok` on the confirm button. An empty message is left out.
pub fn dialog<A>(
    req: &Confirm<A>,
    focus: Focus,
    fx: Fx,
    window: (f32, f32),
    cancel: impl Fn(&mut AppState, &mut Tx) + Clone + 'static,
    ok: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> Vec<El> {
    let size = |e: Button| {
        e.size(b::ACTION_H, b::DIALOG_RADIUS, b::DIALOG_PAD_X)
            .font(tx::BUTTON_SMALL)
            .build(fx)
    };
    let on_cancel = cancel.clone();
    let mut cancel_button = size(Button::new("confirm-cancel", "Cancel").variant(Variant::Outline))
        .on_press(move |s: &mut AppState, tx: &mut Tx| on_cancel(s, tx));
    let mut ok_button = size(
        Button::new("confirm-ok", req.confirm_label.clone()).variant(if req.danger {
            Variant::Danger
        } else {
            Variant::Ink
        }),
    )
    .on_press(ok);
    match focus {
        Focus::Cancel => cancel_button = cancel_button.autofocus(),
        Focus::Confirm => ok_button = ok_button.autofocus(),
    }
    let mut card = col()
        .role("alertdialog")
        .label(req.title.clone())
        .padding(20.0)
        .radius(20.0)
        .fill(color(c::ELEV))
        .child(
            text(req.title.clone())
                .key("confirm-title")
                .role("heading")
                .wrap()
                .font(font(tx::CONFIRM_TITLE))
                .color(color(c::INK)),
        );
    if !req.message.is_empty() {
        card = card.child(
            text(req.message.clone())
                .key("confirm-message")
                .wrap()
                .mt(6.0)
                .font(font(tx::CONFIRM_MESSAGE))
                .color(color(c::MUTED)),
        );
    }
    card = card.child(
        row()
            .mt(20.0)
            .gap(8.0)
            .justify_end()
            .child(cancel_button)
            .child(ok_button),
    );
    let spec = ModalSpec::dialog("confirm", m::CONFIRM_W, "SHT-42", overlay::SCRIM);
    modal(&spec, with_shadow(card, shadow::MODAL), window, fx, cancel)
}
