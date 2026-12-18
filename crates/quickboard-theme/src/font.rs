//! The bundled typeface: Plus Jakarta Sans, SIL Open Font License 1.1.
//!
//! Source: the upstream release 2.7.1 (font version 2.071) from
//! <https://github.com/tokotype/PlusJakartaSans/releases/download/2.7.1/PlusJakartaSans-2.7.1.zip>
//! (zip SHA-256 `4bfc5cdf97d750423bb3d1d40ed8e529bc92288924d9c65e18ff486acefac66c`),
//! static TTFs from its `ttf/` folder. The licence is `fonts/OFL.txt` and
//! `THIRD_PARTY_NOTICES.md`. The weights are the five the old app loads
//! from `@fontsource/plus-jakarta-sans` (400–800, no italics).
//!
//! Hand [`FONTS`] and [`FAMILY`] to Rune's `AppSpec { fonts, families: (FAMILY, …) }`.

use crate::typography::Weight;

/// The family name inside the font files.
pub const FAMILY: &str = "Plus Jakarta Sans";
/// The upstream release the files come from.
pub const VERSION: &str = "2.7.1 (font version 2.071)";
pub const SOURCE_URL: &str =
    "https://github.com/tokotype/PlusJakartaSans/releases/download/2.7.1/PlusJakartaSans-2.7.1.zip";

/// One bundled face.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub weight: Weight,
    pub file: &'static str,
    pub bytes: &'static [u8],
}

pub const REGULAR: &[u8] = include_bytes!("../fonts/PlusJakartaSans-Regular.ttf");
pub const MEDIUM: &[u8] = include_bytes!("../fonts/PlusJakartaSans-Medium.ttf");
pub const SEMIBOLD: &[u8] = include_bytes!("../fonts/PlusJakartaSans-SemiBold.ttf");
pub const BOLD: &[u8] = include_bytes!("../fonts/PlusJakartaSans-Bold.ttf");
pub const EXTRABOLD: &[u8] = include_bytes!("../fonts/PlusJakartaSans-ExtraBold.ttf");

pub const FACES: [Face; 5] = [
    Face {
        weight: Weight::Regular,
        file: "PlusJakartaSans-Regular.ttf",
        bytes: REGULAR,
    },
    Face {
        weight: Weight::Medium,
        file: "PlusJakartaSans-Medium.ttf",
        bytes: MEDIUM,
    },
    Face {
        weight: Weight::Semibold,
        file: "PlusJakartaSans-SemiBold.ttf",
        bytes: SEMIBOLD,
    },
    Face {
        weight: Weight::Bold,
        file: "PlusJakartaSans-Bold.ttf",
        bytes: BOLD,
    },
    Face {
        weight: Weight::Extrabold,
        file: "PlusJakartaSans-ExtraBold.ttf",
        bytes: EXTRABOLD,
    },
];

/// The font files in the shape Rune's `AppSpec::fonts` takes.
pub const FONTS: &[&[u8]] = &[REGULAR, MEDIUM, SEMIBOLD, BOLD, EXTRABOLD];

/// The OFL 1.1 text shipped with the files.
pub const LICENSE: &str = include_str!("../fonts/OFL.txt");

#[cfg(test)]
mod tests {
    use super::*;

    fn u16_at(b: &[u8], at: usize) -> u16 {
        u16::from_be_bytes([b[at], b[at + 1]])
    }

    /// Finds a table's offset in an sfnt file.
    fn table(b: &[u8], tag: &[u8; 4]) -> usize {
        let n = u16_at(b, 4) as usize;
        (0..n)
            .map(|i| 12 + 16 * i)
            .find(|&r| &b[r..r + 4] == tag)
            .map(|r| u32::from_be_bytes([b[r + 8], b[r + 9], b[r + 10], b[r + 11]]) as usize)
            .expect("table present")
    }

    #[test]
    fn faces_are_truetype_with_matching_weights() {
        for face in FACES {
            assert_eq!(
                &face.bytes[..4],
                &[0, 1, 0, 0],
                "{} is a TrueType sfnt",
                face.file
            );
            let os2 = table(face.bytes, b"OS/2");
            assert_eq!(
                u16_at(face.bytes, os2 + 4),
                face.weight.value(),
                "{} usWeightClass",
                face.file
            );
        }
        assert_eq!(FONTS.len(), FACES.len());
        assert!(LICENSE.contains("SIL OPEN FONT LICENSE Version 1.1"));
    }
}
