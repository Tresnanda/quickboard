//! The New/Edit item sheet (`NewItemSheet.tsx`): a live preview on a generated cover, the type
//! segments, Label and Value (or the file picker), Environment and Category comboboxes, the
//! Confidential switch, the colour swatches and the submit button.

use quickboard_theme::board::{
    self as t, confidential as cf, icon as ic, ink, modal as m, text as tx,
};
use quickboard_theme::color::{self as c, overlay};
use quickboard_theme::tint::category_tint;
use quickboard_theme::{radius, shadow, Icon, Rgba, TintName};
use rune::{col, el, row, text, Align, El, Side, SurfaceFit, TextEdit, Transition, Tx};

use super::data::ContentType;
use super::{BoardUi, ComboField, Sheet};
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};
use crate::ui::input::{field, text_area, text_field};
use crate::ui::modal::{modal, ModalSpec};
use crate::ui::picker::{segment, segmented, swatch, swatch_row};
use crate::ui::switch::switch;
use crate::ui::Fx;

const SPEC: ModalSpec = ModalSpec {
    max_h: m::SHEET_MAX_H,
    scrim_site: ("SHT-19", 0),
    card_site: ("SHT-20", 0),
    ..ModalSpec::sheet("sheet", m::SHEET_W, "SHT-19")
};

/// The space WebKit leaves under an inline `<textarea>` (its line box's descent), measured on
/// sht-newitem-note-empty.
const TEXTAREA_GAP: f32 = 5.5;

/// A sheet field's `TextEdit`, or a spare one once the sheet has closed (an edit can land after).
fn lens<'a>(
    ui: &'a mut BoardUi,
    f: impl FnOnce(&'a mut Sheet) -> &'a mut TextEdit,
) -> &'a mut TextEdit {
    match &mut ui.sheet {
        Some(sh) => f(sh),
        None => &mut ui.spare_edit,
    }
}

/// The sheet's tint: the one picked, else the Category's default.
pub fn effective_tint(sh: &Sheet) -> TintName {
    sh.tint.unwrap_or_else(|| category_tint(&sh.category.text))
}

pub fn sheet(s: &AppState, sh: &Sheet, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let card = with_shadow(
        col()
            .role("dialog")
            .label(if sh.edit.is_some() {
                "Edit item"
            } else {
                "New item"
            })
            .gap(m::FRAME)
            .padding(m::FRAME)
            .radius(radius::MODAL)
            .fill(color(ink::SHEET_BG))
            .border_layout()
            .border(1.0, color(ink::SHEET_BORDER))
            .clip_rounded(radius::MODAL)
            .child(preview(s, sh, fx))
            .child(body(s, sh, fx)),
        shadow::MODAL,
    );
    let mut out = modal(&SPEC, card, window, fx, |s: &mut AppState, _| {
        match s.ui.sheet.as_mut() {
            Some(sh) if sh.combo.is_some() => sh.combo = None,
            _ => s.close_sheet(),
        }
    });
    if let Some((which, _)) = sh.combo {
        if let Some(list) = suggestions(s, sh, which, fx) {
            out.push(list);
        }
    }
    out
}

