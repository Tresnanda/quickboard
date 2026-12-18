//! Colour tokens: sRGB, straight (not premultiplied) alpha.
//!
//! The named tokens are the `:root` variables of `src/index.css`; the
//! `literal` module holds the hex values components hard-code most often,
//! named by what they are used for. Tints live in [`crate::tint`].

/// An sRGB colour with straight alpha in `0.0..=1.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl Rgba {
    /// An opaque colour from `0xRRGGBB`.
    pub const fn hex(rgb: u32) -> Rgba {
        Rgba {
            r: (rgb >> 16) as u8,
            g: (rgb >> 8) as u8,
            b: rgb as u8,
            a: 1.0,
        }
    }

    /// CSS `rgba(r, g, b, a)`.
    pub const fn new(r: u8, g: u8, b: u8, a: f32) -> Rgba {
        Rgba { r, g, b, a }
    }

    /// Black at `a`, the app's `black/[a]` overlays and shadow colours.
    pub const fn black(a: f32) -> Rgba {
        Rgba::new(0, 0, 0, a)
    }

    /// White at `a`.
    pub const fn white(a: f32) -> Rgba {
        Rgba::new(255, 255, 255, a)
    }

    /// The same colour at a different alpha (Tailwind's `color/NN`).
    pub const fn with_alpha(self, a: f32) -> Rgba {
        Rgba { a, ..self }
    }

    /// `0xRRGGBB`, ignoring alpha.
    pub const fn rgb(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | self.b as u32
    }

    /// Channels as `[r, g, b, a]` in `0.0..=1.0`, sRGB-encoded, straight alpha.
    pub fn to_f32(self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a,
        ]
    }

    /// `#rrggbb`, or `#rrggbbaa` when not opaque.
    pub fn to_hex(self) -> String {
        if self.a >= 1.0 {
            format!("#{:06x}", self.rgb())
        } else {
            let a = (self.a.clamp(0.0, 1.0) * 255.0).round() as u8;
            format!("#{:06x}{a:02x}", self.rgb())
        }
    }
}

/// Surfaces (`src/index.css :root`).
pub const CANVAS: Rgba = Rgba::hex(0xe8e8ea);
/// Main board card.
pub const BOARD: Rgba = Rgba::hex(0xffffff);
/// Sidebar card.
pub const SIDEBAR: Rgba = Rgba::hex(0xf4f4f6);
/// Pills, popovers, cards on the board.
pub const ELEV: Rgba = Rgba::hex(0xffffff);

/// Primary ink and ink buttons.
pub const INK: Rgba = Rgba::hex(0x0b0b0c);
pub const INK_SOFT: Rgba = Rgba::hex(0x18181b);
/// Body text.
pub const TEXT: Rgba = Rgba::hex(0x3f3f46);
pub const MUTED: Rgba = Rgba::hex(0x71717a);
pub const FAINT: Rgba = Rgba::hex(0x9b9ba1);
/// Placeholders.
pub const FAINTER: Rgba = Rgba::hex(0xa1a1aa);

/// Default border (`* { border-color }`).
pub const BORDER: Rgba = Rgba::hex(0xe5e5e9);
pub const HAIR: Rgba = Rgba::hex(0xececf1);
pub const HAIR_SOFT: Rgba = Rgba::hex(0xeeeef2);

/// `::selection` background.
pub const SELECTION: Rgba = Rgba::new(122, 104, 192, 0.22);
/// `.qb-scroll` thumb (10 pt track, 3 pt transparent border).
pub const SCROLLBAR_THUMB: Rgba = Rgba::hex(0xd6d5cf);
pub const SCROLLBAR_THUMB_HOVER: Rgba = Rgba::hex(0xc4c3bb);

/// `.qb-input` background.
pub const INPUT_BG: Rgba = Rgba::hex(0xfafafc);
/// `.qb-input:focus` border; the focus ring is [`crate::shadow::INPUT_FOCUS_RING`].
pub const INPUT_FOCUS_BORDER: Rgba = Rgba::hex(0xcfcec6);

