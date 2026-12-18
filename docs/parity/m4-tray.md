# M4 parity: the Tray

These measurements compare the Rune Tray (`crates/quickboard-app/src/tray/`) with the v0.2.5
Tauri Tray (`src/components/TrayDock.tsx`, `CommitSheet.tsx`, `TrayNudge.tsx`), using the M0
references (`reference/m0/screens/tray-*`, `cmt-01`, `brd-12`, and `reference/m0/recordings/tray-*`,
`cmt-*`).

They were measured on 2026-12-19 on fedora. It has no GPU, so everything renders through Mesa
llvmpipe in a headless window at scale 2. The content is the references' own:
`QUICKBOARD_DEMO=tray` (debug builds, with `--demo`) seeds seven clips copied in
"quickboard-m0ref", stages the image and the note, leaves Clipboard history on and makes Work the
default environment (`src/tray/demo.rs`). Each still comes from a script in `m4/tools/scripts/`.

## Stills

Each side-by-side in `m4/` shows the reference, then ours, then the per-pixel difference ×4, all
over the M0 backdrop `#d4d4d8`. Edges are in points (2× pixels / 2), measured with
`m4/tools/bands.py`: the card box from alpha, then the spans that differ from the card fill along
one axis inside a strip of the other. `m4/tools/stills.sh` rebuilds every image.

