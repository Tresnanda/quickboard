//! The smaller modals: the environment modal (`NewEnvironmentModal.tsx`), the folder editor
//! (`FolderEditor.tsx`, plus the new Silk / Dither cover style picker), the profile editor
//! (`ProfileEditor.tsx`), confirm dialogs (`ConfirmDialog.tsx`) and the image cropper (written
//! fresh: the reference's `ImageCropper.tsx` used react-easy-crop).

use quickboard_core::appearance::{AppearancePatch, OwnerKind};
use quickboard_core::CoverStyle;
use quickboard_theme::board::{
    self as t, cropper as cr, icon as ic, ink, modal as m, profile as pf, text as tx,
};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::{radius, shadow, Icon, Rgba, TintName};
use rune::{col, el, row, text, El, Phase, SurfaceFit, Transition, Tx};

use super::actions::crop_geometry;
use super::{data, Confirm, CropTarget, Cropper, EnvModal, FolderEdit, ProfileEdit};
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};
use crate::ui::button::{close_button, icon_button, Button, Variant};
use crate::ui::input::{field, labelled, text_field};
use crate::ui::modal::{modal, ModalSpec};
use crate::ui::picker::{icon_cell, round_swatch, segment, segmented, swatch, swatch_row};
use crate::ui::Fx;

/// The environment icons (`ENV_ICONS`).
pub const ENV_ICONS: [&str; 12] = [
    "briefcase",
    "user",
    "heart",
    "star",
    "globe",
    "code",
    "terminal",
    "folder",
    "shield",
    "database",
    "card",
    "bookmark",
];

fn white_card(e: El) -> El {
    with_shadow(
        e.padding(m::FRAME)
            .radius(radius::MODAL)
            .fill(color(c::ELEV))
            .clip_rounded(radius::MODAL),
        shadow::MODAL,
    )
}

/// A 150 pt cover header with the live preview written on it (environment modal; the sheet has
/// its own).
#[allow(clippy::too_many_arguments)]
fn preview_header(
    key: &str,
    cover: Option<&rune::Image>,
    tint: TintName,
    height: f32,
    glyph: Option<(El, u64)>,
    title: Option<(String, bool)>,
    subtitle: &str,
    close: El,
    fx: Fx,
) -> El {
    let mut h = el()
        .key(key.to_owned())
        .w_full()
        .h(height)
        .radius(radius::INNER)
        .clip_rounded(radius::INNER)
        .fill(color(tint.tint().tile));
    if let Some(img) = cover {
        h = h.child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .pixels_fit(img.pixels(), SurfaceFit::Fill),
        );
    }
    if let Some((name, empty)) = title {
        h = h.child(
            el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(height * 2.0 / 3.0)
                .linear_gradient(
                    0.0,
                    [
                        (0.0, color(Rgba::white(0.5))),
                        (0.46, color(Rgba::white(0.12))),
                        (0.78, color(Rgba::white(0.0))),
                    ],
                ),
        );
        let mut line = row()
            .pin(Some(0.0), None, Some(0.0), Some(0.0))
            .padding(m::PREVIEW_PAD)
            .gap(m::PREVIEW_GAP)
            .items_end();
        if let Some((g, pops)) = glyph {
            let pop = fx.part("SHT-32", 0);
            line = line.child(with_shadow(
                el().key(format!("{key}-tile-{pops}"))
                    .size(m::PREVIEW_TILE, m::PREVIEW_TILE)
                    .radius(m::PREVIEW_TILE_RADIUS)
                    .fill(color(Rgba::white(0.8)))
                    .backdrop_blur(12.0)
                    .justify_center()
                    .items_center()
                    .child(g)
                    .transition(
                        Transition::scale(0.4)
                            .allow_small_scale()
                            .combined(Transition::opacity()),
                    )
                    .transition_motion(pop.enter, pop.exit),
                t::PREVIEW_TILE,
            ));
        }
        line = line.child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .pb(2.0)
                .child(
                    text(name)
                        .role("heading")
                        .font(font(tx::PREVIEW_TITLE))
                        .color(color(if empty {
                            ink::PREVIEW_PLACEHOLDER
                        } else {
                            ink::PREVIEW_TITLE
                        }))
                        .truncate(),
                )
                .child(
                    text(subtitle.to_owned())
                        .mt(2.0)
                        .font(font(tx::PREVIEW_SUBTITLE))
                        .color(color(ink::PREVIEW_SUBTITLE))
                        .truncate(),
                ),
        );
        h = h.child(line);
    }
    h.child(close.pin(
        None,
        Some(m::HEADER_BUTTON_INSET),
        Some(m::HEADER_BUTTON_INSET),
        None,
    ))
}