/// The header: the "mint" cover in the sheet's tint with the item written on it.
fn preview(s: &AppState, sh: &Sheet, fx: Fx) -> El {
    let tint = effective_tint(sh);
    let key = super::render_cover("mint", tint, super::px::SHEET).0;
    let mut header = el()
        .key("sheet-header")
        .w_full()
        .h(m::SHEET_HEADER_H)
        .shrink_by(0.0)
        .radius(radius::INNER)
        .clip_rounded(radius::INNER)
        .fill(color(tint.tint().tile));
    if let Some(img) = s.ui.covers.get(&key) {
        header = header.child(
            el().key("sheet-cover")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .pixels_fit(img.pixels(), SurfaceFit::Fill),
        );
    }
    // A white wash up the bottom two thirds keeps the dark preview text legible.
    header = header.child(
        el().pin(Some(0.0), None, Some(0.0), Some(0.0))
            .h(m::SHEET_HEADER_H * 2.0 / 3.0)
            .linear_gradient(
                0.0,
                [
                    (0.0, color(Rgba::white(0.5))),
                    (0.46, color(Rgba::white(0.12))),
                    (0.78, color(Rgba::white(0.0))),
                ],
            ),
    );
    let glyph = if sh.confidential {
        Icon::Lock
    } else {
        sh.kind.icon()
    };
    let pop = fx.part("SHT-22", 0);
    let (ps, pstroke) = ic::PREVIEW;
    let tile = with_shadow(
        el().key("sheet-preview-tile")
            .size(m::PREVIEW_TILE, m::PREVIEW_TILE)
            .radius(m::PREVIEW_TILE_RADIUS)
            .fill(color(Rgba::white(0.75)))
            .backdrop_blur(12.0)
            .justify_center()
            .items_center()
            .child(icon(glyph, ps, pstroke, tint.tint().tile_ink))
            .transition(
                Transition::scale(0.4)
                    .allow_small_scale()
                    .combined(Transition::opacity()),
            )
            .transition_motion(pop.enter, pop.exit)
            .enter_delay(0.13),
        t::PREVIEW_TILE,
    );
    let label = sh.label.text.trim();
    let title = if !label.is_empty() {
        label.to_owned()
    } else if sh.edit.is_some() {
        "Edit item".into()
    } else {
        "Name your item".into()
    };
    let subtitle = if sh.confidential {
        "•••••••••••".to_owned()
    } else if sh.kind.is_text() {
        let v = sh.value.text.trim();
        if v.is_empty() {
            let p = sh.kind.placeholder();
            if p.is_empty() {
                sh.kind.label().to_owned()
            } else {
                p.to_owned()
            }
        } else {
            v.lines().next().unwrap_or_default().to_owned()
        }
    } else {
        match &sh.file {
            Some(p) => p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            None if sh.edit.is_some() => sh.label.text.clone(),
            None => "No file chosen".into(),
        }
    };
    header
        .child(
            row()
                .key("sheet-preview")
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .padding(m::PREVIEW_PAD)
                .gap(m::PREVIEW_GAP)
                .items_end()
                .child(tile)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .pb(2.0)
                        .child(
                            text(title)
                                .key("sheet-preview-title")
                                .role("heading")
                                .font(font(tx::PREVIEW_TITLE))
                                .color(color(if label.is_empty() {
                                    ink::PREVIEW_PLACEHOLDER
                                } else {
                                    ink::PREVIEW_TITLE
                                }))
                                .truncate(),
                        )
                        .child(
                            text(subtitle)
                                .key("sheet-preview-subtitle")
                                .mt(2.0)
                                .font(font(tx::PREVIEW_SUBTITLE))
                                .color(color(ink::PREVIEW_SUBTITLE))
                                .truncate(),
                        ),
                ),
        )
        .child(
            crate::ui::button::close_button("sheet-close", fx)
                .pin(
                    None,
                    Some(m::HEADER_BUTTON_INSET),
                    Some(m::HEADER_BUTTON_INSET),
                    None,
                )
                .on_press(|s: &mut AppState| s.close_sheet()),
        )
}

