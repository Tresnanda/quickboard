# Motion (`quickboard_theme::motion`)

Every spring, tween, stagger and timer of the v0.2.5 app, framework-neutral, plus a proposed smaller set for the
owner to approve.

## How it is organised

- **`motion::exact`**: 119 presets, every distinct curve the app uses, exactly as the code resolves it. Named after
  the source constant where one exists (`SEL`, `POP`, `SETTLE`, `TRAY_SPRING`, `GRAB`, `RECOIL`, `ONB_POP`), otherwise
  by value: `SPRING_560_36` = `{ stiffness 560, damping 36, mass 1 }`, `D_450_16` = framer's duration-based
  `{ duration 0.45, bounce 0.16 }`, `T_160_EMIL` = 0.16 s on `cubic-bezier(0.23, 1, 0.32, 1)`, `T_200_EASE_OUT` = a
  framer `{ duration: 0.2 }` transition (which resolves to `easeOut`, see tokens.md §1).
- **`motion::sites`**: all 327 catalog ids, 451 parts. Each part has its exact preset, delay or stagger, today's
  reduced-motion behaviour per signal (`ReducedToday { os, app }`), and the canonical preset it would move to.
  `sites::site_by_id("SUM-06")` → card entrance on `T_130_EMIL`.
- **`motion::canonical`**: the proposal below (30 presets and 3 staggers).
- **`motion::timers`**: timeouts that sequence UI (toast 2.2 s, copy revert 1.2 s, paste settle ≥ 0.14 s, …).
- **`motion::spring`**: the maths: `Spring { stiffness, damping, mass }`, `RuneSpring { duration, bounce }`, a port of
  framer's `findSpring`, and the closed-form step response (`position`, `time_to`, `settle_time`, `overshoot`).

## Springs → Rune

Rune (`rune-motion` at `0a177b4b`) takes `Spring::new(duration, bounce)` with mass 1:
ω = 2π / duration, ζ = 1 − bounce (bounce ≥ 0) or 1 / (1 + bounce) (bounce < 0). Its
`Spring::from_stiffness_damping(k, c, m)` maps ω = √(k/m), ζ = c / (2√(km)) onto that, so the conversion is exact.
`SpringSpec::rune()` returns the `(duration, bounce)` pair; `RuneSpring::physics()` goes back.

- Physics springs (`{ stiffness, damping, mass }`): `Spring::new(d, b)` from `spec.rune()`, or call Rune's
  `from_stiffness_damping` with the same numbers. Example: SEL 1100/60/0.5 = `Spring::new(0.1340, −0.2183)`.
- framer duration springs (`{ type: "spring", duration, bounce }`): **not** Rune's `Spring::from_motion`. That maps
  Motion's `visualDuration` (= duration ÷ 1.2), which v0.2.5 never used. framer resolves `duration` through
  `findSpring`; `framer_duration_spring` ports it (checked against motion-dom 12.40 under node to 4 decimals). Example:
  `{ 0.45, 0.16 }` → k 377.55, c 32.64 → `Spring::new(0.3234, 0.16)`. The bounce survives; the duration doesn't.
- `RuneSpring::motion_visual_duration()` gives the `from_motion` argument if you need it.

## Checked against the recordings

`tests/recordings.rs` converts each preset to Rune's `(duration, bounce)` and back, then compares the step response
with the 60 fps recordings. The recordings measure pixel change, not the spring's value, so the settle check is a band
(the model's 5 % to 0.5 % settle times) and overshoot may read lower (opacity clamps at 1).

| preset | recording | t90 model / measured | settle band / measured | overshoot model / measured |
|---|---|---|---|---|
| `SEL` 1100/60/0.5 | `sum-arrow-nav` (5 presses) | 114 / 117–133 ms | 144–246 / 150–183 ms | 0 / 0 |
| `SPRING_440_30` (Tray open) | `tray-open-populated` | 128 / 133 ms | 141–336 / 350 ms | 4.0 % / 0 |
| `SPRING_560_36` (scope pill) | `sum-scope-category-pill` | 120 / 117 ms | 134–304 / 150 ms | 2.5 % / 0 |
| `SPRING_520_36` (lane pill) | `tray-lane-switch` | 129 / 100 ms | 145–317 / 333 ms | 1.8 % / 0 |
| `KNOB` 620/32 (onboarding toggle) | `onb-05-toggle-row-off-on` [on] | 99 / 100 ms | 203–339 / 250 ms | 7.2 % / 1.5 % |

All five pass (t90 within two frames; settle inside the band ± two frames). Modal opens (`sht-confirm-open`,
`sht-newenv-open`) aren't usable for this: their scrim fade dominates the pixel change (t90 67–83 ms against a card
spring t90 of 149–162 ms).

