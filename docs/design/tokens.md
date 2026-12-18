# Design tokens (`quickboard-theme`)

`crates/quickboard-theme` is the design foundation of the Rune app: plain Rust data, no dependencies, no Rune. The app
crate converts it into Rune types. Light theme only (v0.2.5 has no dark theme). Sizes are points (CSS px in the old
app), durations seconds, colours sRGB with straight alpha.

Sources: the token section of `reference/m0/motion-catalog.md`, cross-checked against `src/index.css`,
`tailwind.config.js`, `src/lib/tints.ts`, `src/lib/cover.ts`, `src-tauri/tauri.conf.json`, `src-tauri/src/summon.rs`
and the components. **Where code and catalog disagree, the code wins**; every case is listed below.

## Layout and public API

| module | what | main items |
|---|---|---|
| `color` | `Rgba` and colour tokens | `CANVAS` … `INPUT_FOCUS_BORDER`; `literal::*` (hard-coded component colours by use); `overlay::*` (black/white alphas, scrims) |
| `tint` | the 12-tint wardrobe | `TintName`, `Tint` (card, tile, tile_ink, pin, badge_bg, badge_ink, `cover_hue`), `TINTS`, `TintName::css_vars()`, `category_tint(name)`, `DEFAULT_ROTATION` |
| `radius` | radii | `MODAL` 28, `SHEET` 24, `INNER` 20, `CARD` 16, `PILL` 11, `TILE` 10, `FRAME` 8, `LG/MD/SM`, `SHELL` 18, `SUMMON_CARD` 22, `SELECTION` 14, `POPUP` 12, `KBD` 6, `FULL`; `concentric()` |
| `shadow` | layered shadows | `ShadowLayer { x, y, blur, spread, color, inset }`; `SM SHELL CARD PILL POP MODAL INK CARD_HOVER TRAY_CARD SUMMON_CARD SUMMON_SELECTION SUMMON_SAVE KBD INPUT_FOCUS_RING` |
| `space` | spacing | `tw(n)`, `SCALE`, shell/sidebar/folder-grid/row/input/Summon/Tray constants |
| `typography` | type | `Weight` (400–800), `TextStyle { size, line_height, weight, tracking }`, `LINE_HEIGHT*`, `tracking::*`, `SIZES`, `TEXT_XS/SM/BASE/LG`, `role::*` |
| `effects` | blur, vibrancy, grain | `NATIVE_VIBRANCY = false`, `backdrop::*`, `filter::*`, `GRAIN` |
| `window` | window geometry | `WindowSpec` (`MAIN`, `SUMMON`, `TRAY`), `CardSpec`, `Placement`, `WindowSpec::origin(screen, visible)`, `TRAFFIC_LIGHTS_INSET` |
| `density` | comfortable / compact | `Density`, `DensityMetrics`, `COMFORTABLE`, `COMPACT` |
| `motion` | motion | see [motion.md](motion.md) |
| `icons` | Hugeicons Free | `Icon` (64), `Icon::svg/lucide/hugeicon/from_lucide/svg_colored`, `PICKER`, `picker_icon()`; see [icon-map.md](icon-map.md) |
| `font` | Plus Jakarta Sans | `FAMILY`, `FONTS: &[&[u8]]` (Rune's `AppSpec::fonts`), `FACES`, `LICENSE`, `SOURCE_URL`, `VERSION` |

## Token counts

| kind | count |
|---|---|
| colours: `:root` tokens | 18 |
| colours: named literals | 21 |
| colours: overlays and scrims | 8 |
| tints | 12 × 6 colours + a cover hue range each (CSS-class drift kept in `css_vars()`) |
| radii | 16 named + the literal-radius usage table |
| shadows | 14 (31 layers) |
| spacing | 21 constants + the 11-step scale |
| type | 5 weights, 23 sizes, 4 line heights, 13 tracking values, 4 Tailwind text styles, 7 roles |
| blur and vibrancy | 5 backdrop blurs, 4 filter blurs, 1 grain, vibrancy off |
| windows | 3 window specs, 2 card specs, 3 placements, traffic-light inset |
| density | 2 variants × 3 metrics |
| motion | 119 exact presets (42 springs, 45 tweens, 27 keyframe/loop curves, 5 non-motion), 16 easings, 30 canonical presets, 3 canonical staggers, 39 timers, 327 sites / 451 parts |
| icons | 64 |
| font faces | 5 |

## Font

**Plus Jakarta Sans 2.7.1** (font version 2.071), SIL OFL 1.1, from the upstream release
<https://github.com/tokotype/PlusJakartaSans/releases/download/2.7.1/PlusJakartaSans-2.7.1.zip>
(SHA-256 `4bfc5cdf97d750423bb3d1d40ed8e529bc92288924d9c65e18ff486acefac66c`). Static TTFs for the five weights the app
loads (Regular 400, Medium 500, SemiBold 600, Bold 700, ExtraBold 800; no italics), in
`crates/quickboard-theme/fonts/` with `OFL.txt`, 660 KB together. The old app loaded the same family as
`@fontsource/plus-jakarta-sans` 5.2.8 woff2 subsets (Google Fonts' build); compare a render if a weight looks off.

## Where code and catalog disagree (code wins)

1. **Duration-only framer tweens are `easeOut`, not `easeInOut`.** Sections 2, 3 and 5 of the catalog say a framer
   transition with only `{ duration }` resolves to `easeInOut` (0.42, 0, 0.58, 1). In motion-dom 12.40,
   `animateMotionValue` sets `ease: "easeOut"` before spreading the transition, so it is `cubic-bezier(0, 0, 0.58, 1)`
   (section 4 has it right). Affected: SUM-29 / TRY-68 `GRAB_TRANSITION`, TRY-27 and TRY-59 row exits, TRY-36 and
   TRY-60 paste flash, TRY-48 footer, TRY-50 and TRY-53 popovers, CMT-01, CMT-02's reduced fallback, CMT-04 exit,
   CMT-08 idle label, SHT-03, SHT-07 dots, SHT-09/19/31/35/37/40/42 scrims, SHT-20/31 reduced fallbacks, SHT-30 idle
   label. The presets carry `easeOut` (`exact::*_EASE_OUT`, `GRAB`, `FLASH`).
2. **The `.qb-masonry` gaps are dead CSS.** The catalog lists a masonry column/row gap of 15 pt (compact 11 pt), but no
   component uses `.qb-masonry`. The folder grid is `grid gap-3` (12 pt) with columns `minmax(min(100%, 132px), 178px)`
   in both densities. `density::DEAD_MASONRY_GAP` keeps the old numbers for reference only.
3. **Compact density, completed.** The catalog gives only the compact values; the comfortable ones are item rows
   `py-[7px]` and folder cards `min-h-[132px]` (compact 4 pt and 128 pt).
4. **Tray card ring and line.** The Tray card also has `ring-1 ring-black/[0.09]` (in `shadow::TRAY_CARD`), and its class
   is at `TrayDock.tsx:514`, not `:531`.
5. **Tracking values the catalog omits:** −0.04em (the onboarding wordmark), −0.035em, `tracking-tight` (−0.025em),
   `tracking-wide` (+0.025em), `tracking-widest` (+0.1em) and +0.06em. All are in `typography::tracking`.
6. **Named Tailwind sizes the catalog omits:** `text-xs` ×2, `text-base` ×2, `text-lg` ×2 (besides `text-sm` ×13). These
   carry their own line heights (16/24/28 pt) and are in `typography::TEXT_*`; `SIZES` counts them in.
7. **Motion variables the catalog omits:** `--dur-quick` 140 ms (used by `.qb-press` and `.qb-input`), `--dur` 220 ms and
   `--dur-slow` 320 ms (unused), and the overridden Tailwind easings `ease-in-out` (0.77, 0, 0.175, 1) and `ease-drawer`
   (0.32, 0.72, 0, 1), which no site uses. All are in `motion::easing`.

The tint drift the catalog reports (`.tint-stone --t-tile-ink` `#6b6b73` vs `#6b6a63`, `.tint-graphite --t-pin`
`#6b6b73` vs `#6b6b66`) is real in code: `Tint` carries the `tints.ts` values used by inline styles, and
`TintName::css_vars()` the CSS-class values that DetailModal and NewItemSheet read through `var(--t-tile-ink)`.
Nothing reads `--t-pin`.
