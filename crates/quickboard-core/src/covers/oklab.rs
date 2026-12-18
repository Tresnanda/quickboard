//! OKLab (Björn Ottosson's perceptual colour space) for the cover palettes:
//! lightness and chroma behave evenly across hues, so a ramp can darken a
//! yellow without it turning olive. Built on `math`'s deterministic `pow`,
//! so conversions give the same bits on every platform.

use super::math::{cos, pow, sin};
use super::Rgb;

/// An OKLab colour: `[L, a, b]`, L in 0..1.
pub type Lab = [f64; 3];

fn to_linear(c: f64) -> f64 {
    let c = c / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        pow((c + 0.055) / 1.055, 2.4)
    }
}

fn from_linear(c: f64) -> f64 {
    let c = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * pow(c, 1.0 / 2.4) - 0.055
    };
    c * 255.0
}

fn cbrt(x: f64) -> f64 {
    if x < 0.0 {
        -pow(-x, 1.0 / 3.0)
    } else {
        pow(x, 1.0 / 3.0)
    }
}

/// sRGB (0..255 per channel) to OKLab.
pub fn from_srgb(rgb: Rgb) -> Lab {
    let [r, g, b] = rgb.map(to_linear);
    let l = cbrt(0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b);
    let m = cbrt(0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b);
    let s = cbrt(0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b);
    [
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    ]
}

/// OKLab to linear sRGB (0..1 in gamut).
fn to_linear_srgb([l, a, b]: Lab) -> [f64; 3] {
    let l_ = l + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
    let m_ = l - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
    let s_ = l - 0.089_484_177_5 * a - 1.291_485_548_0 * b;
    let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    [
        4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3,
        -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_319_396_5 * s3,
        -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701_0 * s3,
    ]
}

fn in_gamut(c: [f64; 3]) -> bool {
    c.iter().all(|v| (-1e-9..=1.0 + 1e-9).contains(v))
}

/// OKLab to sRGB (0..255), keeping lightness and hue: a colour outside
/// sRGB loses chroma until it fits (bisection, a fixed number of steps).
pub fn to_srgb(lab: Lab) -> Rgb {
    let lab = [lab[0].clamp(0.0, 1.0), lab[1], lab[2]];
    let mut lin = to_linear_srgb(lab);
    if !in_gamut(lin) {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..24 {
            let k = (lo + hi) * 0.5;
            if in_gamut(to_linear_srgb([lab[0], lab[1] * k, lab[2] * k])) {
                lo = k;
            } else {
                hi = k;
            }
        }
        lin = to_linear_srgb([lab[0], lab[1] * lo, lab[2] * lo]);
    }
    lin.map(|c| from_linear(c.clamp(0.0, 1.0)))
}

/// Chroma: the length of `(a, b)`.
pub fn chroma(lab: Lab) -> f64 {
    (lab[1] * lab[1] + lab[2] * lab[2]).sqrt()
}

/// A colour of lightness `l` and chroma `c` whose hue is `axis`'s turned by
/// `turn` degrees (positive: red → yellow → green → blue → magenta).
pub fn lch_from(axis: Lab, l: f64, c: f64, turn: f64) -> Lab {
    let n = chroma(axis).max(1e-12);
    let (ua, ub) = (axis[1] / n, axis[2] / n);
    let r = turn * std::f64::consts::PI / 180.0;
    let (cr, sr) = (cos(r), sin(r));
    [l, c * (ua * cr - ub * sr), c * (ua * sr + ub * cr)]
}

/// Linear interpolation in OKLab.
pub fn mix(a: Lab, b: Lab, t: f64) -> Lab {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_known_values() {
        for rgb in [
            [255.0, 255.0, 255.0],
            [0.0, 0.0, 0.0],
            [184.0, 155.0, 84.0],
            [122.0, 104.0, 192.0],
            [10.0, 200.0, 90.0],
        ] {
            let back = to_srgb(from_srgb(rgb));
            assert!(
                rgb.iter().zip(back).all(|(a, b)| (a - b).abs() < 1e-3),
                "{rgb:?} → {back:?}"
            );
        }
        let w = from_srgb([255.0, 255.0, 255.0]);
        assert!((w[0] - 1.0).abs() < 1e-6 && chroma(w) < 1e-6);
        // Pure red: L 0.628, C 0.258 (Ottosson's reference values).
        let r = from_srgb([255.0, 0.0, 0.0]);
        assert!((r[0] - 0.628).abs() < 1e-3 && (chroma(r) - 0.2577).abs() < 1e-3);
    }

    #[test]
    fn out_of_gamut_keeps_lightness_and_fits() {
        let lab = lch_from([0.5, 1.0, 0.0], 0.5, 0.4, 60.0);
        let rgb = to_srgb(lab);
        assert!(rgb.iter().all(|c| (0.0..=255.0).contains(c)));
        let back = from_srgb(rgb);
        assert!((back[0] - 0.5).abs() < 1e-3, "{back:?}");
        assert!(chroma(back) < 0.4);
    }
}
