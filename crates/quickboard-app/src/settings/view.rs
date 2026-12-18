//! The Settings page (SET-01 to SET-14) and its overlays: the recovery key dialog, the confirm
//! dialog and toasts.
//!
//! Keys tests and agents use: `settings-scroll`, `profile-card`, `stat-items`, `stat-files`,
//! `stat-confidential`, switches `confirm-delete`, `launch-at-login`, `reduce-motion`,
//! `tactile-sounds`, `clipboard-history`, `lock-on-blur`; segmented `density-<v>` and
//! `auto-hide-<seconds>`; `launch-env` (+ `launch-env-option-<name>`, `""` for All);
//! `recovery-key`, `export`, `import`, `clear`, `check-updates`, `replay-onboarding`; the dialogs'
//! `key-dialog`, `key-code`, `key-saved`, `key-done`, `key-later`, `confirm-ok`, `confirm-cancel`.

use std::cell::RefCell;
use std::rc::Rc;

use quickboard_core::covers::{self, CoverSource, CoverSpec, CoverStyle};
use quickboard_core::{Density, Kind};
use quickboard_theme::color::{self as c, literal, overlay};
use quickboard_theme::settings::{self as t, key_dialog as kd, text as tx_};
use quickboard_theme::tint::TintName;
use quickboard_theme::{radius, shadow, space, Icon};
use rune::{col, el, row, text, Anim, Beat, Cx, Easing, El, ScrollSpec, Sequence, Transition, Tx};

use super::kit::{self, handler, Feel, Look, Site};
use super::updates::UpdateState;
use super::{Phase, Setting};
use crate::motion::Motion;
use crate::state::AppState;
use crate::style::{color, font, icon, shadow as with_shadow};

/// The recovery key row's key (the upgrade nudge scrolls to it).
pub const RECOVERY_ROW: &str = "row-recovery-key";

/// Settings in a stand-in shell (canvas, an empty sidebar card, the main card) at the board's
/// geometry, until M5's shell mounts [`settings_page`] itself.
pub fn settings_window(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let sidebar = with_shadow(
        el().key("sidebar-placeholder")
            .w(space::SIDEBAR_WIDTH)
            .h_full()
            .radius(radius::SHELL)
            .fill(color(c::SIDEBAR))
            .border(1.0, color(c::BORDER))
            .border_layout(),
        shadow::SHELL,
    );
    let main = with_shadow(
        col()
            .key("main-card")
            .grow(1.0)
            .h_full()
            .min_w(0.0)
            .radius(radius::SHELL)
            .fill(color(c::BOARD))
            .border(1.0, color(c::BORDER))
            .border_layout()
            .clip_rounded(radius::SHELL)
            .child(settings_page(s, cx)),
        shadow::SHELL,
    );
    row()
        .key("board")
        .w_full()
        .h_full()
        .padding(space::SHELL_PADDING)
        .gap(space::SHELL_GAP)
        .fill(color(c::CANVAS))
        .child(sidebar)
        .child(main)
}

/// The Settings page, scrolling, for the main card.
pub fn settings_page(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let Feel { motion, reduced } = Feel::of(s, cx);
    let v = View { s, motion, reduced };
    let content = col()
        .key("settings")
        .px(t::PAGE_PAD_X)
        .pt(t::PAGE_PAD_TOP)
        .pb(t::PAGE_PAD_BOTTOM)
        .child(
            text("Settings")
                .key("settings-title")
                .role("heading")
                .font(font(tx_::TITLE))
                .color(color(c::INK)),
        )
        .child(
            text("Everything stays local on this Mac.")
                .mt(t::SUBTITLE_GAP)
                .font(font(tx_::SMALL))
                .color(color(c::FAINT)),
        )
        .child(v.profile())
        .child(v.stats())
        .child(v.behavior())
        .child(v.appearance())
        .child(v.security())
        .child(v.data())
        .child(v.updates())
        .child(v.about());
    col()
        .key("settings-page")
        .w_full()
        .h_full()
        .child(el().key("drag-strip").h(t::DRAG_STRIP).window_drag())
        .child(
            content
                .scroll(ScrollSpec::default())
                .key("settings-scroll")
                .grow(1.0)
                .min_h(0.0),
        )
}

/// What Settings puts over the whole window: the recovery key dialog, the confirm dialog and
/// toasts.
pub fn settings_overlays(s: &AppState, cx: &mut Cx<AppState>) -> Vec<El> {
    let feel = Feel::of(s, cx);
    let motion = feel.motion;
    let mut out = Vec::new();
    if let Some(code) = &s.settings_ui.key.code {
        out.push(key_dialog(s, code, feel));
    }
    if let Some(req) = &s.settings_ui.confirm {
        out.push(kit::confirm_dialog(req, feel));
    }
    if !s.settings_ui.toasts.is_empty() {
        out.push(kit::toasts(&s.settings_ui.toasts, motion));
    }
    out
}