fn label_block(label: &str, control: El) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(
            text(label.to_owned())
                .font(font(tx::FIELD_LABEL))
                .color(color(c::MUTED)),
        )
        .child(control)
}

fn tint_swatches(
    prefix: &str,
    chosen: Option<TintName>,
    fx: Fx,
    pick: impl Fn(&mut AppState, TintName) + Clone + 'static,
) -> El {
    let mut v = Vec::new();
    for tn in TintName::ALL {
        let pick = pick.clone();
        v.push(
            swatch(
                format!("{prefix}-tint-{}", tn.key()),
                tn,
                chosen == Some(tn),
                t::picker::SWATCH,
                t::picker::SWATCH_RADIUS,
                ic::SWATCH_CHECK,
                fx,
            )
            .on_press(move |s: &mut AppState| pick(s, tn)),
        );
    }
    swatch_row(v, t::picker::SWATCH_GAP)
}

/// The cover style picker: Silk or Dither (new in M5; the reference had one style).
fn style_picker(
    prefix: &str,
    chosen: CoverStyle,
    fx: Fx,
    pick: impl Fn(&mut AppState, CoverStyle) + Clone + 'static,
) -> El {
    let mut segs = Vec::new();
    for (style, name) in [(CoverStyle::Silk, "Silk"), (CoverStyle::Dither, "Dither")] {
        let pick = pick.clone();
        segs.push(
            segment(
                format!("{prefix}-style-{}", name.to_lowercase()),
                name,
                None,
                chosen == style,
                &format!("{prefix}-style"),
                fx,
            )
            .on_press(move |s: &mut AppState| pick(s, style)),
        );
    }
    segmented(format!("{prefix}-styles"), "Cover style", segs)
}

/// A dashed "Choose image" button and, with an image set, a remove (✕) beside it.
fn image_picker(
    prefix: &str,
    noun: &str,
    has: bool,
    fx: Fx,
    choose: impl Fn(&mut AppState, &mut Tx) + 'static,
    remove: impl Fn(&mut AppState) + 'static,
) -> El {
    let (ps, pstroke) = ic::PICKER;
    let pick = row()
        .key(format!("{prefix}-choose-image"))
        .role("button")
        .label(if has {
            format!("Replace {noun}")
        } else {
            format!("Choose {noun}")
        })
        .focusable(true)
        .press_on_return()
        .grow(1.0)
        .h(t::button::PICKER_H)
        .gap(8.0)
        .justify_center()
        .items_center()
        .radius(t::button::PICKER_RADIUS)
        .fill(color(c::INPUT_BG))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .border_dash(4.0, 3.0)
        .child(icon(Icon::Image, ps, pstroke, c::MUTED))
        .child(
            text(if has {
                format!("Replace {noun}")
            } else {
                format!("Choose {noun}")
            })
            .font(font(tx::PICKER))
            .color(color(c::MUTED)),
        )
        .on_press(choose);
    let mut r = row()
        .w_full()
        .gap(8.0)
        .child(fx.press(pick, t::button::PRESS_SCALE));
    if has {
        let (xs, xstroke) = ic::DELETE;
        let x = icon_button(
            format!("{prefix}-remove-image"),
            "Remove image",
            Icon::X,
            (xs, xstroke),
            c::MUTED,
            t::button::PICKER_H,
            t::button::PICKER_RADIUS,
        )
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .on_press(remove);
        r = r.child(fx.press(x, t::button::PRESS_SCALE));
    }
    r
}

// --- Environment modal ---------------------------------------------------------------------------

