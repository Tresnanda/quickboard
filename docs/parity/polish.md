# Polish: real-data layout, notices, the commit sheet, small bugs

The first Mac QA ran the dogfood build on the owner's real library (51 Items, 7 folders, 34 Tray
entries in 4 lanes, 100 clips, an 800×600 board). This pass fixes what it found, sweeps every main
surface on a dataset that size, and re-checks the parity stills the changes touch.

**Data.** Everything here is fake: `QUICKBOARD_DEMO=real` (debug `--demo`) seeds
`crates/quickboard-app/src/real_demo.rs`, a board the size and shape of the owner's, with the
cases that break layouts added:
- long names: a 46-character Environment, 40-character folders, 70-character Items
- non-Latin text and emoji: 日本語プロジェクト 🇯🇵, 東京オフィス, ผัดกะเพรา, 🍋, 🚀
- 15 Items in one folder, and a 37-character profile name with a long status
- image-heavy Tray lanes: 12 screenshots in one lane, 34 entries in all, 100 clips with every
  seventh an image
- the recovery-key nudge still waiting, as on a Mac whose key isn't saved

**Tooling.** `tools/shots.sh BINARY OUTDIR` renders every state below at 2× (board, commit sheet,
its suggestions, inside a folder, Settings at 800×600 and 640×480, the Tray and Summon);
`tools/pair.py BEFORE AFTER OUT` builds the before | after pairs in `polish/` at 1×. "Before" is
`43d5ef6` with only the dataset added.

## What changed

### 1. Notices stack in bands, never over the board

v0.2.5 floated every notice over the card: the Accessibility and update banners `absolute top-3`
centred, the Tray nudge `absolute right-3 top-3`, the upgrade notices `absolute bottom-3
right-3`. With all of them showing they covered each other, the header and the search field (the
reference's brd-12 already shows the nudge over the title). The Rune port had centred them in one
pinned column, which still covered the title, the subtitle and half the search field.

Now the board card is a column of three: the **top band** (banners, then the Tray nudge, centred,
8 pt apart), the page, and the **bottom band** (the upgrade notices, right-aligned). The bands
are in the card's flow, so the page shrinks to make room: nothing covers content or a control at
any size, and the scroll body ends above the bottom band instead of under the recovery nudge.
When a notice arrives or leaves, the page moves on the banners' own spring (BRD-02,
`frame_motion`, so window resizes and Reduce Motion land at once). The notices' own enter and
exit are unchanged. The band's empty space still drags the window.