struct View<'a> {
    s: &'a AppState,
    motion: Motion,
    reduced: bool,
}

/// A row: label and hint on the left, the control on the right.
fn setting_row(key: &str, label: &str, hint: Option<&str>, control: El) -> El {
    let mut words = col().grow(1.0).shrink().min_w(0.0).child(
        text(label.to_owned())
            .font(font(tx_::LABEL))
            .color(color(c::INK))
            .wrap(),
    );
    if let Some(h) = hint {
        words = words.child(
            text(h.to_owned())
                .key(format!("{key}-hint"))
                .mt(t::HINT_GAP)
                .font(font(tx_::SMALL))
                .color(color(c::FAINT))
                .wrap(),
        );
    }
    row()
        .key(key.to_owned())
        .px(t::ROW_PAD_X)
        .py(t::ROW_PAD_Y)
        .gap(t::ROW_GAP)
        .items_center()
        .child(words)
        .child(control)
}

/// A titled card of rows with hairlines between them.
fn section(key: &str, title: &str, rows: Vec<El>) -> El {
    let mut card = col()
        .key(format!("{key}-card"))
        .radius(radius::CARD)
        .fill(color(c::BOARD))
        .border(1.0, color(c::HAIR))
        .border_layout();
    for (i, r) in rows.into_iter().enumerate() {
        card = card.child(if i == 0 {
            r
        } else {
            r.border_sides([1.0, 0.0, 0.0, 0.0], color(c::HAIR))
                .border_layout()
        });
    }
    col()
        .key(key.to_owned())
        .role("group")
        .label(title.to_owned())
        .mt(t::SECTION_TOP)
        .max_w(t::MAX_W)
        .child(
            text(title.to_uppercase())
                .mb(t::SECTION_TITLE_GAP)
                .px(t::SECTION_TITLE_PAD_X)
                .font(font(tx_::SECTION))
                .color(color(c::FAINTER)),
        )
        .child(with_shadow(card, shadow::SM))
}

/// The refresh glyph turning once a second (SET-12); still under reduced motion.
fn spinner(size: f32, stroke: f32, ink: quickboard_theme::Rgba) -> El {
    const TURN: &[Beat] = &[
        Beat::new(0.0).rotate(0.0),
        Beat::new(1.0)
            .rotate(std::f32::consts::TAU)
            .easing(Easing::LINEAR),
    ];
    icon(Icon::RefreshCw, size, stroke, ink).sequence(Sequence::new(TURN).repeating())
}

