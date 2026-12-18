# Quickboard v0.2.5 motion catalog (M0a reference)

The code-derived record of every animation, microinteraction and design token in the Tauri + React app at commit
`0338e0d` (v0.2.5 UI). Issue #7 needs the Rune rebuild (v1.0.0) to match it. Every value cites `file:line` at that
commit. Use the recordings in `recordings/` for measured timing and the stills in `screens/` for layout. Where the
catalog and a recording disagree, the code is the specification, and the recording shows how WebKit actually renders it.

**How to read an entry.** Each entry gives Where, Trigger, Animates (`prop: from → to`), Transition, Stagger,
Exit and Reduced motion. IDs are stable and later milestones cite them: `SUM` Summon panel, `CMD` ⌘K palette,
`TRY` Tray, `CMT` commit sheet, `GLB` app-global providers, `BRD` main board, `UI` shared primitives,
`SHT` sheets and modals, `SET` Settings, `ONB` onboarding.

## 0. Conventions verified in `node_modules`

**framer-motion 12.40 default transitions** (from `motion-dom/dist/es/animation/utils/default-transitions.mjs`).
These apply when an entry says "framer default":

| value animated | default |
|---|---|
| `x`, `y`, `rotate`, other non-scale transforms | spring stiffness 500, damping 25, restSpeed 10 (under-damped, small overshoot) |
| `scale*` | spring stiffness 550, damping 30 (2·√550 ≈ 46.9 when the target is 0), restSpeed 10 |
| opacity, colours, `filter`, sizes | tween 0.3 s, ease `[0.25, 0.1, 0.35, 1]` |
| more than 2 keyframes | keyframes, 0.8 s |
| `type:"spring"` with no parameters | stiffness 100, damping 10, mass 1 |
| spring given only `duration`/`bounce` | bounce 0.3, visualDuration 0.3 |

- **Tailwind easing names are overridden** (`tailwind.config.js`): `ease-out` = `cubic-bezier(0.23,1,0.32,1)`,
  `ease-in-out` = `cubic-bezier(0.77,0,0.175,1)`, `ease-drawer` = `cubic-bezier(0.32,0.72,0,1)`. A bare `transition*`
  class is 150 ms `cubic-bezier(0.4,0,0.2,1)` unless `duration-*` or `ease-*` is also set.
- **slot-text 0.3.1 rolling numbers.** Defaults are stagger 45 ms, duration 300 ms, easing `cubic-bezier(0.34,1.56,0.64,1)`,
  and digits always roll downward. See `BRD` entries for the per-digit timing.
- **Reduced motion differs per window:**
  - **Main window.** `<MotionConfig reducedMotion={settings.reduceMotion ? "always" : "user"}>` (`AppShell.tsx:191`) and
    `[data-reduce-motion="true"]` on `<html>`, plus `@media (prefers-reduced-motion)` in `index.css`. Together these force
    every CSS animation and transition to 0.01 ms. framer's reducedMotion only disables transform and layout animation;
    opacity and colour still tween. Providers mounted above AppShell (toasts, confetti, mint flight) are outside that
    MotionConfig.
  - **Tray.** `<MotionConfig reducedMotion="user">` (`tray.tsx`): follows the OS setting only, never the app toggle.
  - **Summon panel.** No MotionConfig at all. framer animations always run, and only the OS media query affects CSS.

## 1. Design tokens

There is **one theme: light ("Soft Paper").** No dark theme exists. `index.css` says "Light theme for v1 (dark, future…)",
and no `dark:` variants or dark tokens are present. The user-facing appearance options are **density** (comfortable or
compact) and **Reduce motion** (Settings → Appearance). The reference set captures comfortable density, plus compact
density for the board.

### Colour (`src/index.css :root`)
| token | value | use |
|---|---|---|
| `--canvas` | `#e8e8ea` | window backdrop behind the two cards |
| `--board` | `#ffffff` | main board card |
| `--sidebar` | `#f4f4f6` | sidebar card |
| `--elev` | `#ffffff` | pills, popovers, cards on the board |
| `--ink` | `#0b0b0c` | primary ink, ink buttons |
| `--ink-soft` | `#18181b` | |
| `--text` | `#3f3f46` | body text |
| `--muted` | `#71717a` | |
| `--faint` | `#9b9ba1` | |
| `--fainter` | `#a1a1aa` | placeholders |
| `--border` | `#e5e5e9` | default border (`* { border-color }`) |
| `--hair` / `--hair-soft` | `#ececf1` / `#eeeef2` | hairlines |
| selection | `rgba(122,104,192,0.22)` | `::selection` |
| scrollbar thumb | `#d6d5cf`, hover `#c4c3bb` | `.qb-scroll` (10 px, 3 px transparent border) |
| input | bg `#fafafc`, focus border `#cfcec6`, ring `0 0 0 3px rgba(11,11,12,.05)` | `.qb-input` 42 px tall, r 11, 13.5 px text |

The most frequent literal colours in components (count) are `#3f7a57`×21 (success green ink), `#1f2024`×20 (Tray/Summon ink),
`#b4424f`×15 (danger), `#52525b`×11, `#fafafc`×9, `#84848c`×7, `#5fae84`×7, `#54545c`×7, `#f5f5f8`×6, `#6b6577`×6,
`#fbfbfa` (Tray card), `#e9e9ee` (sidebar count badge).

**Tints, the "wardrobe"** (`src/lib/tints.ts`, also mirrored as `.tint-*` CSS classes):

| tint | card | tile | tileInk | pin | badgeBg | badgeInk |
|---|---|---|---|---|---|---|
| sand | #f3eee2 | #e8ddc4 | #8a7340 | #b89b54 | #ece2c8 | #85702f |
| amber | #f7efda | #ece0bd | #8f7320 | #c6a23f | #f1e6c6 | #8a6f1f |
| clay | #f4e8df | #ead7cb | #95684c | #b07e5e | #eddccf | #8a6047 |
| rose | #f6eaee | #efdce0 | #a35e6c | #b86a78 | #f0dce1 | #a25c6a |
| lilac | #efeaf6 | #e4ddf2 | #6b5ca8 | #8674c4 | #e8e0f5 | #6a5aa6 |
| violet | #ece7f6 | #ddd4ef | #5f4fa0 | #7a68c0 | #e7e1f3 | #6a59ad |
| slate | #e8edf3 | #d8dfe8 | #4f5b6b | #5b6678 | #dee4ed | #4f5b6b |
| sky | #e4eef5 | #d3e3ee | #3c6783 | #5b88a6 | #d8e6f0 | #3c6783 |
| mint | #e6f2ea | #d2e7d9 | #437a58 | #5a9b6f | #d8ecde | #3f7a57 |
| sage | #ecf0e6 | #dde6cf | #5f7344 | #7e9456 | #e2ead3 | #5d7142 |
| stone | #edecea | #dededa | #6b6a63 | #8d8c84 | #e6e5e1 | #6b6a63 |
| graphite | #e4e4e2 | #d3d3cf | #4a4a47 | #6b6b66 | #dcdcd8 | #4a4a47 |

The CSS classes drift from `tints.ts` in two places: `.tint-stone --t-tile-ink` is `#6b6b73` (TS `#6b6a63`), and
`.tint-graphite --t-pin` is `#6b6b73` (TS `#6b6b66`). A Category's default tint is FNV-1a(lowercased name) mod 10 over
`violet, amber, slate, mint, clay, sky, rose, sage, lilac, sand`. A Category with no name gets `stone`.

### Radii
Tokens: `--r-modal` 28, `--r-sheet` 24, `--r-inner` 20, `--r-card` 16, `--r-pill` 11, `--r-tile` 10, `--frame` 8 (the inset
frame around nested media, outer = inner + frame), `--radius` 0.75rem (12; `lg` 12, `md` 10, `sm` 8).
Literal radii in use (count): full×82, 9px×29, 11px×23, 10px×22, 8px×19, 14px×17, 7px×15, 12px×14, 18px×6 (shell cards:
sidebar, board and Tray card), 20px×5, 13px×5, 6px×4, 16px×3, 5px×3, 26px×2, 22px×2, 15px×2, 17px×1.

### Shadows
| token | value |
|---|---|
| `--shadow-sm` | `0 1px 2px rgba(0,0,0,.04)` |
| `--shadow-shell` | `0 1px 2px rgba(0,0,0,.04), 0 14px 34px -18px rgba(0,0,0,.16)` (sidebar and board cards) |
| `--shadow-card` | `0 1px 2px rgba(0,0,0,.05), 0 6px 14px -8px rgba(0,0,0,.13)` |
| `--shadow-pill` | `0 1px 2px rgba(0,0,0,.06), 0 8px 18px -8px rgba(0,0,0,.22)` |
| `--shadow-pop` | `0 1px 3px rgba(0,0,0,.06), 0 24px 50px -20px rgba(0,0,0,.3)` |
| `--shadow-modal` | `0 1px 3px rgba(0,0,0,.08), 0 44px 84px -30px rgba(0,0,0,.55)` |
| `--shadow-ink` | `0 6px 16px -8px rgba(0,0,0,.6), inset 0 1px 0 rgba(255,255,255,.13)` |
| card hover (`.qb-card-hover`) | `0 18px 40px -14px rgba(0,0,0,.28), 0 3px 10px -4px rgba(0,0,0,.09)` |
| Tray card | `inset 0 1px 0 rgba(255,255,255,.7), 0 10px 28px -16px rgba(0,0,0,.5), 0 2px 8px -3px rgba(0,0,0,.16)` (`TrayDock.tsx:531`) |

Many more shadows are inline literals and are listed with their entries.

### Spacing
The Tailwind 4 px scale, with many arbitrary px values. Structural constants:
- shell `p-2` (8 px outer frame) with `gap-2` (8 px) between sidebar and board
- sidebar width 226 px
- masonry column gap and row gap 15 px (compact: 11 px)
- compact density: folder cards min-height 128 px; list rows `[data-row]` padding-y 4 px

### Type
- **Typeface:** Plus Jakarta Sans 400/500/600/700/800 (`@fontsource`, bundled), with fallback `-apple-system, BlinkMacSystemFont`.
- **Rendering:** `-webkit-font-smoothing: antialiased`, `text-rendering: optimizeLegibility`. Counts and times use `.tabular`
  (tabular-nums).
- **Sizes in use (count):** 11.5px×35, 12px×33, 12.5px×33, 11px×33, 13px×16, 14px×14, `text-sm`(14)×13, 13.5px×13,
  10.5px×13, 10px×9, 24px×5, 15px×4, 20px×3, 16px×3, 34px×2, 18px×2, 17px×2, 14.5px×2, 9.5px, 44px, 30px, 22px, 21px,
  15.5px. The working UI scale is 10–14.5 px, with display sizes 20–44 px for greetings, onboarding and empty states.
- **Weights (count):** semibold 600 ×92, medium 500 ×41, bold 700 ×26, extrabold 800 ×20, normal ×1.
- **Tracking:** −0.01em ×12, −0.03em ×7 (display), −0.02em ×6, −0.025em ×3, −0.012em ×3, +0.05–0.07em and 2px on small-caps
  labels such as "ENVIRONMENTS".

### Blur and vibrancy
The app uses **no native vibrancy** (no NSVisualEffectView). Every blur is CSS:
- `backdrop-blur-sm` (4 px) ×12, `backdrop-blur-[3px]` ×8, `backdrop-blur-[2px]` ×4, `backdrop-blur-md` (12 px) ×3 and
  `backdrop-blur` (8 px) ×3, on overlays, scrims and the drop overlay
- animated `filter: blur(Npx)` (0–18 px) on entrances; see the entries
- `blur-[64px]` and `blur-2xl` on onboarding orbs
- `.qb-grain` is an SVG fractal-noise overlay, 116 px tile, `mix-blend-mode: overlay`, opacity 0.07, on gradient covers

### Global CSS microinteraction classes (`src/index.css`)
| class | behaviour |
|---|---|
| `.qb-press` | `transition: transform 140ms cubic-bezier(.23,1,.32,1)`; `:active { transform: scale(0.96) }`. Reduced motion: none. |
| `.qb-card-hover` | `transition: box-shadow .28s cubic-bezier(.23,1,.32,1)`; hover shadow as above. **No transform**, on purpose: WebKit composited layers turn the gradient black on resize. |
| `.qb-shine` | `::after` sheen `linear-gradient(110deg, transparent 32%, rgba(255,255,255,.22) 50%, transparent 68%)`, `translateX(-130%) → 130%` over 0.7 s `cubic-bezier(.23,1,.32,1)` on hover. When the pointer leaves it sweeps back over 0.7 s. Hidden under reduced motion. |
| `.qb-mint-row` | 1.15 s `cubic-bezier(.23,1,.32,1)`: 0% `background: var(--mint-tint)`, `translateY(-9px)`, opacity 0 → 16% opacity 1 → 100% transparent bg, `translateY(0)` |
| `.qb-float` | 3.6 s ease-in-out infinite: translateY 0 → −6 px → 0 (empty-state and welcome glyph) |
| `.qb-drift` | 14 s ease-in-out infinite: `scale(1.25) translate(0,0)` → `translate(-3%,-2%)` → back (live gradient previews) |
| `.qb-input` | border-color and box-shadow transition 140 ms ease-out on focus |

### Windows: sizes and positions
| window | size (pt) | chrome | position |
|---|---|---|---|
| **main** | 800 × 600, min 640 × 480, resizable | `titleBarStyle: Overlay`, hidden title, native shadow; traffic lights inset to (18, 18) from the top-left and re-applied on every resize (`summon.rs position_traffic_lights`, `lib.rs:112-120`) | AppKit default; centred-ish on first launch (seen at 320,75 on a 1440 × 900 screen) |
| **summon** | 700 × 540, fixed | borderless, transparent, `shadow:false`; a non-activating NSPanel on all Spaces and over full-screen apps; floating level | horizontally centred on the screen under the cursor; window top `(screen.h − 540)/3` below the screen top. The visible card is inset 40 px (`p-10`): 620 px wide, max 460 px tall, hugs its content. |
| **tray** | 404 × 600, fixed | borderless, transparent, `shadow:false`, non-activating floating panel that becomes key only when typing is needed (`becomesKeyOnlyIfNeeded`); `dragDropEnabled:false` (the HTML5 drop is used) | top-right of the cursor screen's visibleFrame, 22 pt margin (`summon.rs position_tray`). The visible card is inset 20 px (`p-5`): 364 px wide, r 18, bg `#fbfbfa`. |

No window has a native show or hide animation (`animationBehavior` is never set). Everything you see animate happens
inside the webview.


---

## 2. Summon panel (+ ⌘K command palette)

Surfaces: the ⌥Space "summon anywhere" window (`panel.html` → `src/panel.tsx` → `SummonPanel`), its native NSPanel host
(`src-tauri/src/summon.rs`, `toggle_summon` in `src-tauri/src/lib.rs`, `summon_*` commands in `src-tauri/src/commands.rs`),
the shared confidential/copy helpers, UI sounds, and the main-window ⌘K command palette.

Constants used throughout (`src/components/SummonPanel.tsx`):
- `SEL` (line 28) = spring {stiffness 1100, damping 60, mass 0.5} (ζ ≈ 1.28, overdamped, no overshoot)
- `POP` (line 29) = spring {stiffness 700, damping 26, mass 1} (ζ ≈ 0.49, visible overshoot ~17%)
- `GRAB_TRANSITION` (`src/lib/use-drag-out.ts:7`) = tween {duration 0.18s, ease easeInOut (motion-dom keyframes default, no ease given)}
- `RECOIL_TRANSITION` (`src/lib/use-drag-out.ts:8`) = tween {duration 0.42s, ease cubic-bezier(0.34, 1.4, 0.5, 1)}

