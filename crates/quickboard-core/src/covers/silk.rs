//! Silk: a soft pastel mesh gradient with satin fold highlights and fine
//! monochrome film grain.
//!
//! 1. **Flow warp.** Pixel coordinates are bent by two low-frequency sine
//!    waves along a seeded diagonal, so everything drawn in the warped space
//!    flows in long soft curves.
//! 2. **Mesh.** Four colours sit at seeded points of the warped plane; each
//!    pixel is their Gaussian-weighted blend (normalised), which gives 2–4
//!    soft colour fields with no edges.
//! 3. **Folds.** Two to four layered satin folds: curved ridges in the
//!    warped plane, each a lit body that fades slowly on one side and stops
//!    at a crisp edge on the other, with a thin glossy rim of near-white
//!    along the edge and a faint crease shadow just past it. The bodies
//!    blend towards a near-white highlight of the palette's family, and a
//!    soft bloom of it sits on the broad fold's lit side.
//! 4. **Grain.** Per-pixel monochrome noise (triangular, from an integer
//!    hash) added before rounding: film grain that also dithers away any
//!    8-bit banding.
//!
//! Only `+ - * /`, `sqrt` and the deterministic functions in `math` are used,
//! so the bytes are the same on every platform.

use std::sync::OnceLock;

use super::math::{cos, exp, sin, Rng};
use super::Rgb;

/// The colours of a Silk cover, 0..255 per channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SilkPalette {
    /// The mesh colours, deepest first.
    pub fields: [Rgb; 4],
    /// What the folds glow towards.
    pub highlight: Rgb,
}

/// How much less the mesh weights fall off along the flow than across it.
const STRETCH: f64 = 0.5;

/// Grain strength: the half-width of the triangular noise, in 0..255 units.
pub const GRAIN: f64 = 11.0;

/// The most folds a cover has.
const MAX_FOLDS: usize = 4;

/// The glossy rim's half-width, as a share of the shorter side; never
/// thinner than [`RIM_MIN_PX`] pixels.
const RIM: f64 = 0.0045;
const RIM_MIN_PX: f64 = 0.9;

/// How far (share of the shorter side) the crease shadow sits past an
/// edge, and how much it darkens there.
const CREASE: f64 = 0.06;
const CREASE_DEPTH: f64 = 0.045;

struct Fold {
    angle_c: f64,
    angle_s: f64,
    offset: f64,
    amp: f64,
    freq: f64,
    phase: f64,
    /// Width of the crisp side (past the edge) and of the lit body.
    sharp: f64,
    soft: f64,
    /// How far the body lifts towards the highlight.
    strength: f64,
    /// How bright the rim along the edge is, at its brightest: it waxes
    /// and wanes along the fold (`glint` frequency and phase).
    gloss: f64,
    glint: (f64, f64),
}

struct Params {
    flip: bool,
    dir_c: f64,
    dir_s: f64,
    warp: [(f64, f64, f64); 2],
    points: [(f64, f64); 4],
    sigma2: [f64; 4],
    folds: Vec<Fold>,
    /// Centre, squared radius and strength of the bloom.
    bloom: (f64, f64, f64, f64),
}

fn params(seed: u64, aspect: f64) -> Params {
    let mut r = Rng::new(seed);
    let flip = r.unit() < 0.5;
    let a = r.range(0.18, 0.36) * std::f64::consts::PI;
    let warp = [
        (r.range(0.14, 0.22), r.range(1.2, 1.8), r.range(0.0, 6.3)),
        (r.range(0.03, 0.06), r.range(2.6, 3.6), r.range(0.0, 6.3)),
    ];
    // The deepest colour low on one side, the palest across from it, the
    // other two in between: a diagonal blend like the references.
    let hx = aspect * 0.5;
    let points = [
        (-hx * r.range(0.6, 1.1), r.range(0.15, 0.55)),
        (r.range(-0.25, 0.15), r.range(-0.1, 0.25)),
        (hx * r.range(0.55, 1.0), r.range(-0.55, -0.1)),
        (hx * r.range(0.2, 0.8), r.range(0.15, 0.6)),
    ];
    let sigma2 = [
        r.range(0.36, 0.48),
        r.range(0.28, 0.38),
        r.range(0.32, 0.44),
        r.range(0.22, 0.30),
    ]
    .map(|s| s * s);
    // One broad fold, a second across it, often thin ribbons layered on
    // top: overlapping petals, like the references.
    let roll = r.unit();
    let n_folds = if roll < 0.3 {
        2
    } else if roll < 0.8 {
        3
    } else {
        MAX_FOLDS
    };
    let mut folds = Vec::new();
    for i in 0..n_folds {
        let side = if r.unit() < 0.5 { -1.0 } else { 1.0 };
        let (turn, offset, sharp, soft, strength, gloss) = match i {
            0 => (
                r.range(-0.2, 0.2),
                r.range(-0.12, 0.12),
                r.range(0.014, 0.024),
                r.range(0.2, 0.3),
                r.range(0.8, 0.92),
                r.range(0.5, 0.7),
            ),
            1 => (
                r.range(0.25, 0.6) * side,
                r.range(0.2, 0.4) * side,
                r.range(0.012, 0.02),
                r.range(0.12, 0.2),
                r.range(0.5, 0.66),
                r.range(0.4, 0.6),
            ),
            _ => (
                r.range(-0.5, 0.5),
                r.range(-0.35, 0.35),
                r.range(0.008, 0.014),
                r.range(0.05, 0.1),
                r.range(0.3, 0.45),
                r.range(0.3, 0.45),
            ),
        };
        let fa = a + turn;
        folds.push(Fold {
            angle_c: cos(fa),
            angle_s: sin(fa),
            offset,
            amp: r.range(0.06, 0.16),
            freq: r.range(2.2, 3.6),
            phase: r.range(0.0, 6.3),
            sharp,
            soft,
            strength,
            gloss,
            glint: (r.range(2.0, 4.0), r.range(0.0, 6.3)),
        });
    }
    // The bloom: on the broad fold's ridge, a little into its lit body.
    let f0 = &folds[0];
    let (bu, bv) = (f0.offset - f0.soft * 0.4, r.range(-0.3, 0.3));
    let radius = r.range(0.2, 0.3);
    let bloom = (
        bu * f0.angle_c - bv * f0.angle_s,
        bu * f0.angle_s + bv * f0.angle_c,
        radius * radius,
        r.range(0.3, 0.45),
    );
    Params {
        flip,
        bloom,
        dir_c: cos(a),
        dir_s: sin(a),
        warp,
        points,
        sigma2,
        folds,
    }
}

