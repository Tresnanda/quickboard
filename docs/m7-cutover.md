# M7 — cutting v1.0.0 (the Rune app)

Spec #7, milestone M7. v1.0.0 is the Rune app (`crates/quickboard-app`, built with
`--features production`) shipped to every existing install through the **Tauri** updater, which
reads `latest.json` from the latest GitHub release. From v1.0.0 on the app updates itself with
**Rune's** updater from `quickboard-update.json` in the same releases.

This file is the checklist a Mac agent follows, plus the evidence behind each choice. Prep was
done on fedora (no Mac, no GPU); everything marked **Mac** below is unverified until a Mac agent
ticks it. Don't skip the local install test: it's the only end-to-end proof before real installs
move.

## Preconditions (blockers)

- [ ] **v0.3.0 is released and installed on every Mac that will take v1.0.0, and has run once.**
  v0.3.0's frontend is the only code that imports the old webview's localStorage (appearance,
  Environments, settings, profile, Tray, onboarding flags) into core. The Rune app can't read
  WebKit storage. A v0.2.5 install that jumps straight to v1.0.0 keeps its Items but loses those
  settings, and its WebKit store stays on disk (the cutover keeps it while
  `Core::legacy_import_done()` is false). Since `latest.json` always names the newest version, a
  v0.2.5 install that hasn't updated by the time v1.0.0 is published will skip v0.3.0. Check the
  owner's Mac runs v0.3.0 (`/Applications/quickboard.app/Contents/Info.plist`,
  `CFBundleShortVersionString`) and has launched it.
- [ ] **v0.3.0's signing is settled**: it's signed by the owner's Apple Development identity
  (team in `QB_TEAM_ID`), and the v0.3.0 → v0.3.x re-verification in `docs/RELEASING.md` showed
  silent updates. v1.0.0 must be signed by the same team, or every install prompts for the
  keychain again and loses Accessibility.
- [ ] The owner says go before anything is published (step 6).

## Identity: the Tauri app's, exactly

| | Tauri app (source of truth) | Rune production build |
|---|---|---|
| Bundle id | `tauri.conf.json` `identifier` = `tech.treshnanda.quickboard` | `identity::PRODUCTION.bundle_id`, `[package.metadata.rune.bundle] id` |
| Product / `.app` name | `productName` = `quickboard` | `name = "quickboard"` → `quickboard.app` |
| Executable | Cargo package `quickboard` → `Contents/MacOS/quickboard` | `[[bin]] quickboard`; `rune bundle` names `CFBundleExecutable` after the bin (M0b) |
| Data folder | `lib.rs`: `Paths { data_dir: app.path().app_data_dir(), temp_dir: app.path().temp_dir() }`; tauri 2.11.3 `app_data_dir()` = `dirs::data_dir()/<identifier>`, `temp_dir()` = `std::env::temp_dir()` | `identity::data_dir()` = `~/Library/Application Support/tech.treshnanda.quickboard`; `Paths::new` uses `std::env::temp_dir()`. Core keeps `quickboard.db` and `blobs/` directly inside. |
| DEK | `keyring_dek.rs`: service `quickboard`, account `dek`, `set_password(base64(DEK))` | `keys::CredentialKeys` over `rune::credentials`, service `quickboard`, account `dek`, base64 text |
| Hotkeys | `lib.rs`: `Alt+Space` (Summon), `Alt+Shift+Space` (Tray) | `alt+space`, `alt+shift+space` |
| Menu bar / Dock | Regular app (Dock icon), not `LSUIElement`; `--hidden` launch hides the Dock icon (`set_dock_visibility(false)`); ⌘Q ("Quit" in the app menu) hides the window and the Dock icon; tray "Open" / Dock reopen show both; tray "Quit" quits | `--hidden` → board hidden + `set_dock_icon(false)`; ⌘Q → `on_quit_request_with_reason(User)` hides board + Dock icon; menu Open / Settings / reopen → `open_board` shows both; menu Quit → `AppHandle::quit`. Closing the board hides it, Dock icon stays (as Tauri) |
| `macOSPrivateApi` | `true`, for transparent webviews | nothing to match: Rune draws transparent panels natively, no private API flag or plist key |
| Icon | `icons/icon.icns` + `Assets.car` (`CFBundleIconName` `logo_glass`) | copied to `crates/quickboard-app/bundle/macos/` (byte-identical); `icon`, `resources`, `usage.CFBundleIconName` |
| Category, copyright | `Productivity`, "Copyright © 2026 Treshnanda. All rights reserved." | `public.app-category.productivity`, same string |
| Minimum macOS | Tauri default `10.13` | `13.0`: Rune's floor (SMAppService). Every Apple Silicon Mac runs 11+; the owner runs macOS 27 |
| Signing | Apple Development identity, hardened runtime (`release.sh`) | same identity and team, `codesign --options runtime --timestamp` (`release-rune.sh`) |
| Notarization | none | none |
| Usage strings | none | none (LocalAuthentication needs none on macOS; Accessibility has no Info.plist key) |
| Login item | `tauri-plugin-autostart` LaunchAgent (below) | `SMAppService.agentServiceWithPlistName:` for `Contents/Library/LaunchAgents/tech.treshnanda.quickboard.login.plist` (`ProgramArguments` … `--hidden`) |

