//! Confetti (`Confetti.tsx`, GLB-06): a burst of 28 squares and dots that fly out from a point,
//! rise, fall 190 pt and fade over 1.15 s. Onboarding's Finish volley (ONB-37), "Open
//! quickboard" (ONB-41), pinning a favourite (BRD-52) and the milestone (GLB-07) fire it.
//!
//! Every particle is one keyframe [`Sequence`] that plays on mount, so a burst needs no frame
//! ticks and plays whatever commit mounts it. The TS keyframes mix channels with their own times
//! (`x` and `rotate` over the whole 1.15 s, `y` and `opacity` at `[0, 0.35, 1]`, each segment on
//! `cubic-bezier(0.2, 0.7, 0.4, 1)`); a Rune beat carries every channel at once, so each
//! particle is sampled at 33 beats, denser near the start where the ease is steepest, with linear
//! segments between them.
//!
//! The canonical rule (`BURST`): celebrations don't run under reduced motion.

use std::f32::consts::PI;
use std::sync::OnceLock;

use quickboard_theme::motion::easing::CONFETTI;
use quickboard_theme::Rgba;
use rune::{el, Beat, Easing, El, Sequence, Tx};

use crate::style::color;

/// Particles per burst (`COUNT`).
pub const COUNT: usize = 28;
/// A burst's flight (`duration: 1.15`), and how long it stays mounted (`setTimeout(1300)`).
pub const FLIGHT: f64 = 1.15;
pub const LIFE: f64 = 1.3;
const COLORS: [Rgba; 7] = [
    Rgba::hex(0xe0a93f),
    Rgba::hex(0xcf8a63),
    Rgba::hex(0xd98aa8),
    Rgba::hex(0xb08ad9),
    Rgba::hex(0x6aa0d9),
    Rgba::hex(0x5fae84),
    Rgba::hex(0xe6c75a),
];
const SAMPLES: usize = 32;

/// One particle's flight, as `Confetti.tsx` computes it for index `i`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub dx: f32,
    pub up: f32,
    pub size: f32,
    /// Degrees, signed.
    pub spin: f32,
    pub square: bool,
    pub color: Rgba,
}

impl Particle {
    pub fn new(i: usize) -> Particle {
        let angle = i as f32 / COUNT as f32 * PI * 2.0 + (i % 4) as f32 * 0.22;
        let speed = 64.0 + (i % 6) as f32 * 24.0;
        Particle {
            dx: angle.cos() * speed,
            up: angle.sin() * speed - 26.0,
            size: 5.0 + (i % 3) as f32 * 2.0,
            spin: if i % 2 == 1 { 1.0 } else { -1.0 } * (200.0 + (i % 4) as f32 * 80.0),
            square: i.is_multiple_of(2),
            color: COLORS[i % COLORS.len()],
        }
    }

    /// The pose at `u` (0…1 of the flight): (x, y, opacity, rotation in degrees).
    pub fn pose(&self, u: f32) -> (f32, f32, f32, f32) {
        let e = |x: f32| ease(x.clamp(0.0, 1.0));
        let x = self.dx * e(u);
        let (y, opacity) = if u <= 0.35 {
            (self.up * e(u / 0.35), 1.0)
        } else {
            let k = e((u - 0.35) / 0.65);
            (self.up + 190.0 * k, 1.0 - k)
        };
        (x, y, opacity, self.spin * e(u))
    }
}

fn ease(x: f32) -> f32 {
    let quickboard_theme::motion::Easing::CubicBezier(a, b, c, d) = CONFETTI else {
        return x;
    };
    Easing::cubic(a as f32, b as f32, c as f32, d as f32).eval(x)
}

/// Particle `i`'s beats, built once.
fn beats(i: usize) -> &'static [Beat] {
    static ALL: OnceLock<Vec<&'static [Beat]>> = OnceLock::new();
    ALL.get_or_init(|| {
        (0..COUNT)
            .map(|i| {
                let p = Particle::new(i);
                let beats: Vec<Beat> = (0..=SAMPLES)
                    .map(|k| {
                        // Denser early: the ease covers most of its travel in the first third.
                        let u = (k as f32 / SAMPLES as f32).powf(1.6);
                        let (x, y, o, r) = p.pose(u);
                        Beat::new(f64::from(u) * FLIGHT)
                            .translate(x, y)
                            .opacity(o)
                            .rotate(r * PI / 180.0)
                            .easing(Easing::Linear)
                    })
                    .collect();
                &*Box::leak(beats.into_boxed_slice())
            })
            .collect()
    })[i]
}

