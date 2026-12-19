# Motion pass: making Rune's motion feel like v0.2.5's

The owner's feel check (2026-12) found motion in general worse than v0.2.5 and onboarding "barely animated": no text
cascade worth the name, no stamp, nothing fluid. This pass audited all 327 catalog entries
([motion-audit.md](motion-audit.md)), fixed what it could in the app, and measured 16 interactions before and after
against the v0.2.5 recordings.

- **Before:** 43d5ef6. **After:** this branch (024956e … bda0fcc).
- **Audit counts** (most severe part per id): before a 97, b 61, c 32, d 41, n/a 96; after a 158, b 54, c 12, d 4,
  n/a 99.

## Why it felt worse

Three causes, in order of how much they took away:

1. **Commits nothing in the window caused landed in one frame** (the 41 `d` rows). Rune animates a commit only when
   input in that window caused it, or when its `Tx` asks with `tx.animated()`; `tx.animated()` reached only the main
   window's commit. So hotkeys, polls, task results, core events and changes made in another window snapped: the
   Save → Summon advance, the onboarding reactions to the hotkeys, every Summon and Tray flash, Tray rows from a drop,
   the logo flip, the LoopingCard, the overlay's exit. `motion::Cause` now records which windows should animate their
   next commit; each window's own poll (`SharedWindowSpec::poll`, added for Summon and the Tray) takes its cause and
   marks its commit animated.
2. **Rune's transition clamps flattened the big moves.** A presence transition that travels drops its blur, blur is
   capped at 4 pt, scale at [0.9, 1.1] (0.5 with `allow_small_scale`). Onboarding's rising blocks lost their 6 pt blur,
   the kinetic headline its 5 pt, the beat zoom went .9 instead of .86, the summoned card .5 with 4 pt instead of .25
   with 12 pt, badges .5 instead of 0. These now run as property motion from a from-pose (two-phase: mount at the
   from-pose, flip on the next frame) or as keyframe sequences (`motion::pop_beats`, `rise_beats`), which aren't
   clamped.
3. **One canonical preset had replaced several long curves.** `FADE`'s 0.24 s had replaced onboarding's 0.45–0.52 s
   beats, rises and headline; `CELEBRATE`/`MODAL` the hero flips; `PRESS` the folder lift; one `FOLLOW` spring the
   magnetic pull and tilts. New families (`STORY`, `HERO`, `LIFT`, and `FOLLOW` as a family) keep each site's own
   curve and only unify reduced motion (amendment in `docs/design/motion.md`).

Plus a bug: elements with their own `.opacity(0.0)` and a keyframe sequence multiplied every keyframe to nothing, so
the stamp, its rings, the sparks and the bursts never showed.

## What changed, by area

- **Onboarding (ONB-01 … ONB-41):** every poll step animates; the beat zoom (.86 → 1 → 1.14), rising blocks (y 18,
  blur 6) and per-character headline (y 18, blur 5, 28 ms apart) run as properties; the stamp squash-and-stretch
  (scaleX/Y keyframes over 0.55 s) and keycap squash (scaleY .76, y 5) are stepped from the poll; the stamp and badge
  slams ride their baked 520/12 spring; the preview flips up from rotateX −55°; the summoned card materialises from .25
  with a 12 pt blur; the overlay leaves growing to 1.05 with a 10 pt blur. New: the PrimaryButton shine, the
  OnboardCard tilt and sheen (on `Live` values), confetti for Finish and Open quickboard, the orb parallax on a `Live`
  offset.
- **Summon and Tray:** flashes, task results and core changes animate in both windows; the flash and pasted badges
  pop from 0 / .4 with their −30° / −25° turns; the Tray checkbox glyph from .3; the "Save to board" row rises though
  typing mounts it; the failed-unlock fingerprint shakes.
