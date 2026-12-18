# Motion recordings (M0a)

These are 60 fps screen recordings of the real app (v0.2.5 UI, commit `0338e0d`), run as a dev build under a temporary identity
with fake demo data. Each recording has two committed files in `recordings/`:
- **`<name>.jpg`**: a frame strip. Each motion segment is one row of about 10 frames, sampled evenly from the frame before the change to the frame after it settles. Each frame is labelled with its frame index and its time relative to the segment start.
- **`<name>.json`**:
  - every frame timestamp (`frame_times_ms`) and the frame-interval statistics
  - per segment: start, settle, duration, t50/t90/t100, overshoot, the full per-frame projected-progress curve (`progress.values`), per-frame mean-difference values, and the changed-region bounding box per frame

The raw videos (H.264, 60 fps, Retina 2× pixels, cursor hidden) are **not committed**. They live on the owner's Mac at `~/dev/tmp/quickboard-m0/reference-raw/<name>.mp4`.
`tools/analyze.py` rebuilds every strip and JSON from them: `uv run tools/analyze.py VIDEO OUTDIR NAME [--thr --gap --roi]`.

## How to read the numbers
- **Frame timing.** The rate is pinned at 60 fps, and timestamps are kept from capture (`-fps_mode passthrough`). The interval is 16.667 ms; the last column counts dropped frames (an interval over 25 ms). Across all 67 recordings, 4 of 13,046 frames were dropped.
- **Start** is in ms from the start of the recording; the trigger is about 1 frame earlier. **Duration** runs from the first to the last frame with visible change (mean |Δ| above `thr`), so springs end where their tails fall below the threshold. **t90** is the time to 90% of projected progress.
- **Projected progress** is how far each frame has moved from the before-frame toward the after-frame (pixel-space projection). It is exact for fades and approximate for moves and scales. **Overshoot** is max(progress) − 1 when that exceeds 0.01; a real overshoot shows as progress above 1.
- **Segments.** One recording can hold several (for example open, then close, or one row per keypress). Ambient loops (onboarding orbs, the LoopingCard) make one long segment.
- **Pixel units.** Durations are measured on WebKit's actual output, so they can differ from the code values in `motion-catalog.md`. Those code values are the specification; the measurements show what the eye sees, which is what the Rune build is compared against.
- **Region.** The JSON's `size_px` is the recorded region (2× pixels). Most regions are the main window (1600×1200), the Summon window or the Tray window. `(ROI)` means the measurement used only a sub-rectangle given in `roi`.

Columns: recording · catalog IDs · what it shows · segments as `start · duration · t90 (ms) · overshoot` · frames / dropped.

## Onboarding

| recording | catalog | what | segments | frames |
|---|---|---|---|---|
| `onb-01-to-02` | ONB-09, ONB-10, ONB-11, ONB-12 | Onboarding beat 0 -> 1 (Get started). Ambient orb drift runs throughout (ONB-02). | 467 · 983 · 733.3 · 0.000 | 180 / 0 |
| `onb-02-save-stamp` | ONB-17..22 | Onboarding Save beat: Save it -> stamp lands, auto-advance after 720ms to Summon beat | 583 · 467 · 216.7 · 0.000<br>1483 · 717 · 500.0 · 0.000 | 270 / 0 |
| `onb-02-typing-preview` | ONB-14, ONB-15 | Onboarding Save beat: typing name + value builds the card preview | 667 · 150 · 150.0 · 0.000 | 360 / 0 |
| `onb-03-summon-open` | ONB-24..29, SUM-06 | Onboarding Summon beat: real ⌥Space opens the summon panel over the onboarding window | 550 · 350 · 283.3 · 0.000 | 240 / 0 |
| `onb-03-to-04` | ONB-09, ONB-25 | Onboarding Summon beat -> Tray beat (Got it) | 1267 · 617 · 533.3 · 0.000 | 210 / 0 |
| `onb-04-to-05` | ONB-09, ONB-10 | Onboarding Tray beat -> Setup beat | 1250 · 833 · 716.7 · 0.000 | 210 / 0 |
| `onb-04-tray-open` | ONB-24, TRY-07 | Onboarding Tray beat: real ⌥⇧Space shows the Tray (top-right) while onboarding reacts | 1050 · 333 · 266.7 · 0.000 | 210 / 0 |
| `onb-05-to-06-finish` | ONB-34..37 | Onboarding Setup -> Finish beat (stamped card, confetti +240/+480/+620ms; confetti may be eaten by StrictMode in dev) | 1233 · 750 · 650.0 · 0.000 | 270 / 0 |
| `onb-05-toggle-on-icon` | ONB-30, ONB-31 | Setup row icon tile tint change when 'Remember what you copy' turns on (crop: icon + label) | 1033 · 367 · 100.0 · 0.000 | 150 / 0 |
| `onb-05-toggle-row-off-on` | ONB-33 | Setup row: switch on->off then off->on (full row crop) | 1050 · 250 · 166.7 · 0.000<br>2583 · 250 · 100.0 · 0.015 | 240 / 0 |
| `onb-06-looping-card` | ONB-38..40 | Finish beat LoopingCard typing loop (crop: card). 45/180/36/330/1150/340/120ms timers | 17 · 4950 · 1050.0 · 0.000 | 300 / 0 |
| `onb-06-to-board` | ONB-41, ONB-01 | Open quickboard: onboarding overlay exits (+280ms) to the board | 1117 · 483 · 400.0 · 0.000 | 240 / 0 |

