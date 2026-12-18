//! The favourite star (`FavoriteButton.tsx`): a gold filled star when pinned, else the outline
//! star in `idle`. The theme's icon set only has the outline, so the filled one is Lucide's star
//! path drawn solid.
//!
//! ```ignore
//! row.child(star(item.pinned, 14.0, c::FAINTER))
//! ```

use quickboard_theme::{Icon, Rgba};
use rune::El;

use crate::style::{color, icon};

/// `#caa53f`, the pinned star.
pub const GOLD: Rgba = Rgba::hex(0xcaa53f);

const FILLED: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="black" d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z"/></svg>"#;

/// The star at `size` points: gold and filled when `pinned`, else a 2-stroke outline in `idle`.
pub fn star(pinned: bool, size: f32, idle: Rgba) -> El {
    if !pinned {
        return icon(Icon::Star, size, 2.0, idle);
    }
    static SOLID: std::sync::OnceLock<&'static rune::Icon> = std::sync::OnceLock::new();
    let solid = SOLID
        .get_or_init(|| Box::leak(Box::new(rune::Icon::svg("quickboard-star-filled", FILLED))));
    rune::icon(solid, size).icon_one_color().color(color(GOLD))
}