/// Hex values components hard-code, named by use (counts are from `src/`).
pub mod literal {
    use super::Rgba;

    /// Success ink: "Copied", "You're on the latest version", toasts (×22).
    pub const SUCCESS_INK: Rgba = Rgba::hex(0x3f7a57);
    /// Ink of the Tray and Summon surfaces (×23).
    pub const PANEL_INK: Rgba = Rgba::hex(0x1f2024);
    /// Danger text and destructive buttons (×15).
    pub const DANGER: Rgba = Rgba::hex(0xb4424f);
    /// Secondary icon/button ink, e.g. close buttons (×11).
    pub const ICON_INK: Rgba = Rgba::hex(0x52525b);
    /// Idle sidebar/nav icons (×7).
    pub const NAV_ICON: Rgba = Rgba::hex(0x84848c);
    /// Idle nav row text (×7).
    pub const NAV_TEXT: Rgba = Rgba::hex(0x54545c);
    /// Paste-flash and success green (×7).
    pub const SUCCESS_GREEN: Rgba = Rgba::hex(0x5fae84);
    /// The "done" green of submit buttons (NewItemSheet, CommitSheet).
    pub const DONE_GREEN: Rgba = Rgba::hex(0x3f9c6d);
    /// Quiet fills (×6).
    pub const QUIET_FILL: Rgba = Rgba::hex(0xf5f5f8);
    /// Onboarding secondary ink (×6).
    pub const ONBOARDING_INK: Rgba = Rgba::hex(0x6b6577);
    /// Pinned star and spark gold.
    pub const STAR_GOLD: Rgba = Rgba::hex(0xcaa53f);
    /// Tray card.
    pub const TRAY_CARD: Rgba = Rgba::hex(0xfbfbfa);
    /// Summon card.
    pub const SUMMON_CARD: Rgba = Rgba::hex(0xf7f7f6);
    /// Sidebar count badge.
    pub const SIDEBAR_BADGE: Rgba = Rgba::hex(0xe9e9ee);
    /// Tray row selected.
    pub const TRAY_ROW_SELECTED: Rgba = Rgba::hex(0xedeff5);
    /// List row / option hover (ItemRow, Select, Combobox).
    pub const ROW_HOVER: Rgba = Rgba::hex(0xf6f6f9);
    /// Selected / keyboard-active option (Select, Combobox).
    pub const OPTION_ACTIVE: Rgba = Rgba::hex(0xf1f1f5);
    /// Onboarding ring and keycap accent.
    pub const ONBOARDING_RING: Rgba = Rgba::hex(0xb9a6e8);
    /// Update banner: fill, border, text (icon uses [`SUCCESS_INK`]).
    pub const UPDATE_BG: Rgba = Rgba::hex(0xeef7f1);
    pub const UPDATE_BORDER: Rgba = Rgba::hex(0xbcd8c6);
    pub const UPDATE_TEXT: Rgba = Rgba::hex(0x2f5c43);
}

/// Translucent overlays, written as Tailwind `black/[NN]` and `white/NN`.
pub mod overlay {
    use super::Rgba;

    /// Row and button hover (`black/[0.04]`).
    pub const HOVER: Rgba = Rgba::black(0.04);
    /// Inactive chip fill, faint rings (`black/[0.05]`).
    pub const CHIP: Rgba = Rgba::black(0.05);
    /// Button hover on chrome (`black/[0.06]`).
    pub const HOVER_STRONG: Rgba = Rgba::black(0.06);
    /// Kbd and hairline borders (`black/[0.07]`).
    pub const HAIRLINE: Rgba = Rgba::black(0.07);
    /// Detail modal scrim.
    pub const SCRIM_DETAIL: Rgba = Rgba::black(0.35);
    /// New item, environment, folder, profile and confirm scrims.
    pub const SCRIM: Rgba = Rgba::black(0.40);
    /// Image cropper scrim.
    pub const SCRIM_CROPPER: Rgba = Rgba::black(0.50);
    /// Full-photo preview scrim.
    pub const SCRIM_PREVIEW: Rgba = Rgba::black(0.60);
}
