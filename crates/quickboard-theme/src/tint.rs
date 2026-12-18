//! The 12 tints, the Soft Paper "wardrobe" (`src/lib/tints.ts`).
//!
//! Each tint is a coherent token set: card surface, icon tile, tile glyph,
//! pin, sidebar badge, and the hue range its gradient covers draw from
//! (`src/lib/cover.ts`). Items and Categories wear a tint; an undressed
//! Category gets [`category_tint`].
//!
//! The `.tint-*` CSS classes in `src/index.css` mirror the TS values and are
//! consumed through `var(--t-tile)` / `var(--t-tile-ink)` in a few components.
//! They drift from `tints.ts` in two places ([`TintName::css_vars`]):
//! `stone`'s tile ink (`#6b6b73` vs `#6b6a63`, visible in DetailModal and
//! NewItemSheet tiles) and `graphite`'s pin (`#6b6b73` vs `#6b6b66`, no
//! consumer reads `--t-pin`). [`Tint`] carries the TS values.

use crate::color::Rgba;

/// A tint's name, in the order of `TINT_NAMES` (the picker order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TintName {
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

/// The hue sweep a tint's gradient covers walk (`TINT_RANGE` in `cover.ts`):
/// `[start°, end°]` at `saturation` percent. Silk and Dither covers (core)
/// build their palettes from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoverHue {
    pub start: f32,
    pub end: f32,
    pub saturation: f32,
}

/// One tint's full token set, as `tints.ts` defines it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    pub name: TintName,
    /// Stable key stored in data (`"sand"`, …).
    pub key: &'static str,
    /// Label shown in pickers.
    pub label: &'static str,
    /// Card surface; also swatches and the profile/folder editor header wash.
    pub card: Rgba,
    /// Icon-tile background; also the new-row mint highlight (BRD-55).
    pub tile: Rgba,
    /// Icon-tile glyph.
    pub tile_ink: Rgba,
    /// Pin nub (defined, unused by v0.2.5 components).
    pub pin: Rgba,
    /// Sidebar count badge fill (defined, unused by v0.2.5 components).
    pub badge_bg: Rgba,
    /// Sidebar count badge text (defined, unused by v0.2.5 components).
    pub badge_ink: Rgba,
    pub cover_hue: CoverHue,
}

/// The values of a `.tint-*` CSS class (`--t-card`, `--t-tile`, `--t-tile-ink`, `--t-pin`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TintCssVars {
    pub card: Rgba,
    pub tile: Rgba,
    pub tile_ink: Rgba,
    pub pin: Rgba,
}

const fn tint(
    name: TintName,
    key: &'static str,
    label: &'static str,
    hex: [u32; 6],
    hue: (f32, f32, f32),
) -> Tint {
    Tint {
        name,
        key,
        label,
        card: Rgba::hex(hex[0]),
        tile: Rgba::hex(hex[1]),
        tile_ink: Rgba::hex(hex[2]),
        pin: Rgba::hex(hex[3]),
        badge_bg: Rgba::hex(hex[4]),
        badge_ink: Rgba::hex(hex[5]),
        cover_hue: CoverHue {
            start: hue.0,
            end: hue.1,
            saturation: hue.2,
        },
    }
}

/// All 12 tints in picker order: card, tile, tile ink, pin, badge bg, badge ink.
pub const TINTS: [Tint; 12] = [
    tint(
        TintName::Sand,
        "sand",
        "Sand",
        [0xf3eee2, 0xe8ddc4, 0x8a7340, 0xb89b54, 0xece2c8, 0x85702f],
        (36.0, 54.0, 46.0),
    ),
    tint(
        TintName::Amber,
        "amber",
        "Amber",
        [0xf7efda, 0xece0bd, 0x8f7320, 0xc6a23f, 0xf1e6c6, 0x8a6f1f],
        (28.0, 52.0, 56.0),
    ),
    tint(
        TintName::Clay,
        "clay",
        "Clay",
        [0xf4e8df, 0xead7cb, 0x95684c, 0xb07e5e, 0xeddccf, 0x8a6047],
        (10.0, 40.0, 52.0),
    ),
    tint(
        TintName::Rose,
        "rose",
        "Rose",
        [0xf6eaee, 0xefdce0, 0xa35e6c, 0xb86a78, 0xf0dce1, 0xa25c6a],
        (320.0, 358.0, 52.0),
    ),
    tint(
        TintName::Lilac,
        "lilac",
        "Lilac",
        [0xefeaf6, 0xe4ddf2, 0x6b5ca8, 0x8674c4, 0xe8e0f5, 0x6a5aa6],
        (262.0, 320.0, 50.0),
    ),
    tint(
        TintName::Violet,
        "violet",
        "Violet",
        [0xece7f6, 0xddd4ef, 0x5f4fa0, 0x7a68c0, 0xe7e1f3, 0x6a59ad],
        (232.0, 314.0, 54.0),
    ),
    tint(
        TintName::Slate,
        "slate",
        "Slate",
        [0xe8edf3, 0xd8dfe8, 0x4f5b6b, 0x5b6678, 0xdee4ed, 0x4f5b6b],
        (208.0, 258.0, 36.0),
    ),
    tint(
        TintName::Sky,
        "sky",
        "Sky",
        [0xe4eef5, 0xd3e3ee, 0x3c6783, 0x5b88a6, 0xd8e6f0, 0x3c6783],
        (196.0, 248.0, 54.0),
    ),
    tint(
        TintName::Mint,
        "mint",
        "Mint",
        [0xe6f2ea, 0xd2e7d9, 0x437a58, 0x5a9b6f, 0xd8ecde, 0x3f7a57],
        (146.0, 178.0, 44.0),
    ),
    tint(
        TintName::Sage,
        "sage",
        "Sage",
        [0xecf0e6, 0xdde6cf, 0x5f7344, 0x7e9456, 0xe2ead3, 0x5d7142],
        (86.0, 128.0, 40.0),
    ),
    tint(
        TintName::Stone,
        "stone",
        "Stone",
        [0xedecea, 0xdededa, 0x6b6a63, 0x8d8c84, 0xe6e5e1, 0x6b6a63],
        (34.0, 50.0, 10.0),
    ),
    tint(
        TintName::Graphite,
        "graphite",
        "Graphite",
        [0xe4e4e2, 0xd3d3cf, 0x4a4a47, 0x6b6b66, 0xdcdcd8, 0x4a4a47],
        (28.0, 46.0, 7.0),
    ),
];

