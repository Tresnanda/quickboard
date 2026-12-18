# quickboard-app

Quickboard's native app on [Rune](https://github.com/anomalyco/rune) (spec #7, ADR 0002). M2 is
the shell: three windows over one `quickboard-core`, global shortcuts, the menu-bar icon, the
platform pieces, and the dogfood identity. The screens are M3's (Summon), M4's (Tray), M5's
(board) and M6's (Settings, onboarding, recovery), integrated in one main window over the
shared primitives in `src/ui/`.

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

`--demo` runs also read `QUICKBOARD_DEMO_HOUR=0..23` (pins the board's greeting),
`QUICKBOARD_DEMO_AX=off` (shows the Accessibility banner) and `QUICKBOARD_DEMO_UPDATE=<version>`
(shows the update banner). The board waits for `{"key":"covers-ready","wait_s":20}` before its
pictures are all decoded. The board's parity tooling lives in `docs/parity/m5-board.md`.

## Layout

| Module | What |
|---|---|
| `app` | builds the `rune::App`: the main window = primary window; `summon` and `tray` = shared windows over one `AppState`; shortcuts; the polls (Summon, Settings/onboarding/recovery, Tray, board); menu-bar icon on `on_ready` |
| `state` | `AppState`, `Board` snapshot (items, clips, Tray entries and lanes, environments, appearance, owner looks, settings, profile, flags, recovery status), `Boot`, `Page`, panel toggles, the one toast stack, copy → paste |
| `summon` | the Summon panel (M3): session state, keys, actions (paste, copy, save, stage, Touch ID); `summon::view` builds it |
| `main_window` | the main window's layers: the recovery screen alone, else M5's board (Settings in its card) with onboarding and Settings' dialogs on top; `app` adds the Tray's commit sheet and the toasts over them |
| `settings` | Settings (M6): `settings::view::settings_page`, mounted in the board card beside the sidebar; backup, clear-all, the recovery key flow, `updates::Updater` (a stub until M7) |
| `onboarding` | the six-beat first run (M6) over the real Summon and Tray hotkeys; sets core's onboarded flags |
| `recovery` | the recovery screen (M6): data but no key → type the recovery code, restore, reopen onto the board |
| `tray` | the Tray (M4): `TrayUi` state and actions (lanes, selection, notices with Undo, paste, drops, Clear); `tray::view` builds the panel, `commit` the Save-to-board sheet, `nudge` the main window's pill, `drag` drag-out, `watch` the 600 ms clipboard watcher, `thumbs` its thumbnails, `demo` the reference content |
| `motion` | `MotionSet::{Exact, Canonical}`: catalog sites (`SUM-15`…) → Rune curves; reduced motion |
| `style` | theme tokens → Rune (colours, text styles, shadows, Hugeicons) |
| `placement` | where Summon (a third of the free height down, pointer's display) and the Tray show |
| `thumbs` | 36 pt image thumbnails for Summon rows, decoded off the UI thread |
| `core_link` | opens core on a Rune task; core events → `task::serve` → `AppHandle::update` |
| `board` | the main window (M5): sidebar, board, rows, folders, detail, New/Edit sheet, environment modal, folder and profile editors, cropper, confirm, ⌘K palette, banners and notices; `board::actions` runs every write through core. Parity: `docs/parity/m5-board.md` |
| `ui` | the one set of primitives every screen uses: `Fx` (motion), buttons (and Settings' row buttons), text fields, the combobox list, the 44 × 24 switch (each screen's look), pickers and Settings' segmented control, the select, modal and confirm dialog, the board's dropdown and the Tray's menus, click-away, the ink notice with Undo, the toast stack, tooltip, the favourite star |
| `views` | small shared view helpers: `item_label`, the board card's boot notes, `panels_status`, Summon's blur handler; keys `item-<id>`, `entry-<id>`, `clip-<id>` |
| `menu_bar` | tray icon + menu (Open Quickboard, Summon, Show Tray, Settings…, Open at Login, Quit) |
| `paste` | waits for the previous app on Rune's timer thread, then sends ⌘V |
| `platform` | `RunePasteboard` (all OSes), `macos` (paste host, Touch ID), `stub` (other OSes) |
| `keys` | DEK `KeyProvider` over `rune::credentials` (base64 text, like the Tauri app) |
| `identity`, `import`, `demo`, `launch` | dogfood identity, `--import-from`, demo data, run config |

`platform/macos.rs` only compiles on macOS: check it on the Mac.