pub fn env_modal(s: &AppState, md: &EnvModal, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let editing = md.edit.is_some();
    let style = md
        .edit
        .as_ref()
        .and_then(|(id, _)| data::look(s, OwnerKind::Environment, id))
        .and_then(|l| l.appearance.cover_style)
        .unwrap_or_default();
    let key = super::render_cover_styled("environment", md.tint, style, super::px::ENV).0;
    let trimmed = md.name.text.trim().to_owned();
    let glyph = quickboard_theme::icons::picker_icon(md.icon).unwrap_or(Icon::Briefcase);
    let (ps, pstroke) = ic::PREVIEW;
    let header = preview_header(
        "env-header",
        s.ui.covers.get(&key),
        md.tint,
        m::SHEET_HEADER_H,
        Some((
            icon(glyph, ps, pstroke, md.tint.tint().tile_ink),
            md.icon_pops,
        )),
        Some((
            if trimmed.is_empty() {
                "Name your environment".into()
            } else {
                trimmed.clone()
            },
            trimmed.is_empty(),
        )),
        if editing {
            "Rename, recolor, or remove it"
        } else {
            "A workspace to group your items"
        },
        close_button("env-close", fx).on_press(|s: &mut AppState| s.close_env_modal()),
        fx,
    );
    let taken = s.env_name_taken();
    let mut name_field = col().w_full().child(field(
        "Name",
        text_field(
            &md.name,
            "env-name",
            "Name",
            "Work, Personal, Side project…",
        )
        .on_edit(|s: &mut AppState| match &mut s.ui.env_modal {
            Some(m) => &mut m.name,
            None => &mut s.ui.spare_edit,
        })
        .on_submit(|s: &mut AppState, _tx: &mut Tx| s.save_env()),
    ));
    if taken {
        name_field = name_field.child(
            text("That environment already exists.")
                .key("env-taken")
                .mt(4.0)
                .font(font(tx::FIELD_ERROR))
                .color(color(literal::DANGER)),
        );
    }
    let mut icons = Vec::new();
    for name in ENV_ICONS {
        let g = quickboard_theme::icons::picker_icon(name).unwrap_or(Icon::Box);
        icons.push(
            icon_cell(format!("env-icon-{name}"), name, g, md.icon == name, fx).on_press(
                move |s: &mut AppState| {
                    if let Some(m) = &mut s.ui.env_modal {
                        if m.icon != name {
                            m.icon = name;
                            m.icon_pops += 1;
                        }
                    }
                },
            ),
        );
    }
    let can_save = !trimmed.is_empty() && !taken && !md.busy;
    let mut body = col()
        .key("env-body")
        .w_full()
        .gap(16.0)
        .px(12.0)
        .pt(16.0)
        .pb(12.0)
        .child(name_field)
        .child(label_block(
            "Icon",
            row().flex_wrap().gap(t::picker::ICON_GAP).children(icons),
        ))
        .child(label_block(
            "Color",
            tint_swatches("env", Some(md.tint), fx, |s, tn| {
                if let Some(m) = &mut s.ui.env_modal {
                    m.tint = tn;
                }
            }),
        ))
        .child(
            Button::new(
                "env-save",
                if editing {
                    "Save changes"
                } else {
                    "Create environment"
                },
            )
            .size(t::button::SAVE_H, t::button::SAVE_RADIUS, 16.0)
            .font(tx::BUTTON)
            .disabled(!can_save)
            .build(fx)
            .w_full()
            .on_press(|s: &mut AppState| s.save_env()),
        );
    if editing {
        body = body.child(
            Button::new("env-delete", "Delete environment")
                .variant(Variant::DangerGhost)
                .size(t::button::ACTION_H, t::button::ACTION_RADIUS, 16.0)
                .font(tx::BUTTON_SMALL)
                .icon(Icon::Trash2, ic::DELETE)
                .disabled(md.busy)
                .build(fx)
                .w_full()
                .on_press(|s: &mut AppState| s.delete_env()),
        );
    }
    let card = white_card(
        col()
            .role("dialog")
            .label(if editing {
                "Edit environment"
            } else {
                "New environment"
            })
            .child(header)
            .child(body)
            .scroll(rune::ScrollSpec::default()),
    );
    let spec = ModalSpec::sheet("env-modal", m::ENV_W, "SHT-31");
    modal(&spec, card, window, fx, |s: &mut AppState, _| {
        s.close_env_modal()
    })
}

// --- Folder editor -------------------------------------------------------------------------------

