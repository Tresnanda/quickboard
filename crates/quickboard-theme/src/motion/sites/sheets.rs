//! Sheets and modals (SHT), Settings (SET) and onboarding (ONB), all in the
//! main window. `useReducedMotion()` gates read only the OS setting;
//! MotionConfig snaps transforms for both signals. ConfirmDialog sits outside
//! MotionConfig and never reduces.

use super::super::canonical as c;
use super::super::easing;
use super::super::exact as x;
use super::super::{Reduced, ReducedToday, Stagger, Tween};
use super::{p, rm, rt, site, Site};

const PRESS_QB: &str = "press scale .96 (.qb-press)";
const MODAL_SCRIM: &str = "scrim black/40 + blur 3 opacity 0↔1 (framer easeOut)";
const MODAL_CARD: &str =
    "card in: opacity 0→1, scale .93→1, y 12→0; out: opacity 0, scale .97, y 6";

/// ONB-04: OS → static at full opacity; app → scale frozen, opacity breathes.
const BREATHE_RM: ReducedToday = rt(Reduced::Hold, Reduced::SnapTransforms);
/// ONB-42 curtain exit: OS → opacity only; app → transforms snap.
const CURTAIN_RM: ReducedToday = rt(
    Reduced::Fade(Tween {
        duration: 0.6,
        easing: easing::EMIL_OUT,
    }),
    Reduced::SnapTransforms,
);
/// ONB-43 tile: OS → opacity over 0.3 s; app → transforms snap.
const WELCOME_TILE_RM: ReducedToday = rt(
    Reduced::Fade(Tween {
        duration: 0.3,
        easing: easing::EASE_OUT,
    }),
    Reduced::SnapTransforms,
);

