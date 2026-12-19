//! A combobox's suggestions (`Combobox.tsx`): under a text field, the existing names that contain
//! what's typed. The list is white, radius 12, `p-1`, a hairline and `shadow-pop`, 5 pt under
//! the field, at most 176 tall; options are 13 pt, `px-2.5 py-[7px]`, radius 8, `#f1f1f5` when
//! highlighted and `#f6f6f9` on hover. An option takes the press on pointer-down, as the
//! reference's `onPointerDown`, so the field keeps focus.
//!
//! The caller owns which field shows its list and the highlighted index; [`key_step`] turns
//! ↓/↑/Return/Escape into a [`Step`] for it.

use quickboard_theme::board::text as tx;
use quickboard_theme::color::{self as c, literal};
use quickboard_theme::shadow;
use rune::{col, row, text, Align, El, Key, Side, Transition};

use super::Fx;
use crate::state::AppState;
use crate::style::{color, font, shadow as with_shadow};

/// What a key does to an open (or closed) suggestion list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Show the list, nothing highlighted.
    Open,
    /// Highlight option `i`.
    Highlight(usize),
    /// Pick option `i`.
    Choose(usize),
    /// Hide the list.
    Close,
}

/// The combobox keys: ↓ opens the list or moves down, ↑ moves up, Return picks the highlighted
/// option, Escape closes. `showing`: the list is up with `count` options. `None`: not ours.
pub fn key_step(key: &Key, showing: bool, active: Option<usize>, count: usize) -> Option<Step> {
    match key {
        Key::Down if !showing => Some(Step::Open),
        Key::Down => Some(Step::Highlight(
            active.map_or(0, |i| (i + 1).min(count.saturating_sub(1))),
        )),
        Key::Up if showing => Some(Step::Highlight(active.map_or(0, |i| i.saturating_sub(1)))),
        Key::Enter if showing => active.map(|i| Step::Choose(i.min(count.saturating_sub(1)))),
        Key::Escape if showing => Some(Step::Close),
        _ => None,
    }
}

/// The list keyed `key`, anchored under the element keyed `anchor`. `option_key` names each
/// option's element; `choose` runs with the picked value.
#[allow(clippy::too_many_arguments)]
pub fn suggestions(
    key: impl Into<String>,
    anchor: &str,
    options: &[String],
    active: Option<usize>,
    option_key: impl Fn(usize, &str) -> String,
    fx: Fx,
    choose: impl Fn(&mut AppState, String) + Clone + 'static,
) -> El {
    let open = fx.part("BRD-66", 0);
    let mut list = col()
        .key(key.into())
        .role("listbox")
        .label("Suggestions")
        // As wide as its field (`left-0 right-0`): the list is out of flow in the field's column.
        .w_full()
        .min_w(160.0)
        .max_h(176.0)
        .padding(4.0)
        .radius(12.0)
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::HAIR))
        .anchored_fit(anchor.to_owned(), Side::Bottom, Align::Start, 5.0)
        // Over everything after it in the tree: anchored, it still painted in tree order, so the
        // commit sheet's staged-rows card covered the list hanging below the fields card.
        .raise()
        .transition(Transition::offset(0.0, -4.0).combined(Transition::opacity()))
        .transition_motion(open.enter, open.exit);
    for (i, o) in options.iter().enumerate() {
        let chosen = active == Some(i);
        let mut e = row()
            .key(option_key(i, o))
            .role("option")
            .label(o.clone())
            .w_full()
            .px(10.0)
            .py(7.0)
            .radius(8.0)
            .press_on_down()
            .child(
                text(o.clone())
                    .font(font(tx::MENU_ITEM))
                    .color(color(c::INK))
                    .truncate(),
            );
        e = if chosen {
            e.fill(color(literal::OPTION_ACTIVE))
        } else {
            fx.hover_fill(e, literal::ROW_HOVER)
        };
        let choose = choose.clone();
        let v = o.clone();
        list = list.child(e.on_press(move |s: &mut AppState| choose(s, v.clone())));
    }
    with_shadow(list.scroll(rune::ScrollSpec::default()), shadow::POP)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_walk_the_list_and_stop_at_its_ends() {
        assert_eq!(key_step(&Key::Down, false, None, 3), Some(Step::Open));
        assert_eq!(
            key_step(&Key::Down, true, None, 3),
            Some(Step::Highlight(0))
        );
        assert_eq!(
            key_step(&Key::Down, true, Some(2), 3),
            Some(Step::Highlight(2))
        );
        assert_eq!(
            key_step(&Key::Up, true, Some(0), 3),
            Some(Step::Highlight(0))
        );
        assert_eq!(key_step(&Key::Enter, true, None, 3), None);
        assert_eq!(
            key_step(&Key::Enter, true, Some(1), 3),
            Some(Step::Choose(1))
        );
        assert_eq!(key_step(&Key::Escape, true, None, 3), Some(Step::Close));
        assert_eq!(key_step(&Key::Escape, false, None, 3), None);
    }
}