/// The rotation an undressed, named Category picks from (`DEFAULT_ROTATION`).
/// It leaves out stone and graphite, which read as "uncategorised".
pub const DEFAULT_ROTATION: [TintName; 10] = [
    TintName::Violet,
    TintName::Amber,
    TintName::Slate,
    TintName::Mint,
    TintName::Clay,
    TintName::Sky,
    TintName::Rose,
    TintName::Sage,
    TintName::Lilac,
    TintName::Sand,
];

impl TintName {
    pub const ALL: [TintName; 12] = [
        TintName::Sand,
        TintName::Amber,
        TintName::Clay,
        TintName::Rose,
        TintName::Lilac,
        TintName::Violet,
        TintName::Slate,
        TintName::Sky,
        TintName::Mint,
        TintName::Sage,
        TintName::Stone,
        TintName::Graphite,
    ];

    pub const fn tint(self) -> &'static Tint {
        &TINTS[self as usize]
    }

    pub const fn key(self) -> &'static str {
        self.tint().key
    }

    pub fn from_key(key: &str) -> Option<TintName> {
        TintName::ALL.into_iter().find(|t| t.key() == key)
    }

    /// The `.tint-*` CSS class values, which differ from [`Tint`] for
    /// `stone` (tile ink) and `graphite` (pin). Use for exact parity of
    /// surfaces that read `var(--t-tile-ink)`: the DetailModal and
    /// NewItemSheet icon tiles.
    pub const fn css_vars(self) -> TintCssVars {
        let t = self.tint();
        let tile_ink = match self {
            TintName::Stone => Rgba::hex(0x6b6b73),
            _ => t.tile_ink,
        };
        let pin = match self {
            TintName::Graphite => Rgba::hex(0x6b6b73),
            _ => t.pin,
        };
        TintCssVars {
            card: t.card,
            tile: t.tile,
            tile_ink,
            pin,
        }
    }
}

/// FNV-1a over UTF-16 code units, as `tints.ts`'s `hash` (and `cover.ts`'s).
pub fn fnv1a_utf16(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for unit in s.encode_utf16() {
        h ^= u32::from(unit);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// The default tint of a Category with no explicit tint (`categoryTint`):
/// `stone` for an empty name, otherwise FNV-1a of the trimmed, lowercased
/// name into [`DEFAULT_ROTATION`].
///
/// Rust's `trim` and `to_lowercase` match JS `trim()` and `toLowerCase()`
/// except that JS also trims U+FEFF; such names don't occur in practice.
pub fn category_tint(category: &str) -> TintName {
    let name = category.trim();
    if name.is_empty() {
        return TintName::Stone;
    }
    let h = fnv1a_utf16(&name.to_lowercase());
    DEFAULT_ROTATION[(h % DEFAULT_ROTATION.len() as u32) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_order_matches_enum() {
        for (i, t) in TINTS.iter().enumerate() {
            assert_eq!(t.name as usize, i);
            assert_eq!(TintName::from_key(t.key), Some(t.name));
        }
    }

    #[test]
    fn category_tint_matches_tints_ts() {
        // Expected values computed with the TS implementation under node.
        for (name, want) in [
            ("Work", TintName::Clay),
            ("Personal", TintName::Amber),
            ("Finance", TintName::Sage),
            ("Uncategorized", TintName::Mint),
            ("Travel", TintName::Sand),
            ("  Travel ", TintName::Sand),
            ("Ärzte", TintName::Rose),
            ("日本", TintName::Rose),
            ("😀 emoji", TintName::Lilac),
            ("", TintName::Stone),
        ] {
            assert_eq!(category_tint(name), want, "{name:?}");
        }
    }

    #[test]
    fn css_drift_is_only_stone_ink_and_graphite_pin() {
        for name in TintName::ALL {
            let (t, css) = (name.tint(), name.css_vars());
            assert_eq!(css.card, t.card);
            assert_eq!(css.tile, t.tile);
            assert_eq!(css.tile_ink == t.tile_ink, name != TintName::Stone);
            assert_eq!(css.pin == t.pin, name != TintName::Graphite);
        }
    }
}
