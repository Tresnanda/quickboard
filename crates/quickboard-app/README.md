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
echo '[{"t":0.05,"key":"items","wait_s":15}]' > wait.json   # core opens in the background
$Q --demo --script wait.json --window summon --snap summon.png --tree summon.json
$Q --demo --list-windows                                    # main, summon, tray
```

A script step `{"t":0.3,"shortcut":"ctrl+alt+space"}` fires the registered global shortcut.

## Layout

| Module | What |
|---|---|
| `app` | builds the `rune::App`: board = primary window; `summon` and `tray` = shared windows over one `AppState`; shortcuts; menu-bar icon on `on_ready` |
| `state` | `AppState`, `Board` snapshot, `Boot`, panel toggles, pick → copy → paste |
| `core_link` | opens core on a Rune task; core events → `task::serve` → `AppHandle::update` |
| `views` | placeholder views; keys `item-<id>`, `entry-<id>`, `clip-<id>` in every window |
| `menu_bar` | tray icon + menu (Open Quickboard, Summon, Show Tray, Settings…, Open at Login, Quit) |
| `paste` | waits for the previous app on Rune's timer thread, then sends ⌘V |
| `platform` | `RunePasteboard` (all OSes), `macos` (paste host, Touch ID), `stub` (other OSes) |
| `keys` | DEK `KeyProvider` over `rune::credentials` (base64 text, like the Tauri app) |
| `identity`, `import`, `demo`, `launch` | dogfood identity, `--import-from`, demo data, run config |

`platform/macos.rs` only compiles on macOS: check it on the Mac.