Linux and Windows production identities aren't shipped yet but resolve sensibly: data in
`$XDG_DATA_HOME` (or `~/.local/share`) / `%APPDATA%` + bundle id, the same roots `dirs::data_dir()`
uses; the DEK in Secret Service / Credential Manager under service `quickboard`, account `dek`
(`rune::credentials`); login items through XDG autostart / the `Run` key with `--hidden`. No
Tauri install exists on either, so nothing migrates there.

### Keychain compatibility: the evidence

Both sides address the same item: class `kSecClassGenericPassword`, `kSecAttrService` =
`quickboard`, `kSecAttrAccount` = `dek`, in the login keychain, holding the UTF-8 bytes of the
base64 DEK (44 characters, 32 bytes decoded).

- **Writer, Tauri app:** `src-tauri/src/keyring_dek.rs` stores `STANDARD.encode(key)` with
  `Entry::set_password`. keyring **3.2.0** (`Cargo.lock`), `src/macos.rs`: `set_password` →
  `get_keychain(self)?.set_generic_password(service, account, password.as_bytes())`, where
  `get_keychain` is `SecKeychain::default_for_domain(SecPreferencesDomain::User)` (the default
  domain, `MacKeychainDomain::User`). security-framework **2.11.1**
  `os/macos/passwords.rs`: `set_generic_password` → `find_generic_password` then
  `SecKeychainItemModifyAttributesAndData`, or `add_generic_password` →
  `SecKeychainAddGenericPassword(keychain, service, account, password)`: a generic password in the
  user's default (login) keychain, service and account as given, data = the password bytes.
- **Reader/writer, Rune app:** `keys.rs` calls `Credentials::system().read_account("quickboard",
  "dek")` and `write_account`. Rune `0a177b4`, `crates/rune-shell/src/credentials/apple.rs`:
  `read_account_with` → `SecItemCopyMatching({kSecClass: kSecClassGenericPassword,
  kSecAttrService, kSecAttrAccount, kSecReturnData, kSecReturnAttributes, kSecMatchLimitOne})`;
  `write_account_with` → `SecItemUpdate({class, service, account}, {kSecValueData})`, else
  `SecItemAdd`. No `kSecUseDataProtectionKeychain` and no access group, so on macOS these search
  the file-based keychain list (login keychain), the one keyring wrote to. The secret comes back
  as the raw `kSecValueData` bytes; `keys::decode_key` reads them as base64 text, and
  `CredentialKeys::store` writes base64 text, the format keyring's `get_password` expects if
  v0.3.0 ever runs again. Rune's own docs agree: `migrate_legacy_keyring_password` is a no-op on
  macOS because "Apple Keychain shares the same `(kSecAttrService, kSecAttrAccount)` slot as
  `keyring`".
- **Live:** M0b test 5(a) (`docs/m0/m0b-rune-spike.md`) read the installed app's real entry with
  `rune::credentials::Credentials::system().read_account("quickboard", "dek")` on the owner's Mac:
  found, 44 base64 characters, 32 bytes. The prompt it showed was the per-binary ACL of a
  certificate without a Team ID, which v0.3.0's Apple Development signing fixes.
