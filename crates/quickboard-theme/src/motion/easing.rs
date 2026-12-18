//! Easing curves, framework-neutral. Cubic béziers are CSS `cubic-bezier()`
//! control points; [`Easing::sample`] solves them the way browsers do.

/// A timing function from progress in time to progress in value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Easing {
    Linear,
    /// CSS `cubic-bezier(x1, y1, x2, y2)`.
    CubicBezier(f64, f64, f64, f64),
}

impl Easing {
    /// Value progress at time progress `t` (clamped to `0..=1`).
    pub fn sample(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::CubicBezier(x1, y1, x2, y2) => {
                if t == 0.0 || t == 1.0 {
                    return t;
                }
                let u = solve_x(x1, x2, t);
                bezier(y1, y2, u)
            }
        }
    }

    /// The control points as an array, `[x1, y1, x2, y2]` (`Linear` is `[0, 0, 1, 1]`).
    pub fn points(self) -> [f64; 4] {
        match self {
            Easing::Linear => [0.0, 0.0, 1.0, 1.0],
            Easing::CubicBezier(a, b, c, d) => [a, b, c, d],
        }
    }
}

fn bezier(p1: f64, p2: f64, u: f64) -> f64 {
    let v = 1.0 - u;
    3.0 * p1 * u * v * v + 3.0 * p2 * u * u * v + u * u * u
}

fn bezier_dx(p1: f64, p2: f64, u: f64) -> f64 {
    let v = 1.0 - u;
    3.0 * p1 * v * v + 6.0 * (p2 - p1) * u * v + 3.0 * (1.0 - p2) * u * u
}

/// Finds the curve parameter whose x is `x` (Newton, then bisection).
fn solve_x(x1: f64, x2: f64, x: f64) -> f64 {
    let mut u = x;
    for _ in 0..8 {
        let err = bezier(x1, x2, u) - x;
        if err.abs() < 1e-9 {
            return u;
        }
        let d = bezier_dx(x1, x2, u);
        if d.abs() < 1e-9 {
            break;
        }
        u -= err / d;
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    u = x;
    for _ in 0..64 {
        let v = bezier(x1, x2, u);
        if (v - x).abs() < 1e-12 {
            break;
        }
        if v < x {
            lo = u;
        } else {
            hi = u;
        }
        u = (lo + hi) / 2.0;
    }
    u
}

/// The ease-out the app is built on (`--ease-out`, Tailwind `ease-out`,
/// framer `EASE`/`OUT`): `cubic-bezier(0.23, 1, 0.32, 1)`.
pub const EMIL_OUT: Easing = Easing::CubicBezier(0.23, 1.0, 0.32, 1.0);
/// `--ease-in-out` and the overridden Tailwind `ease-in-out` (unused by sites).
pub const EMIL_IN_OUT: Easing = Easing::CubicBezier(0.77, 0.0, 0.175, 1.0);
/// `--ease-drawer` / Tailwind `ease-drawer` (unused by sites).
pub const DRAWER: Easing = Easing::CubicBezier(0.32, 0.72, 0.0, 1.0);
/// Tailwind's default `transition-*` timing: `cubic-bezier(0.4, 0, 0.2, 1)`.
pub const CSS_STANDARD: Easing = Easing::CubicBezier(0.4, 0.0, 0.2, 1.0);
/// CSS `ease`, the default of keyframe animations without an `ease-*` class.
pub const CSS_EASE: Easing = Easing::CubicBezier(0.25, 0.1, 0.25, 1.0);
/// CSS `ease-in-out` and framer `"easeInOut"`.
pub const EASE_IN_OUT: Easing = Easing::CubicBezier(0.42, 0.0, 0.58, 1.0);
/// framer `"easeOut"`; also what a framer transition with only a `duration`
/// resolves to (motion-dom 12.40 `animateMotionValue` sets `ease: "easeOut"`).
pub const EASE_OUT: Easing = Easing::CubicBezier(0.0, 0.0, 0.58, 1.0);
/// framer's default tween for opacity, colour and filter.
pub const FRAMER_DEFAULT: Easing = Easing::CubicBezier(0.25, 0.1, 0.35, 1.0);
/// framer's default layout transition easing.
pub const FRAMER_LAYOUT: Easing = Easing::CubicBezier(0.4, 0.0, 0.1, 1.0);
/// Ease-in of the Tray exit (TRY-08).
pub const EASE_IN: Easing = Easing::CubicBezier(0.4, 0.0, 1.0, 1.0);
/// Onboarding `IN`: beat exits.
pub const ONB_IN: Easing = Easing::CubicBezier(0.5, 0.0, 0.78, 0.0);
/// `RECOIL_TRANSITION`'s overshooting ease (drag-out recoil, drop icon pop).
pub const RECOIL: Easing = Easing::CubicBezier(0.34, 1.4, 0.5, 1.0);
/// slot-text's roll and the favourite star pop.
pub const OVERSHOOT: Easing = Easing::CubicBezier(0.34, 1.56, 0.64, 1.0);
/// Confetti flight.
pub const CONFETTI: Easing = Easing::CubicBezier(0.2, 0.7, 0.4, 1.0);
/// Backup button phase swap and slot-text cell width.
pub const SNAP_OUT: Easing = Easing::CubicBezier(0.2, 0.0, 0.0, 1.0);
/// Tailwind `ping`.
pub const PING: Easing = Easing::CubicBezier(0.0, 0.0, 0.2, 1.0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_and_linear() {
        for e in [EMIL_OUT, CSS_STANDARD, RECOIL, OVERSHOOT, ONB_IN] {
            assert_eq!(e.sample(0.0), 0.0);
            assert_eq!(e.sample(1.0), 1.0);
        }
        assert_eq!(Easing::Linear.sample(0.3), 0.3);
    }

    #[test]
    fn known_midpoints() {
        // CSS `ease` at 50% time is ≈ 0.8024 (WebKit's UnitBezier).
        assert!((CSS_EASE.sample(0.5) - 0.8024).abs() < 1e-3);
        // Symmetric ease-in-out passes through the middle.
        assert!((EASE_IN_OUT.sample(0.5) - 0.5).abs() < 1e-9);
        // The recoil ease overshoots 1 on the way back.
        assert!((0..100)
            .map(|i| RECOIL.sample(i as f64 / 100.0))
            .any(|v| v > 1.0));
    }
}
