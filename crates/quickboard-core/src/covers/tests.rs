//! The renderers: determinism, seeds, and Dither's fidelity to
//! `dither-shot.ts`. The script's golden values were computed by running its
//! own functions (extracted verbatim, types stripped) under Node 26.
//!
//! Dither's palette intentionally departs from the script since the owner's
//! 2026-12-19 review (deeper tinted dark ends, a hue turn along the ramp):
//! the script's `palette()` lives on below as [`script_palette`], to keep
//! checking the parts that still follow the script (`hsl`, the ramp curves,
//! the drawing loop with its hash and Bayer dither, the hue sampler), and
//! the new palette has its own pinned values and checks.

use super::dither::{self, DitherPalette, Hue};
use super::math::pow;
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
    assert_eq!(RENDERER_VERSION, 3);
    let silk = render(&spec(CoverStyle::Silk, seed_for("Work")));
    let dither = render(&spec(CoverStyle::Dither, seed_for("Work")));
    assert_eq!(
        (fingerprint(&silk), fingerprint(&dither)),
        (SILK_FINGERPRINT, DITHER_FINGERPRINT)
    );
}

const SILK_FINGERPRINT: u64 = 11_948_475_342_942_536_853;
const DITHER_FINGERPRINT: u64 = 4_515_479_159_602_628_896;

/// Silk v1 (from `2ceda9b` until `d35c204`): the fingerprints of each
/// non-warm tint at the card size with its name's seed, at 160×160 (seed
/// 42) and at 97×61 (seed 7), computed by v1's own code.
const SILK_V1: [(Tint, [u64; 3]); 9] = [
    (
        Tint::Rose,
        [
            17_343_438_702_899_605_036,
            8_688_279_930_574_454_118,
            5_582_209_271_756_309_173,
        ],
    ),
    (
        Tint::Lilac,
        [
            4_591_325_621_884_519_961,
            10_165_875_375_272_070_917,
            9_102_577_753_318_108_202,
        ],
    ),
    (
        Tint::Violet,
        [
            17_832_258_635_398_499_761,
            297_568_122_454_622_249,
            9_639_216_751_800_624_739,
        ],
    ),
    (
        Tint::Slate,
        [
            73_131_615_914_397_519,
            1_869_719_783_443_944_600,
            14_220_220_694_016_934_351,
        ],
    ),
    (
        Tint::Sky,
        [
            10_069_000_050_358_179_574,
            15_174_610_113_319_826_386,
            10_058_471_164_796_866_977,
        ],
    ),
    (
        Tint::Mint,
        [
            4_026_286_166_084_619_367,
            3_823_659_239_366_961_325,
            15_543_598_575_342_143_338,
        ],
    ),
    (
        Tint::Sage,
        [
            6_750_561_222_008_302_079,
            1_525_762_899_937_232_357,
            10_924_916_064_233_059_144,
        ],
    ),
    (
        Tint::Stone,
        [
            1_483_214_291_936_465_753,
            4_300_689_277_012_278_785,
            14_478_459_384_422_383_852,
        ],
    ),
    (
        Tint::Graphite,
        [
            7_354_393_974_056_980_544,
            8_542_436_635_383_843_576,
            13_416_939_810_529_342_826,
        ],
    ),
];

/// Silk v3 is v1's renderer with v2's orange-to-coral warm tints (the
/// owner's 2026-12-19 review): every other tint draws exactly as v1 did.
#[test]
fn silk_is_v1_outside_the_warm_tints() {
    for (tint, want) in SILK_V1 {
        let sizes = [
            (CARD_2X.0, CARD_2X.1, seed_for(tint.name())),
            (160, 160, 42),
            (97, 61, 7),
        ];
        for ((width, height, seed), want) in sizes.into_iter().zip(want) {
            let px = render(&CoverSpec {
                style: CoverStyle::Silk,
                source: CoverSource::Tint(tint),
                width,
                height,
                seed,
            });
            assert_eq!(fingerprint(&px), want, "{tint:?} {width}x{height}");
        }
    }
}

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

/// The script's `palette()`: what [`DitherPalette::from_hue`] was before
/// the 2026-12-19 review, and still its anchors.
struct ScriptPalette {
    top: Rgb,
    mid: Rgb,
    bottom: Rgb,
    glow: Rgb,
}

fn script_palette(Hue { h, s: sat }: Hue) -> ScriptPalette {
    let vivid = (0.35 + sat * 1.4).min(1.0);
    ScriptPalette {
        top: dither::hsl(h - 28.0, 0.22 + vivid * 0.12, 0.83),
        mid: dither::hsl(h + 6.0, 0.38 + vivid * 0.26, 0.55),
        bottom: dither::hsl(h + 14.0, 0.5 + vivid * 0.2, 0.19),
        glow: dither::hsl(h - 10.0, 0.5, 0.86),
    }
}