## Summon panel

| recording | catalog | what | segments | frames |
|---|---|---|---|---|
| `sum-arrow-nav` | SUM-15, SUM-16, SUM-17, SUM-19 | Summon: ↓↓↓↓ then ↑ — selection card glide (SEL spring 1100/60/0.5) + icon tile pop (POP 700/26) + hint swap | 1067 · 150 · 116.7 · 0.000<br>1567 · 183 · 133.3 · 0.000<br>2083 · 167 · 133.3 · 0.000<br>2600 · 167 · 133.3 · 0.000<br>3100 · 167 · 133.3 · 0.000 | 240 / 0 |
| `sum-close-esc` | SUM-03 | Summon close via Esc: instant orderOut, no exit animation (SUM-03) | 1033 · 117 · 66.7 · 0.000 | 150 / 0 |
| `sum-confidential-touchid` | SUM-32 | Summon: Enter on a Confidential item -> Touch ID sheet while the panel stays visible | 1150 · 67 · 33.3 · 0.000 | 299 / 1 |
| `sum-open` | SUM-02, SUM-06 | Summon panel open via ⌥Space (card entrance 0.13s tween per SUM-06), panel region only | 1083 · 133 · 0.0 · 0.000 | 150 / 0 |
| `sum-paste-close` | SUM-03, SUM-04, SUM-32 | Summon Enter on a text item: panel hides instantly, value on clipboard; ⌘V synthesis needs Accessibility (not granted to the test binary) so nothing pastes | 1167 · 1317 · 166.7 · 0.000 | 150 / 0 |
| `sum-scope-back` | SUM-09, SUM-13 | Summon: back pill returns to env chips (reverse slide) | 1133 · 333 · 16.7 · 0.000 | 150 / 0 |
| `sum-scope-category-pill` | SUM-10 | Summon: category chip select (layoutId scope-pill glide) + results filter | 1133 · 150 · 116.7 · 0.000 | 150 / 0 |
| `sum-scope-env-drill` | SUM-09, SUM-10 | Summon: click 'Work' env chip -> chip row slides out left / categories slide in (mode=wait), results filter | 1117 · 317 · 283.3 · 0.000 | 180 / 0 |
| `sum-touchid-cancel` | SUM-32, SUM-03 | Touch ID Cancel (UserCanceled) -> summon panel dismisses (SUM-32) | 1067 · 183 · 100.0 · 0.000 | 180 / 0 |
| `sum-type-filter` | SUM-20, SUM-14, SUM-22 | Summon: typing 'trip' filters results (list is intentionally instant; header label changes) | 1050 · 33 · 33.3 · 0.000<br>2783 · 217 · 66.7 · 0.000 | 240 / 0 |

## Tray

| recording | catalog | what | segments | frames |
|---|---|---|---|---|
| `tray-clip-move-to-shelf` | TRY-12, TRY-13, TRY-59, TRY-62 | Clipboard row 'move to Shelf': notice toast in/out (3.2s) | 1050 · 350 · 216.7 · 0.000 | 240 / 0 |
| `tray-clip-paste-flash` | TRY-60, TRY-39 | Clipboard row paste (↵): green flash + check badge after tray_paste resolves (≥140ms settle); ⌘V itself needs Accessibility, not granted to the test binary | 1067 · 400 · 416.7 · 0.000 | 210 / 0 |
| `tray-close-hotkey` | TRY-08 | Tray close via ⌥⇧Space (animated exit, then hide_tray) | 1050 · 100 · 83.3 · 0.000 | 180 / 0 |
| `tray-close-populated` | TRY-08 | Tray close via ⌥⇧Space (exit then hide_tray after 180ms) | 1017 · 100 · 83.3 · 0.000 | 148 / 2 |
| `tray-lane-switch` | TRY-40, TRY-26, TRY-27 | Tray lane chip switch Trip -> All (layoutId pill glide 520/36) + list change | 1133 · 333 · 100.0 · 0.000 | 150 / 0 |
| `tray-open-after-native-hide` | TRY-04 (Surprise 1) | Tray open right after an instant native hide (commit path): NO entrance spring, appears in one frame (TRY Surprise 1) | 1033 · 167 · 0.0 · 0.000 | 150 / 0 |
| `tray-open-populated` | TRY-02, TRY-07 | Tray open via ⌥⇧Space with staged Shelf (panel spring 440/30) | 1033 · 350 · 133.3 · 0.000 | 150 / 0 |
| `tray-row-select` | TRY-29, TRY-32, TRY-33, TRY-48 | Tray row checkbox select: row tint #edeff5, ink checkbox, footer swaps to selection actions | 1133 · 100 · 66.7 · 0.012 | 150 / 0 |
| `tray-view-switch-board` | TRY-15, TRY-24 | Tray header: Shelf -> Board mode | 1133 · 300 · 250.0 · 0.000 | 150 / 0 |
| `tray-view-switch-clipboard` | TRY-15, TRY-16, TRY-25 | Tray header: Shelf -> Clipboard view switch (pill glide + list transition) | 1133 · 233 · 200.0 · 0.000 | 150 / 0 |

