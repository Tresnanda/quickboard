//! Buttons: the ink primary, the white outline, danger and soft danger, and a ghost; Settings'
//! 32 pt row buttons ([`row_button`]); plus round or square icon buttons. Each returns an [`El`] keyed and labelled for assistive tech; add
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
use quickboard_theme::settings as st;
use quickboard_theme::shadow;
use quickboard_theme::typography::TextStyle;
use quickboard_theme::{Icon, Rgba};
use rune::{row, text as label_text, El, Tx};

use super::{Fx, Handler};
use crate::state::AppState;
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
    glyph: Option<Box<dyn FnOnce(Rgba) -> El>>,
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
            glyph: None,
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

    /// A leading glyph built in the button's ink, in place of [`Button::icon`] (the detail's
    /// Copy ↔ Check cross-fade, SHT-13).
    pub fn glyph(mut self, g: impl FnOnce(Rgba) -> El + 'static) -> Button {
        self.glyph = Some(Box::new(g));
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
        if let Some(g) = self.glyph {
            e = e.child(g(ink));
        } else if let Some((i, (size, stroke))) = self.icon {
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

// --- Row buttons (Settings) ----------------------------------------------------------------

/// How a [`row_button`] looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// White with the default border, ink text ("Export…", "Replay", "Check for updates").
    Plain,
    /// Ink with white text ("Create…").
    Ink,
    /// "Clear…": rose.
    Danger,
    /// A backup button's done state: green.
    Done,
}

/// Settings' 32 pt row button (radius 9, 12 semibold): an optional icon, then its label element
/// (a spinner, a count, a done check …). Disabled: 50% and no press.
pub fn row_button(
    key: &str,
    look: Look,
    leading: Option<El>,
    label: El,
    disabled: bool,
    fx: Fx,
    press: Handler,
) -> El {
    let (fill, border) = match look {
        Look::Plain => (c::ELEV, Some(c::BORDER)),
        Look::Ink => (c::INK, None),
        Look::Danger => (st::tone::DANGER_FILL, Some(st::tone::DANGER_BORDER)),
        Look::Done => (st::tone::DONE_FILL, Some(st::tone::DONE_BORDER)),
    };
    let mut b = row()
        .key(key.to_owned())
        .role("button")
        .h(st::BUTTON_H)
        .px(st::BUTTON_PAD_X)
        .gap(st::BUTTON_GAP)
        .items_center()
        .justify_center()
        .radius(st::BUTTON_RADIUS)
        .fill(color(fill))
        .keyboard_focus_only()
        .disabled(disabled);
    if let Some(border) = border {
        b = b.border(1.0, color(border)).border_layout();
    }
    if let Some(i) = leading {
        b = b.child(i);
    }
    b = b.child(label);
    if disabled {
        return b.opacity(0.5);
    }
    on(fx.press_site(b, 0.96, "SET-01", 1), &press)
}

/// The ink colour of a [`Look`]'s label and icon.
pub fn ink(look: Look) -> quickboard_theme::Rgba {
    match look {
        Look::Plain => c::INK,
        Look::Ink => c::ELEV,
        Look::Danger => literal::DANGER,
        Look::Done => literal::SUCCESS_INK,
    }
}

/// A [`row_button`]'s label text.
pub fn row_text(s: impl Into<String>, look: Look) -> El {
    label_text(s.into())
        .font(font(st::text::BUTTON))
        .color(color(ink(look)))
}

fn on(e: El, h: &Handler) -> El {
    let h = h.clone();
    e.on_press(move |s: &mut AppState, tx: &mut Tx| h(s, tx))
}
