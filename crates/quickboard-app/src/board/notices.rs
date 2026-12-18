//! Banners and notices over the board card: the Accessibility banner (`AccessibilityBanner.tsx`)
//! and the update banner (`UpdateBanner.tsx`) at the top, centred; the Tray's "N things waiting
//! in your tray" nudge ([`crate::tray::nudge`], `TrayNudge.tsx`), also centred under them (the
//! reference sat it off to the right, over the banners: a bug we don't copy); and M1d's upgrade
//! notices (`UpgradeNotices.tsx`) at the bottom right: what the
//! upgrade set aside, and the recovery-key nudge.

use quickboard_theme::board::{self as t, banner as b, icon as ic, ink, text as tx};
use quickboard_theme::color::{self as c, overlay};
use quickboard_theme::{Icon, Rgba};
use rune::{col, el, row, text, El, Transition, Tx};

use super::Update;
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};
use crate::ui::button::icon_button;
use crate::ui::Fx;

/// Whether the recovery-key nudge shows: onboarded, not dismissed, and no saved key.
pub fn recovery_nudge(s: &AppState) -> bool {
    let f = &s.board.flags;
    f.onboarded && !f.recovery_nudged && !s.board.recovery.saved
}

/// Every notice that shows now, as layers over the board card.
pub fn board_notices(s: &AppState, fx: Fx, window: (f32, f32)) -> Vec<El> {
    let mut out = Vec::new();
    let mut top = col()
        .key("top-notices")
        .pin(Some(0.0), Some(b::INSET), Some(0.0), None)
        .gap(8.0)
        .items_center();
    let mut any_top = false;
    if !s.ui.ax_granted && !s.ui.ax_dismissed {
        top = top.child(ax_banner(fx));
        any_top = true;
    }
    if s.ui.update != Update::Idle && !s.ui.update_dismissed {
        top = top.child(update_banner(&s.ui.update, fx));
        any_top = true;
    }
    // The Tray's own pill (M4), under the banners.
    if let Some(nudge) = crate::tray::nudge::nudge(s, fx.motion, window.0) {
        top = top.child(nudge);
        any_top = true;
    }
    if any_top {
        out.push(top);
    }
    let mut bottom = col()
        .key("bottom-notices")
        .pin(None, None, Some(b::INSET), Some(b::INSET))
        .gap(b::NOTICE_GAP)
        .items_end();
    let mut any_bottom = false;
    if let Some(q) = &s.ui.quarantine {
        bottom = bottom.child(quarantine(q.count, q.folder.clone(), fx));
        any_bottom = true;
    }
    if recovery_nudge(s) {
        bottom = bottom.child(recovery(fx));
        any_bottom = true;
    }
    if any_bottom {
        out.push(bottom);
    }
    out
}

fn enter(e: El, fx: Fx, site: &str) -> El {
    let m = fx.part(site, 0);
    e.transition(
        Transition::scale(b::ENTER_SCALE)
            .combined(Transition::offset(0.0, b::ENTER_Y))
            .combined(Transition::opacity()),
    )
    .transition_motion(m.enter, m.exit)
}

fn dismiss(key: &str, ink_c: Rgba, fx: Fx, on: impl Fn(&mut AppState) + 'static) -> El {
    let (ds, dstroke) = ic::DISMISS;
    let e = icon_button(
        key.to_owned(),
        "Dismiss",
        Icon::X,
        (ds, dstroke),
        ink_c,
        b::DISMISS,
        quickboard_theme::radius::FULL,
    )
    .on_press(on);
    fx.press(fx.hover_fill_instant(e, Rgba::black(0.05)), 0.9)
}

fn pill_button(key: &str, label: &str, radius: f32, fx: Fx) -> El {
    let e = row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .focusable(true)
        .press_on_return()
        .px(b::BUTTON_PAD_X)
        .py(b::BUTTON_PAD_Y)
        .radius(radius)
        .fill(color(c::INK))
        .child(
            text(label.to_owned())
                .font(font(tx::BANNER_BUTTON))
                .color(color(c::ELEV)),
        );
    fx.press(e, t::button::PRESS_SCALE)
}

fn banner_shell(key: &str, label: &str, border: Rgba, fill: Rgba) -> El {
    row()
        .key(key.to_owned())
        .role("status")
        .label(label.to_owned())
        .max_w_frac(b::MAX_W)
        .pl(b::PAD_LEFT)
        .pr(b::PAD_RIGHT)
        .py(b::PAD_Y)
        .gap(b::GAP)
        .items_center()
        .radius(quickboard_theme::radius::FULL)
        .fill(color(fill))
        .border_layout()
        .border(1.0, color(border))
        .clip_rounded(quickboard_theme::radius::FULL)
}

fn ax_banner(fx: Fx) -> El {
    let (bs, bstroke) = ic::BANNER;
    let message = "Turn on Accessibility so \u{2325}Space can paste at your cursor";
    let e = banner_shell("ax-banner", message, ink::AX_BORDER, ink::AX_BG)
        .child(icon(Icon::Zap, bs, bstroke, ink::AX_ICON))
        .child(
            text(message)
                .shrink()
                .truncate()
                .font(font(tx::BANNER))
                .color(color(ink::AX_TEXT)),
        )
        .child(
            pill_button(
                "ax-open",
                "Open Settings",
                quickboard_theme::radius::FULL,
                fx,
            )
            .on_press(|s: &mut AppState| s.open_accessibility_settings()),
        )
        .child(dismiss("ax-dismiss", ink::AX_DISMISS, fx, |s| {
            s.ui.ax_dismissed = true
        }));
    enter(with_shadow(e, t::BANNER), fx, "BRD-02")
}