pub fn folder_editor(s: &AppState, fe: &FolderEdit, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let tint = data::folder_tint(s, &fe.name);
    let (_, look) = data::folder_look(s, &fe.name);
    let own_tint = look
        .and_then(|l| l.appearance.tint.as_deref())
        .and_then(TintName::from_key);
    let has_cover = look.is_some_and(|l| l.cover.is_some());
    let style = data::folder_style(s, &fe.name);
    let cover = s
        .folder_cover(&fe.name, super::px::FOLDER_HEADER)
        .and_then(|(k, _)| s.ui.covers.get(&k));
    let header = preview_header(
        "folder-header",
        cover,
        tint,
        m::FOLDER_HEADER_H,
        None,
        None,
        "",
        close_button("folder-close", fx).on_press(|s: &mut AppState| s.close_folder_editor()),
        fx,
    );
    let name = fe.name.clone();
    let body = col()
        .key("folder-body")
        .w_full()
        .gap(16.0)
        .px(12.0)
        .pt(16.0)
        .pb(12.0)
        .child(field(
            "Folder name",
            text_field(&fe.input, "folder-name", "Folder name", "Folder name")
                .on_edit(|s: &mut AppState| match &mut s.ui.folder {
                    Some(f) => &mut f.input,
                    None => &mut s.ui.spare_edit,
                })
                .on_submit(|s: &mut AppState, _tx: &mut Tx| s.save_folder()),
        ))
        .child(label_block(
            "Color",
            tint_swatches("folder", own_tint, fx, |s, tn| {
                s.dress_folder(super::actions::tint_patch(tn))
            }),
        ))
        .child(label_block(
            "Cover style",
            style_picker("folder", style, fx, |s, st| {
                s.dress_folder(AppearancePatch {
                    cover_style: Some(Some(st)),
                    ..Default::default()
                })
            }),
        ))
        .child(label_block(
            "Cover image",
            image_picker(
                "folder",
                "image",
                has_cover,
                fx,
                move |s, tx| s.pick_image(CropTarget::Folder(name.clone()), tx),
                |s| {
                    if let Some(n) = s.ui.folder.as_ref().map(|f| f.name.clone()) {
                        s.set_folder_cover(&n, None);
                    }
                },
            ),
        ))
        .child(
            row()
                .key("folder-actions")
                .w_full()
                .gap(8.0)
                .pt(4.0)
                .child(
                    Button::new("folder-delete", "Delete")
                        .variant(Variant::DangerSoft)
                        .size(t::button::SAVE_H, t::button::SAVE_RADIUS, 16.0)
                        .font(tx::BUTTON_DELETE)
                        .icon(Icon::Trash2, ic::DELETE)
                        .disabled(fe.busy)
                        .build(fx)
                        .on_press(|s: &mut AppState| s.delete_folder()),
                )
                .child(
                    Button::new("folder-save", "Save changes")
                        .size(t::button::SAVE_H, t::button::SAVE_RADIUS, 16.0)
                        .font(tx::BUTTON)
                        .disabled(fe.busy)
                        .build(fx)
                        .grow(1.0)
                        .on_press(|s: &mut AppState| s.save_folder()),
                ),
        );
    let card = white_card(
        col()
            .role("dialog")
            .label("Edit folder")
            .child(header)
            .child(body)
            .scroll(rune::ScrollSpec::default()),
    );
    let spec = ModalSpec::sheet("folder-editor", m::FOLDER_W, "SHT-35");
    modal(&spec, card, window, fx, |s: &mut AppState, _| {
        s.close_folder_editor()
    })
}

// --- Profile editor -------------------------------------------------------------------------------

