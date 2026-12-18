//! The renderers: determinism, seeds, and Dither's fidelity to
//! `dither-shot.ts`. The golden values were computed by running the script's
//! own functions (extracted verbatim, types stripped) under Node 26.

use super::dither::{self, DitherPalette, Hue};
use super::*;

fn spec(style: CoverStyle, seed: u64) -> CoverSpec {
    CoverSpec {
        style,
        source: CoverSource::Tint(Tint::Violet),
        width: CARD_2X.0,
        height: CARD_2X.1,
        seed,
    }
}

/// FNV-1a over the bytes: a short fingerprint of a render.
fn fingerprint(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, &x| {
        (h ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn close(a: [f64; 3], b: [f64; 3], tol: f64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol)
}

#[test]
fn the_same_spec_gives_the_same_bytes() {
    for style in [CoverStyle::Silk, CoverStyle::Dither] {
        let a = render(&spec(style, 7));
        assert_eq!(a.len(), (CARD_2X.0 * CARD_2X.1 * 4) as usize);
        assert_eq!(a, render(&spec(style, 7)));
        assert_eq!(render_png(&spec(style, 7)), render_png(&spec(style, 7)));
    }
}

#[test]
fn different_seeds_give_different_bytes() {
    for style in [CoverStyle::Silk, CoverStyle::Dither] {
        assert_ne!(
            render(&spec(style, 1)),
            render(&spec(style, 2)),
            "{style:?}"
        );
    }
    assert_ne!(seed_for("Work"), seed_for("Home"));
    assert_eq!(seed_for(" Work "), seed_for("work"));
}

/// Pins the exact pixels, so a platform that computes differently (or an
/// unintended change) fails here. Changing the renderers on purpose: bump
/// [`RENDERER_VERSION`] and update these.
#[test]
fn renders_are_pinned() {
    assert_eq!(RENDERER_VERSION, 1);
    let silk = render(&spec(CoverStyle::Silk, seed_for("Work")));
    let dither = render(&spec(CoverStyle::Dither, seed_for("Work")));
    assert_eq!(
        (fingerprint(&silk), fingerprint(&dither)),
        (SILK_FINGERPRINT, DITHER_FINGERPRINT)
    );
}

const SILK_FINGERPRINT: u64 = 11_948_475_342_942_536_853;
const DITHER_FINGERPRINT: u64 = 5_570_832_831_304_924_351;

#[test]
fn silk_is_opaque_pastel_and_grainy_without_banding() {
    let px = render(&spec(CoverStyle::Silk, seed_for("Work")));
    assert!(px.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    let lum: Vec<f64> = px
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| 0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64)
        .collect();
    let mean = lum.iter().sum::<f64>() / lum.len() as f64;
    assert!(
        (150.0..235.0).contains(&mean),
        "pastel: mean luminance {mean}"
    );
    // Grain: neighbouring pixels differ, and no long run of identical
    // pixels (a band) survives in any row.
    let w = CARD_2X.0 as usize;
    let mut longest = 0;
    for row in px.chunks_exact(w * 4) {
        let mut run = 1;
        for x in 1..w {
            if row[x * 4..x * 4 + 3] == row[(x - 1) * 4..(x - 1) * 4 + 3] {
                run += 1;
                longest = longest.max(run);
            } else {
                run = 1;
            }
        }
    }
    assert!(longest < 6, "a run of {longest} identical pixels");
}

#[test]
fn bayer_matches_the_script() {
    let ts = [
        -0.46875, 0.03125, -0.34375, 0.15625, 0.28125, -0.21875, 0.40625, -0.09375, -0.28125,
        0.21875, -0.40625, 0.09375, 0.46875, -0.03125, 0.34375, -0.15625,
    ];
    assert_eq!(dither::bayer(), ts);
    assert_eq!(
        (dither::STEPS, dither::GLOW_STEPS, dither::MID),
        (40, 10, 0.6)
    );
    assert_eq!((dither::TOP_CURVE, dither::BOTTOM_CURVE), (1.6, 0.85));
}

#[test]
fn hash_matches_the_script() {
    for (x, y, v) in [
        (0, 0, 0.0),
        (1, 0, 0.508124460584513),
        (0, 1, 0.7682745563258125),
        (37, 91, 0.38770587751355623),
        (355, 263, 0.26190260338175636),
        (1000, 3, 0.32251742862223587),
    ] {
        assert_eq!(dither::hash(x, y), v, "hash({x}, {y})");
    }
}

fn violet_hue() -> Hue {
    Hue { h: 253.33, s: 0.4 }
}

#[test]
fn palette_and_ramp_match_the_script() {
    let p = DitherPalette::from_hue(violet_hue());
    // hsl() is plain arithmetic: equal to the last bit.
    assert_eq!(p.top, [197.37918, 204.35761097999998, 225.92082]);
    assert_eq!(p.mid, [115.08485835000005, 69.49515000000001, 211.00485]);
    assert_eq!(p.bottom, [45.509181900000044, 15.4071, 81.49289999999999]);
    assert_eq!(
        p.glow,
        [203.43134999999998, 201.45000000000002, 237.14999999999998]
    );
    // The ramp's curves use pow, here our own: equal to ~1e-12.
    let ramp = dither::ramp(&p);
    for (i, v) in [
        (0, [197.37918, 204.35761097999998, 225.92082]),
        (
            1,
            [196.84875437369683, 203.48835895998405, 225.82467955469906],
        ),
        (
            13,
            [165.2474683062742, 151.70073712003168, 220.0968987614164],
        ),
        (
            23,
            [117.32407426278871, 73.16473694852132, 211.41071126368146],
        ),
        (
            24,
            [110.72241207333587, 66.10378933526981, 202.88435512465315],
        ),
        (
            30,
            [81.59495655189846, 43.46013926959685, 148.66492449029062],
        ),
        (39, [45.509181900000044, 15.4071, 81.49289999999999]),
    ] {
        assert!(close(ramp[i], v, 1e-9), "ramp[{i}] {:?} vs {v:?}", ramp[i]);
    }
}

#[test]
fn to_hue_matches_the_script() {
    for (rgb, h, s) in [
        (
            [122.0, 104.0, 192.0],
            252.2727272727273,
            0.41121495327102797,
        ),
        ([200.0, 200.0, 200.0], 220.0, 0.0),
        ([255.0, 10.0, 30.0], -4.897959183673469, 1.0000000000000002),
        ([10.0, 200.0, 90.0], 145.26315789473685, 0.9047619047619049),
    ] {
        assert_eq!(dither::to_hue(rgb), Hue { h, s }, "{rgb:?}");
    }
}

/// Pixels of the script's own 356×264 render for hue 253.33, saturation
/// 0.4. (The whole image was also compared byte for byte for six hue/size
/// pairs up to 1200×800 while porting: identical.)
#[test]
fn dither_pixels_match_the_script() {
    let px = dither::render(&DitherPalette::from_hue(violet_hue()), 356, 264, (0, 0));
    for (x, y, rgba) in [
        (0, 0, [197, 204, 226, 255]),
        (355, 0, [197, 204, 226, 255]),
        (17, 131, [140, 110, 217, 255]),
        (200, 200, [82, 43, 149, 255]),
        (3, 263, [111, 92, 148, 255]),
        (355, 263, [49, 18, 89, 255]),
        (40, 250, [98, 75, 138, 255]),
    ] {
        let o = (y * 356 + x) * 4;
        assert_eq!(px[o..o + 4], rgba, "pixel ({x}, {y})");
    }
}

/// The script's `tint()` on a 32×32 image: an orange quarter on white, the
/// last column translucent (skipped).
#[test]
fn the_dominant_colour_sampler_matches_the_script() {
    let mut img = vec![0u8; 32 * 32 * 4];
    for y in 0..32 {
        for x in 0..32 {
            let o = (y * 32 + x) * 4;
            let rgb = if x < 16 && y < 16 {
                [240, 120, 40]
            } else {
                [250, 250, 248]
            };
            img[o..o + 3].copy_from_slice(&rgb);
            img[o + 3] = if x == 31 { 100 } else { 255 };
        }
    }
    let rgb = dither::dominant_rgb(&img);
    assert!(
        close(rgb, [255.0, 134.35945266828418, 32.32412735132533], 1e-9),
        "{rgb:?}"
    );
    let hue = dominant_hue(&img, 32, 32);
    assert!(
        (hue.h - 27.493412044135837).abs() < 1e-9 && hue.s == 1.0,
        "{hue:?}"
    );
}

#[test]
fn tints_parse_and_default_like_the_ui() {
    for t in Tint::ALL {
        assert_eq!(Tint::parse(t.name()), Some(t));
    }
    assert_eq!(Tint::parse("teal"), None);
    // categoryTint() in src/lib/tints.ts, run under Node.
    for (name, t) in [
        ("Work", Tint::Clay),
        ("Home", Tint::Rose),
        ("Identity", Tint::Sky),
        ("Meetings", Tint::Sky),
    ] {
        assert_eq!(Tint::default_for_category(name), t, "{name}");
    }
    assert_eq!(Tint::default_for_category("  "), Tint::Stone);
}

#[test]
fn sizes_are_clamped() {
    let mut s = spec(CoverStyle::Dither, 0);
    (s.width, s.height) = (1, 100_000);
    assert_eq!(s.size(), (8, MAX_SIDE));
}
