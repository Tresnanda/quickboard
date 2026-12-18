# M6 parity: Settings, onboarding and the recovery screen

These measurements compare the Rune screens in `crates/quickboard-app/src/{settings,onboarding,recovery}/`
with v0.2.5's `src/routes/Settings.tsx` and `src/components/Onboarding.tsx`, using the M0 references
(`reference/m0/screens/{set,onb}-*`, `reference/m0/recordings/{set,onb}-*`). The method is M3's
(`m3-summon.md`).

They were measured on 2026-12-19 on fedora. It has no GPU, so everything renders through Mesa
llvmpipe in a headless window at scale 2. Settings runs on the demo data (`--demo --scene settings`)
and onboarding on a fresh first run (`--first-run`).

## Stills

`m6/tools/stills.sh` renders every state and writes the side-by-sides in `m6/`. Each shows the
reference, then ours, then the per-pixel difference ×4, over the M0 backdrop `#d4d4d8`. The scripts
are in `m6/tools/scripts/`. `onb_scripts.py` writes the onboarding ones, each state extending the
one before it, as `reference/m0/screens.md` describes. Edges are given in points (2× pixels / 2),
read from hairline and luminance-step scans of single columns.

The references show v0.2.5's sidebar and its "2 things waiting in your tray" toast. Since the
M5 merge ours does too: Settings is mounted in M5's board card beside its sidebar, with the
Tray's nudge centred at the top (the reference's sat 40 pt further right). The sidebar and the
nudge are M5's and M4's, compared in their own docs, and are not compared here.

| state | side-by-side | measured | differences left |
|---|---|---|---|
| set-01 top | [set-01-top](m6/set-01-top.png) | Card edges at 107.5, 174.5, 191.5, 276.5, 322.0, 386.0, 401.0–434.0 (select), 449.5 in both (profile, stats, Behavior card, rows) | Text and glyphs. Also the Launch at login hint wraps to two lines (see below), so the rows under it sit 17 pt lower |
| set-02 Behavior → Security | [set-02-page2](m6/set-02-page2.png) | Scrolled to the reference's Density row. Card and row edges match within 0.5 pt (108.5 → 109.0, 172.5, 236.0 → 236.5, 317.0 → 317.5, 362.5 → 363.0) | The Recovery key row (M1d, after the reference) sits where v0.2.5's encrypted-at-rest note was. The note now follows it. |
| set-03 Density Compact | [set-03-density-compact](m6/set-03-density-compact.png) | as set-02; the white segment moves to Compact | as set-02 |
| set-04 bottom | [set-04-bottom](m6/set-04-bottom.png) | Data & Backup, Updates and About edges within 0.5 pt (122.0, 153.0, 169.5, 194.5, 225.5, 250.5, 314.0 → 314.5, 359.5 → 360.0, 384.5 → 385.0, 415.5 → 416.0, 440.5 → 441.0, 486.0 → 486.5, 550.0) | The reference caught Export…/Import… mid-blur. The version reads ours (`CARGO_PKG_VERSION`). |
| onb-01 Hello | [onb-01-welcome](m6/onb-01-welcome.png) | Get started 389.5–434.5 in both, dots in both | The logo sits 2 pt higher: it floats on a 4.6 s loop, so its height depends on the snap time. Its tile picks up a faint tint from its glow. Text; ambient orbs (a different phase of their loop) 
| onb-02 Save, empty | [onb-02-save-empty](m6/onb-02-save-empty.png) | fields 201.5–244.5 and 252.5–295.5 in both | Ours shows the focused field's ring and scale. The reference's autofocused field has the caret but no ring, because v0.2.5's focus state never sees autofocus. |
| onb-02 Save, filled | [onb-02-save-filled](m6/onb-02-save-filled.png) | fields within 0.5 pt; preview card and Save it within 1 pt | preview icon glyph (Hugeicons sticky note); text |
| onb-03 Summon, idle | [onb-03-summon-idle](m6/onb-03-summon-idle.png) | headline, subtitle, Skip for now, dots within 0.5 pt | The keycaps bob (0 → −6 pt over 1.8 s, `repeat: Infinity`), so their offset depends on the snap time. This one is snapped near the reference's phase. |
| onb-03 "There it is" | [onb-03-summoned](m6/onb-03-summoned.png) | card 359.0–405.5 and Got it 405.5–450.5 in both | glyph tops 1–1.5 pt higher (text rasterisation, as in M3); card icon glyph |
| onb-04 Tray, idle | [onb-04-tray-idle](m6/onb-04-tray-idle.png) | keycap boxes, text lines and links within 1 pt | ⇧ keycap glyph (Noto's ⇧ against SF's); glyph tops 0.5–1 pt higher |
| onb-04 "There's your tray" | [onb-04-tray-shown](m6/onb-04-tray-shown.png) | Got it 358.5–403.5 in both | ⇧ glyph; glyph tops 0.5–1 pt higher |
| onb-04 after Got it | [onb-04-tray-gotit](m6/onb-04-tray-gotit.png) | as tray-shown | as tray-shown |
| onb-05 Setup, off | [onb-05-setup-off](m6/onb-05-setup-off.png) | Continue's top at 423.0 in both; rows within 1 pt | row icon glyphs; glyph tops 0.5–1.5 pt higher |
| onb-05 Setup, clipboard on | [onb-05-setup-clip-on](m6/onb-05-setup-clip-on.png) | as onb-05; the green track and tinted chip match | The row's ring is drawn 1 pt off because the row keeps its hover lift after the click. |
| onb-06 Finish | [onb-06-finish](m6/onb-06-finish.png) | hero, card and button widths match | The subtitle wraps (see below), so the column, which is centred, sits 6 pt higher. The LoopingCard is mid-typing: the reference was typing its built-in "you@company.com" example and ours the saved item. The phase differs by design. |

