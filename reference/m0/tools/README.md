# Capture tools (M0a)

These scripts produced `../screens/` and `../recordings/`. They are macOS-only and need ffmpeg, swiftc and uv.

| file | what |
|---|---|
| `winlist.swift` | Lists on-screen windows (CGWindowList) as `id pid owner title layer x,y,w,h`. Build: `swiftc -O winlist.swift -o winlist`. |
| `backdrop.swift` | A borderless full-screen window in one colour (default `d4d4d8`), on all Spaces. It sits behind the app so transparent panels never show other windows. |
| `m0driver.swift` | Input driver. Build it into an `.app` bundle, ad-hoc sign it, and grant it Accessibility. It reads `seq cmd args` lines from a FIFO and posts real HID events (`move`, `click`, `down`/`up`, `key <code> [cmd,alt,shift,ctrl]`, `type <text>`, `scroll`). Real events are needed for hover states and for global hotkeys. **Gotcha:** a chord leaves its modifier flags latched in the HID event source, so follow every chord with a neutral key (`qk` in `qb.sh` presses F19). Rebuilding changes the code hash, and the Accessibility grant must then be given again. |
| `qb.sh` | Shell helpers to source: `qbwin`, `qbshot` (window PNG), `qbregion`, `qbrec` (60 fps region recording) and `qbd` (send one driver command). |
| `analyze.py` | `uv run analyze.py VIDEO OUTDIR NAME [--thr --gap --roi x,y,w,h --strip N --note]`. It writes `NAME.json` (frame times, motion segments, start, settle, t50/t90/t100, overshoot, progress curve, changed bbox) and `NAME.jpg` (frame strip). Its docstring explains the method. |

## Gotchas found while capturing

- **The dev binary has no bundle ID,** so WKWebView keys its store on the executable name (`~/Library/WebKit/quickboard`). Run a renamed copy to isolate localStorage. Changing `identifier` alone isolates only the app-data folder and SQLite, not localStorage.
- **Esc or paste in the Summon panel reactivates the app that was frontmost before ⌥Space.** If that app lives on another Space, macOS switches Spaces. Activate the app under test before pressing the hotkey.
- **Synthetic scroll-wheel events don't scroll WebKit** in this setup. Use Page Down or Tab to reach content below the fold.
- **The new-item form doesn't submit on Enter.** Tab to "Add to board" and press Space.
