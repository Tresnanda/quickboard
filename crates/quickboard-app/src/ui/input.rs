//! `.qb-input`: the app's text field (42 tall, radius 11, `#fafafc`, a hairline border that darkens
//! with a 3 pt ring on focus), its multi-line form, and [`field`], a label above a control.
//!
//! ```ignore
//! field("Label", text_field(&s.sheet.label, "sheet-label", "Label", "Wi-Fi · Home")
//!     .on_edit(|s: &mut AppState| &mut s.sheet.label))
//! ```

use quickboard_theme::board::{modal, text as tx};
use quickboard_theme::color as c;
use quickboard_theme::radius;
use quickboard_theme::space;
use quickboard_theme::typography::TextStyle;
use rune::{col, text, text_input, El, TextEdit};

use crate::style::{color, font};

/// The focus ring colour (`0 0 0 3px rgba(11,11,12,.05)`).
fn ring() -> rune::Color {
    color(quickboard_theme::shadow::INPUT_FOCUS_RING[0].color)
}

fn base(edit: &TextEdit, key: &str, label: &str, placeholder: &str, style: TextStyle) -> El {
    text_input(edit, font(style))
        .key(key.to_owned())
        .label(label.to_owned())
        .w_full()
        .px(space::INPUT_PADDING_X)
        .radius(radius::PILL)
        .fill(color(c::INPUT_BG))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .focus_border(color(c::INPUT_FOCUS_BORDER))
        .focus_ring(3.0, 0.0, ring())
        .focus_ring_always()
        .color(color(c::INK))
        .caret_color(color(c::INK))
        .placeholder(placeholder.to_owned(), color(c::FAINTER))
}

/// A single-line field. Bind it with `.on_edit(|s| &mut s.field)`.
pub fn text_field(edit: &TextEdit, key: &str, label: &str, placeholder: &str) -> El {
    base(edit, key, label, placeholder, tx::INPUT)
        .single_line()
        .h(space::INPUT_HEIGHT)
        .align_y(rune::Align::Center)
}

/// A multi-line field `rows` lines tall (`textarea.qb-input`: 10 pt top and bottom, line height
/// 1.5). Return inserts a newline.
pub fn text_area(
    edit: &TextEdit,
    key: &str,
    label: &str,
    placeholder: &str,
    rows: u32,
    style: TextStyle,
) -> El {
    let h = 2.0 * 10.0 + rows as f32 * style.line_height + 2.0;
    base(edit, key, label, placeholder, style)
        .py(10.0)
        .h(h)
        .return_inserts_newline(true)
        .scroll(rune::ScrollSpec::default())
}

/// A small label (11 semibold, muted) above `control`, 6 pt apart.
pub fn field(label: &str, control: El) -> El {
    labelled(label, control, modal::LABEL_GAP)
}

/// [`field`] with a custom label gap (the profile editor's `mb-1`).
pub fn labelled(label: &str, control: El, gap: f32) -> El {
    col()
        .w_full()
        .gap(gap)
        .child(
            text(label.to_owned())
                .font(font(tx::FIELD_LABEL))
                .color(color(c::MUTED)),
        )
        .child(control)
}
