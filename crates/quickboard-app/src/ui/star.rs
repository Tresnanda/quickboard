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

/// The star with its motion (`FavoriteButton.tsx`):
/// - BRD-50: a pinned star pops whenever it mounts (pinning, and every list that shows it, as
///   framer ran the keyframes on mount): scale [1, 1.4, 1] and rotate [0, −14°, 0] over 0.45 s
///   on `cubic-bezier(0.34, 1.56, 0.64, 1)` per half.
/// - BRD-51: pinning also bursts 7 gold sparks from its centre (burst `sparks`, keyed so each
///   pin plays a new one).
///
/// No pop and no sparks under reduced motion.
pub fn popping_star(fx: super::Fx, pinned: bool, size: f32, idle: Rgba, sparks: Option<u64>) -> El {
    use rune::{el, Sequence};
    let mut glyph = el()
        .key(if pinned { "star-on" } else { "star-off" })
        .size(size, size)
        .child(star(pinned, size, idle))
        .transition(rune::Transition::none());
    if pinned && !fx.reduced {
        glyph = glyph.sequence(Sequence::new(pop_beats()));
    }
    let mut wrap = el().size(size, size).child(glyph);
    if let (Some(n), false) = (sparks, fx.reduced) {
        let mut burst = el()
            .key(format!("sparks-{n}"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert()
            .a11y_hidden()
            .transition(rune::Transition::none());
        for i in 0..SPARKS {
            burst = burst.child(
                el().absolute(size / 2.0 - 1.5, size / 2.0 - 1.5)
                    .size(3.0, 3.0)
                    .radius(1.5)
                    .fill(color(GOLD))
                    .sequence(Sequence::new(spark_beats(i))),
            );
        }
        wrap = wrap.child(burst);
    }
    wrap
}

const SPARKS: usize = 7;

fn pop_beats() -> &'static [rune::Beat] {
    use rune::{Beat, Easing};
    const POP: Easing = Easing::cubic(0.34, 1.56, 0.64, 1.0);
    static BEATS: [Beat; 3] = [
        Beat::new(0.0),
        Beat::new(0.225)
            .scale(1.4)
            .rotate(-14.0 * std::f32::consts::PI / 180.0)
            .easing(POP),
        Beat::new(0.45).easing(POP),
    ];
    &BEATS
}

/// Spark `i` (BRD-51): out to `12 + (i % 3)·3` pt at angle `i/7·2π` over 0.5 s, scale
/// [.3, 1, 0] and opacity [1, 1, 0] at halves, each on framer's ease-out, sampled.
fn spark_beats(i: usize) -> &'static [rune::Beat] {
    use rune::{Beat, Easing};
    static ALL: std::sync::OnceLock<Vec<&'static [Beat]>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let e = Easing::cubic(0.0, 0.0, 0.58, 1.0);
        (0..SPARKS)
            .map(|i| {
                let a = i as f32 / SPARKS as f32 * std::f32::consts::TAU;
                let dist = 12.0 + (i % 3) as f32 * 3.0;
                let beats: Vec<Beat> = (0..=12)
                    .map(|k| {
                        let u = k as f32 / 12.0;
                        let d = dist * e.eval(u);
                        let (sc, o) = if u <= 0.5 {
                            (0.3 + 0.7 * e.eval(u * 2.0), 1.0)
                        } else {
                            let k = e.eval(u * 2.0 - 1.0);
                            (1.0 - k, 1.0 - k)
                        };
                        Beat::new(f64::from(u) * 0.5)
                            .translate(a.cos() * d, a.sin() * d)
                            .scale(sc.max(0.001))
                            .opacity(o)
                            .easing(Easing::Linear)
                    })
                    .collect();
                &*Box::leak(beats.into_boxed_slice())
            })
            .collect()
    })[i]
}
