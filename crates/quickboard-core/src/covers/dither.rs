//! Dither: a port of `dither-shot.ts` from the owner's studio-trace site
//! (`trace-web3/src/scripts/dither-shot.ts`). Same constants, same operation
//! order, JavaScript rounding semantics for the 40-step ramp, the glow and
//! the hash + Bayer dither.
//!
//! The palette departs from the script since the owner's 2026-12-19 review:
//! its dark end went near-black, and olive or brown for the warm hues. The
//! script's three stops are still the anchors, but the ramp now runs in
//! OKLab: the dark end is a deeper, still saturated version of the tint,
//! and the hue turns slightly along the ramp (warm hues towards red, greens
//! towards teal, blues towards violet). See [`DitherPalette::from_hue`].
//!
//! A palette from one hue (pale top, saturated band, deep tint, and a glow
//! colour), a 40-step vertical ramp, a soft glow low on the left, and
//! per-pixel hash noise plus 4×4 Bayer order picking between neighbouring
//! ramp shades, so the grain never goes rainbow.

use super::math::{clamp_u8, js_round, pow, to_int32};
use super::oklab::{self, Lab};
use super::Rgb;

/// Shades along the gradient (`STEPS`).
pub const STEPS: usize = 40;
/// Glow steps mixed towards the glow colour (`GLOW_STEPS`).
pub const GLOW_STEPS: usize = 10;
/// Where the ramp turns from top→mid to mid→bottom (`MID`).
pub const MID: f64 = 0.6;
/// The top→mid curve exponent.
pub const TOP_CURVE: f64 = 1.6;
/// The mid→bottom curve exponent.
pub const BOTTOM_CURVE: f64 = 0.85;
/// The glow's radius, as a fraction of the width.
pub const GLOW_RADIUS: f64 = 0.62;

/// The 4×4 Bayer matrix, centred: `(v + 0.5) / 16 - 0.5`.
pub fn bayer() -> [f64; 16] {
    [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map(|v| (v as f64 + 0.5) / 16.0 - 0.5)
}

/// The script's `hash(x, y)`: integer noise in [0, 1], with JavaScript's
/// number semantics (the second product is a rounded double, as in JS).
pub fn hash(x: i32, y: i32) -> f64 {
    let n = to_int32(x as f64 * 374_761_393.0 + y as f64 * 668_265_263.0);
    let n = to_int32((n ^ ((n as u32 >> 13) as i32)) as f64 * 1_274_126_177.0);
    (n ^ ((n as u32 >> 16) as i32)) as u32 as f64 / 4_294_967_295.0
}

/// The script's `hsl(h, s, l)`: h in degrees, s and l in 0..1, to 0..255.
pub fn hsl(h: f64, sat: f64, l: f64) -> Rgb {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let a = sat * l.min(1.0 - l);
    let f = |n: f64| {
        let k = (n + h / 30.0) % 12.0;
        255.0 * (l - a * (-1.0f64).max((k - 3.0).min(9.0 - k).min(1.0)))
    };
    [f(0.0), f(8.0), f(4.0)]
}

/// The script's `mix(a, b, t)`.
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A hue (degrees) and saturation (0..1), as the script's `toHue` returns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hue {
    pub h: f64,
    pub s: f64,
}

