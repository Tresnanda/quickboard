//! Every catalog entry (`reference/m0/motion-catalog.md`) mapped to presets.
//!
//! A [`Site`] is one catalog id. Its [`Part`]s are the separately timed
//! pieces (an overlay and its card, a pill and its label). Each part names its
//! exact preset (parity with v0.2.5), its delay or stagger, today's reduced-
//! motion behaviour per signal, and the canonical preset it would move to.
//! The `what` text summarises the animated values; the catalog entry has the
//! full spec.

mod board;
mod sheets;
mod summon;
mod tray;

use super::canonical::Canonical;
use super::{Preset, Reduced, ReducedToday, Stagger, Tween};

/// One animated (or deliberately static) piece of a site.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub what: &'static str,
    pub preset: &'static Preset,
    /// Seconds before the part starts, after the trigger.
    pub delay: f64,
    pub stagger: Option<Stagger>,
    pub reduced: ReducedToday,
    pub canonical: &'static Canonical,
}

impl Part {
    pub const fn after(self, delay: f64) -> Part {
        Part { delay, ..self }
    }

    pub const fn stagger(self, stagger: Stagger) -> Part {
        Part {
            stagger: Some(stagger),
            ..self
        }
    }
}

/// One catalog entry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub id: &'static str,
    pub title: &'static str,
    pub parts: &'static [Part],
}

pub(crate) const fn p(
    what: &'static str,
    preset: &'static Preset,
    reduced: ReducedToday,
    canonical: &'static Canonical,
) -> Part {
    Part {
        what,
        preset,
        delay: 0.0,
        stagger: None,
        reduced,
        canonical,
    }
}

pub(crate) const fn site(id: &'static str, title: &'static str, parts: &'static [Part]) -> Site {
    Site { id, title, parts }
}

pub(crate) const fn rt(os: Reduced, app: Reduced) -> ReducedToday {
    ReducedToday { os, app }
}

/// Today's reduced-motion behaviours, by where the part lives.
pub mod rm {
    use super::super::easing;
    use super::*;

    /// Static or behaviour-only parts.
    pub const NA: ReducedToday = rt(Reduced::NotApplicable, Reduced::NotApplicable);
    /// framer in the Summon panel: no MotionConfig, never reduced.
    pub const SUMMON: ReducedToday = rt(Reduced::Full, Reduced::Full);
    /// CSS in the Summon panel or Tray: only the OS media query reaches it.
    pub const PANEL_CSS: ReducedToday = rt(Reduced::Instant, Reduced::Full);
    /// framer in the Tray (`MotionConfig reducedMotion="user"`): OS only.
    pub const TRAY: ReducedToday = rt(Reduced::SnapTransforms, Reduced::Full);
    /// framer in the main window (`MotionConfig` "user", or "always" with the app toggle).
    pub const MAIN: ReducedToday = rt(Reduced::SnapTransforms, Reduced::SnapTransforms);
    /// CSS in the main window: both signals force 0.01 ms.
    pub const MAIN_CSS: ReducedToday = rt(Reduced::Instant, Reduced::Instant);
    /// `.qb-press` in the main window: no press at all under the OS setting,
    /// an instant press under the app toggle.
    pub const QB_PRESS: ReducedToday = rt(Reduced::Skip, Reduced::Instant);
    /// Outside every MotionConfig (toasts, confetti, ConfirmDialog), or
    /// opacity/filter only: plays in full either way.
    pub const UNGATED: ReducedToday = rt(Reduced::Full, Reduced::Full);
    /// Gated by `useReducedMotion()` (OS only, read at mount); the app
    /// toggle never reaches it.
    pub const OS_SKIP: ReducedToday = rt(Reduced::Skip, Reduced::Full);
    /// `useReducedMotion()` gate plus MotionConfig snapping under the app toggle.
    pub const OS_SKIP_APP_SNAP: ReducedToday = rt(Reduced::Skip, Reduced::SnapTransforms);
    /// Modal cards' reduce path: OS → opacity-only `{ duration: 0.2 }`
    /// (framer easeOut); app toggle → MotionConfig snapping.
    pub const MODAL_CARD: ReducedToday = rt(
        Reduced::Fade(Tween {
            duration: 0.2,
            easing: easing::EASE_OUT,
        }),
        Reduced::SnapTransforms,
    );
    /// DetailModal card: OS → opacity-only, same 0.24 s curve.
    pub const DETAIL_CARD: ReducedToday = rt(
        Reduced::Fade(Tween {
            duration: 0.24,
            easing: easing::EMIL_OUT,
        }),
        Reduced::SnapTransforms,
    );
    /// OS gate renders it at rest (`initial={false}`); app toggle snaps transforms.
    pub const OS_REST_APP_SNAP: ReducedToday = rt(Reduced::Instant, Reduced::SnapTransforms);
    /// Loops under MotionConfig or CSS: frozen at rest.
    pub const HOLD: ReducedToday = rt(Reduced::Hold, Reduced::Hold);
    /// Onboarding ambient layers: not rendered under the OS setting, frozen under the app toggle.
    pub const OS_SKIP_APP_HOLD: ReducedToday = rt(Reduced::Skip, Reduced::Hold);
    /// Tailwind `motion-safe:` / `@media` hide under the OS setting; 0.01 ms under the app toggle.
    pub const OS_SKIP_APP_INSTANT: ReducedToday = rt(Reduced::Skip, Reduced::Instant);
}

/// Every site, in catalog order.
pub fn all() -> impl Iterator<Item = &'static Site> {
    summon::SITES
        .iter()
        .chain(tray::SITES)
        .chain(board::SITES)
        .chain(sheets::SITES)
}

/// The site for a catalog id such as `"SUM-06"`.
pub fn site_by_id(id: &str) -> Option<&'static Site> {
    all().find(|s| s.id == id)
}

/// Every part, with its site.
pub fn parts() -> impl Iterator<Item = (&'static Site, &'static Part)> {
    all().flat_map(|s| s.parts.iter().map(move |p| (s, p)))
}
