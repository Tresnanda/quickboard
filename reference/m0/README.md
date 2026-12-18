# M0a reference set: quickboard v0.2.5 (Tauri + React)

This is the evidence that the Rune rebuild (issue #7) is compared against: how today's app looks, moves and responds.
It was recorded from commit `0338e0d` on macOS 27.2, on a 1440 × 900 pt Retina display at 2× and 60 Hz.

| file | what | size |
|---|---|---|
| [`motion-catalog.md`](motion-catalog.md) | Built from the code: design tokens, window geometry, and **329 entries** covering every animation and microinteraction, grouped by surface. Each section ends with "Surprises". This is the specification. | 0.26 MB |
| [`screens.md`](screens.md) + `screens/` | **93** Retina PNG stills: every window, sheet and modal, every Settings page, each onboarding beat, empty states, hover/selected/pressed states, open menus, toasts, the confidential locked state and the Touch ID prompt. Includes what wasn't captured and why. | ~33 MB |
| [`recordings.md`](recordings.md) + `recordings/` | **67** measured 60 fps recordings of microinteractions. Each has a frame strip (`.jpg`) and JSON: frame timestamps, start, settle, t90, overshoot and the per-frame progress curve. | ~8 MB |
| [`tools/`](tools/) | The capture and analysis scripts (see `tools/README.md`). | — |

The raw videos (67 × H.264) are **not committed**. They are on the owner's Mac at `~/dev/tmp/quickboard-m0/reference-raw/`.

## How it was made

- **Identity.** The app ran as `pnpm tauri dev`'s debug binary under a temporary identity: identifier `tech.treshnanda.quickboard.m0ref`, keychain service `quickboard-m0ref`, and a renamed binary so WKWebView got its own empty `~/Library/WebKit/quickboard-m0ref` store. These changes were reverted before committing. No real data was read or captured. Everything on screen is fake demo data entered through the UI.
- **Input.** Real HID events (mouse moves, hover, clicks, typing, and the real ⌥Space / ⌥⇧Space global hotkeys) came from a small local helper (`tools/m0driver.swift`) granted Accessibility.
- **Capture.**
  - Stills: `screencapture -o -l <window id>`.
  - Video: `ffmpeg -f avfoundation -framerate 60 -capture_cursor 0` cropped to the window region.
  - A neutral full-screen backdrop window (`tools/backdrop.swift`, #d4d4d8) sat behind the transparent panels.
- **Frame timing.** The rate is pinned at 60 fps with capture timestamps kept. 4 of 13,046 frames were dropped across all recordings.

## Things the captures confirmed (beyond the code reading)

- **Accessibility banner and Tray nudge are off-centre.** They sit right of centre and overlap the header (`brd-01`, `brd-12`): framer's inline transform overrides Tailwind's `-translate-x-1/2` (catalog BRD Surprise 5a). The rebuild must decide whether to copy this.
- **Tray opens with no entrance after a native hide.** After an instant native hide (the commit path), the next ⌥⇧Space shows the Tray in one frame with no spring (`tray-open-after-native-hide`); a normal open is a ~350 ms spring (`tray-open-populated`). TRY Surprise 1.
- **Clipboard and Shelf row actions are always visible.** Paste, stage and remove show without hover (`tray-02`, `tray-08`). TRY-38.
- **The ⌘K palette opens and closes instantly**, with no animation (CMD-01). The Summon panel's open is a ~133 ms tween and its close is instant (SUM-03, SUM-06).
- **Cancelling Touch ID is silent.** The panel or detail just dismisses; the rose failure toast only appears on a failed match.
- **Summon arrow navigation settles in 150–183 ms per step with no visible overshoot**, consistent with the over-damped `SEL` spring (1100/60/0.5).

## Not captured

See the end of `screens.md`:
- the welcome empty state
- update-banner states
- the Touch ID failure toast
- paste landing in a third-party app (the test binary has no Accessibility permission)
- a few secondary menus

There is no dark theme.