## Commit sheet

| recording | catalog | what | segments | frames |
|---|---|---|---|---|
| `cmt-close` | CMT-02, CMT-10 | Commit sheet close (X) | 1100 · 250 · 133.3 · 0.000 | 150 / 0 |
| `cmt-open-from-tray` | CMT-11, CMT-01, CMT-02, TRY-04 | Tray 'Save all to board' -> tray hides natively (instant), main window shows the Commit sheet | 1133 · 283 · 116.7 · 0.000 | 240 / 0 |

## Main board

| recording | catalog | what | segments | frames |
|---|---|---|---|---|
| `brd-badge-roll-pin2` | BRD-14 | Sidebar Favorites count badge rolls 1->2 (slot-text: stagger 45ms, 300ms, cubic-bezier(0.34,1.56,0.64,1)); ROI = badge (ROI) | 1133 · 183 · 183.3 · 0.000 | 180 / 0 |
| `brd-banner-dismiss` | BRD-02 | Accessibility banner dismiss (X) | 1150 · 117 · 100.0 · 0.000 | 150 / 0 |
| `brd-drag-row-to-tray` | BRD-56..58, TRY-09..11 | Board image row drag-out (row dims to ghost, thumbnail recoil) carried into the Tray: Drop-to-Shelf overlay, drop, new staged row | 1083 · 1667 · 1516.7 · 0.000<br>3733 · 200 · 150.0 · 0.000 | 389 / 1 |
| `brd-env-switch` | BRD-13, BRD-22, BRD-39 | Sidebar env switch Work -> Personal: pill glide, header count slot-text, board content transition | 1000 · 267 · 133.3 · 0.000 | 180 / 0 |
| `brd-folder-hover-tilt` | BRD-40..43 | Folder card hover tilt + spotlight following the pointer (crop: the card) | 1817 · 750 · 183.3 · 0.234 | 210 / 0 |
| `brd-folder-open-zoom` | BRD-30, BRD-31, BRD-20, BRD-21 | Board: open the Travel folder (view zoom from the card) | 1167 · 250 · 166.7 · 0.000 | 180 / 0 |
| `brd-newitem-hover-press` | BRD-07, BRD-08, BRD-09 | New item button: hover sheen (.qb-shine 0.7s) + magnetic pull, press scale, release outside (no click). ROI = button (ROI) | 33 · 100 · 100.0 · 0.000<br>1033 · 2650 · 1816.7 · 0.000 | 240 / 0 |
| `brd-pin-star` | BRD-50..53, GLB-02, GLB-06 | Pin via row star: star pop + sparks + confetti + gold toast + row moves to Pinned | 1183 · 483 · 366.7 · 0.000 | 240 / 0 |
| `brd-row-hover` | BRD-46, BRD-47 | Item row hover: actions reveal + bg | 1150 · 33 · 50.0 · 0.119 | 150 / 0 |
| `brd-select-open` | BRD-25, BRD-67 | 'All types' Select menu open | 1117 · 150 · 66.7 · 0.000 | 150 / 0 |
| `brd-sidebar-nav-pill` | BRD-12, BRD-30 | Sidebar: Home -> Favorites (active pill glide + view crossfade) | 1017 · 350 · 166.7 · 0.000 | 180 / 0 |
| `brd-toast-stack` | GLB-02, GLB-03, GLB-04, BRD-48, BRD-49 | Three quick copies -> toast stack (max 3, auto-dismiss 2200ms, spring 420/30) + row CopyCheck swaps | 1133 · 3450 · 516.7 · 0.024 | 300 / 0 |

## ⌘K palette