- **Board:** folder spotlight and card-hover shadow, New item's magnetic pull and sheen, the empty state's floating
  tile and CTA sheen, Copy ↔ Check cross-fades (rows and the detail's Copy button), the star pop with sparks and
  confetti (rows and detail), the mint row dropping in under its tint, the Tray dot's ping halo, the launch's row
  cascade, icon tiles popping from .4.
- **Global:** toasts keep their blur (the slot travels, the pill blurs in place) and rise from any commit;
  ⌘K and its hint, and onboarding's Skip and Back, come and go at once as in v0.2.5; Settings' task results and poll
  animate.

## Measurements

Rendered headless at 60 fps and 2× with each interaction's real trigger (hotkey, click, poll timer) and analysed with
M0's `analyze.py` using the matching recording's parameters. Each cell lists the motion segments as
`t90 / settle ms` from the segment's start (t90: 90 % of the change done; settle: it stops), with overshoot when
there is any. `--start` and the scripts are in [tools/clips.txt](motion-pass/tools/clips.txt).

| clip | v0.2.5 recording | v0.2.5 | before | after |
|---|---|---|---|---|
| onb-get-started | `onb-01-to-02` | 733 / 1000 | 500 / 584 | 700 / 800 |
| onb-save-stamp | `onb-02-save-stamp` | 217 / 483; 500 / 733 | 67 / 83 | 350 / 450; 400 / 517; 67 / 83 |
| onb-summon-hotkey | `onb-03-summon-open` | 283 / 350 | 167 / 300 | 283 / 300, 4.2% |
| onb-got-it | `onb-03-to-04` | 533 / 633 | 467 / 567 | 500 / 617 |
| onb-tray-hotkey | `onb-04-tray-open` | 267 / 350 | 0 / 233 | 283 / 333 |
| onb-finish | `onb-05-to-06-finish` | 650 / 767 | 567 / 650 | 767 / 867 |
| onb-exit | `onb-06-to-board` | 400 / 500 | 267 / 267 | 417 / 583 |
| sum-open | `sum-open` | 0 / 150 | 50 / 84, 1.5% | 50 / 84, 1.5% |
| sum-nav | `sum-arrow-nav` | 117 / 150; 133 / 183; 133 / 183; 133 / 167; 133 / 167 | 117 / 167; 117 / 167; 117 / 150 | 117 / 167; 117 / 167; 117 / 150 |
| tray-open | `tray-open-populated` | 133 / 350 | 134 / 300 | 134 / 300 |
| tray-row-enter | `brd-drag-row-to-tray:1` | 150 / 217 | 150 / 267 | 150 / 267 |
| tray-close | `tray-close-populated` | 83 / 117 | 50 / 233 | 50 / 233 |
| sheet-open | `sht-newitem-open` | 117 / 517 | 150 / 333 | 150 / 333 |
| toast | `brd-toast-stack` | 517 / 1850, 2.4% | 200 / 550; 16 / 66 | 200 / 550; 16 / 66 |
| folder-hover | `brd-folder-hover-tilt` | 183 / 217, 23.4% | 1000 / 1000 | 1000 / 1000 |
| folder-drill | `brd-folder-open-zoom` | 167 / 267 | 200 / 317 | 134 / 234 |

Reading it:

- **Onboarding** moved from short or one-frame changes to v0.2.5's lengths. The Tray hotkey's reaction went from a
  one-frame swap (t90 0) to 283 ms (v0.2.5 267); the Save tap went from one 83 ms change (the stamp invisible, the
  advance instant) to the stamp (350 / 450) and the advance (400 / 517), v0.2.5's two segments; the summoned card now
  overshoots (4 % of the frame) on its 230/17 spring. Finish runs about 100 ms longer than v0.2.5's recording: the
  old beat exits on its 0.34 s ease-in, then the new one enters and its headline cascades, as the catalog describes
  (checked frame by frame); not tuned further.
- **Summon, Tray rows, sheets:** unchanged, and they were already within a frame or two of v0.2.5 on these clips;
  their fixes were on other paths (flashes, task results, drops), which these clips don't trigger.
- **Toast:** unchanged by this measure; the restored 4 pt blur doesn't move the analyser's ROI difference.
- **Folder hover** can't be measured this way: the pointer moves for the whole clip, so the tilt changes all the
  time (1000 / 1000 either way). The side-by-side shows the new lift, shadow and spotlight.
- **Folder drill** is the press recoil on `RECOIL` instead of `PRESS`; the zoom itself is unchanged.

### Frame pacing

Traced 6 s of onboarding (stamp, Save → Summon advance, keycaps) at 120 Hz with `--trace`: 732 frames, of which 117
rebuilt the view. Rebuilds cluster in the two squash windows (0.55 s stamp, 0.42 s keycaps: 75 rebuilds in 1 s),
because `scale_xy` has no property motion and is stepped from the poll. Everything else (beat zoom, rises, slams,
bursts, confetti, the orb parallax, card tilt and sheen, folder tilt and spotlight, New item's pull) animates on the
render thread: pointer-driven effects move `Live` values (`tx.live_only()`), so a pointer move never rebuilds the
view. The trace's CPU times (p50 22 ms, p95 126 ms) are a debug build on llvmpipe, software GPU, with other jobs on
the machine; they say nothing about a Mac. Check on the Mac with a release build and `--trace`.

## Videos

Not committed; on `fedora` in `~/dev/tmp/motion-pass/videos/`, one per clip above (16): v0.2.5's reference frames
(each held from its recorded time to the next, so the reference runs at real speed, in steps), Rune before, Rune
after, aligned on each one's first change. The "after" videos come from c5f3cfe's parent (af1be64); the last two
commits' fixes (icon pops, shake, ping, ⌘K instant, detail star and copy) aren't in any of the 16 clips.

To reproduce:

```sh
# build each binary, then (LABEL is before or after; never /tmp)
Q=path/to/quickboard ~/dev/heavy docs/parity/motion-pass/tools/capture.sh ~/dev/tmp/motion-pass LABEL
python3 docs/parity/motion-pass/tools/compare.py ~/dev/tmp/motion-pass/before ~/dev/tmp/motion-pass/after
uv run docs/parity/motion-pass/tools/sbs.py NAME RECORDING[:SEG] BEFORE_DIR AFTER_DIR OUT.mp4
```

## What still differs

- **Approximations kept** (54 `b` rows): presence blur capped at 4 pt on the Tray's mode and tab crossfades (TS 7 and
  6) and the board title swap (TS 5); the sidebar and subtitle counts roll as one number, not per digit; no height
  reveal on the environment list and the Tray's footer bar; several centre-anchored popovers where the TS scaled
  from a corner; a few presses the TS didn't have; the setup chip pulse peaks at 40 %.
- **Still missing** (12 `c`): Summon file drop and drag-out (SUM-27 … 31) and the board's drag ghost and recoil
  (BRD-56, BRD-57): Rune's `drag_out` reports no drag start. The milestone celebration (GLB-07), the update download
  progress fill (BRD-05, the polish agent's banners), the Summon save button's colour change on typing (SUM-23),
  the Replay button's sheen (SET-13).
- **Still instant** (4 `d`): the accessibility and update banners (BRD-02, BRD-04, the polish agent's), the Tray dot's
  first pop (BRD-28) and Tray thumbnails fading in (TRY-35, the perf agent's thumbnail loading).
- **Rune limits worth lifting** (not done here, no core changes): property motion for `scale_xy`, so squash needn't
  rebuild per frame; a drag-start callback on `drag_out`; a blur cap above 4 pt for presence; `tx.animated()` reaching
  every window a commit changes.

## On the Mac

The feel check is the judge; headless frames can't show 120 Hz smoothness. Look at:

1. **Onboarding end to end** (Settings → Replay): the headline cascade, the beat zoom, Save's stamp squash and slam,
   both hotkey reactions (keycap squash, headline swap, summoned card), the Accessibility badge, Finish's confetti and
   the overlay's exit. Any hitch at 120 Hz in the stamp's 0.55 s points at the per-frame rebuild.
2. **Pointer effects:** orb parallax and OnboardCard tilt in onboarding; folder tilt, spotlight and lift; New item's
   pull and sheen. They should track without lag and settle with a little overshoot.
3. **Cross-window motion:** ⌥⇧Space into a staged item, ⌘C and ⌘↵ in Summon (flash and badge), dropping files on the
   Tray (rows and mode switch), staging from Summon with the Tray open, draining the shelf from the Tray with the
   board's nudge and commit sheet showing.
4. **Pin and copy:** a row's and the detail's star (pop, sparks, confetti), Copy ↔ Check, a new item's mint row.
5. **Reduce Motion** (both the app toggle and the OS): transforms and blur change at once, fades stay, loops and
   celebrations stop.