fn body(s: &AppState, sh: &Sheet, fx: Fx) -> El {
    let stagger = fx.part("SHT-24", 0);
    let rise = |e: El, i: usize| {
        e.transition(Transition::offset(0.0, 10.0).combined(Transition::opacity()))
            .transition_motion(stagger.enter, stagger.exit)
            .enter_delay(0.16 + 0.06 * i as f32)
    };
    let mut b = col()
        .key("sheet-body")
        .w_full()
        .min_h(0.0)
        .shrink()
        .px(m::SHEET_BODY_PAD_X)
        .py(m::SHEET_BODY_PAD_Y)
        .radius(radius::INNER)
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(ink::SHEET_BODY_BORDER));
    let mut step = 0;
    if sh.edit.is_none() {
        let mut segs = Vec::new();
        for kind in ContentType::SHEET {
            segs.push(
                segment(
                    format!("sheet-type-{}", kind.key()),
                    kind.label(),
                    Some(kind.icon()),
                    sh.kind == kind,
                    "type-seg",
                    fx,
                )
                .on_press(move |s: &mut AppState| {
                    if let Some(sh) = &mut s.ui.sheet {
                        sh.kind = kind;
                    }
                }),
            );
        }
        b = b.child(rise(segmented("sheet-types", "Type", segs), step));
        step += 1;
    }

    let mut fields = col()
        .key("sheet-fields")
        .w_full()
        .gap(m::SHEET_FIELD_GAP)
        .mt(if sh.edit.is_none() { 16.0 } else { 0.0 });
    fields = fields.child(field(
        "Label",
        text_field(&sh.label, "sheet-label", "Label", "Wi-Fi · Home")
            .on_edit(|s: &mut AppState| lens(&mut s.ui, |sh| &mut sh.label)),
    ));
    if sh.kind.is_text() {
        let code = sh.kind == ContentType::Code;
        let style = if code { tx::INPUT_CODE } else { tx::INPUT };
        let mut area = text_area(
            &sh.value,
            "sheet-value",
            if sh.kind == ContentType::Link {
                "URL"
            } else {
                "Value"
            },
            sh.kind.placeholder(),
            if code { 4 } else { 2 },
            style,
        )
        .on_edit(|s: &mut AppState| lens(&mut s.ui, |sh| &mut sh.value));
        if code {
            area = area.font(font(style).mono());
        }
        fields = fields.child(field(
            if sh.kind == ContentType::Link {
                "URL"
            } else {
                "Value"
            },
            // WebKit leaves a baseline gap under the inline `<textarea>` in its `<label>`.
            area.mb(TEXTAREA_GAP),
        ));
    } else {
        fields = fields.child(field("File", file_picker(sh, fx)));
    }
    fields = fields.child(
        row()
            .key("sheet-place")
            .w_full()
            .gap(12.0)
            .equal_columns(2)
            .child(field(
                "Environment",
                combo_field(
                    &sh.environment,
                    "sheet-environment",
                    "Environment",
                    "Personal",
                    ComboField::Environment,
                ),
            ))
            .child(field(
                "Category",
                combo_field(
                    &sh.category,
                    "sheet-category",
                    "Category",
                    "Identity",
                    ComboField::Category,
                ),
            )),
    );
    fields = fields.child(confidential_row(sh.confidential, fx));
    let chosen = effective_tint(sh);
    let mut swatches = Vec::new();
    for tn in TintName::ALL {
        swatches.push(
            swatch(
                format!("sheet-tint-{}", tn.key()),
                tn,
                tn == chosen,
                t::picker::SWATCH,
                t::picker::SWATCH_RADIUS,
                ic::SWATCH_CHECK,
                fx,
            )
            .on_press(move |s: &mut AppState| {
                if let Some(sh) = &mut s.ui.sheet {
                    sh.tint = Some(tn);
                }
            }),
        );
    }
    fields = fields.child(
        col()
            .key("sheet-color")
            .gap(8.0)
            .child(
                text("Color")
                    .font(font(tx::FIELD_LABEL))
                    .color(color(c::MUTED)),
            )
            .child(swatch_row(swatches, t::picker::SWATCH_GAP)),
    );
    b = b.child(rise(fields, step));
    step += 1;
    b = b.child(rise(submit_button(s, sh, fx), step));
    b.scroll(rune::ScrollSpec::default())
}

fn combo_field(
    edit: &TextEdit,
    key: &'static str,
    label: &str,
    placeholder: &str,
    which: ComboField,
) -> El {
    text_field(edit, key, label, placeholder).on_edit(move |s: &mut AppState| {
        if let Some(sh) = &mut s.ui.sheet {
            sh.combo = Some((which, None));
        }
        lens(&mut s.ui, |sh| match which {
            ComboField::Environment => &mut sh.environment,
            ComboField::Category => &mut sh.category,
        })
    })
}