/// The script's ramp: its stops mixed in sRGB.
fn script_ramp(p: &ScriptPalette) -> [Rgb; dither::STEPS] {
    std::array::from_fn(|i| {
        let u = i as f64 / (dither::STEPS - 1) as f64;
        if u < dither::MID {
            dither::mix(p.top, p.mid, pow(u / dither::MID, dither::TOP_CURVE))
        } else {
            dither::mix(
                p.mid,
                p.bottom,
                pow(
                    (u - dither::MID) / (1.0 - dither::MID),
                    dither::BOTTOM_CURVE,
                ),
            )
        }
    })
}

#[test]
fn hsl_and_the_ramp_curves_match_the_script() {
    let p = script_palette(violet_hue());
    // hsl() is plain arithmetic: equal to the last bit.
    assert_eq!(p.top, [197.37918, 204.35761097999998, 225.92082]);
    assert_eq!(p.mid, [115.08485835000005, 69.49515000000001, 211.00485]);
    assert_eq!(p.bottom, [45.509181900000044, 15.4071, 81.49289999999999]);
    assert_eq!(
        p.glow,
        [203.43134999999998, 201.45000000000002, 237.14999999999998]
    );
    // The ramp's curves use pow, here our own: equal to ~1e-12.
    let ramp = script_ramp(&p);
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

/// The palette since the 2026-12-19 review, pinned (OKLab stops; sRGB ramp
/// shades). Changing it on purpose: bump [`RENDERER_VERSION`].
#[test]
fn the_dither_palette_is_pinned() {
    let p = DitherPalette::from_hue(violet_hue());
    let lab = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-12);
    for (got, want) in [
        (p.top, VIOLET_TOP),
        (p.mid, VIOLET_MID),
        (p.bottom, VIOLET_BOTTOM),
    ] {
        assert!(lab(got, want), "{got:?} vs {want:?}");
    }
    assert_eq!(p.glow, script_palette(violet_hue()).glow);
    let ramp = dither::ramp(&p);
    for (i, v) in VIOLET_RAMP {
        assert!(close(ramp[i], v, 1e-9), "ramp[{i}] {:?} vs {v:?}", ramp[i]);
    }
}

const VIOLET_TOP: [f64; 3] = [
    0.8476265551577281,
    0.010194112627459506,
    -0.02920490781741416,
];
const VIOLET_MID: [f64; 3] = [
    0.5245628941383507,
    0.07925605809982104,
    -0.18938891988540554,
];
const VIOLET_BOTTOM: [f64; 3] = [
    0.3115042137577801,
    0.09532123016062401,
    -0.14617459086312895,
];
const VIOLET_RAMP: [(usize, [f64; 3]); 4] = [
    (
        0,
        [203.8259781204939, 202.10899564803123, 224.51125661298803],
    ),
    (
        13,
        [166.13192174688783, 153.69712000541563, 222.23495826119893],
    ),
    (
        24,
        [112.1994498522368, 65.32355134162704, 204.92545230738173],
    ),
    (39, [67.2596541867169, 0.0, 113.91573340425218]),
];

/// OKLCH lightness, chroma and hue (degrees) of an sRGB colour.
fn lch(rgb: Rgb) -> (f64, f64, f64) {
    let [l, a, b] = oklab::from_srgb(rgb);
    (
        l,
        oklab::chroma([l, a, b]),
        b.atan2(a).to_degrees().rem_euclid(360.0),
    )
}

/// The owner's review: the dark end is a deeper, still saturated version of
/// the tint (never near-black, never olive for the warm ones), and the hue
/// turns gently along the ramp.
#[test]
fn dither_ramps_deepen_into_the_tint_and_turn_gently() {
    for t in Tint::ALL {
        let ramp = dither::ramp(&DitherPalette::from_hue(t.hue()));
        let (band, bottom) = (lch(ramp[24]), lch(ramp[dither::STEPS - 1]));
        let top = lch(ramp[0]);
        assert!(bottom.0 > 0.29, "{t:?}: bottom lightness {}", bottom.0);
        assert!(bottom.1 > 0.05, "{t:?}: bottom chroma {}", bottom.1);
        let turn = |a: f64, b: f64| (b - a + 540.0).rem_euclid(360.0) - 180.0;
        let total = turn(top.2, band.2) + turn(band.2, bottom.2);
        assert!(
            (8.0..=32.0).contains(&total.abs()),
            "{t:?}: hue turns {total}° top to bottom"
        );
        match t {
            // Warm: towards red, and the deep end stays amber, rust or
            // cocoa (below yellow's ~90°, far from olive).
            Tint::Sand | Tint::Amber | Tint::Clay | Tint::Stone | Tint::Rose => {
                assert!(total < 0.0, "{t:?} turns {total}°");
                assert!(bottom.2 < 70.0, "{t:?}: deep end hue {}", bottom.2);
            }
            _ => assert!(total > 0.0, "{t:?} turns {total}°"),
        }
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
/// 0.4, drawn from the script's palette: the drawing loop (glow, hash,
/// Bayer) is still the script's. (The whole image was also compared byte
/// for byte for six hue/size pairs up to 1200×800 while porting.)
#[test]
fn dither_pixels_match_the_script() {
    let p = script_palette(violet_hue());
    let px = dither::render_ramp(&script_ramp(&p), p.glow, 356, 264, (0, 0));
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
