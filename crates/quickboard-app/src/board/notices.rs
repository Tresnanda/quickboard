//! Banners and notices in the board card: the Accessibility banner (`AccessibilityBanner.tsx`),
//! the update banner (`UpdateBanner.tsx`) and the Tray's "N things waiting in your tray" nudge
//! ([`crate::tray::nudge`], `TrayNudge.tsx`) in the top band, centred and stacked; M1d's upgrade
//! notices (`UpgradeNotices.tsx`: what the upgrade set aside, the recovery-key nudge) in the
//! bottom band, at the right.
//!
//! v0.2.5 floated every one of them over the card (`absolute top-3`, the nudge `right-3 top-3`,
//! the upgrade notices `bottom-3 right-3`), so with all of them showing they covered each other,
//! the header and the search field. Here the bands are in the card's flow: the board's content
//! gives them room, and the content moves on the banners' own spring (BRD-02) when one arrives or
//! leaves. Banner text wraps instead of truncating; a wrapped banner keeps
//! [`b::RADIUS`] and becomes a rounded card.

use quickboard_theme::board::{self as t, banner as b, icon as ic, ink, text as tx};
use quickboard_theme::color::{self as c, overlay};
use quickboard_theme::{space, Icon, Rgba};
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

/// The board card's width in a `window`-sized main window.
pub fn card_width(window: (f32, f32)) -> f32 {
    window.0 - 2.0 * space::SHELL_PADDING - space::SIDEBAR_WIDTH - space::SHELL_GAP
}

/// How the board's content follows the bands: on the banners' own spring (BRD-02). Window
/// resizes and Reduce Motion land at once (`frame_motion`).
pub fn reflow(e: El, fx: Fx) -> El {
    e.frame_motion(fx.part("BRD-02", 0).enter)
}

/// The top band: the banners, then the Tray's nudge (M4), centred and stacked. Always in the
/// tree, empty and zero tall when nothing shows, so the content's move is animated both ways.
pub fn top_band(s: &AppState, fx: Fx, window: (f32, f32)) -> El {
    let band_w = card_width(window) - 2.0 * b::INSET;
    let mut notices = Vec::new();
    if !s.ui.ax_granted && !s.ui.ax_dismissed {
        notices.push(ax_banner(s, fx, band_w));
    }
    if s.ui.update != Update::Idle && !s.ui.update_dismissed {
        notices.push(update_banner(&s.ui.update, fx));
    }
    if let Some(nudge) = crate::tray::nudge::nudge(s, fx.motion, band_w) {
        notices.push(nudge);
    }
    band("top-notices", !notices.is_empty(), fx)
        .pt(if notices.is_empty() { 0.0 } else { b::INSET })
        .items_center()
        .children(notices)
}

/// The bottom band: what the upgrade set aside, and the recovery-key nudge, at the right.
pub fn bottom_band(s: &AppState, fx: Fx) -> El {
    let mut notices = Vec::new();
    if let Some(q) = &s.ui.quarantine {
        notices.push(quarantine(q.count, q.folder.clone(), fx));
    }
    if recovery_nudge(s) {
        notices.push(recovery(fx));
    }
    band("bottom-notices", !notices.is_empty(), fx)
        .pt(if notices.is_empty() {
            0.0
        } else {
            b::NOTICE_GAP
        })
        .pb(if notices.is_empty() { 0.0 } else { b::INSET })
        .items_end()
        .children(notices)
}

fn band(key: &str, any: bool, fx: Fx) -> El {
    let e = col()
        .key(key.to_owned())
        .role("group")
        .label(if key == "top-notices" {
            "Notices"
        } else {
            "Upgrade notices"
        })
        .w_full()
        .px(b::INSET)
        .gap(b::STACK_GAP);
    // Empty space between the notices still moves the window, like the strip it replaces.
    let e = if any { e.window_drag() } else { e };
    reflow(e, fx)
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
        .max_w_full()
        .min_h(b::LINE_H)
        .pl(b::PAD_LEFT)
        .pr(b::PAD_RIGHT)
        .py(b::PAD_Y)
        .gap(b::GAP)
        .items_center()
        .radius(b::RADIUS)
        .fill(color(fill))
        .border_layout()
        .border(1.0, color(border))
        .clip_rounded(b::RADIUS)
}

/// A banner's message: wraps onto more lines rather than cutting off.
fn banner_text(message: impl Into<String>, ink_c: Rgba) -> El {
    text(message.into())
        .wrap()
        .shrink()
        .font(font(tx::BANNER))
        .color(color(ink_c))
}

/// The Accessibility banner's message, naming this build's Summon hotkey.
pub fn ax_message(s: &AppState) -> String {
    format!(
        "Turn on Accessibility so {} can paste at your cursor",
        s.launch.identity.summon_label()
    )
}

/// `message` as it shows in a banner with `chrome` points of padding and buttons in a `band`
/// wide: one line when it fits, else broken at the space nearest its middle, so the second line
/// isn't one orphaned word. Narrower still, each half wraps on its own.
pub fn balance(message: &str, band: f32, chrome: f32) -> String {
    let chars = message.chars().count();
    if chrome + chars as f32 * b::CHAR_W <= band {
        return message.to_owned();
    }
    let middle = chars / 2;
    let split = message
        .char_indices()
        .enumerate()
        .filter(|(_, (_, ch))| *ch == ' ')
        // On a tie, the later space: the longer line comes first.
        .min_by_key(|(n, _)| (n.abs_diff(middle), std::cmp::Reverse(*n)))
        .map(|(_, (byte, _))| byte);
    match split {
        Some(at) => format!("{}\n{}", &message[..at], &message[at + 1..]),
        None => message.to_owned(),
    }
}

fn ax_banner(s: &AppState, fx: Fx, band_w: f32) -> El {
    let (bs, bstroke) = ic::BANNER;
    let message = ax_message(s);
    let shown = balance(&message, band_w, b::AX_CHROME_W);
    let e = banner_shell("ax-banner", &message, ink::AX_BORDER, ink::AX_BG)
        .child(icon(Icon::Zap, bs, bstroke, ink::AX_ICON))
        .child(banner_text(shown, ink::AX_TEXT))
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
        .child(banner_text(message, Rgba::hex(0x2f5c43)));
    if matches!(u, Update::Available(_)) {
        e = e.child(
            pill_button(
                "update-install",
                "Update now",
                quickboard_theme::radius::FULL,
                fx,
            )
            .on_press(|s: &mut AppState| s.install_update()),
        );
    }
    if !matches!(u, Update::Downloading(..) | Update::Ready) {
        e = e.child(dismiss("update-dismiss", ink::UPDATE_DISMISS, fx, |s| {
            s.ui.update_dismissed = true
        }));
    }
    enter(with_shadow(e, t::BANNER), fx, "BRD-04")
}

fn notice_shell(key: &str, label: &str) -> El {
    row()
        .key(key.to_owned())
        .role("status")
        .label(label.to_owned())
        .max_w_full()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_banner_that_fits_stays_on_one_line() {
        let m = "Turn on Accessibility so \u{2325}Space can paste at your cursor";
        assert_eq!(balance(m, 1000.0, b::AX_CHROME_W), m);
    }

    #[test]
    fn a_banner_that_wraps_breaks_near_its_middle() {
        let m = "Turn on Accessibility so \u{2303}\u{2325}Space can paste at your cursor";
        assert_eq!(
            balance(m, 526.0, b::AX_CHROME_W),
            "Turn on Accessibility so \u{2303}\u{2325}Space\ncan paste at your cursor"
        );
        assert_eq!(balance("Unbroken", 10.0, 0.0), "Unbroken");
    }
}