#[derive(Clone, Debug, PartialEq)]
struct Burst {
    id: u64,
    x: f32,
    y: f32,
    /// `x` and `y` are fractions of the window's size (resolved when drawn).
    frac: bool,
    /// Seconds after the first poll that sees it.
    after: f64,
    /// When it fires, on the poll clock (set by the first poll).
    start: Option<f64>,
    /// Flying since this poll, until `start + LIFE`.
    fired: bool,
}

/// The live bursts of one window.
#[derive(Clone, Debug, Default)]
pub struct Confetti {
    bursts: Vec<Burst>,
    next: u64,
}

impl Confetti {
    /// Fire a burst at `(x, y)` in window points, `after` seconds from the next poll. Nothing
    /// under reduced motion.
    pub fn fire(&mut self, x: f32, y: f32, after: f64, reduced: bool, tx: &mut Tx) {
        self.push(x, y, false, after, reduced, tx);
    }

    /// [`Self::fire`] at a fraction of the window's width and height (`fire(0.5·W, 0.42·H)`).
    pub fn fire_at_fraction(&mut self, x: f32, y: f32, after: f64, reduced: bool, tx: &mut Tx) {
        self.push(x, y, true, after, reduced, tx);
    }

    fn push(&mut self, x: f32, y: f32, frac: bool, after: f64, reduced: bool, tx: &mut Tx) {
        if reduced {
            return;
        }
        self.next += 1;
        self.bursts.push(Burst {
            id: self.next,
            x,
            y,
            frac,
            after,
            start: None,
            fired: false,
        });
        tx.request_poll();
    }

    /// Start bursts whose time came, retire finished ones. True when something changed.
    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        for b in &mut self.bursts {
            let start = *b.start.get_or_insert(now + b.after);
            if !b.fired && now >= start {
                b.fired = true;
                changed = true;
            }
            tx.wake_at(if b.fired { start + LIFE } else { start });
        }
        let before = self.bursts.len();
        self.bursts
            .retain(|b| !(b.fired && b.start.is_some_and(|s| now >= s + LIFE)));
        changed | (self.bursts.len() != before)
    }

    /// Whether a burst is waiting or flying.
    pub fn is_active(&self) -> bool {
        !self.bursts.is_empty()
    }

    /// The layer over the window, while a burst flies.
    pub fn view(&self, size: (f32, f32)) -> Option<El> {
        if !self.bursts.iter().any(|b| b.fired) {
            return None;
        }
        let mut layer = el()
            .key("confetti")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert()
            .a11y_hidden()
            .clip_soft(0.0);
        for b in self.bursts.iter().filter(|b| b.fired) {
            let (x, y) = if b.frac {
                (b.x * size.0, b.y * size.1)
            } else {
                (b.x, b.y)
            };
            let mut burst = el()
                .key(format!("burst-{}", b.id))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .transition(rune::Transition::none());
            for i in 0..COUNT {
                let p = Particle::new(i);
                burst = burst.child(
                    el().key(format!("p{i}"))
                        .absolute(x, y)
                        .size(p.size, p.size)
                        .radius(if p.square { 1.0 } else { p.size / 2.0 })
                        .fill(color(p.color))
                        .sequence(Sequence::new(beats(i))),
                );
            }
            layer = layer.child(burst);
        }
        Some(layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particles_follow_confetti_tsx() {
        let p = Particle::new(0);
        assert!((p.dx - 64.0).abs() < 1e-4 && (p.up + 26.0).abs() < 1e-4);
        assert_eq!((p.size, p.square), (5.0, true));
        assert_eq!(p.spin, -200.0);
        let p = Particle::new(5);
        assert_eq!((p.size, p.square, p.spin), (9.0, false, 280.0));
        // Apex at 35 %, then 190 pt down while fading out.
        let (x, y, o, _) = p.pose(0.35);
        assert!((y - p.up).abs() < 1e-3 && o == 1.0);
        let (x1, y1, o1, r1) = p.pose(1.0);
        assert!((x1 - p.dx).abs() < 1e-3 && (y1 - p.up - 190.0).abs() < 1e-3);
        assert_eq!((o1, r1), (0.0, p.spin));
        assert!(x.abs() < x1.abs());
    }

    #[test]
    fn beats_end_where_the_flight_ends() {
        for i in [0, 13, 27] {
            let b = beats(i);
            assert_eq!(b.len(), SAMPLES + 1);
            assert!((b.last().unwrap().at - FLIGHT).abs() < 1e-6);
            assert_eq!(b.last().unwrap().opacity, 0.0);
        }
    }
}