pub(super) static SITES: &[Site] = &[
    site(
        "SHT-01",
        "ui/Dialog overlay + content enter/exit",
        &[
            p(
                "overlay fade (CSS `ease`)",
                &x::CSS_EASE_150,
                rm::MAIN_CSS,
                &c::SCRIM,
            ),
            p(
                "content fade + zoom 95% + slide (CSS `ease`)",
                &x::CSS_EASE_200,
                rm::MAIN_CSS,
                &c::MODAL,
            ),
        ],
    ),
    site(
        "SHT-02",
        "ui/Sheet overlay + side panel",
        &[
            p(
                "overlay fade (CSS `ease`)",
                &x::CSS_EASE_150,
                rm::MAIN_CSS,
                &c::SCRIM,
            ),
            p(
                "panel slides in from the side",
                &x::SHEET_OPEN,
                rm::MAIN_CSS,
                &c::MODAL,
            ),
            p("panel slides out", &x::SHEET_CLOSE, rm::MAIN_CSS, &c::MODAL),
        ],
    ),
    site(
        "SHT-03",
        "Detail overlay fade",
        &[p(
            "scrim black/35 + blur 2 opacity 0↔1 (framer easeOut)",
            &x::T_180_EASE_OUT,
            rm::UNGATED,
            &c::SCRIM,
        )],
    ),
    site(
        "SHT-04",
        "Detail card enter/exit",
        &[p(
            "card in: opacity 0→1, scale .96→1; out: opacity 0, scale .97",
            &x::T_240_EMIL,
            rm::DETAIL_CARD,
            &c::MODAL,
        )],
    ),
    site(
        "SHT-05",
        "Detail icon badge lift-in",
        &[p(
            "badge scale .5→1, opacity 0→1, y 6→0",
            &x::D_500_42,
            rm::OS_REST_APP_SNAP,
            &c::CELEBRATE,
        )
        .after(0.05)],
    ),
    site(
        "SHT-06",
        "Detail body rows stagger (title, meta, value, actions)",
        &[p(
            "rows opacity 0→1, y 8→0 at 0.10 / 0.16 / 0.22 / 0.28 s",
            &x::T_300_EMIL,
            rm::MAIN,
            &c::FADE,
        )
        .stagger(Stagger::new(0.1, 0.06))],
    ),
    site(
        "SHT-07",
        "Confidential reveal swap (dots ↔ value)",
        &[
            p(
                "value opacity 0↔1, blur 9↔0",
                &x::T_380_EMIL,
                rm::UNGATED,
                &c::FADE,
            ),
            p(
                "dots opacity 0↔1 (framer easeOut); mode wait",
                &x::T_200_EASE_OUT,
                rm::UNGATED,
                &c::FADE_QUICK,
            ),
        ],
    ),
    site(
        "SHT-08",
        "Photo cover hover (image items)",
        &[p(
            "bottom scrim and expand chip opacity 0→1",
            &x::CSS_200,
            rm::MAIN_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "SHT-09",
        "Full-photo preview (card-on-card)",
        &[
            p(
                "scrim black/60 + blur 3 (framer easeOut)",
                &x::T_200_EASE_OUT,
                rm::UNGATED,
                &c::SCRIM,
            ),
            p(
                "card in: opacity 0→1, scale .9→1, y 10→0; out: scale .94, y 6",
                &x::D_500_16,
                rm::MODAL_CARD,
                &c::MODAL,
            ),
        ],
    ),
    site(
        "SHT-10",
        "Preview close button",
        &[
            p(
                "hover bg black/55 → 75% (transition killed by .qb-press)",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SHT-11",
        "Detail header buttons (favourite star, close X)",
        &[
            p("close: no hover or press", &x::STATIC, rm::NA, &c::STATIC),
            p(
                "star pop per BRD-50",
                &x::STAR_POP,
                rm::OS_SKIP_APP_INSTANT,
                &c::POP,
            ),
            p(
                "sparks per BRD-51",
                &x::SPARKS,
                rm::OS_SKIP_APP_SNAP,
                &c::BURST,
            ),
            p("confetti per GLB-06", &x::CONFETTI, rm::OS_SKIP, &c::BURST),
        ],
    ),
    site(
        "SHT-12",
        "Detail action row presses (Customize / Edit / Delete)",
        &[p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS)],
    ),
    site(
        "SHT-13",
        "Copy button feedback",
        &[p(
            "Copy → Check cross-fade (scale .25, blur 4); label swaps",
            &x::D_300_0,
            rm::MAIN,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "SHT-14",
        "Delete from detail",
        &[p(
            "confirm, toast, modal exit",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SHT-15",
        "Edit hand-off",
        &[p(
            "detail exit and new-item enter overlap (two scrims briefly)",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SHT-16",
        "Customize popover enter/exit",
        &[p(
            "popover opacity 0→1, scale .95→1; out .96; origin bottom left",
            &x::T_160_EMIL,
            rm::MAIN,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "SHT-17",
        "Customize tint swatches",
        &[p("selected ring appears", &x::INSTANT, rm::NA, &c::INSTANT)],
    ),
    site(
        "SHT-18",
        "Customize icon grid + environment pills",
        &[p(
            "hover bg #f5f5f8 → #eeeef2; selected ink",
            &x::CSS_150,
            rm::MAIN_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "SHT-19",
        "New-item overlay",
        &[p(MODAL_SCRIM, &x::T_200_EASE_OUT, rm::UNGATED, &c::SCRIM)],
    ),
    site(
        "SHT-20",
        "New-item card enter/exit",
        &[p(MODAL_CARD, &x::D_500_16, rm::MODAL_CARD, &c::MODAL)],
    ),
    site(
        "SHT-21",
        "Live ShaderGradient header",
        &[p(
            "live gradient header; static cover in Rune (approved)",
            &x::SHADER_CLOCK,
            rm::UNGATED,
            &c::STATIC,
        )],
    ),
    site(
        "SHT-22",
        "Preview icon pop",
        &[p(
            "icon scale .4→1, opacity 0→1",
            &x::D_550_45,
            rm::OS_REST_APP_SNAP,
            &c::CELEBRATE,
        )
        .after(0.13)],
    ),
    site(
        "SHT-23",
        "Live preview text",
        &[p(
            "preview title and subtitle swap",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SHT-24",
        "Form body stagger",
        &[p(
            "form blocks opacity 0→1, y 10→0 at 0.16 + 0.06·i s",
            &x::T_320_EMIL,
            rm::MAIN,
            &c::FADE,
        )
        .stagger(Stagger::new(0.16, 0.06))],
    ),
    site(
        "SHT-25",
        "Type segmented control (shared pill)",
        &[
            p(
                "ink pill slides to the chosen segment (layout)",
                &x::SPRING_420_34,
                rm::MAIN,
                &c::PILL,
            ),
            p(
                "label colour and hover bg",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SHT-26",
        "Text inputs focus (Label / Value / URL)",
        &[p(
            "border → #cfcec6, 3 pt focus ring (.qb-input)",
            &x::T_140_EMIL,
            rm::MAIN_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "SHT-27",
        "File picker button",
        &[
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
            p("label → file name", &x::INSTANT, rm::NA, &c::INSTANT),
        ],
    ),
    site(
        "SHT-28",
        "Confidential switch",
        &[
            p("track #dcdce1 ↔ ink", &x::CSS_200, rm::MAIN_CSS, &c::TOGGLE),
            p(
                "knob translateX 0 ↔ 20",
                &x::T_200_EMIL,
                rm::MAIN_CSS,
                &c::TOGGLE,
            ),
        ],
    ),
    site(
        "SHT-29",
        "Colour swatches (NewItemSheet / NewEnvironmentModal)",
        &[
            p(
                "selected ring and check; header tint",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SHT-30",
        "Submit → \"Added to board\" sequence",
        &[
            p(
                "button bg ink → #3f9c6d (transition killed by .qb-press)",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(
                "idle label opacity →0 (framer easeOut)",
                &x::T_120_EASE_OUT,
                rm::UNGATED,
                &c::FADE_QUICK,
            ),
            p(
                "done label opacity 0→1, scale .6→1 (mode wait)",
                &x::D_400_45,
                rm::MAIN,
                &c::CELEBRATE,
            )
            .after(0.12),
            p(
                "board mint and confetti (new items)",
                &x::CONFETTI,
                rm::OS_SKIP,
                &c::BURST,
            ),
            p(
                "sheet closes at +480 ms",
                &x::BEHAVIOUR,
                rm::NA,
                &c::BEHAVIOUR,
            ),
        ],
    ),
    site(
        "SHT-31",
        "Environment modal overlay + card",
        &[
            p(MODAL_SCRIM, &x::T_200_EASE_OUT, rm::UNGATED, &c::SCRIM),
            p(MODAL_CARD, &x::D_450_16, rm::MODAL_CARD, &c::MODAL),
        ],
    ),
    site(
        "SHT-32",
        "Environment header icon re-pop (keyed)",
        &[p(
            "icon scale .4→1, opacity 0→1 on every icon pick",
            &x::D_550_45,
            rm::OS_REST_APP_SNAP,
            &c::CELEBRATE,
        )],
    ),
    site(
        "SHT-33",
        "Environment icon grid",
        &[
            p(
                "hover and selected colours",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SHT-34",
        "Environment name validation + actions",
        &[p(
            "validation text, disabled save, delete hover",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SHT-35",
        "Folder editor overlay + card",
        &[
            p(MODAL_SCRIM, &x::T_200_EASE_OUT, rm::UNGATED, &c::SCRIM),
            p(MODAL_CARD, &x::D_450_16, rm::MODAL_CARD, &c::MODAL),
        ],
    ),
    site(
        "SHT-36",
        "Folder live edits and actions",
        &[
            p(
                "tint and cover apply live",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SHT-37",
        "Profile editor overlay + card",
        &[
            p(MODAL_SCRIM, &x::T_200_EASE_OUT, rm::UNGATED, &c::SCRIM),
            p(MODAL_CARD, &x::D_450_16, rm::MODAL_CARD, &c::MODAL),
        ],
    ),
    site(
        "SHT-38",
        "Profile avatar pop",
        &[p(
            "avatar scale .6→1, opacity 0→1",
            &x::D_500_40,
            rm::OS_REST_APP_SNAP,
            &c::CELEBRATE,
        )],
    ),
    site(
        "SHT-39",
        "Profile live preview + save",
        &[p(
            "header, name, status and avatar update live",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SHT-40",
        "Cropper overlay + card",
        &[
            p(
                "scrim black/50 opacity 0↔1 (framer easeOut)",
                &x::T_180_EASE_OUT,
                rm::UNGATED,
                &c::SCRIM,
            ),
            p(
                "card in: opacity 0→1, scale .94→1, y 10→0; out: .97, y 6",
                &x::D_400_14,
                rm::MAIN,
                &c::MODAL,
            ),
        ],
    ),
    site(
        "SHT-41",
        "Crop interactions",
        &[p(
            "image follows the pointer 1:1; zoom 1–3",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SHT-42",
        "Confirm overlay + card",
        &[
            p(
                "scrim black/40 + blur 3 opacity 0↔1 (framer easeOut)",
                &x::T_180_EASE_OUT,
                rm::UNGATED,
                &c::SCRIM,
            ),
            p(
                "card in: opacity 0→1, scale .94→1, y 10→0; out: .97, y 6 (never reduced)",
                &x::D_400_14,
                rm::UNGATED,
                &c::MODAL,
            ),
        ],
    ),
    site(
        "SHT-43",
        "Confirm buttons",
        &[p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS)],
    ),
    site(
        "SET-01",
        "Profile card",
        &[
            p("hover bg white → #fafafc", &x::INSTANT, rm::NA, &c::INSTANT),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SET-02",
        "Stat tiles rolling numbers",
        &[p(
            "digits roll down 45 ms apart; colour fade 280 ms; cell width eases",
            &x::SLOT_ROLL,
            rm::MAIN_CSS,
            &c::ROLL,
        )
        .stagger(Stagger::new(0.0, 0.045))],
    ),
    site(
        "SET-03",
        "Toggle switch (Settings)",
        &[
            p(
                "knob left 3 ↔ 21 (CSS `left`)",
                &x::CSS_200,
                rm::MAIN_CSS,
                &c::TOGGLE,
            ),
            p(
                "track colour (transition killed by .qb-press)",
                &x::INSTANT,
                rm::NA,
                &c::TOGGLE,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SET-04",
        "Segmented control (Density, Auto-hide secrets)",
        &[
            p(
                "selected segment and hover colours; no sliding pill",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SET-05",
        "Launch environment Select",
        &[
            p(
                "chevron rotate 0→180°",
                &x::CSS_150,
                rm::MAIN_CSS,
                &c::HOVER,
            ),
            p(
                "dropdown appears and disappears; option hover",
                &x::INSTANT,
                rm::NA,
                &c::FADE_QUICK,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SET-06",
        "Backup button phase swap (Export / Import)",
        &[
            p(
                "outgoing opacity →0, blur →4, y →−3",
                &x::BACKUP_SWAP,
                rm::OS_REST_APP_SNAP,
                &c::FADE_QUICK,
            ),
            p(
                "incoming opacity 0→1, blur 4→0, y 3→0 (mode wait)",
                &x::BACKUP_SWAP,
                rm::OS_REST_APP_SNAP,
                &c::FADE_QUICK,
            )
            .after(0.18),
        ],
    ),
    site(
        "SET-07",
        "Backup \"done\" check + count",
        &[p(
            "check scale .25→1, opacity 0→1, blur 4→0",
            &x::D_450_40,
            rm::OS_REST_APP_SNAP,
            &c::POP,
        )],
    ),
    site(
        "SET-08",
        "Backup button done colours",
        &[p(
            "border, bg and text turn green (transition killed by .qb-press)",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "SET-09",
        "Export feedback",
        &[p(
            "save dialog, swap, toast",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SET-10",
        "Import feedback",
        &[p(
            "file picker, confirm, toast",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SET-11",
        "Clear all data",
        &[p(
            "confirm, delete, toast, tiles roll",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "SET-12",
        "Updates section",
        &[
            p(
                "refresh icon spins while checking",
                &x::SPIN,
                rm::HOLD,
                &c::SPINNER,
            ),
            p(
                "status lines appear and disappear",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
        ],
    ),
    site(
        "SET-13",
        "Onboarding \"Replay\" button",
        &[
            p(
                "sheen on hover",
                &x::T_700_EMIL,
                rm::OS_SKIP_APP_INSTANT,
                &c::SHEEN,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "SET-14",
        "Reduce motion toggle (what it actually switches)",
        &[p(
            "CSS now; framer only for elements mounted later",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "ONB-01",
        "Overlay enter/exit",
        &[p(
            "overlay in: opacity 0→1; out: opacity 0, scale 1.05, blur 10",
            &x::T_450_EMIL,
            rm::MAIN,
            &c::FADE,
        )],
    ),
    site(
        "ONB-02",
        "Ambient orbs drift",
        &[
            p(
                "orb 1 x/y drift and scale [1, 1.12, 1]",
                &x::ORB_13,
                rm::OS_SKIP_APP_HOLD,
                &c::AMBIENT,
            ),
            p("orb 2", &x::ORB_16, rm::OS_SKIP_APP_HOLD, &c::AMBIENT),
            p("orb 3", &x::ORB_15, rm::OS_SKIP_APP_HOLD, &c::AMBIENT),
        ],
    ),
    site(
        "ONB-03",
        "Orb field cursor parallax",
        &[p(
            "orb layer moves ±22 pt opposite the cursor",
            &x::PARALLAX,
            rm::OS_SKIP,
            &c::PARALLAX,
        )],
    ),
    site(
        "ONB-04",
        "Radial highlight breathing",
        &[p(
            "opacity [.65, 1, .65], scale [1, 1.05, 1]",
            &x::BREATHE,
            BREATHE_RM,
            &c::AMBIENT,
        )],
    ),
    site(
        "ONB-05",
        "Diagonal light sweep",
        &[p(
            "x −35% ↔ 35%",
            &x::SWEEP,
            rm::OS_SKIP_APP_HOLD,
            &c::AMBIENT,
        )],
    ),
    site(
        "ONB-06",
        "Skip button",
        &[
            p(
                "hover scale 1.04, press .94",
                &x::FRAMER_SCALE,
                rm::MAIN,
                &c::PRESS,
            ),
            p("hover bg → black/5%", &x::CSS_150, rm::MAIN_CSS, &c::HOVER),
        ],
    ),
    site(
        "ONB-07",
        "Back button",
        &[
            p("hover x 0→−2", &x::FRAMER_XY, rm::MAIN, &c::PRESS),
            p(
                "colour #9a93a8 → #1f2024",
                &x::CSS_150,
                rm::MAIN_CSS,
                &c::HOVER,
            ),
        ],
    ),
    site(
        "ONB-08",
        "Progress dots",
        &[p(
            "active dot width 7→24 and colour (both on the spring)",
            &x::SETTLE,
            rm::MAIN,
            &c::PILL,
        )],
    ),
    site(
        "ONB-09",
        "Beat transition (container)",
        &[
            p(
                "old beat out: opacity 0, scale 1.14",
                &x::ONB_EXIT,
                rm::MAIN,
                &c::FADE,
            ),
            p(
                "new beat in: opacity 0→1, scale .86→1 (mode wait)",
                &x::T_500_EMIL,
                rm::MAIN,
                &c::FADE,
            )
            .after(0.34),
        ],
    ),
    site(
        "ONB-10",
        "Rise (staggered block entrance)",
        &[p(
            "blocks opacity 0→1, y 18→0, blur 6→0 at 0.08 + 0.07·i s",
            &x::T_520_EMIL,
            rm::MAIN,
            &c::FADE,
        )
        .stagger(Stagger::new(0.08, 0.07))],
    ),
    site(
        "ONB-11",
        "KineticText headline cascade",
        &[p(
            "characters y 18→0, opacity, blur 5→0; base 0.35 s (wordmark) or 0.12 s",
            &x::T_500_EMIL,
            rm::MAIN,
            &c::FADE,
        )
        .stagger(Stagger::new(0.12, 0.028))],
    ),
    site(
        "ONB-12",
        "PrimaryButton (Get started / Save it / Got it / Continue)",
        &[
            p(
                "hover y −2, press .96, arrow x 3",
                &x::SETTLE,
                rm::MAIN,
                &c::PRESS,
            ),
            p(
                "shine bar x −160% → 560% on hover",
                &x::T_700_EMIL,
                rm::MAIN,
                &c::SHEEN,
            ),
        ],
    ),
    site(
        "ONB-13",
        "Hello logo flip, glow and float",
        &[
            p(
                "logo opacity 0→1, scale .55→1, rotateY −95°→0",
                &x::FLIP,
                rm::MAIN,
                &c::CELEBRATE,
            ),
            p(
                "glow opacity [0, .85, .5], scale [.5, 1.15, 1]",
                &x::T_1300_EMIL,
                rm::MAIN,
                &c::BURST,
            )
            .after(0.1),
            p(
                "logo float y [0, −7, 0], forever",
                &x::HERO_FLOAT,
                rm::HOLD,
                &c::AMBIENT,
            )
            .after(0.7),
        ],
    ),
    site(
        "ONB-14",
        "SaveBeat input focus",
        &[p(
            "input scale 1→1.012 and focus shadow",
            &x::SETTLE,
            rm::MAIN,
            &c::HOVER,
        )],
    ),
    site(
        "ONB-15",
        "SaveBeat live card preview appear/disappear",
        &[p(
            "card flips up: opacity, rotateX −55°→0, y 24→0, scale .9→1; out opacity, scale .9",
            &x::SPRING_280_18,
            rm::MAIN,
            &c::MODAL,
        )],
    ),
    site(
        "ONB-16",
        "OnboardCard tilt + sheen",
        &[
            p("tilt ±9°", &x::CARD_TILT, rm::OS_SKIP, &c::FOLLOW),
            p(
                "sheen follows the pointer 1:1",
                &x::INSTANT,
                rm::OS_SKIP,
                &c::INSTANT,
            ),
        ],
    ),
    site(
        "ONB-17",
        "Stamp: card squash",
        &[p(
            "card scaleX/scaleY squash-and-stretch",
            &x::STAMP_SQUASH,
            rm::MAIN,
            &c::BURST,
        )],
    ),
    site(
        "ONB-18",
        "Stamp: green impact flash",
        &[p(
            "green overlay opacity [0, .16, 0]",
            &x::STAMP_FLASH,
            rm::UNGATED,
            &c::BURST,
        )
        .after(0.14)],
    ),
    site(
        "ONB-19",
        "Stamp: shockwave ring",
        &[p(
            "ring scale [.5, 1, 2.4], opacity [0, .85, 0]",
            &x::STAMP_RING,
            rm::MAIN,
            &c::BURST,
        )
        .after(0.16)],
    ),
    site(
        "ONB-20",
        "Stamp: particle burst",
        &[p(
            "7 dots fly 50 pt out, opacity [0, 1, 0], scale [1, 1, .3]",
            &x::T_550_EMIL,
            rm::MAIN,
            &c::BURST,
        )
        .after(0.2)],
    ),
    site(
        "ONB-21",
        "Stamp: badge slam",
        &[p(
            "badge scale 1.9→1, opacity 0→1, rotate −18°→−7°",
            &x::SLAM,
            rm::MAIN,
            &c::CELEBRATE,
        )
        .after(0.1)],
    ),
    site(
        "ONB-22",
        "SaveBeat → Summon hand-off timer",
        &[p(
            "advance 720 ms after save",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "ONB-23",
        "Keycap idle bob (Summon + Tray)",
        &[p(
            "keycaps y [0, −6, 0], forever",
            &x::KEY_BOB,
            rm::HOLD,
            &c::AMBIENT,
        )],
    ),
    site(
        "ONB-24",
        "Keycap squash + ring on summon (Summon + Tray)",
        &[
            p(
                "keycaps scaleY [1, .76, 1], y [0, 5, 0]",
                &x::KEY_SQUASH,
                rm::MAIN,
                &c::BURST,
            ),
            p(
                "ring scale .85→1.45, opacity .85→0",
                &x::T_550_EMIL,
                rm::MAIN,
                &c::BURST,
            ),
        ],
    ),
    site(
        "ONB-25",
        "Headline swap (Summon + Tray)",
        &[
            p(
                "old headline out: opacity 0, y −6, blur 5",
                &x::T_260_EMIL,
                rm::MAIN,
                &c::FADE,
            ),
            p(
                "new headline in from y 8, blur 5 (mode wait)",
                &x::T_260_EMIL,
                rm::MAIN,
                &c::FADE,
            )
            .after(0.26),
        ],
    ),
    site(
        "ONB-26",
        "Summoned card materialise",
        &[p(
            "card opacity 0→1, scale .25→1, blur 12→0",
            &x::SPRING_230_17,
            rm::MAIN,
            &c::CELEBRATE,
        )],
    ),
    site(
        "ONB-27",
        "Light burst behind summoned card",
        &[p(
            "white disc opacity 1→0, scale .3→2.2",
            &x::T_700_EMIL,
            rm::MAIN,
            &c::BURST,
        )],
    ),
    site(
        "ONB-28",
        "Portal rings",
        &[
            p(
                "ring 1 scale .4→2.6, opacity .6→0",
                &x::T_850_EMIL,
                rm::MAIN,
                &c::BURST,
            ),
            p("ring 2 scale .4→3.4", &x::T_970_EMIL, rm::MAIN, &c::BURST).after(0.05),
            p("ring 3 scale .4→4.2", &x::T_1090_EMIL, rm::MAIN, &c::BURST).after(0.1),
        ],
    ),
    site(
        "ONB-29",
        "\"Got it\" pop-in (Summon + Tray)",
        &[p(
            "button opacity 0→1, scale .85→1",
            &x::ONB_POP,
            rm::MAIN,
            &c::CELEBRATE,
        )
        .after(0.18)],
    ),
    site(
        "ONB-30",
        "SetupRow hover + \"on\" glow",
        &[p(
            "hover x 0→2; green glow shadow when on",
            &x::SETTLE,
            rm::MAIN,
            &c::HOVER,
        )],
    ),
    site(
        "ONB-31",
        "SetupRow icon chip pulse",
        &[p(
            "chip scale [1, 1.28, 1] and colours when turning on",
            &x::KEY_SQUASH,
            rm::MAIN,
            &c::POP,
        )],
    ),
    site(
        "ONB-32",
        "Accessibility \"Enable\" → check badge",
        &[
            p("Enable hover y −1", &x::FRAMER_XY, rm::MAIN, &c::PRESS),
            p("Enable press .94", &x::FRAMER_SCALE, rm::MAIN, &c::PRESS),
            p(
                "badge scale 1.7→1, opacity 0→1, rotate −16°→0",
                &x::SLAM,
                rm::MAIN,
                &c::CELEBRATE,
            ),
            p(
                "ring scale .8→2.3, opacity .9→0",
                &x::T_600_EMIL,
                rm::MAIN,
                &c::BURST,
            ),
        ],
    ),
    site(
        "ONB-33",
        "Onboarding toggle",
        &[
            p(
                "track colour rgba(0,0,0,.14) ↔ #3f7a57",
                &x::CSS_150,
                rm::MAIN_CSS,
                &c::TOGGLE,
            ),
            p("knob left 3 ↔ 21 (layout)", &x::KNOB, rm::MAIN, &c::TOGGLE),
            p("press scale .9", &x::FRAMER_SCALE, rm::MAIN, &c::PRESS),
        ],
    ),
    site(
        "ONB-34",
        "\"All systems go\" bloom",
        &[p(
            "green pill opacity .7→0, scale .5→1.9",
            &x::T_900_EMIL,
            rm::MAIN,
            &c::BURST,
        )],
    ),
    site(
        "ONB-35",
        "Finish hero pop + ring",
        &[
            p(
                "hero scale .5→1, opacity 0→1",
                &x::ONB_POP,
                rm::MAIN,
                &c::CELEBRATE,
            ),
            p(
                "ring scale .6→1.6, opacity .7→0",
                &x::T_900_EMIL,
                rm::MAIN,
                &c::BURST,
            )
            .after(0.15),
        ],
    ),
    site(
        "ONB-36",
        "Finish hero wobble",
        &[p(
            "hero rotate [0, −4°, 4°, 0], forever",
            &x::WOBBLE,
            rm::HOLD,
            &c::AMBIENT,
        )
        .after(0.8)],
    ),
    site(
        "ONB-37",
        "Finish confetti volley",
        &[p(
            "bursts at +240, +480, +620 ms",
            &x::CONFETTI,
            rm::OS_SKIP,
            &c::BURST,
        )
        .after(0.24)],
    ),
    site(
        "ONB-38",
        "LoopingCard self-typing loop",
        &[p(
            "types name and value, stamps, clears, repeats",
            &x::BEHAVIOUR,
            rm::OS_SKIP,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "ONB-39",
        "LoopingCard stamp badge",
        &[
            p(
                "badge scale 1.7→1, opacity, rotate −16°→−8°; out scale .6",
                &x::SLAM,
                rm::MAIN,
                &c::CELEBRATE,
            ),
            p(
                "ring scale .8→2.2, opacity .9→0",
                &x::T_600_EMIL,
                rm::MAIN,
                &c::BURST,
            ),
        ],
    ),
    site(
        "ONB-40",
        "LoopingCard clear blur",
        &[p(
            "card opacity 1→.7, blur →12 while clearing",
            &x::T_320_EMIL,
            rm::UNGATED,
            &c::FADE,
        )],
    ),
    site(
        "ONB-41",
        "\"Open quickboard\" exit sequence",
        &[p(
            "confetti, then the overlay exits 280 ms later",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "ONB-42",
        "Welcome curtain + drifting mesh",
        &[
            p(
                "curtain out: opacity 0, scale 1.07, blur 10",
                &x::T_600_EMIL,
                CURTAIN_RM,
                &c::FADE,
            ),
            p(
                "three mesh discs drift (.qb-drift)",
                &x::DRIFT,
                rm::HOLD,
                &c::AMBIENT,
            ),
        ],
    ),
    site(
        "ONB-43",
        "Welcome logo, wordmark, tagline, button",
        &[
            p(
                "tile scale .4→1, opacity, rotate −12°→0, blur 8→0",
                &x::SPRING_200_13,
                WELCOME_TILE_RM,
                &c::CELEBRATE,
            )
            .after(0.12),
            p(
                "wordmark opacity 0→1, y 14→0, blur 6→0",
                &x::T_500_EMIL,
                rm::MAIN,
                &c::FADE,
            )
            .after(0.5),
            p(
                "tagline opacity 0→1, y 10→0",
                &x::T_500_EMIL,
                rm::MAIN,
                &c::FADE,
            )
            .after(0.72),
            p(
                "button opacity 0→1, y 10→0, scale .9→1",
                &x::SPRING_320_22,
                rm::MAIN,
                &c::FADE,
            )
            .after(0.98),
        ],
    ),
    site(
        "ONB-44",
        "Welcome confetti + dismiss",
        &[p(
            "confetti at +650, +880, +1040 ms",
            &x::CONFETTI,
            rm::OS_SKIP,
            &c::BURST,
        )
        .after(0.65)],
    ),
];