## Inconsistencies today (all kept in `exact`, resolved in `canonical`)

- **Modals use four springs**: `{0.5, .16}` (new item, commit, photo preview), `{0.45, .16}` (environment, folder,
  profile), `{0.4, .14}` with scale .94 / y 10 (confirm, cropper), and a 0.24 s tween with no y (detail).
- **Three toggle switches**: Settings (42 × 24, CSS `left` 200 ms, track colour snaps), confidential (44 × 24,
  `translateX` 200 ms ease-out, track 200 ms), onboarding (44 × 26, layout spring 620/32, tap .9).
- **Reduced motion has holes**: the Summon panel has no MotionConfig (everything plays); the Tray listens to the OS
  only; toasts, confetti and ConfirmDialog sit outside MotionConfig; `useReducedMotion()` gates read the OS once at
  mount; `useSpring` followers ignore the app toggle.
- **`.qb-press` snaps fades**: its `transition: transform 140ms` shorthand overrides Tailwind `transition-colors` /
  `transition-opacity` on the same element, so those hovers, reveals and the done-green are instant. The exact sites
  record them as `INSTANT`.
- **Press feels**: `.qb-press` 140 ms tween; framer 550/30; 600/26; 600/22; 460/30; 350/25; Tray rows 520/38/0.7.
- **Pop springs**: 700/26, 600/18, 600/22, 600/24, 500/20, 400/18, 520/12, 360/15 and four duration springs.

## Proposed canonical set (for approval)

Values are Rune `Spring::new(duration, bounce)` or tweens. Exits are 10–25 % shorter with no bounce (Rune/Kit rule).
**Reduced motion, one rule everywhere** (all windows, OS setting and app toggle alike): travel, scale and blur change at
once; opacity and colour take Rune's `REDUCED_FADE` (0.18 s ease-in-out); loops hold still; celebrations don't run.

