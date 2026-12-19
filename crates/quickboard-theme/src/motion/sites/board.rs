//! App-global providers (GLB), the main board (BRD) and the shared UI
//! primitives (UI, dead code in v0.2.5 but catalogued).
//!
//! The main window's framer motion follows MotionConfig ([`rm::MAIN`]); CSS
//! follows both signals ([`rm::MAIN_CSS`]). Toasts and confetti sit outside
//! MotionConfig ([`rm::UNGATED`]).

use super::super::canonical as c;
use super::super::exact as x;
use super::super::Stagger;
use super::{p, rm, site, Site};

const PRESS_QB: &str = "press scale .96 (.qb-press)";

pub(super) static SITES: &[Site] = &[
    site(
        "GLB-01",
        "Provider stack and reduced-motion wiring",
        &[p(
            "sets data-reduce-motion, data-density and the MotionConfig",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "GLB-02",
        "Toast enter",
        &[p(
            "toast opacity 0→1, y 22→0, scale .9→1, blur 4→0 (all on the spring)",
            &x::TOAST,
            rm::UNGATED,
            &c::PANEL,
        )],
    ),
    site(
        "GLB-03",
        "Toast exit, auto-dismiss and cap",
        &[p(
            "toast out: opacity 0, y 10, scale .92, blur 2; after 2200 ms, max 3",
            &x::TOAST,
            rm::UNGATED,
            &c::PANEL,
        )],
    ),
    site(
        "GLB-04",
        "Toast stacking reflow",
        &[p(
            "remaining toasts FLIP to their new slots (layout)",
            &x::TOAST,
            rm::UNGATED,
            &c::PANEL,
        )],
    ),
    site(
        "GLB-05",
        "Copy-failure toast icon shake",
        &[p(
            "fingerprint x [0, −2.5, 2.5, −2, 2, 0]",
            &x::SHAKE,
            rm::OS_SKIP,
            &c::SHAKE,
        )],
    ),
    site(
        "GLB-06",
        "Confetti burst",
        &[p(
            "28 particles: x linear to dx, y [0, up, up+190], opacity [1, 1, 0], spin",
            &x::CONFETTI,
            rm::UNGATED,
            &c::BURST,
        )],
    ),
    site(
        "GLB-07",
        "Milestone celebration",
        &[
            p(
                "two corner bursts at 0, a centre burst at +180 ms",
                &x::CONFETTI,
                rm::UNGATED,
                &c::BURST,
            ),
            p("gold toast", &x::TOAST, rm::UNGATED, &c::PANEL),
        ],
    ),
    site(
        "GLB-08",
        "Mint mark (new-row highlight timer)",
        &[p(
            "mintedId clears after 1500 ms; the visual is BRD-55",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "GLB-09",
        "Shader bake → cover swap (folder cards, avatar)",
        &[p(
            "background swaps instantly from the flow cover to the bake",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "GLB-10",
        "Flow-shader cover (synchronous base layer)",
        &[p(
            "static cover rendered once",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "GLB-11",
        "ShaderHeader (live animated gradient in modal headers)",
        &[p(
            "live gradient on its own clock; static covers in Rune (approved)",
            &x::SHADER_CLOCK,
            rm::UNGATED,
            &c::STATIC,
        )],
    ),
    site(
        "BRD-01",
        "Route crossfade (Home ↔ Settings)",
        &[
            p(
                "old route opacity →0, blur →6",
                &x::T_240_EMIL,
                rm::UNGATED,
                &c::FADE,
            ),
            p(
                "new route opacity 0→1, blur 6→0.01, after the exit (mode wait)",
                &x::T_240_EMIL,
                rm::UNGATED,
                &c::FADE,
            )
            .after(0.24),
        ],
    ),
    site(
        "BRD-02",
        "Accessibility banner in/out",
        &[p(
            "banner in: opacity 0→1, y −16→0, scale .96→1; out: y −12, scale .97",
            &x::SETTLE,
            rm::MAIN,
            &c::PANEL,
        )],
    ),
    site(
        "BRD-03",
        "Accessibility banner buttons",
        &[
            p(
                "presses: ink pill .96, dismiss .9",
                &x::FRAMER_SCALE,
                rm::MAIN,
                &c::PRESS,
            ),
            p(
                "dismiss hover bg → black/5%",
                &x::CSS_150,
                rm::MAIN_CSS,
                &c::HOVER,
            ),
        ],
    ),
    site(
        "BRD-04",
        "Update banner in/out",
        &[p("as BRD-02", &x::SETTLE, rm::MAIN, &c::PANEL)],
    ),
    site(
        "BRD-05",
        "Update download progress fill",
        &[p(
            "fill width 0 → progress",
            &x::T_300_EASE_OUT,
            rm::MAIN,
            &c::FADE,
        )],
    ),
    site(
        "BRD-06",
        "Update banner buttons",
        &[
            p(
                "presses: install .96, dismiss .9",
                &x::FRAMER_SCALE,
                rm::MAIN,
                &c::PRESS,
            ),
            p("dismiss hover bg", &x::CSS_150, rm::MAIN_CSS, &c::HOVER),
        ],
    ),
    site(
        "BRD-07",
        "\"New item\" magnetic pull",
        &[p(
            "x = dx·0.2, y = dy·0.32 toward the cursor; back to 0 on leave",
            &x::MAGNET,
            rm::OS_SKIP,
            &c::FOLLOW,
        )],
    ),
    site(
        "BRD-08",
        "\"New item\" press",
        &[p(
            "scale 1→.96→1, composed with the pull",
            &x::FRAMER_SCALE,
            rm::MAIN,
            &c::PRESS,
        )],
    ),
    site(
        "BRD-09",
        "\"New item\" sheen sweep",
        &[p(
            "sheen translateX −130%→130% on hover, back on leave",
            &x::T_700_EMIL,
            rm::OS_SKIP_APP_INSTANT,
            &c::SHEEN,
        )],
    ),
    site(
        "BRD-10",
        "\"Quick find\" row hover / press",
        &[
            p("hover bg → black/4%", &x::INSTANT, rm::NA, &c::INSTANT),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "BRD-11",
        "Nav row hover / press / active text",
        &[
            p(
                "hover bg; active weight, text and icon colour",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "BRD-12",
        "Active pill slide (top nav group, layoutId sb-nav)",
        &[p(
            "white pill moves and resizes to the active row (layout)",
            &x::SPRING_420_34,
            rm::MAIN,
            &c::PILL,
        )],
    ),
    site(
        "BRD-13",
        "Active pill slide (environment group, layoutId sb-env)",
        &[p(
            "env pill moves and resizes (layout)",
            &x::SPRING_420_34,
            rm::MAIN,
            &c::PILL,
        )],
    ),
    site(
        "BRD-14",
        "Sidebar count badges (slot-text roll)",
        &[p(
            "digits roll down, 45 ms apart; badge unmounts at 0",
            &x::SLOT_ROLL,
            rm::MAIN_CSS,
            &c::ROLL,
        )
        .stagger(Stagger::new(0.0, 0.045))],
    ),
    site(
        "BRD-15",
        "\"Environments\" chevron rotate",
        &[p(
            "chevron rotate 0 ↔ −90°",
            &x::CSS_200,
            rm::MAIN_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "BRD-16",
        "Environment list collapse / expand",
        &[p(
            "list height 0↔auto, opacity 0↔1",
            &x::T_260_EMIL,
            rm::MAIN,
            &c::FADE,
        )],
    ),
    site(
        "BRD-17",
        "\"New environment\" (+) button",
        &[
            p(
                "hover bg → black/6%, icon fainter → ink",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "BRD-18",
        "Environment row \"Manage\" (…) reveal",
        &[
            p(
                "reveal opacity 0→1 (transition killed by .qb-press); hover text",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(
                "press scale .96 replaces −translate-y-1/2: drops ~11 pt",
                &x::T_140_EMIL,
                rm::QB_PRESS,
                &c::PRESS,
            ),
        ],
    ),
    site(
        "BRD-19",
        "Profile card",
        &[
            p(
                "hover bg white → #fafafc; avatar cover swap",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "BRD-20",
        "Back button reveal (folder open)",
        &[p(
            "back button opacity 0→1, width 0→28",
            &x::T_240_EMIL,
            rm::MAIN,
            &c::FADE,
        )],
    ),
    site(
        "BRD-21",
        "Title swap (greeting / folder name / \"Favorites\")",
        &[
            p(
                "old title opacity →0, blur →5",
                &x::T_240_EMIL,
                rm::UNGATED,
                &c::FADE,
            ),
            p(
                "new title opacity 0→1, blur 5→0 (mode wait)",
                &x::T_240_EMIL,
                rm::UNGATED,
                &c::FADE,
            )
            .after(0.24),
        ],
    ),
    site(
        "BRD-22",
        "Subtitle item count (slot-text roll)",
        &[p(
            "digits roll down 45 ms apart; cell width max(140, d·0.6) ms (0.2,0,0,1)",
            &x::SLOT_ROLL,
            rm::MAIN_CSS,
            &c::ROLL,
        )
        .stagger(Stagger::new(0.0, 0.045))],
    ),
    site(
        "BRD-23",
        "Search field",
        &[p(
            "no focus styles; caret only",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "BRD-24",
        "Type-filter trigger",
        &[
            p(
                "hover bg → black/2%; label swaps",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "BRD-25",
        "Type-filter dropdown open / close",
        &[p(
            "menu opacity 0↔1, scale .95↔1 (CSS keyframes, `ease`)",
            &x::CSS_EASE_150,
            rm::MAIN_CSS,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "BRD-26",
        "Type-filter items",
        &[p(
            "highlight bg → black/4%",
            &x::CSS_150,
            rm::MAIN_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "BRD-27",
        "Tray button hover lift / press",
        &[
            p(
                "hover y 0→−1, press scale .96",
                &x::SETTLE,
                rm::MAIN,
                &c::PRESS,
            ),
            p("hover bg → black/2%", &x::INSTANT, rm::NA, &c::INSTANT),
        ],
    ),
    site(
        "BRD-28",
        "Tray first-run pulse dot (enter / exit)",
        &[p(
            "dot scale 0→1, opacity 0→1 and back (springs opacity too)",
            &x::SPRING_500_20,
            rm::MAIN,
            &c::POP,
        )],
    ),
    site(
        "BRD-29",
        "Tray pulse ping halo",
        &[p(
            "halo scale →2, opacity →0, forever (Tailwind ping)",
            &x::PING,
            rm::OS_SKIP_APP_INSTANT,
            &c::AMBIENT,
        )],
    ),
    site(
        "BRD-30",
        "View zoom transition (folder in/out, Home ↔ Favorites)",
        &[p(
            "views cross-zoom: opacity, blur 18, scale .56 (folder) or 1.1 (home), simultaneous",
            &x::T_400_EMIL,
            rm::MAIN,
            &c::ZOOM,
        )],
    ),
    site(
        "BRD-31",
        "Folder zoom origin",
        &[p(
            "transform origin at the clicked card's centre",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "BRD-32",
        "Folder background re-raster nudge",
        &[p(
            "0.5 pt background nudge to make WebKit repaint; not needed in Rune",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "BRD-33",
        "Item rows enter / exit / reorder",
        &[p(
            "row opacity 0→1, y 8→0; exit opacity; layout FLIP; delay min(i,12)·20 ms",
            &x::T_280_EMIL,
            rm::MAIN,
            &c::ROW,
        )
        .stagger(Stagger::new(0.0, 0.02).capped(12))],
    ),
    site(
        "BRD-34",
        "Item list container resize",
        &[p(
            "list box size and position (framer default layout)",
            &x::FRAMER_LAYOUT,
            rm::MAIN,
            &c::ROW,
        )],
    ),
    site(
        "BRD-35",
        "Section blocks appear / disappear",
        &[p(
            "sections and folder cards mount and unmount instantly",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "BRD-36",
        "Empty state entrance",
        &[p(
            "tile, heading, text, CTA: opacity 0→1, y 10→0 at 50/140/230/320 ms",
            &x::T_420_EMIL,
            rm::MAIN,
            &c::STORY,
        )
        .stagger(Stagger::new(0.05, 0.09))],
    ),
    site(
        "BRD-37",
        "Empty-state floating glyph",
        &[p(
            "glyph y 0→−6→0, forever (.qb-float)",
            &x::FLOAT,
            rm::HOLD,
            &c::AMBIENT,
        )],
    ),
    site(
        "BRD-38",
        "Empty-state CTA \"Add your first item\"",
        &[
            p(
                "sheen on hover",
                &x::T_700_EMIL,
                rm::OS_SKIP_APP_INSTANT,
                &c::SHEEN,
            ),
            p(
                "press: none (.qb-press loses to framer's inline transform)",
                &x::STATIC,
                rm::NA,
                &c::PRESS,
            ),
        ],
    ),
    site(
        "BRD-39",
        "Environment switching (composite)",
        &[p(
            "pill slide, view zoom from Favorites, row stagger, count roll",
            &x::BEHAVIOUR,
            rm::NA,
            &c::BEHAVIOUR,
        )],
    ),
    site(
        "BRD-40",
        "Folder 3D tilt",
        &[p(
            "rotateX/Y ±4.5° toward the pointer, perspective 700",
            &x::TILT,
            rm::OS_SKIP,
            &c::FOLLOW,
        )],
    ),
    site(
        "BRD-41",
        "Folder cursor spotlight",
        &[
            p(
                "spotlight follows the cursor 1:1",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(
                "spotlight opacity 0→1 on hover",
                &x::CSS_200,
                rm::OS_SKIP_APP_INSTANT,
                &c::HOVER,
            ),
        ],
    ),
    site(
        "BRD-42",
        "Folder hover lift / press",
        &[p(
            "hover y 0→−4, press scale .985",
            &x::SPRING_350_25,
            rm::OS_SKIP_APP_SNAP,
            &c::LIFT,
        )],
    ),
    site(
        "BRD-43",
        "Folder hover shadow",
        &[p(
            "shadow card → card-hover (.qb-card-hover)",
            &x::T_280_EMIL,
            rm::MAIN_CSS,
            &c::LIFT,
        )],
    ),
    site(
        "BRD-44",
        "Folder \"Edit\" (…) button",
        &[
            p(
                "reveal on card hover and hover bg (transitions killed by .qb-press)",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "BRD-45",
        "Folder cover swap",
        &[p(
            "flow cover → bake, photo over the tile colour, no fade",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "BRD-46",
        "Row hover background",
        &[p("row bg → #f6f6f9", &x::CSS_150, rm::MAIN_CSS, &c::HOVER)],
    ),
    site(
        "BRD-47",
        "Row actions reveal",
        &[p(
            "actions opacity 0→1 on row hover",
            &x::CSS_150,
            rm::MAIN_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "BRD-48",
        "Copy icon → check crossfade",
        &[p(
            "check in: scale .25→1, opacity, blur 4→0; copy out reversed",
            &x::D_300_0,
            rm::MAIN,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "BRD-49",
        "\"Copied to clipboard\" line and toast",
        &[
            p(
                "secondary line swaps for 1200 ms",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p("green toast per GLB-02", &x::TOAST, rm::UNGATED, &c::PANEL),
        ],
    ),
    site(
        "BRD-50",
        "Favorite star pop",
        &[p(
            "star scale [1, 1.4, 1], rotate [0, −14°, 0]; colour swaps instantly",
            &x::STAR_POP,
            rm::OS_SKIP_APP_INSTANT,
            &c::BURST,
        )],
    ),
    site(
        "BRD-51",
        "Favorite spark burst",
        &[p(
            "7 gold dots fly 12–18 pt out, scale [.3, 1, 0], opacity [1, 1, 0]",
            &x::SPARKS,
            rm::OS_SKIP_APP_SNAP,
            &c::BURST,
        )],
    ),
    site(
        "BRD-52",
        "Pin / unpin feedback (confetti and toasts)",
        &[
            p(
                "confetti at the star (pin only)",
                &x::CONFETTI,
                rm::OS_SKIP,
                &c::BURST,
            ),
            p("gold or default toast", &x::TOAST, rm::UNGATED, &c::PANEL),
        ],
    ),
    site(
        "BRD-53",
        "Pin toggle → row changes section (composite)",
        &[p(
            "row leaves one list and enters the Pinned list (BRD-33)",
            &x::T_280_EMIL,
            rm::MAIN,
            &c::ROW,
        )],
    ),
    site(
        "BRD-54",
        "Row favorite / copy buttons: hover and press",
        &[p(
            "hover bg → black/6%; star colour; no press",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "BRD-55",
        "New-row mint highlight",
        &[p(
            "tile-tint bg fades out while the row rises 9 pt and fades in (.qb-mint-row)",
            &x::MINT_ROW,
            rm::OS_SKIP_APP_INSTANT,
            &c::BURST,
        )],
    ),
    site(
        "BRD-56",
        "Drag-out: row dims to ghost",
        &[p(
            "row opacity 1→.45 and back",
            &x::GRAB,
            rm::UNGATED,
            &c::GHOST,
        )],
    ),
    site(
        "BRD-57",
        "Drag-out: thumbnail recoil",
        &[p(
            "thumb scale [1, .84, 1]",
            &x::RECOIL,
            rm::MAIN,
            &c::RECOIL,
        )],
    ),
    site(
        "BRD-58",
        "Drag-out: native drag preview",
        &[p(
            "AppKit preview lifts off the thumbnail; slides back on cancel",
            &x::NATIVE,
            rm::NA,
            &c::NATIVE,
        )],
    ),
    site(
        "BRD-59",
        "Thumbnail pop-in",
        &[p(
            "icon replaced by the image, no fade",
            &x::INSTANT,
            rm::NA,
            &c::INSTANT,
        )],
    ),
    site(
        "BRD-60",
        "File drop onto the board",
        &[p(
            "no drop target; drops are ignored",
            &x::STATIC,
            rm::NA,
            &c::STATIC,
        )],
    ),
    site(
        "BRD-61",
        "Keyboard focus on board elements",
        &[p("default focus ring", &x::INSTANT, rm::NA, &c::INSTANT)],
    ),
    site(
        "BRD-62",
        "Item card tilt, spotlight, lift, press, shadow",
        &[
            p("tilt ±4.5°", &x::TILT, rm::OS_SKIP, &c::FOLLOW),
            p(
                "spotlight opacity",
                &x::CSS_200,
                rm::OS_SKIP_APP_INSTANT,
                &c::HOVER,
            ),
            p(
                "hover y −4 (0.3 s easeOut tween)",
                &x::FRAMER_HOVER_Y,
                rm::OS_SKIP_APP_SNAP,
                &c::LIFT,
            ),
            p(
                "press scale .985 on the recoil curve",
                &x::RECOIL,
                rm::OS_SKIP_APP_SNAP,
                &c::RECOIL,
            ),
            p(
                "hover shadow (.qb-card-hover)",
                &x::T_280_EMIL,
                rm::MAIN_CSS,
                &c::LIFT,
            ),
        ],
    ),
    site(
        "BRD-63",
        "Item card grab (drag-out)",
        &[
            p("card scale [1, .84, 1]", &x::RECOIL, rm::MAIN, &c::RECOIL),
            p("card opacity 1→.45", &x::GRAB, rm::UNGATED, &c::GHOST),
        ],
    ),
    site(
        "BRD-64",
        "Item card copy pulse ring",
        &[p(
            "green ring opacity [0, 1, 0], scale .97→1.01",
            &x::COPY_PULSE,
            rm::MAIN,
            &c::FLASH,
        )],
    ),
    site(
        "BRD-65",
        "Item card action buttons",
        &[
            p(
                "copy reveal and favourite hover (transitions killed by .qb-press)",
                &x::INSTANT,
                rm::NA,
                &c::INSTANT,
            ),
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
        ],
    ),
    site(
        "BRD-66",
        "Combobox (free-text with suggestions)",
        &[
            p(
                "input focus border and ring (.qb-input)",
                &x::T_140_EMIL,
                rm::MAIN_CSS,
                &c::HOVER,
            ),
            p(
                "suggestion popup appears and disappears",
                &x::INSTANT,
                rm::NA,
                &c::FADE_QUICK,
            ),
            p("option highlight", &x::CSS_150, rm::MAIN_CSS, &c::HOVER),
        ],
    ),
    site(
        "BRD-67",
        "Select (styled single-select)",
        &[
            p(PRESS_QB, &x::T_140_EMIL, rm::QB_PRESS, &c::PRESS),
            p(
                "chevron rotate 0→180°",
                &x::CSS_150,
                rm::MAIN_CSS,
                &c::HOVER,
            ),
            p(
                "popup appears and disappears; option hover",
                &x::INSTANT,
                rm::NA,
                &c::FADE_QUICK,
            ),
        ],
    ),
    site(
        "UI-01",
        "Button",
        &[p(
            "colours and press scale .96 (140 ms); OS reduce keeps a 150 ms colour fade",
            &x::T_140_EMIL,
            rm::QB_PRESS,
            &c::PRESS,
        )],
    ),
    site(
        "UI-02",
        "Tooltip content",
        &[p(
            "fade + zoom 95% + 8 pt side slide (CSS `ease`)",
            &x::CSS_EASE_150,
            rm::MAIN_CSS,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "UI-03",
        "DropdownMenu content / sub-content",
        &[p(
            "fade + zoom 95% + 8 pt side slide (CSS `ease`)",
            &x::CSS_EASE_150,
            rm::MAIN_CSS,
            &c::FADE_QUICK,
        )],
    ),
    site(
        "UI-04",
        "DropdownMenu items",
        &[p(
            "highlight bg and text",
            &x::CSS_150,
            rm::MAIN_CSS,
            &c::HOVER,
        )],
    ),
    site(
        "UI-05",
        "Switch",
        &[p(
            "track colour and thumb translateX 0↔20",
            &x::CSS_150,
            rm::MAIN_CSS,
            &c::TOGGLE,
        )],
    ),
    site(
        "UI-06",
        "Input / Textarea",
        &[p("focus ring", &x::INSTANT, rm::NA, &c::INSTANT)],
    ),
    site(
        "UI-07",
        "Badge",
        &[p("hover bg", &x::CSS_150, rm::MAIN_CSS, &c::HOVER)],
    ),
    site(
        "UI-08",
        "Label",
        &[p("static", &x::STATIC, rm::NA, &c::STATIC)],
    ),
];