pub fn profile_editor(s: &AppState, p: &ProfileEdit, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let name = p.name.text.trim().to_owned();
    let status = p.status.text.trim().to_owned();
    let style = s.board.profile.cover_style.unwrap_or_default();
    let img_key = match &p.photo {
        Some(url) => format!("bytes:{}", super::covers::hash(url)),
        None => super::render_cover_styled("avatar", p.tint, style, super::px::AVATAR_LARGE).0,
    };
    let pop = fx.part("SHT-38", 0);
    let avatar = with_shadow(
        super::view::avatar(
            s.ui.covers.get(&img_key),
            if name.is_empty() { "you" } else { &name },
            p.tint,
            pf::AVATAR,
            radius::FULL,
            tx::AVATAR_INITIAL_LARGE,
            p.photo.is_some(),
        )
        .key("profile-avatar")
        .outline(3.0, 0.0, color(Rgba::white(1.0)))
        .transition(
            Transition::scale(0.6)
                .allow_small_scale()
                .combined(Transition::opacity()),
        )
        .transition_motion(pop.enter, pop.exit),
        t::PROFILE_AVATAR,
    );
    let header = col()
        .key("profile-header")
        .w_full()
        .px(pf::PREVIEW_PAD_X)
        .pt(pf::PREVIEW_PAD_TOP)
        .pb(pf::PREVIEW_PAD_BOTTOM)
        .gap(pf::PREVIEW_GAP)
        .items_center()
        .radius(radius::INNER)
        .clip_rounded(radius::INNER)
        .linear_gradient(
            180.0,
            [(0.0, color(c::ELEV)), (1.0, color(p.tint.tint().card))],
        )
        .child(avatar)
        .child(
            col()
                .items_center()
                .child(
                    text(if name.is_empty() {
                        "Your name".into()
                    } else {
                        name.clone()
                    })
                    .key("profile-preview-name")
                    .font(font(tx::PROFILE_PREVIEW_NAME))
                    .color(color(c::INK)),
                )
                .child(
                    text(if status.is_empty() {
                        "Local on this Mac".into()
                    } else {
                        status
                    })
                    .font(font(tx::PROFILE_PREVIEW_STATUS))
                    .color(color(c::MUTED)),
                ),
        )
        .child(
            close_button("profile-close", fx)
                .pin(
                    None,
                    Some(m::HEADER_BUTTON_INSET),
                    Some(m::HEADER_BUTTON_INSET),
                    None,
                )
                .on_press(|s: &mut AppState| s.close_profile()),
        );
    let mut tints = Vec::new();
    for tn in TintName::ALL {
        tints.push(
            round_swatch(format!("profile-tint-{}", tn.key()), tn, tn == p.tint, fx).on_press(
                move |s: &mut AppState| {
                    if let Some(p) = &mut s.ui.profile {
                        p.tint = tn;
                    }
                },
            ),
        );
    }
    let body = col()
        .key("profile-body")
        .w_full()
        .gap(pf::BODY_GAP)
        .px(12.0)
        .pt(pf::BODY_PAD_TOP)
        .pb(12.0)
        .child(labelled(
            "Name",
            text_field(&p.name, "profile-name", "Name", "Your name").on_edit(|s: &mut AppState| {
                match &mut s.ui.profile {
                    Some(p) => &mut p.name,
                    None => &mut s.ui.spare_edit,
                }
            }),
            pf::LABEL_GAP,
        ))
        .child(labelled(
            "Status",
            text_field(
                &p.status,
                "profile-status",
                "Status",
                "What you're working on…",
            )
            .on_edit(|s: &mut AppState| match &mut s.ui.profile {
                Some(p) => &mut p.status,
                None => &mut s.ui.spare_edit,
            }),
            pf::LABEL_GAP,
        ))
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Avatar color")
                        .font(font(tx::FIELD_LABEL))
                        .color(color(c::MUTED)),
                )
                .child(swatch_row(tints, t::picker::AVATAR_SWATCH_GAP)),
        )
        .child(
            row()
                .key("profile-actions")
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    image_picker(
                        "profile",
                        "photo",
                        p.photo.is_some(),
                        fx,
                        |s, tx| s.pick_image(CropTarget::Avatar, tx),
                        |s| {
                            if let Some(p) = &mut s.ui.profile {
                                p.photo = None;
                            }
                        },
                    )
                    .grow(1.0),
                )
                .child(
                    Button::new("profile-save", "Save")
                        .size(t::button::PICKER_H, t::button::DIALOG_RADIUS, 20.0)
                        .font(tx::BUTTON_SMALL)
                        .build(fx)
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.save_profile(tx)),
                ),
        );
    let card = white_card(
        col()
            .role("dialog")
            .label("Edit profile")
            .child(header)
            .child(body),
    );
    let spec = ModalSpec::sheet("profile-editor", m::PROFILE_W, "SHT-37");
    modal(&spec, card, window, fx, |s: &mut AppState, _| {
        s.close_profile()
    })
}

// --- Confirm ---------------------------------------------------------------------------------------

