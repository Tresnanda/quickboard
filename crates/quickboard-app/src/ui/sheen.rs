//! The hover sheen (`.qb-shine`, BRD-09, BRD-38): a white band at 110° that sweeps across a
//! button on hover (`translateX(−130%) → 130%`) and back on leave, over 0.7 s ease-out, clipped
//! to the button. Hidden under reduced motion, as the OS media query hid it.
//!
//! Rune can't offset by a fraction of an element's own width, so the caller passes the
//! button's width; the band starts and ends outside the clip either way.

use quickboard_theme::Rgba;
use rune::{el, El};

use super::Fx;
use crate::style::color;

/// The sheen layer for a `width`-wide button with corner `radius`, swept while `hovered`, on
/// catalog site `id`'s curve. Add it as the button's first child.
pub fn sheen(width: f32, radius: f32, hovered: bool, fx: Fx, id: &str) -> Option<El> {
    if fx.reduced {
        return None;
    }
    let sweep = fx.part(id, 0);
    let white = color(Rgba::white(0.22));
    let clear = white.alpha(0.0);
    Some(
        el().key("sheen")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .clip_rounded(radius)
            .inert()
            .a11y_hidden()
            .child(
                el().pin(Some(0.0), Some(0.0), None, Some(0.0))
                    .w(width)
                    .linear_gradient(
                        110f32.to_radians(),
                        [
                            (0.0, clear),
                            (0.32, clear),
                            (0.5, white),
                            (0.68, clear),
                            (1.0, clear),
                        ],
                    )
                    .offset(if hovered { 1.3 * width } else { -1.3 * width }, 0.0)
                    .offset_motion(sweep.enter),
            ),
    )
}