impl View<'_> {
    fn feel(&self) -> Feel {
        Feel {
            motion: self.motion,
            reduced: self.reduced,
        }
    }

    fn toggle(&self, key: &str, label: &str, on: bool, set: fn(bool) -> Setting) -> El {
        kit::switch(
            key,
            label,
            on,
            t::switch::ON,
            Site::Settings,
            self.feel(),
            handler(move |s, _| s.set_setting(set(!on))),
        )
    }

    // --- Profile and stats (SET-01, SET-02) ------------------------------------------------

    fn profile(&self) -> El {
        let p = &self.s.board.profile;
        let name = if p.name.trim().is_empty() {
            "you".to_owned()
        } else {
            p.name.clone()
        };
        let status = p
            .status
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Local on this Mac".into());
        let card = row()
            .key("profile-card")
            .role("button")
            .label(format!("Profile: {name}. Edit"))
            .mt(t::PROFILE_TOP)
            .max_w(t::MAX_W)
            .w_full()
            .padding(t::PROFILE_PAD)
            .gap(t::PROFILE_GAP)
            .items_center()
            .radius(radius::CARD)
            .fill(color(c::BOARD))
            .border(1.0, color(c::HAIR))
            .border_layout()
            .hover_fill(color(t::PROFILE_HOVER))
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .keyboard_focus_only()
            .child(avatar(p))
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .child(
                        text(name)
                            .font(font(tx_::NAME))
                            .color(color(c::INK))
                            .truncate(),
                    )
                    .child(
                        text(status)
                            .font(font(tx_::SMALL))
                            .color(color(c::FAINT))
                            .truncate(),
                    ),
            )
            .child(text("Edit").font(font(tx_::BUTTON)).color(color(c::MUTED)))
            .on_press(|s: &mut AppState| s.settings_ui.profile_editor_requested = true);
        kit::pressable(
            with_shadow(card, shadow::SM),
            "SET-01",
            1,
            0.96,
            self.feel(),
        )
    }

    fn stats(&self) -> El {
        let items = &self.s.board.items;
        let files = items.iter().filter(|i| i.kind == Kind::File).count();
        let confidential = items.iter().filter(|i| i.confidential).count();
        row()
            .key("stats")
            .mt(t::STATS_TOP)
            .max_w(t::MAX_W)
            .w_full()
            .gap(t::STATS_GAP)
            .child(self.stat("stat-items", "Items", items.len()))
            .child(self.stat("stat-files", "Files", files))
            .child(self.stat("stat-confidential", "Confidential", confidential))
    }

    fn stat(&self, key: &str, label: &str, value: usize) -> El {
        let tile = col()
            .key(key.to_owned())
            .role("group")
            .label(format!("{label}: {value}"))
            .grow(1.0)
            .flex_basis(0.0)
            .padding(t::STAT_PAD)
            .radius(radius::CARD)
            .fill(color(c::BOARD))
            .border(1.0, color(c::HAIR))
            .border_layout()
            .child(rolling_number(&value.to_string(), self.motion))
            .child(
                text(label.to_owned())
                    .mt(t::SUBTITLE_GAP)
                    .font(font(tx_::SMALL))
                    .color(color(c::FAINT)),
            );
        with_shadow(tile, shadow::SM)
    }

    // --- Sections ----------------------------------------------------------------------------

    fn behavior(&self) -> El {
        let st = &self.s.board.settings;
        let mut options = vec![(String::new(), "All environments".to_owned())];
        options.extend(
            self.s
                .board
                .environments
                .iter()
                .map(|e| (e.name.clone(), e.name.clone())),
        );
        let value = st.default_environment.clone().unwrap_or_default();
        let select = kit::select(
            "launch-env",
            "Launch environment",
            &options,
            &value,
            self.s.settings_ui.env_menu_open,
            self.feel(),
            handler(|s, _| s.settings_ui.env_menu_open = !s.settings_ui.env_menu_open),
            Rc::new(|s: &mut AppState, v: &str, tx: &mut Tx| {
                s.settings_ui.env_menu_open = false;
                let v = (!v.is_empty()).then(|| v.to_owned());
                s.set_setting(Setting::DefaultEnvironment(v));
                tx.focus("launch-env", false);
            }),
        );
        let login = self.s.launch_at_login.unwrap_or(false);
        let login_switch = kit::switch(
            "launch-at-login",
            "Launch at login",
            login,
            t::switch::ON,
            Site::Settings,
            self.feel(),
            handler(move |s, _| s.settings_set_login_item(!login)),
        );
        section(
            "behavior",
            "Behavior",
            vec![
                setting_row(
                    "row-confirm-delete",
                    "Confirm before deleting",
                    Some("Ask before removing an item or folder."),
                    self.toggle(
                        "confirm-delete",
                        "Confirm before deleting",
                        st.confirm_delete,
                        Setting::ConfirmDelete,
                    ),
                ),
                setting_row(
                    "row-launch-env",
                    "Launch environment",
                    Some("Which environment is active when the app opens."),
                    select,
                ),
                setting_row(
                    "row-launch-at-login",
                    "Launch at login",
                    Some(
                        "Run quietly in the background so \u{2325}Space works without opening \
                         the app.",
                    ),
                    login_switch,
                ),
            ],
        )
    }

    fn appearance(&self) -> El {
        let st = &self.s.board.settings;
        let density = match st.density {
            Density::Comfortable => "comfortable",
            Density::Compact => "compact",
        };
        let seg = kit::segmented(
            "density",
            "Density",
            &[("comfortable", "Comfortable"), ("compact", "Compact")],
            density,
            self.feel(),
            Rc::new(|s: &mut AppState, v: &str| {
                let d = if v == "compact" {
                    Density::Compact
                } else {
                    Density::Comfortable
                };
                s.set_setting(Setting::Density(d));
            }),
        );
        section(
            "appearance",
            "Appearance & motion",
            vec![
                setting_row(
                    "row-density",
                    "Density",
                    Some("How tightly the board packs."),
                    seg,
                ),
                setting_row(
                    "row-reduce-motion",
                    "Reduce motion",
                    Some("Minimise animations across the app."),
                    self.toggle(
                        "reduce-motion",
                        "Reduce motion",
                        st.reduce_motion,
                        Setting::ReduceMotion,
                    ),
                ),
                setting_row(
                    "row-tactile-sounds",
                    "Tactile sounds",
                    Some("Subtle clicks when you summon, paste, and save."),
                    self.toggle(
                        "tactile-sounds",
                        "Tactile sounds",
                        st.sound_effects,
                        Setting::SoundEffects,
                    ),
                ),
                setting_row(
                    "row-clipboard-history",
                    "Clipboard history",
                    Some(
                        "Keep a rolling history of what you copy in the tray's Clipboard lane. \
                         Password-manager copies are skipped.",
                    ),
                    self.toggle(
                        "clipboard-history",
                        "Clipboard history",
                        st.clipboard_history,
                        Setting::ClipboardHistory,
                    ),
                ),
            ],
        )
    }

    fn security(&self) -> El {
        let st = &self.s.board.settings;
        let secs = st.auto_hide_seconds.to_string();
        let seg = kit::segmented(
            "auto-hide",
            "Auto-hide secrets",
            &[("15", "15s"), ("30", "30s"), ("60", "1m"), ("300", "5m")],
            &secs,
            self.feel(),
            Rc::new(|s: &mut AppState, v: &str| {
                if let Ok(n) = v.parse() {
                    s.set_setting(Setting::AutoHideSeconds(n));
                }
            }),
        );
        let (is, istroke) = t::icon::INFO;
        let info = row()
            .key("row-encrypted")
            .px(t::ROW_PAD_X)
            .py(t::ROW_PAD_Y)
            .gap(t::INFO_GAP)
            .items_center()
            .child(
                row()
                    .size(t::INFO_CHIP, t::INFO_CHIP)
                    .radius(t::INFO_CHIP_RADIUS)
                    .fill(color(t::tone::INFO_CHIP))
                    .justify_center()
                    .items_center()
                    .child(icon(Icon::ShieldCheck, is, istroke, literal::SUCCESS_INK)),
            )
            .child(
                text("Confidential items are encrypted at rest and unlock with Touch ID.")
                    .font(font(tx_::SMALL))
                    .color(color(c::MUTED))
                    .wrap()
                    .shrink(),
            );
        section(
            "security",
            "Security",
            vec![
                setting_row(
                    "row-auto-hide",
                    "Auto-hide secrets",
                    Some("How long a revealed value stays visible."),
                    seg,
                ),
                setting_row(
                    "row-lock-on-blur",
                    "Lock on focus loss",
                    Some("Hide revealed secrets when the app loses focus."),
                    self.toggle(
                        "lock-on-blur",
                        "Lock on focus loss",
                        st.lock_on_blur,
                        Setting::LockOnBlur,
                    ),
                ),
                self.recovery_row(),
                info,
            ],
        )
    }

    /// Settings → Security → Recovery key (M1d): Create… / Replace…, and the status line.
    fn recovery_row(&self) -> El {
        let status = &self.s.board.recovery;
        let k = &self.s.settings_ui.key;
        let hint = recovery_hint(status);
        let look = if status.saved { Look::Plain } else { Look::Ink };
        let ink = kit::ink(look);
        let (is, istroke) = t::icon::SMALL;
        let lead = if k.working {
            spinner(is, istroke, ink)
        } else {
            icon(Icon::KeyRound, is, istroke, ink)
        };
        let label = if k.working {
            "Working…"
        } else if status.created {
            "Replace…"
        } else {
            "Create…"
        };
        let button = kit::button(
            "recovery-key",
            look,
            Some(lead),
            kit::button_text(label, look),
            k.working,
            self.feel(),
            handler(|s, _| s.settings_recovery_key()),
        )
        .label(format!("{label} recovery key"));
        let lit = self.s.settings_ui.highlight_until.is_some();
        setting_row(RECOVERY_ROW, "Recovery key", Some(&hint), button)
            .fill(color(if lit {
                t::tone::HIGHLIGHT
            } else {
                t::tone::HIGHLIGHT.with_alpha(0.0)
            }))
            .motion(rune::Spring::new(t::HIGHLIGHT_FADE as f32, 0.0))
    }

    fn data(&self) -> El {
        let busy = self.s.settings_ui.clearing;
        let export = self.backup_button("export", &self.s.settings_ui.export, busy);
        let import = self.backup_button("import", &self.s.settings_ui.import, busy);
        let (is, istroke) = t::icon::BUTTON;
        let none = self.s.board.items.is_empty();
        let clear = kit::button(
            "clear",
            Look::Danger,
            Some(icon(Icon::Trash2, is, istroke, literal::DANGER)),
            kit::button_text("Clear…", Look::Danger),
            busy || none,
            self.feel(),
            handler(|s, _| s.settings_clear()),
        )
        .label("Clear all data…");
        section(
            "data",
            "Data & backup",
            vec![
                setting_row(
                    "row-export",
                    "Export text items",
                    Some("Save a JSON file. Files and confidential items aren't included."),
                    export,
                ),
                setting_row(
                    "row-import",
                    "Import backup",
                    Some(
                        "Recreate text items from a backup file. Existing duplicates are \
                         skipped.",
                    ),
                    import,
                ),
                setting_row(
                    "row-clear",
                    "Clear all data",
                    Some("Permanently delete every item."),
                    clear,
                ),
            ],
        )
    }

    /// Export or Import with its own success moment (SET-06 to SET-08): the content swaps
    /// (blur, rise, fade; the new one waits for the old), the check springs in, and the
    /// button turns green.
    fn backup_button(&self, key: &str, b: &super::Backup, busy: bool) -> El {
        let import = key == "import";
        let out = self.motion.part("SET-06", 0);
        let incoming = self.motion.part("SET-06", 1);
        let (is, istroke) = t::icon::BUTTON;
        let look = if b.phase == Phase::Done {
            Look::Done
        } else {
            Look::Plain
        };
        let ink = kit::ink(look);
        let content = match b.phase {
            Phase::Working => row()
                .key("working")
                .gap(t::BUTTON_GAP)
                .items_center()
                .child(spinner(t::icon::SMALL.0, t::icon::SMALL.1, ink))
                .child(kit::button_text("Working…", look)),
            Phase::Done => {
                let pop = self.motion.part("SET-07", 0);
                let (cs, cstroke) = t::icon::CHECK;
                row()
                    .key("done")
                    .gap(t::BUTTON_GAP)
                    .items_center()
                    .child(
                        icon(Icon::Check, cs, cstroke, ink)
                            .transition(
                                Transition::scale(0.25)
                                    .allow_small_scale()
                                    .combined(Transition::opacity())
                                    .combined(Transition::blur(4.0)),
                            )
                            .transition_motion(pop.enter, pop.exit)
                            .enter_delay(out.exit_duration()),
                    )
                    .child(kit::button_text(
                        if import { "Imported" } else { "Exported" },
                        look,
                    ))
                    .child(kit::button_text(b.count.to_string(), look))
            }
            Phase::Idle => row()
                .key("idle")
                .gap(t::BUTTON_GAP)
                .items_center()
                .child(icon(
                    if import { Icon::Upload } else { Icon::Download },
                    is,
                    istroke,
                    ink,
                ))
                .child(kit::button_text(
                    if import { "Import…" } else { "Export…" },
                    look,
                )),
        };
        let content = content
            .transition(
                Transition::asymmetric(Transition::offset(0.0, 3.0), Transition::offset(0.0, -3.0))
                    .combined(Transition::opacity())
                    .combined(Transition::blur(4.0)),
            )
            .transition_motion(incoming.enter, out.exit)
            // `mode="wait"`: the new content comes in once the old has gone.
            .enter_delay(out.exit_duration());
        let label = match (b.phase, import) {
            (Phase::Working, _) => "Working…".to_owned(),
            (Phase::Done, true) => format!("Imported {}", b.count),
            (Phase::Done, false) => format!("Exported {}", b.count),
            (Phase::Idle, true) => "Import…".to_owned(),
            (Phase::Idle, false) => "Export…".to_owned(),
        };
        let press = if import {
            handler(|s, tx| s.settings_import(tx))
        } else {
            handler(|s, tx| s.settings_export(tx))
        };
        kit::button(
            key,
            look,
            None,
            content,
            busy || b.phase == Phase::Working,
            self.feel(),
            press,
        )
        .label(label)
        .min_w(t::BACKUP_MIN_W)
        .clip_rounded(t::BUTTON_RADIUS)
        // SET-08's colours were meant to ease over 300 ms (`.qb-press` snapped them).
        .motion(rune::Spring::new(0.3, 0.0))
    }

    fn updates(&self) -> El {
        let u = &self.s.settings_ui.update;
        let version = self.s.settings_ui.updater.version();
        let checking = *u == UpdateState::Checking;
        let (is, istroke) = t::icon::SMALL;
        let lead = if checking {
            spinner(is, istroke, c::INK)
        } else {
            icon(Icon::RefreshCw, is, istroke, c::INK)
        };
        let check = kit::button(
            "check-updates",
            Look::Plain,
            Some(lead),
            kit::button_text(
                if checking {
                    "Checking…"
                } else {
                    "Check for updates"
                },
                Look::Plain,
            ),
            checking,
            self.feel(),
            handler(|s, _| s.settings_check_updates()),
        );
        let hint =
            format!("quickboard {version} \u{2014} updates install automatically from GitHub.");
        let mut rows = vec![setting_row("row-version", "Version", Some(&hint), check)];
        let line = |key: &str, msg: String, ink: quickboard_theme::Rgba| {
            row()
                .key(key.to_owned())
                .role("status")
                .px(t::ROW_PAD_X)
                .py(t::STATUS_PAD_Y)
                .child(text(msg).font(font(tx_::SMALL)).color(color(ink)).wrap())
        };
        match u {
            UpdateState::UpToDate => rows.push(line(
                "update-status",
                "You're on the latest version.".into(),
                literal::SUCCESS_INK,
            )),
            UpdateState::Error(e) => rows.push(line(
                "update-status",
                format!("Couldn't check for updates \u{2014} {e}."),
                literal::DANGER,
            )),
            UpdateState::Available { version } => rows.push(setting_row(
                "update-available",
                &format!("Version {version} available"),
                Some("Installs and restarts the app."),
                kit::button(
                    "install-update",
                    Look::Ink,
                    Some(icon(Icon::ArrowUpCircle, 14.0, 2.0, c::ELEV)),
                    kit::button_text("Install & restart", Look::Ink),
                    true,
                    self.feel(),
                    handler(|_, _| {}),
                ),
            )),
            UpdateState::Idle | UpdateState::Checking => {}
        }
        section("updates", "Updates", rows)
    }

    fn about(&self) -> El {
        let replay = kit::button(
            "replay-onboarding",
            Look::Plain,
            None,
            kit::button_text("Replay", Look::Plain),
            false,
            self.feel(),
            handler(|s, tx| s.onboarding_replay(tx)),
        )
        .label("Replay onboarding");
        section(
            "about",
            "About",
            vec![setting_row(
                "row-onboarding",
                "Onboarding",
                Some("Run the first-launch flow again."),
                replay,
            )],
        )
    }
}