/// The combobox options for `which` that contain what's typed (`Combobox.tsx`).
pub fn options(s: &AppState, sh: &Sheet, which: ComboField) -> Vec<String> {
    let (typed, all): (String, Vec<String>) = match which {
        ComboField::Environment => (
            sh.environment.text.trim().to_lowercase(),
            s.board
                .environments
                .iter()
                .map(|e| e.name.clone())
                .collect(),
        ),
        ComboField::Category => {
            let env = sh.environment.text.trim();
            let mut v: Vec<String> = s
                .board
                .items
                .iter()
                .filter(|i| i.environment == env)
                .map(|i| i.category.clone())
                .collect();
            v.sort();
            v.dedup();
            (sh.category.text.trim().to_lowercase(), v)
        }
    };
    all.into_iter()
        .filter(|o| {
            let l = o.to_lowercase();
            l.contains(&typed) && l != typed
        })
        .collect()
}

fn suggestions(s: &AppState, sh: &Sheet, which: ComboField, fx: Fx) -> Option<El> {
    let opts = options(s, sh, which);
    if opts.is_empty() {
        return None;
    }
    let anchor = match which {
        ComboField::Environment => "sheet-environment",
        ComboField::Category => "sheet-category",
    };
    let open = fx.part("BRD-66", 0);
    let mut list = col()
        .key("sheet-combo")
        .role("listbox")
        .label("Suggestions")
        .min_w(160.0)
        .max_h(176.0)
        .padding(4.0)
        .radius(12.0)
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::HAIR))
        .anchored(anchor, Side::Bottom, Align::Start, 5.0)
        .transition(Transition::offset(0.0, -4.0).combined(Transition::opacity()))
        .transition_motion(open.enter, open.exit);
    for o in opts {
        let pick = o.clone();
        list = list.child(
            fx.hover_fill_instant(
                row()
                    .key(format!("combo-{o}"))
                    .role("option")
                    .label(o.clone())
                    .w_full()
                    .px(10.0)
                    .py(7.0)
                    .radius(8.0)
                    .press_on_down()
                    .child(text(o).font(font(tx::MENU_ITEM)).color(color(c::INK))),
                overlay::HOVER,
            )
            .on_press(move |s: &mut AppState| {
                if let Some(sh) = &mut s.ui.sheet {
                    match which {
                        ComboField::Environment => sh.environment.replace_text(&pick),
                        ComboField::Category => sh.category.replace_text(&pick),
                    }
                    sh.combo = None;
                }
            }),
        );
    }
    Some(with_shadow(
        list.scroll(rune::ScrollSpec::default()),
        shadow::POP,
    ))
}

fn file_picker(sh: &Sheet, fx: Fx) -> El {
    let (ps, pstroke) = ic::PAPERCLIP;
    if sh.edit.is_some() {
        return row()
            .key("sheet-file")
            .w_full()
            .h(quickboard_theme::space::INPUT_HEIGHT)
            .px(14.0)
            .gap(10.0)
            .items_center()
            .radius(radius::PILL)
            .fill(color(Rgba::hex(0xf5f5f8)))
            .border_layout()
            .border(1.0, color(c::BORDER))
            .child(icon(Icon::Paperclip, ps, pstroke, c::MUTED))
            .child(
                text(if sh.label.text.is_empty() {
                    "File".to_owned()
                } else {
                    sh.label.text.clone()
                })
                .font(font(tx::PICKER_FILE))
                .color(color(c::MUTED))
                .truncate()
                .shrink(),
            )
            .child(el().grow(1.0))
            .child(
                text("file can't be changed")
                    .font(font(tx::FIELD_ERROR))
                    .color(color(c::FAINTER)),
            );
    }
    let name = sh
        .file
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Choose a file…".into());
    let e = row()
        .key("sheet-file")
        .role("button")
        .label("Choose a file")
        .focusable(true)
        .press_on_return()
        .w_full()
        .h(quickboard_theme::space::INPUT_HEIGHT)
        .px(14.0)
        .gap(10.0)
        .items_center()
        .radius(radius::PILL)
        .fill(color(c::INPUT_BG))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .border_dash(4.0, 3.0)
        .child(icon(Icon::Paperclip, ps, pstroke, c::MUTED))
        .child(
            text(name)
                .key("sheet-file-name")
                .font(font(tx::PICKER_FILE))
                .color(color(c::MUTED))
                .truncate(),
        )
        .on_press(|s: &mut AppState, tx: &mut Tx| s.pick_sheet_file(tx));
    fx.press(e, t::button::PRESS_SCALE)
}

