# Releasing Quickboard (in-app auto-update)

Quickboard self-updates from this repo's **latest GitHub Release**. Publishing is
manual — you build and upload; users' apps pick it up on their next launch.

There are two apps and two updaters:

| Versions | App | Script | Feed asset the installed app reads |
|---|---|---|---|
| v0.x (up to v0.3.x) | Tauri + React (`src-tauri/`, `src/`) | `scripts/release.sh` | `latest.json` (Tauri updater, minisign) |
| **v1.0.0**, the cutover | Rune (`crates/quickboard-app`, `--features production`) | `scripts/release-rune.sh --bridge` | both: `latest.json` moves v0.x installs to 1.0.0; `quickboard-update.json` for later |
| v1.0.1 and later | Rune | `scripts/release-rune.sh` | `quickboard-update.json` (Rune updater, Ed25519) |

The sections from here to "v1.0.0: the cutover to the Rune app" are the Tauri app's
(v0.x) process. Once v1.0.0 has shipped, follow "Releasing the Rune app (v1.0.0 and
later)".

## One-time setup (already done)

- **Signing key**: `~/.tauri/quickboard.key` (private — **never commit; back it up**)
  and `~/.tauri/quickboard.key.pub`. The public key is baked into
  `src-tauri/tauri.conf.json` → `plugins.updater.pubkey`.
  > If you lose the private key you can't ship updates to installed apps — you'd
  > have to re-key and everyone reinstalls manually. Keep a backup (e.g. a password
  > manager).
- **Config**: `bundle.createUpdaterArtifacts: true` and the updater endpoint point
  at `https://github.com/Tresnanda/quickboard/releases/latest/download/latest.json`.

