# M0b — Rune native go/no-go spike (spec #7)

Run 2026-12-18 on the owner's MacBook (Apple Silicon, macOS 27.2) by a throwaway app
outside the repo (`~/dev/tmp/quickboard-m0/rune-spike/`). Evidence images are in
[`m0b/`](m0b/); the full log and screenshots stay on the Mac in
`~/dev/tmp/quickboard-m0/spike-evidence/`.

**Rune rev:** `0a177b4b2ce05ecce3e2dc8b44e55c70a87e6e9d` (head of `dev`, 2026-12-18).
`rune-cli` built from the same rev.

## Verdict

**GO for M2**, with one decision needed before v0.3.0 ships: test 5(a) fails. Keychain access
is bound to the exact binary, not the signing certificate, so a new build (Tauri *or* Rune)
prompts for the DEK. Accessibility carries over. Everything else the plan depends on works.

| # | Test | Result | Evidence |
|---|------|--------|----------|
| 1 | Launcher panel: ⌃⌥⌘K, typing while TextEdit stays frontmost | **PASS** | `NSWorkspace.frontmostApplication` = `com.apple.TextEdit` before open, at +300 ms, and on every keystroke; menu bar still says TextEdit ([menu bar](m0b/t1-menubar-textedit-active.png), [panel](m0b/t1-panel-typed-crop.png)). Also passes over full-screen TextEdit and on a second Space (Finder frontmost there). |
| 2 | Paste at cursor | **PASS** | 8/8 pastes landed at the caret: 6 in TextEdit ([after 6 pastes](m0b/t2-textedit-after-6-pastes.jpg)), 1 over full-screen TextEdit, 1 into Finder's search field on Space 2. Pick → ⌘V took 24–32 ms, with 2 polls, no re-activation needed, 0 ms settle, and no sleep on the UI thread (`Tx::wake_after` polling). |
| 3 | Tray icon + menu | **PASS** | `TrayEvent::Activate` on click; `MenuOpened`, then `Menu("check")` with a native ✓ and `Menu("sub-b")` from a submenu ([menu](m0b/t3-tray-menu-checked-submenu.png)). |
| 4 | Drag-out / drop-in | **PASS** | Finder: outcome `Copied`, file landed (39,669 B). Chrome `<input type=file>`: page got `rune-spike-drag.png (39669 bytes, image/png)` ([shot](m0b/t4-dragout-browser-upload.png)). Slack: staged in the composer of the owner's self-DM, then removed, never sent ([shot](m0b/t4-dragout-slack-staged.png)). Drop-in from Finder: `on_drop_files` got 1 file. |
| 5a | Keychain DEK, no prompt | **FAIL** | Entry **found** (44 base64 chars, decoding to 32 bytes) but only after a SecurityAgent dialog: "quickboard wants to access key 'quickboard' in your keychain. To allow this, enter the 'login' keychain password." ([dialog](m0b/t5-keychain-prompt-dialog.png)). See below. |
| 5b | Accessibility carry-over | **PASS** | `AXIsProcessTrusted()` = `true` on first launch with no re-grant, and still true on all 9 launches across 9 different builds (cdhashes). TCC follows the designated requirement. |
| 6 | Tauri updater → Rune bundle | **PASS** | A Tauri 0.0.1 app on the same `tauri 2.11.3` / `tauri-plugin-updater 2.10.1` / `tauri-plugin-process 2.3.1` as Quickboard checked, downloaded, verified the minisign signature, installed and `restart()`ed into the Rune-built 0.0.2 ([shot](m0b/t6-rune-app-after-tauri-update.jpg)). |
| 7 | Look: vibrancy, rounded corners, spring | **PASS** | Launcher panel with `system_material(Popover)`, radius 18, blur visible over desktop content ([panel](m0b/t1-panel-typed-crop.png)). Live spring caught mid-flight ([mid](m0b/t7-live-spring-midflight.png) → [settled](m0b/t7-live-spring-settled.png)); headless strip shows the overshoot ([strip](m0b/spring-strip.png)). |

## Numbers

- **Hotkey → first frame drawn** (synthetic ⌃⌥⌘K posted to the HID tap, measured to the panel's
  first `on_frame_drawn`): median **9.6 ms**, range 7.8–43 ms (n = 11). Of that, HID post → shortcut
  handler took 3–37 ms, and handler → frame drawn took 3.4–16 ms. `on_frame_presented` gave
  `presented_at = None` for the panel's first frames, so there's no display timestamp for frame 1.
- **Idle memory** (spike with main window, launcher panel, tray; 15 s idle; release build):
  physical footprint **39 MB** (peak 48 MB), RSS 104.5 MiB (includes shared framework pages),
  CPU 0.0 %.
- **Paste**: pick → ⌘V posted 24–32 ms (clipboard write ≈ 10–15 ms of that).
- Release binary: 53 MB (unstripped, default features + `tooling`).

## Test 5(a) in detail: why it prompts, and what to do

What was observed:

