# M5 parity: the main window

The board, its sidebar, the detail modal, the New/Edit sheet, the environment modal, the folder
and profile editors, the ⌘K palette and the banners, rendered headlessly on fedora (`--demo`,
2×, `QUICKBOARD_DEMO_HOUR=19` so the greeting reads "Good evening" like the reference) and
compared with v0.2.5's captures in `reference/m0/screens/`. Method as M3: render each reference
state, put reference | ours | difference ×4 side by side, measure edges, fix until only text
rendering, icon glyphs and the approved new covers differ.

Differences that are not port bugs, and show in every image:

- **Covers.** Folder cards and modal headers use core's generated Silk/Dither covers (approved
  for M5); the reference baked a ShaderGradient. Colours and grain differ by design.
- **Text and glyphs.** Rune's text rasteriser and Hugeicons (via the theme's Lucide map) against
  WebKit and Lucide: glyph outlines differ, and some text lines sit up to 1.5 pt apart where line
  boxes round differently.
- **Traffic lights.** Headless renders don't draw them; the window places them at (18, 9) pt,
  the reference's spot (Mac checklist).
- **Data.** The reference was captured on its own seeded data: some items were pinned or typed
  differently ("Flight check-in" was a Link; Wi-Fi · Cabin wasn't pinned in brd-08), times read
  "6m ago" against our "now", and its Tray was empty in brd-02. Our demo's two Tray entries put
  the "things waiting in your tray" nudge over most states.
- **Fixed on purpose.** The Accessibility banner and the Tray nudge are centred over the board
  card (the reference sat them off to the right, the banner wrapping into a tall pill).

## Stills

`tools/edges.py REF OURS h:Y v:X …` scans the given rows and columns in both images, pairs each
strong edge in the reference with our nearest one, and prints the offsets in points.

| state | side by side | measured (edges paired, offsets) | differences left |
|---|---|---|---|
| brd-13 Home, all environments | [brd-13](m5/brd-13.png) | 79 of 83 edges on 4 lines; median 0–1 pt, worst 3 pt (a text line) | covers, glyphs; the nudge (data) |
| brd-08 Personal › Travel | [brd-08](m5/brd-08.png) | sidebar and header to 1 pt; rows shifted by the extra Pinned section | data: Wi-Fi · Cabin is pinned in our demo, so it gets its own section; Flight check-in is a note |
| brd-16 Favorites | [brd-16](m5/brd-16.png) | sidebar, header, list to 1 pt | data: the reference was scoped to Personal (1 pinned item) |
| brd-02 Accessibility banner | [brd-02](m5/brd-02.png) | board unchanged | the banner is centred and one line (fixed on purpose); our demo also shows the nudge under it |
| cmd-01 ⌘K palette | [cmd-01](m5/cmd-01.png) | palette 560 wide at 14% down; rows to 1 pt | data: the 6th most recent item differs |
| sht-newitem-note-empty ⌘N | [sht-newitem-note-empty](m5/sht-newitem-note-empty.png) | 24 of 25 edges on two columns, median 0, worst 1.5 pt (a glyph); header, segments, Label and Value boxes exact | the environment reads Personal (the reference was scoped to Work); cover |
| sht-detail-note-pinned | [sht-detail-note-pinned](m5/sht-detail-note-pinned.png) | 6 of 8 edges on the left column, worst 1.5 pt (the value text's descender) | data (value, time); cover |
| sht-detail-confidential-hidden | [sht-detail-confidential-hidden](m5/sht-detail-confidential-hidden.png) | 5 of 5 edges exact; dots, Touch ID ring and label to 1 pt | cover; the reference caught the caret of a focused field behind |
| sht-newenv-empty | [sht-newenv-empty](m5/sht-newenv-empty.png) | 16 of 16 edges on the centre column within 1 pt | cover |
| sht-folder-editor | [sht-folder-editor](m5/sht-folder-editor.png) | header, name, colours to 1 pt | the new Cover style row (Silk / Dither) makes the card 58 pt taller, by design; cover |
| sht-profile-editor | [sht-profile-editor](m5/sht-profile-editor.png) | worst 1 pt | the avatar's generated cover |

Fixed while measuring:

- Borders now take layout room as CSS borders do (`El::border_layout`), which removed a
  1–2 pt shift up and left across every card, list, field and modal.
- The pinned star is gold and filled (`ui::star`), not an ink outline.
- Modal fields take focus once shown, with the `.qb-input` focus border and ring.
- The detail value box's lines are 24 pt (the reference's `<div>` strut), and the sheet keeps
  WebKit's 5.5 pt baseline gap under its `<textarea>`.
- The profile header fades from the tint down to white; the profile picker says "photo".
- The Accessibility poll honours the demo stand-in (it re-asked the OS and hid the banner).

### Re-check after integrating M4–M6 (2026-12-19)

`m5/tools/render.sh` re-rendered all eleven states after the merge. Against renders of the
pre-merge M5 build (`ed80b39`), every state is pixel-identical outside two regions, so every
edge above holds:

- **The Tray nudge** (about 292–742 × 20–69 pt; seen through the scrim in the sheets and ⌘K).
  M4 and M5 had each built it; the Tray's pill (M4) is kept, in the same place in M5's top
  notices. It is the same size, with slightly different ink, shadow and motion (TRY-71 to
  TRY-74). It was data in the table above, and it still is.
- **The detail's generated cover** (sht-detail-*). This one differs between two runs of the
  pre-merge build too, so the merge didn't cause it. Covers were never compared.

The demo is now seeded onboarded (M6), which would show M1d's recovery-key nudge over the
bottom of the board. The references predate it, so the demo seed also marks it seen
(`recovery_nudged`). Real data shows it whenever the key isn't saved.

The confirm dialog and the combobox list are now `ui::confirm` and `ui::combobox`, shared with
Settings and the commit sheet. The confirm looks the same. The combobox gains the reference's
`#f1f1f5` highlighted option and `#f6f6f9` hover, which fades on the 150 ms CSS curve.

## Motion

Both motion sets were measured (`QUICKBOARD_MOTION=exact|canonical`). `m5/tools/measure.sh`
renders each `m5/tools/motion/*.json` headlessly at 60 fps and 2×, cuts one clip per interaction,
and runs the M0 analyser (`reference/m0/tools/analyze.py`) with the `--thr`/`--gap` its reference
recording used. Folder hover and the toast also get a region of interest (the card; the bottom
strip), since in a whole-window clip their change sits under the analyser's relative threshold.
Strips are in `m5/motion/`, one per interaction and set; the reference strips are next to the
recordings in `reference/m0/recordings/`. Times are ms from the first changed frame.

| interaction | reference (recording) | ours, exact | ours, canonical | reading |
|---|---|---|---|---|
| New item sheet open, SHT-19/20 (`sht-newitem-open`) | 500; t50 33, t90 117, t100 517 | 333; t50 67, t90 167, t100 350 | 317; t50 67, t90 150, t100 333 | Same choreography in the strips: scrim, card from .93 and y 12, form rows stagger in. The reference's last 180 ms is its live ShaderGradient header still drifting; our cover is static (approved), so we settle sooner. |
| Sheet close (Esc) | — (none recorded for this sheet) | 217; t50 67, t90 150, t100 233 | 200; t50 67, t90 150, t100 217 | As the environment modal's close below. |
| Environment modal open, SHT-31 (`sht-newenv-open`) | 483; t50 17, t90 67, t100 500 | 234; t50 67, t90 134, t100 234 | 217; t50 67, t90 134, t100 234 | The reference shows most of the card on its first frame (t50 17) and its tail is the live header again. Ours starts from the first frame at .93 and settles in 234. |
| Environment modal close (`sht-newenv-create-close`) | 283; t50 117, t90 200, t100 300 | 200; t50 67, t90 150, t100 217 | 200; same | The reference closes after Create, so its clip includes the new sidebar row arriving; ours is a plain Esc close. |
| Detail open, SHT-03/04 (`sht-detail-open`) | 450; t50 117, t90 183, t100 467 | 417; t50 100, t90 200, t100 434 | 400; t50 117, t90 217, t100 417 | Matches within two frames: card fades and scales from .96, the badge pops (SHT-05), body rows stagger (SHT-06). |
| Detail close, ✕ (`sht-detail-close-x`) | 117; t50 33, t90 83, t100 133 | 167; t50 50, t90 117, t100 167 | 184; t50 67, t90 134, t100 200 | Ours runs one to two frames longer: Rune keeps the 0.24 s curve for the exit too, where framer cut the exit short once opacity reached 0. |
| Folder drill, BRD-30/31 (`brd-folder-open-zoom`) | 250; t50 17, t90 167, t100 267 | 217; t50 17, t90 134, t100 234 | 300; t50 100, t90 217, t100 317 | Exact matches to two frames: the new view zooms from the pressed card at .56 with an 18 pt blur. Canonical is the slower proposed curve. |
| Folder back | — | 234; t50 84, t90 167, t100 250 | 234; same | Home zooms back in from 110%. |
| Folder hover, BRD-40/42 (`brd-folder-hover-tilt`) | 750; t50 100, t90 183, t100 217, overshoot .23 | enter 1000 (two pointer moves), leave 633 | enter 1000, leave 767 | Not like for like: the reference's clip is dominated by the spotlight following the cursor (not ported). Ours is the 4 pt lift and the ±4.5° tilt toward the pointer, each settling on its spring; the leave springs flat again. |
| New item press, BRD-08 (`brd-newitem-hover-press`) | 100 (hover), then 2650 (the .qb-shine sheen loop) | 650; t50 233, t90 317, t100 400 | 583; t50 217, t90 300, t100 383 | Ours is the press scale and release, then the sheet opening behind the button's region; the sheen and magnetic pull aren't ported. |
| Toast in/out, GLB-02/03 (`brd-toast-stack`) | one 3450 segment (three stacked copies) | in 566; t50 150, t90 200, t100 566 · out 150; t90 16, t100 83 | in 533; t50 150, t90 200, t100 550 · out 150; t100 66 | One toast here (an unpin), entering from y 22, .9 and a 4 pt blur on the 420/30 spring and leaving 2.2 s later; the reference's single segment spans its three toasts' arrivals and the stack's reflow. |

Found while measuring: Rune applies a commit nothing in the window's input caused (a poll, a
task landing, core's change events) without motion, so toasts vanished in one frame and rows
added, pinned or deleted jumped. The board now opts those commits into motion (`Tx::animated`):
its poll when a timer it owns fires, every core action landing, and core's change events.

## Not ported, and why

- **Folder cursor spotlight (BRD-41).** The radial highlight that follows the pointer over a
  folder card. The tilt (BRD-40), lift and press are ported; the spotlight needs a
  pointer-following gradient Rune doesn't draw cheaply. Left for a later pass.
- **"New item" magnetic pull and sheen (BRD-07/09), confetti and mint flight (GLB-06/07, BRD-51/52),
  the empty state's floating glyph (BRD-37).** Decorative; the press, the mint highlight and the
  rise-in are ported.
- **Settings, onboarding and the recovery screen.** M6's, integrated: the sidebar's Settings
  mounts `settings::view::settings_page` in the board card.
- **The updater.** The update banner is driven by `BoardUi::update`; nothing sets it on fedora
  (`QUICKBOARD_DEMO_UPDATE` shows it). The Mac wires the real updater.
- **Palette Enter on a file.** The reference opened the file; ours opens its detail (from where
  the file drags out through core's gate), so no decrypted copy lands in a temp folder.

## Mac checklist (can't be verified on fedora)

1. **Build.** `platform::macos::accessibility_trusted` links ApplicationServices
   (`AXIsProcessTrusted`) and only compiles on macOS: build and run clippy there.
2. **Window chrome.** The board draws under a transparent full-size titlebar; the traffic lights
   sit at (18, 9) pt (close button's top-left; brd-13 puts its centre at (25, 16)) and stay
   there across resizes and full screen. Only the 32 pt strip over the sidebar, the logo row
   and the 28 pt strip over the board drag the window; everything else clicks.
3. **Accessibility banner.** Without Accessibility the banner shows, centred in the notice band
   above the board (`docs/parity/polish.md`), naming this build's hotkey (⌃⌥Space in dogfood,
   ⌥Space in production) and wrapping rather than cutting off; "Open Settings" opens Privacy ›
   Accessibility; granting it hides the banner within 2.5 s and the board moves back up; ✕
   dismisses it.
4. **Touch ID.** On a Confidential item: "Touch ID to reveal" shows the value and hides it after
   the Settings auto-hide time; Copy asks first; Edit asks before reading the value; unticking
   Confidential and saving asks, and a cancel changes nothing (quietly); with Settings' "Lock on
   blur" on, switching away from the window hides a revealed value.
5. **Drag-out.** Drag a file row (or the detail's "Drag out") to Finder: the file appears with
   its name and extension, written by core only after the drop (Touch ID first when
   Confidential); the item moves up in recents.
6. **File panels.** "Choose a file…" in the sheet, "Choose image/photo" in the folder and
   profile editors (then the cropper: drag to pan, − / + to zoom, Use image), and the backup
   save/open panels (M6's buttons call `export_backup`/`import_backup`).
7. **Covers.** Folder covers don't visibly re-bake at launch (core caches them); switching a
   folder between Silk and Dither, or giving it an image, swaps the cover at once.
8. **Hover and press feel.** Row hover fades (150 ms) and stays smooth under quick moves; folder
   cards lift 4 pt and tilt toward the pointer; presses scale and spring back. With Reduce
   Motion on (system or app setting), nothing travels or scales, only fades.
9. **Keyboard.** ⌘N and ⌘K from anywhere in the window, including from inside a text field;
   Escape closes the top surface first (Customize, the photo, then the modal); Tab stays inside
   an open modal; ↑/↓ and Enter in the palette.
10. **Toasts.** They stack at the bottom centre, at most three, and leave after 2.2 s.
11. **Fonts.** Plus Jakarta Sans throughout; tabular digits in counts and times.

## Reproduce

```sh
cargo build -p quickboard-app                           # through ~/dev/heavy on fedora
docs/parity/m5/tools/render.sh "$PWD" ~/dev/tmp/m5-board  # every still + side-by-sides
python3 docs/parity/m5/tools/edges.py reference/m0/screens/brd-13-home-all-envs.png \
  ~/dev/tmp/m5-board/ours-brd-13.png v:60 v:300 h:400 h:520
docs/parity/m5/tools/measure.sh ~/dev/tmp/m5-board/motion  # motion: needs ffmpeg and uv
```

Scripts: `m5/tools/scripts/<state>.json` (stills; detail rows are reached by coordinates since
item keys carry random ids), `m5/tools/motion/<interaction>.json` (motion).
