//! The detail modal (`DetailModal.tsx`): the cover or photo header, the icon badge, title and
//! meta, the value (masked with Touch ID to reveal when Confidential), and Customize / Edit /
//! Delete / Copy. Plus the Customize popover (`CustomizePopover.tsx`) and the full-photo preview.

use quickboard_core::{Item, Kind};
use quickboard_theme::board::{self as t, detail as d, icon as ic, ink, modal as m, text as tx};
use quickboard_theme::color::{self as c, literal};
use quickboard_theme::icons::PICKER;
use quickboard_theme::{radius, shadow, Icon, Rgba, TintName};
use rune::{col, el, row, text, Align, El, ScrollSpec, Side, SurfaceFit, Transition, Tx};

use super::actions::{self, CopyFrom};
use super::data::{self, ContentType};
use super::rows::{now_ms, relative_time};
use super::Detail;
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};
use crate::ui::button::{close_button, icon_button, Button};
use crate::ui::modal::{modal, ModalSpec};
use crate::ui::Fx;

/// The value box's lines are 24 pt: in the reference the text is an inline `<span>` in a `<div>`
/// whose 16 px × 1.5 strut sets every line box.
const VALUE_LINE: f32 = 24.0;

const SPEC: ModalSpec = ModalSpec {
    key: "detail",
    width: m::DETAIL_W,
    max_h: m::MAX_H,
    scrim: Rgba::black(0.35),
    blur: 2.0,
    scrim_site: ("SHT-03", 0),
    card_site: ("SHT-04", 0),
    enter: (m::DETAIL_ENTER_SCALE, 0.0),
    exit: (m::EXIT_SCALE, 0.0),
    top: None,
    instant: false,
};