| canonical | value | reduced | replaces (sites) |
|---|---|---|---|
| `PRESS` | `Spring::new(0.15, 0)`, scale .96 | no scale | `.qb-press` 140 ms; framer 550/30; 600/26; 600/22 press; 460/30; 350/25; Tray row press (55 parts) |
| `HOVER` | 0.15 s `(0.4, 0, 0.2, 1)` | unchanged | `transition-colors/opacity` 150/200 ms, `.qb-input`, card-hover shadow 0.28 s (46) |
| `CURSOR` | SEL 1100/60/0.5 = `Spring::new(0.134, −0.218)` | jump | Summon selection (2) |
| `PILL` | `Spring::new(0.28, 0.2)` | jump | 560/36, 520/36, 420/34, onboarding dots (7) |
| `POP` | `Spring::new(0.26, 0.5)`, exit `(0.2, 0)` | fade | POP 700/26, 600/18, 600/22, 600/24, 500/20, 400/18, star pop (14) |
| `CELEBRATE` | `Spring::new(0.33, 0.6)` | fade | 520/12, 360/15, 190/15, 230/17, 200/13, `{0.4–0.55, 0.4–0.45}` (14) |
| `PANEL` | `Spring::new(0.29, 0.3)`, exit `(0.23, 0)` | fade | Tray 440/30 + 0.15 s exit, toasts 420/30, banners and nudge 460/30, notice 500/30, flash 520/24 (13) |
| `MODAL` | `Spring::new(0.32, 0.16)` from opacity 0, scale .94, y 10; exit `(0.26, 0)` to .97, y 6 | fade | the four modal springs and the detail tween (14) |
| `SCRIM` | 0.2 s `(0, 0, 0.58, 1)` | unchanged | 0.18 / 0.2 s scrims, ui/dialog overlay (11) |
| `FADE_QUICK` | 0.15 s ease-out `(0.23, 1, 0.32, 1)` | fade | popovers, menus (incl. today's instant ones), chip/tab swaps, hints, drop overlays, icon cross-fades (31) |
| `FADE` | 0.24 s ease-out | fade | route/title/back, bars, blocks, empty state, form and detail staggers, onboarding beats (33) |
| `ZOOM` | 0.4 s ease-out | fade | folder view zoom (1) |
| `ROW` | `Spring::new(0.23, 0)`, exit `(0.18, 0)` | fade | Tray rows 520/38/0.7, commit rows 520/38, board rows 0.28 s, list box 0.45 s (10) |
| `SUMMON_OPEN` | 0.13 s ease-out, scale .985, y −4 | fade (new) | Summon card (1) |
| `TOGGLE` | knob `Spring::new(0.25, 0.2)`, track `HOVER`; 44 × 24, knob 18 | knob jumps | the three switches and ui/Switch (7) |
| `SHEEN` | 0.7 s ease-out | none | `.qb-shine`, onboarding shine (4) |
| `GHOST` | 0.18 s `(0, 0, 0.58, 1)` to opacity .45 | unchanged | drag-out dim (4) |
| `RECOIL` | 0.42 s `(0.34, 1.4, 0.5, 1)` keyframes | none | drag recoil, drop icon pop (5) |
| `ROLL` | 0.3 s `(0.34, 1.56, 0.64, 1)`, 45 ms per char | instant | slot-text counts (3) |
| `FOLLOW` | `Spring::new(0.4, 0.2)` | off | magnetic 300/18, tilts 250/18/0.5 and 200/16 (4) |
| `PARALLAX` | 48/18 (unchanged) | off | onboarding orbs (1) |
| `AMBIENT` | each loop's own period, ease-in-out | hold | float, bob, orbs, drift, breathe, sweep, wobble, ping (12) |
| `SPINNER` | 1 s linear | keeps running | update check (1) |
| `BURST` | each burst's own keyframes | none | confetti, sparks, rings, stamp, bloom (24) |
| `SHAKE` | 0.4 s ease-in-out | still glyph | failed unlock (2) |
| `FLASH` | 0.9 s opacity pulse | no scale | paste flash, copy ring (3) |
| `INSTANT` / `STATIC` / `NATIVE` / `BEHAVIOUR` | — | — | no motion of its own (129) |

Canonical staggers: `LIST` 20 ms per row capped at 12; `BLOCK` 60 ms from 80 ms (replaces 0.06 / 0.07 / 0.09 s);
`CHAR` 28 ms per character.

Approving the set is a lookup: every site part already names its canonical preset (`part.canonical`).

## Amended by the motion pass (2026-12-19)

The owner's feel check found onboarding barely animated and motion in general worse than v0.2.5. Where one preset had
flattened several curves into a shorter or stiffer one, the site keeps its own curve now; the new families only unify
reduced motion. See `docs/parity/motion-pass.md` for the measurements.

| canonical | value | reduced | sites |
|---|---|---|---|
| `STORY` | family: each site's own tween (onboarding 0.45–0.52 s, 0.5 s `EMIL_OUT` by default) | fade | onboarding overlay, beats, rising blocks, kinetic headline; empty state; confidential reveal |
| `HERO` | family: each site's own spring (`Spring::new(0.45, 0.45)` by default) | fade | logo flip, preview flip-up, summoned card, stamp and badge slams |
| `LIFT` | family: each site's own spring (`Spring::new(0.34, 0.33)` by default) | off | folder card hover lift and its shadow (BRD-42, BRD-43), item card lift and shadow (BRD-62) |
| `FOLLOW` | now a family: magnetic 300/18 and each tilt's own spring | off | as before (BRD-07, BRD-40, ONB-16, BRD-62) |

Keyframe pops (the row and detail stars, the setup chip pulse, the mint row) move from `POP`/`CELEBRATE` to `BURST`,
and the folder card press to `RECOIL`. `FADE` stays 0.24 s for everything else.
