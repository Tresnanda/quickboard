//! The main window's view: the two-card shell (`AppShell.tsx`), the sidebar (`Sidebar.tsx`), the
//! board's header, controls and body (`routes/Home.tsx`), and every overlay above them.

use quickboard_core::Kind;
use quickboard_theme::board::{self as t, header as h, icon as ic, ink, sidebar as sb, text as tx};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::{radius, shadow, space, Icon, TintName};
use rune::{
    col, el, row, text, text_input, Align, Current, Cx, Edge, El, HasPopup, ScrollSpec, SurfaceFit,
    Transition, Tx,
};

use super::data::{self, ContentType};
use super::{detail, dialogs, folders, notices, palette, rows, sheet};
use crate::state::{AppState, Boot, Page};
use crate::style::{color, font, icon, shadow as with_shadow};
use crate::ui::{menu, Fx};

/// The board window.
pub fn board_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let fx = Fx::new(s, cx);
    let window = cx.window_size();
    let mut root = el()
        .key("board")
        .w_full()
        .h_full()
        .fill(color(c::CANVAS))
        .child(
            // Which panels show, for assistive tech, agents and tests.
            el().key("panels")
                .role("status")
                .label(crate::views::panels_status(s))
                .size(0.0, 0.0),
        );
    if let Some(page) = crate::views::boot_page(s, cx) {
        return root.child(shell(s, fx, window, page.padding(24.0)));
    }
    let main = match s.page {
        Page::Board => home(s, fx, window),
        Page::Settings => crate::settings::view::settings_page(s, cx),
    };
    root = root.child(shell(s, fx, window, main));
    root = root.children(overlays(s, fx, window));
    // Every picture on screen has decoded: snapshots and tests wait for this.
    if s.ui.covers.settled() && s.thumbs.settled() {
        root = root.child(
            el().key("covers-ready")
                .pin(Some(0.0), Some(0.0), None, None)
                .size(1.0, 1.0),
        );
    }
    root
}

/// The canvas with its two floating cards. The board card stacks the top notice band, the page
/// and the bottom notice band ([`notices`]): the page takes what the bands leave.
fn shell(s: &AppState, fx: Fx, window: (f32, f32), main: El) -> El {
    let page = notices::reflow(
        col()
            .key("board-page")
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .child(main),
        fx,
    );
    let board = col()
        .key("board-card")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .radius(radius::SHELL)
        .fill(color(c::BOARD))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .clip_rounded(radius::SHELL)
        .child(notices::top_band(s, fx, window))
        .child(page)
        .child(notices::bottom_band(s, fx));
    row()
        .key("shell")
        .w_full()
        .h_full()
        .padding(space::SHELL_PADDING)
        .gap(space::SHELL_GAP)
        .child(sidebar(s, fx))
        .child(with_shadow(board, shadow::SHELL))
}

// --- Sidebar ---------------------------------------------------------------------------------------

/// A shortcut pill (⌘N, ⌘K).
fn shortcut(
    label: &str,
    fill: quickboard_theme::Rgba,
    ink_c: quickboard_theme::Rgba,
    style: quickboard_theme::typography::TextStyle,
) -> El {
    row()
        .px(sb::SHORTCUT_PAD_X)
        .py(sb::SHORTCUT_PAD_Y)
        .radius(sb::SHORTCUT_RADIUS)
        .fill(color(fill))
        .child(text(label.to_owned()).font(font(style)).color(color(ink_c)))
}