pub fn detail(s: &AppState, dt: &Detail, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let Some(item) = s.board.items.iter().find(|i| i.id == dt.id) else {
        return Vec::new();
    };
    let tint = data::item_tint(s, item);
    let kind = data::content_type(s, item);
    let photo = (kind == ContentType::Image && !item.confidential)
        .then(|| s.ui.covers.get(&format!("photo:{}", item.id)))
        .flatten();

    // Header: the photo (press for the full preview) or the generated cover.
    let mut header = el()
        .key("detail-header")
        .w_full()
        .h(if photo.is_some() {
            m::DETAIL_PHOTO_H
        } else {
            m::DETAIL_HEADER_H
        })
        .radius(radius::INNER)
        .clip_rounded(radius::INNER)
        .fill(color(tint.tint().tile));
    match photo {
        Some(img) => {
            let hover = fx.part("SHT-08", 0);
            header = header.child(
                el().key("detail-photo")
                    .role("button")
                    .label("View full photo")
                    .focusable(true)
                    .press_on_return()
                    .hover_group()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .pixels_fit(img.pixels(), SurfaceFit::Fill)
                    .child(
                        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .linear_gradient(
                                0.0,
                                [
                                    (0.0, color(Rgba::black(0.25))),
                                    (1.0, color(Rgba::black(0.0))),
                                ],
                            )
                            .group_opacity(0.0, 1.0)
                            .group_motion(hover.enter, hover.exit),
                    )
                    .child(
                        el().pin(None, None, Some(12.0), Some(12.0))
                            .size(32.0, 32.0)
                            .radius(radius::FULL)
                            .fill(color(Rgba::black(0.55)))
                            .justify_center()
                            .items_center()
                            .group_opacity(0.0, 1.0)
                            .group_motion(hover.enter, hover.exit)
                            .child(icon(Icon::Maximize2, 15.0, 2.0, Rgba::white(1.0))),
                    )
                    .on_press(|s: &mut AppState| {
                        if let Some(d) = &mut s.ui.detail {
                            d.photo = true;
                        }
                    }),
            );
        }
        None => {
            let key = super::render_cover(&item.id, tint, super::px::DETAIL).0;
            if let Some(img) = s.ui.covers.get(&key) {
                header = header.child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .pixels_fit(img.pixels(), SurfaceFit::Fill),
                );
            }
        }
    }
    let (hs, hstroke) = ic::HEADER;
    let id = item.id.clone();
    let _ = hstroke;
    let star = crate::ui::button::glyph_button(
        "detail-pin",
        if item.pinned {
            "Remove from favorites"
        } else {
            "Add to favorites"
        },
        // Pops and bursts its sparks on pin, as the rows' star (SHT-11).
        crate::ui::star::popping_star(
            fx,
            item.pinned,
            hs,
            Rgba::hex(0x9b9ba1),
            super::rows::sparks_for(s, &item.id),
        ),
        m::HEADER_BUTTON,
        radius::FULL,
    )
    .checked(item.pinned)
    .fill(color(Rgba::white(0.7)))
    .backdrop_blur(quickboard_theme::effects::backdrop::SM)
    .pin(
        Some(m::HEADER_BUTTON_INSET),
        Some(m::HEADER_BUTTON_INSET),
        None,
        None,
    )
    .on_press(move |s: &mut AppState, tx: &mut Tx| s.toggle_pin(&id, tx));
    header = header.child(fx.press(star, t::button::PRESS_SCALE)).child(
        close_button("detail-close", fx)
            .pin(
                None,
                Some(m::HEADER_BUTTON_INSET),
                Some(m::HEADER_BUTTON_INSET),
                None,
            )
            .on_press(|s: &mut AppState| s.close_detail()),
    );

    // Body rows rise in one after another (SHT-06).
    let stagger = fx.part("SHT-06", 0);
    let rise = |e: El, i: usize| {
        e.transition(Transition::offset(0.0, 8.0).combined(Transition::opacity()))
            .transition_motion(stagger.enter, stagger.exit)
            .enter_delay(0.1 + 0.06 * i as f32)
    };
    let mut body = col()
        .key("detail-body")
        .w_full()
        .px(d::PAD_X)
        .pb(d::PAD_BOTTOM);
    if photo.is_none() {
        let pop = fx.part("SHT-05", 0);
        let (bs, bstroke) = ic::BADGE;
        body = body.child(with_shadow(
            el().key("detail-badge")
                .size(d::BADGE, d::BADGE)
                .mt(-d::BADGE_LIFT)
                .mb(d::BADGE_MB)
                .radius(d::BADGE_RADIUS)
                .fill(color(c::ELEV))
                .border_layout()
                .border(1.0, color(Rgba::black(0.06)))
                .justify_center()
                .items_center()
                .child(icon(
                    data::item_icon(s, item),
                    bs,
                    bstroke,
                    tint.tint().tile_ink,
                ))
                .transition(
                    Transition::scale(0.5)
                        .allow_small_scale()
                        .combined(Transition::offset(0.0, 6.0))
                        .combined(Transition::opacity()),
                )
                .transition_motion(pop.enter, pop.exit)
                .enter_delay(0.05),
            d::BADGE_SHADOW,
        ));
    }
    body = body
        .child(rise(
            text(item.label.clone())
                .key("detail-title")
                .role("heading")
                .wrap()
                .pt(if photo.is_some() { 16.0 } else { 0.0 })
                .font(font(tx::DETAIL_TITLE))
                .color(color(c::INK)),
            0,
        ))
        .child(rise(meta(item, kind), 1))
        .child(rise(value_box(s, dt, item, kind, fx), 2))
        .child(rise(action_row(s, dt, item, fx), 3));

    let card = with_shadow(
        col()
            .role("dialog")
            .label(item.label.clone())
            .padding(m::FRAME)
            .radius(radius::MODAL)
            .fill(color(c::ELEV))
            .child(header)
            .child(body),
        shadow::MODAL,
    );
    let mut out = modal(&SPEC, card, window, fx, |s: &mut AppState, _| {
        s.close_top_detail()
    });
    if dt.customize {
        out.push(customize(s, item, fx));
    }
    if dt.photo {
        if let Some(img) = photo {
            out.extend(photo_preview(img, item, fx, window));
        }
    }
    out
}

fn meta(item: &Item, kind: ContentType) -> El {
    let dot = || text("·").font(font(tx::DETAIL_META)).color(color(c::FAINT));
    let time = relative_time(data::recency(item), now_ms());
    row()
        .key("detail-meta")
        .mt(d::META_MT)
        .gap(d::META_GAP)
        .flex_wrap()
        .items_center()
        .child(
            text(item.environment.clone())
                .font(font(tx::DETAIL_META_ENV))
                .color(color(c::MUTED)),
        )
        .child(dot())
        .child(
            text(item.category.clone())
                .px(d::CHIP_PAD_X)
                .py(d::CHIP_PAD_Y)
                .radius(d::CHIP_RADIUS)
                .fill(color(ink::CHIP_BG))
                .font(font(tx::DETAIL_CHIP))
                .color(color(literal::ICON_INK)),
        )
        .child(dot())
        .child(
            text(format!(
                "{}{}",
                if item.confidential {
                    "Confidential "
                } else {
                    ""
                },
                kind.label()
            ))
            .font(font(tx::DETAIL_META))
            .color(color(c::FAINT)),
        )
        .child(dot())
        .child(
            text(if time.is_empty() {
                "just now".into()
            } else {
                time
            })
            .font(font(tx::DETAIL_META))
            .color(color(c::FAINT)),
        )
}

