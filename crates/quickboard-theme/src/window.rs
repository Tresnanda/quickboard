//! Window sizes, chrome and placement (`src-tauri/tauri.conf.json`,
//! `src-tauri/src/summon.rs`).
//!
//! Coordinates here are top-left origin, y down, in points. No window has a
//! native show or hide animation; everything that animates happens inside
//! the window (see `motion`).

/// A screen rectangle (top-left origin, y down).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The visible card inside a transparent window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardSpec {
    /// Transparent padding between the window edge and the card.
    pub inset: f32,
    pub width: f32,
    /// The card hugs its content up to this height (pinned to the top).
    pub max_height: f32,
    pub radius: f32,
}

/// Where a window opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Placement {
    /// The platform's default; first launch was seen at (320, 75) on 1440 × 900.
    PlatformDefault,
    /// Centred horizontally on the screen under the cursor, top edge a third of
    /// the free height down. Uses the full screen frame, menu bar included.
    CursorScreenUpperThird,
    /// Top-right of the cursor screen's visible frame (menu bar and Dock
    /// excluded), `margin` from both edges. Reset on every show.
    CursorScreenTopRight { margin: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowSpec {
    pub label: &'static str,
    pub width: f32,
    pub height: f32,
    pub min_size: Option<(f32, f32)>,
    pub resizable: bool,
    /// Native title bar and frame.
    pub decorations: bool,
    pub transparent: bool,
    /// Native window shadow (transparent panels draw their own).
    pub shadow: bool,
    /// Floating level, on every Space and over full-screen apps.
    pub floating: bool,
    /// Never activates the app; becomes key only when typing is needed.
    pub non_activating: bool,
    pub card: Option<CardSpec>,
    pub placement: Placement,
}

/// Main board window: overlay title bar with hidden title.
pub const MAIN: WindowSpec = WindowSpec {
    label: "main",
    width: 800.0,
    height: 600.0,
    min_size: Some((640.0, 480.0)),
    resizable: true,
    decorations: true,
    transparent: false,
    shadow: true,
    floating: false,
    non_activating: false,
    card: None,
    placement: Placement::PlatformDefault,
};

/// Traffic lights inset from the main window's top-left, re-applied on resize.
pub const TRAFFIC_LIGHTS_INSET: (f32, f32) = (18.0, 18.0);

/// Summon panel (⌥Space): 700 × 540, card 620 wide, max 460 tall, inset 40.
pub const SUMMON: WindowSpec = WindowSpec {
    label: "summon",
    width: 700.0,
    height: 540.0,
    min_size: None,
    resizable: false,
    decorations: false,
    transparent: true,
    shadow: false,
    floating: true,
    non_activating: true,
    card: Some(CardSpec {
        inset: 40.0,
        width: 620.0,
        max_height: 460.0,
        radius: crate::radius::SUMMON_CARD,
    }),
    placement: Placement::CursorScreenUpperThird,
};

/// Tray (⌥⇧Space): 404 × 600, card 364 wide, inset 20.
pub const TRAY: WindowSpec = WindowSpec {
    label: "tray",
    width: 404.0,
    height: 600.0,
    min_size: None,
    resizable: false,
    decorations: false,
    transparent: true,
    shadow: false,
    floating: true,
    non_activating: true,
    card: Some(CardSpec {
        inset: 20.0,
        width: 364.0,
        max_height: 560.0,
        radius: crate::radius::SHELL,
    }),
    placement: Placement::CursorScreenTopRight { margin: 22.0 },
};

pub const ALL: [WindowSpec; 3] = [MAIN, SUMMON, TRAY];

impl WindowSpec {
    /// The window's top-left corner when shown. `screen` is the full frame of
    /// the screen under the cursor and `visible` its visible frame. `None`
    /// means keep the platform's or the previous position.
    pub fn origin(&self, screen: Rect, visible: Rect) -> Option<(f32, f32)> {
        match self.placement {
            Placement::PlatformDefault => None,
            Placement::CursorScreenUpperThird => Some((
                screen.x + (screen.w - self.width) / 2.0,
                screen.y + (screen.h - self.height) / 3.0,
            )),
            Placement::CursorScreenTopRight { margin } => Some((
                visible.x + visible.w - self.width - margin,
                visible.y + margin,
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summon_matches_catalog_example() {
        // SUM-02: on a 1512 × 982 screen the window sits at x 406, top 147.3.
        let s = Rect {
            x: 0.0,
            y: 0.0,
            w: 1512.0,
            h: 982.0,
        };
        let (x, y) = SUMMON.origin(s, s).unwrap();
        assert_eq!(x, 406.0);
        assert!((y - 147.33).abs() < 0.01);
        let card = SUMMON.card.unwrap();
        assert_eq!(SUMMON.width - 2.0 * card.inset, card.width);
    }

    #[test]
    fn tray_card_fits_window() {
        let card = TRAY.card.unwrap();
        assert_eq!(TRAY.width - 2.0 * card.inset, card.width);
        let vf = Rect {
            x: 0.0,
            y: 25.0,
            w: 1440.0,
            h: 800.0,
        };
        assert_eq!(TRAY.origin(vf, vf), Some((1440.0 - 404.0 - 22.0, 47.0)));
    }
}