| recording | catalog | what | segments | frames |
|---|---|---|---|---|
| `cmd-palette-open` | CMD-01 | ⌘K command palette open | single-frame change (instant open, no animation; filtered as <2 frames) | 150 / 0 |

## Sheets and modals

| recording | catalog | what | segments | frames |
|---|---|---|---|---|
| `sht-confirm-cancel` | SHT-42, SHT-43 | ConfirmDialog Cancel | 1133 · 200 · 100.0 · 0.000 | 150 / 0 |
| `sht-confirm-open` | SHT-42 | ConfirmDialog open (danger tone) from Settings Clear… (spring 0.4/0.14, scale .94, y10) | 1150 · 200 · 83.3 · 0.000 | 150 / 0 |
| `sht-cropper-open` | SHT-40 | Image cropper opens after choosing a folder cover (spring 0.4/0.14) | 1000 · 517 · 250.0 · 0.000 | 180 / 0 |
| `sht-customize-popover` | SHT-16 | Detail modal: Customize popover open | 1117 · 100 · 33.3 · 0.000 | 150 / 0 |
| `sht-detail-close-x` | SHT-03, SHT-04, SHT-11 | Detail modal close via X | 1133 · 117 · 83.3 · 0.000 | 150 / 0 |
| `sht-detail-copy` | SHT-13, SUM-43, GLB-02 | Detail modal Copy: CopyCheck icon swap (revert 1200ms) + green toast in/out (2200ms) | 1067 · 233 · 216.7 · 0.000<br>3333 · 117 · 83.3 · 0.000 | 210 / 0 |
| `sht-detail-open` | SHT-03..06 | Item detail modal open (0.24s tween, no y) | 1067 · 450 · 183.3 · 0.000 | 180 / 0 |
| `sht-detail-touchid-cancel` | SHT-07, SUM-45 | Detail reveal: Touch ID prompt cancelled by the user -> prompt closes, no toast (the rose 'shaking fingerprint' toast is only for failures, which can't be produced without a real fingerprint attempt) | 1067 · 67 · 66.7 · 0.000 | 240 / 0 |
| `sht-folder-save` | SHT-35, SHT-36, GLB-09 | Folder editor Save changes: modal exit + card cover re-bake to new tint | 1067 · 283 · 183.3 · 0.000 | 180 / 0 |
| `sht-newenv-create-close` | SHT-31, SHT-34, BRD-13 | NewEnvironmentModal: Create environment -> modal exit, sidebar env row appears | 1083 · 283 · 200.0 · 0.000 | 180 / 0 |
| `sht-newenv-icon-pick` | SHT-32, SHT-33 | NewEnvironmentModal: picking an icon re-pops the keyed header tile | 1083 · 117 · 50.0 · 0.000 | 150 / 0 |
| `sht-newenv-open` | SHT-31 | New environment modal open (sidebar +) | 1200 · 483 · 66.7 · 0.000 | 180 / 0 |
| `sht-newitem-confidential-toggle` | SHT-28 | New item sheet: Confidential switch on (ROI = switch only) (ROI) | 1050 · 183 · 133.3 · 0.000 | 150 / 0 |
| `sht-newitem-open` | SHT-19..24 | New item sheet open via ⌘N | 1083 · 500 · 116.7 · 0.000 | 180 / 0 |
| `sht-newitem-submit-mint` | SHT-30, BRD-55, GLB-06, GLB-08 | New item submit: done state, sheet close after +480ms, new row mints in (.qb-mint-row 1.15s), toast | 1067 · 800 · 683.3 · 0.000 | 240 / 0 |
| `sht-newitem-type-switch` | SHT-25 | New item sheet: type chip Note -> Code | 1117 · 200 · 166.7 · 0.000 | 150 / 0 |
| `sht-profile-open` | SHT-37, SHT-38 | Profile editor open from sidebar profile card | 1067 · 367 · 233.3 · 0.000 | 150 / 0 |

## Settings

| recording | catalog | what | segments | frames |
|---|---|---|---|---|
| `set-density-segmented` | SET-04 | Settings density segmented Comfortable -> Compact; ROI = control (ROI) | 1033 · 100 · 100.0 · 0.000 | 150 / 0 |
| `set-route-open` | BRD-01 | Sidebar Settings: route crossfade Home -> Settings (0.24s, blur 0.01px end) | 1017 · 450 · 416.7 · 0.013 | 180 / 0 |
| `set-toggle-reduce-motion` | SET-03, SET-14 | Settings toggle (Reduce motion) on then off; ROI = switch. Catalog: knob CSS left 200ms but .qb-press kills the track colour transition (ROI) | 1000 · 133 · 116.7 · 0.000<br>2367 · 200 · 66.7 · 0.000 | 210 / 0 |
