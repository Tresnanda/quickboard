# Releasing Quickboard (in-app auto-update)

Quickboard self-updates: on launch it checks this repo's **latest GitHub Release**
for a `latest.json` feed and, if a newer signed build exists, offers "Install &
restart" (banner + Settings → Updates). Publishing is manual — you build and upload;
users' apps pick it up on their next launch.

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

## Gotchas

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