- **Key password**: `release.sh` refuses to run unless `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
  holds the key's password (an empty password is an error, not a default). Keep the
  password in your password manager and export it in the shell you release from.
  To set or change it: `pnpm tauri signer generate -w ~/.tauri/quickboard.key -f`
  (this changes the pubkey, so update `plugins.updater.pubkey` in the config too).

### Code signing (so the keychain and permissions survive updates)

From **v0.3.0**, builds are signed with the owner's **personal Apple Development
identity** (free personal team; ADR 0005). Its Team ID is what macOS ties keychain
access and Accessibility permission to, so later updates don't ask again. The old
"Quickboard Self-Signed" certificate (`scripts/setup-signing.sh`) had no Team ID, so
every update prompted for the keychain password; it is retired.

One-time setup on the release Mac:

1. Sign in to Xcode with your Apple ID (Xcode → Settings → Accounts), then
   **Manage Certificates → + → Apple Development**. This puts an
   `Apple Development: <you> (<id>)` identity in your login keychain.
2. Check it: `security find-identity -v -p codesigning` lists it.

`release.sh` picks the identity itself: `QB_SIGN_IDENTITY` if set (the full name, as
`find-identity` prints it), otherwise the single `Apple Development:` identity it finds.
It aborts if there are none or several. Optionally set `QB_TEAM_ID` to the expected team
and it checks the built app against it. Never commit the identity name or team to the
repo; it's public.

After `pnpm tauri build`, the script verifies the app (`codesign --verify --deep
--strict`, signed by that identity, a real Team ID, not ad-hoc) and **fails hard**
otherwise: an unsigned build must never reach the feed.

This is still **not** notarization: Gatekeeper shows "unidentified developer" on a
fresh install (right-click → Open once). A paid Developer ID is a separate decision.

## Cut a release

1. **Bump the version** in `src-tauri/tauri.conf.json`, `package.json`,
   `src-tauri/Cargo.toml` and the `quickboard` entry of the root `Cargo.lock`. The
   updater only offers a build whose version is **higher** than what's installed
   (SemVer); `release.sh` refuses to run if the four disagree.
2. **Build + package** (signs the app and the update, assembles `./release/`):
   ```sh
   export TAURI_SIGNING_PRIVATE_KEY_PASSWORD='…'   # from your password manager
   ./scripts/release.sh            # build only
   ./scripts/release.sh --publish  # build + create the GitHub Release via `gh`
   ```
   The script sets the signing env vars, runs `pnpm tauri build`, then writes
   `release/latest.json` + copies the `.app.tar.gz` (the update payload) and the
   `.dmg` (for fresh installs). The repo is a Cargo workspace (`quickboard-core`
   + `src-tauri`), so the bundles come from the workspace target dir,
   `target/release/bundle/` at the repo root (not `src-tauri/target/`); the
   script asks `cargo metadata` for it, so `CARGO_TARGET_DIR` is honoured too.
3. **Publish** (if you didn't use `--publish`): create a GitHub Release tagged
   `v<version>`, mark it **Latest**, and upload the three files from `./release/`
   (`latest.json`, `*.app.tar.gz`, `*.dmg`).

That's it. Open installed apps will see the update on next launch.

## What the pieces are

- **`*.app.tar.gz`** — the update payload the installed app downloads and swaps in.
- **`*.app.tar.gz.sig`** — its signature; its contents go into `latest.json`.
- **`latest.json`** — the feed the endpoint serves. `version` + per-platform
  `signature`/`url`. The macOS-arm64 key is `darwin-aarch64`.
- **`*.dmg`** — only for people installing fresh; not used by the updater.

## v0.3.0: one-time prompts on every existing install

v0.3.0 is the first build signed with the Apple Development identity, so macOS sees a
new signer once. Expect, on each Mac that updates from v0.2.x:

- **One keychain prompt** at the first launch: "quickboard wants to use your
  confidential information stored in "quickboard" in your keychain." Enter the login
  password and choose **Always Allow**. Choosing Deny makes the app show the recovery
  screen (the key can't be read); quit and reopen to be asked again.
- **One Accessibility re-grant**: auto-paste stops working until quickboard is
  allowed again in System Settings → Privacy & Security → Accessibility. The board's
  banner links there. If the old entry is still listed, remove it with − and add the
  app again.
- The data upgrade runs once on that launch (snapshot first, kept 14 days).

Later releases signed by the same team should update silently; re-verify that at
v0.3.0 → v0.3.1. The release notes in `docs/release-notes/v0.3.0.md` tell users this.

## Gotchas (Tauri app, v0.x)

- **First updater-enabled build must be installed manually.** The current prod app
  (v0.1.0, no updater) can't auto-update *to* the first updater build — drag that
  `.dmg` in once. Every release after that auto-updates.
- **Mark the release "Latest."** The endpoint resolves `releases/latest/...`; a
  pre-release/draft won't be served.
- **Intel + Apple Silicon.** `./scripts/release.sh` emits the key for the arch you
  build on. To cover both, build a universal app (`--target universal-apple-darwin`)
  and list the same archive under both `darwin-aarch64` and `darwin-x86_64`.
- **Gatekeeper.** The app isn't Apple-notarized. On *your* Mac auto-updates are
  fine (already approved). Distributing to others cleanly needs an Apple Developer
  cert + notarization (`bundle.macOS.signingIdentity` + notarization env), otherwise
  they hit "unidentified developer" on first launch.

## v1.0.0: the cutover to the Rune app

v1.0.0 is the Rune app with the Tauri app's exact identity (bundle id, executable
`quickboard`, data folder, keychain entry `quickboard`/`dek`, hotkeys, signing team), so an
install updated from v0.2.5 or v0.3.0 keeps its data, key and permissions. It reaches those
installs through the **Tauri** updater: the release also carries a `latest.json` whose
`darwin-aarch64` entry points at `quickboard.app.tar.gz`, the Rune `.app` packed the way the
Tauri updater unpacks it and signed with the existing updater key. Tauri's updater then
installs the Rune app over the old one and relaunches it (proven in M0b test 6).

The full runbook, with the evidence behind every identity choice and the local install test
from v0.3.0 (a throwaway macOS user, throwaway keys, a localhost Tauri feed and a test GitHub
repository for the Rune feed), is **[docs/m7-cutover.md](m7-cutover.md)**. In short:

1. **Before:** v0.3.0 is out and has run once on every Mac that will take v1.0.0 (it imports
   the old localStorage into core; the Rune app can't read WebKit storage).
2. **Test locally first** with throwaway keys (m7-cutover.md step 3).
3. **Make the Rune update key once:** `./scripts/rune-update-keygen.sh` → private seed in
   `~/.quickboard/rune-update.key` (0600; **back it up, never commit it**), public key printed
   and written to `crates/quickboard-app/bundle/rune-update.pub` — **commit that file**. It
   refuses to overwrite an existing key: every installed app trusts the public half, and a new
   key would strand them.
4. **Build:** `crates/quickboard-app/Cargo.toml` at `1.0.0`, then
   ```sh
   export TAURI_SIGNING_PRIVATE_KEY_PASSWORD='…'   # the Tauri updater key's password
   export QB_TEAM_ID='…'                            # the Apple Development identity's team
   ./scripts/release-rune.sh --bridge               # build, sign, verify, assemble release/rune/
   ```
5. **Publish on the owner's go:** `./scripts/release-rune.sh --bridge --publish`.

What `release-rune.sh --bridge` produces in `release/rune/` (gitignored):

| Asset | For |
|---|---|
| `latest.json` | v0.x installs (Tauri updater): version 1.0.0, `darwin-aarch64` → the tarball, minisign signature inline |
| `quickboard.app.tar.gz` (+ `.sig`) | the Tauri updater's payload: one top folder `quickboard.app/`, no xattrs or `._*` files |
| `quickboard-update.json` | the Rune updater's signed manifest (read by v1.0.0+) |
| `quickboard_1.0.0_aarch64.app.zip` | the Rune updater's payload |
| `quickboard_1.0.0_aarch64.dmg` | fresh installs |

The script refuses to run, or stops before anything is assembled, on: versions that disagree
(`crates/quickboard-app/Cargo.toml` vs `Cargo.lock`); a bridge that isn't newer than the Tauri
app's version, or 1.0.0 without `--bridge`; a missing Tauri key or an **empty
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`**; a **missing Rune update key**, or a committed public key
that doesn't match it; no unique Apple Development identity, or no `QB_TEAM_ID`; a bundle whose
id, executable, version or icon isn't the Tauri app's; an unsigned, ad-hoc, wrongly signed,
wrong-team or non-hardened-runtime app (`codesign --verify --deep --strict` first); and assets
that don't verify the way the updaters will read them (`tests/release_check.rs`: the bridge
with `minisign-verify` and the updater key from `src-tauri/tauri.conf.json`, the manifest with
the app's own feed and the committed Rune key).

