//! Platform-independent maths for the cover renderers.
//!
//! `f64::sin`, `exp`, `ln` and `powf` call the platform's libm, whose last
//! bit differs between macOS, Linux and Windows. A last-bit difference can
//! flip a pixel, so the renderers use these instead: built only from `+ - * /`,
//! `floor` and `sqrt`, which IEEE 754 defines exactly (and Rust never fuses
//! into FMA), so every platform computes the same bits.

use std::f64::consts::{FRAC_PI_2, LN_2, PI, SQRT_2, TAU};

/// `sin(x)`. Absolute error below 1e-15 on the arguments the renderers use.
pub(crate) fn sin(x: f64) -> f64 {
    // Reduce to [-π, π], then to [-π/2, π/2] with sin(π - r) = sin(r).
    let mut r = x - (x / TAU + 0.5).floor() * TAU;
    if r > FRAC_PI_2 {
        r = PI - r;
    } else if r < -FRAC_PI_2 {
        r = -PI - r;
    }
    let r2 = r * r;
    // Taylor series to r^19: the first omitted term is below 4e-16 at π/2.
    let mut t = 1.0 / 121_645_100_408_832_000.0; // 1/19!
    for d in [
        -1.0 / 355_687_428_096_000.0, // 1/17!
        1.0 / 1_307_674_368_000.0,
        -1.0 / 6_227_020_800.0,
        1.0 / 39_916_800.0,
        -1.0 / 362_880.0,
        1.0 / 5_040.0,
        -1.0 / 120.0,
        1.0 / 6.0,
    ] {
        t = d + r2 * t;
    }
    // sin r = r (1 - r²/6 + r⁴/120 - …): the loop built the bracket's tail.
    r - r * r2 * t
}

/// `cos(x)`.
pub(crate) fn cos(x: f64) -> f64 {
    sin(x + FRAC_PI_2)
}

/// `2^k` for an integer `k` in the normal range, exactly.
fn pow2(k: i64) -> f64 {
    f64::from_bits(((k + 1023) as u64) << 52)
}

/// `e^x`. Relative error about 1e-16; 0 below -700.
pub(crate) fn exp(x: f64) -> f64 {
    if x < -700.0 {
        return 0.0;
    }
    let x = x.min(700.0);
    let k = (x / LN_2 + 0.5).floor();
    let r = x - k * LN_2;
    // Taylor series of e^r, |r| ≤ ln2/2, to r^13 (first omitted term below
    // 2e-17), Horner form with exact-to-the-bit constant reciprocals.
    const INV: [f64; 13] = [
        1.0 / 13.0,
        1.0 / 12.0,
        1.0 / 11.0,
        1.0 / 10.0,
        1.0 / 9.0,
        1.0 / 8.0,
        1.0 / 7.0,
        1.0 / 6.0,
        1.0 / 5.0,
        1.0 / 4.0,
        1.0 / 3.0,
        1.0 / 2.0,
        1.0,
    ];
    let mut t = 1.0;
    for inv in INV {
        t = 1.0 + t * r * inv;
    }
    t * pow2(k as i64)
}

/// `ln(x)` for `x > 0`.
pub(crate) fn ln(x: f64) -> f64 {
    debug_assert!(x > 0.0);
    // x = m · 2^e with m in [√½, √2).
    let bits = x.to_bits();
    let mut e = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if m >= SQRT_2 {
        m *= 0.5;
        e += 1;
    }
    // ln m = 2 atanh(s), s = (m-1)/(m+1), |s| ≤ 0.172.
    let s = (m - 1.0) / (m + 1.0);
    let s2 = s * s;
    let mut t = 0.0;
    for n in (0..12).rev() {
        t = 1.0 / (2 * n + 1) as f64 + s2 * t;
    }
    2.0 * s * t + e as f64 * LN_2
}

/// `x^y` for `x ≥ 0`.
pub(crate) fn pow(x: f64, y: f64) -> f64 {
    if x == 0.0 {
        return if y == 0.0 { 1.0 } else { 0.0 };
    }
    exp(y * ln(x))
}

/// JavaScript's `Math.round`: halves round up (towards +∞).
pub(crate) fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// JavaScript's `ToInt32` of an integer-valued double.
pub(crate) fn to_int32(v: f64) -> i32 {
    (v as i128).rem_euclid(1 << 32) as u32 as i32
}

/// A `Uint8ClampedArray` store: clamp to 0..=255, round half to even.
pub(crate) fn clamp_u8(v: f64) -> u8 {
    if v.is_nan() {
        return 0;
    }
    v.clamp(0.0, 255.0).round_ties_even() as u8
}

/// A 64-bit mix (SplitMix64's finaliser): the seed-to-parameter source.
pub(crate) fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A tiny deterministic generator for per-cover parameters.
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Rng(mix64(seed ^ 0x5157_4b42_434f_5652)) // "QWKBCOVR"
    }

    /// Uniform in [0, 1).
    pub(crate) fn unit(&mut self) -> f64 {
        self.0 = mix64(self.0);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in [lo, hi).
    pub(crate) fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_functions_match_libm_closely() {
        let mut x = -40.0;
        while x < 40.0 {
            assert!((sin(x) - x.sin()).abs() < 2e-14, "sin {x}");
            assert!((cos(x) - x.cos()).abs() < 2e-14, "cos {x}");
            x += 0.0137;
        }
        let mut x = -30.0;
        while x < 30.0 {
            assert!((exp(x) / x.exp() - 1.0).abs() < 1e-14, "exp {x}");
            x += 0.0173;
        }
        let mut x = 1e-6;
        while x < 1e6 {
            assert!((ln(x) - x.ln()).abs() < 1e-13, "ln {x}");
            assert!((pow(x, 0.85) / x.powf(0.85) - 1.0).abs() < 1e-13, "pow {x}");
            x *= 1.37;
        }
    }

    #[test]
    fn js_semantics() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(-0.4), 0.0);
        assert_eq!(clamp_u8(127.5), 128);
        assert_eq!(clamp_u8(126.5), 126);
        assert_eq!(clamp_u8(300.0), 255);
        assert_eq!(to_int32(4_294_967_296.0 + 5.0), 5);
        assert_eq!(to_int32(2_147_483_648.0), i32::MIN);
    }
}