fn sidebar(s: &AppState, fx: Fx) -> El {
    let ready = s.boot == Boot::Ready;
    let logo = row()
        .key("logo")
        .window_drag()
        .px(sb::LOGO_PAD_X)
        .pb(sb::LOGO_PAD_BOTTOM)
        .gap(sb::LOGO_GAP)
        .items_center()
        .child(logo_tile())
        .child(
            text("quickboard")
                .font(font(tx::WORDMARK))
                .color(color(c::INK)),
        );

    let (ns, nstroke) = ic::NEW;
    let mut new_item = row()
        .key("new-item")
        .role("button")
        .label("New item")
        .focusable(true)
        .press_on_return()
        .w_full()
        .h(sb::NEW_H)
        .px(sb::BUTTON_PAD_X)
        .gap(sb::BUTTON_GAP)
        .items_center()
        .radius(sb::NEW_RADIUS)
        .fill(color(c::INK))
        .child(icon(Icon::Plus, ns, nstroke, c::ELEV))
        .child(
            text("New item")
                .font(font(tx::NEW_ITEM))
                .color(color(c::ELEV))
                .grow(1.0),
        )
        .child(shortcut(
            "\u{2318}N",
            quickboard_theme::Rgba::white(0.10),
            quickboard_theme::Rgba::white(0.8),
            tx::SHORTCUT,
        ))
        .on_press(|s: &mut AppState, tx: &mut Tx| s.open_new_item(tx));
    // BRD-09: the sheen sweeps across on hover. BRD-07: the button leans toward the pointer
    // (x · 0.2, y · 0.32 of its offset from the centre) on 300/18, wobbling back on leave.
    let new_w = quickboard_theme::space::SIDEBAR_WIDTH - 2.0 * sb::PAD_X;
    let hovered = s.ui.sheen_hover == Some("new-item");
    if let Some(sheen) = crate::ui::sheen::sheen(new_w, sb::NEW_RADIUS, hovered, fx, "BRD-09") {
        new_item = new_item.child(sheen);
    }
    new_item = new_item.on_hover_change(|s: &mut AppState, on: bool, _tx: &mut Tx| {
        sheen_hover(s, "new-item", on);
        if !on {
            s.ui.new_pull.set([0.0, 0.0]);
        }
    });
    if !fx.reduced {
        let pull = fx.part("BRD-07", 0);
        new_item = new_item
            .live_offset(s.ui.new_pull.smooth_with(pull.enter))
            .on_pointer_move_local(|s: &mut AppState, p: rune::PointerEvent, tx: &mut Tx| {
                s.ui.new_pull
                    .set([(p.x - p.w / 2.0) * 0.2, (p.y - p.h / 2.0) * 0.32]);
                tx.live_only();
            });
    }
    new_item = fx.press_site(
        with_shadow(new_item, shadow::INK),
        t::button::PRESS_SCALE,
        "BRD-08",
        0,
    );

    let (fs, fstroke) = ic::FIND;
    let mut find = row()
        .key("quick-find")
        .role("button")
        .label("Quick find")
        .focusable(true)
        .press_on_return()
        .w_full()
        .mt(sb::FIND_MT)
        .h(sb::FIND_H)
        .px(sb::BUTTON_PAD_X)
        .gap(sb::BUTTON_GAP)
        .items_center()
        .radius(sb::FIND_RADIUS)
        .child(icon(Icon::Zap, fs, fstroke, literal::NAV_ICON))
        .child(
            text("Quick find")
                .font(font(tx::NAV))
                .color(color(literal::NAV_TEXT))
                .grow(1.0),
        )
        .child(shortcut(
            "\u{2318}K",
            literal::SIDEBAR_BADGE,
            c::FAINT,
            tx::SHORTCUT_QUIET,
        ))
        .on_press(|s: &mut AppState, tx: &mut Tx| s.open_palette(tx));
    find = fx.press(
        fx.hover_fill_instant(find, overlay::HOVER),
        t::button::PRESS_SCALE,
    );

    let buttons = col()
        .key("sidebar-buttons")
        .px(sb::PAD_X)
        .child(new_item)
        .child(find);

    let on_board = s.page == Page::Board;
    let home_active = on_board && !s.ui.favorites && s.ui.category.is_none();
    let fav_active = on_board && s.ui.favorites;
    let fav_count = s.board.items.iter().filter(|i| i.pinned).count();
    let mut nav = col()
        .key("nav")
        .role("navigation")
        .label("Board")
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .px(sb::PAD_X)
        .pt(sb::NAV_PAD_TOP)
        .gap(sb::NAV_GAP)
        .child(
            nav_row(
                s,
                fx,
                "nav-home",
                "Home",
                Icon::House,
                None,
                home_active,
                None,
                "sb-nav",
            )
            .on_press(|s: &mut AppState| s.go_home()),
        )
        .child(
            nav_row(
                s,
                fx,
                "nav-favorites",
                "Favorites",
                Icon::Star,
                None,
                fav_active,
                (fav_count > 0).then_some(fav_count),
                "sb-nav",
            )
            .on_press(|s: &mut AppState| s.go_favorites()),
        )
        .child(
            nav_row(
                s,
                fx,
                "nav-settings",
                "Settings",
                Icon::Settings,
                None,
                s.page == Page::Settings,
                None,
                "sb-nav",
            )
            .on_press(|s: &mut AppState| s.go_settings()),
        );
    if ready {
        nav = nav.child(env_header(s, fx));
        if s.ui.env_list_open {
            nav = nav.child(env_list(s, fx));
        }
    }
    nav = nav.scroll(ScrollSpec::default());

    let card = col()
        .key("sidebar")
        .role("complementary")
        .label("Sidebar")
        .w(space::SIDEBAR_WIDTH)
        .h_full()
        .min_h(0.0)
        .radius(radius::SHELL)
        .fill(color(c::SIDEBAR))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .clip_rounded(radius::SHELL)
        .child(
            el().key("sidebar-drag")
                .h(t::shell::SIDEBAR_DRAG_STRIP)
                .w_full()
                .window_drag(),
        )
        .child(logo)
        .child(buttons)
        .child(nav)
        .child(profile_card(s, fx));
    with_shadow(card, shadow::SHELL)
}

