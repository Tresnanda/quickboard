//! Buttons: the ink primary, the white outline, danger and soft danger, and a ghost, plus round or
//! square icon buttons. Each returns an [`El`] keyed and labelled for assistive tech; add
//! `.on_press(..)` (and `.grow(1.0)` or `.w_full()` for layout) yourself.
//!
//! ```ignore
//! Button::new("save", "Save changes")
//!     .icon(Icon::Check, icon::SUBMIT)
//!     .size(button::SAVE_H, button::SAVE_RADIUS, 0.0)
//!     .build(fx)
//!     .w_full()
//!     .on_press(|s: &mut AppState, tx: &mut Tx| s.save(tx))
//! ```

use quickboard_theme::board::{button as b, text};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::shadow;
use quickboard_theme::typography::TextStyle;
use quickboard_theme::{Icon, Rgba};
use rune::{row, text as label_text, El};

use super::Fx;
use crate::style::{color, font, icon as glyph, shadow as with_shadow};

/// How a button looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// Ink fill, white text, `shadow-ink`: the primary action.
    Ink,
    /// White fill, a border, body text: Cancel.
    Outline,
    /// Danger fill (`#b4424f`), white text: a destructive confirm.
    Danger,
    /// Soft danger fill and border, danger text: the folder editor's Delete.
    DangerSoft,
    /// No fill, danger text, a faint danger hover: "Delete environment".
    DangerGhost,
}

/// A text button, optionally with a leading icon.
pub struct Button {
    key: String,
    label: String,
    icon: Option<(Icon, (f32, f32))>,
    variant: Variant,
    height: f32,
    radius: f32,
    pad_x: f32,
    font: TextStyle,
    disabled: bool,
}

impl Button {
    /// An ink button 42 tall (radius 12), 13.5 semibold.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Button {
        Button {
            key: key.into(),
            label: label.into(),
            icon: None,
            variant: Variant::Ink,
            height: b::SAVE_H,
            radius: b::SAVE_RADIUS,
            pad_x: b::DIALOG_PAD_X,
            font: text::BUTTON,
            disabled: false,
        }
    }

    pub fn variant(mut self, v: Variant) -> Button {
        self.variant = v;
        self
    }

    /// Height, corner radius and side padding.
    pub fn size(mut self, height: f32, radius: f32, pad_x: f32) -> Button {
        self.height = height;
        self.radius = radius;
        self.pad_x = pad_x;
        self
    }

    pub fn font(mut self, f: TextStyle) -> Button {
        self.font = f;
        self
    }

    /// A leading icon at `(size, lucide stroke)`.
    pub fn icon(mut self, i: Icon, size: (f32, f32)) -> Button {
        self.icon = Some((i, size));
        self
    }

    /// Disabled: 40% opacity and no press (`disabled:opacity-40`); handlers are dropped by Rune.
    pub fn disabled(mut self, d: bool) -> Button {
        self.disabled = d;
        self
    }

    fn ink(&self) -> Rgba {
        match self.variant {
            Variant::Ink | Variant::Danger => c::ELEV,
            Variant::Outline => c::TEXT,
            Variant::DangerSoft | Variant::DangerGhost => literal::DANGER,
        }
    }

    pub fn build(self, fx: Fx) -> El {
        let ink = self.ink();
        let mut e = row()
            .key(self.key.clone())
            .role("button")
            .label(self.label.clone())
            .focusable(true)
            .press_on_return()
            .h(self.height)
            .px(self.pad_x)
            .gap(8.0)
            .justify_center()
            .items_center()
            .radius(self.radius);
        e = match self.variant {
            Variant::Ink => with_shadow(e.fill(color(c::INK)), shadow::INK),
            Variant::Danger => with_shadow(e.fill(color(literal::DANGER)), shadow::INK),
            Variant::Outline => e
                .fill(color(c::ELEV))
                .border_layout()
                .border(1.0, color(c::BORDER)),
            Variant::DangerSoft => e
                .fill(color(quickboard_theme::board::ink::DANGER_SOFT_BG))
                .border_layout()
                .border(1.0, color(quickboard_theme::board::ink::DANGER_SOFT_BORDER)),
            Variant::DangerGhost => fx.hover_fill(e, literal::DANGER.with_alpha(0.07)),
        };
        if let Some((i, (size, stroke))) = self.icon {
            e = e.child(glyph(i, size, stroke, ink));
        }
        e = e.child(
            label_text(self.label)
                .font(font(self.font))
                .color(color(ink)),
        );
        if self.disabled {
            e.disabled(true).opacity(0.4)
        } else {
            fx.press(e, b::PRESS_SCALE)
        }
    }
}

/// A square or round icon-only button: `box_size` points, `radius` (use `f32::INFINITY` for a
/// circle), the glyph at `(size, stroke)` in `ink`. `label` names it for assistive tech and is
/// its tooltip.
#[allow(clippy::too_many_arguments)]
pub fn icon_button(
    key: impl Into<String>,
    label: impl Into<String>,
    i: Icon,
    size: (f32, f32),
    ink: Rgba,
    box_size: f32,
    radius: f32,
) -> El {
    glyph_button(key, label, glyph(i, size.0, size.1, ink), box_size, radius)
}

/// [`icon_button`] around any glyph element (the filled favourite star, say).
pub fn glyph_button(
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: El,
    box_size: f32,
    radius: f32,
) -> El {
    let label = label.into();
    row()
        .key(key.into())
        .role("button")
        .label(label.clone())
        .help(label)
        .focusable(true)
        .press_on_return()
        .size(box_size, box_size)
        .radius(radius)
        .justify_center()
        .items_center()
        .child(glyph)
}

/// The round close (✕) button on a modal's header: white/70 glass, 28 pt.
pub fn close_button(key: impl Into<String>, fx: Fx) -> El {
    let (size, stroke) = quickboard_theme::board::icon::HEADER;
    let e = icon_button(
        key,
        "Close",
        Icon::X,
        (size, stroke),
        literal::ICON_INK,
        quickboard_theme::board::modal::HEADER_BUTTON,
        quickboard_theme::radius::FULL,
    )
    .fill(color(Rgba::white(0.7)))
    .backdrop_blur(quickboard_theme::effects::backdrop::SM);
    fx.press(e, b::PRESS_SCALE)
}

/// A quiet hover for icon buttons on white (`hover:bg-black/[0.06]`).
pub fn quiet_hover(e: El, fx: Fx) -> El {
    fx.hover_fill_instant(e, overlay::HOVER_STRONG)
}