/// Integer hash of a pixel and the seed, uniform in [0, 1).
fn noise(x: u32, y: u32, seed: u32) -> f64 {
    let mut h = x
        .wrapping_mul(0x8da6_b343)
        .wrapping_add(y.wrapping_mul(0xd816_3841))
        .wrapping_add(seed.wrapping_mul(0xcb1a_b31f));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h >> 8) as f64 / (1u32 << 24) as f64
}

/// The smooth fields (mesh colour, fold distances) are evaluated on a grid
/// this many pixels apart and interpolated: they bend over tens of pixels,
/// so the error is far below a pixel and the grain hides it.
const GRID: u32 = 4;

/// Values carried per grid node: mesh RGB, then the fold distances, then
/// each fold's rim brightness along it, then the bloom.
const NODE: usize = 4 + 2 * MAX_FOLDS;
const GLINT: usize = 3 + MAX_FOLDS;
const BLOOM: usize = 3 + 2 * MAX_FOLDS;

/// `exp(-x)` for `x` in `0..GAUSS_END`, tabulated: the per-pixel fold
/// shapes need several a pixel, and a table lookup is far cheaper than
/// [`exp`] (and as deterministic: it is built from it).
const GAUSS_END: f64 = 36.0;
const GAUSS_N: usize = 4096;

fn gauss_table() -> &'static [f64] {
    static T: OnceLock<Vec<f64>> = OnceLock::new();
    T.get_or_init(|| {
        (0..=GAUSS_N + 1)
            .map(|i| exp(-(i as f64) * GAUSS_END / GAUSS_N as f64))
            .collect()
    })
}

/// `exp(-x)` for `x ≥ 0`, 0 from [`GAUSS_END`] on (linear between entries,
/// relative error below 1e-5).
fn gauss(t: &[f64], x: f64) -> f64 {
    if x >= GAUSS_END {
        return 0.0;
    }
    let f = x * (GAUSS_N as f64 / GAUSS_END);
    let i = f as usize;
    t[i] + (t[i + 1] - t[i]) * (f - i as f64)
}

/// The smooth fields at one point (pixel units, centre-relative `xx`, `yy`).
fn node(p: &Params, fields: &[Rgb; 4], xx: f64, yy: f64) -> [f64; NODE] {
    let xx = if p.flip { -xx } else { xx };
    // Flow warp: along `u`, bent by sines of `v`.
    let u = xx * p.dir_c + yy * p.dir_s;
    let v = -xx * p.dir_s + yy * p.dir_c;
    let (a0, f0, ph0) = p.warp[0];
    let (a1, f1, ph1) = p.warp[1];
    let bend = a0 * sin(f0 * v + ph0) + a1 * sin(f1 * v + f0 * 0.5 * u + ph1);
    let wu = u + bend;
    // Back to x/y, warped.
    let wx = wu * p.dir_c - v * p.dir_s;
    let wy = wu * p.dir_s + v * p.dir_c;

    // Mesh: normalised Gaussian weights of the four colour points,
    // stretched along the flow so the fields lie in curved bands.
    let mut out = [0.0f64; NODE];
    let mut total = 0.0;
    for (i, field) in fields.iter().enumerate() {
        let dx = wx - p.points[i].0;
        let dy = wy - p.points[i].1;
        let du = dx * p.dir_c + dy * p.dir_s;
        let dv = (-dx * p.dir_s + dy * p.dir_c) * STRETCH;
        let wgt = exp(-(du * du + dv * dv) / p.sigma2[i]) + 1e-6;
        out[0] += field[0] * wgt;
        out[1] += field[1] * wgt;
        out[2] += field[2] * wgt;
        total += wgt;
    }
    for ch in &mut out[..3] {
        *ch /= total;
    }
    // Folds: signed distance across each fold's curved ridge.
    for (k, f) in p.folds.iter().enumerate() {
        let fu = xx * f.angle_c + yy * f.angle_s;
        let fv = -xx * f.angle_s + yy * f.angle_c;
        out[3 + k] = fu + bend * 0.8 + f.amp * sin(f.freq * fv + f.phase) - f.offset;
        let m = 0.5 + 0.5 * sin(f.glint.0 * fv + f.glint.1);
        out[GLINT + k] = f.gloss * (0.1 + 0.9 * m * m);
    }
    let (bx, by, br2, bs) = p.bloom;
    let (dx, dy) = (xx - bx, yy - by);
    out[BLOOM] = exp(-(dx * dx + dy * dy) / br2) * bs;
    out
}