/// The app's logo tile: the "Q" mark on white with an ink shadow.
fn logo_tile() -> El {
    static LOGO: std::sync::OnceLock<&'static rune::Icon> = std::sync::OnceLock::new();
    let logo = LOGO.get_or_init(|| {
        Box::leak(Box::new(rune::Icon::svg(
            "quickboard-logo",
            include_str!("../../../../quickboard-logo.svg"),
        )))
    });
    with_shadow(
        el().size(sb::LOGO, sb::LOGO)
            .radius(sb::LOGO_RADIUS)
            .clip_rounded(sb::LOGO_RADIUS)
            .fill(color(c::ELEV))
            .child(
                rune::icon(logo, sb::LOGO)
                    .icon_one_color()
                    .color(color(c::INK)),
            ),
        shadow::INK,
    )
}

/// A nav row: icon, label, optional count badge; the active one holds the sliding pill.
#[allow(clippy::too_many_arguments)]
fn nav_row(
    _s: &AppState,
    fx: Fx,
    key: &str,
    label: &str,
    glyph: Icon,
    tint: Option<TintName>,
    active: bool,
    badge: Option<usize>,
    pill: &str,
) -> El {
    let (size, stroke) = ic::NAV;
    let glyph_ink = match (active, tint) {
        (_, Some(t)) => t.tint().tile_ink,
        (true, None) => c::INK,
        (false, None) => literal::NAV_ICON,
    };
    let mut e = row()
        .key(key.to_owned())
        .role("link")
        .label(label.to_owned())
        .focusable(true)
        .press_on_return()
        .w_full()
        .h(sb::ROW_H)
        .px(sb::ROW_PAD_X)
        .gap(sb::ROW_GAP)
        .items_center()
        .radius(sb::ROW_RADIUS);
    // The page showing is the link's current page (`aria-current`), not a checked state: a
    // checked link reads on macOS as a checkbox-like value, and VoiceOver didn't press it.
    if active {
        e = e.current(Current::Page);
    }
    if active {
        let slide = fx.part(if pill == "sb-nav" { "BRD-12" } else { "BRD-13" }, 0);
        e = e.child(
            el().key("nav-pill")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(sb::ROW_RADIUS)
                .fill(color(ink::NAV_PILL))
                .matched(pill.to_owned())
                // Behind the label while it slides, not lifted over the window.
                .matched_in_place()
                .matched_motion(slide.enter_spring()),
        );
    } else {
        e = fx.hover_fill_instant(e, overlay::HOVER);
    }
    let style = if active { tx::NAV_ACTIVE } else { tx::NAV };
    let label_ink = if active { c::INK } else { literal::NAV_TEXT };
    e = e.child(icon(glyph, size, stroke, glyph_ink)).child(
        text(label.to_owned())
            .font(font(style))
            .color(color(label_ink))
            .grow(1.0)
            .shrink()
            .truncate(),
    );
    if let Some(n) = badge {
        e = e.child(count_badge(key, n, fx));
    }
    fx.press(e, t::button::PRESS_SCALE)
}