fn value_shell() -> El {
    row()
        .key("detail-value")
        .w_full()
        .mt(d::VALUE_MT)
        .px(d::VALUE_PAD_X)
        .py(d::VALUE_PAD_Y)
        .radius(d::VALUE_RADIUS)
        .fill(color(Rgba::hex(0xf5f5f8)))
        .border_layout()
        .border(1.0, color(c::HAIR_SOFT))
}

fn value_box(s: &AppState, dt: &Detail, item: &Item, kind: ContentType, fx: Fx) -> El {
    let _ = s;
    if item.confidential {
        let swap = fx.part("SHT-07", 0);
        let shown = match &dt.revealed {
            Some(v) => text(v.clone())
                .key("revealed")
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .font(font(tx::DETAIL_SECRET).mono())
                .color(color(c::INK))
                .selectable(true)
                .transition(Transition::blur(9.0).combined(Transition::opacity()))
                .transition_motion(swap.enter, swap.exit),
            None => text("•••••••••••••")
                .key("dots")
                .grow(1.0)
                .font(font(tx::DETAIL_DOTS).mono().tracking(2.0))
                .color(color(ink::SECRET_DOTS))
                .blur(0.5)
                .transition(Transition::opacity())
                .transition_motion(swap.enter, swap.exit),
        };
        let (fs, fstroke) = ic::FINGERPRINT;
        let reveal = row()
            .key("detail-reveal")
            .role("button")
            .label(if dt.revealed.is_some() {
                "Hide"
            } else {
                "Touch ID to reveal"
            })
            .focusable(true)
            .press_on_return()
            .disabled(dt.busy)
            .gap(8.0)
            .items_center()
            .child(
                el().size(d::FINGERPRINT_RING, d::FINGERPRINT_RING)
                    .radius(radius::FULL)
                    .border_layout()
                    .border(d::FINGERPRINT_BORDER, color(ink::FINGERPRINT_RING))
                    .justify_center()
                    .items_center()
                    .child(icon(Icon::Fingerprint, fs, fstroke, ink::FINGERPRINT)),
            )
            .child(
                text(if dt.revealed.is_some() {
                    "Hide"
                } else {
                    "Touch ID to reveal"
                })
                .font(font(tx::REVEAL))
                .color(color(c::TEXT)),
            )
            .on_press(|s: &mut AppState| s.toggle_reveal());
        return value_shell()
            .gap(12.0)
            .justify_between()
            .items_center()
            .child(shown)
            .child(reveal);
    }
    if item.kind == Kind::File {
        let ext = data::file_ext(&item.label);
        let what = if ext.is_empty() {
            "File".to_owned()
        } else {
            format!("{} file", ext.to_uppercase())
        };
        return value_shell().child(
            text(format!("{what} · drag the card to use it anywhere"))
                .wrap()
                .font(font(tx::DETAIL_NOTE).lh(VALUE_LINE))
                .color(color(c::MUTED)),
        );
    }
    let style = if kind == ContentType::Code {
        font(tx::INPUT_CODE).mono().lh(VALUE_LINE)
    } else {
        font(tx::DETAIL_VALUE).lh(VALUE_LINE)
    };
    value_shell()
        .max_h(d::VALUE_MAX_H)
        .child(
            text(dt.value.clone().unwrap_or_else(|| "…".into()))
                .key("detail-text")
                .wrap()
                .w_full()
                .selectable(true)
                .font(style)
                .color(color(c::INK_SOFT)),
        )
        .scroll(ScrollSpec::default())
}