- **Mac, unverified:** that v1.0.0, signed by the same team, reads the entry with no prompt. ADR
  0005 expects silence; the install test below checks it.

## The bridge (v0.2.5 / v0.3.0 → v1.0.0 through the Tauri updater)

`./scripts/release-rune.sh --bridge` adds, next to the Rune assets:

| Asset | What |
|---|---|
| `quickboard.app.tar.gz` | gzip tar of the signed production bundle with a single top folder, `quickboard.app/` (entries `quickboard.app/Contents/…`). No AppleDouble files or xattrs (`COPYFILE_DISABLE=1 tar --no-xattrs`), which would land inside the bundle and break its signature. Same name `tauri build` gives the Tauri app's archive. |
| `quickboard.app.tar.gz.sig` | minisign signature by the existing updater key (`~/.tauri/quickboard.key`), made by the `@tauri-apps/cli` 2.11.3 signer (`pnpm exec tauri signer sign`) |
| `latest.json` | `{"version": "1.0.0", "pub_date", "notes", "platforms": {"darwin-aarch64": {"signature": <.sig contents>, "url": ".../releases/download/v1.0.0/quickboard.app.tar.gz"}}}` |

How `tauri-plugin-updater` 2.10.1 installs it (`src/updater.rs`, macOS `install_inner`): it
verifies the minisign signature (`verify_signature`, `minisign-verify` 0.2.5), unpacks the
archive dropping each entry's first path component into a temp folder, renames the installed
`/Applications/quickboard.app` to a backup, moves the new folder into its place, and `touch`es
it. The frontend then calls `relaunch()`. `release-rune.sh` reads the bridge back the same way
before it can be published (`tests/release_check.rs`: the same `minisign-verify` call with the
public key from `src-tauri/tauri.conf.json`).

M0b test 6 flagged two things; both are handled:

- **Executable name.** The spike's executables differed (`m0updater` → `m0updater-rune`) and the
  relaunch still worked through LaunchServices. Here they're the same: `CFBundleExecutable` is
  `quickboard` in both, so the relaunched path `…/Contents/MacOS/quickboard` and the Tauri
  LaunchAgent's `ProgramArguments` still point at a real file. The release script refuses any
  other `CFBundleExecutable`.
- **Relaunch.** No extra Tauri hop is needed (M0b). The new process signals readiness
  (`rune::handoff::signal_ready()` on ready) and handles `--hidden`, which the old LaunchAgent
  passes until the cutover removes it.

## Rune's updater (after v1.0.0)

- Feed: `GitHubReleasesFeed::latest_download("Tresnanda", "quickboard")` with asset
  **`quickboard-update.json`** (`updater::MANIFEST_ASSET`), never `latest.json`.