fn update_banner(u: &Update, fx: Fx) -> El {
    let (bs, bstroke) = ic::BANNER;
    let message = match u {
        Update::RestartRequired => "Update installed \u{2014} quit & reopen to finish".to_owned(),
        Update::Ready => "Restarting into the new version\u{2026}".to_owned(),
        Update::Downloading(v, p) => {
            format!("Updating to {v}\u{2026} {}%", (p * 100.0).round() as i32)
        }
        Update::Available(v) => format!("Version {v} is ready"),
        Update::Idle => String::new(),
    };
    let progress = match u {
        Update::Downloading(_, p) => Some(*p),
        _ => None,
    };
    let mut e = banner_shell(
        "update-banner",
        &message,
        Rgba::hex(0xbcd8c6),
        Rgba::hex(0xeef7f1),
    );
    if let Some(p) = progress {
        e = e.child(
            el().key("update-progress")
                .pin(Some(0.0), Some(0.0), None, Some(0.0))
                .w_frac(p.clamp(0.0, 1.0))
                .fill(color(ink::UPDATE_PROGRESS)),
        );
    }
    e = e
        .child(icon(Icon::ArrowUpCircle, bs, bstroke, Rgba::hex(0x3f7a57)))
        .child(
            text(message)
                .shrink()
                .truncate()
                .font(font(tx::BANNER))
                .color(color(Rgba::hex(0x2f5c43))),
        );
    if matches!(u, Update::Available(_)) {
        e = e.child(
            pill_button(
                "update-install",
                "Update now",
                quickboard_theme::radius::FULL,
                fx,
            )
            .on_press(|s: &mut AppState| {
                s.ui.update = Update::Downloading(update_version(&s.ui.update), 0.0)
            }),
        );
    }
    if !matches!(u, Update::Downloading(..) | Update::Ready) {
        e = e.child(dismiss("update-dismiss", ink::UPDATE_DISMISS, fx, |s| {
            s.ui.update_dismissed = true
        }));
    }
    enter(with_shadow(e, t::BANNER), fx, "BRD-04")
}

fn update_version(u: &Update) -> String {
    match u {
        Update::Available(v) | Update::Downloading(v, _) => v.clone(),
        _ => String::new(),
    }
}

fn notice_shell(key: &str, label: &str) -> El {
    row()
        .key(key.to_owned())
        .role("status")
        .label(label.to_owned())
        .pl(b::NUDGE_PAD_LEFT)
        .pr(b::PAD_RIGHT)
        .py(b::PAD_Y)
        .gap(b::NOTICE_GAP)
        .items_center()
        .radius(b::NOTICE_RADIUS)
        .fill(color(Rgba::white(0.9)))
        .border_layout()
        .border(1.0, color(Rgba::black(0.06)))
        .backdrop_blur(12.0)
}

fn quarantine(count: u32, folder: String, fx: Fx) -> El {
    let (bs, bstroke) = ic::BANNER;
    let message = if count == 1 {
        "1 item couldn't be read during the upgrade and was set aside".to_owned()
    } else {
        format!("{count} items couldn't be read during the upgrade and were set aside")
    };
    let (ns, nstroke) = ic::NOTICE_BUTTON;
    let show = fx
        .press(
            fx.hover_fill_instant(
                row()
                    .key("quarantine-show")
                    .role("button")
                    .label("Show in Finder")
                    .focusable(true)
                    .press_on_return()
                    .px(b::QUIET_PAD_X)
                    .py(b::BUTTON_PAD_Y)
                    .gap(4.0)
                    .items_center()
                    .radius(b::QUIET_RADIUS)
                    .child(icon(Icon::FolderSearch, ns, nstroke, c::MUTED))
                    .child(
                        text("Show in Finder")
                            .font(font(tx::BANNER_QUIET))
                            .color(color(c::MUTED)),
                    ),
                overlay::HOVER_STRONG,
            ),
            t::button::PRESS_SCALE,
        )
        .on_press(move |_s: &mut AppState, tx: &mut Tx| {
            let _ = tx.reveal_path(std::path::PathBuf::from(&folder));
        });
    let e = notice_shell("quarantine-notice", &message)
        .child(icon(Icon::TriangleAlert, bs, bstroke, ink::WARNING))
        .child(
            text(message)
                .wrap()
                .shrink()
                .pr(4.0)
                .font(font(tx::BANNER))
                .color(color(c::INK)),
        )
        .child(show)
        .child(dismiss("quarantine-dismiss", c::FAINT, fx, |s| {
            s.ui.quarantine = None
        }));
    enter(with_shadow(e, t::NOTICE), fx, "BRD-02")
}

fn recovery(fx: Fx) -> El {
    let (bs, bstroke) = ic::BANNER;
    let message = "Save a recovery key so you can always unlock your data";
    let e = notice_shell("recovery-nudge", message)
        .child(icon(Icon::KeyRound, bs, bstroke, c::MUTED))
        .child(
            text(message)
                .wrap()
                .shrink()
                .pr(4.0)
                .font(font(tx::BANNER))
                .color(color(c::INK)),
        )
        .child(
            pill_button("recovery-save", "Save key", b::NUDGE_BUTTON_RADIUS, fx).on_press(
                |s: &mut AppState| {
                    s.recovery_nudged();
                    s.go_settings();
                },
            ),
        )
        .child(dismiss("recovery-dismiss", c::FAINT, fx, |s| {
            s.recovery_nudged()
        }));
    enter(with_shadow(e, t::NOTICE), fx, "BRD-02")
}

impl AppState {
    /// The Accessibility banner's "Open Settings" (System Settings › Privacy › Accessibility).
    pub fn open_accessibility_settings(&mut self) {
        crate::platform::open_accessibility_settings();
    }
}