**Not compared.**
- **The recovery screen.** M0 predates it (M1d), so there is no reference capture. Its layout
  follows `RecoveryScreen.tsx` token by token (`quickboard_theme::onboarding::recovery`), and its
  behaviour is covered headlessly in `tests/recovery.rs`.
- **onb-03's real Summon panel over onboarding.** This is M3's panel, compared in `m3-summon.md`.

**Differences that remain, and why:**
- **Two one-line texts wrap on Linux.**
  - **Settings' Launch at login hint.** The canonical switch is 44 wide, where v0.2.5's Settings
    switch is 42. That leaves the hint a 396 pt column for 396–398 pt of text.
  - **Onboarding's Finish subtitle.** It runs 359 pt of ink inside a `max-w-[360px]` box.

  Elsewhere our text widths match the reference within 0.5 pt (for example onb-04's subtitle,
  383 pt in both), so both wraps are sub-point layout rounding against tight boxes. They are on the
  Mac checklist. If the hint still wraps there, the fix is a copy or width decision, not a layout
  one.
- **Text rasterisation and glyphs.** These are as in M3: Rune's text on Linux against WebKit on
  macOS, and Hugeicons against lucide.
- **Ambient orbs.** They drift on 7–14 s loops, so every onboarding diff shows soft colour blobs.

**Fixed while measuring:**
- **Borders now take layout space, as CSS's do (border-box).** Cards, inputs, buttons, the select,
  toasts, the code grid and the stand-in shell's cards had drawn their 1 pt border over their
  padding. That made every bordered card 2 pt short and shifted Settings by up to 10 pt by its
  bottom. The shell cards also gained v0.2.5's `border-[var(--border)]`.
- **Density's segments now swap on one frame (SET-04)** instead of fading the white pill (see
  Motion).

### Re-check after integrating M4–M6 (2026-12-19)