fn confidential_row(on: bool, fx: Fx) -> El {
    let (cs, cstroke) = ic::CONFIDENTIAL;
    row()
        .key("sheet-confidential")
        .role("switch")
        .label("Confidential")
        .checked(on)
        .focusable(true)
        .press_on_return()
        .w_full()
        .px(cf::PAD_X)
        .py(cf::PAD_Y)
        .gap(cf::GAP)
        .items_center()
        .radius(cf::RADIUS)
        .fill(color(c::INPUT_BG))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .child(
            el().size(cf::TILE, cf::TILE)
                .radius(cf::TILE_RADIUS)
                .fill(color(c::ELEV))
                .border_layout()
                .border(1.0, color(Rgba::black(0.05)))
                .justify_center()
                .items_center()
                .child(icon(Icon::Fingerprint, cs, cstroke, ink::FINGERPRINT_TILE)),
        )
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(
                    text("Confidential")
                        .font(font(tx::SWITCH_TITLE))
                        .color(color(c::INK)),
                )
                .child(
                    text("Unlock with Touch ID to copy or reveal")
                        .font(font(tx::SWITCH_HELP))
                        .color(color(c::FAINT)),
                ),
        )
        .child(switch(on, fx))
        .on_press(|s: &mut AppState| {
            if let Some(sh) = &mut s.ui.sheet {
                sh.confidential = !sh.confidential;
            }
        })
}

fn submit_button(s: &AppState, sh: &Sheet, fx: Fx) -> El {
    let done = sh.done.is_some();
    let editing = sh.edit.is_some();
    let enabled = s.sheet_can_submit() && !sh.busy;
    let pop = fx.part("SHT-30", 2);
    let (label, glyph, (gs, gstroke)) = if done {
        (
            if editing { "Saved" } else { "Added to board" },
            Icon::Check,
            ic::SUBMIT_DONE,
        )
    } else if editing {
        ("Save changes", Icon::Check, ic::SUBMIT)
    } else {
        ("Add to board", Icon::Plus, ic::SUBMIT)
    };
    let content = row()
        .key(if done { "submit-done" } else { "submit-idle" })
        .gap(8.0)
        .items_center()
        .child(icon(glyph, gs, gstroke, c::ELEV))
        .child(text(label).font(font(tx::SUBMIT)).color(color(c::ELEV)))
        .transition(if done {
            Transition::scale(0.6)
                .allow_small_scale()
                .combined(Transition::opacity())
        } else {
            Transition::opacity()
        })
        .transition_motion(pop.enter, pop.exit);
    let mut b = row()
        .key("sheet-submit")
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .w_full()
        .mt(20.0)
        .h(t::button::SUBMIT_H)
        .radius(t::button::SUBMIT_RADIUS)
        .justify_center()
        .items_center()
        .fill(color(if done { ink::TOAST_GREEN } else { c::INK }))
        .motion(fx.part("SHT-30", 0).enter_spring())
        .animated_changes()
        .child(content);
    b = with_shadow(b, shadow::INK);
    if enabled {
        fx.press(b, t::button::PRESS_SCALE)
            .on_press(|s: &mut AppState| s.submit_sheet())
    } else {
        b.disabled(true).opacity(if done { 1.0 } else { 0.4 })
    }
}
