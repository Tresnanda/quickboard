//! Damped springs: the old app's framer-motion numbers, their Rune
//! equivalents, and the closed-form step response used to check both against
//! the recordings.
//!
//! Rune (`rune-motion`, rev `0a177b4b`) describes a spring as
//! `Spring::new(duration, bounce)` with mass 1:
//!
//! ```text
//! ω = 2π / duration      ζ = 1 − bounce        (bounce ≥ 0)
//!                        ζ = 1 / (1 + bounce)  (bounce < 0, overdamped)
//! ```
//!
//! and `Spring::from_stiffness_damping(k, c, m)` maps ω = √(k/m),
//! ζ = c / (2√(km)) onto that. Both describe the same motion exactly, so
//! [`Spring::to_rune`] loses nothing. `Spring::from_motion(visual_duration, b)`
//! is for Motion's `visualDuration` (= duration ÷ 1.2), which the old app never
//! used. Its duration-based springs (`{ duration, bounce }`) go through
//! framer's `findSpring` instead; [`framer_duration_spring`] ports it.

use std::f64::consts::TAU;

/// A spring by physics: stiffness k, damping c, mass m (framer-motion's
/// `{ stiffness, damping, mass }`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub stiffness: f64,
    pub damping: f64,
    pub mass: f64,
}

/// The arguments of Rune's `Spring::new(duration, bounce)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuneSpring {
    /// Seconds: the undamped period, 2π/ω.
    pub duration: f64,
    /// `-1 < bounce < 1`; 0 is critical, above 0 overshoots, below 0 is overdamped.
    pub bounce: f64,
}

impl RuneSpring {
    pub const fn new(duration: f64, bounce: f64) -> RuneSpring {
        RuneSpring { duration, bounce }
    }

    /// Motion's `visualDuration` for the same spring, the first argument of
    /// Rune's `Spring::from_motion` (duration ÷ 1.2).
    pub fn motion_visual_duration(self) -> f64 {
        self.duration / 1.2
    }

    /// The equivalent physics, mass 1.
    pub fn physics(self) -> Spring {
        let omega = TAU / self.duration;
        let zeta = if self.bounce >= 0.0 {
            1.0 - self.bounce
        } else {
            1.0 / (1.0 + self.bounce)
        };
        Spring {
            stiffness: omega * omega,
            damping: 2.0 * zeta * omega,
            mass: 1.0,
        }
    }

    /// `Spring::new(d, b)` with both rounded to 4 places, for docs and codegen.
    pub fn rune_call(self) -> String {
        format!("Spring::new({:.4}, {:.4})", self.duration, self.bounce)
    }
}

impl Spring {
    pub const fn new(stiffness: f64, damping: f64, mass: f64) -> Spring {
        Spring {
            stiffness,
            damping,
            mass,
        }
    }

    /// Undamped angular frequency ω = √(k/m), rad/s.
    pub fn omega(self) -> f64 {
        (self.stiffness / self.mass).sqrt()
    }

    /// Damping ratio ζ = c / (2√(km)).
    pub fn zeta(self) -> f64 {
        self.damping / (2.0 * (self.stiffness * self.mass).sqrt())
    }

    /// Rune's `Spring::new(duration, bounce)` for the same motion, computed
    /// like `rune_motion::Spring::from_stiffness_damping` (bounce clamped to
    /// ±0.999 as Rune does).
    pub fn to_rune(self) -> RuneSpring {
        let zeta = self.zeta();
        let bounce = if zeta <= 1.0 {
            1.0 - zeta
        } else {
            1.0 / zeta - 1.0
        };
        RuneSpring {
            duration: TAU / self.omega(),
            bounce: bounce.clamp(-0.999, 0.999),
        }
    }

    /// Position of a unit step from rest: 0 at `t = 0`, settling at 1.
    pub fn position(self, t: f64) -> f64 {
        if t <= 0.0 {
            return 0.0;
        }
        let w = self.omega();
        let z = self.zeta();
        if (z - 1.0).abs() < 1e-9 {
            1.0 - (-w * t).exp() * (1.0 + w * t)
        } else if z < 1.0 {
            let wd = w * (1.0 - z * z).sqrt();
            1.0 - (-z * w * t).exp() * ((wd * t).cos() + z * w / wd * (wd * t).sin())
        } else {
            let s = (z * z - 1.0).sqrt();
            let r1 = -w * (z - s);
            let r2 = -w * (z + s);
            let a = r2 / (r2 - r1);
            let b = -r1 / (r2 - r1);
            1.0 - (a * (r1 * t).exp() + b * (r2 * t).exp())
        }
    }

    /// First time (s) the step reaches `fraction` of its travel.
    pub fn time_to(self, fraction: f64) -> f64 {
        let mut t = 0.0;
        while t < 30.0 {
            if self.position(t) >= fraction {
                return t;
            }
            t += 1e-4;
        }
        f64::INFINITY
    }