/// A count badge whose digits roll when the count changes (BRD-14).
fn count_badge(owner: &str, n: usize, fx: Fx) -> El {
    let roll = fx.part("BRD-14", 0);
    row()
        .key(format!("{owner}-badge"))
        .h(sb::BADGE_H)
        .min_w(sb::BADGE_MIN_W)
        .px(sb::BADGE_PAD_X)
        .justify_center()
        .items_center()
        .radius(sb::BADGE_RADIUS)
        .fill(color(literal::SIDEBAR_BADGE))
        .clip_rounded(sb::BADGE_RADIUS)
        .child(
            text(n.to_string())
                .key(format!("{owner}-count-{n}"))
                .font(font(tx::BADGE).features(crate::style::TNUM))
                .color(color(ink::BADGE_TEXT))
                .transition(Transition::roll(Edge::Top))
                .transition_motion(roll.enter, roll.exit),
        )
}

fn env_header(s: &AppState, fx: Fx) -> El {
    let (cs, cstroke) = ic::ENV_CHEVRON;
    let turn = fx.part("BRD-15", 0);
    let toggle = row()
        .key("env-toggle")
        .role("button")
        .label("Environments")
        .expanded(s.ui.env_list_open)
        .focusable(true)
        .press_on_return()
        .grow(1.0)
        .gap(sb::ENV_HEADER_GAP)
        .items_center()
        .child(
            text("ENVIRONMENTS")
                .font(font(quickboard_theme::typography::role::CAPS_LABEL))
                .color(color(c::FAINTER)),
        )
        .child(
            icon(Icon::ChevronDown, cs, cstroke, c::FAINTER)
                .rotate(if s.ui.env_list_open {
                    0.0
                } else {
                    -std::f32::consts::FRAC_PI_2
                })
                .rotate_motion(turn.enter),
        )
        .on_press(|s: &mut AppState| s.ui.env_list_open = !s.ui.env_list_open);
    let (as_, astroke) = ic::ENV_ADD;
    let add = crate::ui::button::icon_button(
        "env-add",
        "New environment",
        Icon::Plus,
        (as_, astroke),
        c::FAINTER,
        sb::ENV_ADD,
        sb::ENV_ADD_RADIUS,
    )
    .on_press(|s: &mut AppState, tx: &mut Tx| s.open_env_modal(None, tx));
    let add = fx.press(
        fx.hover_fill_instant(add, overlay::HOVER_STRONG),
        t::button::PRESS_SCALE,
    );
    row()
        .key("env-header")
        .mt(sb::ENV_HEADER_MT)
        .px(sb::ENV_HEADER_PAD_X)
        .pb(sb::ENV_HEADER_PAD_BOTTOM)
        .gap(sb::ENV_HEADER_GAP)
        .items_center()
        .child(fx.press(toggle, t::button::PRESS_SCALE))
        .child(add)
}

fn env_list(s: &AppState, fx: Fx) -> El {
    let fold = fx.part("BRD-16", 0);
    let on_board = s.page == Page::Board;
    let total = s.board.items.len();
    let mut list = col()
        .key("env-list")
        .role("list")
        .label("Environments")
        .gap(sb::NAV_GAP)
        .transition(Transition::opacity())
        .transition_motion(fold.enter, fold.exit)
        .child(
            nav_row(
                s,
                fx,
                "env-all",
                "All environments",
                Icon::LayoutGrid,
                None,
                on_board && s.ui.env.is_none(),
                (total > 0).then_some(total),
                "sb-env",
            )
            .on_press(|s: &mut AppState| s.go_env(None)),
        );
    for env in &s.board.environments {
        let count = s
            .board
            .items
            .iter()
            .filter(|i| i.environment_id == env.id)
            .count();
        let (glyph, tint) = data::env_look(s, &env.id);
        let id = env.id.clone();
        let edit_id = env.id.clone();
        let row_el = nav_row(
            s,
            fx,
            &format!("env-{}", env.name),
            &env.name,
            glyph.unwrap_or(Icon::Box),
            tint,
            on_board && s.ui.env.as_deref() == Some(env.id.as_str()),
            (count > 0).then_some(count),
            "sb-env",
        )
        .on_press(move |s: &mut AppState| s.go_env(Some(id.clone())));
        let (ms, mstroke) = ic::MANAGE;
        let manage = crate::ui::button::icon_button(
            format!("env-manage-{}", env.name),
            format!("Manage {}", env.name),
            Icon::MoreHorizontal,
            (ms, mstroke),
            literal::NAV_ICON,
            sb::MANAGE,
            sb::MANAGE_RADIUS,
        )
        .fill(color(ink::NAV_PILL))
        .pin(
            None,
            Some((sb::ROW_H - sb::MANAGE) / 2.0),
            Some(sb::MANAGE_RIGHT),
            None,
        )
        .group_opacity(0.0, 1.0)
        .on_press(move |s: &mut AppState, tx: &mut Tx| s.open_env_modal(Some(edit_id.clone()), tx));
        list = list.child(
            el().key(format!("env-row-{}", env.name))
                .hover_group()
                .child(row_el)
                .child(fx.press(manage, t::button::PRESS_SCALE)),
        );
    }
    list
}

