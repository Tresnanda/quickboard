//! Generated covers for Categories, Environments and the avatar: two static
//! styles drawn once on the CPU, replacing the webview's ShaderGradient bake.
//!
//! - [`CoverStyle::Silk`] (the default): a soft pastel mesh with satin folds
//!   and fine grain ([`silk`]).
//! - [`CoverStyle::Dither`]: a port of the owner's `dither-shot` algorithm
//!   ([`dither`]).
//!
//! [`render`] is a pure function of a [`CoverSpec`] (style, colour source,
//! size, seed): the same spec gives the same RGBA bytes on every platform.
//! [`RENDERER_VERSION`] changes whenever the output for a spec does, so
//! cached covers know to redraw. `Core` caches the PNGs encrypted
//! (`cover_cache` table); see `Core::cover_image`.

pub mod dither;
mod math;
pub mod oklab;
pub mod silk;

use serde::{Deserialize, Serialize};

pub use dither::{DitherPalette, Hue};
pub use silk::SilkPalette;

/// An RGB colour, 0..255 per channel (unrounded).
pub type Rgb = [f64; 3];

/// Bump when any spec's pixels change; cached covers are redrawn.
pub const RENDERER_VERSION: u32 = 2;

/// The largest side [`render`] draws; larger requests are clamped.
pub const MAX_SIDE: u32 = 4096;

/// The board's Category card cover at 2× (178 × 132 pt card).
pub const CARD_2X: (u32, u32) = (356, 264);

/// How a generated cover looks.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum CoverStyle {
    #[default]
    Silk,
    Dither,
}

impl CoverStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            CoverStyle::Silk => "silk",
            CoverStyle::Dither => "dither",
        }
    }
}

/// The twelve tints of the Soft Paper wardrobe (`src/lib/tints.ts`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Tint {
    Sand,
    Amber,
    Clay,
    Rose,
    Lilac,
    Violet,
    Slate,
    Sky,
    Mint,
    Sage,
    Stone,
    Graphite,
}

/// One tint's cover data: `[hue start°, hue end°, saturation %]` from
/// `TINT_RANGE` in `src/lib/cover.ts` (Silk's sweep), and the tint's `pin`
/// colour (its most saturated token), whose hue drives Dither. The warm
/// tints' sweeps depart from `cover.ts` since the owner's 2026-12-19
/// review: orange to coral, never into yellow or cream.
struct TintData {
    range: [f64; 3],
    pin: u32,
}