pub fn confirm(cf: &Confirm, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let card = with_shadow(
        col()
            .role("alertdialog")
            .label(cf.title.clone())
            .padding(20.0)
            .radius(20.0)
            .fill(color(c::ELEV))
            .child(
                text(cf.title.clone())
                    .key("confirm-title")
                    .role("heading")
                    .font(font(tx::CONFIRM_TITLE))
                    .color(color(c::INK)),
            )
            .child(
                text(cf.message.clone())
                    .key("confirm-message")
                    .wrap()
                    .mt(6.0)
                    .font(font(tx::CONFIRM_MESSAGE))
                    .color(color(c::MUTED)),
            )
            .child(
                row()
                    .mt(20.0)
                    .gap(8.0)
                    .justify_end()
                    .child(
                        Button::new("confirm-cancel", "Cancel")
                            .variant(Variant::Outline)
                            .size(
                                t::button::ACTION_H,
                                t::button::DIALOG_RADIUS,
                                t::button::DIALOG_PAD_X,
                            )
                            .font(tx::BUTTON_SMALL)
                            .build(fx)
                            .on_press(|s: &mut AppState| s.cancel_confirm()),
                    )
                    .child(
                        Button::new("confirm-ok", cf.confirm_label.clone())
                            .variant(if cf.danger {
                                Variant::Danger
                            } else {
                                Variant::Ink
                            })
                            .size(
                                t::button::ACTION_H,
                                t::button::DIALOG_RADIUS,
                                t::button::DIALOG_PAD_X,
                            )
                            .font(tx::BUTTON_SMALL)
                            .build(fx)
                            .autofocus()
                            .on_press(|s: &mut AppState| s.confirm()),
                    ),
            ),
        shadow::MODAL,
    );
    let spec = ModalSpec::dialog("confirm", m::CONFIRM_W, "SHT-42", overlay::SCRIM);
    modal(&spec, card, window, fx, |s: &mut AppState, _| {
        s.cancel_confirm()
    })
}

// --- Cropper -----------------------------------------------------------------------------------------

/// The stage's size in a `window`.
pub fn stage_size(window: (f32, f32)) -> (f32, f32) {
    let card = m::CROPPER_W.min((window.0 - 2.0 * m::MARGIN).max(0.0));
    ((card - 2.0 * cr::PAD).max(1.0), cr::STAGE_H)
}