fn profile_card(s: &AppState, fx: Fx) -> El {
    let p = &s.board.profile;
    let name = if p.name == "you" {
        "you".to_owned()
    } else {
        p.name.clone()
    };
    let status = p
        .status
        .clone()
        .filter(|x| !x.trim().is_empty())
        .unwrap_or_else(|| "Local on this Mac".into());
    let (key, _) = s.avatar_cover(super::px::AVATAR);
    let avatar = avatar(
        s.ui.covers.get(&key),
        &p.name,
        TintName::from_key(&p.tint).unwrap_or(TintName::Violet),
        sb::AVATAR,
        sb::AVATAR_RADIUS,
        tx::AVATAR_INITIAL,
        p.photo.is_some(),
    )
    .border_layout()
    .border(1.0, color(quickboard_theme::Rgba::black(0.05)));
    let (cs, cstroke) = ic::PROFILE_CHEVRON;
    let card = row()
        .key("profile-card")
        .role("button")
        .label(format!("{name}, edit profile"))
        .focusable(true)
        .press_on_return()
        .w_full()
        .px(sb::PROFILE_PAD_X)
        .py(sb::PROFILE_PAD_Y)
        .gap(sb::PROFILE_GAP)
        .items_center()
        .radius(sb::PROFILE_RADIUS)
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .child(avatar)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(
                    text(name)
                        .font(font(tx::PROFILE_NAME))
                        .color(color(c::INK))
                        .truncate(),
                )
                .child(
                    text(status)
                        .font(font(tx::PROFILE_STATUS))
                        .color(color(c::FAINT))
                        .truncate(),
                ),
        )
        .child(icon(Icon::ChevronsUpDown, cs, cstroke, ink::CHEVRON))
        .on_press(|s: &mut AppState, tx: &mut Tx| s.open_profile(tx));
    let card = fx.press(
        fx.hover_fill_instant(with_shadow(card, shadow::SM), c::INPUT_BG),
        t::button::PRESS_SCALE,
    );
    col()
        .key("profile")
        .px(sb::PAD_X)
        .pt(sb::PROFILE_PAD_TOP)
        .pb(sb::PROFILE_PAD_BOTTOM)
        .child(card)
}

/// The avatar: the photo or the generated cover from core, with the initial over a generated one.
pub fn avatar(
    image: Option<&rune::Image>,
    name: &str,
    tint: TintName,
    size: f32,
    corner: f32,
    style: quickboard_theme::typography::TextStyle,
    photo: bool,
) -> El {
    let mut e = el()
        .size(size, size)
        .radius(corner)
        .clip_rounded(corner)
        .fill(color(tint.tint().tile))
        .justify_center()
        .items_center();
    if let Some(img) = image {
        e = e.child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .pixels_fit(img.pixels(), SurfaceFit::Fill),
        );
    }
    if !photo {
        e = e.child(
            text(data::initial(name))
                .font(font(style))
                .color(color(tint.tint().tile_ink)),
        );
    }
    e
}

// --- The board (Home.tsx) ----------------------------------------------------------------------------

fn pad_x(window: (f32, f32)) -> f32 {
    if window.0 >= h::WIDE_FROM {
        h::PAD_X_WIDE
    } else {
        h::PAD_X
    }
}

/// The board's title: the greeting, the folder's name, or "Favorites".
pub fn title(s: &AppState) -> String {
    if s.ui.favorites {
        "Favorites".into()
    } else if let Some(c) = &s.ui.category {
        c.clone()
    } else {
        data::greeting(s.launch.demo_flags.hour.unwrap_or_else(data::local_hour)).into()
    }
}