impl Tint {
    pub const ALL: [Tint; 12] = [
        Tint::Sand,
        Tint::Amber,
        Tint::Clay,
        Tint::Rose,
        Tint::Lilac,
        Tint::Violet,
        Tint::Slate,
        Tint::Sky,
        Tint::Mint,
        Tint::Sage,
        Tint::Stone,
        Tint::Graphite,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Tint::Sand => "sand",
            Tint::Amber => "amber",
            Tint::Clay => "clay",
            Tint::Rose => "rose",
            Tint::Lilac => "lilac",
            Tint::Violet => "violet",
            Tint::Slate => "slate",
            Tint::Sky => "sky",
            Tint::Mint => "mint",
            Tint::Sage => "sage",
            Tint::Stone => "stone",
            Tint::Graphite => "graphite",
        }
    }

    /// The tint named `s` (as stored in appearance), if it is one.
    pub fn parse(s: &str) -> Option<Tint> {
        Tint::ALL.into_iter().find(|t| t.name() == s)
    }

    fn data(self) -> TintData {
        let (range, pin) = match self {
            Tint::Sand => ([18.0, 34.0, 50.0], 0xb89b54),
            Tint::Amber => ([14.0, 30.0, 60.0], 0xc6a23f),
            Tint::Clay => ([0.0, 20.0, 54.0], 0xb07e5e),
            Tint::Rose => ([320.0, 358.0, 52.0], 0xb86a78),
            Tint::Lilac => ([262.0, 320.0, 50.0], 0x8674c4),
            Tint::Violet => ([232.0, 314.0, 54.0], 0x7a68c0),
            Tint::Slate => ([208.0, 258.0, 36.0], 0x5b6678),
            Tint::Sky => ([196.0, 248.0, 54.0], 0x5b88a6),
            Tint::Mint => ([146.0, 178.0, 44.0], 0x5a9b6f),
            Tint::Sage => ([86.0, 128.0, 40.0], 0x7e9456),
            Tint::Stone => ([34.0, 50.0, 10.0], 0x8d8c84),
            Tint::Graphite => ([28.0, 46.0, 7.0], 0x6b6b66),
        };
        TintData { range, pin }
    }

    /// The hue Dither uses for this tint: `toHue` of its pin colour. The
    /// neutral tints take the script's own grey (saturation 0, which it
    /// still colours a little): warm for Stone, the script's cool 220° for
    /// Graphite. Their pins' faint warm cast would otherwise turn olive.
    pub fn hue(self) -> Hue {
        match self {
            Tint::Stone => return Hue { h: 30.0, s: 0.0 },
            Tint::Graphite => return Hue { h: 220.0, s: 0.0 },
            _ => {}
        }
        let p = self.data().pin;
        dither::to_hue([
            ((p >> 16) & 0xff) as f64,
            ((p >> 8) & 0xff) as f64,
            (p & 0xff) as f64,
        ])
    }

    /// A Category's default tint when none is chosen: FNV-1a of the trimmed,
    /// lowercased name over the UI's rotation (`categoryTint` in
    /// `src/lib/tints.ts`); `Stone` for an empty name.
    pub fn default_for_category(name: &str) -> Tint {
        const ROTATION: [Tint; 10] = [
            Tint::Violet,
            Tint::Amber,
            Tint::Slate,
            Tint::Mint,
            Tint::Clay,
            Tint::Sky,
            Tint::Rose,
            Tint::Sage,
            Tint::Lilac,
            Tint::Sand,
        ];
        let name = name.trim();
        if name.is_empty() {
            return Tint::Stone;
        }
        let mut h: u32 = 0x811c_9dc5;
        for unit in name.to_lowercase().encode_utf16() {
            h ^= unit as u32;
            h = h.wrapping_mul(0x0100_0193);
        }
        ROTATION[(h % ROTATION.len() as u32) as usize]
    }
}

/// The seed of a named owner's cover: FNV-1a (64-bit) of the trimmed,
/// lowercased name. Same-named Categories (one card on the board) share it.
pub fn seed_for(name: &str) -> u64 {
    // Not `Tint::default_for_category`'s 32-bit hash over UTF-16: this one
    // only needs to be stable.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in name.trim().to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Where a cover's colours come from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CoverSource {
    Tint(Tint),
    /// A hue, e.g. a photo's dominant hue ([`dominant_hue`]).
    Hue(Hue),
}

impl CoverSource {
    /// `[hue start, hue end, saturation %]` of the Silk sweep.
    fn range(self) -> [f64; 3] {
        match self {
            CoverSource::Tint(t) => t.data().range,
            CoverSource::Hue(Hue { h, s }) => [h - 24.0, h + 24.0, (s * 80.0).clamp(10.0, 56.0)],
        }
    }

    fn hue(self) -> Hue {
        match self {
            CoverSource::Tint(t) => t.hue(),
            CoverSource::Hue(h) => h,
        }
    }
}

/// HSL with hue in degrees and saturation/lightness in percent.
fn hsl_pct(h: f64, s: f64, l: f64) -> Rgb {
    dither::hsl(h, s / 100.0, l / 100.0)
}

