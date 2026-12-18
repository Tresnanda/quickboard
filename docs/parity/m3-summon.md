# M3 parity: the Summon panel

These measurements compare the Rune Summon panel (`crates/quickboard-app/src/summon/`) with the
v0.2.5 Tauri panel (`src/components/SummonPanel.tsx`), using the M0 references (`reference/m0/screens/sum-*`,
`reference/m0/recordings/sum-*`).

They were measured on 2026-12-19 on fedora. It has no GPU, so everything renders through Mesa
llvmpipe in a headless window at scale 2, on the same demo data as the references. Each still was
snapped 3 s into a script from `m3/tools/scripts/`.

## Stills

Each side-by-side in `m3/` shows the reference, then ours, then the per-pixel difference ×4, all
over the M0 backdrop `#d4d4d8`. Edges are in points (2× pixels / 2), measured with
`m3/tools/edges.py` (card box from alpha, the selection's white run, the footer hairline, the
chip ink) and `m3/tools/ink.py` (text ink boxes).

| state | reference → ours | measured | differences left |
|---|---|---|---|
| sum-01 default | [sum-01-default](m3/sum-01-default.png) | card 620 × 460 at (40, 40) in both; footer border 461.5 in both; selection 161.5–221.0 → 162.0–221.5 | text, glyphs, +0.5 pt rows at full height (see below) |
| sum-02 4th row selected (↓↓↓) | [sum-02-row4-selected](m3/sum-02-row4-selected.png) | selection 339.5–398.5 → 340.0–399.0 | as sum-01 |
| sum-03 query "tr" | [sum-03-query-tr](m3/sum-03-query-tr.png) | card height 406.0 in both; selection 162.0–221.5 in both; footer 407.5 in both | text, glyphs |
| sum-04 query "trip" | [sum-04-query-trip](m3/sum-04-query-trip.png) | card 229.0 in both; selection 162.0–222.0 in both | text, glyphs |
| sum-05 Work drilled | [sum-05-env-drilled](m3/sum-05-env-drilled.png) | as sum-01 (460 tall, rows +0.5 pt) | text, glyphs, +0.5 pt rows |
| sum-06 Work › Engineering | [sum-06-category-active](m3/sum-06-category-active.png) | as sum-01; chip pills to 0.5 pt | the reference caught the pill mid-glide: its "All" chip is still fading. Ours is settled. |
| sum-07 query "passport" (Confidential) | [sum-07-confidential-row](m3/sum-07-confidential-row.png) | card 228.5 in both; selection 162.0–221.5 in both | lock glyph (Hugeicons) |
| sum-10 query "cabin" | [sum-10-query-cabin](m3/sum-10-query-cabin.png) | card 228.5 in both | text, glyphs |
| sum-11 query "deploy" (board + recent copies) | [sum-11-query-board-and-clips](m3/sum-11-query-board-and-clips.png) | card 314.5 in both; footer 316.0 in both | text, glyphs |
| sum-12 no match → Save "qwertyuiop" | [sum-12-no-match-save-new](m3/sum-12-no-match-save-new.png) | card 229.0 in both; Save row 162.0–222.0 in both | text, plus glyph |

**Not compared: sum-08 and sum-09.** They show the macOS Touch ID sheet over the panel. Linux has
no LocalAuthentication, so the sheet can't be drawn here. The behaviour behind them is covered
headlessly:
- a denying authorizer copies nothing and keeps the panel open with "Couldn't unlock. Try again";
- the panel stays up while the prompt holds focus;
- Cancel hides it.

The sheet itself is on the Mac checklist below.

**Differences that remain, and why:**
- **Text rasterisation.** Ours is Rune's text stack on Linux, the reference is WebKit on macOS.
  Text widths match within 0.5 pt (for example the row title runs 107.0–206.5 in both). Glyph
  tops sit 0.5–1 pt higher in ours because the cap height rounds differently. This produces the
  doubled outlines in every diff column.
- **Keycap width.** `<kbd>` caps use the monospace family, as the TS panel's preflight does. The
  Mac resolves this to SF Mono and fedora to Noto Sans Mono, so the caps differ by a point or two:
  `esc` 619.5–634 against 618.5–636, and the footer's ⌘↵ 136–154.5 against 136–157. They should
  match on the Mac.
- **Icon glyphs.** Icons come only from `quickboard_theme::icons` (lucide → Hugeicons). The file,
  sticky-note, lock and plus tiles draw different glyphs at the same size, stroke and tint.
- **+0.5 pt on full-height lists** (sum-01, 02, 05, 06). When the card is at its 460 pt cap, the
  reference's scroll container rounds its rows 0.5 pt up (161.5 against 162.0). Shorter states
  agree exactly, so this is WebKit rounding, not layout.

Fixed while measuring (commit 0435e21):
- the footer was 1 pt short (it now lays out inside its top border);
- the keycaps now use the mono family;
- scope chip keys now name their environment, so scripts can address them.

### Re-check after integrating M4–M6 (2026-12-19)

Re-rendered after the screens were integrated and their primitives folded into `src/ui/`
(the M5 merge). All ten Summon stills are byte-identical to the ones above, so every
measurement holds. Summon's code didn't change.

## Motion

Both motion sets were measured (`QUICKBOARD_MOTION=exact|canonical`). `m3/tools/measure.sh`
renders `m3/tools/scripts/motion.json` headlessly at 60 fps, cuts one clip per interaction, and
runs the M0 analyser (`reference/m0/tools/analyze.py`) on each, with the same `--thr`/`--gap`
the matching recording used. The numbers are therefore the same pixel-space measure as
`reference/m0/recordings.md`:
- duration: first to last visibly changed frame;
- t50/t90/t100: from the first changed frame;
- overshoot: progress above 1.