/// The script's `toHue([r, g, b])` (0..255 in). Grey gives `{220, 0}`.
pub fn to_hue(rgb: Rgb) -> Hue {
    let (r, g, b) = (rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    if d == 0.0 {
        return Hue { h: 220.0, s: 0.0 };
    }
    let h = if mx == r {
        ((g - b) / d) % 6.0
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    Hue {
        h: h * 60.0,
        s: d / (1.0 - (mx + mn - 1.0).abs()),
    }
}

/// The colours of a Dither cover: three OKLab stops for the ramp and the
/// glow colour (sRGB, 0..255 per channel).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DitherPalette {
    pub top: Lab,
    pub mid: Lab,
    pub bottom: Lab,
    pub glow: Rgb,
}

/// Linear interpolation over `(input hue°, value)` knots covering 0..=360.
fn knots(table: &[(f64, f64)], h: f64) -> f64 {
    let h = ((h % 360.0) + 360.0) % 360.0;
    for w in table.windows(2) {
        let ((h0, v0), (h1, v1)) = (w[0], w[1]);
        if h <= h1 {
            return v0 + (v1 - v0) * (h - h0) / (h1 - h0);
        }
    }
    table[table.len() - 1].1
}

/// The hue turn from the top of the ramp to the bottom, in OKLCH degrees,
/// by input (HSL) hue: negative turns towards red, positive towards blue.
/// Reds, oranges and yellows deepen towards crimson, rust and burnt
/// orange; greens towards teal; blues and violets towards violet.
const DRIFT: [(f64, f64); 13] = [
    (0.0, -16.0),
    (30.0, -20.0),
    (45.0, -30.0),
    (62.0, -30.0),
    (72.0, 0.0),
    (80.0, 20.0),
    (150.0, 22.0),
    (210.0, 20.0),
    (250.0, 14.0),
    (300.0, 12.0),
    (330.0, 0.0),
    (345.0, -16.0),
    (360.0, -16.0),
];

/// Turns the script's band hue for oranges and yellows (OKLCH degrees):
/// its HSL hue step pushes them towards yellow-green.
const WARM_TURN: [(f64, f64); 7] = [
    (0.0, 0.0),
    (15.0, -6.0),
    (25.0, -12.0),
    (48.0, -14.0),
    (62.0, -10.0),
    (78.0, 0.0),
    (360.0, 0.0),
];

/// How much lighter (OKLab L) the bottom stop is than the script's; most
/// for the warm hues, whose deep end read as mud.
const LIFT: [(f64, f64); 6] = [
    (0.0, 0.05),
    (15.0, 0.10),
    (25.0, 0.12),
    (62.0, 0.12),
    (80.0, 0.05),
    (360.0, 0.05),
];

/// The bottom stop keeps at least this share of the band's chroma.
pub const BOTTOM_CHROMA: f64 = 0.85;

/// The share of [`DRIFT`] above the band (the rest is below it).
const DRIFT_ABOVE: f64 = 0.25;

/// Chroma of a grey source (saturation 0: Stone, Graphite) relative to the
/// script's, which colours greys as strongly as a pale tint; rises to 1 at
/// saturation [`NEUTRAL_UNTIL`].
pub const NEUTRAL_CHROMA: f64 = 0.65;
/// See [`NEUTRAL_CHROMA`].
pub const NEUTRAL_UNTIL: f64 = 0.1;

impl DitherPalette {
    /// The palette for one hue. The script's `palette()` stops (a pale
    /// top, a saturated band, a deep dark) are taken to OKLab, then: the
    /// band of oranges and yellows turns away from yellow-green
    /// ([`WARM_TURN`]); the bottom is lifted ([`LIFT`]) and keeps most of
    /// the band's chroma ([`BOTTOM_CHROMA`]); and the hue turns by
    /// [`DRIFT`] from top to bottom. The glow is the script's.
    pub fn from_hue(Hue { h, s: sat }: Hue) -> Self {
        let vivid = (0.35 + sat * 1.4).min(1.0); // greys still get some colour
        let top = oklab::from_srgb(hsl(h - 28.0, 0.22 + vivid * 0.12, 0.83));
        let mid = oklab::from_srgb(hsl(h + 6.0, 0.38 + vivid * 0.26, 0.55));
        let bottom = oklab::from_srgb(hsl(h + 14.0, 0.5 + vivid * 0.2, 0.19));
        let axis = oklab::lch_from(mid, mid[0], 1.0, knots(&WARM_TURN, h));
        let drift = knots(&DRIFT, h);
        let neutral = NEUTRAL_CHROMA + (1.0 - NEUTRAL_CHROMA) * (sat / NEUTRAL_UNTIL).min(1.0);
        let band = oklab::chroma(mid) * neutral;
        DitherPalette {
            top: oklab::lch_from(axis, top[0], oklab::chroma(top), -drift * DRIFT_ABOVE),
            mid: oklab::lch_from(axis, mid[0], band, 0.0),
            bottom: oklab::lch_from(
                axis,
                bottom[0] + knots(&LIFT, h),
                (oklab::chroma(bottom) * neutral).max(band * BOTTOM_CHROMA),
                drift * (1.0 - DRIFT_ABOVE),
            ),
            glow: hsl(h - 10.0, 0.5, 0.86),
        }
    }
}

/// The script's `tint(img)` on an image already scaled to 32×32 RGBA (the
/// browser's `drawImage` does that step; see [`super::dominant_hue`]): the
/// weighted average colour, saturated pixels counting more, then pushed a
/// touch away from grey. Opaque pixels only; grey `[120, 124, 132]` if none.
pub fn dominant_rgb(rgba: &[u8]) -> Rgb {
    let (mut r, mut g, mut b, mut w) = (0.0, 0.0, 0.0, 0.0);
    for p in rgba.as_chunks::<4>().0 {
        if p[3] < 200 {
            continue;
        }
        let mx = p[0].max(p[1]).max(p[2]) as f64;
        let mn = p[0].min(p[1]).min(p[2]) as f64;
        let wt = 0.15 + (if mx != 0.0 { (mx - mn) / mx } else { 0.0 }) * 2.0;
        r += p[0] as f64 * wt;
        g += p[1] as f64 * wt;
        b += p[2] as f64 * wt;
        w += wt;
    }
    if w == 0.0 {
        return [120.0, 124.0, 132.0];
    }
    let avg = [r / w, g / w, b / w];
    let lum = avg[0] * 0.299 + avg[1] * 0.587 + avg[2] * 0.114;
    avg.map(|v| (lum + (v - lum) * 1.6).clamp(0.0, 255.0))
}

/// The 40-shade ramp, top to bottom: the script's curves, mixed in OKLab.
pub fn ramp(pal: &DitherPalette) -> [Rgb; STEPS] {
    std::array::from_fn(|i| {
        let u = i as f64 / (STEPS - 1) as f64;
        oklab::to_srgb(if u < MID {
            oklab::mix(pal.top, pal.mid, pow(u / MID, TOP_CURVE))
        } else {
            oklab::mix(
                pal.mid,
                pal.bottom,
                pow((u - MID) / (1.0 - MID), BOTTOM_CURVE),
            )
        })
    })
}

/// Draw a `w`×`h` Dither cover as RGBA8. `offset` shifts the noise field
/// (0, 0 is the script's placement); multiples of 4 keep the Bayer phase.
pub fn render(pal: &DitherPalette, w: u32, h: u32, offset: (i32, i32)) -> Vec<u8> {
    render_ramp(&ramp(pal), pal.glow, w, h, offset)
}

/// [`render`] from a ready ramp and glow colour: the script's drawing
/// loop, exactly.
pub fn render_ramp(ramp: &[Rgb; STEPS], glow: Rgb, w: u32, h: u32, offset: (i32, i32)) -> Vec<u8> {
    // Every (shade, glow step) colour up front, already as stored bytes.
    let mut lut = vec![[0u8; 3]; STEPS * (GLOW_STEPS + 1)];
    for (i, shade) in ramp.iter().enumerate() {
        for k in 0..=GLOW_STEPS {
            let c = if k > 0 {
                mix(*shade, glow, k as f64 / GLOW_STEPS as f64)
            } else {
                *shade
            };
            lut[i * (GLOW_STEPS + 1) + k] = c.map(clamp_u8);
        }
    }
    let bayer = bayer();
    let (wf, hf) = (w as f64, h as f64);
    let r2 = GLOW_RADIUS * GLOW_RADIUS;
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let yf = y as f64;
        let t = (yf / (hf - 1.0)) * (STEPS - 1) as f64;
        let dy = (yf / hf - 1.02) * (hf / wf);
        let row = &mut out[(y * w * 4) as usize..((y + 1) * w * 4) as usize];
        for (x, px) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let xf = x as f64;
            let th = (hash(x as i32 + offset.0, y as i32 + offset.1) - 0.5) * 2.2
                + bayer[(y as usize & 3) * 4 + (x & 3)] * 0.25;
            let ri = js_round(t + th).clamp(0.0, (STEPS - 1) as f64) as usize;
            // soft glow low on the left, dithered in its own few steps
            let dx = xf / wf - 0.04;
            let q = dx * dx + dy * dy;
            let gl = if q < r2 {
                1.0 - q.sqrt() / GLOW_RADIUS
            } else {
                0.0
            };
            let k = js_round(gl * gl * 0.45 * GLOW_STEPS as f64 + th * 0.5)
                .clamp(0.0, GLOW_STEPS as f64) as usize;
            let c = lut[ri * (GLOW_STEPS + 1) + k];
            px.copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    out
}