fn home(s: &AppState, fx: Fx, window: (f32, f32)) -> El {
    let px = pad_x(window);
    let visible = data::visible(s);
    col()
        .key("home")
        .w_full()
        .h_full()
        .min_h(0.0)
        .child(
            el().key("board-drag")
                .h(t::shell::BOARD_DRAG_STRIP)
                .w_full()
                .window_drag(),
        )
        .child(header(s, fx, px, visible.len(), window))
        .child(body(s, fx, window, px, &visible))
}

fn header(s: &AppState, fx: Fx, px: f32, count: usize, window: (f32, f32)) -> El {
    let swap = fx.part("BRD-21", 0);
    let incoming = fx.part("BRD-21", 1);
    let title_text = title(s);
    let mut title_row = row().key("title-row").gap(h::TITLE_GAP).items_center();
    if s.ui.category.is_some() {
        let reveal = fx.part("BRD-20", 0);
        let (bs, bstroke) = ic::BACK;
        let back = crate::ui::button::icon_button(
            "back",
            "Back to folders",
            Icon::ArrowLeft,
            (bs, bstroke),
            c::MUTED,
            h::BACK,
            radius::FULL,
        )
        .transition(Transition::opacity().hold_layout())
        .transition_motion(reveal.enter, reveal.exit)
        .on_press(|s: &mut AppState| s.close_folder());
        title_row = title_row.child(fx.press(
            fx.hover_fill_instant(back, overlay::HOVER_STRONG),
            t::button::PRESS_SCALE,
        ));
    }
    title_row = title_row.child(
        text(title_text.clone())
            .key(format!(
                "board-title-{}",
                crate::board::covers::hash(&title_text)
            ))
            .role("heading")
            .label(title_text)
            .font(font(tx::TITLE))
            .color(color(c::INK))
            // A long folder name ends in "…" at the card's edge instead of running past it.
            .shrink()
            .truncate()
            .transition(Transition::blur(5.0).combined(Transition::opacity()))
            .transition_motion(incoming.enter, swap.exit)
            .enter_delay(swap.exit_duration()),
    );
    let scope = data::env_name(s).unwrap_or_else(|| "All environments".into());
    let roll = fx.part("BRD-22", 0);
    let subtitle = row()
        .key("board-subtitle")
        .label(format!(
            "{scope} · {}",
            data::plural(count, "thing", "things")
        ))
        .mt(h::SUBTITLE_MT)
        .gap(h::SUBTITLE_GAP)
        .items_center()
        .child(
            text(format!("{scope} ·"))
                .font(font(tx::SUBTITLE))
                .color(color(c::FAINT)),
        )
        .child(
            row().clip_y().child(
                text(count.to_string())
                    .key(format!("count-{count}"))
                    .font(font(tx::SUBTITLE).features(crate::style::TNUM))
                    .color(color(c::FAINT))
                    .transition(Transition::roll(Edge::Top))
                    .transition_motion(roll.enter, roll.exit),
            ),
        )
        .child(
            text(if count == 1 { "thing" } else { "things" })
                .font(font(tx::SUBTITLE))
                .color(color(c::FAINT)),
        );
    col()
        .key("board-header")
        .px(px)
        .pt(h::PAD_TOP)
        .child(title_row)
        .child(subtitle)
        .child(controls(s, fx, window))
}