- Manifest: `schema: 1`, app `quickboard`, artifact `desktop`, channel `stable`, one
  `darwin-aarch64` target → `quickboard_<v>_aarch64.app.zip` (`ditto -c -k --keepParent`),
  Ed25519-signed per target by `rune-update-sign` from the pinned Rune rev (the signature is inside
  the manifest; there's no separate signature asset). Sequence = `MAJOR·10⁶ + MINOR·10³ + PATCH`,
  so it rises with SemVer; the app refuses a sequence it has already passed.
- Key: made once by `scripts/rune-update-keygen.sh` into `~/.quickboard/rune-update.key` (0600,
  never committed; back it up). Its public half is committed in
  `crates/quickboard-app/bundle/rune-update.pub` and compiled in. Empty = no updater (Settings
  says so) and `release-rune.sh` refuses to release.
- Trust (`updater::config`): signature required, monotonic sequence, and on macOS the staged app
  must be signed by `MacTeamPolicy::apple_development(QB_TEAM_ID)` with the same bundle id and the
  offered version. `QB_TEAM_ID` is read at build time (`option_env!`), never committed.
  Gatekeeper isn't required (not notarized).
- App side: a quiet check when core opens (banner on success, silent on failure); Settings →
  Check for updates; banner "Update now" and Settings "Install & restart" download, verify and
  hand over, then the app quits and `rune_update`'s supervisor (`main` → `run_if_asked`) swaps the
  bundle and relaunches. Nothing installs without a click.
- Test hook: `QB_UPDATE_REPO=owner/repo` (app) and `QB_RELEASE_REPO=owner/repo` (release script)
  point both at a public test repository; signatures are still required.

## Login item and Tauri leftovers (`src/cutover.rs`)

`tauri-plugin-autostart` 2.5.1 with `MacosLauncher::LaunchAgent` and `["--hidden"]` uses
`auto-launch` 0.5.0: app name = Tauri's `package_info().name` = `productName` `quickboard`
(tauri-codegen 2.6.3), so it writes **`~/Library/LaunchAgents/quickboard.plist`** with
**`Label` = `quickboard`**, `ProgramArguments` = [the executable's canonical path, `--hidden`],
`RunAtLoad`. It counts as enabled exactly when the file exists.

On each launch of the production app until core's `tauri_cutover` flag is set:

1. If that plist exists and is the Tauri agent (label `quickboard`, runs
   `…/Contents/MacOS/quickboard`): register Rune's login item, then delete the plist. If
   registering fails, the plist stays (it still starts this app hidden) and step 1 runs again
   next launch. If there's no plist, the login item stays off.
2. Delete `~/Library/Caches/tech.treshnanda.quickboard/WebKit/` (WKWebView network cache), and
   `~/Library/WebKit/tech.treshnanda.quickboard/` (website data: localStorage, IndexedDB) once
   `legacy_import_done()`.
3. When nothing is left to retry, set `tauri_cutover`.

Left alone on purpose: the data folder; `~/Library/Caches/<id>/` itself (Rune's updater stages in
`Updates/` there); `~/Library/HTTPStorages/<id>*`, `~/Library/Preferences/<id>.plist` and
`~/Library/Saved Application State/<id>.savedState` (keyed by bundle id, so this app's too);
`$TMPDIR/tauri_current_app*` / `tauri_updated_app*` (a crashed Tauri update's temp folders, names
not ours alone); `$TMPDIR/quickboard-clip/` and `quickboard-drag/` (core's sweeps own them); the
keychain item.

## What's macOS-only and unverified (fedora couldn't run it)

Verified on fedora: unit and headless tests (identity, data roots, login options, cutover on a
temp home, the update banner over a fake GitHub feed with a real signed manifest, a wrong-key
manifest refused); clippy for default and `production` features, also cross-checked for
`aarch64-apple-darwin` with `--features production --all-targets`, so the macOS-only Rust code
type-checks (`rustup target add aarch64-apple-darwin`; bundled SQLite's C needs a compiler, and
`cargo check` never links, so `CC_aarch64_apple_darwin` pointed at a script that only creates its
`-o` / `-Fo` output file, plus `AR_aarch64_apple_darwin=ar`, is enough); `release-rune.sh --dry-run --bridge`, which built the
production binary, laid out `quickboard.app` with the real `rune bundle` (Info.plist above),
signed the bridge with a throwaway Tauri key and the manifest with a throwaway Rune key, and
verified both with `release_check`.

Needs a Mac:

1. `rune bundle` on macOS (the real build), `codesign` with the Apple Development identity,
   hardened runtime (`flags=0x10000(runtime)`) and `--timestamp` with that identity, `ditto`,
   `hdiutil`, `release-rune.sh` end to end.
2. The Tauri updater installing the tarball and relaunching into the Rune app.
3. The keychain read with no prompt; Accessibility kept (same team).
4. `SMAppService.agentServiceWithPlistName:` with the bundled agent: registration, "Background
   Items Added", a login launch starting hidden with no Dock icon. Rune notes live SMAppService was
   never exercised upstream. `BundleProgram` + `ProgramArguments` in the agent plist is the
   documented form but unverified here.
5. Dock behaviour: `set_dock_icon` (accessory/regular), ⌘Q → hide, reopen from Finder/Spotlight.
6. Rune's updater on macOS: `MacPlatform` staging, the Apple Development team check, the
   `--apply-update` supervisor swap, relaunch, `signal_ready`.
7. The cutover against a real `~/Library` (paths above).
8. Info.plist parity: compare with the installed Tauri app (step 3).

## Checklist for the Mac agent

Work on the owner's MacBook (`/Users/mymac/projects/quickboard`), on this branch merged to
`main`. `pnpm install` once (the bridge is signed with the Tauri CLI's signer).

### 1. Preflight

- [ ] Preconditions above ticked.
- [ ] `git pull`; `cargo test -p quickboard-app -p quickboard-core`;
  `cargo clippy -p quickboard-app --features production --all-targets -- -D warnings`.
- [ ] `security find-identity -v -p codesigning` shows the Apple Development identity; note its
  team (the `OU` of the certificate, or `TeamIdentifier` of the installed v0.3.0:
  `codesign -dvv /Applications/quickboard.app 2>&1 | grep TeamIdentifier`). They must match.
- [ ] Release tools install from the pinned Rune rev on first use into `target/rune-tools`
  (`rune`, `rune-update-sign`).

### 2. Dry run on the Mac

- [ ] `./scripts/release-rune.sh --dry-run --bridge`: real `rune bundle`, unsigned, throwaway
  keys. Inspect `release/rune/stage/quickboard.app/Contents/Info.plist` (`plutil -p`).

### 3. Local install test, in a separate macOS user, with throwaway keys

Use a throwaway standard user (System Settings → Users & Groups, e.g. `qbtest`; the owner adds it
with their admin password). It has its own login keychain, data folder, LaunchAgents and TCC, so
the owner's real install and data are never touched, while the bundle id, keychain item, data
path and signing team are the real ones.

As the owner (build account), in `~/dev/tmp/m7-test/` (deleted at the end):

- [ ] Throwaway Tauri updater key: `pnpm exec tauri signer generate --ci -w ~/dev/tmp/m7-test/tauri.key -p test`.
- [ ] Throwaway Rune key: `QB_RUNE_UPDATE_KEY=~/dev/tmp/m7-test/rune.key ./scripts/rune-update-keygen.sh`
  (writes the test public key into `bundle/rune-update.pub`; **don't commit it**, step 4 restores
  the file).
- [ ] **A v0.3.0 that trusts the throwaway key and a localhost feed:** a scratch worktree at tag
  `v0.3.0`; in its `src-tauri/tauri.conf.json` set `plugins.updater.pubkey` to the contents of
  `tauri.key.pub`, `endpoints` to `["http://127.0.0.1:8765/latest.json"]`, and add
  `"dangerousInsecureTransportProtocol": true` under `plugins.updater`. Build it signed:
  `TAURI_SIGNING_PRIVATE_KEY_PATH=~/dev/tmp/m7-test/tauri.key TAURI_SIGNING_PRIVATE_KEY_PASSWORD=test QB_SIGN_IDENTITY=… ./scripts/release.sh`.
  Never push or publish this worktree.
- [ ] **v1.0.0 bridge with the throwaway keys:** in this repo,
  `TAURI_SIGNING_PRIVATE_KEY_PATH=~/dev/tmp/m7-test/tauri.key TAURI_SIGNING_PRIVATE_KEY_PASSWORD=test QB_RUNE_UPDATE_KEY=~/dev/tmp/m7-test/rune.key QB_TAURI_PUBKEY_FILE=~/dev/tmp/m7-test/tauri.key.pub QB_TEAM_ID=… QB_RELEASE_REPO=Tresnanda/quickboard-update-test ./scripts/release-rune.sh --bridge`
  (no `--publish`). Check `codesign -dvv release/rune/stage/quickboard.app` (team, `runtime`
  flag) and compare `plutil -p release/rune/stage/quickboard.app/Contents/Info.plist` with
  `plutil -p /Applications/quickboard.app/Contents/Info.plist`: same identifier, executable,
  icon name; only version, minimum system and Tauri-only keys differ. Copy
  `release/rune/` to `~/dev/tmp/m7-test/v1.0.0/`.
- [ ] Rewrite the feed's URL to localhost and serve it:
  `sed -i '' 's#"url": "[^"]*"#"url": "http://127.0.0.1:8765/quickboard.app.tar.gz"#' ~/dev/tmp/m7-test/v1.0.0/latest.json`, then
  `cd ~/dev/tmp/m7-test/v1.0.0 && python3 -m http.server 8765 --bind 127.0.0.1`.

As `qbtest` (fast user switching):

- [ ] Install the test v0.3.0 into `~/Applications/`, launch, grant Accessibility, finish
  onboarding, add a few Items (one Confidential, one file), set a Category tint, stage a Tray
  item, save a recovery key, and turn **Open at Login** on. Check
  `~/Library/LaunchAgents/quickboard.plist` exists and `~/Library/WebKit/tech.treshnanda.quickboard` exists.
- [ ] Relaunch; v0.3.0 offers 1.0.0 (banner). Install & restart.
- [ ] Rune v1.0.0 comes up (Settings shows 1.0.0) with **no keychain prompt** and the same
  Items, tints, Tray and settings; Confidential reveal asks Touch ID; ⌥Space opens Summon and a
  pick pastes into TextEdit (**Accessibility kept**); ⌥⇧Space opens the Tray.
- [ ] Cutover: `~/Library/LaunchAgents/quickboard.plist` is gone, System Settings → General →
  Login Items lists quickboard, `~/Library/WebKit/tech.treshnanda.quickboard` and
  `~/Library/Caches/tech.treshnanda.quickboard/WebKit` are gone, the data folder is untouched.
- [ ] Log out and in: quickboard starts with no window and **no Dock icon**, only the menu-bar
  icon; ⌥Space works. Menu → Open Quickboard shows the board and the Dock icon; the red close
  button hides the board only (Dock icon stays, as in the Tauri app; if it also hides the Dock
  icon, Rune routed the close through `on_quit_request`: note it); ⌘Q hides both and the app
  stays in the menu bar; Finder → open the app again shows the board; menu → Quit quits.
- [ ] Rune updater: as the owner, bump the crate to 1.0.1 locally (don't commit), build with the
  same throwaway keys and `QB_RELEASE_REPO=Tresnanda/quickboard-update-test` (no `--bridge`), and
  publish only `quickboard-update.json` and the `.zip` to a **public test repository**
  `Tresnanda/quickboard-update-test` (`gh release create v1.0.1 … --repo
  Tresnanda/quickboard-update-test --latest`; create the repo first, delete it after). As
  `qbtest`, quit quickboard and launch it with
  `open --env QB_UPDATE_REPO=Tresnanda/quickboard-update-test ~/Applications/quickboard.app`
  (or `launchctl setenv QB_UPDATE_REPO …`, then `launchctl unsetenv` afterwards): the banner
  offers 1.0.1; Update now → the app quits and comes back as 1.0.1, data intact, no prompt.
- [ ] A manifest signed by another key, or an app signed by another team, is refused (optional:
  re-sign the 1.0.1 zip ad hoc, re-publish; the app must refuse it).

Clean up: delete the `qbtest` user (and its home), the scratch v0.3.0 worktree,
`~/dev/tmp/m7-test/`, the test repository, the 1.0.1 bump; `git checkout
crates/quickboard-app/bundle/rune-update.pub`. Report any failure before going on.

### 4. The real key (once)

- [ ] `git status` clean (`bundle/rune-update.pub` back to the placeholder).
- [ ] `./scripts/rune-update-keygen.sh` → `~/.quickboard/rune-update.key` + `.pub`. Back up the key
  in the owner's password manager now.
- [ ] Commit `crates/quickboard-app/bundle/rune-update.pub` ("quickboard-app: the Rune update key")
  and push. Review the diff: only the public key line.

### 4b. A password on the existing Tauri updater key (once, owner agreed 2026-12-19)

`~/.tauri/quickboard.key` was created with an **empty** password, and `release.sh` /
`release-rune.sh` now refuse an empty one. Add a password to the **same key pair**. Never run
`tauri signer generate -f`: that makes a new key pair, and every installed app (they embed the
current public key, `src-tauri/tauri.conf.json` → `plugins.updater.pubkey`) would then reject every
update.

- [ ] Back up: `cp -p ~/.tauri/quickboard.key ~/dev/tmp/quickboard.key.bak-<ts>`, and ask the owner
  to store a copy of the key file in their password manager.
- [ ] The key file is base64 of a minisign secret key. Decode it to a scratch file
  (`base64 -d`), then change its password with `minisign -C -s <scratch>` (`brew install
  minisign` if missing). The old password is empty (press Return); the **owner types the new one**
  in a terminal (`kybern_run_in_terminal`), and stores it in their password manager. It never
  appears in chat, logs or files.
- [ ] Re-encode with the same wrapping as the original file (compare: trailing newline or not)
  and write it back to `~/.tauri/quickboard.key`, mode 600. Delete the scratch files.
- [ ] Prove it: sign a test file with the Tauri signer (`pnpm tauri signer sign -k
  ~/.tauri/quickboard.key …`, password from the owner via `kybern_request_secret`) and verify the
  signature against the **public key in `tauri.conf.json`** with the same `minisign-verify` check
  `release-rune.sh` uses. Also check that an empty password is now refused.
- [ ] If anything fails: restore the backup and stop.

### 5. Build v1.0.0

- [ ] `crates/quickboard-app/Cargo.toml` says `version = "1.0.0"` (it does; `Cargo.lock` matches).
- [ ] `docs/release-notes/v1.0.0.md` written (what changed for users; that existing installs need
  nothing; that Open at Login moves to System Settings → Login Items).
- [ ] `export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=…` (password manager) and `export QB_TEAM_ID=…`.
- [ ] `./scripts/release-rune.sh --bridge` (no `--publish`). It must end with the asset list and
  `release_check` passing against the **real** keys (`tauri.conf.json`'s updater key, the
  committed Rune key).

### 6. Publish (owner's go)

- [ ] Ask the owner. On their go: `./scripts/release-rune.sh --bridge --publish` (rebuilds and
  re-verifies), or upload `release/rune/*` (not `stage/`) to a Release `v1.0.0` marked **Latest**.
- [ ] Assets on the release: `latest.json`, `quickboard.app.tar.gz`, `quickboard.app.tar.gz.sig`,
  `quickboard-update.json`, `quickboard_1.0.0_aarch64.app.zip`, `quickboard_1.0.0_aarch64.dmg`.
- [ ] `curl -sL https://github.com/Tresnanda/quickboard/releases/latest/download/latest.json` shows
  1.0.0; `…/latest/download/quickboard-update.json` shows the manifest.
- [ ] On the owner's Mac: v0.3.0 offers 1.0.0; install; repeat the `qbtest` checks that apply
  (no prompt, data, paste, hotkeys, login item moved, Dock behaviour).

### 7. After v1.0.0 is out and the owner's Mac runs it

Delete the Tauri app and the JS toolchain in one commit (spec #7, M7), after a final check that no
install still runs v0.x:

- [ ] `src/`, `src-tauri/`, `index.html`, `panel.html`, `tray.html`, `public/`, `package.json`,
  `pnpm-lock.yaml`, `pnpm-workspace.yaml`, `tsconfig*.json`, `vite.config.ts`,
  `vitest.config.ts`, `eslint.config.js`, `postcss.config.js`, `tailwind.config.js`,
  `components.json`; `scripts/release.sh` and `scripts/setup-signing.sh`; the `src-tauri` member
  in the root `Cargo.toml`; `node_modules/` locally.
- [ ] CI: remove the `build-and-test` job (Tauri, pnpm) and add a `macos-latest` job that runs
  `cargo clippy -p quickboard-app --features production --all-targets --locked -- -D warnings`
  and `cargo test -p quickboard-app --locked`, so macOS-only code stays compiled in CI.
- [ ] `release-rune.sh` without `--bridge` from now on (the bridge needs `src-tauri/`). Releases
  after v1.0.0 carry no `latest.json`; a leftover v0.x install then sees no update and needs the
  `.dmg` by hand.
- [ ] Update `CLAUDE.md`'s "Shipping a release", `README.md`, `CONTEXT.md` (Tauri, webviews,
  IPC), `THIRD_PARTY_NOTICES.md` (drop JS packages), and `docs/RELEASING.md`'s Tauri sections.
- [ ] Optionally drop `identity::Identity::replaces_tauri`'s cutover code once every install has
  set `tauri_cutover` (keep the flag field: removing it needs no migration either).