`./scripts/release-rune.sh --dry-run --bridge` runs the whole thing on any OS without signing
(throwaway keys made in the output folder; never reads the real ones; never publishes).

## Releasing the Rune app (v1.0.0 and later)

The steady state once v1.0.0 has shipped. The Tauri app, `latest.json` and the JS toolchain
are gone after the cutover (m7-cutover.md step 7).

### How the Rune app updates

- On launch, once its data is open, the app checks quietly; Settings → Updates checks on
  demand. A newer release shows the board's update banner ("Version x is ready") and
  "Install & restart" in Settings. Nothing installs without a click.
- The feed is `https://github.com/Tresnanda/quickboard/releases/latest/download/quickboard-update.json`:
  a `schema: 1` manifest (app `quickboard`, artifact `desktop`, channel `stable`) with one
  `darwin-aarch64` target, Ed25519-signed by the Rune update key.
- The app accepts it only if: the signature verifies against the public key compiled in from
  `crates/quickboard-app/bundle/rune-update.pub`; its `sequence` is higher than any it has
  seen (`MAJOR·10⁶ + MINOR·10³ + PATCH`); the downloaded zip has the manifest's size and
  SHA-256; and the `.app` inside is signed by the Apple Development team the app was built
  with (`QB_TEAM_ID`), with bundle id `tech.treshnanda.quickboard` and the offered version.
- After the download it quits; Rune's update supervisor (the same binary, run with
  `--apply-update`) swaps the bundle in place and relaunches it.

### One-time setup (on the release Mac)

- The Apple Development identity, as above ("Code signing"), and its team in `QB_TEAM_ID`.
- `~/.quickboard/rune-update.key` from `scripts/rune-update-keygen.sh`, backed up in the
  owner's password manager. **If it's lost, installed apps can't be updated** (they only
  trust its public key): ship a build with a new key as a `.dmg` everyone installs by hand.
- Rust, and the Rune tools the scripts install on first use from the Rune rev the app pins
  (`target/rune-tools/bin/rune`, `rune-update-sign`).

### Cut a release

1. Bump `version` in `crates/quickboard-app/Cargo.toml`, then `cargo check` so `Cargo.lock`
   follows. The app offers only a higher SemVer; the script refuses a mismatch.
2. Write `docs/release-notes/v<version>.md` (the manifest and the GitHub Release use it).
3. Build, sign, verify and publish:
   ```sh
   export QB_TEAM_ID='…'
   ./scripts/release-rune.sh            # build + assemble release/rune/
   ./scripts/release-rune.sh --publish  # build + create the GitHub Release (Latest) via gh
   ```
   Without `--publish`, create Release `v<version>`, mark it **Latest**, and upload
   `quickboard-update.json`, `quickboard_<v>_aarch64.app.zip` and the `.dmg`.

### Gotchas (Rune app)

- **Never name the Rune manifest `latest.json`.** That's the Tauri updater's feed; v0.x
  installs read it until they're on v1.0.0.
- **Mark the release Latest** (`releases/latest/download/…` skips drafts and pre-releases).
- **Same team, always.** A build signed by another team fails the app's update check and makes
  every Mac re-prompt for the keychain and re-grant Accessibility.
- **Apple Silicon only.** The script refuses other Macs; the manifest lists `darwin-aarch64`.
- **Testing a feed:** `QB_RELEASE_REPO=owner/repo` points the assets at a public test
  repository and `QB_UPDATE_REPO=owner/repo` points an app at it (m7-cutover.md step 3).
  Signatures are still required.
- **Gatekeeper.** Still not notarized: a fresh install from the `.dmg` shows "unidentified
  developer" once. Updates aren't affected.