fn action_row(s: &AppState, dt: &Detail, item: &Item, fx: Fx) -> El {
    let _ = s;
    let (as_, astroke) = ic::ACTION;
    let square = |key: &str, label: &str, glyph: Icon, ink_c: Rgba| {
        let e = icon_button(
            key.to_owned(),
            label.to_owned(),
            glyph,
            (as_, astroke),
            ink_c,
            t::button::ICON,
            t::button::ICON_RADIUS,
        )
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::HAIR));
        fx.press(e, t::button::PRESS_SCALE)
    };
    let id = item.id.clone();
    let edit_id = item.id.clone();
    let del_id = item.id.clone();
    let mut r = row()
        .key("detail-actions")
        .w_full()
        .mt(d::ACTIONS_MT)
        .gap(d::ACTIONS_GAP)
        .items_center()
        .child(
            square(
                "detail-customize",
                "Customize",
                Icon::SlidersHorizontal,
                c::MUTED,
            )
            .checked(dt.customize)
            .on_press(|s: &mut AppState| {
                if let Some(d) = &mut s.ui.detail {
                    d.customize = !d.customize;
                }
            }),
        )
        .child(
            square("detail-edit", "Edit", Icon::Pencil, c::MUTED)
                .on_press(move |s: &mut AppState, tx: &mut Tx| s.open_edit_item(&edit_id, tx)),
        )
        .child(
            square("detail-delete", "Delete", Icon::Trash2, literal::DANGER)
                .on_press(move |s: &mut AppState| s.delete_item(&del_id)),
        )
        .child(el().grow(1.0));
    let primary = if item.kind == Kind::File {
        let drag_id = item.id.clone();
        Button::new("detail-drag", "Drag out")
            .size(
                t::button::ACTION_H,
                t::button::ACTION_RADIUS,
                t::button::ACTION_PAD_X,
            )
            .font(tx::BUTTON)
            .build(fx)
            .drag_out(move |s: &AppState| actions::drag_item(s, &drag_id))
    } else {
        let copied = dt.copied.is_some();
        Button::new("detail-copy", if copied { "Copied" } else { "Copy" })
            .size(
                t::button::ACTION_H,
                t::button::ACTION_RADIUS,
                t::button::ACTION_PAD_X,
            )
            .font(tx::BUTTON)
            .glyph(move |ink| super::rows::copy_check_in(fx, copied, ic::ACTION, (ink, ink)))
            .build(fx)
            .on_press(move |s: &mut AppState| s.copy_item(&id, CopyFrom::Detail))
    };
    r = r.child(primary);
    r
}

/// The Customize popover: colour, icon, and "Move to environment".
fn customize(s: &AppState, item: &Item, fx: Fx) -> El {
    let open = fx.part("SHT-16", 0);
    let label = |l: &str| {
        text(l.to_uppercase())
            .mb(10.0)
            .font(font(tx::POPOVER_LABEL))
            .color(color(Rgba::hex(0xb2b2ba)))
    };
    let current = data::item_tint(s, item);
    let mut swatches = Vec::new();
    for tn in TintName::ALL {
        let id = item.id.clone();
        swatches.push(
            crate::ui::picker::swatch(
                format!("customize-tint-{}", tn.key()),
                tn,
                tn == current,
                d::POPOVER_SWATCH,
                d::POPOVER_SWATCH_RADIUS,
                ic::SWATCH_CHECK,
                fx,
            )
            .on_press(move |s: &mut AppState| s.dress_item(&id, actions::tint_patch(tn))),
        );
    }
    let picked = s
        .board
        .appearance
        .get(&item.id)
        .and_then(|a| a.icon.clone());
    let mut icons = Vec::new();
    let (gs, gstroke) = ic::POPOVER_GRID;
    for (name, glyph) in PICKER {
        let chosen = picked.as_deref() == Some(name);
        let id = item.id.clone();
        let mut cell = row()
            .key(format!("customize-icon-{name}"))
            .role("radio")
            .label(name.to_owned())
            .checked(chosen)
            .focusable(true)
            .press_on_return()
            .size(32.0, 32.0)
            .radius(d::POPOVER_ICON_RADIUS)
            .justify_center()
            .items_center();
        cell = if chosen {
            cell.fill(color(c::INK))
                .child(icon(glyph, gs, gstroke, c::ELEV))
        } else {
            fx.hover_fill_instant(cell.fill(color(Rgba::hex(0xf5f5f8))), Rgba::hex(0xeeeef2))
                .child(icon(glyph, gs, gstroke, c::MUTED))
        };
        let patch = quickboard_core::appearance::AppearancePatch {
            icon: Some(Some(name.to_owned())),
            ..Default::default()
        };
        icons.push(
            fx.press(cell, t::button::PRESS_SCALE)
                .on_press(move |s: &mut AppState| s.dress_item(&id, patch.clone())),
        );
    }
    let mut envs = Vec::new();
    for env in &s.board.environments {
        let chosen = env.id == item.environment_id;
        let id = item.id.clone();
        let name = env.name.clone();
        let mut pill = row()
            .key(format!("customize-env-{}", env.name))
            .role("radio")
            .label(env.name.clone())
            .checked(chosen)
            .focusable(true)
            .press_on_return()
            .h(28.0)
            .px(10.0)
            .radius(8.0)
            .items_center()
            .child(
                text(env.name.clone())
                    .font(font(tx::POPOVER_PILL))
                    .color(color(if chosen { c::ELEV } else { literal::NAV_TEXT })),
            );
        pill = if chosen {
            pill.fill(color(c::INK))
        } else {
            fx.hover_fill_instant(pill.fill(color(Rgba::hex(0xf5f5f8))), Rgba::hex(0xeeeef2))
                .on_press(move |s: &mut AppState| s.move_item(&id, &name))
        };
        envs.push(fx.press(pill, t::button::PRESS_SCALE));
    }
    let surface = col()
        .key("customize")
        .role("dialog")
        .label("Customize")
        .w(d::POPOVER_W)
        .padding(d::POPOVER_PAD)
        .radius(d::POPOVER_RADIUS)
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::HAIR))
        .anchored("detail-customize", Side::Top, Align::Start, 8.0)
        .modal_tx(true, |s: &mut AppState, _| {
            if let Some(d) = &mut s.ui.detail {
                d.customize = false;
            }
        })
        .on_escape(|s: &mut AppState, _tx: &mut Tx| {
            if let Some(d) = &mut s.ui.detail {
                d.customize = false;
            }
        })
        .transition(Transition::scale(0.95).combined(Transition::opacity()))
        .transition_motion(open.enter, open.exit)
        .child(label("Color"))
        .child(row().flex_wrap().gap(d::POPOVER_GAP).children(swatches))
        .child(label("Icon").mt(16.0))
        .child(row().flex_wrap().gap(6.0).children(icons));
    let surface = if s.board.environments.len() > 1 {
        surface
            .child(label("Move to environment").mt(16.0))
            .child(row().flex_wrap().gap(6.0).children(envs))
    } else {
        surface
    };
    with_shadow(surface, shadow::POP)
}