Reduced motion for the whole panel: `src/panel.tsx` has NO `MotionConfig` and never sets `data-reduce-motion` (that attribute
is only written to the main window's `<html>` by `AppShell.tsx:73`). framer's default `reducedMotion` is `"never"`
(`framer-motion/dist/es/context/MotionConfigContext.mjs:10`), so **every framer animation in the panel runs at full motion
regardless of the OS setting or the app's Reduce Motion setting.** `index.css` is imported (`panel.tsx:6`), so OS
`prefers-reduced-motion: reduce` does force CSS transition/animation durations to 0.01ms (`index.css:229-235`), which in this
surface only affects the CSS bits noted per entry. The app's `settings.reduceMotion` has no effect anywhere in the panel.
"Reduced motion" lines below assume this unless stated otherwise.

### Window (native host)

#### SUM-01 Window geometry, level and chrome
- **Where:** `src-tauri/tauri.conf.json` (window `"summon"`), `src-tauri/src/summon.rs:63-75` (`make_panel`, called once at setup from `lib.rs:99-101`), `panel.html:7-9`
- **Trigger:** app launch (window created hidden, `visible: false`)
- **Animates:** nothing — static configuration:
  - size 700 × 540 pt, `resizable: false`, `decorations: false`, `transparent: true`, `shadow: false`, `skipTaskbar: true`
  - `alwaysOnTop: true` → tao sets `NSFloatingWindowLevel` (tao 0.35.3 `window.rs:1391-1397`); `make_panel` does not change the level
  - class swapped at runtime to `QuickboardPanel` (NSPanel subclass, `canBecomeKeyWindow = true`, `summon.rs:48-59`)
  - style mask `NonactivatingPanel | FullSizeContentView`; collection behaviour `CanJoinAllSpaces | FullScreenAuxiliary` (appears on every Space and over full-screen apps); `setHasShadow(false)` (the card draws its own shadow)
  - `panel.html` makes `html, body, #root` transparent with `overflow: hidden`
  - inside the window the root div is `h-screen w-screen p-10 items-start justify-center` (`SummonPanel.tsx:429`), so the visible card is inset 40px on all sides: card width = 620px, card max height = 460px (`max-h-full`), card height hugs its content and is pinned to the top of the window
- **Transition:** none
- **Exit:** n/a
- **Reduced motion:** n/a
- **Notes:** no `animationBehavior` is set anywhere (tao or app), so AppKit's default for this borderless panel applies — no native show/hide fade or zoom.

#### SUM-02 Show: position on cursor's screen, order front, become key
- **Where:** `src-tauri/src/lib.rs:336-358` (`toggle_summon`), `src-tauri/src/summon.rs:89-111` (`position_on_cursor_screen`), `summon.rs:77-87` (`make_key`)
- **Trigger:** global shortcut ⌥Space (key-down only, `lib.rs:55-62`) or menu-bar item "Summon  (⌥Space)" (`lib.rs:127,144`) while the window is hidden
- **Animates:** window appears instantly (no native fade). Sequence on the main thread:
  1. `capture_frontmost()` records the frontmost app's PID (before the main-thread hop)
  2. `position_on_cursor_screen`: finds the `NSScreen` whose **full frame** (not visibleFrame — menu bar/dock not excluded) contains `NSEvent.mouseLocation`. Window x = `screen.x + (screen.w − 700)/2` (horizontally centred). Window top edge sits `(screen.h − 540)/3` pt below the top of the screen (`top_y = f.y + f.h − (f.h − win_h)/3`, applied with `setFrameTopLeftPoint`). Visible card top is therefore `(screen.h − 540)/3 + 40` pt from the screen top. Example 1512×982 screen: window at x 406, top 147.3; card left edge 446, card top 187.3. If the cursor is in no screen's frame, the window is not moved (keeps last position).
  3. `w.show()` (tao `makeKeyAndOrderFront`)
  4. `make_key`: `orderFrontRegardless()` + `makeKeyWindow()` — panel becomes key WITHOUT activating quickboard; the previously frontmost app stays active
  5. global emit `summon:open` → webview resets state and replays the card entrance (SUM-06), plays `sfx.open` (SUM-39), focuses input (SUM-05)
- **Transition:** none (instant at the window level); visual entrance is purely the in-webview card animation SUM-06
- **Exit:** see SUM-03
- **Reduced motion:** n/a
- **Notes:** `summon:open` is emitted after the window is already visible, and the React reset happens on receipt. The previous session's last rendered frame (old query, old selection, possibly an old flash, card at full opacity) can be on screen for the frame(s) before the card remounts at opacity 0 (see Surprises).

#### SUM-03 Hide paths (all instant)
- **Where:** `lib.rs:340-341` (toggle), `commands.rs:296-305` (`summon_hide`), `commands.rs:240-246` (`summon_paste`), `SummonPanel.tsx:83-90` (blur), `:378-379` (Esc), `:637` (drag end)
- **Trigger / behaviour:**
  - ⌥Space or menu item while visible → `win.hide()` only (no `reactivate_prev`). Hiding resigns key → webview `blur` → the blur handler then calls `summon_hide` anyway (reactivates the previous app).
  - Esc in the input → `invoke("summon_hide")`: `win.hide()` + `reactivate_prev()`
  - Window `blur` (click elsewhere, app switch, Mission Control) → `summon_hide`, **unless** `authBusyRef.current` is true (a Touch ID round-trip is in flight; see SUM-32)
  - Successful paste → `summon_paste` hides first, then pastes (SUM-04)
  - A file-row drag-out ends (dropped or cancelled) → `summon_hide` (SUM-31)
  - Clip image with no `path`, or any `pasteClip` failure → `summon_hide`
  - Deliberate Touch ID cancel (`UserCanceled`) on a text item → `summon_hide`
- **Animates:** nothing. `orderOut:` — card disappears in one frame, no exit animation, no fade.
- **Transition:** none — instant
- **Exit:** the React tree stays mounted while hidden (state frozen until the next `summon:open`)
- **Reduced motion:** n/a

#### SUM-04 Paste-at-cursor settle (140ms floor)
- **Where:** `src-tauri/src/commands.rs:191-238` (`paste_at_cursor`), `commands.rs:240-246` (`summon_paste`)
- **Trigger:** Enter on a text item / text clip / image (after value is on the pasteboard)
- **Sequence (user-visible):**
  1. t=0: panel hidden instantly (`win.hide()` inside `summon_paste`)
  2. on the main thread: `reactivate_prev()` (activate the remembered app, `ActivateAllWindows`)
  3. poll: up to 20 × 20ms (max 400ms) until the frontmost PID equals the remembered PID (usually passes immediately because the panel is non-activating)
  4. sleep the remainder so that at least **140ms** has elapsed since step 2's timer start (`MIN_SETTLE`, `commands.rs:219-222`)
  5. synthesize ⌘V via enigo: Meta down → raw keycode 0x09 click → Meta up
  - Net effect: the pasted content appears in the target app ≥140ms (normally ≈140ms, worst case ≈400ms+) after the panel vanishes.
- **Transition:** n/a (timing only)
- **Exit:** n/a
- **Reduced motion:** n/a
- **Notes:** the 140ms is the key-window handoff floor — do not remove (comment at `commands.rs:204-211`). The sleep runs on the AppKit main thread, blocking it. Without Accessibility permission the ⌘V synthesis fails silently from the user's view; the value is still on the clipboard.

#### SUM-05 Focus handling
- **Where:** `SummonPanel.tsx:60-76`, input `:454-468`, `summon.rs:77-87`
- **Trigger:** first mount; every `summon:open`
- **Animates:** caret appears in the search input. `focus = () => requestAnimationFrame(() => inputRef.current?.focus())` runs on mount and on each `summon:open`; input also has `autoFocus`. Because the panel is a non-activating key panel, typing goes to the panel while the previous app's menu bar / active state is unchanged.
- **Transition:** none
- **Exit:** n/a
- **Reduced motion:** n/a
- **Notes:** input has `outline-none` — no focus ring. `installInputAssistOff()` (SUM-48) also strips autocorrect/autocapitalize/spellcheck, so no correction underlines or suggestion bubbles appear.

### Panel card

#### SUM-06 Card entrance (replayed on every summon)
- **Where:** `src/components/SummonPanel.tsx:443-450` (`SummonPanel`, outer `motion.div key={gen}`)
- **Trigger:** first mount, and every `summon:open` (`setGen(g => g+1)` at `:71` changes the `key`, remounting the whole card subtree)
- **Animates:** `opacity: 0 → 1`, `scale: 0.985 → 1`, `y: -4px → 0`; `transform-origin: top center`
- **Transition:** tween {duration 0.13s, ease cubic-bezier(0.23, 1, 0.32, 1)} for all three props
- **Stagger / sequencing:** none; children render immediately inside it (no list stagger — deliberate, comment `:26-27`)
- **Exit:** none — window hides instantly (SUM-03)
- **Reduced motion:** always plays (no MotionConfig)
- **Notes:** because of the remount, all child state that lives in subcomponents (row thumbnails, `layoutId` cursors, AnimatePresence) starts fresh each open — the selection cursor does not glide on open; it simply appears on row 0. The doc comment (`:35-37`) mentions a "blur-masked spring entrance"; the code has no blur and no spring.

#### SUM-07 Card surface (static)
- **Where:** `SummonPanel.tsx:449`, divider `:471`
- **Trigger:** always
- **Animates:** none. Card: `rounded-[22px]`, `bg-[#f7f7f6]`, `shadow: inset 0 1px 0 rgba(255,255,255,0.7), 0 12px 40px -14px rgba(0,0,0,0.42), 0 2px 8px -3px rgba(0,0,0,0.14)`, `ring-1 ring-black/[0.08]`, `overflow-hidden`. Divider under search: 1px, `mx-[14px]`, gradient `transparent → black/7% → transparent`.
- **Transition:** none — instant
- **Exit:** n/a
- **Reduced motion:** n/a

#### SUM-08 Search row (static states)
- **Where:** `SummonPanel.tsx:452-470`, `Kbd` `:744-746`
- **Trigger:** typing
- **Animates:** none. Search icon 18px stroke 2.1 `--faint` (#9b9ba1); input height 58px, 16px, tracking −0.01em, ink #0b0b0c, placeholder "Summon, or paste to save…" in `--fainter` (#a1a1aa); trailing `esc` Kbd (18px tall, radius 6, white, border black/7%, `shadow 0 1px 0 rgba(0,0,0,0.04)`, 10.5px semibold `--muted`). Typing resets `idx` to 0 and `moved` to false (`:457-461`).
- **Transition:** none — instant
- **Exit:** n/a
- **Reduced motion:** n/a

### Scope chips

#### SUM-09 Chip group swap (root ↔ environment drill-in)
- **Where:** `SummonPanel.tsx:475-512` (`AnimatePresence mode="wait" initial={false}`, `motion.div key={scopeEnv ?? "root"}`)
- **Trigger:** click an environment chip (drill in), click the back button / chips reset (drill out), or `summon:open` reset of `scopeEnv` (but that remounts, so no animation)
- **Animates:** outgoing group `opacity: 1 → 0`, `x: 0 → -8px`; then incoming group `opacity: 0 → 1`, `x: 8px → 0`
- **Transition:** tween {duration 0.16s, ease cubic-bezier(0.23, 1, 0.32, 1)} (both enter and exit)
- **Stagger / sequencing:** `mode="wait"` — exit completes (0.16s) before the new group mounts and enters (0.16s): ≈0.32s total
- **Exit:** as above
- **Reduced motion:** always plays
- **Notes:** `initial={false}` → the root group does not animate on mount/open. The chip row is horizontally scrollable (`qb-scroll overflow-x-auto`). Also auto-resets scope (no animation besides this swap) if the scoped environment/category disappears (`:130-141`).

#### SUM-10 Active chip pill glide (`layoutId="scope-pill"`)
- **Where:** `SummonPanel.tsx:760-764` (`Chip`)
- **Trigger:** clicking a different category chip (or "All") within the drilled-in group
- **Animates:** an absolutely positioned ink (`bg-[var(--ink)]` #0b0b0c) rounded-full pill shared-layout-animates its position/size from the previously active chip to the newly active chip; label text colour switches `--muted` → white instantly
- **Transition:** spring {stiffness 560, damping 36, mass 1} (ζ ≈ 0.76)
- **Stagger / sequencing:** none
- **Exit:** inactive chips render a static `bg-black/[0.05]` pill instead (no animation)
- **Reduced motion:** always plays
- **Notes:** in the root group only "All" is ever active (its `onClick` is a no-op), so the pill never glides there. Across a group swap (SUM-09) the "All" pill unmounts/remounts with `mode="wait"`; whether framer projects it from the old "All" position to the new one (shifted right by the back button) needs confirming in the recording.

#### SUM-11 Chip press
- **Where:** `SummonPanel.tsx:754-758` (`Chip`, `whileTap={{ scale: 0.93 }}`)
- **Trigger:** pointer down / up on any chip (including the no-op root "All")
- **Animates:** `scale: 1 → 0.93` while pressed, back to 1 on release
- **Transition:** framer default → spring {stiffness 550, damping 30, restSpeed 10} (ζ ≈ 0.64)
- **Exit:** n/a
- **Reduced motion:** always plays

#### SUM-12 Chip hover
- **Where:** `SummonPanel.tsx:758`
- **Trigger:** hover an inactive chip
- **Animates:** text colour `--muted` (#71717a) → `--ink` (#0b0b0c); background unchanged (black/5%)
- **Transition:** none — instant (no transition class)
- **Exit:** reverts instantly on leave
- **Reduced motion:** n/a
- **Notes:** active chips: white text, no hover change. Chip metrics: `px-2.5 py-1`, 11.5px semibold, rounded-full, gap 6px.

#### SUM-13 Environment back button press
- **Where:** `SummonPanel.tsx:495-502`
- **Trigger:** press the "‹ EnvName" pill shown while drilled into an environment
- **Animates:** `scale: 1 → 0.93` while pressed
- **Transition:** framer default → spring {stiffness 550, damping 30}
- **Exit:** clicking it triggers SUM-09 (group swap back to root)
- **Reduced motion:** always plays
- **Notes:** static style: ink background, white 11.5px semibold, ChevronLeft 13px, `pl-1.5 pr-2.5 py-1`. No hover state.

### Results list

#### SUM-14 Section label / "Recent copies" divider
- **Where:** `SummonPanel.tsx:425`, `:516`, `:541-543`
- **Trigger:** query / results change
- **Animates:** label text swaps instantly between `Recent` (empty query), `N result(s)` (query), `New` (query with zero results). "Recent copies" sub-label appears/disappears instantly when clip results exist.
- **Transition:** none — instant
- **Exit:** none — removed instantly
- **Reduced motion:** n/a

#### SUM-15 Selection cursor glide (`layoutId="sel-bg"`)
- **Where:** `SummonPanel.tsx:666` (`ResultRow`), `:718` (`ClipResultRow`)
- **Trigger:** `idx` changes (arrow keys, Ctrl-N/P, Home/End, PgUp/PgDn, ⌘↑/⌘↓, real pointer hover)
- **Animates:** a white rounded-[14px] card (`bg-white`, `shadow 0 1px 2px rgba(0,0,0,0.04), 0 10px 26px -12px rgba(0,0,0,0.24)`, `ring-1 ring-black/[0.05]`) shared-layout-glides from the old active row to the new one. Same `layoutId` in both row types, so it glides across the board → "Recent copies" boundary.
- **Transition:** `SEL` spring {stiffness 1100, damping 60, mass 0.5} (overdamped, no overshoot)
- **Stagger / sequencing:** none
- **Exit:** n/a (moves, never exits while list non-empty)
- **Reduced motion:** always plays
- **Notes:** wrap-around (last → first) makes the cursor glide the full list height. On open it does not glide (card remount, SUM-06).

#### SUM-16 Active row icon pop (board items only)
- **Where:** `SummonPanel.tsx:667-675` (`ResultRow`, icon/thumbnail tile)
- **Trigger:** row becomes active / inactive
- **Animates:** `scale: 1 → 1.08` when active, `1.08 → 1` when it loses selection
- **Transition:** `POP` spring {stiffness 700, damping 26} (overshoots)
- **Exit:** n/a
- **Reduced motion:** always plays
- **Notes:** `ClipResultRow` icons do NOT scale (plain `span`, `:719`). Tile is 36×36; icon 19px stroke 1.9 in the item tint's `tileInk`; image thumbnails get radius 10 + inset highlight + hairline ring.

#### SUM-17 Active row hint slide-in
- **Where:** `SummonPanel.tsx:680-697` (`ResultRow`), `:726-739` (`ClipResultRow`)
- **Trigger:** row becomes active / inactive
- **Animates:** enter `opacity: 0 → 1`, `x: 8px → 0`; exit `opacity: 1 → 0`, `x: 0 → 8px` (slides back out to the right). Content: board text item = `↵-icon paste`; board file = `drag out`; clip row = clipboard icon + `Source · relative time` (max-w 170px, truncates)
- **Transition:** spring {stiffness 500, damping 30} (ζ ≈ 0.67), all props incl. opacity
- **Stagger / sequencing:** the old row's hint exits while the new row's enters, simultaneously (separate AnimatePresence per row)
- **Exit:** as above (AnimatePresence, default mode)
- **Reduced motion:** always plays

#### SUM-18 Hover-to-select gating
- **Where:** `SummonPanel.tsx:51-54`, `:430-441` (root `onPointerMove`), `:539`, `:552` (`onHover`)
- **Trigger:** pointer enters a row
- **Animates:** selection (SUM-15/16/17) follows the pointer ONLY if `moved.current` is true. The first pointermove after open only calibrates `lastPos` (ignores the synthetic move from the panel appearing under a stationary cursor); subsequent moves with a changed position set `moved = true`. Any keyboard navigation or typing sets `moved = false` again, so rows scrolling under a still cursor do not steal the selection.
- **Transition:** inherits SUM-15
- **Exit:** n/a
- **Reduced motion:** n/a
- **Notes:** there is no separate hover highlight — hover = selection. No `:hover` styles on rows.

#### SUM-19 Keyboard navigation and scroll-into-view
- **Where:** `SummonPanel.tsx:169-188`, `:375-422`, `:642-644`, `:707-709`
- **Trigger:** keys in the input
- **Behaviour:** ↓/↑ and Ctrl-N/Ctrl-P move by one with **wrap-around**; ⌘↓/End → last; ⌘↑/Home → first; PgDn/PgUp → ±5 clamped. Each plays `sfx.move` (even when the index doesn't change, e.g. Home on row 0). The newly active row calls `scrollIntoView({ block: "nearest" })`.
- **Transition:** scroll is instant (no `behavior: "smooth"`); cursor glide per SUM-15
- **Exit:** n/a
- **Reduced motion:** n/a
- **Notes:** list holds max 8 rows (`MAX`, `:25`): with a query, ≤5 board items + text clips filling up to 8 total; without a query, up to 8 recent board items (clips only fill remaining slots). Clips shown are text-only (`:154`).

#### SUM-20 List content changes (no row animation)
- **Where:** `SummonPanel.tsx:519-558`, `:63-66` (`reload()` on open), `:621-633` (thumbnails)
- **Trigger:** typing, scope change, data reload after open, clipboard history update, save
- **Animates:** nothing — rows appear, disappear and reorder instantly (no `layout`, no enter/exit on rows; deliberate per comment `:26-27`). Image thumbnails (non-confidential images only) pop in instantly when `getCachedImageDataUrl` resolves, replacing the icon.
- **Transition:** none — instant
- **Exit:** none — removed instantly
- **Reduced motion:** n/a
- **Notes:** `reload()` is async after `summon:open`, so the list can change a frame or more after the entrance starts.

#### SUM-21 Row cursors
- **Where:** `SummonPanel.tsx:663`, `:716`
- **Trigger:** hover / drag
- **Animates:** text item rows `cursor: pointer`; file rows `cursor: grab`, `grabbing` while a drag-out is in progress; clip rows `cursor-pointer`. Rows are `select-none`.
- **Transition:** none — instant

#### SUM-22 Empty-state / "Save to board" button entrance
- **Where:** `SummonPanel.tsx:520-535`
- **Trigger:** results become empty (either nothing typed and nothing on board/clipboard, or a query with no matches) → button mounts
- **Animates:** `opacity: 0 → 1`, `y: 6px → 0`
- **Transition:** framer default → `y`: spring {stiffness 500, damping 25}; `opacity`: tween 0.3s ease [0.25, 0.1, 0.35, 1]
- **Exit:** none — removed instantly when results reappear
- **Reduced motion:** always plays
- **Notes:** content: 36×36 ink tile with Plus 16px, text `Save "<query>" to board` + `⌘↵` Kbd when `canSave`, else `Type or paste something to save` (disabled). Section label reads `New` in the save case.

#### SUM-23 Save button states and press
- **Where:** `SummonPanel.tsx:524-528`
- **Trigger:** typing toggles `canSave`; press when `canSave`
- **Animates:**
  - `canSave` true: `bg-white`, `shadow 0 1px 2px rgba(0,0,0,0.04), 0 10px 26px -12px rgba(0,0,0,0.22)`, `ring-1 ring-black/[0.05]`. `canSave` false: no bg/shadow, class `opacity-55`.
  - press (`whileTap`, only when `canSave`): `scale: 1 → 0.985`
- **Transition:** background + box-shadow: CSS `transition-[background,box-shadow]` → 150ms cubic-bezier(0.4, 0, 0.2, 1) (Tailwind DEFAULT timing; config only adds named `out`/`in-out`/`drawer`). Press: framer default spring {stiffness 550, damping 30}. Ring and opacity are not in the transition list → instant.
- **Exit:** n/a
- **Reduced motion:** OS reduce → the 150ms CSS transition becomes 0.01ms; the press scale still plays
- **Notes:** the motion `animate={{ opacity: 1 }}` writes inline `opacity: 1`, which overrides the `opacity-55` class — the disabled state probably renders at full opacity (verify by screenshot; see Surprises).

### Footer and flash

#### SUM-24 Footer hints ↔ flash message swap
- **Where:** `SummonPanel.tsx:561-589` (`AnimatePresence mode="wait" initial={false}`)
- **Trigger:** `showFlash(msg)` (`:111-114`) sets `flash`; 1500ms later it is cleared
- **Animates:**
  - hints group (`↵ paste · ⌘↵ save · ⇥ tray · ↓ drop`): exit `opacity: 1 → 0`; re-enter `opacity: 0 → 1`
  - flash pill: enter `opacity: 0 → 1`, `scale: 0.8 → 1`, `y: 4px → 0`; exit `opacity: 1 → 0`, `y: 0 → -4px` (scale stays 1 on exit)
- **Transition:** hints: framer default → opacity tween 0.3s ease [0.25, 0.1, 0.35, 1] (both directions). Flash: spring {stiffness 520, damping 24} (ζ ≈ 0.53) on all props, enter and exit.
- **Stagger / sequencing:** `mode="wait"`: hints fade out for 0.3s **before** the flash starts entering; on clear, flash exits (spring, ≈0.3–0.4s) then hints fade in 0.3s. The 1500ms timer starts at `setFlash`, so the flash is fully readable for only ~1.2s.
- **Exit:** as above
- **Reduced motion:** always plays
- **Notes:** footer static style: `border-t black/5%`, `bg-black/[0.012]`, 11px `--faint`, `px-[18px] py-2.5`; Dot separators 3px `--fainter`. Flash text is semibold `#3f7a57`. Timers are never cleared: a second flash within 1500ms is cut short by the first timer.

#### SUM-25 Flash check badge pop
- **Where:** `SummonPanel.tsx:572-574`
- **Trigger:** flash pill mounts
- **Animates:** 16×16 green (`#3f7a57`) circle with white Check (10px, stroke 3): `scale: 0 → 1`, `rotate: -30deg → 0`
- **Transition:** spring {stiffness 600, damping 18, delay 0.05s} (ζ ≈ 0.37, bouncy overshoot)
- **Stagger / sequencing:** 50ms after the pill starts entering
- **Exit:** leaves with the pill (no own exit)
- **Reduced motion:** always plays
- **Notes:** the same green check is shown for failure messages too ("Couldn't copy", "Couldn't save", "Couldn't unlock. Try again").

#### SUM-26 Flash messages and when they fire
- **Where:** `SummonPanel.tsx:111-114` (1500ms), call sites below
- **Messages:** `Copied` (⌘C success, `:199`), `Couldn't copy` (`:201`), `Added to tray` (Tab stage `:358,363,371`; non-image file pick `:261`; image paste failure fallback `:250`), `Saved to board` (`:296`, `:318`), `Couldn't save` (`:298`, `:320`), `File saved to board` / `N files saved` (drop, `:344`), `Couldn't unlock. Try again` (`AUTH_FAIL_MESSAGE`, `confidential-errors.ts:19`; text-item pick non-cancel failure, `:278`)
- **Transition:** per SUM-24/25; visible window 1500ms from trigger
- **Reduced motion:** always plays

### Drop overlay (file drop into panel)

#### SUM-27 Drop overlay fade + backdrop blur
- **Where:** `SummonPanel.tsx:592-608`, drag events `:92-109`
- **Trigger:** OS file drag enters the webview (`onDragDropEvent` `over`); hides on `leave` or `drop`. Ignored entirely while our own drag-out is in progress (`isDraggingOut()`, stays true until 120ms after the drag ends, `src/lib/drag.ts:25-27`).
- **Animates:** enter `opacity: 0 → 1`, `backdropFilter: blur(0px) → blur(5px)`; exit `opacity: 1 → 0` (backdrop blur held at 5px while fading)
- **Transition:** framer default → tween 0.3s ease [0.25, 0.1, 0.35, 1] for both props, enter and exit
- **Exit:** `AnimatePresence` (default mode)
- **Reduced motion:** always plays
- **Notes:** overlay covers the card (`inset-0 z-20`), `rounded-[22px]`, `border-2 border-dashed` ink at 35%, `bg-[#fcfcfb]/70`. Drop → `saveFiles` (skips paths containing `quickboard-drag`) → `sfx.save` + flash.

#### SUM-28 Drop overlay icon pop
- **Where:** `SummonPanel.tsx:600-605`
- **Trigger:** overlay mounts
- **Animates:** content group `scale: 0.85 → 1`, `y: 6px → 0` (48×48 ink rounded-2xl tile with Download 22px + "Drop to save to board" 14px bold)
- **Transition:** `POP` spring {stiffness 700, damping 26}
- **Exit:** no own exit; fades with the parent (SUM-27)
- **Reduced motion:** always plays

### Drag-out from a file row

#### SUM-29 Row ghost dim while grabbing
- **Where:** `SummonPanel.tsx:647-665` (`ResultRow` root `motion.div`), `src/lib/use-drag-out.ts:10-28`
- **Trigger:** native `dragstart` on a File row (`draggable={isFile}`), default prevented, then `begin(thumbRect)`
- **Animates:** row `opacity: 1 → 0.45` while `grabbing`; back to 1 when the drag ends; `z-index: 30` while grabbing
- **Transition:** `GRAB_TRANSITION` tween {duration 0.18s, ease easeInOut} (both directions)
- **Exit:** n/a
- **Reduced motion:** always plays
- **Notes:** `animate={{ opacity: 1 }}` is applied to every board row, so all ResultRows carry an inline opacity.

#### SUM-30 Thumbnail recoil on grab
- **Where:** `SummonPanel.tsx:667-671`
- **Trigger:** `grabbing` becomes true
- **Animates:** icon/thumbnail tile `scale: [1, 0.84, 1]` (3 keyframes, evenly timed). When `grabbing` ends it animates to `active ? 1.08 : 1` with `POP`.
- **Transition:** `RECOIL_TRANSITION` tween {duration 0.42s, ease cubic-bezier(0.34, 1.4, 0.5, 1) applied per segment}
- **Exit:** n/a
- **Reduced motion:** always plays

#### SUM-31 Native drag image lift-off and dismiss on drop
- **Where:** `src/lib/drag.ts:18-37`, `:194-213`; `src-tauri/src/commands.rs:710-760` (`multi_drag::start`); `SummonPanel.tsx:637`
- **Trigger:** drag-out started (SUM-29)
- **Animates:** AppKit dragging session; the drag image is a generated PNG (images: up to 152px rounded-14 card with `rgba(0,0,0,0.40)` blur 24 / offsetY 10 shadow and 1px `rgba(0,0,0,0.12)` ring; other files: 224×52 white chip with doc glyph + filename + `EXT · File`), positioned centred on the source thumbnail rect (so it lifts off the row rather than jumping to the cursor). Slide-back on cancel is whatever AppKit does by default (not configured).
- **Transition:** native
- **Stagger / sequencing:** on `drag:end` (or a 15000ms safety timeout) → `grabbing=false` and `summon_hide` (panel vanishes instantly); `isDraggingOut` cleared 120ms later
- **Exit:** panel hidden instantly
- **Reduced motion:** n/a
- **Notes:** full drag-preview rendering is shared with the tray/board; the catalog's drag section may cover it in more depth.

### Actions and confidential sequencing

#### SUM-32 Enter on a text board item (paste, Touch ID aware)
- **Where:** `SummonPanel.tsx:231-284` (`pick`, text branch `:264-283`)
- **Trigger:** Enter (or click) on a board Text item
- **Sequence:** `busy = true`, `authBusyRef = true` (blur-dismiss suppressed) → `sfx.paste()` plays **immediately**, before the value is fetched → `getTextValue` (confidential items raise the system Touch ID sheet; the panel stays visible behind it because blur is ignored) → write clipboard, mark capture-suppressed → `summon_paste` (panel hides instantly, ≥140ms later ⌘V, SUM-04) → `authBusyRef = false`.
  - Touch ID **cancel** (`UserCanceled`, `confidential-errors.ts:28-31`) → `summon_hide` (instant dismiss)
  - any other failure (`AppCanceled`, `SystemCanceled`, auth failed, clipboard error, paste error) → panel stays open, flash `Couldn't unlock. Try again` for 1500ms (SUM-24/25), user can retry
- **Transition:** none of its own
- **Reduced motion:** n/a
- **Notes:** while `busy`, further Enter/clicks are ignored (no visual busy state).

#### SUM-33 Enter on a clip row
- **Where:** `SummonPanel.tsx:208-229` (`pasteClip`)
- **Trigger:** Enter/click on a clipboard-history row
- **Sequence:** `sfx.paste()` immediately → text: suppress capture, write clipboard, `summon_paste` (SUM-04). Image clip: `summon_paste_image_path` (writes TIFF to pasteboard, then `summon_paste`); missing path → `summon_hide`. Any error → `summon_hide`.
- **Notes:** `authBusyRef` is not set here, so the blur caused by the hide also fires `summon_hide` (redundant). `busy` is never reset on success (reset by the next `summon:open`).

#### SUM-34 Enter on an image file item
- **Where:** `SummonPanel.tsx:239-256`
- **Trigger:** Enter/click on a board File whose content type is image
- **Sequence:** `busy`, `authBusyRef = true`, `sfx.paste()` → `summon_paste_image` (Touch ID gate for confidential, TIFF onto pasteboard, then `summon_paste`). On ANY failure (including a deliberate Touch ID cancel): add the item to the tray, `show_tray`, `sfx.move()`, flash `Added to tray`.

#### SUM-35 Enter on a non-image file item
- **Where:** `SummonPanel.tsx:257-262`
- **Trigger:** Enter/click on a board File (non-image)
- **Sequence:** add to tray → `invoke("show_tray")` (tray window animates in; see tray section) → `sfx.move()` → flash `Added to tray`. Panel stays open until it loses focus.

#### SUM-36 ⌘C copy highlighted
- **Where:** `SummonPanel.tsx:190-206`, key `:388-390`
- **Trigger:** ⌘C / Ctrl-C in the input (overrides native copy of the input text)
- **Sequence:** no-op for File items. `authBusyRef = true` → value (Touch ID if confidential) → clipboard → `sfx.move()` + flash `Copied`; failure (including cancel) → flash `Couldn't copy`. Panel stays open.

#### SUM-37 ⌘↵ save typed text / save clip
- **Where:** `SummonPanel.tsx:286-324`, key `:383-387`; Enter with zero results also calls `save()` (`:417-421`)
- **Trigger:** ⌘↵ / Ctrl-↵, or click the empty-state save button
- **Sequence:** if a clip row is highlighted → `saveClip`, else `save()` from the query. `addText` into default environment, category `Uncategorized`, appearance type link/note → `reload()` → (typed save clears query and resets idx) → `sfx.save()` → flash `Saved to board` (or `Couldn't save`).

#### SUM-38 Tab: stage to tray
- **Where:** `SummonPanel.tsx:351-373`, key `:380-382`
- **Trigger:** Tab
- **Sequence:** highlighted board item, else highlighted clip, else typed text (clears query) → `addToTray` → `show_tray` → `sfx.move()` → flash `Added to tray`. With nothing highlighted and an empty query: nothing happens (Tab default prevented).

### Sounds (`src/lib/sfx.ts`)

All sounds: Web Audio sine oscillator, envelope = gain 0.0001 → exponential ramp to peak in 6ms → exponential ramp to 0.0001 at `dur`; oscillator stops at `dur + 20ms` (`sfx.ts:18-33`). Lazily-created shared `AudioContext`. Gated by `settings.soundEffects` (default `true`, `settings.ts:27`). Not affected by any reduced-motion setting.

#### SUM-39 sfx.open
- **Where:** `sfx.ts:43-45`; called `SummonPanel.tsx:74`
- **Trigger:** every `summon:open` (not on initial mount)
- **Sound:** 440 Hz, 60ms, peak gain 0.02

#### SUM-40 sfx.move
- **Where:** `sfx.ts:40-42`; called `SummonPanel.tsx:173,180,187,198,249,260,357,362,370`
- **Trigger:** any keyboard selection move/jump (even when the index doesn't change), ⌘C success, stage to tray, file → tray. NOT on pointer hover selection.
- **Sound:** 520 Hz, 45ms, peak 0.022

#### SUM-41 sfx.paste
- **Where:** `sfx.ts:46-50`; called `SummonPanel.tsx:211,243,266`
- **Trigger:** Enter/click to paste (text item, clip, image) — fired before Touch ID / before the paste happens
- **Sound:** two blips: 680 Hz 70ms peak 0.04 at t=0; 960 Hz 90ms peak 0.03 at t=+40ms

#### SUM-42 sfx.save
- **Where:** `sfx.ts:51-56`; called `SummonPanel.tsx:295,317,343` (also used by TrayDock/CommitSheet)
- **Trigger:** successful save (typed text, clip, dropped files)
- **Sound:** ascending C-major arpeggio: 523 Hz 100ms peak 0.04 at 0; 784 Hz 130ms peak 0.035 at +70ms; 1047 Hz 120ms peak 0.026 at +140ms

### Shared copy / confidential helpers (consumed by main-window components)

#### SUM-43 CopyCheck icon cross-fade
- **Where:** `src/components/CopyCheck.tsx:4-27`; used in `ItemCard.tsx:184`, `ItemRow.tsx:134`, `DetailModal.tsx:299` (size 16)
- **Trigger:** `copied` flips true (after a successful copy via `useCopy`) and back to false 1200ms later (SUM-44)
- **Animates:** incoming icon `scale: 0.25 → 1`, `opacity: 0 → 1`, `filter: blur(4px) → blur(0px)`; outgoing icon `scale: 1 → 0.25`, `opacity: 1 → 0`, `filter: blur(0px) → blur(4px)`. Copy glyph (default size 14, current colour) ↔ Check glyph (`#3f7a57`). Both are absolutely stacked in a size×size grid cell.
- **Transition:** spring {duration 0.3s, bounce 0} (critically damped, all three props), enter and exit
- **Stagger / sequencing:** simultaneous cross-fade (AnimatePresence default mode, `initial={false}` so no animation on mount)
- **Exit:** as above
- **Reduced motion:** main window `MotionConfig` (`"always"` when the app setting is on, else `"user"`): scale jumps instantly; opacity and blur still animate with the 0.3s spring

#### SUM-44 useCopy timing (board copy feedback)
- **Where:** `src/lib/use-copy.ts:8,31-51`
- **Trigger:** copy action on ItemCard / ItemRow / DetailModal
- **Sequence:** value (Touch ID if confidential) → clipboard → `copied = true` + toast `Copied to clipboard` (green tone, Check 14px stroke 2.6) → `copied = false` after **1200ms** (`COPY_REVERT_MS`); a new click restarts the timer. Failure: deliberate cancel = silent; other failures = rose toast `Couldn't unlock. Try again` with the shaking fingerprint (SUM-46).
- **Notes:** toast itself (`Toast.tsx:25-49`): auto-removed after 2200ms, max 3 stacked, spring {stiffness 420, damping 30}, enter `opacity 0, y 22, scale 0.9, blur 4px`, exit `opacity 0, y 10, scale 0.92, blur 2px`, `layout` — catalogued in detail in the toast section.

#### SUM-45 useReveal timing (in-place secret reveal)
- **Where:** `src/lib/use-reveal.ts:16-76`; used by `DetailModal.tsx:55`
- **Trigger:** reveal toggle in the detail modal
- **Sequence:** Touch ID → value shown → auto-hidden after `settings.autoHideSeconds × 1000` ms (default 15s, `settings.ts:25`); toggling again hides immediately; if `lockOnBlur` (default true) the value hides the moment the window blurs. Failure: cancel silent, else rose toast with shaking fingerprint. Visual of the revealed/hidden states lives in DetailModal (other section).

#### SUM-46 Failed-unlock fingerprint shake
- **Where:** `src/lib/confidential-errors.ts:37-57` (`authFailIcon`); used by `use-copy.ts:48`, `use-reveal.ts:68`, `CommandPalette.tsx:60`
- **Trigger:** rose failure toast mounts
- **Animates:** Fingerprint glyph (14px, stroke 2.4) `x: [0, -2.5, 2.5, -2, 2, 0]` px (6 keyframes, evenly timed), plays once on mount
- **Transition:** tween {duration 0.4s, ease easeInOut per segment}
- **Stagger / sequencing:** runs concurrently with the toast's spring entrance
- **Exit:** with the toast
- **Reduced motion:** when `useReducedMotion()` (OS setting only, read once at mount) is true → static glyph, no motion span. When only the app's Reduce Motion setting is on, `MotionConfig reducedMotion="always"` also suppresses it (x is a transform) — net: no shake either way.
- **Notes:** the summon panel does NOT use this; its unlock failure shows the green-check flash (SUM-25).

#### SUM-47 usePreview (masked value preview)
- **Where:** `src/lib/use-preview.ts:10-64`; used by `ItemCard.tsx:39`, `ItemRow.tsx:23`
- **Trigger:** card/row mount for a non-confidential Text item
- **Animates:** none. The preview string (first 6 chars of the whitespace-collapsed value + `••••`; shorter values shown whole) pops in instantly when the async `getTextValue` resolves; confidential and file items never fetch (callers render their frost/meta state).
- **Transition:** none — instant

#### SUM-48 Input assist off
- **Where:** `src/lib/input-assist.ts:6-29`; installed in `panel.tsx:13` (and other entry points)
- **Trigger:** any `input`/`textarea` added to the DOM (MutationObserver)
- **Animates:** none. Sets `autocorrect="off"`, `autocapitalize="off"`, `autocomplete="off"`, `spellcheck=false` → no WebKit autocorrect bubbles, spelling underlines or autofill dropdowns. A rebuild must also disable these on every text field.

### Command palette (main window)

`src/components/CommandPalette.tsx`, mounted in `AppShell.tsx:219`; opened by ⌘K / Ctrl-K (`AppShell.tsx:173-188`) or the sidebar search button (`Sidebar.tsx:101`). Comment `:18`: "NO open animation" by design.

#### CMD-01 Open / close (instant)
- **Where:** `CommandPalette.tsx:79-88`
- **Trigger:** ⌘K / sidebar button (open); Esc, overlay click, Enter copy success, row click (close)
- **Animates:** nothing. Radix `Dialog.Overlay` `fixed inset-0 z-50 bg-black/30 backdrop-blur-[2px]` and `Dialog.Content` appear/disappear in one frame (no `data-[state]` animate classes).
- **Transition:** none — instant
- **Exit:** none — removed instantly
- **Reduced motion:** n/a
- **Notes:** query and index reset on each open (`:30-35`).

#### CMD-02 Palette surface (static)
- **Where:** `CommandPalette.tsx:88`, `:103-115`
- **Animates:** none. `fixed left-1/2 top-[14%] -translate-x-1/2`, width 560px (max `100vw − 3rem`), `rounded-[18px]`, `border var(--hair)` (#ececf1), white, `shadow-modal` = `0 1px 3px rgba(0,0,0,0.08), 0 44px 84px -30px rgba(0,0,0,0.55)` (`index.css:38`). Input row: Search 17px `--fainter`, input 52px tall 14.5px, placeholder `Search your board…   ↵ to copy`, bottom hairline. List: `qb-scroll max-h-[340px] p-1.5`.
- **Transition:** none — instant

#### CMD-03 Focus on open
- **Where:** `CommandPalette.tsx:84-87`
- **Trigger:** open
- **Behaviour:** Radix auto-focus prevented; input focused directly. No focus ring (`outline-none`).

#### CMD-04 Row highlight (hover + arrows)
- **Where:** `CommandPalette.tsx:89-96`, `:126-131`
- **Trigger:** `onMouseEnter` on a row (no movement gating, unlike summon), ↓/↑ keys
- **Animates:** active row `bg-[#f3f3f6]`, radius 11px; inactive rows transparent
- **Transition:** none — instant (no shared cursor, no transition class)
- **Notes:** arrows clamp at the ends (no wrap-around, unlike summon SUM-19). No scrollIntoView (max 8 rows fits in 340px). No sounds.

#### CMD-05 "↵ copy" hint
- **Where:** `CommandPalette.tsx:140`
- **Trigger:** row becomes active
- **Animates:** `↵ copy` text (11px `--faint`) appears/disappears on the active row instantly
- **Transition:** none — instant

#### CMD-06 Enter: copy flow and failure toast
- **Where:** `CommandPalette.tsx:49-69`
- **Trigger:** Enter on the highlighted row
- **Sequence:** Text item → `getTextValue` (Touch ID if confidential) → clipboard → palette closes instantly. **No success feedback** (no toast, no flash). Deliberate cancel → palette closes. Other failure → palette stays open + rose toast `Couldn't unlock. Try again` with the shaking fingerprint (SUM-46; toast 2200ms). File item → closes and opens the detail modal. Row click (any kind) → closes and opens the detail modal.

#### CMD-07 Empty state
- **Where:** `CommandPalette.tsx:117-118`
- **Trigger:** query with no matches (or empty board)
- **Animates:** none — `No matches` centred, 13px `--faint`, `py-7`, appears instantly

### Surprises: 2. Summon panel

- **No reduced-motion support in the summon panel at all.** No `MotionConfig`, no `useReducedMotion`, no `data-reduce-motion`; framer default is `"never"`, so the card entrance, springs, layoutId glides, drop-overlay blur, recoil and flash pops all play even with macOS Reduce Motion and the app's Reduce Motion setting on. Only the one CSS transition (save button bg/shadow) respects the OS setting. The brief's statement matches; the rebuild must decide whether to preserve or fix this.
- **Stale-frame risk on open:** the window is shown (`w.show()` + `make_key`) before `summon:open` is emitted; state reset and the `key={gen}` remount happen on receipt, so the last frame of the previous session (at full opacity, old query/flash) can flash before the entrance starts. Needs a high-fps recording to confirm.
- **Doc comment drift:** `SummonPanel.tsx:35-37` claims a "blur-masked spring entrance"; the actual entrance is a 0.13s tween with no blur.
- **Disabled save button opacity:** `animate={{ opacity: 1 }}` on the empty-state `motion.button` writes inline `opacity: 1`, overriding the `opacity-55` class meant for the disabled state.
- **Failure flashes use a success badge:** `Couldn't copy`, `Couldn't save`, `Couldn't unlock. Try again` all render in green `#3f7a57` with a check mark. The main window/palette show the same unlock failure as a rose toast with a shaking fingerprint — inconsistent treatment of the same event.
- **Flash timers aren't cleared:** `showFlash` never cancels the previous 1500ms timeout, so a second flash within 1.5s is dismissed early by the first timer. Also with `mode="wait"`, the hints take 0.3s to fade out first, leaving ~1.2s of readable flash.
- **sfx.paste fires before the outcome:** it plays on Enter before Touch ID and before the paste, so a cancelled/failed unlock still played the "success" paste sound. `sfx.move` plays on Home/End/⌘↑ even when the index doesn't change, but never on mouse-hover selection.
- **Image paste failure = tray fallback even on deliberate cancel** (`pick` image branch catches everything → "Added to tray" + shows the tray), unlike text items where cancel dismisses the panel.
- **Inconsistent list nav:** summon wraps around and gates hover behind real pointer movement; the ⌘K palette clamps at the ends and selects on any `mouseenter`. Summon has a gliding selection card + sounds; palette is fully static and silent.
- **Palette success has no feedback:** Enter copies and closes silently (no toast), whereas board copy (`useCopy`) shows a toast and the CopyCheck swap.
- **Close paths differ natively:** ⌥Space toggle-close calls only `win.hide()` (no `reactivate_prev`); it relies on the subsequent webview blur to call `summon_hide`. `pasteClip` doesn't set `authBusyRef`, so its hide also triggers a redundant `summon_hide` via blur, and `busy` is left true after a successful clip paste.
- **The 140ms settle runs on the AppKit main thread** via `thread::sleep` (poll up to 400ms + floor), blocking all windows' main-thread work during that window. Must be preserved functionally (paste is lost without it).
- **Positioning uses the full screen frame, not visibleFrame**, so the "upper third" includes the menu bar height; the visible card sits a further 40px down because of the window's transparent padding. If the cursor is outside every screen frame, the panel keeps its previous position.
- **Scope pill across group swap:** `layoutId="scope-pill"` exists in both chip groups, separated by an `AnimatePresence mode="wait"`; whether the pill projects from the old "All" to the new "All" is framer-internal behaviour — confirm in recording before replicating.
- **Default-transition dependence:** the hints fade, drop-overlay fade/blur, empty-state entrance and all `whileTap` presses rely on framer's implicit defaults (0.3s tween ease [0.25,0.1,0.35,1]; spring 500/25 for y; spring 550/30 for scale); `GRAB_TRANSITION` relies on motion-dom's implicit `easeInOut`. A rebuild must hardcode these resolved values.
- **`useReducedMotion()` is read once** (framer's hook stores the OS value in `useState` and never updates), so `authFailIcon`'s static/shake decision won't track live OS changes; in the main window `MotionConfig` covers this anyway.


---

## 3. Tray (+ commit sheet, Tray nudge)

Scope: `src/tray.tsx`, `tray.html`, `src/components/TrayDock.tsx`, `src/components/TrayNudge.tsx` (renders in the MAIN window), `src/components/CommitSheet.tsx` (MAIN window, `CMT-` subsection), `src/lib/use-drag-out.ts`, `src/lib/drag.ts`, `src/lib/tray.ts`, `src/lib/clipboard.ts` (timing only), plus the Rust window plumbing (`src-tauri/tauri.conf.json`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/summon.rs`).

Shared constants used throughout this section (resolved):
- `SPRING` = spring {stiffness 520, damping 38, mass 0.7} (`TrayDock.tsx:23`). Damping ratio ζ ≈ 0.996 (effectively critically damped, no overshoot).
- `EASE` = `[0.23, 1, 0.32, 1]` (`TrayDock.tsx:24`) — the same curve as `--ease-out`.
- A transition given only `{ duration }` (no `type`/`ease`) resolves to a framer tween with ease `easeInOut` = cubic-bezier(0.42, 0, 0.58, 1) (motion-dom `generators/keyframes.mjs:9`, motion-utils `easing/ease.mjs:5`). Written below as "tween d, easeInOut (duration-only)".
- A `whileTap`/`whileHover` with no `transition` on the element uses framer's default for that property. A `whileTap` on an element that has a `transition` prop uses that prop.
- Tailwind `transition-colors` / `transition-opacity` / `transition-transform` = 150ms cubic-bezier(0.4, 0, 0.2, 1) (no `duration-*` used anywhere in this section). `transition-colors` covers color, background-color, border-color, text-decoration-color, fill, stroke. It does NOT cover opacity.
- Colour tokens: `--ink` #0b0b0c, `--muted` #71717a, `--faint` #9b9ba1, `--fainter` #a1a1aa (`src/index.css:20-25`).

Reduced motion in the tray window (applies to every `TRY-` entry unless stated):
- `tray.tsx:18` wraps the tray in `<MotionConfig reducedMotion="user">`. Only the OS "Reduce motion" setting counts here. The in-app Settings → "Reduce motion" toggle has no effect in the tray: `AppShell.tsx:73` sets `data-reduce-motion` only on the main window's document, and the tray never uses `"always"`.
- With OS Reduce Motion on: framer transform values (x, y, scale, rotate) and `layout`/`layoutId` animations jump straight to their end value. Opacity and `filter` keep animating with their normal transitions. CSS transitions and animations drop to 0.01ms (`index.css:229-236`, `@media (prefers-reduced-motion: reduce)`, which the tray loads through `import "./index.css"` at `tray.tsx:6`).
- Below, "RM: standard" means exactly that behaviour.

---

### Window (native, Rust)

#### TRY-01 Tray window shell
- **Where:** `src-tauri/tauri.conf.json:41-55` (window label `tray`). `src-tauri/src/summon.rs:117-132` (`make_float_panel`), called at `src-tauri/src/lib.rs:103-105`. `tray.html:7-9`.
- **Trigger:** app launch. The window is created hidden (`"visible": false`).
- **Animates:** nothing. Static window properties:
  - Size 404 × 600 pt. `resizable: false`. `decorations: false`. `transparent: true`. `shadow: false`, plus `panel.setHasShadow(false)` (no native shadow, the card draws its own). `skipTaskbar: true`. `dragDropEnabled: false`, so drops arrive as HTML5 DataTransfer (see TRY-09).
  - `alwaysOnTop: true`, which Tauri/tao maps to NSFloatingWindowLevel.
  - The class is swizzled to `QuickboardPanel` (an NSPanel subclass whose `canBecomeKeyWindow` returns YES, `summon.rs:48-59`). Style mask `NonactivatingPanel | FullSizeContentView`. Collection behaviour `CanJoinAllSpaces | FullScreenAuxiliary`, so it shows on every Space and over full-screen apps. `setBecomesKeyOnlyIfNeeded(true)`.
  - `html, body, #root` are given a transparent background and `overflow: hidden` (`tray.html:8`).
  - The visible card is inset by `p-5` (20px) inside the window (`TrayDock.tsx:525`), so the card measures 364 × 560 CSS px.
- **Transition:** none.
- **Exit:** n/a.
- **Reduced motion:** n/a.

#### TRY-02 Show + position (`show_tray`)
- **Where:** `src-tauri/src/commands.rs:786-807`; `position_tray` at `src-tauri/src/summon.rs:144-165`; `order_front` at `summon.rs:135-141`.
- **Trigger:** ⌥⇧Space while hidden (TRY-03), menu-bar "Show tray (⌥⇧Space)" (`lib.rs:145-146`), the nudge's "Review" button (TRY-73), onboarding "Show me" (`Onboarding.tsx:530`).
- **Animates:** window placement is instant. On every call, whether or not the tray is already visible:
  1. `capture_frontmost()` stores the PID of the frontmost app, which the paste flow re-activates later.
  2. On the main thread: `position_tray` finds the screen under the mouse and sets the frame's top-left to `(vf.x + vf.w − winW − 22, vf.y + vf.h − 22)`. `vf` is that screen's `visibleFrame`, which excludes the menu bar and Dock. The result is a 22pt margin from the top-right corner.
  3. `w.show()`, then `orderFrontRegardless()`. The app is not activated and the panel does not become key.
  4. `tray:open` is emitted app-wide only if the window was hidden beforehand (`commands.rs:801-803`).
- **Transition:** none at window level. No custom `animationBehavior` is set and the window appears at once. Because the card is still in its closed state (opacity 0, TRY-08), it is invisible until `tray:open` plays TRY-07.
- **Stagger / sequencing:** position → show → orderFront → emit, all in one main-thread closure.
- **Exit:** n/a.
- **Reduced motion:** n/a (native).
- **Notes:** if the tray is already visible, `show_tray` still re-positions it to the top-right of the cursor's screen. That is an instant jump, and no entrance animation replays. `tray:open` is app-global, so the main window's onboarding `TrayBeat` also reacts (`Onboarding.tsx:487`).

#### TRY-03 Toggle hotkey ⌥⇧Space
- **Where:** `src-tauri/src/lib.rs:58-59`, `lib.rs:93-94` (registration), `lib.rs:323-334` (`toggle_tray`).
- **Trigger:** global shortcut Alt+Shift+Space, on the Pressed state only.
- **Animates:** if the window is visible, the backend emits `tray:close` to the webview, which runs `requestClose()` (TRY-08: animate out, then `hide_tray` after 180ms). If it is hidden, `show_tray` runs (TRY-02 → TRY-07).
- **Transition:** see TRY-07 / TRY-08.
- **Exit:** see TRY-08.
- **Reduced motion:** see TRY-07 / TRY-08.
- **Notes:** the menu-bar item "Show tray" only ever shows; it never toggles closed.

#### TRY-04 Hide paths (instant vs animated)
- **Where:** `commands.rs:834-841` (`hide_tray`), `commands.rs:818-832` (`open_commit`), `commands.rs:890-907` (`tray_paste_image`), `commands.rs:845-859` (`tray_paste`).
- **Trigger / behaviour:**
  - X button, ⌥⇧Space, `tray:close`: the card animates out first (TRY-08), then `hide_tray` runs (`orderOut`, instant).
  - "Save to board" / Clip "Save" → `open_commit`: the main window is unminimized, shown and focused, `board:commit-tray` is emitted, and the tray is hidden instantly. The card exit animation does not play, and React `open` stays `true`.
  - Clipboard-lane image paste → `tray_paste_image`: the image goes on the pasteboard, the tray is hidden instantly (no exit animation, `open` stays true), then paste-at-cursor runs.
  - Text paste → `tray_paste`: the tray is not hidden. It stays open while the text pastes into the previous app.
- **Transition:** none (native `orderOut`).
- **Reduced motion:** n/a.
- **Notes:** after either instant hide, `open` is still `true`. The next `show_tray` emits `tray:open`, which calls `setOpen(true)`, a no-op, so the card appears at full opacity with no entrance spring. See Surprises.

#### TRY-05 Focus / click-outside / keyboard
- **Where:** `summon.rs:113-132`; `TrayDock.tsx` (no blur or keydown handler for the panel).
- **Trigger:** clicking in the tray, or clicking elsewhere.
- **Animates:** nothing.
  - Ordinary clicks do not make the panel key, because of `becomesKeyOnlyIfNeeded`. The previously active app keeps keyboard focus, so a synthesized ⌘V lands there.
  - The panel becomes key only when a control needs typing: the lane-name input (TRY-43) or the clipboard search field (TRY-23).
  - Clicking outside does not dismiss the tray. There is no window-blur listener. The tray stays until closed explicitly (TRY-04).
  - Escape does not close the tray. Escape is handled only by the lane input (cancel) and the per-row Move menu (close).
- **Transition:** n/a.
- **Reduced motion:** n/a.

#### TRY-06 Header drag region
- **Where:** `TrayDock.tsx:577` (`data-tauri-drag-region` on the view-switcher row).
- **Trigger:** mouse-down and drag on empty space in the header row.
- **Animates:** the native window follows the cursor (OS window drag, no easing).
- **Transition:** native.
- **Exit:** n/a.
- **Reduced motion:** n/a.
- **Notes:** the user's chosen position is not kept. Every `show_tray` snaps the window back to the top-right (TRY-02).

---

### Panel open / close

#### TRY-07 Panel entrance
- **Where:** `TrayDock.tsx:526-532` (`TrayDock`, the root `motion.div` card); listener at `TrayDock.tsx:152-159`.
- **Trigger:** `tray:open` event → `setOpen(true)`.
- **Animates:** `opacity: 0 → 1`, `scale: 0.9 → 1`, `y: -10px → 0`. `transformOrigin: "top right"`. `initial={false}`: on first mount the card renders at the closed values (0 / 0.9 / −10) with no animation.
- **Transition:** spring {stiffness 440, damping 30, mass 1}, ζ ≈ 0.72. The same spring drives all three properties, opacity included. Overshoot is about 4% of travel: scale peaks near 1.004 and y near +0.4px.
- **Stagger / sequencing:** none. Children are not staggered.
- **Exit:** see TRY-08.
- **Reduced motion:** RM: standard. Scale and y jump to 1 / 0. Opacity still runs the 440/30 spring.
- **Notes:** card styling: `rounded-[18px]`, bg `#fbfbfa`, `shadow-[inset_0_1px_0_rgba(255,255,255,0.7),0_10px_28px_-16px_rgba(0,0,0,0.5),0_2px_8px_-3px_rgba(0,0,0,0.16)]`, `ring-1 ring-black/[0.09]`.

#### TRY-08 Panel exit + delayed window hide
- **Where:** `TrayDock.tsx:147-150` (`requestClose`), `TrayDock.tsx:528-529`.
- **Trigger:** close-button click (TRY-19), `tray:close` (⌥⇧Space while visible).
- **Animates:** `opacity: 1 → 0`, `scale: 1 → 0.9`, `y: 0 → -10px`, toward the top-right origin.
- **Transition:** tween {duration 0.15s, ease cubic-bezier(0.4, 0, 1, 1)} (ease-in), on all properties.
- **Stagger / sequencing:** `setTimeout(() => invoke("hide_tray"), 180)`. The window hides 180ms after the request, leaving 30ms of slack after the 150ms tween.
- **Exit:** the window is ordered out after 180ms.
- **Reduced motion:** RM: standard. Scale and y snap; opacity fades over 0.15s. The hide still happens at 180ms.
- **Notes:** the comment at `TrayDock.tsx:145-146` gives the intent: the next open starts from the hidden state instead of flashing the old frame. Race: if `show_tray` (for example from the menu) is called inside that 180ms window, `was_visible` is true, so no `tray:open` fires and the pending `hide_tray` still hides the tray.

---

### Drop-in (staging by drag-and-drop)

#### TRY-09 Drop overlay fade
- **Where:** `TrayDock.tsx:534-555` (overlay `motion.div` at `:536-541`). Window capture listeners at `TrayDock.tsx:224-246`.
- **Trigger:** `dragover` anywhere in the window (capture phase, `preventDefault`) sets `dropping=true`, unless `isDraggingOut()` (TRY-67). `dragleave` with `relatedTarget === null` (left the window) or `drop` sets it to false.
- **Animates:** `opacity: 0 → 1` on enter and `1 → 0` on exit. Static look: `absolute inset-1.5` (6px), `z-50`, `rounded-[14px]`, `border-2 border-dashed border-[var(--ink)]/45`, `bg-[#fbfbfa]/85`, `backdrop-blur-[2px]`. Text: "Drop to Shelf" (12.5px bold) and "Text, files, images, or screenshots" (11px, faint).
- **Transition:** tween {duration 0.16s, ease [0.23, 1, 0.32, 1]}, used for enter and exit.
- **Exit:** `AnimatePresence` exit `opacity: 0` with the same tween.
- **Reduced motion:** unchanged (opacity only).
- **Notes:** the cursor shows the OS default drag cursor. `preventDefault` without setting `dropEffect` leaves the system copy/move badge to WebKit.

#### TRY-10 Drop overlay icon pop
- **Where:** `TrayDock.tsx:543-550` (48px ink circle with a white `Download` icon, `shadow-[0_8px_20px_-6px_rgba(0,0,0,0.4)]`).
- **Trigger:** mounts with the overlay (TRY-09).
- **Animates:** `scale: 0.85 → [0.85, 1.08, 1]` (keyframes at times 0 / 0.5 / 1) and `y: 5px → 0`.
- **Transition:** {duration 0.42s, ease [0.34, 1.4, 0.5, 1]}. The bezier applies per keyframe segment for scale (0.85→1.08 over 0–0.21s, then 1.08→1 over 0.21–0.42s; each segment overshoots). For y, the overshooting ease carries it briefly past 0 (above rest) before settling.
- **Exit:** no exit of its own. It fades with the parent overlay (TRY-09).
- **Reduced motion:** RM: standard. Scale and y jump to 1 / 0, so the icon is static and the overlay only fades.

#### TRY-11 Drop landing sequence
- **Where:** `TrayDock.tsx:166-216` (`handleDrop`).
- **Trigger:** `drop`.
- **Animates (sequence):** the overlay fades out (TRY-09). Then, asynchronously, after the files are staged through IPC (`stageBlobFile`), each staged file or text runs `addToTray`. On at least one success: `sfx.save()` (TRY-69), `setMode("tray")`, `setTab("shelf")`. If another view was showing, the list blur-crossfades (TRY-24 / TRY-25). The new row enters (TRY-26) and siblings reflow (TRY-28). Drops go into the active lane, or Unsorted when "All" or "Unsorted" is active.
- **Transition:** see the referenced entries.
- **Stagger / sequencing:** files are staged one after another (awaited in a loop). Rows appear as the tray store updates; there is no explicit stagger. The sound plays once, after the whole batch.
- **Exit:** n/a.
- **Reduced motion:** see the referenced entries.
- **Notes:** order of attempts: real files, then an `<img src>` or image URL (fetched into a blob), then plain text. A failed drop gives no feedback: no sound, no notice.

---

### Notice toast (in-panel)

#### TRY-12 Notice enter / exit
- **Where:** `TrayDock.tsx:557-574`.
- **Trigger:** `flashNotice(...)`. Messages: "Removed"+Undo, "Moved to {lane}"/"Moved to Unsorted"+Undo, "{n} item(s) cleared"+Undo, "{n} clip(s) cleared"+Undo, "Restored", "Staged in Shelf", "{n} confidential item(s) skipped — paste it instead", "Couldn't stage image — its data expired".
- **Animates:** enter `opacity: 0 → 1`, `y: 10px → 0`, `scale: 0.96 → 1`. Exit `opacity → 0`, `y → 8px`, `scale → 0.97`. Static look: `absolute inset-x-3 bottom-3 z-[55]`, `rounded-[11px]`, bg ink, white 11.5px medium text, `shadow-[0_8px_24px_-8px_rgba(0,0,0,0.5)]`.
- **Transition:** spring {stiffness 500, damping 30, mass 1}, ζ ≈ 0.67, for enter and exit.
- **Exit:** `AnimatePresence` (default sync mode).
- **Reduced motion:** RM: standard. y and scale snap; opacity springs.

#### TRY-13 Notice auto-dismiss / replacement
- **Where:** `TrayDock.tsx:133-137`.
- **Trigger:** each `flashNotice`.
- **Animates:** after 3200ms the notice clears only if it is still the same notice object, which runs the TRY-12 exit.
- **Transition:** —
- **Stagger / sequencing:** `setTimeout(3200)`.
- **Exit:** TRY-12.
- **Reduced motion:** n/a.
- **Notes:** the `motion.div` has no `key`. A new notice that replaces a visible one swaps its text instantly in the same element, with no exit or re-enter, and starts its own 3200ms timer. "Undo" then "Restored" is such a swap.

#### TRY-14 Notice action button
- **Where:** `TrayDock.tsx:567-571`.
- **Trigger:** hover.
- **Animates:** `background-color: rgba(255,255,255,.12) → rgba(255,255,255,.18)`.
- **Transition:** CSS `transition-colors` 150ms cubic-bezier(0.4, 0, 0.2, 1).
- **Exit:** with the notice.
- **Reduced motion:** CSS 0.01ms under OS reduce.

---

### Header / view switcher

#### TRY-15 View-switch pill slide (Shelf | Clipboard | Board)
- **Where:** `TrayDock.tsx:578-582`, `TabButton` at `TrayDock.tsx:1005-1016` (pill at `:1008`, `layoutId="tray-mode"`).
- **Trigger:** clicking a tab → `switchView`.
- **Animates:** the white pill (`absolute inset-0 rounded-[8px] bg-white shadow-[0_1px_2px_rgba(0,0,0,0.09),0_1px_1px_rgba(0,0,0,0.04)]`) slides and resizes from the old tab to the new one (shared-layout animation).
- **Transition:** spring {stiffness 520, damping 36, mass 1}, ζ ≈ 0.79.
- **Exit:** the old pill unmounts, handled by layoutId.
- **Reduced motion:** RM: the layout animation is disabled and the pill jumps.
- **Notes:** the track is `rounded-[10px] bg-black/[0.05] p-[3px]`.

#### TRY-16 Tab label colour + count badge
- **Where:** `TrayDock.tsx:1009-1012`.
- **Trigger:** active tab changes; counts change.
- **Animates:** label `color: var(--muted) → var(--ink)`. Badge bg `black/5% → black/7%`, badge text `--faint → --muted`. The badge (15px circle, 9.5px bold, tabular) is mounted only when count > 0 and appears instantly. Count values change instantly (no rolling number). The Board tab always passes `count={0}`, so it never has a badge.
- **Transition:** label: CSS `transition-colors` 150ms. Badge: none, instant.
- **Exit:** badge removed instantly.
- **Reduced motion:** CSS 0.01ms under OS reduce.

#### TRY-17 Select-all button pop in/out
- **Where:** `TrayDock.tsx:584-605`.
- **Trigger:** shown when `visible.length > 0` and the view is Board or Shelf.
- **Animates:** `scale: 0.6 → 1`, `opacity: 0 → 1`. Exit reverses to 0.6 / 0.
- **Transition:** spring {stiffness 600, damping 22, mass 1}, ζ ≈ 0.45 (bouncy, roughly 20% overshoot).
- **Exit:** `AnimatePresence mode="popLayout"`, same spring.
- **Reduced motion:** RM: scale snaps; opacity springs.

#### TRY-18 Select-all press + active colour
- **Where:** `TrayDock.tsx:592-602`.
- **Trigger:** press; toggling all-selected.
- **Animates:** press `scale: 1 → 0.9 → 1`. When all are selected: bg `transparent → var(--ink)`, icon `--muted → white`. Otherwise hover bg `black/6%` and text `--ink`.
- **Transition:** press uses the element's spring 600/22. Colours: CSS `transition-colors` 150ms.
- **Exit:** —
- **Reduced motion:** RM: press scale disabled; CSS colours 0.01ms.
- **Notes:** the icon is `CheckCheck` 14px. Tooltip and aria-label read "Select all" / "Deselect all".

#### TRY-19 Close button
- **Where:** `TrayDock.tsx:606-608`.
- **Trigger:** hover / press / click → `requestClose` (TRY-08).
- **Animates:** hover bg `transparent → black/6%`, text `--faint → --ink`. Press `scale → 0.88`.
- **Transition:** hover: CSS `transition-colors` 150ms. Press: framer default, spring {stiffness 550, damping 30}.
- **Exit:** —
- **Reduced motion:** RM: press scale disabled.

---

### Sub-bars (mount-only fades)

#### TRY-20 Board controls bar mount
- **Where:** `TrayDock.tsx:614-631` (`motion.div` at `:615`).
- **Trigger:** entering Board mode.
- **Animates:** `opacity: 0 → 1`, `y: -6px → 0`.
- **Transition:** tween {duration 0.22s, ease [0.23, 1, 0.32, 1]}.
- **Exit:** none. There is no AnimatePresence, so the bar is removed instantly when leaving Board mode.
- **Reduced motion:** RM: y snaps; opacity fades over 0.22s.

#### TRY-21 Lane bar mount
- **Where:** `TrayDock.tsx:634-649` (`:635`).
- **Trigger:** the Shelf tab shows while the tray has entries or lanes exist.
- **Animates:** `opacity: 0 → 1`, `y: -6px → 0`.
- **Transition:** tween {duration 0.22s, ease [0.23, 1, 0.32, 1]}.
- **Exit:** none, removed instantly. When the last item is removed and no lanes exist, the bar vanishes with no animation.
- **Reduced motion:** RM: y snaps; opacity fades.

#### TRY-22 Clipboard search/filter bar mount
- **Where:** `TrayDock.tsx:651-679` (`:652`).
- **Trigger:** the Clipboard tab shows while `clips.length > 0`.
- **Animates:** `opacity: 0 → 1`, `y: -6px → 0`.
- **Transition:** tween {duration 0.18s, ease [0.23, 1, 0.32, 1]}. This is shorter than the other bars (0.22s).
- **Exit:** none, removed instantly.
- **Reduced motion:** RM: y snaps; opacity fades.
- **Notes:** filter chips are `CatChip`s (TRY-56): All / Links / Text / one per source app. The chip row scrolls horizontally with its scrollbar hidden.

#### TRY-23 Clipboard search input
- **Where:** `TrayDock.tsx:653-661`.
- **Trigger:** click or type.
- **Animates:** nothing. There is no focus ring (`outline-none`) and no transition. The field is 30px tall, `rounded-[10px] bg-black/[0.05]`, with a 13px Search icon. Placeholder "Search recent copies...".
- **Transition:** none, instant.
- **Exit:** with the bar.
- **Reduced motion:** n/a.
- **Notes:** results filter live, with no debounce. Clicking the field makes the panel key (TRY-05).

---

### List view transitions

#### TRY-24 Mode crossfade (Board ↔ Shelf/Clipboard)
- **Where:** `TrayDock.tsx:683-692` (`AnimatePresence mode="wait" initial={false}`, `key={mode}`).
- **Trigger:** switching between Board and either tray tab (`mode` changes). This also happens when a drop lands while Board is open (TRY-11).
- **Animates:** exit `opacity: 1 → 0`, `filter: blur(0.01px) → blur(7px)`. Then enter `opacity: 0 → 1`, `filter: blur(7px) → blur(0.01px)`. `will-change: opacity, filter`.
- **Transition:** tween {duration 0.2s, ease [0.23, 1, 0.32, 1]}.
- **Stagger / sequencing:** mode="wait" runs exit, then enter, for about 0.4s total. The inner tab AnimatePresence (TRY-25) has `initial={false}`, so the inner view does not animate a second time on mount.
- **Exit:** as above.
- **Reduced motion:** unchanged. Opacity and filter are not reduced.
- **Notes:** this is the same blur crossfade recipe as the main window's route transition (`AppShell.tsx:202-209`, 0.24s / 6px), with different numbers.

#### TRY-25 Tab crossfade (Shelf ↔ Clipboard)
- **Where:** `TrayDock.tsx:722-731` (`AnimatePresence mode="wait" initial={false}`, `key={tab}`).
- **Trigger:** switching tabs within tray mode.
- **Animates:** exit `opacity → 0`, `filter → blur(6px)`. Enter `opacity 0 → 1`, `filter blur(6px) → blur(0.01px)`.
- **Transition:** tween {duration 0.16s, ease [0.23, 1, 0.32, 1]}.
- **Stagger / sequencing:** wait mode gives about 0.32s total.
- **Exit:** as above.
- **Reduced motion:** unchanged.

---

### Shelf / Board row (`TrayRow`)

#### TRY-26 Row enter
- **Where:** `TrayDock.tsx:912-917` (`TrayRow`). Lists at `:702-718` (Board) and `:740-758` (Shelf), both `AnimatePresence initial={false} mode="popLayout"`.
- **Trigger:** an entry is added (drop, ⌥Space ⇥ staging from the summon panel via the `storage` event, a stage from Clipboard, Undo restore, a lane switch that brings new rows into the filtered list).
- **Animates:** `opacity: 0 → 1`, `y: 8px → 0`, `scale: 0.97 → 1`.
- **Transition:** `SPRING` {stiffness 520, damping 38, mass 0.7}.
- **Stagger / sequencing:** none. With `initial={false}`, rows present when the list mounts (tray open, tab switch) do not animate in. Only later additions do.
- **Exit:** TRY-27.
- **Reduced motion:** RM: y and scale snap; opacity springs.

#### TRY-27 Row exit
- **Where:** `TrayDock.tsx:916`.
- **Trigger:** remove (X), move out of the filtered lane, Clear, a commit that removes entries, a lane switch that filters a row out.
- **Animates:** `opacity: 1 → 0`, `scale: 1 → 0.94`. y is not animated.
- **Transition:** exit-specific: tween {duration 0.16s, easeInOut cubic-bezier(0.42, 0, 0.58, 1)} (duration-only).
- **Exit:** `mode="popLayout"`. The exiting row is taken out of flow at once (absolutely positioned) while it fades.
- **Reduced motion:** RM: scale snaps; opacity fades over 0.16s.

#### TRY-28 Row layout reflow
- **Where:** `TrayDock.tsx:913` (`layout`).
- **Trigger:** siblings added or removed, or a row's height changes.
- **Animates:** position (FLIP translate/scale) to the new layout box.
- **Transition:** `SPRING` 520/38/0.7.
- **Exit:** —
- **Reduced motion:** RM: layout animation disabled, so rows jump.

#### TRY-29 Row hover / selected background
- **Where:** `TrayDock.tsx:930-934`.
- **Trigger:** hover; selection.
- **Animates:** hover bg `transparent → black/4%`. Selected bg `#edeff5`; the hover class is absent while selected.
- **Transition:** CSS `transition-colors` 150ms.
- **Exit:** —
- **Reduced motion:** CSS 0.01ms under OS reduce.
- **Notes:** the row is `rounded-[12px] py-2.5 pl-1.5 pr-2 gap-2.5`, with `select-none`.

#### TRY-30 Row press
- **Where:** `TrayDock.tsx:918`.
- **Trigger:** mouse-down on a pasteable row (text, note, link, non-file board item).
- **Animates:** `scale: 1 → 0.985 → 1`.
- **Transition:** `SPRING` 520/38/0.7, inherited from the row's `transition`.
- **Exit:** —
- **Reduced motion:** RM: disabled.
- **Notes:** file-like rows get no press scale.

#### TRY-31 Row cursor + tooltip hint
- **Where:** `TrayDock.tsx:892-909`, `:929`.
- **Trigger:** hover.
- **Animates:** cursor and native `title` tooltip (OS delay).
  - Cursor: `pointer` if pasteable. Otherwise `grab`, and `grabbing` while pressed, if draggable. Otherwise `default` (a confidential file).
  - Tooltip, when lanes exist: "Click to paste, drag out, or use Move", "Drag out, or use Move", "Click to paste or use Move", or "Use Move to organize".
  - Tooltip otherwise (Board mode, or Shelf with no lanes): "click to paste", "drag out", or "open in app".
- **Transition:** none.
- **Exit:** —
- **Reduced motion:** n/a.

#### TRY-32 Selection checkbox reveal
- **Where:** `TrayDock.tsx:941-953` (button at `:948`).
- **Trigger:** row hover. The checkbox stays visible if the row is selected, any row is selected, or a Move control exists (any lane exists).
- **Animates:** `opacity: 0 → 1` (Tailwind `group-hover/row:opacity-100`).
- **Transition:** CSS `transition-opacity` 150ms cubic-bezier(0.4, 0, 0.2, 1).
- **Exit:** reverse on un-hover.
- **Reduced motion:** CSS 0.01ms under OS reduce.

#### TRY-33 Checkbox fill + check glyph pop
- **Where:** `TrayDock.tsx:950-951`.
- **Trigger:** select / deselect.
- **Animates:**
  - Box (17px, `rounded-[6px]`): unselected `border 1.5px black/25%`, bg `white/60%`; selected `border transparent`, bg `var(--ink)`, text white. The border width (1.5px vs 1px) switches instantly.
  - Check glyph (`Check` 11px, stroke 3.2): enter `scale 0.3 → 1`, `opacity 0 → 1`; exit back to 0.3 / 0.
- **Transition:** box: CSS `transition-colors` 150ms. Glyph: spring {stiffness 600, damping 24, mass 1}, ζ ≈ 0.49 (bouncy).
- **Exit:** `AnimatePresence`, same spring.
- **Reduced motion:** RM: glyph scale snaps, opacity springs; box colours 0.01ms.

#### TRY-34 Icon/thumbnail tile hover scale
- **Where:** `TrayDock.tsx:955` (36px tile, `rounded-[9px]`).
- **Trigger:** hover over the tile itself, not the whole row.
- **Animates:** `scale: 1 → 1.08`.
- **Transition:** spring {stiffness 400, damping 18, mass 1}, ζ = 0.45 (bouncy).
- **Exit:** springs back on leave.
- **Reduced motion:** RM: disabled.
- **Notes:** icon colour (tile ink) by kind: text/link `TINTS.violet.tileInk` #5f4fa0; file `TINTS.sage.tileInk` #5f7344; board item: that item's tint tileInk (`src/lib/tints.ts:29-33`).

#### TRY-35 Thumbnail fade-in
- **Where:** `TrayDock.tsx:957-965`; loaded at `:872-880`.
- **Trigger:** an image thumbnail finishes loading (staged image from disk, or a decrypted board image from cache).
- **Animates:** `opacity: 0 → 1`. The icon placeholder is swapped out instantly. Image has `ring-1 ring-inset ring-black/[0.07]`.
- **Transition:** tween {duration 0.25s, ease [0.23, 1, 0.32, 1]}.
- **Exit:** none.
- **Reduced motion:** unchanged.

#### TRY-36 Paste success flash overlay
- **Where:** `TrayDock.tsx:936-938`.
- **Trigger:** a paste succeeds (`flashId === entry.id`), set after `tray_paste` resolves (TRY-39).
- **Animates:** an overlay (`absolute inset-0 rounded-[11px] bg-[#5fae84]/14 ring-1 ring-inset ring-[#5fae84]/45`). `opacity: [0, 1, 0]` at times 0 / 0.5 / 1, and `scale: 0.96 → 1`.
- **Transition:** tween {duration 0.9s, easeInOut per segment} (duration-only).
- **Stagger / sequencing:** `flashId` clears after 950ms (`TrayDock.tsx:332`).
- **Exit:** `opacity → 0`, using the same 0.9s transition. It is already 0, so the exit is invisible.
- **Reduced motion:** RM: scale snaps; opacity pulse unchanged.

#### TRY-37 Paste success check badge swap
- **Where:** `TrayDock.tsx:979-999` (`AnimatePresence mode="wait"`; badge at `:981`).
- **Trigger:** `flash` turns true, then false 950ms later.
- **Animates:**
  1. The actions span exits (`opacity → 0`). It has no transition prop, so it uses the framer default: tween 0.3s [0.25, 0.1, 0.35, 1].
  2. The badge enters: 20px circle `bg-[#3f7a57]` with a white Check (11px, stroke 3). `opacity 0 → 1`, `scale 0.4 → 1`, `rotate -25° → 0`.
  3. At 950ms the badge exits (`opacity → 0`, `scale → 0.6`).
  4. The actions span re-enters (`opacity 0 → 1`, framer default 0.3s).
- **Transition:** badge spring {stiffness 600, damping 18, mass 1}, ζ ≈ 0.37 (very bouncy), for enter and exit.
- **Stagger / sequencing:** wait mode means the badge appears only after the 0.3s actions fade-out, about 0.3s after the green flash starts.
- **Exit:** as above.
- **Reduced motion:** RM: scale and rotate snap; opacity springs or fades.

#### TRY-38 Row action buttons
- **Where:** `TrayDock.tsx:985-997` (span), `:988-991` (Paste, `CornerDownLeft`), `:993-996` (Remove, `X`). Move control at TRY-45.
- **Trigger:** hover / press.
- **Animates:**
  - Span visibility: `opacity-0 group-hover/row:opacity-100` with `transition-opacity` when no lanes exist; `opacity-100` when lanes exist. Framer also animates inline `opacity` 0 → 1 on mount (see Notes).
  - Buttons (24px, `rounded-[7px]`): hover bg `black/6%`; Remove hover text `#b4424f`. Press `scale → 0.85`.
- **Transition:** hover: none, instant (these buttons have no `transition-*` class). Press: framer default, spring {stiffness 550, damping 30}. Span: framer default opacity tween 0.3s [0.25, 0.1, 0.35, 1].
- **Exit:** see TRY-37.
- **Reduced motion:** RM: press scale disabled.
- **Notes:** framer leaves inline `style="opacity: 1"` on the span after its enter animation. The inline style overrides the `opacity-0` class, so the "reveal on hover" class likely never applies and the actions show all the time. Confirm with a screenshot (Surprises).

#### TRY-39 Paste sequence timing
- **Where:** `TrayDock.tsx:323-338` (`paste`); `commands.rs:845-859`, `commands.rs:194-238` (`paste_at_cursor`).
- **Trigger:** click on a pasteable row, or its Paste button.
- **Animates (sequence):**
  1. `sfx.paste()` plays immediately (TRY-69).
  2. A confidential item triggers the Touch ID prompt (OS UI) inside `getTextValue`.
  3. `suppressClipboardCapture(value)` (TRY-70).
  4. Rust writes the pasteboard, re-activates the previous app, polls up to 20 × 20ms until it is frontmost, enforces a minimum 140ms settle, then synthesizes ⌘V.
  5. After the IPC resolves (≥140ms after click), the flash starts (TRY-36 / TRY-37) and clears at +950ms.
- **Transition:** see the referenced entries.
- **Stagger / sequencing:** `busy` blocks re-entry until the sequence finishes. The tray stays open (TRY-04).
- **Exit:** —
- **Reduced motion:** n/a.

---

### Lanes

#### TRY-40 Lane chip press + sliding active pill
- **Where:** `LaneChip` at `TrayDock.tsx:1088-1189`. Non-active chip: `:1129-1141`. Active pill `layoutId="lane-pill"` at `:1139` and `:1147`.
- **Trigger:** clicking a chip (All / a lane / Unsorted) → `chooseLane`, which also clears the selection.
- **Animates:**
  - Press `scale → 0.93`.
  - The ink pill (`absolute inset-0 rounded-full bg-[var(--ink)]`) slides and resizes between chips (shared layout), including into the "manageable" variant, which carries the ⋯ button.
  - Active label white; count `white/55%`.
- **Transition:** press: spring {stiffness 600, damping 26, mass 1}, ζ ≈ 0.53. Pill: spring {stiffness 520, damping 36}, ζ ≈ 0.79.
- **Exit:** the pill moves through layoutId.
- **Reduced motion:** RM: press disabled; the pill jumps.
- **Notes:** chips are `rounded-full px-2.5 py-1 text-[11px] font-semibold`; label max 96px with truncation. The row scrolls horizontally with its scrollbar hidden. The list below re-filters, so rows exit and enter per TRY-26 / TRY-27.

#### TRY-41 Lane chip inactive hover / text colour
- **Where:** `TrayDock.tsx:1134-1137`.
- **Trigger:** hover on an inactive chip; change of active state.
- **Animates:** bg `black/5% → black/8%` on hover. On activation the chip's own bg is removed (the pill supplies the ink) and text goes `--muted → white`.
- **Transition:** CSS `transition-colors` 150ms.
- **Exit:** —
- **Reduced motion:** CSS 0.01ms under OS reduce.

#### TRY-42 Lane options (⋯) button + menu
- **Where:** dots button `TrayDock.tsx:1151-1167`; menu `:1168-1186` (portal into `document.body`); close listeners `:1109-1118`.
- **Trigger:** clicking ⋯ on the active user lane. The menu closes on any window click, on resize, on choosing Rename or Delete, or on clicking ⋯ again.
- **Animates:**
  - Dots button (18px): hover bg `white/15%`, icon `white/70% → white`.
  - Menu: `opacity 0 → 1`, `scale 0.92 → 1`, `y -4px → 0`, `transformOrigin: top left`. Fixed at `x = min(dots.left, innerWidth − 152)`, `y = dots.bottom + 6`, z 80. Look: `min-w-[140px] rounded-[11px] border-black/8% bg-white p-1 shadow-[0_12px_34px_-10px_rgba(0,0,0,0.5)]`.
  - Items "Rename" (Pencil) and "Delete" (Trash2, `#b4424f`): hover bg `black/5%` or `#b4424f/8%`.
- **Transition:** button and items: CSS `transition-colors` 150ms. Menu: tween {duration 0.14s, ease [0.23, 1, 0.32, 1]}.
- **Exit:** none. There is no AnimatePresence, so the menu is removed instantly.
- **Reduced motion:** RM: scale and y snap; opacity fades.
- **Notes:** Delete has no confirmation. The lane's items fall back to Unsorted, and there is no notice or undo.

#### TRY-43 Lane create / rename input
- **Where:** `LaneInput` at `TrayDock.tsx:1191-1211`; state at `:1039-1056`.
- **Trigger:** "+" (create) or Rename. The input replaces the chip in place.
- **Animates:** nothing. The input appears instantly with `autoFocus`, and the panel becomes key. Pill look: `rounded-full bg-white px-2 py-0.5 ring-1 ring-[var(--ink)]/30`; input 88px wide; 18px ink Check confirm button. Enter or blur commits; Escape cancels; the confirm button commits on mouse-down.
- **Transition:** none, instant.
- **Exit:** removed instantly. A new lane becomes active right away, and the pill slides to it (TRY-40).
- **Reduced motion:** n/a.

#### TRY-44 New lane "+" button
- **Where:** `TrayDock.tsx:1080-1082`.
- **Trigger:** hover / click.
- **Animates:** bg `black/5% → black/8%`, icon `--muted → --ink`.
- **Transition:** CSS `transition-colors` 150ms. No press scale.
- **Exit:** replaced instantly by TRY-43.
- **Reduced motion:** CSS 0.01ms under OS reduce.

#### TRY-45 Per-row Move-to-lane button
- **Where:** `LaneMoveSelect` button at `TrayDock.tsx:1293-1310`. Shown in Shelf rows only when lanes exist (`:755`).
- **Trigger:** hover / focus / click.
- **Animates:** 32 × 24 button, bg `black/5% → black/8%`, icon `--muted → --ink`. Keyboard focus shows `focus-visible:ring-2 ring-[var(--ink)]/25`. The chevron rotates 0 → 180° while the menu is open.
- **Transition:** colours: CSS `transition-colors` 150ms. Chevron: CSS `transition-transform` 150ms cubic-bezier(0.4, 0, 0.2, 1).
- **Exit:** —
- **Reduced motion:** CSS 0.01ms under OS reduce.

#### TRY-46 Per-row Move menu
- **Where:** `TrayDock.tsx:1311-1334` (portal); close logic `:1263-1277`.
- **Trigger:** clicking the button. The menu closes on window click, resize, Escape, or choosing an item (focus returns to the button).
- **Animates:** `opacity 0 → 1`, `scale 0.96 → 1`, `y -3px → 0`, origin top-left. Fixed at `x = clamp(8, r.left, innerWidth − 154)`, `y = clamp(8, r.bottom + 6, innerHeight − 158)`. Look: max height 150 (scrolls, scrollbar hidden), min width 146. Items: lanes (Layers icon), then "Unsorted" (Inbox); hover and focus-visible bg `black/5%`.
- **Transition:** tween {duration 0.12s, ease [0.23, 1, 0.32, 1]}. Items: `transition-colors` 150ms.
- **Exit:** an exit prop is defined (`opacity 0, scale .97, y -2`), but there is no AnimatePresence, so the menu is removed instantly.
- **Reduced motion:** RM: scale and y snap.

#### TRY-47 Move side-effects
- **Where:** `TrayDock.tsx:412-430`.
- **Trigger:** choosing a lane in TRY-46 or TRY-50.
- **Animates:** the selection clears (checkbox glyphs exit, TRY-33). `sfx.move()` plays. If the destination differs from the filtered lane, the rows exit (TRY-27). Notice "Moved to {lane}" / "Moved to Unsorted" with Undo (TRY-12); Undo shows "Restored".
- **Transition:** see the referenced entries.
- **Exit:** —
- **Reduced motion:** see the referenced entries.
- **Notes:** moving a row out of the currently filtered lane plays its exit animation. Moving it while "All" is active changes nothing visible except the chip counts.

---

### Footer

#### TRY-48 Footer action bar collapse
- **Where:** `TrayDock.tsx:790-822` (`motion.div` at `:793`; `AnimatePresence initial={false}`).
- **Trigger:** visible in tray mode when (Shelf and tray non-empty) or (Clipboard).
- **Animates:** `opacity 0 ↔ 1`, `height 0 ↔ auto`. Look: `border-t border-black/[0.06] px-2.5 py-2`.
- **Transition:** tween {duration 0.18s, easeInOut} (duration-only), for opacity and height.
- **Exit:** same, through AnimatePresence. Switching to Board mode removes the whole block instantly: the `mode === "tray"` guard sits outside the AnimatePresence.
- **Reduced motion:** unchanged. Height is a layout property, not a transform, so it still animates.
- **Notes:** the `py-2` padding is not animated and jumps at the start and end of the height tween.

#### TRY-49 "Save to board" button
- **Where:** `TrayDock.tsx:794-798`.
- **Trigger:** press / click → `open_commit` (TRY-04 / CMT-11).
- **Animates:** press `scale → 0.95`. Label text swaps instantly: "Save N to board", "Save lane to board", or "Save all to board".
- **Transition:** framer default, spring {stiffness 550, damping 30}.
- **Exit:** the button mounts and unmounts instantly with `hasPending`.
- **Reduced motion:** RM: press disabled.
- **Notes:** look: `rounded-[9px] bg-[var(--ink)] px-2.5 py-1.5 text-[11.5px] font-semibold text-white`, with a Check icon. No hover state.

#### TRY-50 Footer Move menu
- **Where:** `MoveMenu` at `TrayDock.tsx:1214-1258`. Shown when Shelf, a selection exists, and lanes exist (`:799-806`).
- **Trigger:** clicking "Move ⌄". The menu closes on any window click or after choosing.
- **Animates:**
  - Button: hover bg `black/5%`; chevron 0 → 180° while open.
  - Popover above the button (`bottom-full mb-1.5`): enter `opacity 0 → 1`, `y 6px → 0`, `scale 0.97 → 1`; exit `opacity 0`, `y 4px`, `scale 0.98`. Default transform origin (center).
  - Header "MOVE TO" (10px, uppercase, fainter); lane items and "Unsorted". Item hover bg `black/5%`, instant (no transition class).
- **Transition:** button: CSS `transition-colors` / `transition-transform` 150ms. Popover: tween {duration 0.14s, easeInOut} (duration-only), for enter and exit.
- **Exit:** AnimatePresence, as above.
- **Reduced motion:** RM: y and scale snap; opacity fades.

#### TRY-51 Clear shelf button
- **Where:** `TrayDock.tsx:814-817`; action `:432-440`.
- **Trigger:** press / click.
- **Animates:** hover bg `black/5%`. Press `scale → 0.95`. On click: all rows are replaced by the "Nothing staged" empty state, the footer collapses (TRY-48), the lane bar vanishes instantly (TRY-21), the select-all button pops out (TRY-17), and the notice "{n} item(s) cleared" with Undo appears (TRY-12).
- **Transition:** hover: CSS `transition-colors` 150ms. Press: framer default spring 550/30.
- **Exit:** —
- **Reduced motion:** RM: press disabled.
- **Notes:** no confirmation and no sound.

#### TRY-52 Pause / Resume History button
- **Where:** `TrayDock.tsx:807-811`.
- **Trigger:** press / click toggles `clipboardHistory`.
- **Animates:** hover bg `black/5%`. Press `scale → 0.95`. The label swaps instantly.
- **Transition:** hover: CSS `transition-colors` 150ms. Press: framer default spring 550/30.
- **Exit:** —
- **Reduced motion:** RM: press disabled.

#### TRY-53 Clear-clips menu
- **Where:** `ClearClipsMenu` at `TrayDock.tsx:1339-1385`.
- **Trigger:** clicking "Clear ⌄" in the Clipboard footer.
- **Animates:** same as TRY-50: button hover and chevron rotate, popover `opacity/y 6/scale .97` enter and `y 4/scale .98` exit, anchored `bottom-full right-0`. Header "CLEAR RECENT"; items "Last 15 min", "Last hour", "All clips" (rose `#b4424f`, hover `#b4424f/8%`). Item hovers are instant.
- **Transition:** popover: tween {duration 0.14s, easeInOut}.
- **Exit:** AnimatePresence.
- **Reduced motion:** RM: y and scale snap.
- **Notes:** the result is notice "{n} clip(s) cleared" with Undo. Nothing happens, and no notice shows, when 0 clips match.

#### TRY-54 Board-mode footer
- **Where:** `TrayDock.tsx:825-834`.
- **Trigger:** Board mode with items.
- **Animates:** no motion. The hint text ("Drag items out, or click text to paste" or "{n} selected · drag any out") swaps instantly. The "Clear" button appears instantly when a selection exists, with hover bg `black/5%` via `transition-colors` 150ms.
- **Transition:** none, except the hover.
- **Exit:** instant.
- **Reduced motion:** n/a.
- **Notes:** unlike the tray footer, this one has no height animation.

---

### Board mode controls

#### TRY-55 Environment picker + menu
- **Where:** `EnvPicker` at `TrayDock.tsx:1419-1476`.
- **Trigger:** click. The menu closes on window click, resize, or choosing.
- **Animates:**
  - Button: bg `black/5% → black/8%` on hover; chevron rotates 180° while open.
  - Menu (portal, fixed at the button's `left` and `bottom + 6`, not clamped): `opacity 0 → 1`, `scale 0.92 → 1`, `y -4px → 0`, origin top-left, max height 220, min width 160.
  - Item hover bg `black/5%`. The active item is ink with a Check.
- **Transition:** button: CSS 150ms. Menu: tween {duration 0.14s, ease [0.23, 1, 0.32, 1]}.
- **Exit:** none, removed instantly.
- **Reduced motion:** RM: scale and y snap.
- **Notes:** choosing an environment re-filters the list: rows exit and enter (TRY-26 / TRY-27), or the list swaps to the empty state.

#### TRY-56 Category / filter chip (`CatChip`)
- **Where:** `TrayDock.tsx:1478-1495`. Used by the Board categories (`:1411-1414`) and the Clipboard filters (`:663-676`).
- **Trigger:** press / toggle.
- **Animates:** press `scale → 0.93`. Active: bg `var(--ink)`, text white, count `white/55%`. Inactive hover: bg `black/5% → 8%`.
- **Transition:** press: spring {stiffness 600, damping 26}. Colours: CSS `transition-colors` 150ms.
- **Exit:** —
- **Reduced motion:** RM: press disabled.
- **Notes:** unlike LaneChip (TRY-40), the active fill does not slide: there is no `layoutId`. It cross-fades through CSS colour instead. Multi-select is allowed for Board categories.

---

### Empty states

#### TRY-57 Empty-state icon bob (`LaneEmpty`)
- **Where:** `TrayDock.tsx:1497-1507` (bob at `:1500`). Instances:
  - Board: "No saved items yet" / "Nothing here" (`:695-699`).
  - Shelf: "Nothing staged" (Layers) or "This lane is empty" (Inbox) (`:734-738`).
  - Clipboard: "No clips yet" (`:762`), "No matching clips" (Search, `:774`).
- **Trigger:** mounted.
- **Animates:** 24px icon in `--fainter`. `y: [0, -5px, 0]`, looping forever.
- **Transition:** tween {duration 2.6s, ease "easeInOut" (cubic-bezier(0.42, 0, 0.58, 1)) per segment, repeat Infinity} (loop).
- **Exit:** with the parent crossfade.
- **Reduced motion:** RM: y is a transform, so it resolves instantly to its final keyframe (0). The icon is static, with no bob.
- **Notes:** title 12.5px semibold `--muted`; hint 11px `--faint`. Hint copy is in the code (for example "Drop text, files, images, or screenshots here — or press ⇥ in ⌥Space.").

#### TRY-58 Clipboard-off empty state + "Turn on"
- **Where:** `TrayDock.tsx:764-771`.
- **Trigger:** Clipboard tab with history disabled and no clips.
- **Animates:** the icon is static, with no bob (unlike TRY-57). The "Turn on" pill (ink, rounded-full, Check icon) has press `scale → 0.96` and no hover state. Clicking it sets `clipboardHistory`; the state becomes "No clips yet" (TRY-57) instantly, and the footer label flips to "Pause History".
- **Transition:** press: framer default spring 550/30.
- **Exit:** instant swap.
- **Reduced motion:** RM: press disabled.

---

### Clipboard rows (`ClipRow`)

#### TRY-59 Clip row enter / exit / layout / press / hover
- **Where:** `TrayDock.tsx:1529-1548`; list `:776-780` (`AnimatePresence initial={false} mode="popLayout"`).
- **Trigger:** a new copy is captured (it arrives at the top), remove, clear, filter or search change.
- **Animates:** identical to TrayRow:
  - enter `opacity 0 → 1`, `y 8 → 0`, `scale 0.97 → 1`;
  - exit `opacity → 0`, `scale → 0.94`;
  - `layout`;
  - press `scale 0.985`, always (every clip row is pasteable);
  - hover bg `black/4%` via `transition-colors` 150ms.
- **Transition:** `SPRING` 520/38/0.7. Exit: tween 0.16s easeInOut.
- **Stagger / sequencing:** none. A new clip at the top pushes the others down with a layout spring.
- **Exit:** popLayout.
- **Reduced motion:** RM: standard (transforms and layout snap).
- **Notes:** the row is `rounded-[11px] py-2 pl-2 pr-2 gap-2`, slightly tighter than TrayRow. The tile is 28px (vs 36px), `rounded-[7px]`, in `TINTS.sky.tileInk` #3c6783. The image thumbnail has no fade (unlike TRY-35), and the tile has no hover scale (unlike TRY-34). There is no checkbox. The cursor is always `pointer`; there is no grab cursor even though the row is draggable.

#### TRY-60 Clip paste flash
- **Where:** `TrayDock.tsx:1549-1551`; timing `:442-463`.
- **Trigger:** `pasteClip` succeeds.
- **Animates:** the same green overlay as TRY-36 (`opacity [0, 1, 0]`, `scale .96 → 1`, 0.9s), cleared at 950ms. There is no check badge (unlike TRY-37).
- **Transition:** tween 0.9s easeInOut.
- **Stagger / sequencing:** `sfx.paste()` plays on click. Text: `tray_paste`, ≥140ms settle, then the flash; the tray stays open. Image: `suppressImageCapture()`, then `tray_paste_image` hides the tray instantly before the paste, so the flash plays inside a hidden window and is never seen.
- **Exit:** —
- **Reduced motion:** RM: scale snaps.

#### TRY-61 Clip row action buttons
- **Where:** `TrayDock.tsx:1560-1577`.
- **Trigger:** hover / press.
- **Animates:** Paste (CornerDownLeft), Save (Bookmark), Stage (FolderInput), Remove (X) are always visible, with no hover reveal. Each is 24px, `rounded-[7px]`: hover bg `black/6%` (instant); Remove hover text `#b4424f`. Press `scale → 0.85`.
- **Transition:** hover: none, instant. Press: framer default spring 550/30.
- **Exit:** with the row.
- **Reduced motion:** RM: press disabled.
- **Notes:** native tooltips read "Paste", "Save", "Stage", "Remove".

#### TRY-62 Clip Stage / Save side-effects
- **Where:** `TrayDock.tsx:465-501`.
- **Trigger:** Stage or Save button.
- **Animates:**
  - Stage: an image is first copied to the durable staged dir. The entry is added to the Shelf (no visible row change while the Clipboard tab shows; the Shelf tab count badge increments instantly), `sfx.move()` plays, and notice "Staged in Shelf" appears.
  - Save: a transient Shelf entry is added, `sfx.save()` plays, then `open_commit` hides the tray instantly and raises the main window, which opens the CommitSheet (CMT-11).
  - If staging the image fails: notice "Couldn't stage image — its data expired".
- **Transition:** see the referenced entries.
- **Exit:** —
- **Reduced motion:** see the referenced entries.

---

### Drag-out

#### TRY-63 Drag-out initiation
- **Where:** `TrayDock.tsx:919-927` (TrayRow) and `:1536-1545` (ClipRow); routing in `dragOut` at `TrayDock.tsx:342-397`.
- **Trigger:** HTML5 `dragstart` on a draggable row (not confidential). `preventDefault()` cancels the web drag and a native macOS drag starts instead.
- **Animates:** the source row does not change. There is no dim, ghost, recoil, or grabbing state in the tray. Routing:
  - A single non-confidential board file or image item → `dragOutItem` (image card or file chip).
  - A single staged image file → `dragPathOut(path, true)` (image card).
  - Any multi-selection, or a single text or file row → paths, texts, or both through `dragPathsOut` (stack chip "N items"), `dragTextOut` (text card), or `dragMixedOut` (stack chip "N+1 items").
  - ClipRow: image → `dragPathOut`; text → `dragTextOut`.
- **Transition:** none in the webview.
- **Stagger / sequencing:** the preview is rendered on a canvas and written to disk through IPC before the drag begins (async). There may be a short lag between the drag gesture and the preview appearing.
- **Exit:** —
- **Reduced motion:** n/a.
- **Notes:** dragging any row that is part of the selection drags the whole visible selection.

#### TRY-64 Drag preview images (canvas-baked)
- **Where:** `src/lib/drag.ts:52-98` (`dragPreview`), `:109-182` (`fileDragPreview`), `:216-258` (`multiDragPreview`), `:261-303` (`textDragPreview`).
- **Trigger:** each drag-out.
- **Animates:** static PNGs that the OS moves with the cursor. All are white cards at radius 14 with padding around them for the baked shadow:
  - Image card: the image scaled to fit within 152px on its longest side, clipped to the rounded rect. Shadow rgba(0,0,0,0.40), blur 24, offsetY 10, pad 36. Ring rgba(0,0,0,0.12), 1px.
  - File chip: 224 × 52. Shadow rgba(0,0,0,0.38), blur 26, offsetY 11, pad 40. Ring rgba(0,0,0,0.10). Document glyph 22 × 28 (fill #eef1f6, stroke #9aa3b2 at 1.4, lines #cdd4df). Filename 600 13px #1f2024 (ellipsized); "{EXT} · File" 500 11px #8a8d96.
  - Multi stack: 150 × 54, same shadow and ring. Two stacked 18px rounded squares (stroke #aab2c0 / #7c8696). Text "{n} items" 600 13px.
  - Text card: 200 × 50, same shadow and ring. Three glyph lines (#9aa3b2, 2px, round caps; widths 19 / 19 / 11, 7px apart). Label 600 13px, ellipsized.
  - System font stack: `-apple-system, BlinkMacSystemFont, system-ui`.
- **Transition:** n/a.
- **Exit:** —
- **Reduced motion:** n/a.

#### TRY-65 Native drag session behaviour
- **Where:** `drag.ts:18-37` (`nativeDrag`), `drag.ts:355-369` (`dragTextOut` through `@crabnebula/tauri-plugin-drag`); Rust `commands.rs:663-776` (`multi_drag::start`).
- **Trigger:** drag-out.
- **Animates:**
  - The preview is centred on the cursor. Every tray call passes `origin = null`, so the preview does not lift off the row (the code supports `origin` for that).
  - On a cancelled or failed drop, AppKit slides the preview back to its start (`animatesToStartingPositionsOnCancelOrFail`). In the custom session this is the AppKit default (YES); in the plugin path it is enabled by default (`drag-2.1.1/src/platform_impl/macos/mod.rs:81`).
  - Drag operation: Copy.
- **Transition:** native AppKit.
- **Stagger / sequencing:**
  - `drag:end` (from `draggingSession:endedAtPoint:`) calls `finish`, which resets `_draggingOut` after `setTimeout(120ms)`.
  - Safety net: `finish` is forced after 15000ms if `drag:end` never arrives.
  - The plugin paths (`dragTextOut`, `dragFilesOut`) reset `_draggingOut` 120ms after the plugin callback.
- **Exit:** —
- **Reduced motion:** n/a.

#### TRY-66 Confidential items skipped on drag
- **Where:** `TrayDock.tsx:354-359`; `:893-894` (`draggable = !confidential`).
- **Trigger:** dragging a selection that contains confidential board items. A lone confidential row is not draggable at all.
- **Animates:** notice "{n} confidential item(s) skipped — paste it instead" (TRY-12). The rest of the selection still drags.
- **Transition:** TRY-12.
- **Exit:** —
- **Reduced motion:** —
- **Notes:** confidential rows show a 9px Lock icon before the meta text (`:973`).

#### TRY-67 Self-drop suppression
- **Where:** `drag.ts:189-192` (`isDraggingOut`); `TrayDock.tsx:227`, `:235`.
- **Trigger:** a drag that started in the tray passes back over the tray window.
- **Animates:** the drop overlay (TRY-09) does not show, and a drop is ignored. This holds until 120ms after the drag ends.
- **Transition:** —
- **Exit:** —
- **Reduced motion:** —

#### TRY-68 Shared Ghost/recoil constants (`use-drag-out.ts`), not used by the tray
- **Where:** `src/lib/use-drag-out.ts:7-8`.
- **Trigger:** n/a in the tray. Used by `ItemRow.tsx:87,102`, `ItemCard.tsx:142`, `SummonPanel.tsx:662,670`.
- **Animates:** `GRAB_TRANSITION = { duration: 0.18 }`, a tween with easeInOut (duration-only), for the row/card dimming. `RECOIL_TRANSITION = { duration: 0.42, ease: [0.34, 1.4, 0.5, 1] }`, for the thumbnail squash-and-return. `useDragOut` keeps `grabbing` true from `begin(origin)` until `dragOutItem`'s `onEnd`.
- **Transition:** as listed.
- **Exit:** —
- **Reduced motion:** depends on the consumer (owned by those sections).
- **Notes:** the "Ghost + Bounce" drag-out feel exists only in the main board and summon panel, not in the tray. Earlier design notes describe `GRAB_TRANSITION` as a spring 560/13 with a `GhostFrame`. The code now has `{duration: 0.18}` and no `GhostFrame` anywhere in `src/` (Surprises).

---

### Sounds

#### TRY-69 Tray sound effects
- **Where:** `src/lib/sfx.ts:39-57`. All are Web Audio sine blips. Each has a 6ms exponential attack to its peak gain, then exponential decay to 0.0001 by `dur`; the oscillator stops at `dur + 20ms`. All are gated by the `soundEffects` setting, read from shared localStorage settings.
- **Trigger → sound:**
  - Row or clip paste, on click before IPC (`TrayDock.tsx:326`, `:446`) → `sfx.paste`: 680Hz for 70ms at gain 0.04, plus 960Hz for 90ms at gain 0.03 starting +40ms.
  - Successful drop (`:183`, `:201`, `:213`), Clip "Save" (`:499`) → `sfx.save`: 523Hz for 100ms at gain 0.04, 784Hz for 130ms at 0.035 at +70ms, 1047Hz for 120ms at 0.026 at +140ms.
  - Move to lane (`:418`), Clip "Stage" (`:485`) → `sfx.move`: 520Hz for 45ms at gain 0.022.
  - CommitSheet success (`CommitSheet.tsx:129`) → `sfx.save`.
  - Silent: remove, clear, undo, lane create, rename and delete, tab switch, open and close.
- **Transition:** n/a.
- **Exit:** —
- **Reduced motion:** unaffected.

---

### Clipboard capture timing (user-visible)

#### TRY-70 Clipboard capture / dedupe / caps
- **Where:** Rust `commands.rs:547-620` (`start_clipboard_watch`); `src/lib/clipboard.ts:29-32`, `:175-217`, `:236-246`; main-window mirror at `AppShell.tsx:129-157`.
- **Trigger:** the user copies something anywhere while `clipboardHistory` is on.
- **Animates:** a new clip row appears at the top of the Clipboard lane (TRY-59).
- **Stagger / sequencing (latencies and limits):**
  - **Poll interval: 600ms** (`commands.rs:566`). Worst-case latency from copy to capture is about 600ms, plus the IPC hop.
  - The first poll after enabling, or after launch, is skipped, so the pre-existing clipboard is never captured.
  - Pasteboards marked `org.nspasteboard.ConcealedType`, `TransientType` or `AutoGeneratedType` are skipped (password managers).
  - Text is preferred over image. Images are transcoded to PNG in a temp dir; the main window builds a thumbnail (`makeThumb`) before adding the row.
  - Source app is attached only if the frontmost app was the same on two consecutive polls.
  - Self-paste suppression: text values pasted from Quickboard are ignored if they are re-captured within **5000ms** (`SUPPRESS_TTL_MS`; at most 10 tracked values). The image suppression stamp is also 5000ms and is single-use.
  - Head dedupe: an immediate repeat of the newest clip (same kind and source; text by value and label, image by identical thumbnail) is dropped.
  - **Cap: 100 clips** (`CLIPBOARD_CAP`). The oldest fall off silently, with no exit animation, because they are cut from the array.
  - Persistence and cross-window sync are debounced **250ms** (`SAVE_DEBOUNCE_MS`). The tray sees a new clip about 250ms after the main window adds it, through the `clips:changed` event and a re-hydrate.
  - Image labels are "Pasted image N" (a persistent counter).
- **Transition:** —
- **Exit:** —
- **Reduced motion:** —
- **Notes:** this is the motion surface for "clip appears". A rebuild must keep the 600ms poll plus 250ms sync to match today's perceived latency (roughly 0.25–0.85s).

---

### Tray nudge (renders in the MAIN window)

#### TRY-71 Nudge pill enter / exit
- **Where:** `src/components/TrayNudge.tsx:29-37`, mounted at `AppShell.tsx:200` inside `<main>`.
- **Trigger:** `show = committable(tray).length > 0 && !dismissed`. It appears when the board opens with staged text or file entries, and live when entries arrive from another window (localStorage `storage` event).
- **Animates:** enter `opacity 0 → 1`, `y -16px → 0`, `scale 0.96 → 1`. Exit `opacity → 0`, `y → -12px`, `scale → 0.97`. Look: `absolute right-3 top-3 z-40`, `rounded-[16px]`, `border-black/6%`, `bg-white/90`, `backdrop-blur-md`, `shadow-[0_1px_2px_rgba(0,0,0,0.06),0_14px_34px_-12px_rgba(0,0,0,0.32)]`.
- **Transition:** spring {stiffness 460, damping 30, mass 1}, ζ ≈ 0.70, for enter and exit.
- **Exit:** `AnimatePresence` (sync).
- **Reduced motion:** main-window MotionConfig: `"always"` when the in-app setting is on, else `"user"` (OS). When reduced: y and scale snap; opacity springs.
- **Notes:** the copy is "{n} thing(s) waiting in your tray".

#### TRY-72 Nudge count pop
- **Where:** `TrayNudge.tsx:40-42` (`motion.span key={count}`).
- **Trigger:** the count changes. A key change remounts the span.
- **Animates:** `scale 0.6 → 1`, `opacity 0 → 1`.
- **Transition:** spring {stiffness 600, damping 22}, ζ ≈ 0.45 (bouncy).
- **Exit:** none. There is no AnimatePresence, so the old number vanishes instantly.
- **Reduced motion:** RM (main window): scale snaps; opacity springs.

#### TRY-73 Nudge buttons
- **Where:** `TrayNudge.tsx:45-61`.
- **Trigger:** hover / press.
- **Animates:**
  - "Review" (`show_tray`): hover bg `black/5%` via `transition-colors` 150ms. It is hidden below a 560px viewport width (`min-[560px]:block`).
  - "Add to board" (ink, Check icon): press `scale → 0.96`; no hover. It opens the CommitSheet with all staged items.
  - Dismiss X (28px circle): press `scale → 0.9`; hover bg `black/6%` and text `--faint → --ink` via `transition-colors` 150ms.
- **Transition:** presses: framer default spring 550/30.
- **Exit:** —
- **Reduced motion:** RM: presses disabled; CSS 0.01ms when either the setting or the OS asks for reduced motion.

#### TRY-74 Nudge visibility logic
- **Where:** `TrayNudge.tsx:18-26`.
- **Trigger:** dismiss sets `dismissed=true`, so the pill exits (TRY-71). When the count rises later, `dismissed` resets and the pill re-enters. Commits that drain the tray make it exit.
- **Animates:** TRY-71.
- **Transition:** —
- **Exit:** —
- **Reduced motion:** —
- **Notes:** dismissal is in-memory only and resets on reload.

---

### Commit sheet (`CommitSheet`, main window) — prefix `CMT-`

Reduced motion here: the main window uses `MotionConfig reducedMotion={settings.reduceMotion ? "always" : "user"}`. `CommitSheet` also reads `useReducedMotion()` (`CommitSheet.tsx:49`), which reflects only the OS media query, not the MotionConfig or the in-app setting.

#### CMT-01 Overlay fade
- **Where:** `CommitSheet.tsx:153-155` (Radix `Dialog.Overlay asChild forceMount`).
- **Trigger:** `commitOpen` toggles.
- **Animates:** `opacity 0 → 1` on enter, `→ 0` on exit. Look: `fixed inset-0 z-50 bg-black/40 backdrop-blur-[3px]`.
- **Transition:** tween {duration 0.2s, easeInOut} (duration-only).
- **Exit:** `AnimatePresence initial={false}` with `Dialog.Portal forceMount`.
- **Reduced motion:** unchanged (opacity).

#### CMT-02 Sheet enter / exit
- **Where:** `CommitSheet.tsx:159-165`.
- **Trigger:** open / close (X, overlay click, Escape through Radix, auto-close after success).
- **Animates:**
  - Normal: enter `opacity 0 → 1`, `scale 0.93 → 1`, `y 12px → 0`; exit `opacity 0`, `scale 0.97`, `y 6px`.
  - OS reduced (`reduce` true): opacity only, 0 → 1 → 0.
  - Look: 480px wide (max `100vw − 3rem`), max height 88vh, centred (`grid place-items-center p-6`), `rounded-[var(--r-modal)]` (28px), border `#e2e2e6`, bg `#e9e9ec`, padding 8px, `shadow-modal` (`0 1px 3px rgba(0,0,0,.08), 0 44px 84px -30px rgba(0,0,0,.55)`).
- **Transition:** normal: spring {duration 0.5, bounce 0.16} on all properties. OS reduced: tween {duration 0.2s, easeInOut}.
- **Exit:** AnimatePresence.
- **Reduced motion:** OS on: opacity-only 0.2s tween. In-app setting on, OS off: `reduce` is false, so the spring path is chosen, but MotionConfig "always" makes scale and y snap, leaving opacity on the 0.5/0.16 spring.
- **Notes:** `onOpenAutoFocus` is prevented, so no field is auto-focused.

#### CMT-03 Header close button
- **Where:** `CommitSheet.tsx:175-177`.
- **Trigger:** hover / press.
- **Animates:** hover bg `black/6%`, icon `--faint → --ink`. Press `scale 0.96` (`.qb-press`).
- **Transition:** press: `.qb-press`, transform 140ms cubic-bezier(0.23, 1, 0.32, 1). Colours: effectively instant. `.qb-press` (`index.css:112`, unlayered, after `@tailwind utilities`) has the same specificity as `transition-colors` and comes later, so its `transition` shorthand wins and colour changes do not transition (Surprises #15).
- **Exit:** —
- **Reduced motion:** `.qb-press` is disabled under the OS query and set to 0.01ms under the in-app setting.
- **Notes:** the header reads "Save to board" (15px extrabold) with the subtitle "{active} of {pending} staged item(s)", which updates instantly. The 32px ink tile shows a Layers icon. The Environment and Category fields are `Combobox`, catalogued in its own section.

#### CMT-04 Commit row enter / layout / exit
- **Where:** `CommitRow` at `CommitSheet.tsx:280-287`; list `:194-213` (`AnimatePresence initial={false} mode="popLayout"`).
- **Trigger:** rows present when the sheet opens render without an enter animation (`initial={false}`). Rows removed while open (drained by another window) exit.
- **Animates:** enter `opacity 0 → (skipped ? 0.45 : 1)`, `y 6px → 0`. Exit `opacity 0`, `scale 0.96`. Layout FLIP.
- **Transition:** spring {stiffness 520, damping 38, mass 1}, ζ ≈ 0.83. This differs from the tray `SPRING`, which has mass 0.7. Exit: tween {duration 0.14s, easeInOut}.
- **Exit:** popLayout.
- **Reduced motion:** RM: y, scale and layout snap; opacity springs.
- **Notes:** look: `rounded-[11px] border-[#f0f0f3] bg-[#fafafc]`, 36px thumb tile (the image thumb appears instantly, no fade), and a type badge (Note / Link / Image / File).

#### CMT-05 Skip / include toggle
- **Where:** `CommitSheet.tsx:283` (row opacity), `:299-310` (button).
- **Trigger:** click X (Skip) or + (Include).
- **Animates:** row `opacity 1 ↔ 0.45`. Button: skipped bg `var(--ink)` with a white Plus; unskipped transparent with an X in `--faint`, hover text `#b4424f` and bg `black/6%`. Press scale 0.96 (`.qb-press`). The icon swaps instantly.
- **Transition:** row opacity: spring 520/38 (mass 1). Button colours: instant (`.qb-press` overrides `transition-colors`, see CMT-03).
- **Exit:** —
- **Reduced motion:** opacity unchanged; CSS reduced.

#### CMT-06 Title input (skipped state)
- **Where:** `CommitSheet.tsx:291-297`.
- **Trigger:** typing; skip.
- **Animates:** when skipped the input is disabled with `line-through`, instantly. There is no focus ring (`focus:outline-none`).
- **Transition:** none.
- **Exit:** —
- **Reduced motion:** n/a.

#### CMT-07 Commit button states
- **Where:** `CommitSheet.tsx:217-237`.
- **Trigger:** validity, busy, done.
- **Animates:**
  - Disabled (`!canSubmit || busy`): `opacity 0.4`, instant (not covered by `transition-colors`).
  - Done: bg `var(--ink) → #3f9c6d`.
  - Press: scale 0.96 (`.qb-press`).
  - Look: 44px tall, `rounded-[14px]`, 13.5px semibold white, `shadow-ink`.
- **Transition:** press: `.qb-press`, transform 140ms ease-out. The bg change to green is instant: `.qb-press` overrides `transition-colors` (see CMT-03).
- **Exit:** —
- **Reduced motion:** CSS reduced.

#### CMT-08 Commit button label swap
- **Where:** `CommitSheet.tsx:226-236` (`AnimatePresence mode="wait" initial={false}`).
- **Trigger:** `done` becomes true.
- **Animates:**
  - The idle label ("Save N to board", which becomes "Saving…" instantly while busy) exits `opacity → 0`.
  - Then the done label "✓ Added to board" enters: `opacity 0 → 1`, `scale 0.6 → 1`.
- **Transition:** idle: tween {duration 0.12s, easeInOut}, for enter and exit. Done: spring {duration 0.4, bounce 0.45} (very bouncy).
- **Stagger / sequencing:** wait mode means the done label starts after the 0.12s exit.
- **Exit:** the done label has no exit; the sheet closes 520ms later.
- **Reduced motion:** RM: scale snaps; opacity springs.

#### CMT-09 Submit sequence
- **Where:** `CommitSheet.tsx:100-141`.
- **Trigger:** click Save.
- **Animates (sequence):**
  1. busy: the label becomes "Saving…".
  2. Each non-skipped entry is added in turn; each success removes the entry from the tray, so the nudge count and tray rows update live in other windows.
  3. `reload()`.
  4. If n > 0: `sfx.save()`, `setDone(true)` (CMT-07 green and CMT-08 pop), and a green toast "{n} item(s) added to your board" with a Check icon (Toast is its own section).
  5. Wait **520ms**.
  6. `setCommitOpen(false)`, which runs the CMT-02 / CMT-01 exit.
  7. If n = 0: a rose toast with the first error message or "Couldn't add to board"; the sheet stays open.
- **Transition:** see the referenced entries.
- **Stagger / sequencing:** await chain plus `setTimeout(520)`.
- **Exit:** CMT-02.
- **Reduced motion:** see the referenced entries.

#### CMT-10 Auto-close / cancel cleanup
- **Where:** `CommitSheet.tsx:80-83`, `:143-146`.
- **Trigger:** the pending list drains while open and not busy (for example, cleared from the tray), or the sheet is cancelled.
- **Animates:** auto-close runs the normal exit (CMT-02). On cancel, `transient` entries (created by Clip "Save", TRY-62) are removed from the tray. If the tray is visible that triggers its row-exit animations (TRY-27).
- **Transition:** CMT-02.
- **Exit:** CMT-02.
- **Reduced motion:** —

#### CMT-11 Opening from the tray (cross-window hand-off)
- **Where:** `commands.rs:818-832` (`open_commit`), `AppShell.tsx:162-171` (`board:commit-tray`).
- **Trigger:** tray "Save … to board" (TRY-49) or Clip "Save" (TRY-62).
- **Animates (sequence):**
  1. Main window `unminimize()` (native genie or scale if it was minimized), `show()`, `set_focus()` (activates the app).
  2. The event carries `{ids, category}`.
  3. The tray is hidden instantly (no exit animation).
  4. The CommitSheet opens (CMT-01 / CMT-02), with the category pre-filled from the active lane name.
- **Transition:** native, then CMT-02.
- **Exit:** —
- **Reduced motion:** —

---

### Surprises: 3. Tray

1. **Instant hides skip the exit and break the next entrance.** `open_commit` (Save to board, Clip Save) and `tray_paste_image` call `tray.hide()` natively, without `setOpen(false)`. The next ⌥⇧Space emits `tray:open`, but `open` is already true, so the card appears instantly with no spring (TRY-04). Text paste does not hide the tray at all, while image paste does. Same gesture, different window outcome.
2. **Show/close race:** `show_tray` during the 180ms close window (TRY-08) sees `was_visible = true`, emits no `tray:open`, and the pending `hide_tray` then hides the window anyway.
3. **The in-app "Reduce motion" setting is ignored in the tray.** The tray uses `MotionConfig reducedMotion="user"`, and `data-reduce-motion` is set only on the main document. Only the OS setting reduces tray motion. CommitSheet's `useReducedMotion()` likewise reads only the OS, so with the in-app setting on and the OS off it takes the spring path and relies on MotionConfig "always" to snap the transforms (CMT-02).
4. **Hover reveal of row actions is probably defeated** (TRY-38). The actions span carries both framer `animate={{opacity: 1}}` (inline style) and the class `opacity-0 group-hover/row:opacity-100`. Inline `opacity: 1` wins, so the buttons are likely always visible. A rebuild must decide from a screenshot, not from the classes.
5. **No Ghost + Bounce in the tray.** Earlier design notes call the drag-out feel "locked to Ghost + Bounce (GhostFrame + GRAB_TRANSITION spring 560/13)". In code, `GRAB_TRANSITION` is `{duration: 0.18}` (`use-drag-out.ts:7`), `GhostFrame` does not exist in `src/`, and the tray's rows have no grab, dim or recoil state at all. Tray drags also pass `origin = null`, so the preview appears at the cursor rather than lifting off the row, while main-board drags can lift from source.
6. **Same component family, different feedback:**
   - TrayRow vs ClipRow: ClipRow has no check badge on paste success, no tile hover scale, no thumbnail fade, a 28px vs 36px tile, always-visible actions and no grab cursor.
   - LaneChip vs CatChip: LaneChip has a sliding `layoutId` pill; CatChip only cross-fades its colour.
   - Clipboard-off empty state vs LaneEmpty: no bob vs bob.
7. **Spring zoo.** 520/38/0.7 (rows), 520/38/1 (CommitRow), 520/36 (pills), 440/30 (panel), 460/30 (nudge), 500/30 (notice), 600/22 (select-all, nudge count), 600/24 (check glyph), 600/26 (chips), 600/18 (paste badge), 400/18 (tile hover), framer default 550/30 (most whileTaps), plus duration/bounce springs in CommitSheet (0.5/0.16, 0.4/0.45). Mount fades use 0.22s and 0.18s for otherwise identical bars.
8. **Dead or ineffective exits.** LaneMoveSelect's menu defines `exit` but is not inside `AnimatePresence`, so it never plays. The lane options and Env menus have no exit, and all three portal menus vanish instantly while the footer popovers (Move, Clear clips) animate out. The sub-bars (TRY-20 to TRY-22) and the Board footer also unmount instantly.
9. **Duration-only transitions default to easeInOut** (0.42, 0, 0.58, 1), not the app's ease-out: footer height, popovers, row exits, flash, CommitSheet overlay and idle label. This is easy to get wrong when porting.
10. **Flash timing is gated on the native paste.** The green flash starts only after `tray_paste` resolves, which is at least the 140ms settle (plus up to 400ms of activation polling, plus Touch ID for secrets). The paste sound plays on click, so audio leads the visual by at least 140ms. Because of `mode="wait"`, the check badge lags a further 0.3s.
11. **Notice has no key.** A replacement notice swaps its text in place with no animation, and each one starts an independent 3.2s timer guarded by object identity.
12. **Footer height animation** leaves `py-2` padding outside the tween, so there is an 8px jump at each end. The `mode === "tray"` guard sits outside its AnimatePresence, so entering Board mode removes the footer with no collapse.
13. **The window position is reset on every show**, including when the tray is already visible, so a user-dragged position (TRY-06) is not kept.
14. **Clipboard rows can silently fall off** at the 100-clip cap with no exit animation. The tray sees new clips about 250ms after capture because of the debounced cross-window sync.
15. **`.qb-press` silently cancels `transition-colors`** on the same element (CommitSheet close, skip and Save buttons). `.qb-press { transition: transform 140ms ease-out }` (`index.css:112`) is unlayered and comes after `@tailwind utilities` with equal specificity, so it wins. Press scale animates; hover and done colour changes, including the Save button turning green, are instant even though the markup asks for `transition-colors`. Match the instant behaviour.
16. **Lane delete has no confirmation, notice or undo,** unlike remove, move and clear, which all offer Undo.


---

## 4. Main board

Scope: `src/main.tsx`, `src/router.tsx`, `src/components/AppShell.tsx`, `Sidebar.tsx`, `src/routes/Home.tsx`, `ItemCard.tsx`, `ItemRow.tsx`,
`CategoryCard.tsx`, `FavoriteButton.tsx`, `MintFlight.tsx`, `Toast.tsx`, `Confetti.tsx`, `UpdateBanner.tsx`, `AccessibilityBanner.tsx`,
`Avatar.tsx`, `ShaderHeader.tsx`, `ShaderBaker.tsx`, `ShaderBakerCanvas.tsx`, `src/lib/cover.ts`, `src/lib/gradient-shader.ts`, `Combobox.tsx`,
`Select.tsx`, and `src/components/ui/{button,tooltip,dropdown-menu,switch,input,textarea,badge,label}.tsx`. Helpers these files use for motion
were also read and resolved: `CopyCheck.tsx`, `lib/use-copy.ts`, `lib/use-drag-out.ts`, `lib/drag.ts`, `lib/confidential-errors.ts`.

### Conventions used in this section (all verified in node_modules)

- **Spring ζ** is the damping ratio `damping / (2·sqrt(stiffness·mass))`; overshoot ≈ `exp(-ζπ/sqrt(1-ζ²))`. Mass is 1 unless stated.
- **A framer transition with `duration` but no `ease`** resolves to tween + `ease: "easeOut"`, which is framer's `cubic-bezier(0, 0, 0.58, 1)`
  (motion-dom `animation/interfaces/motion-value.mjs:26`, motion-utils `easing/ease.mjs:4`). It does NOT fall back to the default-transition table.
- **Framer named eases:** `"easeOut"` = cubic-bezier(0,0,0.58,1); `"easeInOut"` = cubic-bezier(0.42,0,0.58,1).
- **Keyframe arrays with one `ease`:** the same ease is applied to every segment; with no `times`, keyframes are spaced evenly.
- **Framer reduced motion, exact behaviour:** when a VisualElement has `shouldReduceMotion`, every key in `positionalKeys` jumps instantly
  (`type: false`): `width, height, top, left, right, bottom` + all transforms (`x, y, z, translateX/Y/Z, scale, scaleX/Y, rotate, rotateX/Y/Z,
  skew*, transformPerspective`) (motion-dom `visual-element-target.mjs:84-87`, `keys-position.mjs`). Layout / layoutId animations are also
  instant (`create-projection-node.mjs:330-334`). Opacity, filter and colours still animate. `shouldReduceMotion` is fixed **when the element
  mounts** (`VisualElement.mjs:206-216`), so toggling the setting only affects elements mounted afterwards.
- **`useReducedMotion()`** (used by Sidebar, CategoryCard, ItemCard, FavoriteButton, use-copy) reads the **OS** `prefers-reduced-motion` only,
  captured once in `useState` at mount (framer-motion `use-reduced-motion.mjs:36`). It ignores the in-app Settings "Reduce motion" toggle.
- **`useSpring`/motion values are never affected by `MotionConfig reducedMotion`** (framer `use-follow-value.mjs`).
- **CSS reduce motion:** `[data-reduce-motion="true"] *` (app toggle) and `@media (prefers-reduced-motion: reduce) *` (OS) set
  `animation-duration` and `transition-duration` to `0.01ms !important` (`src/index.css:229-245`); the app toggle also forces
  `animation-iteration-count: 1`. These `!important` rules beat inline `style.transition` too (slot-text, etc).
- **Cascade gotcha used below:** `src/index.css` declares `@tailwind utilities` at line 3 and the unlayered `.qb-press { transition: transform
  var(--dur-quick) var(--ease-out) }` at line 112. Same specificity, later wins, so on any element that has `qb-press` **plus** a Tailwind
  `transition-opacity` / `transition-colors` / `duration-*` class, the `.qb-press` shorthand resets `transition-property` to `transform` and
  `transition-duration` to 140ms. The opacity/colour change is then **instant**. Entries below mark this as "(killed by .qb-press)".
- Tailwind `transition-colors` / `transition-opacity` / `transition-transform` with no `ease-*` use Tailwind's default curve
  `cubic-bezier(0.4, 0, 0.2, 1)` (the config only adds `ease-out` / `ease-in-out` / `ease-drawer`; it does not change DEFAULT).
- tailwindcss-animate 1.0.7 `.animate-in` / `.animate-out` set only `animation-name` + `animation-duration: 150ms`; no timing function, so
  the CSS initial `ease` = cubic-bezier(0.25, 0.1, 0.25, 1). `slide-in-from-top-2` etc = 0.5rem = 8px.

---

### App-global providers and wiring (GLB)

#### GLB-01 Provider stack and reduced-motion wiring
- **Where:** `src/main.tsx:22-38`; `src/components/AppShell.tsx:70-74` (dataset), `AppShell.tsx:191` (`<MotionConfig>`)
- **Trigger:** app boot; `settings.reduceMotion` / `settings.density` change.
- **Animates:** nothing by itself. Sets `<html data-reduce-motion="true|false">` and `data-density`. Wraps the routed UI in
  `<MotionConfig reducedMotion={settings.reduceMotion ? "always" : "user"}>`.
- **Transition:** n/a
- **Stagger / sequencing:** provider order, outermost first: `ItemsProvider > ToastProvider > ConfettiProvider > MintFlightProvider >
  ShaderBakerProvider > ConfirmProvider > RouterProvider(AppShell)`. `React.StrictMode` is on.
- **Exit:** n/a
- **Reduced motion:** The `MotionConfig` sits inside AppShell, **below** the Toast, Confetti, MintFlight and ShaderBaker providers. Toasts and
  confetti are rendered by those providers through `createPortal(document.body)`, so they get framer's default context
  `reducedMotion: "never"` (framer `MotionConfigContext.mjs:7-11`). Neither the app toggle nor OS reduce-motion affects their framer
  animations; only CSS rules apply. See GLB-02..07.
- **Notes:** `router.tsx` defines `/` (Home) and `/settings` under root `AppShell`. The router has no transition config; the route crossfade is
  BRD-01.

#### GLB-02 Toast enter
- **Where:** `src/components/Toast.tsx:38-49` (`ToastProvider`, pill per toast, portal to body)
- **Trigger:** any `toast({message, icon, tone})` call. On the board: copy (BRD-49), pin/unpin (BRD-52), milestone (GLB-07), Touch ID failure.
- **Animates:** `opacity: 0 → 1`, `y: 22px → 0`, `scale: 0.9 → 1`, `filter: blur(4px) → blur(0px)`
- **Transition:** spring {stiffness 420, damping 30, mass 1} on every property, opacity and filter included (ζ≈0.73, ≈3% overshoot)
- **Stagger / sequencing:** none
- **Exit:** see GLB-03
- **Reduced motion:** no effect (outside MotionConfig, GLB-01). Full spring always plays.
- **Notes:** Visuals: container `fixed inset-x-0 bottom-5` (20px), `z-[150]`, `flex-col items-center gap-2`, `pointer-events-none`. Pill
  `rounded-full border-black/6% bg-white px-4 py-2`, 12.5px semibold ink text, `shadow-modal`. Icon colour by tone: default `#52525b`,
  gold `#c39a31`, green `#3f9c6d`, rose `#c25b73` (`Toast.tsx:14-19`).

#### GLB-03 Toast exit, auto-dismiss and cap
- **Where:** `src/components/Toast.tsx:25-29`, `:43`
- **Trigger:** 2200ms after that toast's push (`setTimeout`, per toast, never paused on hover); or a 4th toast arrives.
- **Animates (exit):** `opacity → 0`, `y → 10px`, `scale → 0.92`, `filter → blur(2px)`
- **Transition:** spring {420, 30} (same as enter)
- **Stagger / sequencing:** at most 3 toasts: `setToasts(ts => [...ts.slice(-2), new])`. Pushing a 4th removes the oldest immediately, so it
  starts its exit animation.
- **Exit:** `AnimatePresence` default mode (`sync`, not popLayout). The exiting toast keeps its slot until its spring settles, then siblings
  reflow (GLB-04).
- **Reduced motion:** none (outside MotionConfig).

#### GLB-04 Toast stacking reflow
- **Where:** `src/components/Toast.tsx:40` (`layout` on each toast)
- **Trigger:** a toast is added or finishes exiting.
- **Animates:** layout position (FLIP translate) of the remaining toasts. Newest is at the bottom, older ones are pushed up by pill height + 8px gap.
- **Transition:** layout uses the element's `transition`: spring {420, 30}
- **Exit:** n/a
- **Reduced motion:** none.

#### GLB-05 Copy-failure toast icon shake
- **Where:** `src/lib/confidential-errors.ts:37-57` (`authFailIcon`), used by `src/lib/use-copy.ts:48`
- **Trigger:** Copy from a row (BRD-48) fails Touch ID for a reason other than a user cancel. A user cancel shows nothing.
- **Animates:** Fingerprint glyph (14px, stroke 2.4) `x: [0, -2.5, 2.5, -2, 2, 0]` px, once on mount. Rose toast "Couldn't unlock. Try again".
- **Transition:** tween 0.4s, ease `"easeInOut"` per segment, 6 evenly spaced keyframes
- **Exit:** removed with the toast
- **Reduced motion:** OS reduce-motion (`useReducedMotion` in use-copy) renders a still glyph. The app toggle does not stop the shake (toast is
  outside MotionConfig).

#### GLB-06 Confetti burst
- **Where:** `src/components/Confetti.tsx:14-74` (`ConfettiProvider`, `Burst`)
- **Trigger:** `fire(x, y)` in viewport px. Callers in this section: pin (BRD-52), milestone (GLB-07). Others: Onboarding, WelcomeOverlay,
  NewItemSheet.
- **Animates:** 28 particles (`COUNT`) per burst. For particle `i` (0..27):
  - `angle = (i/28)·2π + (i % 4)·0.22` rad; `speed = 64 + (i % 6)·24` px
  - `dx = cos(angle)·speed`; `up = sin(angle)·speed − 26`
  - `x: 0 → dx`; `y: [0, up, up + 190]`; `opacity: [1, 1, 0]`; `rotate: 0 → spin` deg, with `spin = (i odd ? +1 : −1)·(200 + (i % 4)·80)`
  - size `5 + (i % 3)·2` px (5/7/9); even i = square (`border-radius: 1px`), odd i = circle
  - colour `COLORS[i % 7]` = `#e0a93f, #cf8a63, #d98aa8, #b08ad9, #6aa0d9, #5fae84, #e6c75a`
  - placed with `left: x; top: y` (the particle's top-left corner sits on the fire point; not centred)
- **Transition:** tween duration 1.15s, ease `cubic-bezier(0.2, 0.7, 0.4, 1)` (per segment), `times: [0, 0.35, 1]`. `x` and `rotate` have only
  2 keyframes, so `times` is ignored for them (length mismatch → default offsets) and they run linearly in time over the full 1.15s with the
  same ease. `y` and `opacity` use the times: the rise/fall apex is at 0.4025s, then +190px fall and fade-out to 1.15s.
- **Stagger / sequencing:** none within a burst. Bursts are independent.
- **Exit:** burst is removed by `setTimeout` 1300ms after `fire`. There is no exit animation; particles are already at opacity 0.
- **Reduced motion:** outside MotionConfig, so the **full motion always plays**. Callers must gate it themselves; FavoriteButton gates on OS
  only, AppShell milestone doesn't gate at all.
- **Notes:** layer `fixed inset-0 z-[400] overflow-hidden pointer-events-none`. Particles are not cleaned up per particle; the whole burst
  unmounts at 1300ms.

#### GLB-07 Milestone celebration
- **Where:** `src/components/AppShell.tsx:76-88`
- **Trigger:** `items.length` increases from a previous count > 0 to exactly 5, 10, 25, 50, 100 or 250.
- **Animates:** three confetti bursts (GLB-06) and a gold toast `"{n} items — your board is thriving!"` with Sparkles icon (14px, stroke 2.2).
- **Stagger / sequencing:** t=0: `fire(0.12·W, H)` and `fire(0.88·W, H)` (bottom edge corners). t=+180ms: `fire(0.5·W, 0.6·H)`. Toast at t=0.
- **Exit:** see GLB-03 / GLB-06.
- **Reduced motion:** not gated. Confetti and toast motion play in full.

#### GLB-08 Mint mark (new-row highlight timer)
- **Where:** `src/components/MintFlight.tsx:14-29`
- **Trigger:** `mint(id)` from NewItemSheet after a save (`NewItemSheet.tsx:133`, only when OS reduce-motion is off).
- **Animates:** nothing itself. It sets `mintedId` and clears it after **1500ms** (restarted on each mint). The visual is BRD-55.
- **Notes:** the name is historical. The comment confirms no card "flight" exists any more.

#### GLB-09 Shader bake → cover swap (folder cards, avatar)
- **Where:** `src/components/ShaderBaker.tsx:54-150`, `ShaderBakerCanvas.tsx:10-44`; consumers `CategoryCard.tsx:33-45`, `Avatar.tsx:14-24`
- **Trigger:** a folder card or avatar mounts with no custom cover/photo and its key (`"{category}|{tint}"` / `"avatar|{tint}"`) is not cached.
- **Animates:** the card's inline `background` switches **instantly** from the synchronous flow-shader cover (GLB-10) to the baked
  ShaderGradient PNG (`url(...) center / cover no-repeat`). There is no fade and no transition on `background`.
- **Transition:** none. Timing of the swap: jobs run serially. First job: dynamic import of the GL chunk, then mount the offscreen
  360×252 canvas and wait 3 rAF frames. Each job: set colours/uTime, wait **11 rAF frames** (~183ms at 60Hz), `toDataURL`. So folder `n` swaps
  ≈ import + (3 + 11·n) frames after its first request. After 3 blank captures the baker disables itself for the session and every card keeps
  its CSS/flow cover.
- **Notes:** The baked image is **static**: `animate="off"`, frozen `uTime = 8 + (hash(key) % 1000)/1000·26` (`ShaderBaker.tsx:11-15`).
  Parameters: `type plane, uSpeed 0.4, uStrength 3.6, uDensity 1.3, uFrequency 5.5, uAmplitude 1, brightness 1.25, cAzimuthAngle 180,
  cPolarAngle 90, cDistance 3.6, cameraZoom 1, position (-1.4,0,0), rotation (0,10,50), reflection 0.1, envPreset city, lightType 3d,
  grain off`. Colours come from `coverColors()` (`cover.ts:48-62`): three hex values at hue positions 0.12/0.5/0.86 of the tint range, sat
  `min(54, sat·1.02)` (×1, ×0.88, ×0.72), lightness 71/81/90. The cache is in memory, so the swap happens again on **every launch** and on
  first render after a tint change. The offscreen host is `position:fixed; left/top:-99999; opacity:0`.

#### GLB-10 Flow-shader cover (synchronous base layer)
- **Where:** `src/lib/cover.ts:87-136` (`coverGradient`), `src/lib/gradient-shader.ts:130-150` (`bakeCover`)
- **Trigger:** first render of any folder card / avatar (and unused ItemCard) without a photo.
- **Animates:** nothing. A custom WebGL fbm domain-warp fragment shader is rendered once, synchronously, to a 320×224 PNG and cached per
  `seed|tint`. The cover is fully static: no drift, no fade-in, no uTime. If WebGL is missing, a 5-layer CSS radial/linear mesh string is used
  (also static).
- **Notes:** this is what shows from the very first frame. GLB-09 then replaces it.

#### GLB-11 ShaderHeader (live animated gradient in modal headers)
- **Where:** `src/components/ShaderHeader.tsx:20-54`. Lazy-mounted by NewItemSheet, NewEnvironmentModal and FolderEditor (those surfaces are
  covered elsewhere).
- **Trigger:** the modal mounts and its lazy chunk resolves.
- **Animates:** continuously animated ShaderGradient plane (`animate="on"`, `uSpeed 0.2`). Other params match GLB-09 except uSpeed. Before
  the chunk loads, `Suspense fallback={null}` shows the CSS/baked cover underneath. The canvas then **pops in with no fade**.
- **Transition:** the shader's internal clock. Nothing is framer- or CSS-driven.
- **Reduced motion:** not gated. It animates under both OS and app reduce-motion.
- **Notes:** `GLBoundary` renders nothing on a GL error. Unverified: ShaderGradient's camera-controls use `enableTransition` (default true,
  `smoothTime 0.25`), so a brief camera settle on mount is possible.

---

### Shell (AppShell, banners)

#### BRD-01 Route crossfade (Home ↔ Settings)
- **Where:** `src/components/AppShell.tsx:201-213` (`AnimatePresence mode="wait"`, `motion.div key={pathname}` wrapping `<Outlet/>`)
- **Trigger:** route change via a sidebar nav row or the Settings link.
- **Animates:** enter `opacity: 0 → 1`, `filter: blur(6px) → blur(0.01px)`. Exit `opacity → 0`, `filter → blur(6px)`. `will-change: opacity, filter`.
- **Transition:** tween 0.24s, ease `cubic-bezier(0.23, 1, 0.32, 1)`
- **Stagger / sequencing:** `mode="wait"`: the old route fully exits (240ms), then the new one enters (240ms). That is 480ms total, with an
  empty main card in between.
- **Exit:** as above
- **Reduced motion:** no positional props, so the opacity/blur fade plays under both OS and app reduce-motion.
- **Notes:** the end value is `blur(0.01px)`, not `blur(0px)`, deliberately keeping a filter layer. Other blurs in this section end at `blur(0px)`.

#### BRD-02 Accessibility banner in/out
- **Where:** `src/components/AccessibilityBanner.tsx:47-72`; polling `:11-40`
- **Trigger:** shows when `accessibility_trusted` returns false. It starts optimistic (`granted=true`), so nothing flashes before the first
  check. While not granted it polls every **2500ms**. It hides itself when permission is granted, or on dismiss.
- **Animates:** enter `opacity 0→1`, `y −16px→0`, `scale 0.96→1`. Exit `opacity→0`, `y→−12px`, `scale→0.97`.
- **Transition:** spring {stiffness 460, damping 30} (ζ≈0.70, ≈4.6% overshoot)
- **Exit:** `AnimatePresence` (sync)
- **Reduced motion:** inside MotionConfig. Under app toggle or OS, `y`/`scale` jump; the opacity spring still plays.
- **Notes:** pill `absolute left-1/2 top-3 z-50 -translate-x-1/2`, amber `#fdf4e1` bg / `#e7c684` border, Zap icon `#b07d18`, text
  `#7a5a14`. See Surprises: framer's inline transform overrides the Tailwind `-translate-x-1/2`.

#### BRD-03 Accessibility banner buttons
- **Where:** `AccessibilityBanner.tsx:59-69`
- **Trigger:** press / hover
- **Animates:** "Open Settings" ink pill: `whileTap scale 0.96`, no hover change. Dismiss X (28px circle): `whileTap scale 0.9`, and on hover
  `bg transparent → black/5%`.
- **Transition:** tap: framer default for scale, spring {550, 30} (ζ≈0.64). Hover bg: Tailwind `transition-colors` 150ms cubic-bezier(0.4,0,0.2,1).
- **Reduced motion:** tap scale is instant under MotionConfig; the bg fade is 0.01ms under CSS reduce.

#### BRD-04 Update banner in/out
- **Where:** `src/components/UpdateBanner.tsx:20-69`
- **Trigger:** updater status becomes `available` / `downloading` / `ready` / `restart_required`, after the silent launch check
  (`AppShell.tsx:93-95`). Hidden on dismiss, or when status returns to idle/error.
- **Animates / Transition / Exit / Reduced motion:** identical to BRD-02: enter `opacity 0→1, y −16→0, scale 0.96→1`, exit
  `opacity 0, y −12, scale 0.97`, spring {460, 30}.
- **Notes:** green pill `#eef7f1` / border `#bcd8c6`, ArrowUpCircle `#3f7a57`, text `#2f5c43`. The label swaps instantly between "Version X is
  ready", "Updating to X… N%", "Restarting into the new version…" and "Update installed — quit & reopen to finish". It uses the same
  `absolute top-3 left-1/2` slot as BRD-02, so the two overlap if both show.

#### BRD-05 Update download progress fill
- **Where:** `UpdateBanner.tsx:30-35`
- **Trigger:** each download progress event while `downloading` / `ready`.
- **Animates:** `width: 0 → {round(progress·100)}%` (the bar behind the content, `bg-[#5fae84]/18`). Goes back to 0 when not busy.
- **Transition:** tween 0.3s, `"easeOut"` = cubic-bezier(0,0,0.58,1)
- **Reduced motion:** `width` is positional, so it jumps under MotionConfig reduce.

#### BRD-06 Update banner buttons
- **Where:** `UpdateBanner.tsx:46-66`
- **Animates:** "Install & restart" (only when `available`): `whileTap scale 0.96`. Dismiss X (hidden while busy): `whileTap scale 0.9`, plus
  hover bg `black/5%` (`transition-colors` 150ms).
- **Transition:** framer default scale spring {550, 30}
- **Reduced motion:** as BRD-03.

---

### Sidebar

#### BRD-07 "New item" magnetic pull
- **Where:** `src/components/Sidebar.tsx:31-45`, `:86-98` (`motion.button`, `style={{x: newX, y: newY}}`)
- **Trigger:** mouse move over the button; mouse leave.
- **Animates:** target `x = (cursorX − centerX)·0.2`, `y = (cursorY − centerY)·0.32` px. On leave both targets go to 0.
- **Transition:** `useSpring` {stiffness 300, damping 18, mass 1} (ζ≈0.52, ≈15% overshoot, so it wobbles back on leave)
- **Reduced motion:** `onNewMove` returns early only for **OS** reduce-motion. The app toggle doesn't stop it (useSpring ignores MotionConfig).

#### BRD-08 "New item" press
- **Where:** `Sidebar.tsx:91`
- **Animates:** `whileTap scale: 1 → 0.96 → 1` (composes with the magnetic x/y)
- **Transition:** no `transition` prop, so framer default scale spring {550, 30, restSpeed 10}
- **Reduced motion:** instant under MotionConfig reduce.
- **Notes:** ink button `h-36px rounded-11px`, `shadow-ink`, `⌘N` chip `bg-white/10 opacity-80`. No hover colour change.

#### BRD-09 "New item" sheen sweep
- **Where:** `Sidebar.tsx:93` (`qb-shine`; CSS in index.css, global section)
- **Trigger:** hover in / out
- **Animates:** `::after` gradient band `translateX(-130%) → 130%` on hover, and back on leave
- **Transition:** CSS transform 0.7s cubic-bezier(0.23,1,0.32,1), both directions
- **Reduced motion:** OS: `::after` hidden. App toggle: 0.01ms, so it jumps.

#### BRD-10 "Quick find" row hover / press
- **Where:** `Sidebar.tsx:99-107`
- **Animates:** hover `bg transparent → black/4%` (**instant**: no transition class, and `.qb-press` only transitions transform).
  Press `scale 0.96` via `.qb-press` (140ms cubic-bezier(0.23,1,0.32,1)).
- **Reduced motion:** OS: `.qb-press` has no transition and no active scale. App toggle: 0.01ms.

#### BRD-11 Nav row hover / press / active text
- **Where:** `Sidebar.tsx:196-232` (`NavRow`, used for Home, Favorites, All environments, each env); Settings `Link` `:115-127`
- **Trigger:** hover, press, active state change
- **Animates:** inactive hover `bg → black/4%` (instant). Active: text weight `medium → semibold` and colour `#54545c → var(--ink)`; icon
  `#84848c → ink` (all instant). Press `.qb-press` scale 0.96 / 140ms.
- **Reduced motion:** as BRD-10.
- **Notes:** "Home" is active when on `/` with no favorites filter and no folder open. "Favorites" is active when `pinnedOnly`.
  "All environments" / env rows are active by `activeEnvironment`.

#### BRD-12 Active pill slide (top nav group, layoutId "sb-nav")
- **Where:** `Sidebar.tsx:216-222` (NavRow), `:122-124` (Settings link); bg `#e8e8ec`, `rounded-9px`, `absolute inset-0`
- **Trigger:** active row changes among Home / Favorites / Settings.
- **Animates:** shared-layout move and resize of the pill from the old row to the new row.
- **Transition:** spring {stiffness 420, damping 34} (ζ≈0.83, ≈1% overshoot)
- **Exit:** no AnimatePresence. If no row in the group is active (e.g. a folder is open, so `categoryFilter` is set), the pill unmounts instantly.
- **Reduced motion:** layout animation is instant under MotionConfig reduce.
- **Notes:** opening a folder clears the Home highlight with no animation. When Home is re-activated, framer may animate the pill from its last
  snapshot. Record this to confirm.

#### BRD-13 Active pill slide (environment group, layoutId "sb-env")
- **Where:** `Sidebar.tsx:157`, `:242` (`pillId="sb-env"`)
- **Trigger:** choosing a different environment (BRD-39).
- **Animates / Transition / Reduced motion:** as BRD-12, spring {420, 34}. It is an independent pill, so an env pill and a nav pill can both show.
- **Notes:** the env pill is hidden whenever the route isn't `/` (`active={onHome && …}`).

#### BRD-14 Sidebar count badges (slot-text roll)
- **Where:** `Sidebar.tsx:225-229` (`<SlotText text={String(badge)} />` in a `h-20px min-w-22px rounded-7px bg-#e9e9ee` chip, 11px tabular)
- **Trigger:** Favorites count (`favCount`), All environments (`items.length`), per-env counts change.
- **Animates:** slot-text roll, see BRD-22 for the exact spec.
- **Exit:** a badge whose value becomes 0 is `undefined`, so the **whole chip unmounts instantly**. Going 0→1 mounts it instantly with no roll.
  The chip width snaps when the digit count changes; only the inner cells ease width.
- **Reduced motion:** CSS reduce forces the roll transitions to 0.01ms, so each glyph swaps at its timer offset (≤ ~200ms).

#### BRD-15 "Environments" chevron rotate
- **Where:** `Sidebar.tsx:136`
- **Trigger:** click the "Environments" header (toggles `envOpen`, default open)
- **Animates:** ChevronDown `rotate 0 ↔ −90deg`
- **Transition:** CSS `transition-transform duration-200` = 200ms cubic-bezier(0.4,0,0.2,1)
- **Notes:** the header button also has `.qb-press` (scale 0.96). The chevron is a child, so its own transition isn't overridden.

#### BRD-16 Environment list collapse / expand
- **Where:** `Sidebar.tsx:147-172`
- **Trigger:** same as BRD-15
- **Animates:** `height: 0 ↔ auto`, `opacity: 0 ↔ 1` (`overflow-hidden`)
- **Transition:** tween 0.26s, ease cubic-bezier(0.23,1,0.32,1), both directions
- **Exit:** `AnimatePresence initial={false}` (no animation on first paint)
- **Reduced motion:** `height` is positional, so it snaps; opacity still fades 0.26s.

#### BRD-17 "New environment" (+) button
- **Where:** `Sidebar.tsx:138-145` (19×19, rounded 6px)
- **Animates:** hover `bg → black/6%`, icon `fainter → ink` (instant). Press `.qb-press` 0.96.

#### BRD-18 Environment row "Manage" (…) reveal
- **Where:** `Sidebar.tsx:245-252` (22×22 chip, `bg #e8e8ec`, `absolute right-1.5 top-1/2 -translate-y-1/2`)
- **Trigger:** hover the env row (`group/env`)
- **Animates:** `opacity 0 → 1`. Hover text `#84848c → ink`.
- **Transition:** intended `transition-opacity` 150ms, but **killed by .qb-press**, so the opacity change is instant
- **Notes:** on press, `.qb-press:active { transform: scale(0.96) }` (specificity 0,2,0) replaces Tailwind's `-translate-y-1/2` transform.
  While held, the chip **drops ~11px** (half its height) and shrinks. The transition is transform 140ms, so it slides down and back up.

#### BRD-19 Profile card
- **Where:** `Sidebar.tsx:175-188`; `Avatar.tsx:10-33`
- **Animates:** hover `bg white → #fafafc` (instant); press `.qb-press` 0.96. The avatar background swaps instantly from the flow cover to the
  ShaderGradient bake (GLB-09). A photo avatar is static.

---

### Home header

#### BRD-20 Back button reveal (folder open)
- **Where:** `src/routes/Home.tsx:138-154`
- **Trigger:** `categoryFilter` set (folder opened) or cleared (click the back arrow)
- **Animates:** `opacity 0 → 1`, `width 0 → 28px` (`overflow-hidden`); exit reverses to 0 / 0. The title slides right as the width grows.
- **Transition:** tween 0.24s, cubic-bezier(0.23,1,0.32,1)
- **Exit:** `AnimatePresence initial={false}`
- **Reduced motion:** `width` is positional, so it snaps; opacity fades.
- **Notes:** hover `bg → black/6%` instant; `.qb-press` 0.96 (no framer transform on this element, so the press works).

#### BRD-21 Title swap (greeting / folder name / "Favorites")
- **Where:** `Home.tsx:155-168` (`AnimatePresence mode="wait"`, `motion.span key={title}`)
- **Trigger:** title changes: `pinnedOnly ? "Favorites" : categoryFilter ?? greeting()`
- **Animates:** enter `opacity 0→1`, `filter blur(5px)→blur(0px)`; exit reverse
- **Transition:** tween 0.24s, cubic-bezier(0.23,1,0.32,1)
- **Stagger / sequencing:** `mode="wait"`: exit 240ms, then enter 240ms (480ms)
- **Reduced motion:** plays (opacity and filter only).
- **Notes:** greeting thresholds: <5 "Good night", <12 "Good morning", <18 "Good afternoon", else "Good evening". It is computed per render,
  so it can change (with this animation) on any re-render after the hour boundary.

#### BRD-22 Subtitle item count (slot-text roll) — canonical slot-text spec
- **Where:** `Home.tsx:170-174` (`{env ?? "All environments"} · <SlotText text={String(visible.length)} /> thing(s)`), 11.5px faint, tabular
- **Trigger:** `visible.length` changes (filter, search, env switch, add/delete). The env name and "thing/things" swap instantly.
- **Animates (slot-text 0.3.1, `node_modules/slot-text/dist/slotText.js`):** The React wrapper (`dist/react.js:12-33`) builds the DOM on mount
  with no animation and calls `animateSlotText(el, text, undefined)` on every later `text` change. With no options passed, the DEFAULTS
  apply (`slotText.js:14-24`): `direction "down", stagger 45ms, duration 300ms, exitOffset 50ms, easing cubic-bezier(0.34, 1.56, 0.64, 1),
  bounce 0.6, skipUnchanged true, interrupt true`, no colour.
  - Each character is a `.char-slot` (`overflow-y: clip`, `line-height 1.3`, `vertical-align: bottom`) holding an invisible sizer and an
    absolute `.char-face`. Unchanged characters at the same index don't move.
  - For each changed index `i`: `H = ceil(cell height)`. The old face goes `translateY(0) → translateY(+H) rotate(−tilt)`. The new face starts
    at `translateY(−H) rotate(tilt)` and goes to `translateY(0) rotate(0)`. Direction is always "down", even when the count decreases.
  - `wobble(i,s) = frac(sin((i+1)·12.9898 + s·78.233)·43758.5453)·2 − 1`
  - duration `d = round(300 · (tail ? 0.75 : 1) · (1 + 0.27·wobble(i,1)))`
  - start `base = round(staggerIndex · 45 · (1 + 0.15·wobble(i,2)))`, with `staggerIndex = i`, or for tail cells (rolling to empty)
    `toLen·0.5 + (i − toLen)·0.25`
  - `tilt = 3·wobble(i,3)` deg
  - The old face starts at `base`; the new face starts at `base + 50ms`. Both use `transform {d}ms cubic-bezier(0.34,1.56,0.64,1)`.
  - Resolved values for the first indexes: i=0: d 339ms, base 0, in at 50ms, tilt −0.48°. i=1: d 310, base 43, in at 93, tilt −1.22°.
    i=2: d 293, base 86, in at 136, tilt +2.42°. i=3: d 263, base 153, in at 203, tilt +0.71°. Tail durations: 254 / 233 / 220 / 197ms.
  - Cell width (when the glyph width changes) eases `width` with cubic-bezier(0.2, 0, 0, 1). Glyph→glyph: delay `base`, duration `d`.
    Empty→glyph (a new digit, e.g. 9→10): duration `max(140, 0.45·d)`. Glyph→empty (e.g. 10→9): delay `base + 0.55·d`, duration
    `max(140, 0.6·d)`. `is-resizing` clips x while it resizes.
  - A safety rebuild snaps to a clean DOM at `max(base + 50 + d, width end) + 80ms`. A single digit change (i=0) therefore settles at 469ms.
  - `interrupt: true`: a new value mid-roll snaps the running roll to its target, then starts fresh.
- **Transition:** CSS transitions set inline by the library (above)
- **Reduced motion:** the library has no reduced-motion check. CSS reduce rules force `transition-duration: 0.01ms !important`, so glyphs swap
  instantly at their `setTimeout` offsets (≤ ~200ms staggered steps).

#### BRD-23 Search field
- **Where:** `Home.tsx:177-186`
- **Animates:** nothing. There is no focus ring or border change (`outline-none`, no focus-within styles); only the caret shows focus. Typing
  filters the list (BRD-33) and the count rolls (BRD-22).

#### BRD-24 Type-filter trigger
- **Where:** `Home.tsx:189-198`
- **Animates:** hover `bg white → black/2%` (instant); press `.qb-press` 0.96. The label swaps instantly ("All types" / "Notes" / …).

#### BRD-25 Type-filter dropdown open / close
- **Where:** `Home.tsx:199-225` (Radix `DropdownMenu.Content`, `align="end"`, `sideOffset 6`, `min-w-176px`, `rounded-12px`, `shadow-pop`)
- **Trigger:** click the trigger / select an item / Esc / outside click
- **Animates:** open `opacity 0→1` + `scale 0.95→1` (`data-[state=open]:animate-in fade-in-0 zoom-in-95`). Close `opacity→0` + `scale→0.95`
  (`animate-out fade-out-0 zoom-out-95`). There are no side slide classes here (unlike UI-03). Transform origin =
  `var(--radix-dropdown-menu-content-transform-origin)` (the trigger corner).
- **Transition:** CSS keyframes 150ms, timing `ease` (CSS default)
- **Exit:** Radix Presence keeps it mounted until `animationend`.
- **Reduced motion:** 0.01ms under CSS reduce.

#### BRD-26 Type-filter items
- **Where:** `Home.tsx:210-221`
- **Animates:** inactive items: keyboard/pointer highlight `bg → black/4%` with `transition-colors` 150ms cubic-bezier(0.4,0,0.2,1). The active
  item is semibold ink with a Check icon (14px) and no highlight bg.

#### BRD-27 Tray button hover lift / press
- **Where:** `Home.tsx:305-335`
- **Animates:** `whileHover` variant `y: 0 → −1px`; `whileTap scale: 0.96`; hover `bg → black/2%` (instant)
- **Transition:** spring {stiffness 460, damping 30} (ζ≈0.70) for both y and scale
- **Reduced motion:** y/scale instant under MotionConfig reduce.

#### BRD-28 Tray first-run pulse dot (enter / exit)
- **Where:** `Home.tsx:291-303`, `:320-334`
- **Trigger:** shown when `localStorage.qb_tray_seen_v1` is unset; removed on the first click of the Tray button.
- **Animates:** 12×12 container at `-right-1 -top-1`: enter `scale 0→1, opacity 0→1`; exit `scale→0, opacity→0`. Inner 6px ink dot.
- **Transition:** spring {stiffness 500, damping 20} (ζ≈0.45, ≈21% overshoot, so the scale pops to ~1.2)
- **Exit:** AnimatePresence (sync)
- **Reduced motion:** scale instant; the opacity spring plays.
- **Notes:** the enter animation plays on mount, i.e. on every Home mount while unseen. `AnimatePresence` has default `initial`.

#### BRD-29 Tray pulse ping halo
- **Where:** `Home.tsx:330` (`motion-safe:animate-ping`, `bg ink/25%`, full 12px circle)
- **Animates:** Tailwind `ping`: keyframes `75%, 100% { transform: scale(2); opacity: 0 }`, 1s cubic-bezier(0,0,0.2,1) infinite
- **Reduced motion:** OS: `motion-safe:` drops the animation (a static 25% ink disc). App toggle: duration 0.01ms and iteration 1, so it ends
  instantly and shows the same static disc.

---

### Board content (Home body)

#### BRD-30 View zoom transition (folder in/out, Home ↔ Favorites)
- **Where:** `Home.tsx:232-255` (`AnimatePresence mode="popLayout" initial={false}`, `motion.div key = categoryFilter ?? (pinnedOnly ? "favorites" : "home")`)
- **Trigger:** opening a folder (click a CategoryCard), the back button, the sidebar Home/Favorites rows.
- **Animates:** entering view: `opacity 0→1`, `filter blur(18px)→blur(0px)`, `scale` from **0.56** if it is a folder view, or from **1.1** for
  home/favorites, to 1. Exiting view: to `opacity 0`, `blur(18px)`, and `scale 0.56` if it was a folder view, else `scale 1.1`. Exiting
  children keep their last-rendered props. So:
  - **Open folder:** the home view swells to 1.1 and blurs out (origin `center 28%`). At the same time the folder view grows from 0.56 out of
    the clicked card's centre (BRD-31).
  - **Back from folder:** the folder view shrinks to 0.56 back into the card point. Home settles from 1.1 → 1.
  - **Home ↔ Favorites:** both use the 1.1 variant: the old view swells and blurs out while the new one settles from 1.1.
- **Transition:** tween 0.4s, ease cubic-bezier(0.23,1,0.32,1), all properties
- **Stagger / sequencing:** popLayout: the exiting view is taken out of flow (absolute) at once, so enter and exit run **simultaneously**,
  overlapped.
- **Reduced motion:** scale snaps; the opacity + 18px blur crossfade still runs 0.4s.
- **Notes:** the scroll position of `.qb-scroll` is not reset; the new view appears at the current scrollTop. An environment switch does NOT
  change the key (BRD-39).

#### BRD-31 Folder zoom origin
- **Where:** `Home.tsx:101-110` (`pickFolder`), `:236`
- **Trigger:** clicking a folder card
- **Animates:** sets the `transform-origin` of the folder view to the clicked card's centre, in scroll-content coordinates
  (`card.left − scroller.left + w/2`, `card.top − scroller.top + scrollTop + h/2`). Home/favorites views use `center 28%`.
- **Notes:** keyboard activation (Enter/Space) calls `onClick()` with no event, so `origin` keeps its **previous** value (or null →
  `center 28%`).

#### BRD-32 Folder background re-raster nudge
- **Where:** `Home.tsx:74-99`
- **Trigger:** scroll container resize (ResizeObserver) or window resize
- **Animates:** in the next rAF, toggles every `[data-folder-card]`'s `background-position` between `calc(50% + 0.5px) center` and `center`.
  It is a deliberate, imperceptible 0.5px sub-pixel shift that forces WebKit to repaint baked covers. No transition.

#### BRD-33 Item rows enter / exit / reorder
- **Where:** `Home.tsx:262-281` (`ItemList`; `AnimatePresence mode="popLayout"`; each row `motion.div key={item.id} layout`)
- **Trigger:** any change to the visible list: search typing, type filter, env switch, pin toggle (rows move between Pinned and the rest),
  add/delete, `last_used_at` re-sorting.
- **Animates:** enter `opacity 0→1`, `y 8px→0`; exit `opacity→0`. Rows that stay animate their layout position (FLIP) to the new slot.
- **Transition:** tween 0.28s, ease cubic-bezier(0.23,1,0.32,1), `delay = min(i, 12)·0.02s` (i = index in that list, so 0–240ms). The same
  transition (including the delay) applies to the layout move and to the exit; the exit uses the delay from the row's last render.
- **Stagger / sequencing:** index-based delay as above
- **Exit:** popLayout: exiting rows are popped out of flow at once, so the rows below slide up during the fade.
- **Reduced motion:** `y` and layout moves snap; opacity fades (still delayed).
- **Notes:** there is no masonry/grid on Home. Items are a single list card (`rounded-14px border-hair bg-white divide-y`). AnimatePresence
  here has default `initial` (true), so every row plays its enter when the list mounts: first paint, view zoom (BRD-30), route return.

#### BRD-34 Item list container resize
- **Where:** `Home.tsx:264` (`motion.div layout`, the white rounded list box)
- **Trigger:** row count change
- **Animates:** box size/position via layout FLIP
- **Transition:** no transition prop, so framer's default layout transition: tween **0.45s, ease [0.4, 0, 0.1, 1]**
  (motion-dom `create-projection-node.mjs:1667-1670`)
- **Reduced motion:** instant.
- **Notes:** `rounded-[14px]` comes from a class, not style, so framer may not scale-correct the radius during the FLIP (possible corner
  distortion). Verify in a recording.

#### BRD-35 Section blocks appear / disappear
- **Where:** `Home.tsx:112-130` (Pinned / "Everything else" / "All items" / folder-name / Favorites sections), `:242-251` (Folders section)
- **Animates:** nothing. Sections mount and unmount **instantly** (not in AnimatePresence); only the rows inside animate (BRD-33). Section
  labels swap text instantly (e.g. "All items" ↔ "Everything else" when the first item is pinned). Folder cards mount and unmount instantly
  (no AnimatePresence around the grid).

#### BRD-36 Empty state entrance
- **Where:** `Home.tsx:339-376` (`EmptyState`)
- **Trigger:** `visible.length === 0`. `filtered` = there are items, just none in this view ("Nothing here" / "No items match this view.").
  Otherwise the first-run welcome ("Welcome to quickboard" + CTA).
- **Animates:** children (icon tile, h2, p, CTA) each go `opacity 0→1`, `y 10px→0`
- **Transition:** each child tween 0.42s, ease cubic-bezier(0.23,1,0.32,1)
- **Stagger / sequencing:** parent `staggerChildren 0.09s`, `delayChildren 0.05s`. Child starts at 50 / 140 / 230 / 320ms.
- **Exit:** none. It unmounts instantly when items appear.
- **Reduced motion:** y snaps; opacity stagger still plays.

#### BRD-37 Empty-state floating glyph
- **Where:** `Home.tsx:352` (`qb-float` on the 56×56 tile with StickyNote 24px)
- **Animates:** `translateY 0 → −6px → 0`, looping
- **Transition:** CSS keyframes 3.6s ease-in-out infinite
- **Reduced motion:** OS: `animation: none`. App toggle: 0.01ms × 1 iteration, so static.

#### BRD-38 Empty-state CTA "Add your first item"
- **Where:** `Home.tsx:363-371`
- **Animates:** `qb-shine` sheen on hover (0.7s, as BRD-09). `.qb-press` 0.96 on press is **likely dead**: the element is a `motion.button`
  with a `y` variant, so framer writes an inline `transform` (`none` at rest), which beats the `.qb-press:active` class rule.
- **Reduced motion:** as BRD-09.

#### BRD-39 Environment switching (composite)
- **Where:** `Sidebar.tsx:66-71` (`goEnv`), `Home.tsx:38-66`
- **Trigger:** click "All environments" or an env row.
- **Sequence:** `setActiveEnvironment(env)`, `setPinnedOnly(false)`, `setTypeFilter(null)`, navigate to `/` if needed. It does **not** clear
  `categoryFilter`.
  - The env pill slides (BRD-13).
  - If coming from Favorites, the view key changes favorites→home, so the zoom transition runs (BRD-30). Otherwise there is no view transition.
  - Rows from the old env fade out, rows from the new env fade/slide in with the index stagger, and shared rows FLIP (BRD-33). The list box
    resizes (BRD-34).
  - The folder grid and sections swap instantly (BRD-35). New folder cards show the flow cover, then pop to their ShaderGradient bake
    (GLB-09) if not cached.
  - The subtitle env name swaps instantly and the count rolls (BRD-22).
  - From `/settings`: route crossfade (BRD-01) first.
- **Notes:** if a folder is open, it stays open in the new env, which can land on the "Nothing here" empty state (BRD-36).

---

### Folder card (CategoryCard)

#### BRD-40 Folder 3D tilt
- **Where:** `src/components/CategoryCard.tsx:10`, `:47-66`, `:80`
- **Trigger:** mouse move over the card; mouse leave
- **Animates:** `rotateY = (px − 0.5)·9` deg and `rotateX = (0.5 − py)·9` deg (±4.5°), with `transformPerspective: 700px`. Leave sets both to 0.
- **Transition:** `useSpring` {stiffness 250, damping 18, mass 0.5} (ζ≈0.80, ≈1.4% overshoot)
- **Reduced motion:** `onMove` returns early for OS reduce only. With the app toggle the tilt still runs.

#### BRD-41 Folder cursor spotlight
- **Where:** `CategoryCard.tsx:49-51`, `:88-90`
- **Animates:** overlay `radial-gradient(170px circle at X% Y%, rgba(255,255,255,0.35), transparent 62%)`, centre follows the cursor 1:1
  (raw motion values, no spring). Overlay `opacity 0 → 1` on card hover.
- **Transition:** opacity CSS `transition-opacity duration-200` = 200ms cubic-bezier(0.4,0,0.2,1)
- **Reduced motion:** not rendered at all under OS reduce (`!reduce`). App toggle: rendered, fade 0.01ms.
- **Notes:** the spotlight position is not reset on leave; it fades out where the cursor left. Starts at 50%/50%.

#### BRD-42 Folder hover lift / press
- **Where:** `CategoryCard.tsx:77-79`
- **Animates:** `whileHover y: 0 → −4px`; `whileTap scale: 1 → 0.985`
- **Transition:** spring {stiffness 350, damping 25} (ζ≈0.67, ≈6% overshoot) for both
- **Reduced motion:** disabled under OS reduce (props undefined). With the app toggle, MotionConfig makes them instant.

#### BRD-43 Folder hover shadow
- **Where:** `CategoryCard.tsx:83` (`shadow-card qb-card-hover`)
- **Animates:** `box-shadow: var(--shadow-card)` (`0 1px 2px rgba(0,0,0,.05), 0 6px 14px -8px rgba(0,0,0,.13)`) → `0 18px 40px -14px
  rgba(0,0,0,.28), 0 3px 10px -4px rgba(0,0,0,.09)`
- **Transition:** CSS box-shadow 0.28s cubic-bezier(0.23,1,0.32,1)

#### BRD-44 Folder "Edit" (…) button
- **Where:** `CategoryCard.tsx:92-104` (28px circle `bg-white/80 backdrop-blur-sm`, top-right)
- **Animates:** reveal `opacity 0 → 1` on card hover: **instant** (`transition-opacity duration-150` killed by .qb-press). Hover
  `bg white/80 → white` (instant). Press `.qb-press` 0.96 / 140ms.
- **Notes:** the click opens FolderEditor (covered elsewhere).

#### BRD-45 Folder cover swap
- **Where:** `CategoryCard.tsx:33-45`, `:80`, `:87`
- **Animates:** the background shows the flow cover (GLB-10) first, then **instantly** switches to the ShaderGradient bake (GLB-09). A custom
  cover photo shows `<img>` over `var(--t-tile)` with no fade. The `qb-grain` overlay (opacity 0.07 overlay noise) is static.
- **Notes:** `active` ring (`ring-2 ring-ink/35 ring-offset-2`) and the "Open" label are dead: Home always passes `active={false}`.

---

### Item row (ItemRow)

#### BRD-46 Row hover background
- **Where:** `src/components/ItemRow.tsx:94-97`
- **Animates:** `bg transparent → #f6f6f9`
- **Transition:** `transition-colors` 150ms cubic-bezier(0.4,0,0.2,1)
- **Notes:** cursor is `pointer` for non-file rows and `grab` for file rows (BRD-56). Compact density sets row padding to 4px (index.css).

#### BRD-47 Row actions reveal
- **Where:** `ItemRow.tsx:123` (Copy + Favorite cluster, `w-58px`)
- **Animates:** `opacity 0 → 1` on row hover
- **Transition:** `transition-opacity` 150ms cubic-bezier(0.4,0,0.2,1). This works: there is no .qb-press on this element.
- **Notes:** the icon buttons (28×28, rounded 8px) get hover `bg → black/6%` **instantly** (no transition class) and have no press scale.

#### BRD-48 Copy icon → check crossfade
- **Where:** `ItemRow.tsx:125-135`; `src/components/CopyCheck.tsx:4-25`
- **Trigger:** click Copy (non-file rows only). `copied` stays true for 1200ms (`use-copy.ts:8`); a re-click restarts the timer.
- **Animates:** Copy glyph exits and Check glyph (`#3f7a57`) enters, overlapping in the same 14px box. Enter `scale 0.25→1, opacity 0→1,
  filter blur(4px)→blur(0px)`; exit `scale→0.25, opacity→0, blur(4px)`. It reverses on revert.
- **Transition:** spring {duration 0.3s, bounce 0} (critically damped, duration-based)
- **Exit:** `AnimatePresence initial={false}` (sync, both visible during the crossfade)
- **Reduced motion:** scale instant; opacity and blur animate.

#### BRD-49 "Copied to clipboard" line and toast
- **Where:** `ItemRow.tsx:111-113`; `src/lib/use-copy.ts:31-50`
- **Animates:** the secondary line swaps **instantly** to "Copied to clipboard" (semibold `#3f7a57`) and back after 1200ms. A green toast
  "Copied to clipboard" with Check (14px, stroke 2.6) is pushed at the same time (GLB-02).
- **Notes:** on a Touch ID failure: rose toast with the shaking fingerprint (GLB-05). A user cancel shows nothing.

#### BRD-50 Favorite star pop
- **Where:** `src/components/FavoriteButton.tsx:7-9`, `:52-58`; used in `ItemRow.tsx:137-143` (14px, idle colour `var(--fainter)`)
- **Trigger:** `pinned` becomes true; **also on every mount of a pinned star** (see Notes)
- **Animates:** `scale: [1, 1.4, 1]`, `rotate: [0, −14, 0]` deg. The star colour (`#caa53f`) and fill/stroke swap instantly
  (pinned: fill gold, stroke 0; unpinned: no fill, stroke 2).
- **Transition:** tween 0.45s, ease cubic-bezier(0.34, 1.56, 0.64, 1) per segment (keyframes at 0 / 0.225 / 0.45s). The constant is named
  `SPRING` but it is not a spring.
- **Reduced motion:** OS: animates to `scale 1, rotate 0` (no pop). App toggle: the keyframes still run but positional, so they jump to the end;
  no visible pop.
- **Notes:** `initial` is not set, so framer runs the keyframes on mount. Every pinned row's star pops when the list mounts: launch, route
  return, folder/Favorites view change, and when the row re-mounts in the Pinned list after pinning.

#### BRD-51 Favorite spark burst
- **Where:** `FavoriteButton.tsx:60-79`
- **Trigger:** clicking an **unpinned** star (pinning), OS reduce off. `bursts` increments and the key changes, so a new burst mounts.
- **Animates:** 7 gold (`#caa53f`) 3×3px dots from the star centre. Dot `i`: angle `i/7·2π`, distance `12 + (i % 3)·3` px (12/15/18).
  `x: 0 → cos·dist`, `y: 0 → sin·dist`, `scale: [0.3, 1, 0]` (initial 0), `opacity: [1, 1, 0]`.
- **Transition:** tween 0.5s, `"easeOut"` (framer, cubic-bezier(0,0,0.58,1)), even keyframe spacing
- **Exit:** the previous burst's wrapper is a plain `<span>`, so it is removed instantly when the next burst mounts. Finished dots stay in the
  DOM at scale 0 / opacity 0.
- **Reduced motion:** skipped under OS reduce. With the app toggle the dots jump to their final positions (positional) and only fade
  (opacity keyframes).

#### BRD-52 Pin / unpin feedback (confetti and toasts)
- **Where:** `FavoriteButton.tsx:34-47`; `ItemRow.tsx:60-67`
- **Trigger:** star click
- **Sequence (pin):** in one click handler: sparks (BRD-51), `fire(starCentreX, starCentreY)` confetti (GLB-06, skipped under OS reduce
  only), gold toast "Pinned to favorites" with a filled gold Star (13px). Then `setPinned` and `reload()` (async), then the row moves (BRD-53).
- **Sequence (unpin):** default-tone toast "Removed from favorites" with an outline Star (13px, stroke 2). No sparks or confetti. The star
  animates to `scale 1, rotate 0` (no visible change).
- **Reduced motion:** app toggle: confetti still plays in full (outside MotionConfig).

#### BRD-53 Pin toggle → row changes section (composite)
- **Where:** `Home.tsx:63-66`, `:117-128`
- **Sequence:** after `reload()`, the item leaves the "Everything else"/"All items" list (opacity exit 0.28s, popLayout; rows below slide up)
  and mounts in the Pinned list (enter `opacity 0, y 8 → 1, 0` with index delay; its star pops on mount, BRD-50). There is no shared-element
  flight between the lists (no layoutId). The first pin makes the "Pinned" section appear instantly and relabels "All items" → "Everything
  else". Unpinning the last pinned item removes the section instantly. In the Favorites view, unpinning makes the row fade out of the list.
  The sidebar Favorites badge rolls (BRD-14).

#### BRD-54 Row favorite / copy buttons: hover and press
- **Where:** `ItemRow.tsx:125-143` (28×28 `rounded-8px` buttons; FavoriteButton `className` passed from the row)
- **Animates:** hover `bg transparent → black/6%`, **instant** (no transition class). No press scale (no `.qb-press`, no whileTap). Star
  colour: idle `var(--fainter)`, pinned `#caa53f`, swapping instantly.
- **Notes:** hover is reachable only while the action cluster is visible (BRD-47).

#### BRD-55 New-row mint highlight
- **Where:** `ItemRow.tsx:25`, `:89`, `:96`; CSS `.qb-mint-row` (`src/index.css:141-146`); timer GLB-08
- **Trigger:** a new item is saved from NewItemSheet (and OS reduce is off). `--mint-tint` = the item's tint `tile` colour.
- **Animates:** `@keyframes qb-mint-row`: 0% `background-color: var(--mint-tint); transform: translateY(-9px); opacity: 0` → 16% `opacity 1`
  → 100% `background-color: rgba(255,255,255,0)`, `translateY(0)`, `opacity 1`. No fill-mode.
- **Transition:** CSS animation 1.15s cubic-bezier(0.23,1,0.32,1). The class is removed at 1500ms.
- **Stagger / sequencing:** runs at the same time as the row's framer enter (BRD-33, `y 8→0` on the wrapper). The CSS keyframes override the
  row's inline framer `opacity: 1`.
- **Reduced motion:** OS: `mint()` is not called. App toggle: the animation runs 0.01ms (effectively off).

#### BRD-56 Drag-out: row dims to ghost
- **Where:** `ItemRow.tsx:76-92`; `src/lib/use-drag-out.ts:7`, `:14-26`; `src/lib/drag.ts:18-37`
- **Trigger:** HTML5 `dragstart` on a **file** row (`draggable={isFile}`, after WebKit's drag threshold). The handler `preventDefault`s and
  starts a native NSDraggingSession.
- **Animates:** row `opacity 1 → 0.45`; `z-index 30`; cursor `grab → grabbing`. Reverts to opacity 1 when the drag ends.
- **Transition:** `GRAB_TRANSITION = {duration: 0.18}` → tween 0.18s `"easeOut"` (cubic-bezier(0,0,0.58,1)), both ways
- **Stagger / sequencing:** the dim starts immediately. Decrypting to a temp file and rendering the preview happen asynchronously before the OS
  drag begins. The end is signalled by the Rust `drag:end` event (`commands.rs:692-696`), with a 15000ms safety timeout. `isDraggingOut`
  stays true for another 120ms.
- **Reduced motion:** opacity still tweens (not positional).

#### BRD-57 Drag-out: thumbnail recoil
- **Where:** `ItemRow.tsx:99-107`; `use-drag-out.ts:8`
- **Trigger:** same moment as BRD-56
- **Animates:** 32×32 icon/thumb `scale: [1, 0.84, 1]` once (squash and return)
- **Transition:** `RECOIL_TRANSITION` tween 0.42s, ease cubic-bezier(0.34, 1.4, 0.5, 1) per segment (bottom at 0.21s, overshoots >1 on the
  way back)
- **Reduced motion:** scale is positional, so there is no recoil under MotionConfig reduce.

#### BRD-58 Drag-out: native drag preview
- **Where:** `src/lib/drag.ts:52-98` (image), `:109-182` (file chip), `:194-213`; `src-tauri/src/commands.rs:718-724` (placement)
- **Animates (OS-driven):** the preview is placed centred on the **thumbnail's centre** (rect passed from `thumbRef`), so it lifts off the
  row rather than appearing at the cursor. AppKit then moves it with the cursor, keeping that offset. AppKit's default slide-back on a
  cancelled drop is not overridden.
- **Preview art:** image items: the picture scaled to ≤152px, corner radius 14, white card with shadow `rgba(0,0,0,0.40)` blur 24 offsetY 10,
  1px ring `rgba(0,0,0,0.12)`, 36px padding. Other files: a 224×52 white chip (radius 14, shadow `rgba(0,0,0,0.38)` blur 26 offsetY 11, ring
  `rgba(0,0,0,0.10)`) with a folded document glyph (22×28, fill `#eef1f6`, stroke `#9aa3b2`), the filename (600 13px `#1f2024`, ellipsised)
  and `"EXT · File"` (500 11px `#8a8d96`). The drag operation is Copy.

#### BRD-59 Thumbnail pop-in
- **Where:** `ItemRow.tsx:35-47`, `:103-106`
- **Trigger:** cached image data URL resolves (non-confidential image items)
- **Animates:** the icon glyph is replaced **instantly** by the `<img>`, with `rounded-9px ring-1 ring-inset ring-black/10` and tint `tile` bg.
  No fade.

#### BRD-60 File drop onto the board
- **Where:** none. The main window has no drop handler: `tauri.conf.json` leaves `dragDropEnabled` at its default (true) for `main`, and no
  `onDragDropEvent` / `drop` listener exists in AppShell, Home or the providers.
- **Animates:** nothing. There is no drop-target highlight, no cursor change and no ghost; dropped files are ignored.

#### BRD-61 Keyboard focus on board elements
- **Where:** rows (`tabIndex 0`, `ItemRow.tsx:71-75`), folder cards (`CategoryCard.tsx:70-74`), all buttons
- **Animates:** no custom focus styles; WebKit's default focus ring shows (instant). Enter or Space on a row opens DetailModal; on a folder it
  opens the folder (BRD-30 with the stale origin, BRD-31).

---

### ItemCard (unused component — exported `relativeTime` is the only live code)

`src/components/ItemCard.tsx` is never rendered (`grep "<ItemCard"` finds only `src/remotion/`). These entries are for completeness. Do not
rebuild unless the card view returns.

#### BRD-62 Item card tilt, spotlight, lift, press, shadow
- **Where:** `ItemCard.tsx:33`, `:51-70`, `:133-161`
- **Animates:** tilt ±4.5° (`useSpring` {250, 18, mass 0.5}, perspective 700); spotlight identical to BRD-41; `whileHover y −4`;
  `whileTap scale 0.985`; `qb-card-hover` shadow (BRD-43).
- **Transition:** `transition={{ scale: RECOIL_TRANSITION, opacity: GRAB_TRANSITION }}`. Hover `y` has no key, so it falls back to the whole
  object, which counts as "defined" → tween with no duration → **0.3s "easeOut"** (not a spring). Tap `scale` uses RECOIL (0.42s overshoot
  ease).
- **Reduced motion:** OS reduce disables hover/tap/tilt and spotlight.

#### BRD-63 Item card grab (drag-out)
- **Where:** `ItemCard.tsx:103-115`, `:139`
- **Animates:** whole card `scale [1, 0.84, 1]` (RECOIL 0.42s) and `opacity 1 → 0.45` (0.18s easeOut), `z-index 50`, cursor grab/grabbing.
  Native preview centred on the whole card rect.

#### BRD-64 Item card copy pulse ring
- **Where:** `ItemCard.tsx:164-174`
- **Animates:** `inset-1` ring (2px `#5fae84`/70, radius 13px): `opacity [0, 1, 0]` (initial 0), `scale 0.97 → 1.01`. Exit `opacity → 0`.
- **Transition:** tween 0.6s `"easeOut"`. Also "Copied to clipboard" text swap for notes.

#### BRD-65 Item card action buttons
- **Where:** `ItemCard.tsx:176-194`
- **Animates:** Copy reveal `opacity 0→1` on hover (instant: killed by .qb-press); Favorite hover bg `white/70 → white/90` (instant: killed by
  .qb-press); both `.qb-press` 0.96.

---

### Form controls (Combobox, Select)

#### BRD-66 Combobox (free-text with suggestions)
- **Where:** `src/components/Combobox.tsx:62-99` (used in NewItemSheet / CommitSheet)
- **Animates:** input uses `.qb-input` focus: `border-color → #cfcec6`, `box-shadow → 0 0 0 3px rgba(11,11,12,0.05)`, CSS 140ms
  cubic-bezier(0.23,1,0.32,1). The suggestion popup (`top: calc(100% + 5px)`, `max-h-176px`, `rounded-12px`, `shadow-pop`) **appears and
  disappears instantly** (conditional render, no animation). Options: active (arrow keys / pointer enter) `bg #f1f1f5`, hover `#f6f6f9`,
  `transition-colors` 150ms cubic-bezier(0.4,0,0.2,1).
- **Notes:** opens on focus or typing, or ArrowDown when closed. Closes on outside pointerdown, Esc, or choosing (on pointerdown). No
  scroll-into-view for the keyboard-active option.

#### BRD-67 Select (styled single-select)
- **Where:** `src/components/Select.tsx:30-59` (used in Settings / NewItemSheet / CommitSheet)
- **Animates:** trigger `.qb-press` 0.96. Chevron `rotate 0 → 180deg` when open, `transition-transform` 150ms cubic-bezier(0.4,0,0.2,1). The
  popup (`right-0`, `top: calc(100% + 5px)`, `max-h-220px`) appears and disappears **instantly**. Options: hover `bg #f6f6f9` (instant, no
  transition class); the selected option has `bg #f1f1f5`, semibold, and a Check (13px).

---

### Shared primitives

None of the `src/components/ui/*` primitives below are imported anywhere outside `src/components/ui/` (repo-wide grep). They are documented
so a rebuild knows their defined motion, but no current screen uses them.

#### UI-01 Button
- **Where:** `src/components/ui/button.tsx:12-31`
- **Animates:** press `scale 1 → 0.96` (`active:scale-[0.96]`). Hover bg: default `primary → primary/90`, destructive `/90`, outline/ghost
  `→ accent` + accent-foreground text, secondary `/80`, link adds underline (instant). Focus-visible `ring-2 ring-ring ring-offset-2`
  (instant; box-shadow isn't in the transition list). Disabled `opacity 0.5`, no pointer events.
- **Transition:** `transition-property: color, background-color, border-color, transform`; 140ms; cubic-bezier(0.23,1,0.32,1)
- **Reduced motion:** OS: `motion-reduce:transition-colors` (Tailwind standard: colours only, 150ms cubic-bezier(0.4,0,0.2,1)) and
  `motion-reduce:active:scale-100`.

#### UI-02 Tooltip content
- **Where:** `src/components/ui/tooltip.tsx:14-27`
- **Animates:** open: `animate-in fade-in-0 zoom-in-95` plus a side slide of 8px from the trigger side (`data-[side=bottom]:slide-in-from-top-2`
  = translateY −8px→0; top from +8px; left from +8px x; right from −8px x). Close: `fade-out-0 zoom-out-95` (no slide). Origin
  `--radix-tooltip-content-transform-origin`. `sideOffset 4`.
- **Transition:** CSS keyframes 150ms, `ease`
- **Stagger / sequencing:** Radix defaults: `delayDuration 700ms`, `skipDelayDuration 300ms`
  (`@radix-ui/react-tooltip dist/index.mjs:24-31`).
- **Reduced motion:** CSS 0.01ms.

#### UI-03 DropdownMenu content / sub-content
- **Where:** `src/components/ui/dropdown-menu.tsx:43-75`
- **Animates:** open `fade-in-0 zoom-in-95` + 8px side slide (as UI-02); close `fade-out-0 zoom-out-95`. Origin
  `--radix-dropdown-menu-content-transform-origin`. `sideOffset 4`. Content `max-h` = available height, scrolls on y.
- **Transition:** 150ms `ease`
- **Reduced motion:** CSS 0.01ms.

#### UI-04 DropdownMenu items
- **Where:** `dropdown-menu.tsx:21-39` (SubTrigger), `:77-139` (Item / CheckboxItem / RadioItem)
- **Animates:** focus/highlight `bg → accent`, text → accent-foreground with `transition-colors` 150ms cubic-bezier(0.4,0,0.2,1). SubTrigger
  focus and `data-[state=open]` bg accent are instant (no transition class). Disabled `opacity 0.5`. Check / dot indicators appear instantly.

#### UI-05 Switch
- **Where:** `src/components/ui/switch.tsx:9-24`
- **Animates:** track `bg input ↔ primary` (`transition-colors` 150ms); thumb `translateX 0 ↔ 20px` (`translate-x-5`, `transition-transform`
  150ms cubic-bezier(0.4,0,0.2,1)). Focus-visible ring instant. Disabled `opacity 0.5`.

#### UI-06 Input / Textarea
- **Where:** `src/components/ui/input.tsx:10-12`, `textarea.tsx:11-13`
- **Animates:** focus-visible `ring-2 ring-ring ring-offset-2`, instant (no transition). Disabled `opacity 0.5`.

#### UI-07 Badge
- **Where:** `src/components/ui/badge.tsx:6-24`
- **Animates:** hover bg `→ /80` (default / secondary / destructive), `transition-colors` 150ms. Focus `ring-2 ring-offset-2` instant.

#### UI-08 Label
- **Where:** `src/components/ui/label.tsx:7-9`
- **Animates:** static. `peer-disabled:opacity-70` (instant).

---

### Surprises: 4. Main board

1. **Toasts and confetti ignore both reduce-motion settings.** `ToastProvider` and `ConfettiProvider` sit above AppShell's `<MotionConfig>`
   (`main.tsx:24-30` vs `AppShell.tsx:191`), so they get framer's default `reducedMotion: "never"`. The milestone confetti (GLB-07) is not
   gated at all. FavoriteButton gates confetti on OS only.
2. **The in-app "Reduce motion" toggle is only partial.** `useReducedMotion()` reads the OS setting once at mount. With only the app toggle
   on, these still run: the Sidebar magnetic pull (BRD-07), CategoryCard/ItemCard tilt and spotlight (BRD-40/41), and FavoriteButton sparks
   and confetti (sparks jump to their end positions and fade). Framer also fixes `shouldReduceMotion` when an element mounts, so flipping the
   toggle doesn't affect already-mounted elements (e.g. the sidebar) until they remount.
3. **`.qb-press` overrides Tailwind transition utilities.** It is unlayered CSS after `@tailwind utilities`, so these reveals are instant
   instead of the intended 150ms fade: env "…" (BRD-18), folder "…" (BRD-44), ItemCard copy/favorite (BRD-65).
4. **`.qb-press:active` replaces `-translate-y-1/2`** on the env "…" button. Pressing it drops ~11px (BRD-18).
5. **Framer inline transforms override class transforms.** (a) Both banners use Tailwind `-translate-x-1/2` for centring, but framer animates
   y/scale and writes inline `transform`, so they are likely **not centred** (left edge at 50%, clipped by `overflow-hidden`). Confirm with a
   screenshot. (b) The EmptyState CTA's `.qb-press` press scale is likely dead (BRD-38).
6. **The star pop runs on mount.** `FavoriteButton` has no `initial`, so every pinned row's star pops whenever lists mount (launch, view
   switch, route return). After pinning, the moved row pops a second time (BRD-50).
7. **Inconsistent springs and timings for similar gestures:**
   - Press: `.qb-press` CSS 140ms; framer default spring {550, 30} (New item, banner buttons); Tray {460, 30}; cards 0.985 at {350, 25}.
   - Hover lift: −4px on cards, −1px on Tray.
   - Toast {420, 30} vs banners {460, 30} vs pills {420, 34}.
   - Blur end value: `blur(0.01px)` (route) vs `blur(0px)` (title, view zoom).
   - Ease: route/title/back button 0.24s vs env list 0.26s vs rows 0.28s vs view zoom 0.4s vs list box 0.45s (framer default layout ease
     [0.4,0,0.1,1]).
8. **Accidental defaults** that a rebuild must reproduce: `GRAB_TRANSITION` is framer's `"easeOut"` cubic-bezier(0,0,0.58,1), not the app's
   ease-out. The ItemList box uses framer's default layout transition. Unused ItemCard hover `y` resolves to a 0.3s easeOut tween because of
   the per-value transition object.
9. **Dead or unused code:** `ItemCard` (only `relativeTime` is used), every `src/components/ui/*` primitive, CategoryCard `active` ring and
   "Open" label, NavRow `small` prop. `MintFlight` is named after a removed card flight. FavoriteButton's `SPRING` constant is a cubic-bezier
   tween.
10. **Shader covers pop on every launch.** The flow-shader cover shows first, then is swapped instantly for the ShaderGradient bake. The bake
    cache is in memory only, so this repeats every launch. Neither cover animates; the only live gradient is ShaderHeader in modals (uSpeed
    0.2, not reduce-gated).
11. **No board drop target.** Dropping files on the main window does nothing; there is no highlight (BRD-60). Only the tray and summon panel
    accept drops.
12. **Environment switch keeps an open folder** (`goEnv` doesn't clear `categoryFilter`), which can land on "Nothing here".
13. **The folder zoom origin is stale for keyboard activation** (BRD-31). The scroll position isn't reset across view transitions.
14. **slot-text always rolls "down"**, even for decreasing counts. Sidebar badges unmount at 0 instead of rolling.
15. **Timers that sequence UI:**
    - toast auto-dismiss 2200ms, max 3
    - confetti cleanup 1300ms (animation 1150ms)
    - mint clear 1500ms (animation 1150ms)
    - copy revert 1200ms
    - milestone third burst +180ms
    - accessibility poll 2500ms
    - drag safety timeout 15000ms and drag-out flag +120ms
    - shader bake 3 + 11 rAF frames per job
16. **Spring on opacity:** Toast {420, 30} and the Tray pulse {500, 20} spring their opacity. The pulse overshoots ~21% in scale, and its
    opacity overshoot clamps at 1.
17. The resize repaint hack (BRD-32) shifts folder backgrounds by 0.5px on every resize frame. It is intentional: it works around WebKit
    leaving stale composited covers after a resize.


---

## 5. Sheets and modals, 6. Settings, 7. Onboarding

Scope: `src/components/ui/dialog.tsx`, `src/components/ui/sheet.tsx`, `DetailModal.tsx`, `NewItemSheet.tsx`,
`NewEnvironmentModal.tsx`, `FolderEditor.tsx`, `CustomizePopover.tsx`, `ProfileEditor.tsx`, `ImageCropper.tsx`,
`ConfirmDialog.tsx`, `src/routes/Settings.tsx` (with the `Select.tsx`/`Avatar.tsx` it renders), `Onboarding.tsx`,
`WelcomeOverlay.tsx`, `src/lib/profile.ts`, `src/lib/backup.ts`. All paths below are relative to the repo root.

Conventions used in this section:
- `EASE`/`OUT` = `[0.23, 1, 0.32, 1]` (DetailModal.tsx:26, Onboarding.tsx:15, NewItemSheet FORM_ITEM:41, CustomizePopover:30). `IN` = `[0.5, 0, 0.78, 0]` (Onboarding.tsx:16).
- `POP` = spring {stiffness 360, damping 15} (Onboarding.tsx:17). `SETTLE` = spring {stiffness 460, damping 30} (Onboarding.tsx:18).
- **Tween with only `duration` and no `ease`** (e.g. `{ duration: 0.2 }`): the transition counts as "defined", so framer's
  value defaults do NOT apply. motion-dom `keyframes()` uses `ease = "easeInOut"` = cubic-bezier(0.42, 0, 0.58, 1)
  (motion-dom 12.40 `animation/generators/keyframes.mjs:9`). Every overlay fade below is like this.
- "spring {duration, bounce}" = framer duration-based spring (duration given, not visualDuration).
- `qb-press` = CSS `transition: transform 140ms cubic-bezier(0.23,1,0.32,1)`, `:active { transform: scale(0.96) }` (index.css:112-113).
  **It is unlayered CSS placed after `@tailwind utilities`, so its `transition` shorthand overrides any Tailwind
  `transition-colors`/`transition-opacity`/`duration-*` class on the same element** — those colour changes snap instantly.
  Entries below say so where it matters.
- `qb-input` = border-color + box-shadow transition 140ms ease-out; focus → border #cfcec6, ring `0 0 0 3px rgba(11,11,12,.05)` (index.css:184-197).
- Reduced motion: two different "reduce" sources exist and they do different things:
  1. `useReducedMotion()` (framer 12) = **OS setting only**, sampled once in `useState` at mount (framer-motion `use-reduced-motion.mjs:37`), never the in-app toggle.
  2. AppShell `<MotionConfig reducedMotion={settings.reduceMotion ? "always" : "user"}>` (AppShell.tsx:191) → each
     VisualElement fixes `shouldReduceMotion` **at construction** (motion-dom `VisualElement.mjs:152,206-216`); when true,
     only `positionalKeys` (x/y/z/scale*/rotate*/skew*/translate*/perspective + width/height/top/left/right/bottom) are
     forced to `{ type: false }` (instant) (`visual-element-target.mjs:84-86`). Opacity, filter, colours, boxShadow still animate.
     Layout/layoutId animations are also skipped. `useSpring`/`useMotionValue` driven values are NOT affected.
  3. CSS: `[data-reduce-motion="true"] *` (index.css:239-245) and `@media (prefers-reduced-motion)` (index.css:229-236) force
     CSS animation/transition durations to 0.01ms.

---

### Modal shell summary (quick reference)

| Surface | Overlay (bg / blur / fade) | Card enter → rest | Card exit | Card transition | z |
|---|---|---|---|---|---|
| DetailModal | black/35, 2px, 0.18s easeInOut | op 0, scale .96 | op 0, scale .97 | tween 0.24s EASE | 50 |
| Detail photo preview | black/60, 3px, 0.2s easeInOut | op 0, scale .9, y 10 | op 0, scale .94, y 6 | spring {0.5, bounce .16} | 60 |
| CustomizePopover | invisible click-catcher | op 0, scale .95 (origin bottom-left) | op 0, scale .96 | tween 0.16s EASE | 60/61 |
| NewItemSheet | black/40, 3px, 0.2s easeInOut | op 0, scale .93, y 12 | op 0, scale .97, y 6 | spring {0.5, bounce .16} | 50 |
| NewEnvironmentModal | black/40, 3px, 0.2s | op 0, scale .93, y 12 | op 0, scale .97, y 6 | spring {0.45, bounce .16} | 50 |
| FolderEditor | black/40, 3px, 0.2s | op 0, scale .93, y 12 | op 0, scale .97, y 6 | spring {0.45, bounce .16} | 50 |
| ProfileEditor | black/40, 3px, 0.2s | op 0, scale .93, y 12 | op 0, scale .97, y 6 | spring {0.45, bounce .16} | 50 |
| ImageCropper | black/50, 3px, 0.18s | op 0, scale .94, y 10 | op 0, scale .97, y 6 | spring {0.4, bounce .14} | 80 |
| ConfirmDialog | black/40, 3px, 0.18s | op 0, scale .94, y 10 | op 0, scale .97, y 6 | spring {0.4, bounce .14} | 70 |

All framer modals use Radix Dialog (`@radix-ui/react-dialog` 1.1.17) with `forceMount` Portal/Overlay/Content inside
`AnimatePresence`, so Radix gives Esc-to-close, click-outside-to-close (overlay), focus trap and scroll lock; framer runs
the exit before unmount. Card is centred in a `pointer-events-none fixed inset-0 grid place-items-center p-6` wrapper.

---

### Shadcn primitives (ui/dialog, ui/sheet) — not used anywhere

#### SHT-01 ui/Dialog overlay + content enter/exit
- **Where:** `src/components/ui/dialog.tsx:22` (`DialogOverlay`), `:39` (`DialogContent`)
- **Trigger:** Radix `data-state` open/closed.
- **Animates:** Overlay `opacity 0 → 1` (fade-in-0) / `1 → 0` (fade-out-0), bg black/40. Content: enter from `opacity 0`, `scale .95`, translate(-50%, -48%) relative offset (`slide-in-from-left-1/2`, `slide-in-from-top-[48%]`); exit to the mirrored values (`zoom-out-95`, `slide-out-to-left-1/2`, `slide-out-to-top-[48%]`).
- **Transition:** tailwindcss-animate keyframes `enter`/`exit`; overlay 150ms (default), content `duration-200` → 200ms; timing function CSS default `ease` (no `ease-*` class).
- **Stagger / sequencing:** none.
- **Exit:** CSS `animate-out` while Radix Presence keeps it mounted.
- **Reduced motion:** CSS → 0.01ms under OS or in-app reduce.
- **Notes:** `grep` finds no import of `ui/dialog` or `ui/sheet` in `src/`, so this is dead shadcn scaffolding. Close X (`:45`): `opacity .7 → 1` on hover, `transition-opacity` 150ms cubic-bezier(0.4,0,0.2,1); focus ring 2px.

#### SHT-02 ui/Sheet overlay + side panel
- **Where:** `src/components/ui/sheet.tsx:22` (`SheetOverlay`), `:32-41` (`sheetVariants`)
- **Trigger:** Radix `data-state`.
- **Animates:** Overlay `opacity 0↔1`, black/40 + `backdrop-blur-[2px]`. Panel (default side `right`) `translateX(100%) → 0` on open, `0 → 100%` on close (top/bottom/left variants use translateY(∓100%)/translateX(-100%)).
- **Transition:** open `duration-500` = 500ms, closed `duration-300` = 300ms; `ease-out` class = cubic-bezier(0.23,1,0.32,1) (sets both transition and animation timing). Overlay 150ms `ease`.
- **Stagger / sequencing:** none.
- **Exit:** `animate-out` 300ms.
- **Reduced motion:** CSS → 0.01ms.
- **Notes:** dead code (no importers). Close button (`:66`): `opacity .9 → 1` hover, `transition-opacity` 150ms.

---

### DetailModal (item detail)

Opened by clicking an item card (`ItemCard.tsx:87` → `setSelectedItemId`) or from ⌘K (`CommandPalette.tsx:67,75`).
`<AnimatePresence initial={false}>` around `<Body key={item.id}>` (DetailModal.tsx:35-37).

#### SHT-03 Detail overlay fade
- **Where:** `src/components/DetailModal.tsx:122-130` (`Body`, Dialog.Overlay motion.div)
- **Trigger:** item selected / closed (Esc, overlay click, X, delete, edit).
- **Animates:** `opacity: 0 → 1`; exit `1 → 0`. Static: `bg-black/35`, `backdrop-blur-[2px]`.
- **Transition:** tween 0.18s, ease easeInOut (unspecified → keyframes default).
- **Stagger / sequencing:** runs concurrently with SHT-04.
- **Exit:** AnimatePresence exit `opacity 0`, 0.18s.
- **Reduced motion:** unchanged (opacity only).

#### SHT-04 Detail card enter/exit
- **Where:** `src/components/DetailModal.tsx:134-141` (`Body`, Dialog.Content motion.div, 392px wide, `rounded-modal` 28px, `shadow-modal`)
- **Trigger:** open / close.
- **Animates:** initial `{opacity 0, scale .96}` → `{opacity 1, scale 1}`; exit `{opacity 0, scale .97}`. `transformOrigin: center`.
- **Transition:** tween 0.24s, ease [0.23,1,0.32,1] (all props, enter and exit).
- **Stagger / sequencing:** children (SHT-05, SHT-06) start on mount with their own delays.
- **Exit:** AnimatePresence (sync mode). If `item.id` changes while open (⌘K pick), old Body exits and new Body enters simultaneously (crossfade of two cards).
- **Reduced motion:** OS reduce → `reduce` true → initial/animate/exit opacity only (0.24s). In-app reduce only → scale set instantly (`type:false`), opacity still 0.24s.
- **Notes:** `onOpenAutoFocus` prevented — nothing is focused on open.

#### SHT-05 Detail icon badge lift-in
- **Where:** `src/components/DetailModal.tsx:176-184` (58×58 white tile, radius 17px, overlaps the 92px gradient header by -30px; not rendered for image items with a photo cover)
- **Trigger:** card mount.
- **Animates:** `scale .5 → 1`, `opacity 0 → 1`, `y 6px → 0`.
- **Transition:** spring {duration 0.5, bounce 0.42, delay 0.05} for all three props.
- **Stagger / sequencing:** delay 0.05s after mount.
- **Exit:** no exit of its own; fades with the card (SHT-04).
- **Reduced motion:** OS reduce → `initial={false}`, `transition {duration 0}` → appears at rest instantly. In-app only → scale/y instant, opacity springs (overshoot clamped at 1).
- **Notes:** not keyed — changing the icon in CustomizePopover swaps the glyph without re-popping.

#### SHT-06 Detail body rows stagger (title, meta, value, actions)
- **Where:** `src/components/DetailModal.tsx:186` (title), `:191` (meta line), `:202` (value box), `:256` (action row)
- **Trigger:** card mount.
- **Animates:** each `opacity 0 → 1`, `y 8px → 0`.
- **Transition:** tween 0.3s, ease [0.23,1,0.32,1].
- **Stagger / sequencing:** explicit delays: title 0.10s, meta 0.16s, value 0.22s, actions 0.28s (last settles at 0.58s).
- **Exit:** none of their own (ride the card fade).
- **Reduced motion:** NOT gated by `reduce`. Under OS reduce or in-app reduce (MotionConfig), y is instant, opacity still fades with the delays.

#### SHT-07 Confidential reveal swap (dots ↔ value)
- **Where:** `src/components/DetailModal.tsx:205-229` (`AnimatePresence mode="wait" initial={false}`), button `:230-240`
- **Trigger:** "Touch ID to reveal" click → `useReveal().toggle()` (src/lib/use-reveal.ts) prompts Touch ID; "Hide" hides immediately.
- **Animates:** value span: enter `opacity 0, filter blur(9px)` → `opacity 1, blur(0px)`; exit back to `opacity 0, blur(9px)`. Dots span (`•••••••••••••`, mono 15px, tracking 2px, static `blur(0.5px)`): `opacity 0 ↔ 1`.
- **Transition:** value tween 0.38s EASE; dots tween 0.2s easeInOut.
- **Stagger / sequencing:** mode `wait` → outgoing finishes before incoming starts (dots→value: 0.2s + 0.38s; value→dots: 0.38s + 0.2s). Button label "Touch ID to reveal" ↔ "Hide" swaps instantly. Auto-hide: `setTimeout(autoHideSeconds*1000)` (default 15s, settings.ts:25; options 15/30/60/300) — use-reveal.ts. If `lockOnBlur` (default true) the value hides on window `blur`.
- **Exit:** as above.
- **Reduced motion:** not gated; filter/opacity unaffected by MotionConfig.
- **Notes:** Touch ID failure (not cancel) → rose toast `AUTH_FAIL_MESSAGE` (see confidential-errors.ts). Button disabled while busy (no visual change).

#### SHT-08 Photo cover hover (image items)
- **Where:** `src/components/DetailModal.tsx:148-154` (header 180px tall when a cover exists)
- **Trigger:** hover over the photo header.
- **Animates:** bottom scrim (`from-black/25 via-transparent`) `opacity 0 → 1`; 32px round chip (black/55, blur, Maximize2 icon) bottom-right `opacity 0 → 1`. Cursor `zoom-in`.
- **Transition:** CSS `transition-opacity duration-200` = opacity 200ms cubic-bezier(0.4,0,0.2,1).
- **Exit:** reverse on mouse leave.
- **Reduced motion:** CSS → 0.01ms.

#### SHT-09 Full-photo preview (card-on-card)
- **Where:** `src/components/DetailModal.tsx:311-338` (second Radix Dialog.Root; overlay `:316`, card `:320-326`)
- **Trigger:** click the photo header (SHT-08). Close: Esc, overlay click, X.
- **Animates:** overlay `opacity 0 → 1` (black/60, blur 3px); card initial `{opacity 0, scale .9, y 10px}` → `{1, 1, 0}`; exit `{opacity 0, scale .94, y 6px}`.
- **Transition:** overlay tween 0.2s easeInOut; card spring {duration 0.5, bounce 0.16}.
- **Exit:** AnimatePresence (not `initial={false}`).
- **Reduced motion:** OS reduce → card opacity only, tween 0.2s easeInOut. In-app only → scale/y instant, opacity springs.
- **Notes:** image max `min(900px,92vw)` × `calc(88vh - 1rem)`, rounded 14px inside a 20px white frame with `shadow 0 36px 90px -24px rgba(0,0,0,.65)`.

#### SHT-10 Preview close button
- **Where:** `src/components/DetailModal.tsx:329`
- **Trigger:** hover / press.
- **Animates:** bg `black/55 → black/75` on hover; press scale .96.
- **Transition:** press = qb-press 140ms ease-out. The `transition-colors` class is overridden by `qb-press` → bg change is **instant**.
- **Reduced motion:** press transition 0.01ms (CSS).

#### SHT-11 Detail header buttons (favourite star, close X)
- **Where:** `src/components/DetailModal.tsx:157-163` (`FavoriteButton`), `:164-169` (Dialog.Close)
- **Trigger:** click.
- **Animates:** Close: no hover/press state at all (no qb-press). Star: `FavoriteButton` (src/components/FavoriteButton.tsx) — on pin: star `scale [1,1.4,1]`, `rotate [0,-14°,0]`, 0.45s ease [0.34,1.56,0.64,1]; 7 gold 3px sparks fly to radius 12/15/18px with `scale [.3,1,0]`, `opacity [1,1,0]`, 0.5s easeOut; confetti burst at star centre; toast "Pinned to favorites" (gold) / "Removed from favorites" (default). Colour `#9b9ba1` idle → `#caa53f` pinned (instant).
- **Transition:** as listed.
- **Reduced motion:** OS reduce → no pop, no sparks, no confetti (toast still shows).
- **Notes:** FavoriteButton is shared with cards; full spec belongs to the card section.

#### SHT-12 Detail action row presses (Customize / Edit / Delete / Copy / Drag out)
- **Where:** `src/components/DetailModal.tsx:258-301`
- **Trigger:** press.
- **Animates:** `scale 1 → .96` on `:active`. No hover states.
- **Transition:** qb-press 140ms cubic-bezier(0.23,1,0.32,1).
- **Reduced motion:** CSS → instant.

#### SHT-13 Copy button feedback
- **Where:** `src/components/DetailModal.tsx:294-301`; `CopyCheck` (src/components/CopyCheck.tsx); `useCopy` (src/lib/use-copy.ts)
- **Trigger:** click Copy (non-file items; confidential prompts Touch ID first).
- **Animates:** icon Copy → Check (`#3f7a57`): outgoing and incoming overlap (both absolute) — enter `scale .25, opacity 0, blur(4px)` → `1, 1, blur(0)`; exit back to `.25, 0, blur 4px`. Label "Copy" → "Copied" swaps instantly.
- **Transition:** spring {duration 0.3, bounce 0}.
- **Stagger / sequencing:** `copied` reverts after `COPY_REVERT_MS = 1200` (use-copy.ts:8); a new click restarts the timer. Green toast "Copied to clipboard".
- **Reduced motion:** not gated; in-app reduce → scale instant, opacity/blur still animate.

#### SHT-14 Delete from detail
- **Where:** `src/components/DetailModal.tsx:86-97`
- **Trigger:** Delete (trash) button.
- **Animates:** if `confirmDelete` (default true) → ConfirmDialog (SHT-36) "Delete this item?" / "“{label}” will be permanently removed." / "Delete" (danger). On delete: rose toast "Item deleted" (Trash2 icon), modal closes (SHT-03/04 exit), board reloads.
- **Notes:** confirm opens at z-70 above the detail card (z-50).

#### SHT-15 Edit hand-off
- **Where:** `src/components/DetailModal.tsx:108-112`
- **Trigger:** Pencil button.
- **Animates:** sets edit item + opens NewItemSheet, then closes detail in the same tick → detail exit (0.24s tween) and NewItemSheet enter (spring 0.5) overlap; both overlays are in the DOM briefly (two black scrims stacked).

---

### CustomizePopover (inside DetailModal)

#### SHT-16 Customize popover enter/exit
- **Where:** `src/components/CustomizePopover.tsx:24-31` (252px card, radius 18px, `shadow-pop`, anchored `bottom: 46px; left: 0` over the trigger)
- **Trigger:** click the SlidersHorizontal button (toggle). Close: click the transparent full-window catcher (`:23`, z-60) or the trigger again. No Esc handling of its own (Esc closes the whole Radix detail dialog).
- **Animates:** `opacity 0 → 1`, `scale .95 → 1`; exit `opacity 0`, `scale .96`. `transformOrigin: bottom left`.
- **Transition:** tween 0.16s, ease [0.23,1,0.32,1] (enter and exit).
- **Exit:** AnimatePresence; the click-catcher div is removed instantly.
- **Reduced motion:** not gated; in-app/OS reduce via MotionConfig → scale instant, opacity 0.16s.

#### SHT-17 Customize tint swatches
- **Where:** `src/components/CustomizePopover.tsx:38-46` (24px squares, radius 8px)
- **Trigger:** click → `setAppearance(item.id, { tint })` (live — the detail card's header gradient and tint class change immediately).
- **Animates:** selected ring `ring-2 ring-[var(--ink)] ring-offset-2` appears instantly; no hover, no press.
- **Transition:** none — instant.

#### SHT-18 Customize icon grid + environment pills
- **Where:** `src/components/CustomizePopover.tsx:55-62` (6-col icon grid), `:74-88` (env pills)
- **Trigger:** hover / click. Icon click → `setAppearance(item.id, { icon })` (detail badge glyph swaps, no pop). Env click → `setEnvironment` + reload.
- **Animates:** bg `#f5f5f8 → #eeeef2` on hover; selected = bg `var(--ink)`, text white.
- **Transition:** `transition-colors` 150ms cubic-bezier(0.4,0,0.2,1) (no qb-press here, so it works).
- **Reduced motion:** CSS → instant.

---

### NewItemSheet (new / edit item)

Opened by ⌘N (AppShell.tsx:177-179), add buttons (`setAddOpen(true)`), or Edit from DetailModal (SHT-15).

#### SHT-19 New-item overlay
- **Where:** `src/components/NewItemSheet.tsx:160-168`
- **Trigger:** open / close.
- **Animates:** `opacity 0 → 1` / exit `→ 0`; black/40, `backdrop-blur-[3px]`.
- **Transition:** tween 0.2s easeInOut.
- **Reduced motion:** unchanged.

#### SHT-20 New-item card enter/exit
- **Where:** `src/components/NewItemSheet.tsx:172-182` (466px, `max-h-88vh`, bg #e9e9ec, 8px padding frame, `rounded var(--r-modal)` 28px)
- **Trigger:** open / close (Esc, overlay, X, auto-close after submit).
- **Animates:** initial `{opacity 0, scale .93, y 12px}` → `{1, 1, 0}`; exit `{opacity 0, scale .97, y 6px}`; origin center.
- **Transition:** spring {duration 0.5, bounce 0.16} for all props (opacity springs too). Reduce path: tween 0.2s easeInOut.
- **Exit:** AnimatePresence `initial={false}` (only affects first app render).
- **Reduced motion:** OS reduce → opacity only, 0.2s. In-app only → scale/y instant, opacity spring.

#### SHT-21 Live ShaderGradient header
- **Where:** `src/components/NewItemSheet.tsx:184-188` (150px header), `src/components/ShaderHeader.tsx`
- **Trigger:** mounts with the sheet (lazy chunk — three.js loads on first open; until it paints, the baked CSS `coverGradient("mint", tint)` shows underneath).
- **Animates:** continuous WebGL ShaderGradient: plane, `animate="on"`, uSpeed 0.2, uStrength 3.6, uDensity 1.3, uFrequency 5.5, uAmplitude 1, brightness 1.25, camera azimuth 180 / polar 90 / distance 3.6, position (-1.4,0,0), rotation (0,10,50), reflection 0.1, env "city", grain off. Colours = `coverColors("mint", effectiveTint)`.
- **Transition:** shader time loop (infinite). Colour prop changes on tint pick — no tween library in `@shadergradient/react` dist, so expect a snap.
- **Exit:** unmounts with the card.
- **Reduced motion:** **none** — keeps animating under OS and in-app reduce.
- **Notes:** white legibility scrim over the bottom 2/3 (`:190`). The pop-in of the canvas when it first paints is visible on first open.

#### SHT-22 Preview icon pop
- **Where:** `src/components/NewItemSheet.tsx:199-207` (46px tile, white/75 + blur)
- **Trigger:** sheet mount.
- **Animates:** `scale .4 → 1`, `opacity 0 → 1`.
- **Transition:** spring {duration 0.55, bounce 0.45, delay 0.13}.
- **Reduced motion:** OS → `initial={false}`, duration 0. In-app only → scale instant, opacity spring.
- **Notes:** not keyed — changing type/confidential swaps the glyph (`defaultIcon(type, confidential)`) instantly with no re-pop (contrast SHT-30).

#### SHT-23 Live preview text
- **Where:** `src/components/NewItemSheet.tsx:208-221`
- **Trigger:** typing label/value, picking file, toggling confidential.
- **Animates:** title text = label or placeholder ("Name your item" / "Edit item") — colour `#28282d` vs `rgba(40,40,48,.42)` swap instantly; subtitle = value / placeholder / `•••••••••••` when confidential / file name / "No file chosen".
- **Transition:** none — instant.

#### SHT-24 Form body stagger
- **Where:** `src/components/NewItemSheet.tsx:40-41` (`FORM_STAGGER`, `FORM_ITEM`), `:226-231`, items `:234`, `:257`, `:350`
- **Trigger:** sheet mount.
- **Animates:** each FORM_ITEM `opacity 0 → 1`, `y 10px → 0`.
- **Transition:** tween 0.32s ease [0.23,1,0.32,1].
- **Stagger / sequencing:** `staggerChildren 0.06`, `delayChildren 0.16` → new item: type row 0.16s, fields block 0.22s, submit 0.28s. Edit mode (no type row): fields 0.16s, submit 0.22s.
- **Exit:** none of their own.
- **Reduced motion:** not gated; MotionConfig reduce → y instant, opacity tween stays.

#### SHT-25 Type segmented control (shared pill)
- **Where:** `src/components/NewItemSheet.tsx:233-255`, pill `:248`
- **Trigger:** click Note/Link/Code/Image/File (hidden when editing).
- **Animates:** ink pill `layoutId="type-seg"` slides/resizes to the chosen segment; label colour `#6e6e76 → white` instantly; unselected hover bg `#f4f4f6 → #eeeef2` instantly (no transition class); press scale .96 (qb-press).
- **Transition:** layout spring {stiffness 420, damping 34}.
- **Reduced motion:** MotionConfig reduce → layout animation skipped (pill jumps).
- **Notes:** same spring numbers as the sidebar nav pill `sb-nav` (Sidebar.tsx:123). Switching to Image/File swaps the Value textarea for the file picker instantly.

#### SHT-26 Text inputs focus (Label / Value / URL)
- **Where:** `src/components/NewItemSheet.tsx:259` (`autoFocus` label), `:264-270` (textarea, rows 2 or 4 for code)
- **Trigger:** focus.
- **Animates:** `qb-input` border `var(--border) → #cfcec6`, box-shadow `none → 0 0 0 3px rgba(11,11,12,.05)`.
- **Transition:** 140ms cubic-bezier(0.23,1,0.32,1).
- **Reduced motion:** CSS → instant.
- **Notes:** Label field autofocuses on open (React `autoFocus`; Radix auto-focus is prevented). Environment/Category use `Combobox` (covered elsewhere).

#### SHT-27 File picker button
- **Where:** `src/components/NewItemSheet.tsx:281-288` (dashed 42px button); edit-mode read-only row `:275-279`
- **Trigger:** click → native file dialog; label auto-fills from the file name if empty.
- **Animates:** press scale .96 (qb-press). Text "Choose a file…" → file name instantly.

#### SHT-28 Confidential switch
- **Where:** `src/components/NewItemSheet.tsx:303-324` (track 44×24, knob 18px)
- **Trigger:** click row.
- **Animates:** track bg `#dcdce1 ↔ var(--ink)`; knob `translateX(0) ↔ translateX(20px)`.
- **Transition:** track `transition-colors duration-200` = 200ms cubic-bezier(0.4,0,0.2,1); knob `transition-transform duration-200 ease-out` = 200ms cubic-bezier(0.23,1,0.32,1).
- **Reduced motion:** CSS → instant.
- **Notes:** no press feedback (row has no qb-press). Third distinct toggle implementation (see Surprises).

#### SHT-29 Colour swatches (NewItemSheet / NewEnvironmentModal / FolderEditor)
- **Where:** `src/components/NewItemSheet.tsx:330-345`; `NewEnvironmentModal.tsx:191-206`; `FolderEditor.tsx:123-138`
- **Trigger:** click.
- **Animates:** selected = `ring-2 ring-black/25 ring-offset-1 ring-offset-white` + Check icon (black/55) — appear instantly; press scale .96 (qb-press). Header tint class / gradient change instantly.
- **Transition:** press only (140ms).
- **Notes:** in NewItemSheet the default selected swatch is the category-derived tint until a tint is picked.

#### SHT-30 Submit → "Added to board" sequence
- **Where:** `src/components/NewItemSheet.tsx:118-153` (logic), button `:350-374`
- **Trigger:** "Add to board" / "Save changes" (disabled at `opacity .4` until label, category, environment and value/file are set).
- **Animates:**
  1. On success `done=true`: bg `var(--ink) → #3f9c6d` — **instant** (`transition-colors` overridden by qb-press).
  2. Label swap (`AnimatePresence mode="wait" initial={false}`): idle span (Plus/Check + "Add to board"/"Save changes") exits `opacity 1 → 0` (tween 0.12s easeInOut); then done span ("✓ Added to board" / "✓ Saved") enters `opacity 0 → 1`, `scale .6 → 1` with spring {duration 0.4, bounce 0.45}.
  3. New items only, and only if OS reduce is off: `mint(newId)` (row mint-in on the board — MintFlight, other section) and confetti `fire(innerWidth/2, innerHeight*0.42)`.
  4. Toast: green "Added to your board" (Sparkles) or "Changes saved" (Check).
  5. `await setTimeout(480)` → sheet closes (SHT-19/20 exit).
- **Stagger / sequencing:** `reload()` is awaited before step 1; steps 1-4 same tick; close at +480ms.
- **Exit:** sheet exit.
- **Reduced motion:** `reduce` (OS only) skips mint + confetti. In-app reduce → confetti and mint still fire; scale of the done label instant.
- **Notes:** errors are swallowed silently (`/* surfaced later */`) — the button just returns to enabled.

---

### NewEnvironmentModal

Opened from the sidebar: "+" next to "Environments" (Sidebar.tsx:140) or an environment row's edit (Sidebar.tsx:166).

#### SHT-31 Environment modal overlay + card
- **Where:** `src/components/NewEnvironmentModal.tsx:105-107` (overlay), `:110-116` (400px card, white, `max-h-90vh` scroll)
- **Trigger:** open / close.
- **Animates:** overlay opacity 0↔1 (black/40, blur 3px); card `{opacity 0, scale .93, y 12}` → rest; exit `{0, .97, 6}`.
- **Transition:** overlay tween 0.2s easeInOut; card spring {duration 0.45, bounce 0.16}; reduce path tween 0.2s.
- **Reduced motion:** as SHT-20.
- **Notes:** header = same live ShaderHeader as SHT-21 with `coverColors("environment", tint)` (`:120-124`), also not reduced-motion aware.

#### SHT-32 Environment header icon re-pop (keyed)
- **Where:** `src/components/NewEnvironmentModal.tsx:129-138` (`key={icon}`)
- **Trigger:** mount AND every icon pick (key change remounts; old tile removed instantly, no AnimatePresence).
- **Animates:** `scale .4 → 1`, `opacity 0 → 1`. Icon colour `TINTS[tint].tileInk` changes instantly on tint pick.
- **Transition:** spring {duration 0.55, bounce 0.45} (no delay, unlike SHT-22's 0.13s).
- **Reduced motion:** OS → no animation; in-app → scale instant, opacity spring.

#### SHT-33 Environment icon grid
- **Where:** `src/components/NewEnvironmentModal.tsx:167-184` (12 × 34px tiles)
- **Trigger:** hover / click.
- **Animates:** unselected hover bg `white → #fafafc` (instant); selected bg `var(--ink)`, white glyph, transparent border (instant); press scale .96.
- **Transition:** qb-press only.

#### SHT-34 Environment name validation + actions
- **Where:** `src/components/NewEnvironmentModal.tsx:153-161` (input, Enter submits), `:161` (duplicate line), `:210-228` (buttons), logic `:52-98`
- **Trigger:** typing a name that matches an existing env (case-insensitive) / Save / Delete.
- **Animates:** "That environment already exists." (11px, #b4424f) appears/disappears instantly; Save disabled `opacity .4`. Delete button hover bg `transparent → #b4424f/7%` — instant (qb-press overrides `transition-colors`).
- **Stagger / sequencing:** Create → green toast "“{name}” environment created", env becomes active, modal closes. Edit → "“{name}” updated". Delete → ConfirmDialog `Delete “{env}”?` / "Its N item(s) will move to “{target}”." or "This environment is empty." (danger) → rose toast "“{env}” deleted" → close.

---

### FolderEditor

Opened from a folder (category) card's "…" edit affordance on Home (Home.tsx:247 → `setEditingFolder`).

#### SHT-35 Folder editor overlay + card
- **Where:** `src/components/FolderEditor.tsx:91-93` (overlay), `:96-103` (420px card, `tint-{tint}` class)
- **Trigger:** open / close.
- **Animates / Transition:** identical to SHT-31 (overlay 0.2s; spring {0.45, bounce .16}; reduce tween 0.2s).
- **Notes:** header is only 100px (`:107-112`): cover image if set, else live ShaderHeader (`coverColors(folder, tint)`).

#### SHT-36 Folder live edits and actions
- **Where:** `src/components/FolderEditor.tsx:123-138` (tints), `:143-155` (cover), `:157-165` (Delete / Save), logic `:48-84`
- **Trigger:** tint click / Choose image / remove cover / Save / Delete.
- **Animates:** tint and cover are written to appearance **immediately** (live on the board behind the scrim and in the header) — instant swaps. Choose image → native picker → ImageCropper (SHT-40, aspect 1.5). Save with a new name → green toast "Folder renamed" then close; Save without rename just closes. Delete → (if confirmDelete) ConfirmDialog "Delete this folder?" / "Items in “{folder}” will move to Uncategorized." → rose toast "Folder deleted — items moved to Uncategorized" → close. Disabled buttons `opacity .5`.
- **Transition:** press qb-press only.

---

### ProfileEditor

Opened from the sidebar "you" card (Sidebar.tsx:176-178) or the Settings profile card (Settings.tsx:202-205). Two
separate instances exist (Sidebar.tsx:191, Settings.tsx:325).

#### SHT-37 Profile editor overlay + card
- **Where:** `src/components/ProfileEditor.tsx:53-55`, `:58-64` (380px card)
- **Animates / Transition:** identical to SHT-31.

#### SHT-38 Profile avatar pop
- **Where:** `src/components/ProfileEditor.tsx:72-74` (60px round Avatar, 3px white ring)
- **Trigger:** mount.
- **Animates:** `scale .6 → 1`, `opacity 0 → 1`.
- **Transition:** spring {duration 0.5, bounce 0.4}, no delay.
- **Reduced motion:** OS → `initial={false}`; in-app → scale instant, opacity spring.

#### SHT-39 Profile live preview + save
- **Where:** `src/components/ProfileEditor.tsx:68` (header gradient `linear-gradient(180deg, TINTS[tint].card, #fff)`), `:76-77` (name/status), `:95-103` (round 26px swatches), `:107-119` (photo/save)
- **Trigger:** typing / tint / photo / Save.
- **Animates:** header gradient, name ("Your name" placeholder), status ("Local on this Mac" placeholder) update instantly. Avatar (src/components/Avatar.tsx) background goes CSS gradient → baked ShaderGradient image when the async bake resolves (instant swap, no fade). Save → green toast "Profile updated" and close. Photo → ImageCropper (aspect 1, round).
- **Notes:** `profile.ts` persists to `localStorage["qb_profile_v1"]` (defaults `{name:"you", tint:"violet"}`); empty name saves as "you".

---

### ImageCropper

#### SHT-40 Cropper overlay + card
- **Where:** `src/components/ImageCropper.tsx:65-67` (overlay black/50, blur 3px), `:70-76` (460px card, radius 20px)
- **Trigger:** an image is chosen in FolderEditor (aspect 1.5) or ProfileEditor (aspect 1, round mask).
- **Animates:** overlay opacity 0↔1; card `{opacity 0, scale .94, y 10}` → rest; exit `{0, .97, 6}`.
- **Transition:** overlay tween 0.18s easeInOut; card spring {duration 0.4, bounce 0.14}.
- **Reduced motion:** no `useReducedMotion` here; MotionConfig reduce → scale/y instant, opacity spring.
- **Notes:** nested inside the parent editor's `Dialog.Root`, z-80 above it. Radix auto-focus is NOT prevented (focus lands on the X button).

#### SHT-41 Crop interactions
- **Where:** `src/components/ImageCropper.tsx:85-104`; react-easy-crop 6.0.2 CSS
- **Trigger:** drag image, pinch/wheel zoom, −/+ buttons.
- **Animates:** image follows pointer 1:1 (no easing; `will-change: transform`); cursor `move`; crop window = 1px white/50 border with `0 0 0 9999em rgba(0,0,0,.5)` mask (round for avatars); no grid. Zoom clamped 1–3, buttons step ±0.2; "%" label updates instantly. −/+ buttons: hover bg `white/15` instant, press .96.
- **Transition:** none on the crop itself.
- **Notes:** "Use image" disables (`opacity .5`) while the canvas crop (JPEG 0.82, max 640px) runs; Cancel closes.

---

### ConfirmDialog

#### SHT-42 Confirm overlay + card
- **Where:** `src/components/ConfirmDialog.tsx:31-33` (overlay black/40, blur 3px, z-70), `:36-42` (360px card, radius 20px, padding 20px)
- **Trigger:** any `await confirm({...})` (delete item, delete folder, delete env, import, clear all).
- **Animates:** overlay opacity 0↔1; card `{opacity 0, scale .94, y 10}` → rest; exit `{0, .97, 6}`.
- **Transition:** overlay tween 0.18s easeInOut; card spring {duration 0.4, bounce 0.14}.
- **Exit:** AnimatePresence; content is frozen from the last render (req is nulled immediately on close).
- **Reduced motion:** **never reduced.** `ConfirmProvider` is mounted in `main.tsx:29`, outside AppShell's MotionConfig, so the default `reducedMotion: "never"` applies (framer `MotionConfigContext.mjs`), and the component does not call `useReducedMotion`. Full scale/y motion even with OS or in-app reduce on.
- **Notes:** Radix focuses the first button (Cancel). Esc / overlay click = cancel.

#### SHT-43 Confirm buttons
- **Where:** `src/components/ConfirmDialog.tsx:45-55`
- **Trigger:** press.
- **Animates:** press scale .96 (qb-press). Confirm bg `#b4424f` for `tone: "danger"`, else `var(--ink)`. No hover states.

---

### Settings

**How it opens:** it is a route, not a modal — TanStack route `/settings` (src/router.tsx:14-18) rendered in the main card's
`<Outlet/>`. Entry point: the sidebar "Settings" `<Link to="/settings">` (Sidebar.tsx:115-127). No keyboard shortcut.
The route swap uses AppShell's page crossfade (AppShell.tsx:198-208: opacity 0→1 + blur 6px→0.01px, 0.24s EASE,
`AnimatePresence mode="wait"` — shell section) and the sidebar `layoutId="sb-nav"` pill slides to the Settings row
(spring 420/34 — sidebar section).

#### SET-01 Profile card
- **Where:** `src/routes/Settings.tsx:202-213`
- **Trigger:** hover / press / click (opens ProfileEditor, SHT-37).
- **Animates:** bg `white → #fafafc` on hover (instant, no transition class); press scale .96 (qb-press).
- **Transition:** qb-press 140ms.

#### SET-02 Stat tiles rolling numbers
- **Where:** `src/routes/Settings.tsx:216-220`, `Stat` `:448-457` (22px extrabold `SlotText`)
- **Trigger:** item counts change while Settings is open (import, clear all, items added from tray/summon). **Not on mount** (slot-text React wrapper builds statically on mount and only animates on later `text` changes).
- **Animates:** per-character vertical roll: new glyph slides in from above (`direction: "down"`), old slides out (exitOffset 50), springy overshoot; cell width animates when digit count changes.
- **Transition:** slot-text 0.3.1 defaults (dist/slotText.js:14-24): duration 300ms, stagger 45ms per char, easing cubic-bezier(0.34,1.56,0.64,1), colorFade 280ms; width transition `max(140, d*0.6 or d*0.45)ms cubic-bezier(0.2,0,0,1)`.
- **Reduced motion:** slot-text has no reduce logic; CSS `[data-reduce-motion]` / OS media query force its inline transitions to 0.01ms (stylesheet `!important` beats inline).

#### SET-03 Toggle switch (Settings)
- **Where:** `src/routes/Settings.tsx:480-492`; used for Confirm before deleting, Launch at login, Reduce motion, Tactile sounds, Clipboard history, Lock on focus loss
- **Trigger:** click.
- **Animates:** track bg `#d8d8de ↔ var(--ink)` — **instant** (qb-press overrides `transition-colors`); knob (18px, `shadow-sm`) `left 3px ↔ 21px`; press scale .96 on the track.
- **Transition:** knob `transition-all duration-200` = 200ms cubic-bezier(0.4,0,0.2,1) (CSS `left`).
- **Reduced motion:** CSS → instant.
- **Notes:** Launch at login is optimistic: flips immediately, and if `setAutostart` throws it flips back (knob slides back) with no toast (`:41-48`).

#### SET-04 Segmented control (Density, Auto-hide secrets)
- **Where:** `src/routes/Settings.tsx:494-509`; uses at `:240-247` (Comfortable/Compact) and `:262-271` (15s/30s/1m/5m)
- **Trigger:** click / hover.
- **Animates:** selected segment `bg white + shadow-sm + ink text`; others `muted → ink` on hover. All **instant** (qb-press overrides `transition-colors`); no sliding pill. Press scale .96.
- **Notes:** density change re-lays the board (density CSS — board section).

#### SET-05 Launch environment Select
- **Where:** `src/routes/Settings.tsx:227-231`; `src/components/Select.tsx`
- **Trigger:** click trigger; pick option; pointerdown outside closes.
- **Animates:** chevron `rotate 0 → 180°` (`transition-transform` 150ms cubic-bezier(0.4,0,0.2,1)); dropdown (`shadow-pop`, radius 12px, max-h 220px, `top: calc(100% + 5px)`, right-aligned) appears/disappears **instantly** (no animation); option hover bg `#f6f6f9` instant; selected row bg `#f1f1f5` + Check. Trigger press .96.

#### SET-06 Backup button phase swap (Export / Import)
- **Where:** `src/routes/Settings.tsx:379-446` (`BackupButton`, min-width 112px, h 32px); instances `:286-305`
- **Trigger:** phase `idle → working → done → idle`.
- **Animates:** `AnimatePresence mode="wait" initial={false}`: outgoing span `opacity 1 → 0`, `blur(0.01px) → blur(4px)`, `y 0 → -3px`; incoming `opacity 0 → 1`, `blur(4px) → blur(0.01px)`, `y 3px → 0`. Contents: idle = Download/Upload icon + "Export…"/"Import…"; working = spinning RefreshCw (`animate-spin` 1s linear infinite) + "Working…"; done = check + "Exported"/"Imported" + count.
- **Transition:** tween 0.18s ease [0.2,0,0,1] (each half; wait mode → 0.36s total swap).
- **Stagger / sequencing:** done → idle after `setTimeout(2600)` (`:94`, `:162`).
- **Exit:** wait-mode crossfade.
- **Reduced motion:** OS reduce (`useReducedMotion`) → opacity-only swap with duration 0, spinner not spinning. In-app reduce only → y instant, opacity/blur still 0.18s, spinner CSS animation forced to 0.01ms/1 iteration.
- **Notes:** button width changes instantly with content (no layout animation).

#### SET-07 Backup "done" check + count
- **Where:** `src/routes/Settings.tsx:425-436`
- **Trigger:** phase → done.
- **Animates:** Check `scale .25 → 1`, `opacity 0 → 1`, `blur(4px) → blur(0.01px)`; count rendered with `SlotText`.
- **Transition:** spring {duration 0.45, bounce 0.4}, concurrent with the parent swap enter.
- **Reduced motion:** OS → opacity only, duration 0.
- **Notes:** the code comment promises a "count-up", but the done span (and its SlotText) mounts with the final count already set, and slot-text does not animate on mount → **the number appears static**.

#### SET-08 Backup button done colours
- **Where:** `src/routes/Settings.tsx:413-416`
- **Trigger:** phase done / back to idle.
- **Animates:** border `var(--border) → #cfe6d8`, bg `white → #e9f4ee`, text `ink → #3f7a57`.
- **Transition:** intended `transition-colors duration-300`, but qb-press on the same element overrides it → **instant**.

#### SET-09 Export feedback
- **Where:** `src/routes/Settings.tsx:59-100`
- **Trigger:** "Export…".
- **Animates (user-visible):** native save dialog (`quickboard-backup.json`); cancel → nothing. Dialog error → rose toast "Couldn't open the save dialog". Success → SET-06/07 + green toast "Exported N text item(s)" (N = non-confidential Text items with a value). Write failure → phase back to idle + rose toast "Couldn't save backup".

#### SET-10 Import feedback
- **Where:** `src/routes/Settings.tsx:102-171`; messages from `src/lib/backup.ts:70-129`
- **Trigger:** "Import…".
- **Animates (user-visible):** file picker; picker error → rose "Couldn't open the file picker". Parse errors (rose toast, message verbatim): "This file isn't valid JSON — it may be corrupted or not a quickboard backup." / "This doesn't look like a quickboard backup." / "Unsupported backup version {v} — this quickboard expects version 1." / "This backup is missing its items list." / fallback "Couldn't read that backup file". Nothing importable → rose "Nothing to import — N entry is a file or confidential item" (or "entries are files or confidential items") or "This backup has no text items". Otherwise ConfirmDialog "Import backup?" / "Import N text item(s)? M entry/entries will be skipped (files and confidential items)." / "Import" (ink tone). Then SET-06 working → done; green toast "Imported N text item(s) · D duplicate(s) skipped · S not importable" (only non-zero parts). Failure → rose "Couldn't finish importing". Stat tiles roll (SET-02).

#### SET-11 Clear all data
- **Where:** `src/routes/Settings.tsx:173-192`, button `:308-310`
- **Trigger:** "Clear…" (disabled `opacity .4` when there are no items or busy).
- **Animates:** ConfirmDialog "Clear all data?" / "Every item will be permanently deleted. This can't be undone." / "Delete everything" (danger) → items deleted one by one → rose toast "All data cleared" (Trash2) → stat tiles roll to 0.

#### SET-12 Updates section
- **Where:** `src/routes/Settings.tsx:330-373`
- **Trigger:** "Check for updates"; updater status changes.
- **Animates:** RefreshCw `animate-spin` (360°/1s linear infinite) while `checking`, label "Checking…"; button disabled `opacity .5`. Status lines appear/disappear instantly: "You're on the latest version." (#3f7a57), "Update installed — quit quickboard and reopen it to finish.", "Couldn't check for updates — {error}." (#b4424f). Available: "Version X available" row with "Install & restart" → "Installing…" → "Restarting…"; subtitle "Downloading… NN%" updates as text (no bar, no tween).
- **Reduced motion:** spin forced to 0.01ms under CSS reduce.

#### SET-13 Onboarding "Replay" button
- **Where:** `src/routes/Settings.tsx:317-321`
- **Trigger:** hover / click → `window.dispatchEvent(new Event("qb:replay-onboarding"))` (opens ONB-02).
- **Animates:** `qb-shine` sheen: `::after` gradient `translateX(-130%) → 130%` on hover (reverses on leave); press scale .96.
- **Transition:** sheen `transform 0.7s cubic-bezier(0.23,1,0.32,1)` (index.css:156-166).
- **Reduced motion:** OS media query hides the sheen (`display:none`); in-app reduce → 0.01ms.

#### SET-14 Reduce motion toggle (what it actually switches)
- **Where:** `src/routes/Settings.tsx:249-251` → `settings.reduceMotion` → AppShell.tsx:73 (`data-reduce-motion`) and :191 (MotionConfig "always").
- **Trigger:** toggle.
- **Animates:** CSS side takes effect immediately everywhere. framer side only affects motion components **mounted after** the change (VisualElement reads the config at construction), and never affects `useReducedMotion()` gates, `useSpring` values, ConfirmDialog, Confetti/Toast (outside MotionConfig) or ShaderHeader.

---

### Onboarding

#### Trigger, reset and how to re-show it
- Mounted once in AppShell (`src/components/AppShell.tsx:220`), inside MotionConfig, as `absolute inset-0 z-[100]` over the whole window (above modals z-50..80, below confetti z-400).
- Shows on mount when `localStorage["qb_onboarded_v1"]` is absent (Onboarding.tsx:11, :131). Set to `"1"` by `finish()` (`:142-145`) — reached by **Skip** (beats 0-4) or **Open quickboard** (beat 5).
- Replay: Settings → About → "Replay" dispatches `qb:replay-onboarding` (`:132-137`) → beat reset to 0, saved item cleared, overlay shown. The flag is not cleared and nothing else is reset. **Every replay that goes through "Save it" adds another real item** (Personal / Uncategorized).
- Fresh identity: localStorage lives in the WKWebView data store keyed by the app's bundle/executable name, separate from the
  SQLite DB. This worktree's build uses identifier `tech.treshnanda.quickboard.m0ref` (tauri.conf.json:5, uncommitted) and
  keyring service `quickboard-m0ref` (lib.rs:69). On this Mac the dirs are `~/Library/WebKit/quickboard-m0ref/` (created 2026-12-18),
  `~/Library/WebKit/quickboard/` (dev binary) and `~/Library/WebKit/tech.treshnanda.quickboard/` (release); app data at
  `~/Library/Application Support/tech.treshnanda.quickboard.m0ref/quickboard.db`. A never-launched identity → empty localStorage →
  onboarding shows on first launch. To re-show from scratch: quit the app, delete the matching `~/Library/WebKit/<name>/` folder
  (wipes `qb_onboarded_v1` plus all other `qb_*` keys: settings, profile, environments, appearance, tray, clipboard), optionally
  delete the `.m0ref` Application Support folder (+ the `quickboard-m0ref` keychain entry) for an empty board, then relaunch.
  Lighter options: run `localStorage.removeItem("qb_onboarded_v1"); location.reload()` in the webview devtools, or use Settings → Replay
  (no restart; flag and data are kept).
- Note: `show` starts `false` and flips to `true` in an effect, so on first launch the board paints for a frame and the overlay then fades in over 0.45s.

#### Beats in order (BEATS = 6; `go(±1)` clamps 0..5; progress dots show all 6)
| # | Component | Content | Advance |
|---|---|---|---|
| 0 | `Hello` (`:215-241`) | Logo (`/quickboard-logo.svg`, 96px, radius 26) flips in; wordmark "quickboard" (34px); "Save anything once. Summon it back to your cursor in seconds." | **Get started** → beat 1 |
| 1 | `SaveBeat` (`:298-414`) | "Save your first thing"; "Give it a name, then the value you'll paste later."; inputs "Name (e.g. Work email)" (autofocus) + "Value (the text, link, or address)"; live card preview | **Save it** or Enter in either input (needs non-empty value; empty = silent no-op) → `addText(label, "Uncategorized", "Personal", false, value)` (label = name or first line of value ≤48 chars or "My first note") → stamp → +720ms → beat 2 |
| 2 | `SummonBeat` (`:416-481`) | Keycaps ⌥ + Space; "Now summon it"; "Press ⌥Space anywhere and “{name}” will appear." | Real global `summon:open` event (lib.rs:354, emitted when the ⌥Space panel shows) → "There it is" / "Summoned from anywhere, dropped right where you need it." + card materialises + **Got it** → beat 3. Or **Skip for now** → beat 3 |
| 3 | `TrayBeat` (`:483-540`) | Keycaps ⌥ + ⇧ + Space; "One more: the tray"; "A staging area for things on the move. Press ⌥⇧Space and it appears beside your work." | Real `tray:open` event (commands.rs:802, `show_tray`) via the hotkey or **Show me instead** (`invoke("show_tray")`) → "There's your tray" / "It floats beside your work. Drop in files and images, sort them into lanes, then send a whole lane to your board in one step." + **Got it** → beat 4. Or **Skip for now** → beat 4 |
| 4 | `SetupBeat` (`:575-635`) | "A couple of quick switches"; "So quickboard can do its thing."; rows: "Let quickboard paste for you / Needed to paste at your cursor" [Enable → opens macOS Accessibility settings; polled every 2000ms], "Launch with your Mac / Always a keystroke away" [toggle → setAutostart], "Remember what you copy / Clipboard history, passwords skipped" [toggle → setting] | **Continue** → beat 5 |
| 5 | `Finish` (`:729-772`) | Check hero; "You're all set"; "Save anything, then summon it anywhere with ⌥Space."; self-typing LoopingCard | **Open quickboard** → confetti → +280ms → `finish()` |

Global controls: **Skip** (top-right, beats 0-4) → `finish()` immediately. **← Back** (bottom-left, beats 1-4) → `go(-1)`. No keyboard navigation other than Enter in SaveBeat.

#### ONB-01 Overlay enter/exit
- **Where:** `src/components/Onboarding.tsx:148-155`; static bg `linear-gradient(155deg,#fef8fb 0%,#faf8fe 50%,#f7fbff 100%)` (`:157`)
- **Trigger:** show (first launch / replay) / `finish()`.
- **Animates:** enter `opacity 0 → 1`; exit `opacity 0`, `scale 1 → 1.05`, `filter blur(0) → blur(10px)`.
- **Transition:** tween 0.45s ease OUT [0.23,1,0.32,1] (both).
- **Exit:** AnimatePresence.
- **Reduced motion:** not gated. In-app/OS (MotionConfig) → exit scale instant, opacity + blur still 0.45s.

#### ONB-02 Ambient orbs drift
- **Where:** `src/components/Onboarding.tsx:65-69` (`ORBS`), `:84-91`
- **Trigger:** while overlay is shown (rendered only when OS reduce is off, `:158`).
- **Animates:** 3 blurred discs (opacity .24, `blur(64px)`): #f6b9d2 320px at (8%,16%), #c3a9ef 280px at (64%,8%), #aac6f6 300px at (70%,58%). Each loops `x [0, dx, 0]`, `y [0, dy, 0]`, `scale [1, 1.12, 1]` with (dx,dy) = (40,30), (-36,44), (30,-40) px.
- **Transition:** keyframes, duration 13s / 16s / 15s, `repeat: Infinity`, ease "easeInOut" per segment (3 keyframes evenly timed).
- **Reduced motion:** OS → not rendered. In-app only → rendered but x/y/scale frozen at the first keyframe (`type:false`).

#### ONB-03 Orb field cursor parallax
- **Where:** `src/components/Onboarding.tsx:72-83`
- **Trigger:** `mousemove` anywhere in the window.
- **Animates:** whole orb layer `x, y = (0.5 − cursor/viewport) × 44px` (range ±22px, opposite the cursor).
- **Transition:** `useSpring` {stiffness 48, damping 18} on each axis.
- **Reduced motion:** OS → not rendered. In-app → **still active** (useSpring is not affected by MotionConfig).

#### ONB-04 Radial highlight breathing
- **Where:** `src/components/Onboarding.tsx:159-164` (`radial-gradient(820px circle at 50% 40%, rgba(255,255,255,.6), transparent 62%)`)
- **Animates:** `opacity [.65, 1, .65]`, `scale [1, 1.05, 1]`.
- **Transition:** 7s, repeat Infinity, easeInOut.
- **Reduced motion:** OS → `animate` undefined (static at full opacity). In-app only → scale frozen, opacity keeps breathing.

#### ONB-05 Diagonal light sweep
- **Where:** `src/components/Onboarding.tsx:165-172` (`linear-gradient(115deg, transparent 36%, rgba(255,255,255,.4) 50%, transparent 64%)`)
- **Animates:** `x -35% → 35%`, back and forth.
- **Transition:** 10s, repeat Infinity, `repeatType: "mirror"`, easeInOut.
- **Reduced motion:** OS → not rendered. In-app → frozen at -35%.

#### ONB-06 Skip button
- **Where:** `src/components/Onboarding.tsx:174-178` (top-right, 12px, #7c7689)
- **Trigger:** hover / tap / click (beats 0-4 only).
- **Animates:** hover `scale 1 → 1.04` + bg `transparent → black/5`; tap `scale .94`.
- **Transition:** scale = framer default → spring {stiffness 550, damping 30}; bg `transition-colors` 150ms cubic-bezier(0.4,0,0.2,1).
- **Exit:** mounts/unmounts instantly (no AnimatePresence) when entering/leaving beat 5.
- **Reduced motion:** MotionConfig → scale instant.

#### ONB-07 Back button
- **Where:** `src/components/Onboarding.tsx:204-208` (bottom-left "← Back", #9a93a8)
- **Trigger:** hover / click (beats 1-4).
- **Animates:** hover `x 0 → -2px`; colour `#9a93a8 → #1f2024`.
- **Transition:** x framer default spring {500, 25}; colour 150ms cubic-bezier(0.4,0,0.2,1).
- **Exit:** instant mount/unmount.

#### ONB-08 Progress dots
- **Where:** `src/components/Onboarding.tsx:198-202` (6 dots, h 7px, gap 8px, in a 64px row)
- **Trigger:** beat change.
- **Animates:** active `width 7 → 24px`, `backgroundColor rgba(31,32,36,.16) → #1f2024`; previous dot reverses.
- **Transition:** SETTLE spring {460, 30} (width and colour).
- **Reduced motion:** MotionConfig → width instant (positional key), colour still springs.

#### ONB-09 Beat transition (container)
- **Where:** `src/components/Onboarding.tsx:20-25` (`container`), `:184-193` (`AnimatePresence mode="wait" custom={dir}`, `key={beat}`)
- **Trigger:** `go(±1)`.
- **Animates:** enter `{opacity 0, scale .86}` → center `{opacity 1, scale 1}`; exit `{opacity 0, scale 1.14}` (zooms "through" the screen).
- **Transition:** center tween 0.5s OUT; exit tween 0.34s IN [0.5,0,0.78,0].
- **Stagger / sequencing:** wait mode → old beat exits fully (0.34s) before the new one mounts. Variant children staggered `staggerChildren 0.07`, `delayChildren 0.08` → child *i* starts at 0.08 + 0.07·i s (DOM order). Children have no exit variant; they ride the container.
- **Exit:** as above.
- **Reduced motion:** not gated; MotionConfig → scale instant, opacity tween remains.
- **Notes:** `dir`/`custom` is passed but the variants are static objects, so back and forward look identical.

#### ONB-10 Rise (staggered block entrance)
- **Where:** `src/components/Onboarding.tsx:26-36` (`rise`, `Rise`)
- **Trigger:** beat enter (variant propagation).
- **Animates:** `opacity 0 → 1`, `y 18px → 0`, `filter blur(6px) → blur(0)`.
- **Transition:** tween 0.52s OUT.
- **Stagger / sequencing:** per beat (index order → delay 0.08 + 0.07i): Hello: logo 0.08, tagline 0.15, button 0.22. Save: subtitle 0.08, inputs 0.15, button 0.22. Summon: keycaps 0.08, headline 0.15, subtitle 0.22, "Skip for now" 0.29. Tray: keycaps 0.08, headline 0.15, subtitle 0.22, links 0.29. Setup: subtitle 0.08, rows 0.15/0.22/0.29, Continue 0.36. Finish: subtitle 0.08, LoopingCard 0.15, button 0.22.
- **Reduced motion:** MotionConfig → y instant; opacity/blur still animate.

#### ONB-11 KineticText headline cascade
- **Where:** `src/components/Onboarding.tsx:45-62`
- **Trigger:** mount of the headline (not part of variant stagger; starts as the beat mounts).
- **Animates:** each character `y 18px → 0`, `opacity 0 → 1`, `blur(5px) → blur(0)`.
- **Transition:** tween 0.5s OUT, delay `base + i × 0.028s`.
- **Stagger / sequencing:** "quickboard" base 0.35 (10 chars, last starts 0.602s, done ≈1.10s); "Save your first thing" base 0.12 (21 chars, done ≈1.18s); "A couple of quick switches" base 0.12 (26 chars, done ≈1.32s); "You're all set" base 0.12 (14 chars, done ≈0.98s).
- **Reduced motion:** not gated; MotionConfig → y instant, opacity/blur cascade remains.

#### ONB-12 PrimaryButton (Get started / Save it / Got it / Continue / Open quickboard)
- **Where:** `src/components/Onboarding.tsx:97-117` (pill, bg #1f2024, `boxShadow 0 8px 24px -8px rgba(0,0,0,.55)`, mt 32px)
- **Trigger:** hover / press.
- **Animates:** hover `y 0 → -2px`; tap `scale .96`; arrow `x 0 → 3px`; shine bar (1/3 width, `skew-x-12`, white/25, blur-md) `x -160% → 560%`.
- **Transition:** button + arrow SETTLE spring {460, 30}; shine tween 0.7s OUT.
- **Exit:** on hover-end everything returns to `rest` with the same transitions — the shine sweeps back right-to-left across the button.
- **Reduced motion:** MotionConfig → all of these are transforms → instant (shine jumps, no sweep).

#### ONB-13 Hello logo flip, glow and float
- **Where:** `src/components/Onboarding.tsx:39-42` (`logoIn`), `:218-233`
- **Trigger:** beat 0 enter (logo is the first variant child → starts at 0.08s).
- **Animates:** wrapper `opacity 0 → 1`, `scale .55 → 1`, `rotateY -95° → 0` (`transformPerspective: 800`). Glow (176px purple radial, blur-3xl) `opacity [0, .85, .5]`, `scale [.5, 1.15, 1]`. Logo image `y [0, -7px, 0]` forever.
- **Transition:** flip spring {stiffness 190, damping 15}; glow tween 1.3s OUT delay 0.1s; float 4.6s easeInOut repeat Infinity delay 0.7s.
- **Reduced motion:** MotionConfig → flip/scale/float instant (float frozen), opacity animates; glow opacity animates, scale instant.

#### ONB-14 SaveBeat input focus
- **Where:** `src/components/Onboarding.tsx:319`, `:328-346`
- **Trigger:** focus.
- **Animates:** `scale 1 → 1.012`, `boxShadow none → 0 0 0 4px rgba(31,32,36,.07), 0 8px 22px -12px rgba(0,0,0,.28)`; reverses on blur.
- **Transition:** SETTLE spring {460, 30}.
- **Reduced motion:** MotionConfig → scale instant, shadow springs.

#### ONB-15 SaveBeat live card preview appear/disappear
- **Where:** `src/components/Onboarding.tsx:349-369` (64px slot, `perspective 900`)
- **Trigger:** first character typed in either input (`hasContent`); clearing both removes it.
- **Animates:** enter `{opacity 0, rotateX -55°, y 24px, scale .9}` → `{1, 0°, 0, 1}` (flips up toward the viewer); exit `{opacity 0, scale .9}`. Card shows icon Link2 if value starts with `http(s)://`/`www.` else StickyNote; name or "Untitled", value or "…".
- **Transition:** spring {stiffness 280, damping 18} (enter and exit).
- **Reduced motion:** MotionConfig → rotate/y/scale instant, opacity springs.

#### ONB-16 OnboardCard tilt + sheen (SaveBeat, SummonBeat, LoopingCard)
- **Where:** `src/components/Onboarding.tsx:252-296` (280px card, radius 15px, `boxShadow 0 22px 46px -18px rgba(0,0,0,.42)`)
- **Trigger:** mouse move over the card / leave.
- **Animates:** `rotateY = (px − .5) × 18°`, `rotateX = (.5 − py) × 18°` (±9°), `transformPerspective 800`; sheen `radial-gradient(170px circle at sx% sy%, rgba(167,139,250,.18), transparent 62%)` follows the pointer. Leave → rotations back to 0; sheen stays at the last position.
- **Transition:** rotations `useSpring` {stiffness 200, damping 16}; sheen position unsprung (1:1).
- **Reduced motion:** OS → handler returns early (no tilt/sheen). In-app → **still active** (motion values bypass MotionConfig).

#### ONB-17 Stamp: card squash
- **Where:** `src/components/Onboarding.tsx:357-367`
- **Trigger:** Save it / Enter with a value (`stamping = true`).
- **Animates:** `scaleX [1, .98, 1.09, .98, 1]`, `scaleY [1, .98, .87, 1.04, 1]` (squash-and-stretch), plus rotateX 0, y 0, opacity 1.
- **Transition:** keyframes 0.55s, `times [0, .18, .38, .62, 1]`, ease "easeInOut".
- **Stagger / sequencing:** impact frame (t=.38 → 0.209s) lines up with the badge landing (ONB-21).
- **Reduced motion:** MotionConfig → squash skipped.

#### ONB-18 Stamp: green impact flash
- **Where:** `src/components/Onboarding.tsx:376`
- **Animates:** full-card overlay #3f7a57 `opacity [0, .16, 0]`.
- **Transition:** 0.5s, `times [0, .3, 1]`, ease OUT, delay 0.14s.
- **Reduced motion:** unaffected (opacity).

#### ONB-19 Stamp: shockwave ring
- **Where:** `src/components/Onboarding.tsx:378`
- **Animates:** 48px ring, 2px #3f7a57 border: `scale [.5, 1, 2.4]`, `opacity [0, .85, 0]`.
- **Transition:** 0.6s, `times [0, .25, 1]`, ease OUT, delay 0.16s.
- **Reduced motion:** MotionConfig → scale frozen at 2.4 instantly, opacity still plays.

#### ONB-20 Stamp: particle burst
- **Where:** `src/components/Onboarding.tsx:380-391`
- **Animates:** 7 dots (6px, #3f7a57) at angle `i/7 × 2π`: `x, y 0 → cos/sin × 50px`, `opacity [0, 1, 0]`, `scale [1, 1, .3]`.
- **Transition:** 0.55s ease OUT, delay 0.2s.
- **Reduced motion:** MotionConfig → positions/scale instant, opacity flash remains.

#### ONB-21 Stamp: badge slam
- **Where:** `src/components/Onboarding.tsx:393-401` (48px green circle, white Check 24px, `boxShadow 0 10px 22px -6px rgba(63,122,87,.75)`)
- **Animates:** `scale 1.9 → 1`, `opacity 0 → 1`, `rotate -18° → -7°` (lands tilted).
- **Transition:** spring {stiffness 520, damping 12, delay 0.1} (bouncy overshoot; opacity also springs).
- **Exit:** whole stamp group sits inside the card; it disappears with the beat exit.
- **Reduced motion:** MotionConfig → scale/rotate instant.

#### ONB-22 SaveBeat → Summon hand-off timer
- **Where:** `src/components/Onboarding.tsx:304-317`, `:187`
- **Trigger:** save.
- **Stagger / sequencing:** `setTimeout(720ms)` after click → `onSaved` → `reload()` (board refresh) + `go(1)` → beat exit 0.34s → SummonBeat enter. The item is written to the DB before the timer (errors ignored).
- **Notes:** the timer is not cleared on unmount (Skip during the 720ms still advances the hidden beat state).

#### ONB-23 Keycap idle bob (Summon + Tray)
- **Where:** `src/components/Onboarding.tsx:243-249` (`Keycap` 48px, radius 12, `boxShadow 0 3px 0 rgba(0,0,0,.08), 0 6px 16px -6px rgba(0,0,0,.35)`), `:431` (Summon), `:500` (Tray)
- **Trigger:** beat shown, not yet summoned.
- **Animates:** keycap group `y [0, -6px, 0]`.
- **Transition:** 1.8s easeInOut, repeat Infinity.
- **Reduced motion:** MotionConfig → frozen.

#### ONB-24 Keycap squash + ring on summon (Summon + Tray)
- **Where:** `src/components/Onboarding.tsx:428-431` (Summon), `:497-500` (Tray)
- **Trigger:** `summon:open` / `tray:open` Tauri event.
- **Animates:** keycap group `scaleY [1, .76, 1]`, `y [0, 5px, 0]` (key press); ring (inset −20px, radius 20, 2px #b9a6e8) `scale .85 → 1.45`, `opacity .85 → 0`.
- **Transition:** squash 0.42s OUT (keyframes); ring 0.55s OUT.
- **Exit:** ring stays mounted at opacity 0. State never resets — later summons don't replay it.
- **Reduced motion:** MotionConfig → squash/scale instant; ring opacity fade remains.

#### ONB-25 Headline swap (Summon + Tray)
- **Where:** `src/components/Onboarding.tsx:438-442` ("Now summon it" → "There it is"), `:509-513` ("One more: the tray" → "There's your tray")
- **Trigger:** the events above.
- **Animates:** `AnimatePresence mode="wait"`: exit `opacity 0, y -6px, blur(5px)`; enter from `opacity 0, y 8px, blur(5px)` → `1, 0, blur(0)`. The subtitle under it swaps text instantly.
- **Transition:** tween 0.26s OUT each half.

#### ONB-26 Summoned card materialise
- **Where:** `src/components/Onboarding.tsx:450-462` (92px slot)
- **Trigger:** `summon:open`.
- **Animates:** card wrapper `opacity 0 → 1`, `scale .25 → 1`, `blur(12px) → blur(0)`.
- **Transition:** spring {stiffness 230, damping 17} (all props).
- **Reduced motion:** MotionConfig → scale instant; opacity/blur spring.

#### ONB-27 Light burst behind summoned card
- **Where:** `src/components/Onboarding.tsx:454`
- **Animates:** 240px white disc, blur-2xl: `opacity 1 → 0`, `scale .3 → 2.2`.
- **Transition:** tween 0.7s OUT.

#### ONB-28 Portal rings
- **Where:** `src/components/Onboarding.tsx:456-458`
- **Animates:** 3 rings (112px, 1px #b9a6e8): `scale .4 → 2.6 / 3.4 / 4.2`, `opacity .6 → 0`.
- **Transition:** tween OUT, durations 0.85 / 0.97 / 1.09s, delays 0 / 0.05 / 0.10s.

#### ONB-29 "Got it" pop-in (Summon + Tray)
- **Where:** `src/components/Onboarding.tsx:465-471`, `:521-527`
- **Trigger:** summoned / tray shown.
- **Animates:** wrapper `opacity 0 → 1`, `scale .85 → 1`.
- **Transition:** POP spring {360, 15}, delay 0.18s.
- **Notes:** the "Skip for now" / "Show me instead" links (`:472-478`, `:528-537`) unmount instantly at the same moment (no exit). Links: colour `#9a93a8` (or #6b4ea8 for "Show me instead") → `#1f2024` on hover, `transition-colors` 150ms.

#### ONB-30 SetupRow hover + "on" glow
- **Where:** `src/components/Onboarding.tsx:550-573` (rows radius 14, white/70 + backdrop blur)
- **Trigger:** hover; the row's switch turning on/off.
- **Animates:** hover `x 0 → 2px`; boxShadow off `inset 0 0 0 1px rgba(0,0,0,.05), 0 0 0 0 rgba(0,0,0,0)` ↔ on `inset 0 0 0 1px rgba(63,122,87,.4), 0 12px 26px -12px rgba(63,122,87,.55)`.
- **Transition:** SETTLE spring {460, 30} for both.
- **Reduced motion:** MotionConfig → x instant; shadow springs.
- **Notes:** rows also take the `rise` variant from the container (stagger 0.15/0.22/0.29s).

#### ONB-31 SetupRow icon chip pulse
- **Where:** `src/components/Onboarding.tsx:559-565` (36px chip)
- **Trigger:** `on` changes (and once on mount if already on — no `initial`, so the keyframes run on mount).
- **Animates:** bg `rgba(0,0,0,.04) → #d8efe1`, icon colour `#1f2024 → #347a55`, `scale [1, 1.28, 1]` when turning on; turning off → colours back, scale 1 (no pulse).
- **Transition:** 0.42s OUT (keyframes for scale).
- **Reduced motion:** MotionConfig → pulse skipped; colours tween.

#### ONB-32 Accessibility "Enable" → check badge
- **Where:** `src/components/Onboarding.tsx:580-590` (poll), `:609-620`
- **Trigger:** `invoke("accessibility_trusted")` polled on mount and every 2000ms; "Enable" opens System Settings (`open_accessibility_settings`).
- **Animates:** Enable pill (#1f2024): hover `y -1px`, tap `scale .94`. When trusted: `AnimatePresence mode="wait"` — Enable has no exit, so it is removed instantly; badge (24px green circle, Check 13px) enters `scale 1.7 → 1`, `opacity 0 → 1`, `rotate -16° → 0`; inner ring `scale .8 → 2.3`, `opacity .9 → 0`.
- **Transition:** Enable hover/tap = framer defaults (y spring {500, 25}; scale spring {550, 30}); badge spring {520, 12}; ring tween 0.6s OUT.
- **Stagger / sequencing:** worst-case 2s detection lag after the user grants permission.

#### ONB-33 Onboarding toggle
- **Where:** `src/components/Onboarding.tsx:542-548` (track 44×26, knob 20px); used for "Launch with your Mac" (`:623`, calls `setAutostart`) and "Remember what you copy" (`:626`)
- **Trigger:** click.
- **Animates:** track `backgroundColor rgba(0,0,0,.14) ↔ #3f7a57` (inline style); knob `left 3px ↔ 21px` via `layout`; tap `scale .9`.
- **Transition:** track `transition-colors` 150ms cubic-bezier(0.4,0,0.2,1); knob layout spring {stiffness 620, damping 32}; tap scale framer default spring {550, 30}.
- **Reduced motion:** MotionConfig → layout skipped (knob jumps), tap scale instant; CSS reduce → colour instant.

#### ONB-34 "All systems go" bloom
- **Where:** `src/components/Onboarding.tsx:599-607`
- **Trigger:** accessibility trusted AND autostart on AND clipboard history on (conditional mount, no AnimatePresence; replays each time the condition becomes true again).
- **Animates:** 208×96px green/35 blurred pill behind the rows: `opacity .7 → 0`, `scale .5 → 1.9`.
- **Transition:** tween 0.9s OUT. Stays mounted at opacity 0.

#### ONB-35 Finish hero pop + ring
- **Where:** `src/components/Onboarding.tsx:756-757`
- **Trigger:** beat 5 mount.
- **Animates:** hero `scale .5 → 1`, `opacity 0 → 1`; ring (inset −16px, 2px #1f2024/15) `scale .6 → 1.6`, `opacity .7 → 0`.
- **Transition:** hero spring {360, 15} (same numbers as POP); ring tween 0.9s OUT delay 0.15s.

#### ONB-36 Finish hero wobble
- **Where:** `src/components/Onboarding.tsx:758` (80px black circle, Check 36px, `boxShadow 0 20px 50px -16px rgba(0,0,0,.5)`)
- **Animates:** `rotate [0, -4°, 4°, 0]`.
- **Transition:** 4s easeInOut, repeat Infinity, delay 0.8s.
- **Reduced motion:** MotionConfig → frozen.

#### ONB-37 Finish confetti volley
- **Where:** `src/components/Onboarding.tsx:735-744`
- **Trigger:** beat 5 mount (once per mount, guarded by `fired` ref).
- **Animates:** three `fire(x, y)` bursts (Confetti component, other section): +240ms at (50% w, 42% h), +480ms at (30%, 50%), +620ms at (70%, 50%).
- **Reduced motion:** OS reduce → skipped. In-app reduce → still fires.
- **Notes:** under `React.StrictMode` (main.tsx:23) the dev double-effect clears the timers and the `fired` ref blocks the re-run → **no confetti in dev builds**; production fires normally.

#### ONB-38 LoopingCard self-typing loop
- **Where:** `src/components/Onboarding.tsx:638-699`
- **Trigger:** beat 5 mount; loops until unmount.
- **Animates:** OnboardCard text typed character by character. Items: the user's saved item first (if named), then "Work email / you@company.com", "Home address / 22 Maple Street, Apt 4", "Wi-Fi password / sunflower-garden-92", "Standup link / meet.google.com/abc-defg".
- **Stagger / sequencing (per item):** `clearing=false` → name 45ms/char → 180ms pause → value 36ms/char → 330ms → `stamped=true` (ONB-39) → 1150ms hold → `clearing=true` (ONB-40) → 340ms → stamp removed + fields emptied → 120ms → next item.
- **Reduced motion:** OS → static: first item fully shown with the stamp. In-app only → loop still runs.

#### ONB-39 LoopingCard stamp badge
- **Where:** `src/components/Onboarding.tsx:709-724` (32px green circle at top-right −10px, Check 17px)
- **Animates:** enter `scale 1.7 → 1`, `opacity 0 → 1`, `rotate -16° → -8°`; exit `scale .6`, `opacity 0`; inner ring `scale .8 → 2.2`, `opacity .9 → 0`.
- **Transition:** badge spring {520, 12} (enter and exit); ring tween 0.6s OUT.

#### ONB-40 LoopingCard clear blur
- **Where:** `src/components/Onboarding.tsx:702-707`
- **Animates:** card `opacity 1 → .7`, `filter blur(0.01px) → blur(12px)` while clearing, then back at the next loop start.
- **Transition:** tween 0.32s OUT.

#### ONB-41 "Open quickboard" exit sequence
- **Where:** `src/components/Onboarding.tsx:746-751`
- **Trigger:** click (once; guarded by `opened` ref).
- **Stagger / sequencing:** confetti `fire(50% w, 72% h)` (skipped under OS reduce) → `setTimeout(280ms)` → `finish()` → flag set → ONB-01 exit (0.45s scale 1.05 + blur 10px).

---

### WelcomeOverlay (dead code — not mounted)

`WelcomeOverlay` is not imported anywhere (`grep` in `src/` finds only its own file). Settings' Replay dispatches
`qb:replay-onboarding`, not `qb:replay-welcome`. Its flag `qb_welcomed_v1` is never written by live code. Documented for
completeness only.

#### ONB-42 Welcome curtain + drifting mesh
- **Where:** `src/components/WelcomeOverlay.tsx:46-56` (fixed, z-300, bg #eceaf2)
- **Trigger:** would show when `qb_welcomed_v1` is missing or on `qb:replay-welcome`.
- **Animates:** no enter fade (`initial opacity 1`); exit `opacity 0, scale 1.07, blur(10px)` (OS reduce: opacity only). Three blurred radial discs (#d9b8e6 58vh, #b8cce6 52vh, #e6d3b8 48vh) use `.qb-drift` (14s, delays 0 / -4s / -8s) + `.qb-grain`.
- **Transition:** exit tween 0.6s EASE.
- **Reduced motion:** `.qb-drift` off under OS reduce.

#### ONB-43 Welcome logo, wordmark, tagline, button
- **Where:** `src/components/WelcomeOverlay.tsx:59-95`
- **Animates:** "q" tile 88px: `scale .4, opacity 0, rotate -12°, blur(8px)` → rest, spring {200, 13} delay 0.12 (OS reduce: opacity, 0.3s). h1 "quickboard": `opacity 0, y 14, blur 6px` → rest, 0.5s EASE delay 0.5. Tagline "Everything you reach for — facts, files, snippets — a keystroke away.": `opacity 0, y 10` → rest, 0.5s EASE delay 0.72. "Let’s go" button (qb-press qb-shine): `opacity 0, y 10, scale .9` → rest, spring {320, 22} delay 0.98.

#### ONB-44 Welcome confetti + dismiss
- **Where:** `src/components/WelcomeOverlay.tsx:26-41`
- **Animates:** confetti at +650ms (50%, 40%), +880ms (28%, 52%), +1040ms (72%, 52%) unless OS reduce; "Let’s go" sets the flag and runs the exit.

---

### Surprises: 5. Sheets and modals, 6. Settings, 7. Onboarding
- **`qb-press` silently kills Tailwind colour transitions.** `.qb-press { transition: transform … }` is unlayered CSS after `@tailwind utilities`, so on any element that also has `transition-colors`/`duration-*` the shorthand wins: Settings Toggle track (Settings.tsx:487), Segmented (:502), BackupButton done colours with `duration-300` (:414), NewItemSheet submit green (NewItemSheet.tsx:356), NewEnv Delete hover (NewEnvironmentModal.tsx:224), preview close hover (DetailModal.tsx:329). All of these **snap** today. Match the snap or treat it as a bug on purpose.
- **Two incompatible "reduce motion" signals.** Every `useReducedMotion()` gate in this section (DetailModal, NewItemSheet, NewEnv, Folder, Profile, BackupButton, Onboarding, use-copy/use-reveal) reads the **OS** setting only, sampled once at mount. The in-app "Reduce motion" setting only reaches framer through MotionConfig, which (a) only zeroes transform/position/size/layout, never opacity/filter/colour/shadow, and (b) is read when each VisualElement is created, so already-mounted elements (including the Settings page itself) keep their old behaviour until remount.
- **ConfirmDialog is outside MotionConfig** (ConfirmProvider in main.tsx:29) → framer default `reducedMotion: "never"`; it never reduces, even with OS reduce on. (Same applies to Toast/Confetti providers — other sections.)
- **In-app reduce leaves real motion running:** onboarding orb parallax and OnboardCard tilt (useSpring/useMotionValue), LoopingCard typing loop, Finish/NewItemSheet confetti, ShaderHeader WebGL loop (never reduced under any setting), radial highlight opacity breathing.
- **BackupButton "count-up" does not count.** SlotText mounts with the final number and slot-text never animates on mount (slot-text/dist/react.js `firstTextEffectRef`).
- **Dead code:** `ui/dialog.tsx`, `ui/sheet.tsx`, `WelcomeOverlay.tsx` (and the `qb:replay-welcome` event / `qb_welcomed_v1` flag). Onboarding `custom={dir}` is passed but unused (static variants), so Back looks like Next.
- **Inconsistent modal springs** for the same open gesture: NewItemSheet spring 0.5/0.16; NewEnv/Folder/Profile 0.45/0.16; Confirm/Cropper 0.4/0.14 with scale .94/y10; DetailModal is a 0.24s tween with no y; photo preview spring 0.5/0.16 from scale .9. Overlays vary too: black/35 blur 2 (0.18s), black/40 blur 3 (0.2s or 0.18s), black/50 (cropper), black/60 (preview). The reduce fallbacks are `{duration: 0.2}` with no ease → easeInOut, not the app curve.
- **Three different toggle switches:** Settings (42×24, knob 18, CSS `left` 200ms standard curve, track colour snaps), NewItemSheet confidential (44×24, knob 18, `translateX` 200ms ease-out, track 200ms), Onboarding (44×26, knob 20, framer layout spring 620/32, green track, tap .9).
- **Icon re-pop differs:** NewEnvironmentModal keys the header tile on `icon` (re-pops on each pick); NewItemSheet and DetailModal tiles are unkeyed (glyph swaps silently). NewItemSheet's pop has a 0.13s delay, NewEnv's has none.
- **Spring on opacity:** many card/badge transitions put opacity inside a bouncy spring (e.g. stamp badge 520/12, NewItemSheet card bounce .16) — opacity overshoots and is clamped at 1; a rebuild using a separate opacity tween would look slightly different.
- **Timers that sequence UI:** NewItemSheet close +480ms; SaveBeat advance +720ms (not cleared on unmount); Finish confetti +240/+480/+620ms; Open quickboard +280ms; BackupButton done → idle +2600ms; copy revert 1200ms; reveal auto-hide `autoHideSeconds` (default 15s); accessibility poll 2000ms; LoopingCard 45/180/36/330/1150/340/120ms.
- **StrictMode eats the Finish confetti in dev** (ref guard + cleared timers); production behaves. WelcomeOverlay had the same pattern.
- **PrimaryButton shine reverses on hover-out** (variant `rest` x -160% with the same 0.7s transition), so it sweeps back right-to-left — intentional or not, it is the current behaviour.
- **Onboarding first frame:** `show` is set in an effect, so the board flashes for a frame before the 0.45s overlay fade-in.
- **Onboarding replay writes data:** each pass through SaveBeat adds a real item to Personal / Uncategorized; Replay doesn't reset the flag or remove earlier onboarding items.
- **Edit hand-off overlap:** DetailModal's exit and NewItemSheet's enter run together, briefly stacking two scrims (black/35 + black/40).
- **CustomizePopover is not Radix:** a full-window transparent div (z-60) catches outside clicks; Esc closes the whole detail modal rather than just the popover.
- Two `ProfileEditor` instances exist (Sidebar and Settings); identical behaviour.