/// The recovery key row's status line (M1d's `RecoveryKeyRow` hint).
pub fn recovery_hint(status: &quickboard_core::RecoveryStatus) -> String {
    if !status.created {
        "Unlocks your data if this Mac's keychain ever loses Quickboard's key. Not set up yet."
            .into()
    } else if !status.saved {
        "Made, but not confirmed as saved. Make a new one to see a key again.".into()
    } else {
        let on = status
            .created_at
            .map(|ms| format!(" on {}", short_date(ms)))
            .unwrap_or_default();
        format!("Saved{on}. Lost it? Make a new one; the old one stops working.")
    }
}

/// "Dec 19, 2026" (`toLocaleDateString` in en-US, UTC).
pub fn short_date(ms: i64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (y, m, d) = crate::summon::view::civil_from_days(ms.div_euclid(86_400_000));
    format!("{} {d}, {y}", MONTHS[(m - 1) as usize])
}

/// A count whose digits roll (SET-02): a changed digit slides in from above while the old one
/// drops out, 45 ms apart from the right. Digits that don't change stay put.
fn rolling_number(value: &str, motion: Motion) -> El {
    let roll = motion.part("SET-02", 0);
    let n = value.chars().count();
    let mut digits = row().key("digits").clip_rounded(0.0);
    for (i, ch) in value.chars().enumerate() {
        let from_right = n - 1 - i;
        digits = digits.child(
            text(ch.to_string())
                .key(format!("d{from_right}-{ch}"))
                .font(font(tx_::STAT))
                .color(color(c::INK))
                .transition(Transition::asymmetric(
                    Transition::offset(0.0, -tx_::STAT.line_height * 0.6)
                        .combined(Transition::opacity()),
                    Transition::offset(0.0, tx_::STAT.line_height * 0.5)
                        .combined(Transition::opacity()),
                ))
                .transition_motion(roll.enter, roll.exit)
                .enter_delay(0.045 * from_right as f32),
        );
    }
    digits.label(value.to_owned())
}

