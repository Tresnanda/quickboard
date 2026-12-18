//! Tray (TRY), its nudge in the main window (TRY-71..74) and the commit sheet (CMT).
//!
//! The Tray window's MotionConfig is `"user"`: only the OS setting reduces
//! it ([`rm::TRAY`], [`rm::PANEL_CSS`]). The nudge and the commit sheet live
//! in the main window.

use super::super::canonical as c;
use super::super::exact as x;
use super::{p, rm, site, Site};

pub(super) static SITES: &[Site] = &[
    site(
        "TRY-01",
        "Tray window shell",
        &[p(
            "404×600 transparent floating panel; card inset 20, r18, #fbfbfa",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "TRY-02",
        "Show + position (show_tray)",
        &[p(
            "window placed top-right of the cursor screen and shown in one frame",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "TRY-03",
        "Toggle hotkey ⌥⇧Space",
        &[p(
            "open per TRY-07, close per TRY-08",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-04",
        "Hide paths (instant vs animated)",
        &[p(
            "native hides (commit, image paste) order out in one frame",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "TRY-05",
        "Focus / click-outside / keyboard",
        &[p(
            "panel becomes key only when typing is needed",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-06",
        "Header drag region",
        &[p(
            "the window follows the cursor (OS window drag)",
            &x::NATIVE,
            rm::NA,
            &c::NATIVE,
        )],
    ),
    site(
        "TRY-07",
        "Panel entrance",
        &[p(
            "card opacity 0→1, scale .9→1, y −10→0, origin top right",
            &x::SPRING_440_30,
            rm::TRAY,
            &c::PANEL,
        )],
    ),
    site(
        "TRY-08",
        "Panel exit + delayed window hide",
        &[p(
            "card opacity →0, scale →.9, y →−10; window hides at 180 ms",
            &x::TRAY_EXIT,
            rm::TRAY,
            &c::PANEL,
        )],
    ),
    site(
        "TRY-09",
        "Drop overlay fade",
        &[p(
            "dashed drop overlay opacity 0↔1",
            &x::T_160_EMIL,
            rm::UNGATED,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "TRY-10",
        "Drop overlay icon pop",
        &[p(
            "icon scale [.85, 1.08, 1], y 5→0",
            &x::RECOIL,
            rm::TRAY,
            &c::RECOIL,
        )],
    ),
    site(
        "TRY-11",
        "Drop landing sequence",
        &[p(
            "files staged one after another; rows enter per TRY-26; sound once",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-12",
        "Notice enter / exit",
        &[p(
            "notice in: opacity 0→1, y 10→0, scale .96→1; out: y →8, scale →.97",
            &x::SPRING_500_30,
            rm::TRAY,
            &c::PANEL,
        )],
    ),
    site(
        "TRY-13",
        "Notice auto-dismiss / replacement",
        &[p(
            "clears after 3200 ms if unchanged; replacements swap text in place",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-14",
        "Notice action button",
        &[p(
            "bg white/12% → white/18% on hover",
            &x::CSS_150,
            rm::PANEL_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "TRY-15",
        "View-switch pill slide (Shelf | Clipboard | Board)",
        &[p(
            "white pill slides and resizes to the active tab (layout)",
            &x::SPRING_520_36,
            rm::TRAY,
            &c::PILL,
        )],
    ),
    site(
        "TRY-16",
        "Tab label colour + count badge",
        &[
            p(
                "label colour muted → ink",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
            p(
                "count badge mounts and changes value",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
        ],
    ),
    site(
        "TRY-17",
        "Select-all button pop in/out",
        &[p(
            "button scale .6→1, opacity 0→1, and back",
            &x::SPRING_600_22,
            rm::TRAY,
            &c::POP,
        )],
    ),
    site(
        "TRY-18",
        "Select-all press + active colour",
        &[
            p(
                "press scale 1→.9→1 (the element's spring)",
                &x::SPRING_600_22,
                rm::TRAY,
                &c::PRESS,
            ),
            p(
                "active bg → ink, icon → white; hover bg and text",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
        ],
    ),
    site(
        "TRY-19",
        "Close button",
        &[
            p(
                "hover bg → black/6%, text faint → ink",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
            p("press scale →.88", &x::FRAMER_SCALE, rm::TRAY, &c::PRESS),
        ],
    ),
    site(
        "TRY-20",
        "Board controls bar mount",
        &[p(
            "bar opacity 0→1, y −6→0; unmounts instantly",
            &x::T_220_EMIL,
            rm::TRAY,
            &c::FADE,
        )],
    ),
    site(
        "TRY-21",
        "Lane bar mount",
        &[p(
            "bar opacity 0→1, y −6→0; unmounts instantly",
            &x::T_220_EMIL,
            rm::TRAY,
            &c::FADE,
        )],
    ),
    site(
        "TRY-22",
        "Clipboard search/filter bar mount",
        &[p(
            "bar opacity 0→1, y −6→0 (0.18 s, shorter than its siblings)",
            &x::T_180_EMIL,
            rm::TRAY,
            &c::FADE,
        )],
    ),
    site(
        "TRY-23",
        "Clipboard search input",
        &[p(
            "30 pt search field, no focus ring",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "TRY-24",
        "Mode crossfade (Board ↔ Shelf/Clipboard)",
        &[
            p(
                "exit opacity →0, blur →7; then enter (mode wait)",
                &x::T_200_EMIL,
                rm::UNGATED,
                &c::FADE,
            ),
            p(
                "enter opacity 0→1, blur 7→0",
                &x::T_200_EMIL,
                rm::UNGATED,
                &c::FADE,
            )
            .after(0.2),
        ],
    ),
    site(
        "TRY-25",
        "Tab crossfade (Shelf ↔ Clipboard)",
        &[
            p(
                "exit opacity →0, blur →6; then enter (mode wait)",
                &x::T_160_EMIL,
                rm::UNGATED,
                &c::FADE_QUICK,
            ),
            p(
                "enter opacity 0→1, blur 6→0",
                &x::T_160_EMIL,
                rm::UNGATED,
                &c::FADE_QUICK,
            )
            .after(0.16),
        ],
    ),
    site(
        "TRY-26",
        "Row enter",
        &[p(
            "row opacity 0→1, y 8→0, scale .97→1",
            &x::TRAY_SPRING,
            rm::TRAY,
            &c::ROW,
        )],
    ),
    site(
        "TRY-27",
        "Row exit",
        &[p(
            "row opacity →0, scale →.94 (framer easeOut, not easeInOut)",
            &x::T_160_EASE_OUT,
            rm::TRAY,
            &c::ROW,
        )],
    ),
    site(
        "TRY-28",
        "Row layout reflow",
        &[p(
            "rows FLIP to their new positions (layout)",
            &x::TRAY_SPRING,
            rm::TRAY,
            &c::ROW,
        )],
    ),
    site(
        "TRY-29",
        "Row hover / selected background",
        &[p(
            "hover bg → black/4%; selected #edeff5",
            &x::CSS_150,
            rm::PANEL_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "TRY-30",
        "Row press",
        &[p(
            "row scale 1→.985→1 (inherits the row spring)",
            &x::TRAY_SPRING,
            rm::TRAY,
            &c::PRESS,
        )],
    ),
    site(
        "TRY-31",
        "Row cursor + tooltip hint",
        &[p(
            "cursor and native title tooltip",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "TRY-32",
        "Selection checkbox reveal",
        &[p(
            "checkbox opacity 0→1 on row hover",
            &x::CSS_150,
            rm::PANEL_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "TRY-33",
        "Checkbox fill + check glyph pop",
        &[
            p(
                "box fill → ink; border width switches instantly",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
            p(
                "check glyph scale .3→1, opacity 0→1",
                &x::SPRING_600_24,
                rm::TRAY,
                &c::POP,
            ),
        ],
    ),
    site(
        "TRY-34",
        "Icon/thumbnail tile hover scale",
        &[p(
            "tile scale 1→1.08 on hover",
            &x::SPRING_400_18,
            rm::TRAY,
            &c::POP,
        )],
    ),
    site(
        "TRY-35",
        "Thumbnail fade-in",
        &[p(
            "thumbnail opacity 0→1; placeholder swaps instantly",
            &x::T_250_EMIL,
            rm::UNGATED,
            &c::FADE,
        )],
    ),
    site(
        "TRY-36",
        "Paste success flash overlay",
        &[p(
            "green overlay opacity [0, 1, 0], scale .96→1 (framer easeOut per segment)",
            &x::FLASH,
            rm::TRAY,
            &c::FLASH,
        )],
    ),
    site(
        "TRY-37",
        "Paste success check badge swap",
        &[
            p(
                "actions span opacity →0",
                &x::FRAMER_OPACITY,
                rm::UNGATED,
                &c::FADE_QUICK,
            ),
            p(
                "badge opacity 0→1, scale .4→1, rotate; exits the same way",
                &x::SPRING_600_18,
                rm::TRAY,
                &c::POP,
            )
            .after(0.3),
        ],
    ),
    site(
        "TRY-38",
        "Row action buttons",
        &[
            p(
                "actions span opacity 0→1 on mount (always visible in practice)",
                &x::FRAMER_OPACITY,
                rm::UNGATED,
                &c::FADE_QUICK,
            ),
            p("button hover bg", &x::INSTANT, rm::NA, &c::INSTANT),
            p("button press scale", &x::FRAMER_SCALE, rm::TRAY, &c::PRESS),
        ],
    ),
    site(
        "TRY-39",
        "Paste sequence timing",
        &[p(
            "paste ≥ 140 ms settle, then flash; sound on click",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-40",
        "Lane chip press + sliding active pill",
        &[
            p(
                "chip press scale →.93",
                &x::SPRING_600_26,
                rm::TRAY,
                &c::PRESS,
            ),
            p(
                "ink pill slides between chips (layout)",
                &x::SPRING_520_36,
                rm::TRAY,
                &c::PILL,
            ),
        ],
    ),
    site(
        "TRY-41",
        "Lane chip inactive hover / text colour",
        &[p(
            "bg black/5% → 8%; text muted → white on activation",
            &x::CSS_150,
            rm::PANEL_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "TRY-42",
        "Lane options (⋯) button + menu",
        &[
            p("dots button hover", &x::CSS_150, rm::PANEL_CSS, &c::HOVER),
            p(
                "menu opacity 0→1, scale .92→1, y −4→0; no exit",
                &x::T_140_EMIL,
                rm::TRAY,
                &c::FADE_QUICK,
            ),
        ],
    ),
    site(
        "TRY-43",
        "Lane create / rename input",
        &[p(
            "input pill appears with autofocus",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "TRY-44",
        "New lane \"+\" button",
        &[p(
            "bg black/5% → 8%, icon muted → ink",
            &x::CSS_150,
            rm::PANEL_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "TRY-45",
        "Per-row Move-to-lane button",
        &[
            p(
                "bg and icon colour on hover",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
            p(
                "chevron rotates 0→180° while open",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
        ],
    ),
    site(
        "TRY-46",
        "Per-row Move menu",
        &[
            p(
                "menu opacity 0→1, scale .96→1, y −3→0; its exit never plays",
                &x::T_120_EMIL,
                rm::TRAY,
                &c::FADE_QUICK,
            ),
            p("item hover", &x::CSS_150, rm::PANEL_CSS, &c::HOVER),
        ],
    ),
    site(
        "TRY-47",
        "Move side-effects",
        &[p(
            "selection clears, rows exit, notice with Undo",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-48",
        "Footer action bar collapse",
        &[p(
            "footer opacity and height 0↔auto (framer easeOut); 8 pt padding jumps",
            &x::T_180_EASE_OUT,
            rm::UNGATED,
            &c::FADE,
        )],
    ),
    site(
        "TRY-49",
        "\"Save to board\" button",
        &[p(
            "press scale →.95; label swaps instantly",
            &x::FRAMER_SCALE,
            rm::TRAY,
            &c::PRESS,
        )],
    ),
    site(
        "TRY-50",
        "Footer Move menu",
        &[
            p(
                "button hover and chevron rotate",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
            p(
                "popover in: opacity 0→1, y 6→0, scale .97→1; out: y 4, scale .98 (framer easeOut)",
                &x::T_140_EASE_OUT,
                rm::TRAY,
                &c::FADE_QUICK,
            ),
        ],
    ),
    site(
        "TRY-51",
        "Clear shelf button",
        &[
            p("hover bg black/5%", &x::CSS_150, rm::PANEL_CSS, &c::HOVER),
            p("press scale →.95", &x::FRAMER_SCALE, rm::TRAY, &c::PRESS),
        ],
    ),
    site(
        "TRY-52",
        "Pause / Resume History button",
        &[
            p("hover bg black/5%", &x::CSS_150, rm::PANEL_CSS, &c::HOVER),
            p(
                "press scale →.95; label swaps instantly",
                &x::FRAMER_SCALE,
                rm::TRAY,
                &c::PRESS,
            ),
        ],
    ),
    site(
        "TRY-53",
        "Clear-clips menu",
        &[
            p(
                "button hover and chevron rotate",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
            p(
                "popover in and out as TRY-50 (framer easeOut)",
                &x::T_140_EASE_OUT,
                rm::TRAY,
                &c::FADE_QUICK,
            ),
        ],
    ),
    site(
        "TRY-54",
        "Board-mode footer",
        &[
            p(
                "hint text swaps; Clear appears instantly",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(
                "Clear button hover bg",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
        ],
    ),
    site(
        "TRY-55",
        "Environment picker + menu",
        &[
            p(
                "button hover and chevron rotate",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
            p(
                "menu opacity 0→1, scale .92→1, y −4→0; no exit",
                &x::T_140_EMIL,
                rm::TRAY,
                &c::FADE_QUICK,
            ),
        ],
    ),
    site(
        "TRY-56",
        "Category / filter chip (CatChip)",
        &[
            p("press scale →.93", &x::SPRING_600_26, rm::TRAY, &c::PRESS),
            p(
                "active and hover colours",
                &x::CSS_150,
                rm::PANEL_CSS,
                &c::HOVER,
            ),
        ],
    ),
    site(
        "TRY-57",
        "Empty-state icon bob (LaneEmpty)",
        &[p(
            "icon y [0, −5, 0], forever",
            &x::BOB,
            rm::TRAY,
            &c::AMBIENT,
        )],
    ),
    site(
        "TRY-58",
        "Clipboard-off empty state + \"Turn on\"",
        &[p(
            "\"Turn on\" press scale →.96; state swaps instantly",
            &x::FRAMER_SCALE,
            rm::TRAY,
            &c::PRESS,
        )],
    ),
    site(
        "TRY-59",
        "Clip row enter / exit / layout / press / hover",
        &[
            p(
                "enter opacity 0→1, y 8→0, scale .97→1; layout; press .985",
                &x::TRAY_SPRING,
                rm::TRAY,
                &c::ROW,
            ),
            p(
                "exit opacity →0, scale →.94 (framer easeOut)",
                &x::T_160_EASE_OUT,
                rm::TRAY,
                &c::ROW,
            ),
            p("hover bg black/4%", &x::CSS_150, rm::PANEL_CSS, &c::HOVER),
        ],
    ),
    site(
        "TRY-60",
        "Clip paste flash",
        &[p(
            "green overlay opacity [0, 1, 0], scale .96→1",
            &x::FLASH,
            rm::TRAY,
            &c::FLASH,
        )],
    ),
    site(
        "TRY-61",
        "Clip row action buttons",
        &[
            p(
                "hover bg black/6%, Remove text rose",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p("press scale →.85", &x::FRAMER_SCALE, rm::TRAY, &c::PRESS),
        ],
    ),
    site(
        "TRY-62",
        "Clip Stage / Save side-effects",
        &[p(
            "stage or save; badge count changes; notice",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-63",
        "Drag-out initiation",
        &[p(
            "the source row doesn't change",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "TRY-64",
        "Drag preview images (canvas-baked)",
        &[p(
            "static white r14 preview cards",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "TRY-65",
        "Native drag session behaviour",
        &[p(
            "preview centred on the cursor; AppKit slides it back on cancel",
            &x::NATIVE,
            rm::NA,
            &c::NATIVE,
        )],
    ),
    site(
        "TRY-66",
        "Confidential items skipped on drag",
        &[p("notice per TRY-12", &x::BEHAVIOUR, rm::NA, &c::BEHAVIOUR)],
    ),
    site(
        "TRY-67",
        "Self-drop suppression",
        &[p(
            "no drop overlay until 120 ms after the drag ends",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-68",
        "Shared Ghost/recoil constants (use-drag-out.ts)",
        &[
            p(
                "GRAB_TRANSITION: row/card dim (framer easeOut)",
                &x::GRAB,
                rm::NA,
                &c::GHOST,
            ),
            p(
                "RECOIL_TRANSITION: thumbnail squash-and-return",
                &x::RECOIL,
                rm::NA,
                &c::RECOIL,
            ),
        ],
    ),
    site(
        "TRY-69",
        "Tray sound effects",
        &[p(
            "move, paste and save sounds",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-70",
        "Clipboard capture / dedupe / caps",
        &[p(
            "a new clip row enters at the top (TRY-59)",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "TRY-71",
        "Nudge pill enter / exit",
        &[p(
            "pill in: opacity 0→1, y −16→0, scale .96→1; out: y −12, scale .97",
            &x::SETTLE,
            rm::MAIN,
            &c::PANEL,
        )],
    ),
    site(
        "TRY-72",
        "Nudge count pop",
        &[p(
            "count scale .6→1, opacity 0→1",
            &x::SPRING_600_22,
            rm::MAIN,
            &c::POP,
        )],
    ),
    site(
        "TRY-73",
        "Nudge buttons",
        &[
            p("\"Review\" hover bg", &x::CSS_150, rm::MAIN_CSS, &c::HOVER),
            p("presses scale →.96", &x::FRAMER_SCALE, rm::MAIN, &c::PRESS),
        ],
    ),
    site(
        "TRY-74",
        "Nudge visibility logic",
        &[p("shows per TRY-71", &x::BEHAVIOUR, rm::NA, &c::BEHAVIOUR)],
    ),
    site(
        "CMT-01",
        "Overlay fade",
        &[p(
            "scrim black/40 + blur 3 opacity 0↔1 (framer easeOut)",
            &x::T_200_EASE_OUT,
            rm::UNGATED,
            &c::SCRIM,
        )],
    ),
    site(
        "CMT-02",
        "Sheet enter / exit",
        &[p(
            "card in: opacity 0→1, scale .93→1, y 12→0; out: opacity 0, scale .97, y 6",
            &x::D_500_16,
            rm::MODAL_CARD,
            &c::MODAL,
        )],
    ),
    site(
        "CMT-03",
        "Header close button",
        &[
            p(
                "press scale .96 (.qb-press)",
                &x::T_140_EMIL,
                rm::QB_PRESS,
                &c::PRESS,
            ),
            p(
                "hover colours (transition killed by .qb-press)",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
        ],
    ),
    site(
        "CMT-04",
        "Commit row enter / layout / exit",
        &[
            p(
                "row in: opacity 0→1 (or .45), y 6→0; layout",
                &x::SPRING_520_38,
                rm::MAIN,
                &c::ROW,
            ),
            p(
                "row out: opacity 0, scale .96 (framer easeOut)",
                &x::T_140_EASE_OUT,
                rm::MAIN,
                &c::ROW,
            ),
        ],
    ),
    site(
        "CMT-05",
        "Skip / include toggle",
        &[
            p(
                "row opacity 1↔.45",
                &x::SPRING_520_38,
                rm::UNGATED,
                &c::FADE_QUICK,
            ),
            p(
                "button colours and icon swap",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(
                "press scale .96 (.qb-press)",
                &x::T_140_EMIL,
                rm::QB_PRESS,
                &c::PRESS,
            ),
        ],
    ),
    site(
        "CMT-06",
        "Title input (skipped state)",
        &[p(
            "disabled with line-through",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "CMT-07",
        "Commit button states",
        &[
            p(
                "disabled opacity and done green (transition killed by .qb-press)",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(
                "press scale .96 (.qb-press)",
                &x::T_140_EMIL,
                rm::QB_PRESS,
                &c::PRESS,
            ),
        ],
    ),
    site(
        "CMT-08",
        "Commit button label swap",
        &[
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
        ],
    ),
    site(
        "CMT-09",
        "Submit sequence",
        &[p(
            "commit, done state, close after 520 ms",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "CMT-10",
        "Auto-close / cancel cleanup",
        &[p(
            "closes with the CMT-02 exit",
            &x::D_500_16,
            rm::MODAL_CARD,
            &c::MODAL,
        )],
    ),
    site(
        "CMT-11",
        "Opening from the tray (cross-window hand-off)",
        &[p(
            "Tray hides natively, then the sheet enters per CMT-02",
            &x::NATIVE,
            rm::NA,
            &c::NATIVE,
        )],
    ),
];
