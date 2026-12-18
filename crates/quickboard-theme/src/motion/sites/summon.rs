//! Summon panel (SUM) and the ⌘K command palette (CMD).
//!
//! The panel has no MotionConfig: framer motion always runs ([`rm::SUMMON`]);
//! only CSS transitions follow the OS setting.

use super::super::canonical as c;
use super::super::exact as x;
use super::{p, rm, site, Site};

pub(super) static SITES: &[Site] = &[
    site(
        "SUM-01",
        "Window geometry, level and chrome",
        &[p(
            "700×540 floating, non-activating panel on every Space; card inset 40",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "SUM-02",
        "Show: position on cursor's screen, order front, become key",
        &[p(
            "window appears in one frame on the cursor's screen, upper third",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SUM-03",
        "Hide paths (all instant)",
        &[p(
            "every hide path orders the window out in one frame",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SUM-04",
        "Paste-at-cursor settle (140ms floor)",
        &[p(
            "⌘V sent ≥ 140 ms after the previous app is reactivated",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-05",
        "Focus handling",
        &[p(
            "caret in the search input on open; no focus ring",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SUM-06",
        "Card entrance (replayed on every summon)",
        &[p(
            "card opacity 0→1, scale .985→1, y −4→0, origin top centre",
            &x::T_130_EMIL,
            rm::SUMMON,
            &c::SUMMON_OPEN,
        )],
    ),
    site(
        "SUM-07",
        "Card surface (static)",
        &[p(
            "card r22 #f7f7f6 with its shadow and ring; divider under search",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "SUM-08",
        "Search row (static states)",
        &[p(
            "search icon, 58 pt input, esc Kbd",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "SUM-09",
        "Chip group swap (root ↔ environment drill-in)",
        &[
            p(
                "outgoing group opacity 1→0, x 0→−8",
                &x::T_160_EMIL,
                rm::SUMMON,
                &c::FADE_QUICK,
            ),
            p(
                "incoming group opacity 0→1, x 8→0, after the exit (mode wait)",
                &x::T_160_EMIL,
                rm::SUMMON,
                &c::FADE_QUICK,
            )
            .after(0.16),
        ],
    ),
    site(
        "SUM-10",
        "Active chip pill glide (layoutId scope-pill)",
        &[
            p(
                "ink pill glides to the active chip (layout)",
                &x::SPRING_560_36,
                rm::SUMMON,
                &c::PILL,
            ),
            p(
                "label colour muted → white",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
        ],
    ),
    site(
        "SUM-11",
        "Chip press",
        &[p(
            "scale 1→0.93 while pressed",
            &x::FRAMER_SCALE,
            rm::SUMMON,
            &c::PRESS,
        )],
    ),
    site(
        "SUM-12",
        "Chip hover",
        &[p(
            "inactive chip text muted → ink",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SUM-13",
        "Environment back button press",
        &[p(
            "scale 1→0.93 while pressed",
            &x::FRAMER_SCALE,
            rm::SUMMON,
            &c::PRESS,
        )],
    ),
    site(
        "SUM-14",
        "Section label / \"Recent copies\" divider",
        &[p(
            "label text and sub-label swap",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SUM-15",
        "Selection cursor glide (layoutId sel-bg)",
        &[p(
            "white r14 selection card glides to the active row (layout)",
            &x::SEL,
            rm::SUMMON,
            &c::CURSOR,
        )],
    ),
    site(
        "SUM-16",
        "Active row icon pop (board items only)",
        &[p(
            "icon tile scale 1↔1.08 as the row gains/loses selection",
            &x::POP,
            rm::SUMMON,
            &c::POP,
        )],
    ),
    site(
        "SUM-17",
        "Active row hint slide-in",
        &[p(
            "hint opacity 0→1, x 8→0; exits back out to x 8",
            &x::SPRING_500_30,
            rm::SUMMON,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "SUM-18",
        "Hover-to-select gating",
        &[p(
            "selection follows the pointer only after real movement",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-19",
        "Keyboard navigation and scroll-into-view",
        &[
            p(
                "list scrolls the active row into view instantly",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p("cursor glide per SUM-15", &x::SEL, rm::SUMMON, &c::CURSOR),
        ],
    ),
    site(
        "SUM-20",
        "List content changes (no row animation)",
        &[p(
            "rows appear, leave and reorder instantly; thumbnails pop in",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SUM-21",
        "Row cursors",
        &[p(
            "pointer / grab / grabbing cursors",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SUM-22",
        "Empty-state / \"Save to board\" button entrance",
        &[
            p("button y 6→0", &x::FRAMER_XY, rm::SUMMON, &c::FADE),
            p(
                "button opacity 0→1",
                &x::FRAMER_OPACITY,
                rm::SUMMON,
                &c::FADE,
            ),
        ],
    ),
    site(
        "SUM-23",
        "Save button states and press",
        &[
            p(
                "background and shadow when canSave flips",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
            p("ring and opacity", &x::INSTANT, rm::NA, &c::INSTANT),
            p(
                "press scale 1→0.985 (only when canSave)",
                &x::FRAMER_SCALE,
                rm::SUMMON,
                &c::PRESS,
            ),
        ],
    ),
    site(
        "SUM-24",
        "Footer hints ↔ flash message swap",
        &[
            p(
                "hints opacity out, then back in (mode wait)",
                &x::FRAMER_OPACITY,
                rm::SUMMON,
                &c::FADE_QUICK,
            ),
            p(
                "flash pill in: opacity 0→1, scale .8→1, y 4→0; out: opacity →0, y →−4",
                &x::SPRING_520_24,
                rm::SUMMON,
                &c::PANEL,
            )
            .after(0.3),
        ],
    ),
    site(
        "SUM-25",
        "Flash check badge pop",
        &[p(
            "badge scale 0→1, rotate −30°→0, 50 ms after the pill",
            &x::SPRING_600_18,
            rm::SUMMON,
            &c::POP,
        )
        .after(0.05)],
    ),
    site(
        "SUM-26",
        "Flash messages and when they fire",
        &[p(
            "flash visible 1500 ms from trigger",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-27",
        "Drop overlay fade + backdrop blur",
        &[p(
            "overlay opacity 0→1, backdrop blur 0→5; exit fades with blur held",
            &x::FRAMER_OPACITY,
            rm::SUMMON,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "SUM-28",
        "Drop overlay icon pop",
        &[p(
            "content scale .85→1, y 6→0",
            &x::POP,
            rm::SUMMON,
            &c::POP,
        )],
    ),
    site(
        "SUM-29",
        "Row ghost dim while grabbing",
        &[p(
            "row opacity 1→0.45 and back (framer easeOut, not easeInOut)",
            &x::GRAB,
            rm::SUMMON,
            &c::GHOST,
        )],
    ),
    site(
        "SUM-30",
        "Thumbnail recoil on grab",
        &[
            p(
                "tile scale [1, 0.84, 1]",
                &x::RECOIL,
                rm::SUMMON,
                &c::RECOIL,
            ),
            p(
                "on release, scale to 1.08 (active) or 1",
                &x::POP,
                rm::SUMMON,
                &c::POP,
            ),
        ],
    ),
    site(
        "SUM-31",
        "Native drag image lift-off and dismiss on drop",
        &[p(
            "AppKit drag image lifts from the thumbnail; panel hides on drag end",
            &x::NATIVE,
            rm::NA,
            &c::NATIVE,
        )],
    ),
    site(
        "SUM-32",
        "Enter on a text board item (paste, Touch ID aware)",
        &[p(
            "paste sequence; the panel stays while Touch ID is up",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-33",
        "Enter on a clip row",
        &[p("paste sequence", &x::BEHAVIOUR, rm::NA, &c::BEHAVIOUR)],
    ),
    site(
        "SUM-34",
        "Enter on an image file item",
        &[p(
            "image paste, Tray fallback on failure",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-35",
        "Enter on a non-image file item",
        &[p(
            "add to Tray, show Tray, flash",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-36",
        "⌘C copy highlighted",
        &[p("copy, flash", &x::BEHAVIOUR, rm::NA, &c::BEHAVIOUR)],
    ),
    site(
        "SUM-37",
        "⌘↵ save typed text / save clip",
        &[p("save, flash", &x::BEHAVIOUR, rm::NA, &c::BEHAVIOUR)],
    ),
    site(
        "SUM-38",
        "Tab: stage to tray",
        &[p(
            "stage, show Tray, flash",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-39",
        "sfx.open",
        &[p("440 Hz, 60 ms", &x::BEHAVIOUR, rm::NA, &c::BEHAVIOUR)],
    ),
    site(
        "SUM-40",
        "sfx.move",
        &[p("520 Hz, 45 ms", &x::BEHAVIOUR, rm::NA, &c::BEHAVIOUR)],
    ),
    site(
        "SUM-41",
        "sfx.paste",
        &[p(
            "680 Hz then 960 Hz at +40 ms",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-42",
        "sfx.save",
        &[p(
            "C-major arpeggio, +70 / +140 ms",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-43",
        "CopyCheck icon cross-fade",
        &[p(
            "incoming icon scale .25→1, opacity 0→1, blur 4→0; outgoing reversed",
            &x::D_300_0,
            rm::MAIN,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "SUM-44",
        "useCopy timing (board copy feedback)",
        &[p(
            "copied state reverts after 1200 ms; toast",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-45",
        "useReveal timing (in-place secret reveal)",
        &[p(
            "value auto-hides after autoHideSeconds, or on blur",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SUM-46",
        "Failed-unlock fingerprint shake",
        &[p(
            "fingerprint x [0, −2.5, 2.5, −2, 2, 0]",
            &x::SHAKE,
            rm::OS_SKIP,
            &c::SHAKE,
        )],
    ),
    site(
        "SUM-47",
        "usePreview (masked value preview)",
        &[p("masked preview text", &x::INSTANT, rm::NA, &c::INSTANT)],
    ),
    site(
        "SUM-48",
        "Input assist off",
        &[p(
            "autocorrect, autocapitalise, spellcheck off on every field",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "CMD-01",
        "Open / close (instant)",
        &[p(
            "palette opens and closes in one frame",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "CMD-02",
        "Palette surface (static)",
        &[p("palette surface", &x::STATIC, rm::NA, &c::STATIC)],
    ),
    site(
        "CMD-03",
        "Focus on open",
        &[p(
            "input focused, no ring",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "CMD-04",
        "Row highlight (hover + arrows)",
        &[p(
            "active row bg #f3f3f6, r11",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "CMD-05",
        "\"↵ copy\" hint",
        &[p(
            "hint shows on the active row",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "CMD-06",
        "Enter: copy flow and failure toast",
        &[p(
            "copy and close; failure toast",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "CMD-07",
        "Empty state",
        &[p(
            "\"No matches\" appears",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
];