thread_local! {
    static AVATAR: RefCell<Option<(String, rune::Pixels)>> = const { RefCell::new(None) };
}

/// The profile avatar: the tint's generated cover (core's Silk, or the chosen style) with the
/// initial, 42 at radius 12 with a black/5 ring. Photos arrive with M5's profile editor.
fn avatar(p: &quickboard_core::Profile) -> El {
    let style = p.cover_style.unwrap_or(CoverStyle::Silk);
    let cache_key = format!("{}|{}", p.tint, style.as_str());
    let tint = covers::Tint::parse(&p.tint).unwrap_or(covers::Tint::Violet);
    let pixels = AVATAR.with(|a| {
        let mut a = a.borrow_mut();
        if a.as_ref().map(|(k, _)| k != &cache_key).unwrap_or(true) {
            let side = (t::AVATAR * 2.0) as u32;
            let spec = CoverSpec {
                style,
                source: CoverSource::Tint(tint),
                width: side,
                height: side,
                seed: covers::seed_for("avatar"),
            };
            let rgba = covers::render(&spec);
            let (w, h) = spec.size();
            *a = Some((cache_key.clone(), rune::Pixels::from_rgba(w, h, rgba)));
        }
        a.as_ref().map(|(_, px)| px.clone())
    });
    let ink = TintName::from_key(&p.tint)
        .unwrap_or(TintName::Violet)
        .tint()
        .tile_ink;
    let initial = p
        .name
        .trim()
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "Y".into());
    let mut tile = el()
        .key("avatar")
        .size(t::AVATAR, t::AVATAR)
        .radius(t::AVATAR_RADIUS)
        .clip_rounded(t::AVATAR_RADIUS);
    if let Some(px) = pixels {
        tile = tile.child(
            el().w_full()
                .h_full()
                .pixels_fit(&px, rune::SurfaceFit::Fill),
        );
    }
    let tile = tile.child(
        row()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .justify_center()
            .items_center()
            .child(
                text(initial)
                    .font(font(quickboard_theme::typography::TextStyle::new(
                        16.0,
                        quickboard_theme::typography::Weight::Extrabold,
                    )))
                    .color(color(ink)),
            ),
    );
    tile.box_shadow(rune::Shadow {
        x: 0.0,
        y: 0.0,
        blur: 0.0,
        spread: 1.0,
        color: color(overlay::CHIP),
        inset: false,
    })
}

