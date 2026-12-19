//! `quickboard_theme` values as Rune types. Views take every colour, type style, shadow and
//! icon from the theme through here, never from literals.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use quickboard_theme::color::Rgba;
use quickboard_theme::shadow::Shadow;
use quickboard_theme::typography::TextStyle;
use quickboard_theme::Icon;
use rune::{Color, El};

/// A theme colour (sRGB, straight alpha).
pub fn color(c: Rgba) -> Color {
    Color::srgb(c.rgb()).alpha(c.a)
}

/// Tabular figures, for counts and times (`.tabular` in v0.2.5). Rune reads CSS
/// `font-feature-settings` syntax: a bare `tnum` is ignored, so the tag must be quoted.
pub const TNUM: &str = "'tnum' 1";

/// A theme text style: size, weight, line height and tracking (em → points). The family is
/// the app's sans, Plus Jakarta Sans (`AppSpec::families`).
pub fn font(t: TextStyle) -> rune::TextStyle {
    rune::TextStyle::new(t.size, f32::from(t.weight.value()))
        .lh(t.line_height)
        .tracking(t.tracking_pt())
}

/// Every layer of a theme shadow, as CSS paints them (the first on top).
pub fn shadow(mut el: El, s: Shadow) -> El {
    for l in s {
        el = el.box_shadow(rune::Shadow {
            x: l.x,
            y: l.y,
            blur: l.blur,
            spread: l.spread,
            color: color(l.color),
            inset: l.inset,
        });
    }
    el
}

/// The Hugeicons stroke width every theme SVG is drawn at, in 24-unit viewBox units.
const HUGEICONS_STROKE: f32 = 1.5;

fn rune_icon(i: Icon) -> &'static rune::Icon {
    static ICONS: OnceLock<Mutex<HashMap<Icon, &'static rune::Icon>>> = OnceLock::new();
    let mut map = ICONS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    // One leaked `rune::Icon` per glyph (a few dozen at most): Rune draws static icons by
    // reference.
    map.entry(i)
        .or_insert_with(|| Box::leak(Box::new(rune::Icon::svg(i.hugeicon(), i.svg()))))
}

/// A theme icon at `size` points in `c`. `lucide_stroke` is the stroke width the v0.2.5
/// component gave its lucide glyph (lucide's default is 2): the Hugeicons stroke is scaled so
/// the drawn weight matches (parity compares size, weight and alignment, not glyph shape).
pub fn icon(i: Icon, size: f32, lucide_stroke: f32, c: Rgba) -> El {
    rune::icon(rune_icon(i), size)
        .icon_stroke_scale(lucide_stroke / HUGEICONS_STROKE)
        .color(color(c))
}