impl SilkPalette {
    /// The Silk colours for a source: four hues across the tint's widened
    /// range (the sweep of `coverGradient` in `src/lib/cover.ts`), lifted to
    /// luminous pastels, plus a near-white highlight of the same family.
    /// `seed` turns the sweep a little, so Categories of one tint differ.
    pub fn new(src: CoverSource, seed: u64) -> Self {
        let [start, end, sat] = src.range();
        let mut r = math::Rng::new(seed ^ 0x0070_616c_6574_7465); // "palette"
        let rot = r.range(-12.0, 12.0);
        let cx = start + (end - start) / 2.0;
        let half = (end - start) / 2.0 * 1.4;
        let (mut a, mut b) = (cx - half + rot, cx + half + rot);
        if r.unit() < 0.5 {
            std::mem::swap(&mut a, &mut b);
        }
        let at = |t: f64| a + (b - a) * t;
        let s = (sat * 1.6).min(92.0);
        SilkPalette {
            fields: [
                hsl_pct(at(0.05), s, 73.0),
                hsl_pct(at(0.45), s * 0.95, 78.0),
                hsl_pct(at(0.95), s, 80.0),
                hsl_pct(at(0.7), s * 0.8, 89.0),
            ],
            highlight: hsl_pct(at(0.55), s * 0.35, 98.5),
        }
    }
}

/// Everything a generated cover depends on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoverSpec {
    pub style: CoverStyle,
    pub source: CoverSource,
    pub width: u32,
    pub height: u32,
    /// Varies the cover slightly (e.g. per Category); stable for the same seed.
    pub seed: u64,
}

impl CoverSpec {
    /// The drawn size: each side clamped to 8..=[`MAX_SIDE`].
    pub fn size(&self) -> (u32, u32) {
        (
            self.width.clamp(8, MAX_SIDE),
            self.height.clamp(8, MAX_SIDE),
        )
    }
}

/// Draw a cover as RGBA8, `width * height * 4` bytes (sides clamped, see
/// [`CoverSpec::size`]).
pub fn render(spec: &CoverSpec) -> Vec<u8> {
    let (w, h) = spec.size();
    match spec.style {
        CoverStyle::Silk => {
            silk::render(&SilkPalette::new(spec.source, spec.seed), w, h, spec.seed)
        }
        CoverStyle::Dither => {
            // The seed shifts the noise field by whole Bayer tiles; seed 0 is
            // the script's own output.
            let off = |v: u64| ((v & 0x3ff) as i32) * 4;
            dither::render(
                &DitherPalette::from_hue(spec.source.hue()),
                w,
                h,
                (off(spec.seed), off(spec.seed >> 10)),
            )
        }
    }
}

/// [`render`] encoded as a PNG.
pub fn render_png(spec: &CoverSpec) -> Result<Vec<u8>, String> {
    let (w, h) = spec.size();
    encode_png(w, h, &render(spec))
}

/// Encode RGBA8 pixels as a PNG (deterministic for a given input).
pub fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    if rgba.len() != (w as usize) * (h as usize) * 4 {
        return Err(format!(
            "{w}×{h} needs {} bytes",
            w as usize * h as usize * 4
        ));
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// The dominant hue of an RGBA8 image (the `dither-shot` sampler): box-scale
/// to 32×32 as the browser's `drawImage` does, then weight saturated pixels
/// up ([`dither::dominant_rgb`]) and take the hue.
pub fn dominant_hue(rgba: &[u8], w: u32, h: u32) -> Hue {
    const N: usize = 32;
    if w == 0 || h == 0 || rgba.len() < (w as usize) * (h as usize) * 4 {
        return dither::to_hue(dither::dominant_rgb(&[]));
    }
    let mut acc = vec![[0u64; 5]; N * N];
    for y in 0..h as usize {
        let ty = y * N / h as usize;
        for x in 0..w as usize {
            let tx = x * N / w as usize;
            let p = &rgba[(y * w as usize + x) * 4..][..4];
            let a = &mut acc[ty * N + tx];
            for c in 0..4 {
                a[c] += p[c] as u64;
            }
            a[4] += 1;
        }
    }
    let small: Vec<u8> = acc
        .iter()
        .flat_map(|a| {
            let n = a[4].max(1);
            if a[4] == 0 {
                [0, 0, 0, 0]
            } else {
                [0, 1, 2, 3].map(|c| ((a[c] + n / 2) / n) as u8)
            }
        })
        .collect();
    dither::to_hue(dither::dominant_rgb(&small))
}

#[cfg(test)]
mod tests;
