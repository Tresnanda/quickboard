//! Where the panels open, from `quickboard_theme::window`.

use quickboard_theme::window::Placement;
use quickboard_theme::window::{Rect, SUMMON, TRAY};
use rune::{Align, Display, DisplayTarget, NativeDisplayId, OverlayPlacement, ScreenEdge};

/// The screen a display covers, in points (top-left origin).
fn rect(d: &Display) -> Rect {
    let scale = if d.scale > 0.0 { d.scale } else { 1.0 };
    Rect {
        x: (f64::from(d.position.0) / scale) as f32,
        y: (f64::from(d.position.1) / scale) as f32,
        w: (f64::from(d.size.0) / scale) as f32,
        h: (f64::from(d.size.1) / scale) as f32,
    }
}

/// Summon on the display under the pointer (`pointer`, when the platform can tell), else the
/// primary: centred across, its top `(screen height − 540) / 3` below the screen's top, the
/// full frame with the menu bar included (SUM-02).
pub fn summon(
    displays: &[Display],
    pointer: Option<NativeDisplayId>,
) -> (DisplayTarget, OverlayPlacement) {
    let under = pointer.and_then(|p| displays.iter().find(|d| d.native_id() == Some(p)));
    let shown_on = under
        .or_else(|| displays.iter().find(|d| d.primary))
        .or(displays.first());
    let margin = shown_on
        .map(|d| {
            let screen = rect(d);
            SUMMON
                .origin(screen, screen)
                .map_or(0.0, |(_, top)| top - screen.y)
        })
        .unwrap_or(0.0)
        .max(0.0);
    let target = match (pointer, under) {
        (Some(p), Some(_)) => DisplayTarget::Native(p),
        _ => DisplayTarget::UnderPointer,
    };
    (
        target,
        OverlayPlacement::Edge {
            edge: ScreenEdge::Top,
            margin,
            align: Align::Center,
            inset: 0.0,
        },
    )
}

/// The Tray at the top-right of the pointer's screen, re-placed on every show (TRY-02).
pub fn tray() -> (DisplayTarget, OverlayPlacement) {
    let margin = match TRAY.placement {
        Placement::CursorScreenTopRight { margin } => margin,
        _ => 0.0,
    };
    (
        DisplayTarget::UnderPointer,
        OverlayPlacement::Edge {
            edge: ScreenEdge::Top,
            margin,
            align: Align::End,
            inset: margin,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display(id: u32, h: u32, scale: f64, primary: bool) -> Display {
        Display {
            id: None,
            name: Some(format!("d{id}")),
            position: (0, 0),
            size: ((1512.0 * scale) as u32, (f64::from(h) * scale) as u32),
            scale,
            primary,
        }
    }

    fn margin(p: (DisplayTarget, OverlayPlacement)) -> f32 {
        match p.1 {
            OverlayPlacement::Edge { margin, .. } => margin,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn summon_sits_a_third_of_the_free_height_down() {
        // SUM-02's example: a 1512 × 982 screen puts the window's top 147.3 down.
        let m = margin(summon(&[display(1, 982, 2.0, true)], None));
        assert!((m - 147.33).abs() < 0.01, "{m}");
        // 1440 × 900 (the reference Mac): 120.
        let m = margin(summon(&[display(1, 900, 2.0, true)], None));
        assert!((m - 120.0).abs() < 0.01, "{m}");
        // Shorter than the window: the top of the screen.
        assert_eq!(margin(summon(&[display(1, 400, 1.0, true)], None)), 0.0);
        // No displays known (headless before the first frame): the top.
        assert_eq!(margin(summon(&[], None)), 0.0);
    }

    #[test]
    fn without_a_pointer_display_the_primary_sets_the_height() {
        let ds = [display(1, 1200, 1.0, false), display(2, 900, 2.0, true)];
        assert!((margin(summon(&ds, None)) - 120.0).abs() < 0.01);
    }
}