// --- The recovery key dialog (M1d's RecoveryKeyDialog) -------------------------------------

fn key_dialog(s: &AppState, code: &str, feel: Feel) -> El {
    let motion = feel.motion;
    let k = &s.settings_ui.key;
    let scrim_part = motion.part("SHT-42", 0);
    let card_part = motion.part("SHT-42", 1);
    let scrim = el()
        .key("key-scrim")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(color(overlay::SCRIM))
        .backdrop_blur(t::confirm::SCRIM_BLUR)
        .transition(Transition::opacity())
        .transition_motion(scrim_part.enter, scrim_part.exit)
        .on_press(|s: &mut AppState| s.settings_key_close());
    let (ks, kstroke) = t::icon::KEY;
    let header = row()
        .gap(kd::HEADER_GAP)
        .items_center()
        .child(
            row()
                .size(kd::CHIP, kd::CHIP)
                .radius(t::INFO_CHIP_RADIUS)
                .fill(color(kd::CHIP_FILL))
                .justify_center()
                .items_center()
                .child(icon(Icon::KeyRound, ks, kstroke, kd::CHIP_INK)),
        )
        .child(
            text("Your recovery key")
                .role("heading")
                .font(font(tx_::DIALOG_TITLE))
                .color(color(c::INK)),
        );
    let groups: Vec<&str> = code.split('-').collect();
    let rise = motion.part("SHT-42", 1);
    let cell = |i: usize, g: &str| {
        text(g.to_owned())
            .key(format!("group-{i}"))
            .font(font(tx_::CODE).mono())
            .color(color(c::INK))
            .selectable(true)
            .transition(Transition::offset(0.0, 4.0).combined(Transition::opacity()))
            .transition_motion(
                crate::motion::anim(quickboard_theme::motion::Curve::Tween(
                    quickboard_theme::motion::Tween {
                        duration: 0.22,
                        easing: quickboard_theme::motion::easing::EMIL_OUT,
                    },
                )),
                rise.exit,
            )
            .enter_delay((kd::GROUP_DELAY + kd::GROUP_STAGGER * i as f64) as f32)
    };
    let mut grid = col()
        .key("key-code")
        .role("group")
        .label(format!("Recovery key {code}"))
        .mt(kd::GRID_TOP)
        .gap(kd::GRID_GAP)
        .padding(kd::GRID_PAD)
        .radius(kd::GRID_RADIUS)
        .fill(color(kd::GRID_FILL))
        .border(1.0, color(c::HAIR))
        .border_layout();
    for (r, chunk) in groups.chunks(4).enumerate() {
        let mut line = row().gap(kd::GRID_GAP);
        for (j, g) in chunk.iter().enumerate() {
            let i = r * 4 + j;
            line = line.child(with_shadow(
                row()
                    .grow(1.0)
                    .flex_basis(0.0)
                    .py(kd::CELL_PAD_Y)
                    .radius(kd::CELL_RADIUS)
                    .fill(color(c::ELEV))
                    .justify_center()
                    .child(cell(i, g)),
                t::CODE_CELL_SHADOW,
            ));
        }
        for _ in chunk.len()..4 {
            line = line.child(el().grow(1.0).flex_basis(0.0));
        }
        grid = grid.child(line);
    }
    let ticked = k.ticked;
    let (cs, cstroke) = (11.0, 3.0);
    let mut boxed = row()
        .size(kd::CHECKBOX, kd::CHECKBOX)
        .mt(1.0)
        .radius(4.0)
        .justify_center()
        .items_center();
    boxed = if ticked {
        boxed
            .fill(color(c::INK))
            .child(icon(Icon::Check, cs, cstroke, c::ELEV))
    } else {
        boxed.fill(color(c::ELEV)).border(1.0, color(c::FAINTER))
    };
    let tick = row()
        .key("key-saved")
        .role("checkbox")
        .label("I've saved my recovery key somewhere safe, away from this Mac.")
        .checked(ticked)
        .mt(kd::CHECK_TOP)
        .gap(10.0)
        .child(boxed)
        .child(
            text("I've saved my recovery key somewhere safe, away from this Mac.")
                .font(font(tx_::DIALOG_BUTTON.leading(1.5)))
                .color(color(c::TEXT))
                .wrap()
                .shrink(),
        )
        .on_press(|s: &mut AppState| s.settings_key_tick());
    let cf = t::confirm::BUTTON_H;
    let later = row()
        .key("key-later")
        .role("button")
        .label("Not now")
        .h(cf)
        .px(t::confirm::BUTTON_PAD_X)
        .items_center()
        .radius(t::confirm::BUTTON_RADIUS)
        .fill(color(c::ELEV))
        .border(1.0, color(c::BORDER))
        .border_layout()
        .child(
            text("Not now")
                .font(font(tx_::DIALOG_BUTTON))
                .color(color(c::TEXT)),
        )
        .on_press(|s: &mut AppState| s.settings_key_close());
    let ready = ticked && !k.confirming;
    let (dc, dstroke) = t::icon::CHECK;
    let done = with_shadow(
        row()
            .key("key-done")
            .role("button")
            .label("Done")
            .disabled(!ready)
            .h(cf)
            .px(t::confirm::BUTTON_PAD_X)
            .gap(t::BUTTON_GAP)
            .items_center()
            .radius(t::confirm::BUTTON_RADIUS)
            .fill(color(c::INK))
            .opacity(if ready { 1.0 } else { 0.4 })
            .child(icon(Icon::Check, dc, dstroke, c::ELEV))
            .child(
                text("Done")
                    .font(font(tx_::DIALOG_BUTTON))
                    .color(color(c::ELEV)),
            ),
        shadow::INK,
    )
    .on_press(|s: &mut AppState| s.settings_key_done());
    let card = col()
        .key("key-card")
        .role("dialog")
        .label("Your recovery key")
        .w(kd::W)
        .max_w_full()
        .padding(t::confirm::PAD)
        .radius(t::confirm::RADIUS)
        .fill(color(c::ELEV))
        .child(header)
        .child(
            text(
                "If this Mac's keychain ever loses Quickboard's key, this unlocks your data. \
                 Write it down or keep it in your password manager. You'll only see it now.",
            )
            .mt(kd::DESC_GAP)
            .font(font(tx_::DIALOG_BODY))
            .color(color(c::MUTED))
            .wrap(),
        )
        .child(grid)
        .child(tick)
        .child(
            row()
                .mt(t::confirm::BUTTONS_TOP)
                .gap(t::confirm::BUTTONS_GAP)
                .justify_end()
                .child(kit::pressable(later, "SHT-43", 0, 0.96, feel))
                .child(kit::pressable(done, "SHT-43", 0, 0.96, feel)),
        );
    let card = with_shadow(card, shadow::MODAL)
        .transition(
            Transition::asymmetric(
                Transition::scale(0.94).combined(Transition::offset(0.0, 10.0)),
                Transition::scale(0.97).combined(Transition::offset(0.0, 6.0)),
            )
            .combined(Transition::opacity()),
        )
        .transition_motion(card_part.enter, card_part.exit);
    el().key("key-dialog")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .raise()
        .modal(true, |s: &mut AppState| s.settings_key_close())
        .transition(Transition::identity())
        .child(scrim)
        .child(
            col()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .padding(24.0)
                .items_center()
                .justify_center()
                .transition(Transition::identity())
                .child(card),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_line_follows_the_key() {
        let mut st = quickboard_core::RecoveryStatus::default();
        assert!(recovery_hint(&st).ends_with("Not set up yet."));
        st.created = true;
        assert!(recovery_hint(&st).starts_with("Made, but not confirmed"));
        st.saved = true;
        st.created_at = Some(1_766_102_400_000); // 2025-12-19
        assert_eq!(
            recovery_hint(&st),
            "Saved on Dec 19, 2025. Lost it? Make a new one; the old one stops working."
        );
    }
}