/// Draw a `w`×`h` Silk cover as RGBA8.
pub fn render(pal: &SilkPalette, w: u32, h: u32, seed: u64) -> Vec<u8> {
    let s = h.min(w).max(1) as f64;
    let aspect = w as f64 / h.max(1) as f64;
    let p = params(seed, aspect.max(1.0 / aspect));
    let grain_seed = (seed ^ (seed >> 32)) as u32;
    let hi = pal.highlight;
    let (cx, cy) = (w as f64 * 0.5, h as f64 * 0.5);
    let rim_w = RIM.max(RIM_MIN_PX / s);
    let table = gauss_table();

    // The grid of smooth fields, one node every GRID pixels (and one past
    // the last pixel), at pixel centres.
    let nx = ((w - 1) / GRID + 2) as usize;
    let ny = ((h - 1) / GRID + 2) as usize;
    let mut grid = vec![[0.0f64; NODE]; nx * ny];
    for j in 0..ny {
        let yy = ((j as u32 * GRID) as f64 + 0.5 - cy) / s;
        for i in 0..nx {
            let xx = ((i as u32 * GRID) as f64 + 0.5 - cx) / s;
            grid[j * nx + i] = node(&p, &pal.fields, xx, yy);
        }
    }

    let g = GRID as f64;
    let mut line = vec![[0.0f64; NODE]; nx];
    let mut out = vec![0u8; (w as usize) * (h as usize) * 4];
    for y in 0..h {
        // Interpolate down to this row once, then along it per pixel.
        let j = (y / GRID) as usize;
        let ty = (y % GRID) as f64 / g;
        for (i, l) in line.iter_mut().enumerate() {
            let (a, b) = (&grid[j * nx + i], &grid[(j + 1) * nx + i]);
            for k in 0..NODE {
                l[k] = a[k] + (b[k] - a[k]) * ty;
            }
        }
        let row = &mut out[(y * w * 4) as usize..((y + 1) * w * 4) as usize];
        for (x, px) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let i = x / GRID as usize;
            let tx = (x as u32 % GRID) as f64 / g;
            let (a, b) = (&line[i], &line[i + 1]);
            let mut v = [0.0f64; NODE];
            for k in 0..NODE {
                v[k] = a[k] + (b[k] - a[k]) * tx;
            }

            // Each fold: the lit body (d < 0) fades slowly, the crisp side
            // (d ≥ 0) falls off fast; a thin rim glints along the edge and
            // a faint crease shadow sits just past it.
            let (mut lift, mut rim, mut shade) = (v[BLOOM], 0.0f64, 0.0f64);
            for (k, f) in p.folds.iter().enumerate() {
                let d = v[3 + k];
                let t = if d >= 0.0 { d / f.sharp } else { d / f.soft };
                lift += (1.0 - lift) * gauss(table, t * t) * f.strength;
                let e = d / rim_w;
                rim += (1.0 - rim) * gauss(table, e * e) * v[GLINT + k];
                if d > 0.0 {
                    let c = d / CREASE - 1.0;
                    shade += gauss(table, c * c * 4.0) * f.strength;
                }
            }
            let mut c = [v[0], v[1], v[2]];
            let dim = 1.0 - CREASE_DEPTH * shade.min(1.0) * (1.0 - lift);
            for (ch, hv) in c.iter_mut().zip(hi) {
                *ch *= dim;
                *ch += (hv - *ch) * lift;
                *ch += (255.0 - *ch) * rim;
            }

            // Grain: triangular, the same on all three channels.
            let gr = (noise(x as u32, y, grain_seed) + noise(y ^ 0x5bd1, x as u32, !grain_seed)
                - 1.0)
                * GRAIN;
            px[0] = (c[0] + gr).clamp(0.0, 255.0).round() as u8;
            px[1] = (c[1] + gr).clamp(0.0, 255.0).round() as u8;
            px[2] = (c[2] + gr).clamp(0.0, 255.0).round() as u8;
            px[3] = 255;
        }
    }
    out
}
