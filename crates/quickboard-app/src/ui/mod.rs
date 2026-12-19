//! Shared UI primitives for every screen in this crate (M5 made them; the board, the Tray and
//! Settings use them). Each one is a plain function or a small builder that returns a Rune
//! [`El`]; the caller adds keys, handlers and layout as usual. Every colour, size, type style and
//! curve comes from `quickboard_theme` (through [`crate::style`] and [`crate::motion`]).
//!
//! | Module | What |
//! |---|---|
//! | [`Fx`] | the motion a view builds with: catalog sites → curves, press and hover feel, reduced motion |
//! | [`button`] | [`button::Button`] (ink, outline, danger, soft danger, ghost), Settings' 32 pt [`button::row_button`], [`button::icon_button`] and [`button::glyph_button`] |
//! | [`input`] | `.qb-input` text fields and areas, and [`input::field`] (label above a control) |
//! | [`confetti`] | the celebratory burst (`Confetti.tsx`): onboarding, pinning, the milestone |
//! | [`combobox`] | a text field's suggestion list (`Combobox.tsx`) and its keys |
//! | [`switch`] | the one 44 × 24 toggle, in each screen's [`switch::Look`] |
//! | [`star`] | the favourite star: gold and filled when pinned |
//! | [`picker`] | tint swatches, icon cells, the sheet's sliding-pill segments and Settings' [`picker::segmented_control`] |
//! | [`sheen`] | the `.qb-shine` hover sweep across a button |
//! | [`select`] | a trigger with a listbox under it (`Select.tsx`) |
//! | [`modal`] | a scrim plus a centred card: focus trap, Escape and outside-click dismissal, enter/exit |
//! | [`confirm`] | the confirm dialog (`ConfirmDialog.tsx`) on [`modal`] |
//! | [`menu`] | the board's dropdown anchored to its trigger, the Tray's menus and popovers, and [`menu::click_away`] |
//! | [`notice`] | the ink notice with an optional Undo that leaves on its own timer (the Tray's) |
//! | [`toast`] | the app's one toast stack: [`toast::Toasts`] in state, `push`, `poll`, `view` |
//! | [`tooltip`] | a hover hint (the app's tooltips were native `title`s) |
//!
//! Reduced motion: build the view with [`Fx::new`] after calling `cx.reduced_motion(true)` when
//! the app's setting is on; then presses don't scale and transitions fade only (Rune lands travel,
//! scale and blur at once under reduced motion).

pub mod button;
pub mod combobox;
pub mod confetti;
pub mod confirm;
pub mod input;
pub mod menu;
pub mod modal;
pub mod notice;
pub mod picker;
pub mod select;
pub mod sheen;
pub mod star;
pub mod switch;
pub mod toast;
pub mod tooltip;

use std::rc::Rc;

use quickboard_theme::Rgba;
use rune::{Cx, El, Tx};

use crate::motion::{Motion, PartMotion};
use crate::state::AppState;
use crate::style::color;

/// A press handler a primitive wires to its control.
pub type Handler = Rc<dyn Fn(&mut AppState, &mut Tx)>;
/// A choice handler (segmented controls).
pub type Pick = Rc<dyn Fn(&mut AppState, &str)>;
/// A choice handler that gets the change's `Tx` (the select).
pub type PickTx = Rc<dyn Fn(&mut AppState, &str, &mut Tx)>;

/// Wrap a closure as a [`Handler`].
pub fn handler(f: impl Fn(&mut AppState, &mut Tx) + 'static) -> Handler {
    Rc::new(f)
}

/// The motion a view builds with: the app's motion set plus whether this commit reduces motion.
#[derive(Clone, Copy, Debug)]
pub struct Fx {
    pub motion: Motion,
    /// Reduced motion is on for this commit (the OS setting or the app's).
    pub reduced: bool,
}

impl Fx {
    /// The view's motion. Turns on Rune's reduced motion for this commit when the app's Reduce
    /// Motion setting is on (the OS setting reaches Rune by itself).
    pub fn new(s: &AppState, cx: &mut Cx<AppState>) -> Fx {
        let motion = s.motion();
        if motion.reduce {
            cx.reduced_motion(true);
        }
        Fx {
            motion,
            reduced: cx.is_reduced_motion(),
        }
    }

    /// Part `index` of catalog site `id` (`"BRD-46"`).
    pub fn part(&self, id: &str, index: usize) -> PartMotion {
        self.motion.part(id, index)
    }

    /// `.qb-press` (UI-01): scale while held. No scale under reduced motion.
    pub fn press(&self, e: El, scale: f32) -> El {
        self.press_site(e, scale, "UI-01", 0)
    }

    /// A press scale on the curve of site `id`, part `index`.
    pub fn press_site(&self, e: El, scale: f32, id: &str, index: usize) -> El {
        if self.reduced {
            return e;
        }
        let p = self.part(id, index);
        e.press_scale(scale).press_motion(p.enter, p.exit)
    }

    /// A hover background that fades in and out like a CSS `transition-colors` (BRD-46).
    pub fn hover_fill(&self, e: El, fill: Rgba) -> El {
        let p = self.part("BRD-46", 0);
        e.hover_fill(color(fill)).hover_motion(p.enter, p.exit)
    }

    /// A hover background on catalog site `id`'s curve (the Tray's 150 ms CSS hovers, TRY-41).
    pub fn hover_fill_at(&self, e: El, fill: Rgba, id: &str) -> El {
        let p = self.part(id, 0);
        e.hover_fill(color(fill)).hover_motion(p.enter, p.exit)
    }

    /// A hover background that changes at once (the catalog's instant hovers, BRD-10/11).
    pub fn hover_fill_instant(&self, e: El, fill: Rgba) -> El {
        e.hover_fill(color(fill))
            .hover_motion(rune::Anim::INSTANT, rune::Anim::INSTANT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::MotionSet;

    #[test]
    fn every_site_the_primitives_use_resolves_in_both_sets() {
        for set in [MotionSet::Exact, MotionSet::Canonical] {
            let fx = Fx {
                motion: Motion::new(set, false),
                reduced: false,
            };
            for (id, i) in [
                ("UI-01", 0),
                ("UI-03", 0),
                ("UI-05", 0),
                ("BRD-46", 0),
                ("GLB-02", 0),
                ("GLB-03", 0),
                ("GLB-04", 0),
                ("SHT-31", 0),
                ("SHT-31", 1),
                ("SHT-42", 0),
                ("SHT-42", 1),
            ] {
                let _ = fx.part(id, i);
            }
        }
    }
}