    /// Last time (s) the step is more than `eps` (fraction of travel) away
    /// from rest; after it the motion stays inside the band.
    pub fn settle_time(self, eps: f64) -> f64 {
        let mut last = 0.0;
        let mut t = 0.0;
        while t < 30.0 {
            if (self.position(t) - 1.0).abs() > eps {
                last = t;
            }
            t += 1e-4;
        }
        last
    }

    /// Peak overshoot past the target as a fraction of travel (0 if none).
    pub fn overshoot(self) -> f64 {
        let z = self.zeta();
        if z >= 1.0 {
            0.0
        } else {
            (-z * std::f64::consts::PI / (1.0 - z * z).sqrt()).exp()
        }
    }
}

/// framer-motion 12.40's `findSpring`: the physics of a duration-based
/// `{ type: "spring", duration, bounce }` (motion-dom
/// `animation/generators/spring.mjs`). Velocity is 0, as framer forces for
/// duration-based springs. Mass is 1.
pub fn framer_duration_spring(duration: f64, bounce: f64) -> Spring {
    const SAFE_MIN: f64 = 0.001;
    let zeta = (1.0 - bounce).clamp(0.05, 1.0);
    let d = duration.clamp(0.01, 10.0);
    let undamped = |w: f64| w * (1.0 - zeta * zeta).sqrt();
    let envelope = |w: f64| -> f64 {
        if zeta < 1.0 {
            let decay = w * zeta;
            SAFE_MIN - decay / undamped(w) * (-decay * d).exp()
        } else {
            -SAFE_MIN + (-w * d).exp() * (w * d + 1.0)
        }
    };
    let derivative = |w: f64| -> f64 {
        if zeta < 1.0 {
            let decay = w * zeta;
            let e = zeta * zeta * w * w * d;
            let f = (-decay * d).exp();
            let g = (w * w) * (1.0 - zeta * zeta).sqrt();
            let factor = if -envelope(w) + SAFE_MIN > 0.0 {
                -1.0
            } else {
                1.0
            };
            factor * (-e * f) / g
        } else {
            (-w * d).exp() * (-w * d * d)
        }
    };
    let mut w = 5.0 / d;
    for _ in 1..12 {
        w -= envelope(w) / derivative(w);
    }
    if w.is_nan() {
        return Spring::new(100.0, 10.0, 1.0);
    }
    let stiffness = w * w;
    Spring::new(stiffness, zeta * 2.0 * stiffness.sqrt(), 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn rune_round_trip_is_exact() {
        for s in [
            Spring::new(1100.0, 60.0, 0.5),
            Spring::new(700.0, 26.0, 1.0),
            Spring::new(520.0, 38.0, 0.7),
            Spring::new(48.0, 18.0, 1.0),
            Spring::new(520.0, 12.0, 1.0),
        ] {
            let back = s.to_rune().physics();
            assert!(close(back.omega(), s.omega(), 1e-9));
            assert!(close(back.zeta(), s.zeta(), 1e-9));
            for i in 0..50 {
                let t = i as f64 * 0.01;
                assert!(close(back.position(t), s.position(t), 1e-9));
            }
        }
    }

    #[test]
    fn rune_mapping_matches_rune_formulae() {
        // SEL: ω = √2200, ζ = 60 / (2√550) ≈ 1.279 → overdamped, bounce 1/ζ − 1.
        let r = Spring::new(1100.0, 60.0, 0.5).to_rune();
        assert!(close(r.duration, TAU / 2200f64.sqrt(), 1e-12));
        assert!(close(r.bounce, 2.0 * 550f64.sqrt() / 60.0 - 1.0, 1e-12));
        // A critically damped spring has bounce 0.
        let crit = Spring::new(400.0, 40.0, 1.0).to_rune();
        assert!(close(crit.bounce, 0.0, 1e-12));
        assert!(close(
            RuneSpring::new(0.54, 0.0).motion_visual_duration(),
            0.45,
            1e-12
        ));
    }

    #[test]
    fn framer_find_spring_matches_motion_dom() {
        // Reference values from motion-dom 12.40 findSpring run under node.
        for (d, b, k, c) in [
            (0.5, 0.16, 305.818, 29.379),
            (0.45, 0.16, 377.553, 32.644),
            (0.4, 0.14, 466.472, 37.149),
            (0.3, 0.0, 947.288, 61.556),
            (0.4, 0.45, 870.262, 32.450),
            (0.55, 0.45, 460.304, 23.600),
        ] {
            let s = framer_duration_spring(d, b);
            assert!(close(s.stiffness, k, 5e-3), "{d}/{b}: k {}", s.stiffness);
            assert!(close(s.damping, c, 5e-3), "{d}/{b}: c {}", s.damping);
            assert!(close(s.zeta(), (1.0 - b).min(1.0), 1e-9));
        }
    }

    #[test]
    fn overshoot_formula_matches_simulation() {
        let s = Spring::new(700.0, 26.0, 1.0);
        let peak = (0..5000)
            .map(|i| s.position(i as f64 * 1e-4))
            .fold(0.0, f64::max);
        assert!(close(peak - 1.0, s.overshoot(), 1e-4));
        assert_eq!(Spring::new(1100.0, 60.0, 0.5).overshoot(), 0.0);
    }
}
