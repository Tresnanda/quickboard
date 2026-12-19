//! Toasts (`Toast.tsx`, GLB-02 to GLB-04): white pills that rise from the bottom centre, stack 8
//! apart, and leave after 2.2 s; at most three at once (a fourth pushes out the oldest).
//!
//! The app has one stack, `AppState::toasts`: the board, Settings and the Tray's commit sheet all
//! push to it (`AppState::toast`). The board's poll runs [`Toasts::poll`] (it starts each toast's
//! clock and retires expired ones), and the main window draws [`Toasts::view`] over every other
//! layer.

use quickboard_theme::board::{icon as ic, ink, text as tx, toast as t};
use quickboard_theme::color as c;
use quickboard_theme::{radius, shadow, Icon, Rgba};
use rune::{col, el, row, text, El, Transition, Tx};

use super::Fx;
use crate::style::{color, font, icon, shadow as with_shadow};

/// The icon's colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Default,
    Gold,
    Green,
    Rose,
}

impl Tone {
    pub fn ink(self) -> Rgba {
        match self {
            Tone::Default => ink::TOAST_DEFAULT,
            Tone::Gold => ink::TOAST_GOLD,
            Tone::Green => ink::TOAST_GREEN,
            Tone::Rose => ink::TOAST_ROSE,
        }
    }
}

/// One toast.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub message: String,
    pub icon: Option<Icon>,
    pub tone: Tone,
    /// When it leaves, on the app's poll clock; set by the first poll after it appears.
    pub until: Option<f64>,
}

/// The live toasts, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Toasts {
    pub list: Vec<Toast>,
    next: u64,
}

impl Toasts {
    /// Show `message` with an optional `icon` in `tone`. Asks for a poll so its clock starts.
    pub fn push(
        &mut self,
        message: impl Into<String>,
        icon: Option<Icon>,
        tone: Tone,
        tx: &mut Tx,
    ) {
        self.add(message, icon, tone);
        // A toast often lands from a task (an export, a pin), which Rune would apply at once:
        // it always rises in.
        tx.animated();
        tx.request_poll();
    }

    /// [`Toasts::push`] without a `Tx` (from code that has none); the next poll starts the clock.
    pub fn add(&mut self, message: impl Into<String>, icon: Option<Icon>, tone: Tone) {
        self.next += 1;
        if self.list.len() >= t::MAX {
            self.list.remove(0);
        }
        self.list.push(Toast {
            id: self.next,
            message: message.into(),
            icon,
            tone,
            until: None,
        });
    }

    /// Start new toasts' clocks and retire expired ones. True when one left.
    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        for toast in &mut self.list {
            if toast.until.is_none() {
                toast.until = Some(now + t::SECONDS);
                tx.wake_after(std::time::Duration::from_secs_f64(t::SECONDS));
            }
        }
        let before = self.list.len();
        self.list
            .retain(|toast| toast.until.is_none_or(|u| now < u));
        if self.list.len() != before {
            changed = true;
        }
        changed
    }

    /// The messages showing now, oldest first.
    pub fn messages(&self) -> Vec<&str> {
        self.list.iter().map(|t| t.message.as_str()).collect()
    }

    /// The stack, bottom centre of the window. Each toast enters from below (y 22, scale .9, blur
    /// 4) and leaves sinking (y 10, scale .92, blur 2); the rest reflow on the same spring.
    pub fn view(&self, fx: Fx) -> El {
        let enter = fx.part("GLB-02", 0);
        let exit = fx.part("GLB-03", 0);
        let reflow = fx.part("GLB-04", 0);
        let mut stack = col()
            .key("toasts")
            .role("status")
            .label("Notifications")
            .live_region(rune::LiveRegion::Polite)
            .pin(Some(0.0), None, Some(0.0), Some(t::BOTTOM))
            .gap(t::STACK_GAP)
            .items_center();
        for toast in &self.list {
            // The rise, scale and fade on the slot; the blur on the pill inside it, in place:
            // Rune drops the blur of a transition that travels.
            let slot = el()
                .key(format!("toast-{}", toast.id))
                .role("status")
                .label(toast.message.clone())
                .transition(Transition::asymmetric(
                    Transition::offset(0.0, t::ENTER_Y)
                        .combined(Transition::scale(t::ENTER_SCALE))
                        .combined(Transition::opacity()),
                    Transition::offset(0.0, t::EXIT_Y)
                        .combined(Transition::scale(t::EXIT_SCALE))
                        .combined(Transition::opacity()),
                ))
                .transition_motion(enter.enter, exit.exit)
                .motion(reflow.enter_spring())
                .animate_layout();
            let mut pill = row()
                .key("pill")
                .px(t::PAD_X)
                .py(t::PAD_Y)
                .gap(t::GAP)
                .items_center()
                .radius(radius::FULL)
                .fill(color(c::ELEV))
                .border_layout()
                .border(1.0, color(Rgba::black(0.06)))
                .transition(Transition::asymmetric(
                    Transition::blur(t::ENTER_BLUR),
                    Transition::blur(t::EXIT_BLUR),
                ))
                .transition_motion(enter.enter, exit.exit);
            if let Some(i) = toast.icon {
                // Toast.tsx's callers draw ✓ and ✕ at stroke 2.6, the rest at 2.2.
                let (size, stroke) = if matches!(i, Icon::Check | Icon::X) {
                    ic::TOAST_CHECK
                } else {
                    ic::TOAST
                };
                let glyph = icon(i, size, stroke, toast.tone.ink());
                pill = pill.child(if i == Icon::Fingerprint && !fx.reduced {
                    el().key("shake")
                        .child(glyph)
                        .sequence(rune::Sequence::new(shake_beats()))
                } else {
                    glyph
                });
            }
            pill = pill.child(
                text(toast.message.clone())
                    .font(font(tx::TOAST))
                    .color(color(c::INK)),
            );
            stack = stack.child(slot.child(with_shadow(pill, shadow::MODAL)));
        }
        stack
    }
}

/// `authFailIcon`'s shake (GLB-05, SUM-46): x 0, -2.5, 2.5, -2, 2, 0 over 0.4 s, eased in and out
/// between each pair.
fn shake_beats() -> &'static [rune::Beat] {
    static BEATS: std::sync::OnceLock<&'static [rune::Beat]> = std::sync::OnceLock::new();
    BEATS.get_or_init(|| {
        let xs = [0.0, -2.5, 2.5, -2.0, 2.0, 0.0];
        let beats: Vec<rune::Beat> = xs
            .iter()
            .enumerate()
            .map(|(i, &x)| {
                rune::Beat::new(0.4 * i as f64 / 5.0)
                    .translate(x, 0.0)
                    .easing(rune::Easing::EASE_IN_OUT)
            })
            .collect();
        Box::leak(beats.into_boxed_slice())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fourth_toast_pushes_out_the_oldest() {
        let mut ts = Toasts::default();
        for m in ["a", "b", "c", "d"] {
            ts.add(m, None, Tone::Default);
        }
        assert_eq!(ts.messages(), ["b", "c", "d"]);
    }
}