fn controls(s: &AppState, fx: Fx, window: (f32, f32)) -> El {
    let placeholder = if notices::card_width(window) >= h::SEARCH_FULL_FROM {
        "Search your notes, links, files\u{2026}"
    } else {
        "Search\u{2026}"
    };
    let (ss, sstroke) = ic::SEARCH;
    let search = row()
        .key("search-box")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(h::CONTROL_H)
        .px(h::SEARCH_PAD_X)
        .gap(h::SEARCH_GAP)
        .items_center()
        .radius(h::CONTROL_RADIUS)
        .fill(color(ink::SEARCH_BG))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .child(icon(Icon::Search, ss, sstroke, c::FAINTER))
        .child(
            text_input(&s.ui.query, font(tx::SEARCH))
                .key("board-search")
                .label("Search")
                .single_line()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .h(h::CONTROL_H)
                .align_y(Align::Center)
                .color(color(c::INK))
                .caret_color(color(c::INK))
                .placeholder(placeholder, color(c::FAINTER))
                .on_edit(|s: &mut AppState| &mut s.ui.query),
        )
        .child(shortcut("\u{2318}K", c::HAIR, c::FAINT, tx::SHORTCUT_QUIET));

    let (cs, cstroke) = ic::CONTROL;
    let label = s.ui.type_filter.map_or("All types", ContentType::plural);
    let trigger = row()
        .key("type-trigger")
        .role("button")
        .label(format!("Type filter: {label}"))
        .expanded(s.ui.type_menu)
        .has_popup(HasPopup::Menu)
        .focusable(true)
        .press_on_return()
        .h(h::CONTROL_H)
        .px(h::BUTTON_PAD_X)
        .gap(h::BUTTON_GAP)
        .items_center()
        .radius(h::CONTROL_RADIUS)
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .child(icon(
            Icon::SlidersHorizontal,
            cs,
            cstroke,
            literal::NAV_ICON,
        ))
        .child(
            text(label)
                .font(font(tx::CONTROL))
                .color(color(literal::NAV_TEXT)),
        )
        .child(icon(Icon::ChevronDown, cs, cstroke, c::FAINTER))
        .on_press(|s: &mut AppState| s.ui.type_menu = !s.ui.type_menu);
    let trigger = fx.press(
        fx.hover_fill_instant(trigger, quickboard_theme::Rgba::black(0.02)),
        t::button::PRESS_SCALE,
    );

    let mut tray = row()
        .key("tray-button")
        .role("button")
        .label("Show tray")
        .help(format!("Show tray ({})", s.launch.identity.tray_label()))
        .focusable(true)
        .press_on_return()
        .h(h::CONTROL_H)
        .px(h::BUTTON_PAD_X)
        .gap(h::BUTTON_GAP)
        .items_center()
        .radius(h::CONTROL_RADIUS)
        .fill(color(c::ELEV))
        .border_layout()
        .border(1.0, color(c::BORDER))
        .child(icon(Icon::Layers, cs, cstroke, literal::NAV_ICON))
        .child(
            text("Tray")
                .font(font(tx::CONTROL))
                .color(color(literal::NAV_TEXT)),
        )
        .on_press(|s: &mut AppState| s.board_show_tray());
    if s.ui.tray_pulse == Some(true) {
        let pop = fx.part("BRD-28", 0);
        tray = tray.child(
            el().key("tray-pulse")
                .size(h::PULSE_BOX, h::PULSE_BOX)
                .pin(None, Some(h::PULSE_INSET), Some(h::PULSE_INSET), None)
                .justify_center()
                .items_center()
                .transition(
                    Transition::scale(0.5)
                        .allow_small_scale()
                        .combined(Transition::opacity()),
                )
                .transition_motion(pop.enter, pop.exit)
                .child(ping_halo(fx))
                .child(
                    el().size(h::PULSE_DOT, h::PULSE_DOT)
                        .radius(radius::FULL)
                        .fill(color(c::INK)),
                ),
        );
    }
    let tray = fx.press_site(
        fx.hover_fill_instant(tray, quickboard_theme::Rgba::black(0.02)),
        t::button::PRESS_SCALE,
        "BRD-27",
        0,
    );

    row()
        .key("controls")
        .mt(h::CONTROLS_MT)
        .mb(h::CONTROLS_MB)
        .gap(h::CONTROLS_GAP)
        .items_center()
        .child(search)
        .child(trigger)
        .child(tray)
}

/// A section label ("FOLDERS", "PINNED").
pub fn section_label(key: &str, label: &str) -> El {
    text(label.to_uppercase())
        .key(key.to_owned())
        .role("heading")
        .label(label.to_owned())
        .mb(h::SECTION_LABEL_MB)
        .font(font(tx::SECTION))
        .color(color(c::FAINTER))
}