1. The spike was bundled by `rune bundle` with `--id tech.treshnanda.quickboard`, signed with
   "Quickboard Self-Signed", with hardened runtime. Its designated requirement is byte-identical to
   the installed app's: `identifier "tech.treshnanda.quickboard" and certificate leaf =
   H"1df2f4fe…31a4"`.
2. Its first read (`rune::credentials::Credentials::system().read_account("quickboard", "dek")`)
   showed the dialog above. The owner was at the Mac and clicked **Always Allow**, which changes
   the entry's access list. The read then succeeded.
3. A **rebuild** (same cert, same DR, new cdhash) prompted **again**. This time the spike pressed
   Escape (Deny) and the read returned `Denied`.

So "Always Allow" was recorded for that exact binary, not for the DR. The password-style dialog is
the one macOS shows when the caller isn't in the item's **partition list**. An app signed by a
certificate with no Team ID (`TeamIdentifier=not set`, which is the case for the self-signed cert)
gets a per-binary (cdhash) partition. **This isn't Rune-specific.** Every new Quickboard build,
including each Tauri update, should hit the same prompt. Worth confirming with the owner: do they
see a keychain password prompt after each update?

Proposed workaround (decide in M1, before v0.3.0 ships):

- **Preferred: sign with an identity that has a Team ID**, for example the "Apple Development"
  identity already in the login keychain, or a Developer ID. The partition becomes
  `teamid:…` and stays stable across builds. Cost: one Accessibility re-grant and one keychain
  prompt at v0.3.0 (the DR changes once), then every later build, Rune v1.0.0 included, is silent.
  Check that the keychain prompt then really stops on rebuilds.
- Fallback: accept one prompt per release. It doesn't lose data, and the M1 refuse-to-mint rule
  plus the recovery key cover a denied prompt. But it breaks user story 5 and repeats on every
  update.
- Not recommended: widening the item's ACL to any app, or moving to the data-protection keychain
  (needs keychain-access-group entitlements and a provisioning profile).

Rune's own credentials backend reads the entry that the `keyring` crate wrote (legacy file
keychain, same `kSecAttrService` / `kSecAttrAccount` slot) correctly. That was its first live
verification on macOS; its docs say the Keychain backend was only unit-tested behind seams.

## Rune APIs that differ from the docs (trust the code)

1. `crates/rune/README.md` has **no launcher-panel section**. `WindowOptions::launcher_panel()`
   (in `rune-host/src/window/spec/options.rs`) is only discoverable from code, tests and
   `examples/launcher`. It sets `MoveToActiveSpace | Stationary | IgnoresCycle |
   FullScreenAuxiliary | CanJoinAllApplications`, not `CanJoinAllSpaces`.
2. README mentions **`App::tray`**. No such method exists. The tray is
   `rune::Tray::new(TraySpec, callback)`, created on the main thread (inside the `run_windows`
   closure works) and kept alive by the app. A left click sends `Activate`; the menu opens on
   right-click or Control-click unless `TraySpec::menu_on_primary_click` is set.
3. **`Color::rgb` doesn't exist**, and `Color { r, g, b, a }` fields are **linear-light**, so
   sRGB-looking literals render washed out. Use `Color::srgb(0xRRGGBB)` or `rune::hex`.
4. **`rune bundle` sets `CFBundleExecutable` to the cargo bin name**, not `--name`. The Tauri
   updater didn't care (see test 6), but name the bin `quickboard` for parity.
5. `App::on_frame_presented`: `presented_at()` is `None` for a launcher panel's first frames
   after `open()`. Measure first-frame latency with `on_frame_drawn` instead.
6. `run_windows_with` needs an explicit `Vec<rune::AnyWindowSpec>` (`.into()` alone doesn't
   infer). Minor.

Other notes for M2:

- **Synthetic-input gotcha (QA harness, not an app bug):** a synthesized chord whose modifier
  flags are never released with `flagsChanged` key-ups leaves Rune's modifier state latched, so
  following letters arrive as `Command('h')` shortcuts. Physical keyboards are fine. Any agent QA
  harness must post modifier key-ups after a chord.
- Paste needed **no settle delay** from the non-activating panel. The previous app never stops
  being frontmost, so the 140 ms key-window floor from the Tauri build isn't needed on this path.
  Keep a short guarded poll anyway.
- The Tauri updater relaunched the new bundle even with a **different `CFBundleExecutable`**
  (`m0updater` → `m0updater-rune`). The relaunched process had ppid 1, so it went through
  LaunchServices. The v1.0.0 bridge release doesn't need an extra Tauri hop.
- A `system_material` card inside an opaque regular window shows no vibrancy. It needs a
  transparent window, which the launcher panel has.
- Credentials and `AXIsProcessTrusted` read fine off the UI thread (`std::thread`); the
  credentials call blocks for the length of a dialog.

## Blockers for M2

None in Rune. The keychain prompt (5a) is a signing-identity issue that already affects Tauri
updates. It should be settled in M1 so v0.3.0 carries the one-time change.

## Cleanup and what was kept

- Deleted: the spike `.app` bundles (unregistered with `lsregister -u`), the updater test install
  and payload, all build folders (`target/`, Tauri build, `rune-cli` install, Rune checkout), the
  throwaway updater key, and the test Chrome profile. `/Applications/quickboard.app` is again the
  only registration for `tech.treshnanda.quickboard`.
- The owner's installed Quickboard was **not running** when M0b started (M0a was using its own
  `quickboard-m0ref` build), so nothing was quit and it wasn't relaunched.
- Kept on the Mac: `~/dev/tmp/quickboard-m0/rune-spike/` (spike source, `poke` harness, Tauri
  updater test source, upload test page) and `~/dev/tmp/quickboard-m0/spike-evidence/`.
- The DEK was never printed, logged, copied or written. Only its found state and length were
  recorded. The entry's access list *was* changed by the owner's "Always Allow" click in 5(a).