| state | reference → ours | measured | differences left |
|---|---|---|---|
| tray-01 Shelf empty | [tray-01-shelf-empty](m4/tray-01-shelf-empty.png) | card 364 × 560 at (20, 20) in both; tab track 30–61.5, divider 67.5–68.5 in both; title 109.0 → 108.5, hint 134.0 → 133.0 | the layers icon is caught at another point of its 2.6 s bob (75.5 → 71.0 top, within the 5 pt swing); text |
| tray-02 Clipboard | [tray-02-clipboard-populated](m4/tray-02-clipboard-populated.png) | search 72.5–102.5, chips 106.5–131.0, footer border 534–535 in both; the seven rows land on a 50.5 pt pitch in both, alternate rows 0.5 pt lower in ours | text, file and sticky-note glyphs |
| tray-03 "Staged in Shelf" notice | [tray-03-clipboard-notice](m4/tray-03-clipboard-notice.png) | hovered row 143.0–193.5 and notice 534–580 in both | as tray-02 |
| tray-04 Shelf, two staged | [tray-04-shelf-staged](m4/tray-04-shelf-staged.png) | lane bar 67.5–93.5, footer border 534–535, Save 543–572 in both; tile 62–98, text from 108.0 in both | text, sticky-note glyph |
| tray-05 new-lane field | [tray-05-lane-input-create](m4/tray-05-lane-input-create.png) | lane chips 34–69.5, 82–168.5, field 180.5–299.5 in both | text |
| tray-06 lane "Trip" | [tray-06-lane-created](m4/tray-06-lane-created.png) | lane bar 67.5–93.0, footer 534–535 in both; empty title 141.0 → 140.5 | inbox glyph (Hugeicons draws it 2 pt taller); text |
| tray-07 lane menu | [tray-07-lane-options-menu](m4/tray-07-lane-options-menu.png) | Rename row 112.0 → 111.5, Delete 141.5 in both; icon column 137–148 → 137–147 | glyphs, text |
| tray-08 row hover | [tray-08-row-hover](m4/tray-08-row-hover.png) | hovered row 106.5–129 / 140–162.5, second row 182–199 in both | glyphs, text |
| tray-09 row selected | [tray-09-row-selected](m4/tray-09-row-selected.png) | selected row 106.5–162.5, footer actions 543–572 in both | glyphs, text |
| tray-10 Move popover | [tray-10-move-popover](m4/tray-10-move-popover.png) | items 147.0 → 146.5 (icon), 193.5 → 193.0 (label) | glyphs, text |
| tray-11 Shelf on open | [tray-11-shelf-open](m4/tray-11-shelf-open.png) | as tray-04, plus the Trip lane: chips 33.5–50.5 … 354.5–361.5 within 0.5 | the reference's Clipboard badge says 10 (it had more history); text |
| tray-13 after a drop | [tray-13-after-drop](m4/tray-13-after-drop.png) | third row's tile 228.5–264.5 and text from 108.0 in both | the dropped file is a crop of the reference's own tile (`m4/tools/forest-trail.jpg`); text |
| tray-14 Board mode, Work | [tray-14-board-mode](m4/tray-14-board-mode.png) | env picker 30–97.5, category chips 101.5–145.5, 149.5–217, 221–288.5 in both; footer hint 546.5–547.5 / 560.5 → 560.0 | **content**: the M3 demo board, so "Standup notes" and "Brand palette" where the reference had "Standup template" and "Design system docs", and Shelf 2 / Clipboard 7 badges for 3 / 10. The rows' geometry is the same. |
| cmt-01 commit sheet | [cmt-01-commit-sheet](m4/cmt-01-commit-sheet.png) (region 150,115 → 650,485) | card 128–472, fields 193.5–283, rows 292–411, rows 298–348 and 354–404, Save 419–463: every edge in both | the board behind it is M5's real one since the integration; text; sticky-note glyph |
| brd-12 nudge | [brd-12-tray-nudge](m4/brd-12-tray-nudge.png) (region 320,10 → 790,76) | pill 442 × 42 in both; its top border on the reference's pixel row. **Moved:** at (296, 21), not the reference's (336, 22) (see below) | the board behind it (M5's) |

**Not compared: tray-12, tray-15 and tray-16.**
- tray-12 is a screen region mid-drag from the board, with the OS drag image. Ours, with a file
  held over the Tray, is in [tray-12-drop-overlay-rune](m4/tray-12-drop-overlay-rune.png).
- tray-15 shows the clipboard after a real paste round trip, which needs the Mac's paste.
- tray-16 was meant to show the Board-mode environment picker, but the capture shows the
  Clipboard view.

**Differences that remain, and why:**
- **Text rasterisation.** As in M3: Rune's text on Linux against WebKit on macOS. Widths agree
  within 0.5 pt; glyph tops sit 0.5–1 pt higher in ours.
- **Icon glyphs.** Icons come only from `quickboard_theme::icons` (lucide → Hugeicons). The
  sticky-note, file, inbox and layers tiles draw different glyphs at the same size, stroke and tint.
- **The Board-mode content** is the default demo's, which the Summon references need.

Fixed while measuring (commit 4ef8d46):
- menus and the commit sheet were 1 pt short on each side of every bordered box: CSS lays a
  border out around the padding, and Rune draws it inside;
- hints showed after Rune's 0.5 s; the TS hints are `title` attributes, which macOS shows after
  about 1 s;
- the nudge was pinned 12 pt from the window; TrayNudge sits 12 pt inside the board's content
  pane, which starts 10 pt in;
- the tab and lane pills lifted above everything while gliding, so a drop could start with the
  pill drawn over the overlay. They now glide in their own paint order, as `layoutId` does.

### Re-check after integrating M4–M6 (2026-12-19)

`m4/tools/stills.sh` re-rendered after the M5 merge, with the Tray's menus, notice, click-away,
press and hover helpers and the commit sheet's combobox folded into `src/ui/`:

- **tray-01 to tray-14:** byte-identical to the stills above, so every edge holds. The fold
  changed no look or motion in the panel.
- **cmt-01:** card 128–472, left 160, right 640 and Save 419–463 measure the same in the
  reference, the pre-merge render and now, and the card's inside is pixel-identical to the
  pre-merge render. Only the rim's anti-aliasing changed, over M5's board behind the scrim.
  The combobox's options (not in this still) are now the shared list: 13 pt, as
  `Combobox.tsx`, where they had been 13.5.
- **brd-12:** the pill is the same 441.6 × 42 with the same contents, but it **moved**, from
  (336.4, 22) to (296.2, 21). M4 and M5 had each built this nudge, so both showed. The Tray's
  pill is kept, and the board places it where M5 placed its own: centred in the board card's
  top notices, 12 pt inside the card's border. The 1 pt is that anchor. The drawn top border
  still lands on the reference's pixel row (23.0 at 2×).

## Motion

Both motion sets were measured (`QUICKBOARD_MOTION=exact|canonical`). `m4/tools/measure.sh`
renders `m4/tools/scripts/motion.json` (the Tray window) and `motion-commit.json` (the main
window) headlessly at 60 fps on the Tray demo. It cuts one clip per interaction over the M0
backdrop and runs the M0 analyser (`reference/m0/tools/analyze.py`) on each, with the
`--thr`/`--gap` of the matching recording, so the numbers are the same pixel-space measure as
`reference/m0/recordings.md`:
- duration: first to last visibly changed frame;
- t50/t90/t100: from the first changed frame;
- overshoot: progress above 1.

Frame strips are in `m4/motion/`, one per interaction and set. The reference strips are
`reference/m0/recordings/<name>.jpg`.

| interaction | reference (recording) | ours, exact | ours, canonical | reading |
|---|---|---|---|---|
| Open on the hotkey, TRY-07 (`tray-open-populated`) | 350 ms; t50 83, t90 133, t100 350 | 517 ms; t50 100, t90 134, t100 317 | 500 ms; t50 84, t90 134, t100 300 | Same t90 (the 440/30 spring; canonical PANEL is close) and t100 within a frame or two. Our clip keeps a faint change for about 200 ms after t100, which I didn't trace. |
| Close on the hotkey, TRY-08 (`tray-close-populated`) | 100 ms; t50 33, t90 83, t100 117 | 133 ms; t50 50, t90 100, t100 133 | 233 ms; t50 16, t90 50, t100 233 | Exact is the 0.15 s ease-in, one frame longer than WebKit shows it. Canonical's exit spring falls faster and has a longer tail. |
| Lane Trip → All, TRY-40/26/27 (`tray-lane-switch`) | 333 ms; t50 0, t90 100, t100 167 | 184 ms; t50 0, t90 100, t100 200 | same as exact | The list swaps on the first frame and the pill glides, as in the reference. The reference's longer duration is its 520/36 pill tail. |
| Row select, TRY-29/32/33/48 (`tray-row-select`) | 100 ms; t50 0, t90 67, t100 117; overshoot 0.012 | 200 ms; t50 100, t90 166, t100 216; overshoot 0.014 | 233 ms; t50 100, t90 183, t100 250 | Our clip starts at the pointer-down (the checkbox's press feedback). The selection lands on the release 67 ms later; measured from there, t50 33 and t90 100–116. The footer swaps in one frame in both. |
| Shelf → Clipboard, TRY-25 (`tray-view-switch-clipboard`) | 233 ms; t50 200, t90 200, t100 250 | 400 ms; t50 66, t90 283, t100 416 | same as exact | The spec is a 0.16 s exit, then a 0.16 s enter (mode wait). The reference shows a near-step at 200 ms; ours plays the full fade both ways and runs about 90 ms past the spec. This is the one interaction whose shape still differs; I didn't isolate the extra time. |
| Row exit (✕), TRY-27 | no recording | 217 ms; t50 117, t90 183, t100 233 | 233 ms; t50 117, t90 167, t100 250 | Measured in the row's band only (`--roi`). The row leaves with the tap. |
| Row enter (Undo), TRY-26 (`brd-drag-row-to-tray`, 2nd segment: a dropped row) | 200 ms; t50 133, t90 150, t100 217 | 250 ms; t50 84, t90 150, t100 267 | same as exact | Same t90. The reference's row came from a drop, ours from Undo, both into the same place. |
| Commit sheet in, CMT-01/02/11 (`cmt-open-from-tray`) | 283 ms; t50 50, t90 117, t100 250 | 400 ms; t50 83, t90 183, t100 400 | same as exact | Main window only; the reference recorded the whole screen, Tray included. Ours starts about 100 ms after the tap: the sheet mounts two polls after it opens, so a hidden window's reveal can't land it. Then scrim and card run their curves. |

Fixed while measuring (commits 258a98f and 81d07d0):
- **The open and the close didn't animate, nor did anything that arrived after an async
  round trip.** In Rune, motion needs a cause: only a commit an input in the window caused
  animates. Every other commit lands at once: the global hotkey, the app's poll, task results
  and core refreshes all reach the Tray window this way. `tx.animated()` only reaches the main
  window's commit, where updates run, and Rune has no API to carry it to another window. So:
  - the card's open and close are one-shot keyframe sequences on a wrapper keyed per open and
    close (springs baked into CSS `linear()` stops), as Summon's entrance is;
  - the notice's 3.2 s dismissal is a delayed sequence it carries itself;
  - the Shelf and Clipboard actions change the board in the tap's commit before core answers
    (remove, move, clear, lanes, Undo, clip remove and Clear). Undo keeps what it restores for
    that.
- **Lane switches crossfaded the list.** The TS rows mount without an entrance when their
  container is new, and its empty states and footer buttons have no motion. Rune gives every
  element a default fade, so these now say `Transition::none()`, and a switch's commit mounts
  rows at once.

**What still lands at once (a Rune limit, not fixed here):**
- rows that arrive with no tap in the Tray: a new clipboard capture, a file drop's entries (the
  file is staged off the UI thread), and a refresh after another window changed the board;
- the commit sheet's own row changes.

The TS animates these. Carrying a motion request to the windows a shared-state change wakes
(`SharedCore::bump_and_wake_others`) would fix them in Rune, as would an `Overlay` host for the
Tray, whose `OverlayHandle::update` commits in its own runtime.

**Reduced motion.** The canonical rule (PANEL: fade only) can't hold for the card. Rune lands a
one-shot sequence under Reduce Motion, so the card appears and goes at once; M3's Summon card
does the same. The notice's sequence is released, so under Reduce Motion it stays until the
poll removes it. Everything else follows `Motion::part`'s reduced curves.

## Not ported, or ported differently

- **Becomes key only if needed.** `WindowOptions` has no per-window `becomesKeyOnlyIfNeeded`.
  Rune sets it only for overlays whose key policy is `None`. The Tray is a non-activating panel
  that takes key when it shows (the lane field and the search need typing).
- **Sounds (TRY-69)** aren't ported. The app has no sound player yet.
- **Drag previews (TRY-64)** are Rune's default snapshot of the row, not the TS canvas-baked
  image.
- **Lane delete has Undo.** The TS had none (Surprise 16); every other destructive Shelf action
  had one.
- **Escape closes the Tray**, after a menu or the lane field, as the task asked. The TS didn't.
- **The commit sheet's toast** is the app's one toast stack (`ui::toast`, M5's `Toast.tsx`
  port): ✓ green on success, ✕ rose on failure, as `CommitSheet.tsx`. Its default environment
  is the settings' default, as the TS's `activeEnvironment` starts. The board's own active
  environment is M5's.
- **The nudge** is placed by M5's board in its top notices, centred under the Accessibility and
  update banners, on every page (AppShell rendered it on every route). The reference's
  `absolute right-3 top-3` put it over those banners; M5 centred its own copy for that reason,
  and this is the one copy now.
- **Blur** in the tab and mode crossfades is clamped to 4 by Rune's transition kit (TS 6 and 7).

## Mac checklist (can't be verified on fedora)

1. **Build `platform/macos.rs`**: `frontmost_app_name` (NSWorkspace `frontmostApplication`
   → `localizedName`) only compiles on macOS. A clipboard row should say "From <app>" for the
   app copied from.
2. **Open and close.** ⌃⌥⇧Space (dogfood) shows the Tray at the top-right of the pointer's
   display, 20 pt in. The card springs in from 0.9 and −10 pt on *every* open, including right
   after a commit hid it (TRY Surprise 1 must not come back). The hotkey again plays the exit,
   then hides. If the card ever just appears, the reveal spans more than one frame there:
   `Stage::Armed` needs to wait longer.
3. **Focus.** Showing the Tray doesn't activate Quickboard: the frontmost app keeps its menu
   bar. Typing in the new-lane field and the clipboard search still works, and the Tray's
   header drags the window.
4. **Drop from Finder.** Files and images dropped on the Tray land on the Shelf in the active
   lane (Unsorted under All); text dropped from another app lands as a note. The drop overlay
   shows while hovering.
5. **Drag out.** Dragging a staged file or image row into Finder writes the file there (file
   promises); a text row drops as text into a text field. A Confidential entry is skipped with
   a notice.
6. **Paste.** Clicking a Board-mode row or a clip's ↵ pastes into the app frontmost when the
   Tray opened (needs Accessibility), flashes the row green, and leaves the Tray open. An image
   paste hides the Tray first. A Confidential Item asks for Touch ID first.
7. **Clipboard capture.** With history on, copies in other apps appear within about 0.6 s; a copy
   Quickboard makes itself (paste, copy) does not; concealed (password manager) copies don't.
8. **Commit.** Save all to board hides the Tray at once, brings the board forward with the
   sheet, and Save adds every row in one go: "N items added to your board" in the status line.
9. **Reduce Motion**, system and app setting, in both motion sets: lists swap at once, and the
   card and notice show and go without movement.
10. **Text and glyphs**: Plus Jakarta Sans as in the references; text tops should sit where the
    references have them (fedora renders them 0.5–1 pt higher).

## Reproduce

```sh
cargo build -p quickboard-app                    # through ~/dev/heavy on fedora
docs/parity/m4/tools/stills.sh ~/dev/tmp/m4-tray  # every still and side-by-side above
python3 docs/parity/m4/tools/bands.py reference/m0/screens/tray-04-shelf-staged.png \
  ~/dev/tmp/m4-tray/tray-04.png y 36,40           # edges in points
docs/parity/m4/tools/measure.sh ~/dev/tmp/m4-tray # motion: needs ffmpeg and uv
```