/// The full photo over the detail card (card on card).
fn photo_preview(img: &rune::Image, item: &Item, fx: Fx, window: (f32, f32)) -> Vec<El> {
    // The photo's own size: it decodes no bigger than this preview draws it (`covers`).
    let [iw, ih] = img
        .intrinsic_size()
        .map(|[w, h]| [w.round() as u32, h.round() as u32])
        .or(img.size())
        .unwrap_or([1, 1]);
    let max_w = (window.0 - 2.0 * m::MARGIN).clamp(0.0, 720.0);
    let max_h = (window.1 * 0.8).max(0.0);
    let scale = (max_w / iw.max(1) as f32)
        .min(max_h / ih.max(1) as f32)
        .min(1.0);
    let (w, h) = (iw as f32 * scale, ih as f32 * scale);
    let spec = ModalSpec {
        key: "photo-preview",
        width: w + 2.0 * m::FRAME,
        scrim: Rgba::black(0.45),
        scrim_site: ("SHT-09", 0),
        card_site: ("SHT-09", 0),
        ..SPEC
    };
    let card = with_shadow(
        el().role("dialog")
            .label(format!("{}, full photo", item.label))
            .padding(m::FRAME)
            .radius(radius::MODAL)
            .fill(color(c::ELEV))
            .child(
                el().size(w, h)
                    .radius(radius::INNER)
                    .clip_rounded(radius::INNER)
                    .pixels_fit(img.pixels(), SurfaceFit::Fill),
            )
            .child(
                close_button("photo-close", fx)
                    .pin(None, Some(m::FRAME + 12.0), Some(m::FRAME + 12.0), None)
                    .on_press(|s: &mut AppState| {
                        if let Some(d) = &mut s.ui.detail {
                            d.photo = false;
                        }
                    }),
            ),
        t::PHOTO_PREVIEW,
    );
    modal(&spec, card, window, fx, |s: &mut AppState, _| {
        if let Some(d) = &mut s.ui.detail {
            d.photo = false;
        }
    })
}

impl AppState {
    /// Escape or a click outside the detail card: close what's on top of it first.
    pub fn close_top_detail(&mut self) {
        if let Some(d) = &mut self.ui.detail {
            if d.photo {
                d.photo = false;
                return;
            }
            if d.customize {
                d.customize = false;
                return;
            }
        }
        self.close_detail();
    }
}