pub fn cropper(_s: &AppState, cp: &Cropper, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let stage = stage_size(window);
    let geo = crop_geometry(cp, stage);
    let (ix, iy, iw, ih) = geo.image;
    let (wx, wy, ww, wh) = geo.window;
    let mut st = el()
        .key("crop-stage")
        .role("img")
        .label("Drag to position, zoom to fit")
        .size(stage.0, stage.1)
        .radius(cr::STAGE_RADIUS)
        .clip_rounded(cr::STAGE_RADIUS)
        .fill(color(ink::CROP_STAGE));
    if let Some(img) = &cp.image {
        st = st.child(
            el().key("crop-image")
                .pin(Some(ix), Some(iy), None, None)
                .size(iw, ih)
                .pixels_fit(img.pixels(), SurfaceFit::Fill),
        );
    }
    // The mask outside the window, and its outline.
    if cp.round {
        let r = ww.min(wh) / 2.0;
        st = st.child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(color(cr::MASK))
                .cutout_circle([wx + ww / 2.0, wy + wh / 2.0], r, r + 0.5),
        );
    } else {
        for (k, (x, y, w, h)) in [
            ("top", (0.0, 0.0, stage.0, wy)),
            ("bottom", (0.0, wy + wh, stage.0, stage.1 - wy - wh)),
            ("left", (0.0, wy, wx, wh)),
            ("right", (wx + ww, wy, stage.0 - wx - ww, wh)),
        ] {
            st = st.child(
                el().key(format!("crop-mask-{k}"))
                    .pin(Some(x), Some(y), None, None)
                    .size(w.max(0.0), h.max(0.0))
                    .fill(color(cr::MASK)),
            );
        }
    }
    st = st.child(
        el().key("crop-window")
            .pin(Some(wx), Some(wy), None, None)
            .size(ww, wh)
            .radius(if cp.round { radius::FULL } else { 0.0 })
            .border_layout()
            .border(1.0, color(cr::OUTLINE)),
    );
    st = st.on_drag(|s: &mut AppState, d: &mut rune::Drag, _tx: &mut Tx| {
        let Some(c) = &mut s.ui.cropper else {
            return;
        };
        match d.phase {
            Phase::Down => c.drag_from = Some(c.pan),
            Phase::Up => c.drag_from = None,
            _ => {
                if let Some((px, py)) = c.drag_from {
                    c.pan = (px + d.dx, py + d.dy);
                }
            }
        }
    });
    // Zoom: − 100% + on a dark pill at the bottom.
    let (zs, zstroke) = ic::ZOOM;
    let zoom_btn = |key: &str, label: &str, g: Icon, delta: f32| {
        let e = icon_button(
            key.to_owned(),
            label.to_owned(),
            g,
            (zs, zstroke),
            Rgba::white(1.0),
            cr::ZOOM_BUTTON,
            radius::FULL,
        )
        .on_press(move |s: &mut AppState| {
            if let Some(c) = &mut s.ui.cropper {
                c.zoom = ((c.zoom + delta) * 100.0).round() / 100.0;
                c.zoom = c.zoom.clamp(cr::ZOOM_MIN, cr::ZOOM_MAX);
            }
        });
        fx.press(
            fx.hover_fill_instant(e, Rgba::white(0.15)),
            t::button::PRESS_SCALE,
        )
    };
    let zoom = row()
        .key("crop-zoom")
        .px(6.0)
        .py(4.0)
        .gap(6.0)
        .items_center()
        .radius(radius::FULL)
        .fill(color(Rgba::black(0.55)))
        .backdrop_blur(8.0)
        .child(zoom_btn(
            "crop-zoom-out",
            "Zoom out",
            Icon::Minus,
            -cr::ZOOM_STEP,
        ))
        .child(
            text(format!("{}%", (cp.zoom * 100.0).round() as i32))
                .key("crop-zoom-value")
                .w(cr::ZOOM_LABEL_W)
                .align(rune::Align::Center)
                .font(font(tx::ZOOM).features("tnum"))
                .color(color(Rgba::white(1.0))),
        )
        .child(zoom_btn(
            "crop-zoom-in",
            "Zoom in",
            Icon::Plus,
            cr::ZOOM_STEP,
        ));
    let stage_wrap = st.child(
        row()
            .pin(Some(0.0), None, Some(0.0), Some(cr::ZOOM_BOTTOM))
            .justify_center()
            .child(zoom),
    );
    let (xs, xstroke) = ic::HEADER;
    let close = icon_button(
        "crop-close",
        "Close",
        Icon::X,
        (xs, xstroke),
        literal::ICON_INK,
        m::HEADER_BUTTON,
        radius::FULL,
    )
    .on_press(|s: &mut AppState| s.close_cropper());
    let card = with_shadow(
        col()
            .role("dialog")
            .label("Crop image")
            .padding(cr::PAD)
            .radius(cr::RADIUS)
            .fill(color(c::ELEV))
            .child(
                row()
                    .px(cr::HEADER_PAD_X)
                    .pb(cr::HEADER_PAD_BOTTOM)
                    .justify_between()
                    .items_center()
                    .child(
                        text("Crop image")
                            .role("heading")
                            .font(font(tx::CROPPER_TITLE))
                            .color(color(c::INK)),
                    )
                    .child(fx.press(
                        fx.hover_fill_instant(close, Rgba::black(0.05)),
                        t::button::PRESS_SCALE,
                    )),
            )
            .child(stage_wrap)
            .child(
                row()
                    .mt(12.0)
                    .gap(8.0)
                    .justify_end()
                    .child(
                        Button::new("crop-cancel", "Cancel")
                            .variant(Variant::Outline)
                            .size(
                                t::button::ACTION_H,
                                t::button::DIALOG_RADIUS,
                                t::button::DIALOG_PAD_X,
                            )
                            .font(tx::BUTTON_SMALL)
                            .build(fx)
                            .on_press(|s: &mut AppState| s.close_cropper()),
                    )
                    .child(
                        Button::new("crop-use", "Use image")
                            .size(
                                t::button::ACTION_H,
                                t::button::DIALOG_RADIUS,
                                t::button::DIALOG_PAD_X,
                            )
                            .font(tx::BUTTON_SMALL)
                            .disabled(cp.busy)
                            .build(fx)
                            .on_press(move |s: &mut AppState| s.use_crop(stage)),
                    ),
            ),
        shadow::MODAL,
    );
    let spec = ModalSpec::dialog("cropper", m::CROPPER_W, "SHT-40", Rgba::black(0.5));
    modal(&spec, card, window, fx, |s: &mut AppState, _| {
        s.close_cropper()
    })
}
