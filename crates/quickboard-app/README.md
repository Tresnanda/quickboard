# quickboard-app

Quickboard's native app on [Rune](https://github.com/anomalyco/rune) (spec #7, ADR 0002). M2 is
the shell: three windows over one `quickboard-core`, global shortcuts, the menu-bar icon, the
platform pieces, and the dogfood identity. The screens arrive in M3 (Summon), M4 (Tray), M5
(board) and M6 (Settings, onboarding, recovery).

Rune is pinned to rev `0a177b4b2ce05ecce3e2dc8b44e55c70a87e6e9d`, the one M0b tested on the Mac.
Every Rune line in the project lives in this crate.

## Run

```sh
cargo run -p quickboard-app                       # the dogfood app (its own data and keychain entry)
cargo run -p quickboard-app -- --demo             # debug builds: throwaway demo data, in-memory key
cargo run -p quickboard-app -- --import-from DIR  # copy a Quickboard data folder + its key into dogfood
cargo run -p quickboard-app -- --first-run        # debug builds: empty demo data, so onboarding shows
cargo run -p quickboard-app -- --demo --scene settings  # open straight onto Settings
```

The binary is `quickboard` (`rune bundle` names `CFBundleExecutable` after it).

Dogfood identity (ADR 0003): bundle id `tech.treshnanda.quickboard.dogfood`, data in
`<app data>/tech.treshnanda.quickboard.dogfood`, keychain service `quickboard-dogfood`, hotkeys
⌃⌥Space (Summon) and ⌃⌥⇧Space (Tray). Only `--import-from` reads the installed app's `quickboard`
keychain service.

## Headless (agents, CI)

```sh
cargo test -p quickboard-app      # Seam B tests + PNG snapshots in crates/quickboard-app/snapshots/
Q=target/debug/quickboard
# open Summon, then wait for the field (core opens in the background)
echo '[{"t":0.3,"shortcut":"ctrl+alt+space"},{"t":0.35,"focus_key":"summon-query","wait_s":15,"ring":false}]' > open.json
$Q --demo --script open.json --window summon --at 3 --scale 2 --snap summon.png --tree summon.json
$Q --demo --list-windows                                    # main, summon, tray
```

A script step `{"t":0.3,"shortcut":"ctrl+alt+space"}` fires the registered global shortcut.
To wait for an element without tapping it, use `{"focus_key":"summon-query","wait_s":15,"ring":false}`.
A step with only `"key"` taps it, which in Summon picks a row.
`QUICKBOARD_MOTION=exact|canonical` (debug builds) picks the motion set (`motion::DEFAULT_SET`
is canonical). The Summon parity tooling and results live in `docs/parity/m3-summon.md`, the
Tray's in `docs/parity/m4-tray.md`; Settings, onboarding and the recovery screen in
`docs/parity/m6-settings-onboarding.md`. With `QUICKBOARD_DEMO=tray`, a debug `--demo` seeds the Tray
references' content instead (seven clips from "quickboard-m0ref", two staged).

## Layout

| Module | What |
|---|---|
| `app` | builds the `rune::App`: board = primary window; `summon` and `tray` = shared windows over one `AppState`; shortcuts; menu-bar icon on `on_ready` |
| `state` | `AppState`, `Board` snapshot (items, clips, environments, appearance, settings), `Boot`, panel toggles, copy → paste |
| `summon` | the Summon panel (M3): session state, keys, actions (paste, copy, save, stage, Touch ID); `summon::view` builds it |
| `main_window` | the board window's layers: the recovery screen alone, else the board with onboarding and Settings' overlays on top |
| `settings` | Settings (M6): `settings::view::settings_page` for M5's shell (`settings_window` is a stand-in shell until then), backup, clear-all, the recovery key flow, `updates::Updater` (a stub until M7); `settings::kit` holds temporary primitives (switch, segmented, button, select, confirm, toasts) until `src/ui/` lands |
| `onboarding` | the six-beat first run (M6) over the real Summon and Tray hotkeys; sets core's onboarded flags |
| `recovery` | the recovery screen (M6): data but no key → type the recovery code, restore, reopen onto the board |
| `tray` | the Tray (M4): `TrayUi` state and actions (lanes, selection, notices with Undo, paste, drops, Clear); `tray::view` builds the panel, `commit` the Save-to-board sheet, `nudge` the main window's pill, `drag` drag-out, `watch` the 600 ms clipboard watcher, `thumbs` its thumbnails, `ui` the small menu/notice/click-away pieces `src/ui/` doesn't have yet, `demo` the reference content |
| `motion` | `MotionSet::{Exact, Canonical}`: catalog sites (`SUM-15`…) → Rune curves; reduced motion |
| `style` | theme tokens → Rune (colours, text styles, shadows, Hugeicons) |
| `placement` | where Summon (a third of the free height down, pointer's display) and the Tray show |
| `thumbs` | 36 pt image thumbnails for Summon rows, decoded off the UI thread |
| `core_link` | opens core on a Rune task; core events → `task::serve` → `AppHandle::update` |
| `views` | placeholder board view (Settings mounts `settings_window`; the old placeholder Tray is unused); keys `item-<id>`, `entry-<id>`, `clip-<id>` |
| `menu_bar` | tray icon + menu (Open Quickboard, Summon, Show Tray, Settings…, Open at Login, Quit) |
| `paste` | waits for the previous app on Rune's timer thread, then sends ⌘V |
| `platform` | `RunePasteboard` (all OSes), `macos` (paste host, Touch ID), `stub` (other OSes) |
| `keys` | DEK `KeyProvider` over `rune::credentials` (base64 text, like the Tauri app) |
| `identity`, `import`, `demo`, `launch` | dogfood identity, `--import-from`, demo data, run config |

`platform/macos.rs` only compiles on macOS: check it on the Mac.