fn body(
    s: &AppState,
    fx: Fx,
    window: (f32, f32),
    px: f32,
    visible: &[&quickboard_core::Item],
) -> El {
    let zoom = fx.part("BRD-30", 0);
    let inside = s.ui.category.is_some();
    let scale_t = if inside {
        Transition::scale_anchor(
            t::zoom::FOLDER_SCALE,
            rune::Vec2::new(s.ui.zoom_origin.0, s.ui.zoom_origin.1),
        )
        .allow_small_scale()
    } else {
        Transition::scale_anchor(
            t::zoom::HOME_SCALE,
            rune::Vec2::new(0.5, t::zoom::HOME_ORIGIN_Y),
        )
    };
    let mut view = col()
        .key(format!("view-{}", s.ui.view_gen))
        .w_full()
        .transition(
            scale_t
                .combined(Transition::blur(t::zoom::BLUR))
                .combined(Transition::opacity()),
        )
        .transition_motion(zoom.enter, zoom.exit);
    if !inside && !s.ui.favorites {
        let fs = data::folders(s);
        if !fs.is_empty() {
            view = view.child(folders::folder_section(s, fx, window, &fs));
        }
    }
    view = view.child(rows::items_content(s, fx, window, visible));
    col()
        .key("items")
        .role("region")
        .label("Items")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .px(px)
        .pb(h::BODY_PAD_BOTTOM)
        .child(view)
        .scroll(ScrollSpec::default())
}

// --- Overlays ------------------------------------------------------------------------------------------

fn overlays(s: &AppState, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let mut out = Vec::new();
    if s.ui.type_menu {
        let mut items = vec![menu::menu_item(
            "type-all",
            "All types",
            None,
            s.ui.type_filter.is_none(),
            fx,
        )
        .on_press(|s: &mut AppState| s.set_type_filter(None))];
        for t_ in ContentType::FILTER {
            items.push(
                menu::menu_item(
                    format!("type-{}", t_.key()),
                    t_.plural(),
                    Some(t_.icon()),
                    s.ui.type_filter == Some(t_),
                    fx,
                )
                .on_press(move |s: &mut AppState| s.set_type_filter(Some(t_))),
            );
        }
        out.push(menu::menu(
            "type-menu",
            "type-trigger",
            Align::End,
            items,
            fx,
            |s: &mut AppState, _| s.ui.type_menu = false,
        ));
    }
    if let Some(d) = &s.ui.detail {
        out.extend(detail::detail(s, d, fx, window));
    }
    if let Some(sh) = &s.ui.sheet {
        out.extend(sheet::sheet(s, sh, fx, window));
    }
    if let Some(m) = &s.ui.env_modal {
        out.extend(dialogs::env_modal(s, m, fx, window));
    }
    if let Some(f) = &s.ui.folder {
        out.extend(dialogs::folder_editor(s, f, fx, window));
    }
    if let Some(p) = &s.ui.profile {
        out.extend(dialogs::profile_editor(s, p, fx, window));
    }
    if let Some(p) = &s.ui.palette {
        out.extend(palette::palette(s, p, fx, window));
    }
    if let Some(c) = &s.ui.cropper {
        out.extend(dialogs::cropper(s, c, fx, window));
    }
    if let Some(c) = &s.ui.confirm {
        out.extend(dialogs::confirm(c, fx, window));
    }
    out
}

/// Whether `item` is a file a row can drag out.
pub fn draggable(item: &quickboard_core::Item) -> bool {
    item.kind == Kind::File
}

/// Hover in or out of a `.qb-shine` button (BRD-09, BRD-38).
pub fn sheen_hover(s: &mut AppState, key: &'static str, on: bool) {
    if on {
        s.ui.sheen_hover = Some(key);
    } else if s.ui.sheen_hover == Some(key) {
        s.ui.sheen_hover = None;
    }
}

/// BRD-29, Tailwind's `animate-ping` behind the Tray's first-run dot: a 25% ink disc growing to
/// twice its size and fading out by 75% of each 1 s loop. Still under reduced motion.
fn ping_halo(fx: Fx) -> El {
    let halo = el()
        .key("ping")
        .size(h::PULSE_BOX, h::PULSE_BOX)
        .pin(Some(0.0), Some(0.0), None, None)
        .radius(radius::FULL)
        .fill(color(c::INK.with_alpha(0.25)));
    if fx.reduced {
        return halo;
    }
    static BEATS: std::sync::OnceLock<&'static [rune::Beat]> = std::sync::OnceLock::new();
    let beats = BEATS.get_or_init(|| {
        let e = rune::Easing::cubic(0.0, 0.0, 0.2, 1.0);
        Box::leak(Box::new([
            rune::Beat::new(0.0),
            rune::Beat::new(0.75).scale(2.0).opacity(0.0).easing(e),
            rune::Beat::new(1.0).scale(2.0).opacity(0.0),
        ]))
    });
    halo.sequence(rune::Sequence::new(beats).repeating())
}
