//! A modal: a scrim over the whole window and a centred card, with focus trapped inside, Escape
//! and outside clicks dismissing it, and enter/exit transitions from the motion catalog.
//!
//! [`modal`] returns two sibling layers (scrim, then the card's layer) to add at the window root,
//! after everything they cover. Build them only while the modal is open: when they leave the tree
//! Rune plays their exit, then unmounts them.
//!
//! ```ignore
//! if s.ui.sheet.is_some() {
//!     root = root.children(modal(&SHEET, card, cx.window_size(), fx, |s: &mut AppState, tx| s.close_sheet(tx)));
//! }
//! ```

use quickboard_theme::board::modal as m;
use quickboard_theme::color::overlay;
use quickboard_theme::effects::backdrop;
use quickboard_theme::Rgba;
use rune::{col, el, El, Transition, Tx};

use super::Fx;
use crate::style::color;

/// How one modal looks and moves.
#[derive(Clone, Copy, Debug)]
pub struct ModalSpec {
    /// Key prefix: the layers are `<key>-scrim` and `<key>-layer`, the card `<key>`.
    pub key: &'static str,
    /// The card's width (capped to the window less 24 pt a side).
    pub width: f32,
    /// The card's maximum height, as a fraction of the window's.
    pub max_h: f32,
    pub scrim: Rgba,
    /// The scrim's backdrop blur.
    pub blur: f32,
    /// Catalog sites of the scrim fade and the card's enter/exit.
    pub scrim_site: (&'static str, usize),
    pub card_site: (&'static str, usize),
    /// Where the card enters from and leaves to: `(scale, y)`.
    pub enter: (f32, f32),
    pub exit: (f32, f32),
    /// `Some(fraction)`: the card's top sits this far down the window (the ⌘K palette);
    /// `None`: centred.
    pub top: Option<f32>,
    /// No enter or exit at all (CMD-01: the palette opens and closes instantly).
    pub instant: bool,
}

impl ModalSpec {
    /// A sheet-style modal (New item, environment, folder, profile): black/40 + 3 pt blur, in from
    /// `scale .93, y 12`, out to `.97, y 6`.
    pub const fn sheet(key: &'static str, width: f32, site: &'static str) -> ModalSpec {
        ModalSpec {
            key,
            width,
            max_h: m::MAX_H,
            scrim: overlay::SCRIM,
            blur: backdrop::SCRIM,
            scrim_site: (site, 0),
            card_site: (site, 1),
            enter: (m::ENTER_SCALE, m::ENTER_Y),
            exit: (m::EXIT_SCALE, m::EXIT_Y),
            top: None,
            instant: false,
        }
    }

    /// A small dialog (confirm, cropper): in from `scale .94, y 10`.
    pub const fn dialog(
        key: &'static str,
        width: f32,
        site: &'static str,
        scrim: Rgba,
    ) -> ModalSpec {
        ModalSpec {
            key,
            width,
            max_h: m::MAX_H,
            scrim,
            blur: backdrop::SCRIM,
            scrim_site: (site, 0),
            card_site: (site, 1),
            enter: (m::SMALL_ENTER_SCALE, m::SMALL_ENTER_Y),
            exit: (m::EXIT_SCALE, m::EXIT_Y),
            top: None,
            instant: false,
        }
    }
}

/// The scrim and the card layer for `card`, sized and placed by `spec` in a `window` (w, h).
/// `dismiss` runs on Escape and on a click outside the card.
pub fn modal(
    spec: &ModalSpec,
    card: El,
    window: (f32, f32),
    fx: Fx,
    dismiss: impl Fn(&mut crate::state::AppState, &mut Tx) + Clone + 'static,
) -> Vec<El> {
    let width = spec.width.min((window.0 - 2.0 * m::MARGIN).max(0.0));
    let max_h = (window.1 * spec.max_h).max(0.0);
    let escape = dismiss.clone();
    let card = card
        .key(spec.key)
        .w(width)
        .max_h(max_h)
        .min_h(0.0)
        .modal_tx(true, dismiss)
        .on_escape(move |s: &mut crate::state::AppState, tx: &mut Tx| escape(s, tx));

    let mut scrim = el()
        .key(format!("{}-scrim", spec.key))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(color(spec.scrim));
    if spec.blur > 0.0 {
        scrim = scrim.backdrop_blur(spec.blur);
    }
    let mut layer = col()
        .key(format!("{}-layer", spec.key))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .items_center();
    layer = match spec.top {
        Some(top) => layer.pt(window.1 * top),
        None => layer.justify_center().padding(m::MARGIN),
    };
    if !spec.instant {
        let sm = fx.part(spec.scrim_site.0, spec.scrim_site.1);
        scrim = scrim
            .transition(Transition::opacity())
            .transition_motion(sm.enter, sm.exit);
        let cm = fx.part(spec.card_site.0, spec.card_site.1);
        layer = layer
            .transition(Transition::asymmetric(
                Transition::scale(spec.enter.0)
                    .combined(Transition::offset(0.0, spec.enter.1))
                    .combined(Transition::opacity()),
                Transition::scale(spec.exit.0)
                    .combined(Transition::offset(0.0, spec.exit.1))
                    .combined(Transition::opacity()),
            ))
            .transition_motion(cm.enter, cm.exit);
    } else {
        // Without this the scrim and card would take Rune's default fade.
        scrim = scrim.transition(Transition::none());
        layer = layer.transition(Transition::none());
    }
    vec![scrim, layer.child(card)]
}