Frame strips are in `m3/motion/`, one per interaction and set. The reference strips are
`reference/m0/recordings/<name>.jpg`.

| interaction | reference (recording) | ours, exact | ours, canonical | reading |
|---|---|---|---|---|
| Open, SUM-06 (`sum-open`) | 133 ms; t90 0, t100 150 (first frame already 0.97) | 100 ms; t50 17, t90 50, t100 84 | same as exact | Both sets use one curve here (0.13 s ease-out: opacity 0, scale 0.985, y −4 → rest). Our first visible frame comes 33 ms after the hotkey, at 0.49 opacity. WebKit shows almost nothing of the tween before its first composited frame. |
| Selection glide ↓↓↑, SUM-15/16/17 (`sum-arrow-nav`) | 150–183 ms; t50 33–67, t90 117–133, t100 150–183, no overshoot | 150 ms ×3; t50 17–50, t90 67, t100 150–167, no overshoot | same as exact (CURSOR keeps SEL) | Same settle, but our t90 is about 50 ms earlier. Geometrically ours is the SEL spring exactly (1100/60/0.5, ζ ≈ 1.28): the trace gives 0.864 at 100 ms against 0.864 analytic. In the reference, the hint and row text change on frame 1 (the 0.37 jump) and the layoutId projection moves a frame later; shifted by that frame, the two curves agree from 100 ms on. |
| Category pill, SUM-10 (`sum-scope-category-pill`) | 150 ms; t90 116.7, t100 166.7 | 150 ms; t90 117, t100 167 | 167 ms; t90 134, t100 184 | Exact matches. Canonical is the proposed PILL spring (0.28 s, bounce 0.2), slightly longer by design. |
| Environment drill, SUM-09 (`sum-scope-env-drill`) | 317 ms; t90 283, t100 333 | 217 ms; t90 184, t100 234 | 200 ms; t90 184, t100 217 | Same shape: a jump, a hold while the old row leaves (`mode="wait"`), then the new row. Our hold is 150 ms, the reference's 183 ms (its exit preset is 0.16 s in both). The reference's tail has a second step (0.78 → 1.0 over ≈ 80 ms) as its "All" pill projects in after the row, which ours doesn't have, because our pill now enters with its row. |
| Back pill, SUM-09/13 (`sum-scope-back`) | 333 ms; t100 350 | 250 ms; t90 100, t100 267 | 234 ms; t90 100, t100 234 | Same story as the drill: the reference's late pill step isn't reproduced. |
| Close on Esc, SUM-03 (`sum-close-esc`) | 117 ms of fading | instant hide | instant hide | Per SUM-03 the TS panel hides with an instant `orderOut` and no exit animation. The 117 ms in the recording is the window server's own fade, which only the Mac can show (checklist). |

The pill clips also log a small segment about 550 ms after the click. It's confined to the tapped
chip (its press/hover state at the end of the scripted tap), not the pill.

Fixed while measuring (commits 1d2c7ee and ff6ad82):
- **The card entrance never played.** In Rune, showing a hidden window is a settling commit, and
  it lands every transition and sequence. The card now remounts on the poll one frame after the
  reveal, plays SUM-06 as a one-shot keyframe sequence, and draws transparent until then.
- **Filtering and scoping glided the result rows** into their new places. The TS list swaps
  instantly. Now only the selection, the tile pop and the hint animate inside the list.
- **The scope pill flew across an environment drill**, sitting as a bare blob through the exit.
  It now has one match id per chip row.

## Mac checklist (can't be verified on fedora)

1. **Open.** ⌃⌥Space (dogfood) shows the panel on the pointer's display, with its top at
   (screen height − 540) / 3: 147 pt on a 982 pt screen. The panel must not activate Quickboard,
   so the frontmost app keeps its menu bar. This covers `platform/macos.rs`'s `pointer_display`
   (CGEvent location + `CGDisplay::displays_with_point`), which only compiles on macOS: build it
   there.
2. **Entrance on every open.** The card fades and scales in from 0.985 each time, with no frame
   of an unanimated card first. On the Mac the reveal may span more than one frame, so if the
   card just appears, `Entrance::Armed` needs to wait longer.
3. **Paste.** Enter on a text Item hides the panel, and ⌘V lands in the previous app (needs
   Accessibility). The pasted Item leads Recent the next time.
4. **Touch ID (sum-08/09).** On a Confidential row, Enter puts up the sheet while the panel stays
   visible:
   - Cancel hides the panel;
   - a failed match leaves "Couldn't unlock. Try again" in the footer;
   - success pastes.
5. **Blur.** Clicking another app hides the panel, but the Touch ID sheet and showing the Tray
   (⇥) don't.
6. **Close.** Esc hides at once, matching `sum-close-esc`.
7. **Keycaps.** They render in SF Mono, and their widths match the reference (esc 618.5–636).
8. **Thumbnails.** Image Items show their 36 pt thumbnails; Confidential ones show the lock.
9. **Motion feel.** Run both sets (`QUICKBOARD_MOTION=canonical|exact` in a debug build) and check
   the selection glide, chip pill, drill and back with the system's Reduce Motion on and off.
   Under Reduce Motion everything lands at once and fades only.

## Reproduce

```sh
cargo build -p quickboard-app                    # through ~/dev/heavy on fedora
Q=target/debug/quickboard
$Q --demo --script docs/parity/m3/tools/scripts/sum-03.json --window summon --at 3.0 --scale 2 --snap sum-03.png
python3 docs/parity/m3/tools/sbs.py reference/m0/screens/sum-03-query-tr.png sum-03.png sbs.png
python3 docs/parity/m3/tools/edges.py sum-03.png
docs/parity/m3/tools/measure.sh ~/dev/tmp/m3-summon     # motion: needs ffmpeg and uv
```