`m6/tools/stills.sh` re-rendered after the M5 merge, with `settings/kit.rs` folded into
`src/ui/`:

- **onb-01 to onb-06:** pixel-identical to the pre-merge renders. Every measurement holds.
- **set-01 to set-04:** pixel-identical to the pre-merge renders everywhere but the sidebar
  (M5's real one replaces the stand-in) and the Tray nudge over the top of the card (292–742 ×
  18–86 pt). Every card and row edge in the table is below 107 pt, so all of them hold. The
  nudge now covers the "Settings" title's right half, as the reference's covered its right end.
- **The Launch at login hint** still wraps (the 44 pt switch). The copy is left as it is, for
  the Mac to decide.

The fold kept each switch's colours, knob shadow, curves and press depth (`ui::switch::Site`),
the segmented control's instant swap and the select, so the motion table above should hold.
It was not re-recorded.
Settings' toasts are now the app's one stack. They enter and leave on `Toast.tsx`'s GLB-02/03/04
(y 22, scale .9, blur 4 in; y 10, scale .92, blur 2 out) with its tone colours, where M6's stand-in
had approximated GLB-03. They weren't measured. The confirm dialog is the shared one (same tokens),
with Cancel still focused first.

## Motion

`m6/tools/measure.sh` renders `scripts/motion-onb.json` (first run) and `scripts/motion-set.json`
(Settings, scrolled to the reference's position) headlessly at 60 fps in both motion sets
(`QUICKBOARD_MOTION=exact|canonical`). It then cuts one clip per interaction and runs the M0
analyser (`reference/m0/tools/analyze.py`) with the `--thr`/`--gap`/`--roi` of the matching
recording. Frame strips are in `m6/motion/`.

Columns are duration · t50 · t90 · t100 in ms, from the first visibly changed frame; overshoot
is shown only where it is above 0.01.

| interaction | reference | ours, exact | ours, canonical | reading |
|---|---|---|---|---|
| Beat 0 → 1, Get started (`onb-01-to-02`, ONB-09/10/11) | 983 · 283 · 733 · 1000 | 600 · 150 · 533 · 616 | 550 · 17 · 500 · 567 | Same shape: the old beat zooms out at 1.14, a gap, then Rise and the kinetic headline. Aligned on the pressed button, both clear the old beat about 100 ms later. The reference's new beat starts 233 ms after that, ours 133 ms: ours mounts the moment the 0.34 s exit ends, as the catalog specifies, while the reference adds React's mount latency. The reference's segment also runs on through the headline cascade to +1000 ms. Ours drops below `thr 0.25` at +616 ms with the cascade still running. Each frame's change is smaller in ours because the glyph blur is softer than WebKit's, which is likely why. Canonical starts sooner because its press curve shows on the first frame. |
| Summon → Tray, Got it (`onb-03-to-04`, ONB-09/25) | 617 · 133 · 533 · 633 | 617 · 133 · 500 · 633 | 550 · 34 · 467 · 567 | Exact matches within one frame. Canonical is ≈ 70 ms shorter by design (the canonical exit curve). |
| Tray → Setup (`onb-04-to-05`, ONB-09/10) | 833 · 583 · 717 · 850 | 716 · 550 · 666 · 733 | 700 · 600 · 667 · 717 | Same shape. t90 is within 50 ms. The tail is ≈ 117 ms shorter, the same mount-latency gap as beat 0 → 1. |
| Setup row switch on → off (`onb-05-toggle-row-off-on`, ONB-33, row ROI) | 250 · 100 · 167 · 233 | 117 · 17 · 67 · 134 (overshoot 0.011) | 150 · 83 · 133 · 166 (overshoot 0.011) | v0.2.5's onboarding switch fades its track over 0.2 s and springs its knob. Ours keeps the knob's spring (exact) and fades the track on the canonical hover curve in both sets. Exact's t90 is earlier because its press scale shows on the first frame. |
| Setup row switch off → on | 250 · 67 · 100 · 133 (overshoot 0.016) | 217 · 50 · 100 · 150 (overshoot 0.019) | 150 · 50 · 100 · 150 | Exact matches within a frame, overshoot included. |
| Settings switch off → on (`set-toggle-reduce-motion`, SET-03, switch ROI) | 133 · 117 · 117 · 150 | 233 · 150 · 217 · 250 | 216 · 133 · 200 · 233 | Longer by design. v0.2.5's `.qb-press` killed the track's colour transition, so its track snapped (a reference bug the brief excludes). Ours fades it on the canonical hover curve. |
| Settings switch on → off, now with Reduce motion on | 200 · 50 · 67 · 217 | 150 · 34 · 84 · 167 | 150 · 34 · 67 · 167 | The reference ignores its own Reduce motion, so its knob slides for 200 ms. Ours honours it: the knob jumps and only the colour fades. |
| Density segmented → Compact (`set-density-segmented`, SET-04, control ROI) | 100 · 100 · 100 · 117 | 100 · 83 · 83 · 117 | 117 · 83 · 83 · 133 | Exact matches. Before the fix both sets measured 333 ms, because the pill and label colours faded. |
| Typing builds the preview (`onb-02-typing-preview`, ONB-14/15) | 150 · 117 · 150 · 167 | — | — | Not measured. At the recording's `thr 0.2` our clip has no segment: the white card's arrival over our backdrop changes less than that. At `thr 0.08` the per-character typing (our script types one key at a time), the focus ring and the orb drift merge into one 317–800 ms segment, so there is nothing to compare. |

## Mac checklist

Fedora can't exercise these. Check them on the Mac with the dogfood build
(`cargo run -p quickboard-app`, or `--first-run` for onboarding). Hotkeys are ⌃⌥Space and ⌃⌥⇧Space
in dogfood; the keycaps still show ⌥Space, matching v0.2.5.

- [ ] **Text fit.** Settings' Launch at login hint and the Finish subtitle each fit on one line. If
      the hint wraps, choose between the hint copy and a 42 pt switch in Settings.
- [ ] **Launch at login.** The Settings toggle and onboarding's "Launch with your Mac" register a
      login item (System Settings → General → Login Items), survive a relaunch, and turn off again.
- [ ] **Recovery key.**
  - Create… asks for Touch ID. A cancelled prompt shows the error, and the key isn't created.
  - The code shows once, "I've saved it" closes the dialog, and the status line reads "Saved
    <date>".
  - Replace… asks for confirmation and then Touch ID, and the old code no longer restores.
- [ ] **Recovery screen.** Delete the dogfood keychain item (`quickboard-dogfood` / `dek`) with the
      data in place, then relaunch.
  - The recovery screen shows.
  - A typo gets the instant hint, and a wrong code gets "doesn't unlock this data" and the shake.
  - The right code restores the key to the keychain and reopens onto the board.
  - Quit quits.
- [ ] **Onboarding on the real hotkeys.**
  - ⌃⌥Space opens Summon and the beat turns to "There it is". After Esc, Got it.
  - ⌃⌥⇧Space shows the Tray and turns "There's your tray".
  - "Show me instead" opens the Tray.
- [ ] **Accessibility.** In the Setup beat, Enable opens the Accessibility pane. Granting it flips
      the row within about 2 s (it is polled).
- [ ] **File dialogs.** Export… saves a JSON file through the native save panel, and Import…
      previews its count, asks for confirmation, then imports and skips duplicates.
- [ ] **Clear all data** asks for confirmation, empties the board, and the clipboard watcher
      follows the Clipboard history toggle.
- [ ] **Motion.** Beat transitions, the switches and the stamp feel like v0.2.5 at 120 Hz, and with
      macOS Reduce Motion on, the transforms stop and fades remain.
- [ ] **Check for updates.** It reports "this build has no updater yet" until M7.