Banner text wraps instead of truncating. The banners' radius is 22 pt (`banner::RADIUS`, half a
one-line banner), so one line is the reference's pill and a wrapped banner is a rounded card,
not a capsule. A banner or nudge that won't fit on one line breaks its copy at the space nearest
the middle (`notices::balance`, from a measured average advance), so no word sits alone on the
second line. The nudge's Review button shows when the band can hold the whole pill on one line
(the header's Tray button does the same job); v0.2.5 keyed it to a 560 pt window, which the
board never is.

Pairs: [board-800x600](polish/board-800x600.png) (before: the nudge covers "All environments"
and the search field, the banner is cut at "your…", the recovery nudge covers folder cards) and
[board-640x480](polish/board-640x480.png) (before: the nudge covers the controls and both texts
are cut). After, at 800×600 the banner is two balanced lines with the nudge under it and the
header below both; at 640×480 the banner wraps to three lines and the nudge to two.

Measured from the element tree on the M5 demo at 800×600 (`--tree`):

| notices showing | header (subtitle top) before → after | search field | notices |
|---|---|---|---|
| Tray nudge | 70 → 124 pt (+54: the 12 pt band inset and the 42 pt pill) | 99.3 → 153.3 | the nudge stays at y 21, 441.6 wide |
| Accessibility banner and nudge | 70 → 183.5 pt (+113.5) | 99.3 → 212.8 | banner 515 × 44 (text cut) → 405 × 51.5 (two lines); nudge y 73 → 80.5 |

### 2. Hotkeys come from the build's identity

`Identity::summon_keys`, `tray_keys`, `summon_label` and `tray_label` turn the identity's
shortcut spec into key caps in macOS order (⌃ ⌥ ⇧ ⌘). Every place that names a hotkey reads them:
the Accessibility banner, the Tray button's tooltip, Settings' Launch at login hint, the empty
Shelf's hint, onboarding's Summon and Tray key caps and copy, and its finish line. The dogfood
build says ⌃⌥Space and ⌃⌥⇧Space (onboarding shows three and four caps); production says ⌥Space
and ⌥⇧Space as before.

### 3. The board opened scrolled down

Not reproduced headless: from launch, on the realistic data, the board's scroll offset stays 0
through 400 frames, and nothing in the app scrolls or focuses at boot. What the search did find:
the board's scroll viewport (`items`) outlives the views inside it, so any new view (another
Environment, a folder, Favorites, Home) opened at the offset the last one was scrolled to, which
on a short view looks like "scrolled down a row". The board now puts its list at the top for the
first board it shows and for every new view generation (`BoardUi::top_for`, in the board's poll).
If the Mac still shows it at first launch, the cause is outside the app's own scrolling.

### 4. The sidebar's links and VoiceOver

The nav links (Home, Favorites, Settings, the Environments) said which was showing with
`checked`. On macOS a checked link is exposed with a boolean `AXValue`, like a checkbox, which is
the likely reason VoiceOver's press on Settings did nothing. The page showing is now
`aria-current="page"` (`AXARIACurrent`), and no link carries a checked state. The Environments
disclosure and the type filter are `expanded` (the filter also `has_popup(menu)`) instead of
checked. Headless, every sidebar item and board control takes an accessibility press found by role
and name, the way an assistive client finds it.

### 5. The Save-to-board sheet

Compared against cmt-01 and `CommitSheet.tsx` / `Combobox.tsx` with 31 staged entries:

- **The sheet ran off the window.** It had no height limit, so with a real Shelf the header, the
  fields and the Save button were off screen and only rows showed; the suggestions hung from a
  field you couldn't see. It is now at most 88% of the window tall (`max-h-[88vh]`) and only the
  rows card scrolls.
- **The rows card is clipped to its corners**: rows scrolled to its bottom edge drew square over
  its rounded corners.
- **The fields are `.qb-input`** (`ui::input::text_field`), as `Combobox.tsx` draws them: the
  focus border and 3 pt ring were missing.
- **The suggestion list is as wide as its field** (`left-0 right-0`), not as wide as its longest
  option, and stays inside the window (`anchored_fit`).

Unchanged, because they match the reference: a long title is clipped by its text field (an
`<input>` doesn't elide), row heights (49 pt), thumbnails (36 pt with the inset ring), the type
pill, the skip button and the disabled Save at 40%.

Pairs: [commit-800x600](polish/commit-800x600.png) and
[commit-640x480](polish/commit-640x480.png) (before: only staged rows on screen); with the
suggestions open, [commit-suggest-800x600](polish/commit-suggest-800x600.png) and
[commit-suggest-640x480](polish/commit-suggest-640x480.png) (before: the list hangs at the
window's top edge under a field that is off screen).

### 6. Demo folders

Rune ends the process with `_exit`, so the demo's `TempDir` never ran its destructor: every
`--demo`, `--first-run` and headless snapshot left a `quickboard-demo-*` folder. Now
`launch::DemoDir` holds a lock on `.lock` inside its folder while the app runs; the app's
`on_quit` hook deletes the folder (retrying briefly while core's threads finish a write); and every
demo launch sweeps folders whose lock is free (their app is gone) or that have no lock and are a
day old (made by an older build, which may still be running). Folders a running demo holds are
never touched.

### 7. The real-data sweep

Fixed:
- **A long folder name ran the board's title off the card** inside the folder. It now ends in
  "…" ([folder-640x480](polish/folder-640x480.png)).
- **The search placeholder was cut mid-word** below a 510 pt card ("Search your |"). Narrower
  cards say "Search…" (`header::SEARCH_FULL_FROM`).
- **Folder names cut in their tab** ("Design re…", "Engineeri…", as the reference cut
  "Docume…"): the card's design keeps the tab, and a folder whose name is cut now shows the whole
  name as its tooltip. Its accessible label always had it.

Checked and left alone:
- **The Tray** ([tray](polish/tray.png)): titles truncate, image rows keep their thumbnails,
  counts of 34 and 100 fit their chips. The lane chips scroll sideways and are cut at the card's
  edge, as v0.2.5's hidden-scrollbar row was.
- **Summon** ([summon](polish/summon.png)): the 46-character Environment chip, CJK titles and the
  flag emoji fit.
- **Settings** ([settings-640x480](polish/settings-640x480.png)): the 37-character profile name
  truncates; "Launch environment" wraps beside its select at 640.
- **The sidebar**: long Environment names and the profile truncate; counts stay tabular.

## Parity re-check

Re-rendered with each milestone's own tooling: `m4/tools/stills.sh`, `m5/tools/render.sh` and
`m6/tools/stills.sh` (the committed side-by-sides in `m4/`, `m5/` and `m6/` are the new renders).
The machine was busy with two other agents' builds, so the M5 run was repeated with the
scripts' 20 s `covers-ready` wait raised to 90 s. Three M5 scripts clicked a row or a folder's ⋯
at fixed points that the band moved: `sht-folder-editor` now presses `folder-edit-Documents` by
key, and the two detail scripts click 53 pt lower (the band is 54).

What moved, and why:

- **Board states (brd-13, brd-08, brd-16, brd-02, cmd-01 behind its scrim).** The page is 54 pt
  lower whenever the demo's Tray nudge shows (113.5 pt with the Accessibility banner too, brd-02),
  because the nudge has its own band instead of covering the title. The sidebar is
  unchanged (v:130 pairs 7 of 7 edges within 1 pt). The element tree shows the header, the
  controls and the list moved by exactly the band, so M5's measurements hold relative to the
  header. The references had the
  nudge over the title, a known bug, so these states can't match them pixel for pixel any more.
- **Sheets (sht-newitem, sht-newenv, sht-profile-editor, sht-folder-editor, sht-detail-\*).** The
  cards are where they were; only the board behind the scrim moved. The detail's generated cover
  still varies between runs, as M5 noted.
- **cmt-01.** Re-measured with `m5/tools/edges.py` on the cmt-01 crop: card 128–472, the fields
  228–269 and Save 419–463 pair every edge within 1 pt (columns 200, 420 and 600, 36 of 36 edges);
  the worst row offset (3.5 pt) is a glyph edge inside the field's text. The fields now draw the
  `.qb-input` focus ring when focused, which this still doesn't show.
- **tray-01.** The empty Shelf's hint names the dogfood hotkey (⌃⌥Space).
- **brd-12 (M4's nudge crop).** 33 pixels differ, inside one text line: rendering noise.
- **Settings (set-01 to set-03).** 54 pt lower under the demo's nudge, as the board; set-01's
  Launch at login hint now says ⌃⌥Space and wraps to two lines at the reference width (on the Mac
  the M6 QA found it fits one line with ⌥Space). set-04, scrolled to the bottom, differs in
  under 2,000 pixels.
- **Onboarding (onb-03, onb-04, onb-06).** The stills run the dogfood build, which now shows its
  own hotkeys: three key caps (⌃ ⌥ Space) for Summon and four for the Tray, and the copy to match.
  The references were captured on production (⌥Space), which still shows two and three caps.
  onb-05 is unchanged.

## Needs a Mac look

- **VoiceOver on the sidebar.** Press Settings, Home, Favorites and an Environment with VO-Space;
  each should open, and the one showing should read as "current page", not "checked".
- **The ⌃ glyph.** None of ⌃ ⌥ ⇧ ⌘ is in Plus Jakarta Sans; fedora's fallback draws ⌃ as a
  spaced caret ("^ ⌥Space"). macOS falls back to its own symbol font, which should read "⌃⌥Space":
  check the banner, the onboarding key caps and the Tray tooltip.
- **The board opening scrolled down.** Not reproduced headless; watch the first launch.
- **The bands' motion.** Grant Accessibility while the banner shows: the banner leaves and the
  board slides up on the banner's spring, with no jump.
- **Demo folders.** Quit a `--demo` run from the menu: its folder in `$TMPDIR` is gone.
