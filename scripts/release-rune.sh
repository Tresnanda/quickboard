#!/usr/bin/env bash
# Build, sign and package a Quickboard release of the Rune app (v1.0.0 and later).
#
#   ./scripts/release-rune.sh --bridge            v1.0.0: also the Tauri-updater bridge
#   ./scripts/release-rune.sh                     later releases: the Rune updater's assets only
#   ./scripts/release-rune.sh ... --publish       also create the GitHub Release via `gh`
#   ./scripts/release-rune.sh --dry-run [--bridge]
#       any OS: real build, stubbed signing (no codesign; throwaway updater keys made in the
#       output folder, never the real ones); never publishes
#
# Output in ./release/rune/ (gitignored):
#   quickboard_<v>_aarch64.app.zip     the Rune updater's payload (signed .app)
#   quickboard-update.json             the Rune updater's manifest, Ed25519-signed
#   quickboard_<v>_aarch64.dmg         for fresh installs
#   --bridge only, for v0.2.5/v0.3.0 installs on the Tauri updater:
#   quickboard.app.tar.gz (+ .sig)     the update payload, minisign-signed with the Tauri key
#   latest.json                        the Tauri feed, darwin-aarch64 -> this version
#
# Prereqs (docs/RELEASING.md, docs/m7-cutover.md), on the release Mac:
#   - an "Apple Development:" code-signing identity (QB_SIGN_IDENTITY picks one by name;
#     otherwise there must be exactly one), and QB_TEAM_ID set to its team;
#   - the Rune update key at ~/.quickboard/rune-update.key (scripts/rune-update-keygen.sh), its
#     public half committed in crates/quickboard-app/bundle/rune-update.pub;
#   - --bridge: the Tauri updater key at ~/.tauri/quickboard.key, its password in
#     TAURI_SIGNING_PRIVATE_KEY_PASSWORD (an empty password is refused), and `pnpm install` done.
# Bump `version` in crates/quickboard-app/Cargo.toml (and Cargo.lock) first.
#
# Fails hard -- nothing is assembled or published -- on a version mismatch, a missing key, an
# unsigned, ad-hoc or wrongly signed app, or a bundle that isn't the Tauri app's identity.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# QB_RELEASE_REPO: a public test repository for the M7 install test (docs/m7-cutover.md).
REPO="${QB_RELEASE_REPO:-Tresnanda/quickboard}"
BUNDLE_ID="tech.treshnanda.quickboard"
APP_NAME="quickboard"
EXE="quickboard"
MANIFEST_ASSET="quickboard-update.json"
BRIDGE_ASSET="quickboard.app.tar.gz"
LOGIN_AGENT="tech.treshnanda.quickboard.login.plist"
CRATE="$ROOT/crates/quickboard-app"
PUBKEY_FILE="$CRATE/bundle/rune-update.pub"
OUT="${QB_RELEASE_OUT:-$ROOT/release/rune}"
TAURI_KEY="${TAURI_SIGNING_PRIVATE_KEY_PATH:-$HOME/.tauri/quickboard.key}"
RUNE_KEY="${QB_RUNE_UPDATE_KEY:-$HOME/.quickboard/rune-update.key}"
RUNE_GIT="https://github.com/anomalyco/rune"
TOOLS="${QB_RUNE_TOOLS:-$ROOT/target/rune-tools}"

BRIDGE=0 PUBLISH=0 DRY=0
for arg in "$@"; do
  case "$arg" in
    --bridge) BRIDGE=1 ;;
    --publish) PUBLISH=1 ;;
    --dry-run) DRY=1 ;;
    -h|--help) sed -n '2,29p' "$0"; exit 0 ;;
    *) echo "ERROR: unknown argument $arg (see --help)" >&2; exit 2 ;;
  esac
done

die() { echo "ERROR: $*" >&2; exit 1; }
step() { echo "==> $*"; }
stub() { echo "--> DRY RUN: $*"; }

[ "$DRY" -eq 1 ] && [ "$PUBLISH" -eq 1 ] && die "--dry-run never publishes; drop --publish"
IS_MAC=0; [ "$(uname -s)" = "Darwin" ] && IS_MAC=1
if [ "$DRY" -eq 0 ]; then
  [ "$IS_MAC" -eq 1 ] || die "a real release builds on the Mac; use --dry-run elsewhere"
  [ "$(uname -m)" = "arm64" ] || die "Quickboard ships Apple Silicon (arm64) builds only; this Mac is $(uname -m)"
fi

# --- Version: one source of truth, in sync everywhere it's written ---------------------------

VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$CRATE/Cargo.toml" | head -1)"
LOCK_VERSION="$(awk '/^name = "quickboard-app"$/ { getline; gsub(/version = |"/, ""); print; exit }' "$ROOT/Cargo.lock")"
[ -n "$VERSION" ] || die "no version in $CRATE/Cargo.toml"
[ "$VERSION" = "$LOCK_VERSION" ] \
  || die "version mismatch: crates/quickboard-app/Cargo.toml=$VERSION Cargo.lock=$LOCK_VERSION. Run cargo check to update the lock."
printf '%s\n' "$VERSION" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' \
  || die "version $VERSION isn't plain MAJOR.MINOR.PATCH"
IFS=. read -r MAJOR MINOR PATCH <<<"$VERSION"
# The Rune manifest's monotonic sequence: increases with every SemVer release.
SEQUENCE=$((MAJOR * 1000000 + MINOR * 1000 + PATCH))
TAG="v$VERSION"

semver_gt() { [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -1)" = "$1" ]; }
TAURI_CONF="$ROOT/src-tauri/tauri.conf.json"
if [ "$BRIDGE" -eq 1 ]; then
  [ -f "$TAURI_CONF" ] || die "--bridge needs src-tauri/ (the Tauri app's version and updater key)"
  TAURI_VERSION="$(sed -n 's/^  "version": "\(.*\)",$/\1/p' "$TAURI_CONF" | head -1)"
  [ -n "$TAURI_VERSION" ] || die "no version in $TAURI_CONF"
  semver_gt "$VERSION" "$TAURI_VERSION" \
    || die "the bridge must be newer than the Tauri app ($TAURI_VERSION), or its updater won't offer it; this is $VERSION"
  [ "$MAJOR" -ge 1 ] || die "the Rune app ships as 1.0.0 or later; this is $VERSION"
elif [ "$VERSION" = "1.0.0" ]; then
  die "v1.0.0 is the bridge release that moves Tauri installs to Rune: pass --bridge"
fi

WITH_BRIDGE=""; [ "$BRIDGE" -eq 1 ] && WITH_BRIDGE=", with the Tauri bridge"
[ "$REPO" = "Tresnanda/quickboard" ] || echo "--> QB_RELEASE_REPO: asset URLs point at $REPO, not the real repository"
step "Releasing quickboard $TAG (Rune manifest sequence $SEQUENCE)$WITH_BRIDGE"
rm -rf "$OUT"; mkdir -p "$OUT"
STAGE="$OUT/stage"; mkdir -p "$STAGE"

# --- Tools: Rune's CLI and manifest signer, from the rev the app pins --------------------------

RUNE_REV="$(sed -n 's/^rune = .*rev = "\([0-9a-f]*\)".*/\1/p' "$CRATE/Cargo.toml" | head -1)"
[ -n "$RUNE_REV" ] || die "can't find the pinned Rune rev in $CRATE/Cargo.toml"
tool() { # tool <bin> <crate> [cargo install args...]: the pinned-rev build of <bin>
  local bin="$1" crate="$2"; shift 2
  if ! grep -q "^\"$crate .*rev=$RUNE_REV#" "$TOOLS/.crates.toml" 2>/dev/null \
     || [ ! -x "$TOOLS/bin/$bin" ]; then
    step "Installing $bin from Rune $RUNE_REV into $TOOLS"
    cargo install --locked --quiet --git "$RUNE_GIT" --rev "$RUNE_REV" "$crate" "$@" --root "$TOOLS" >&2
  fi
  echo "$TOOLS/bin/$bin"
}
SIGNER="$(tool rune-update-sign rune-update --bin rune-update-sign --features manifest-sign)"

# --- Keys -----------------------------------------------------------------------------------------

if [ "$DRY" -eq 1 ]; then
  # Throwaway keys, made here: a dry run never reads the real ones.
  KEYS="$OUT/dry-run-keys"; mkdir -p "$KEYS"
  TAURI_KEY=""
  RUNE_KEY="$KEYS/rune-update.key"
  "$SIGNER" keygen --out "$RUNE_KEY" | sed -n 's/^public_key_base64: //p' >"$KEYS/rune-update.pub"
  stub "Rune manifest key: throwaway $RUNE_KEY (the build embeds the committed public key)"
else
  [ -f "$RUNE_KEY" ] || die "no Rune update key at $RUNE_KEY. Run scripts/rune-update-keygen.sh once (docs/m7-cutover.md)."
  COMMITTED_PUB="$(grep -v '^#' "$PUBKEY_FILE" | tr -d '[:space:]' || true)"
  [ -n "$COMMITTED_PUB" ] || die "$PUBKEY_FILE has no public key: commit the one rune-update-keygen.sh printed"
  RUNE_PUB_FILE="${RUNE_KEY%.key}.pub"
  [ -f "$RUNE_PUB_FILE" ] || die "no $RUNE_PUB_FILE next to the key (rune-update-keygen.sh writes it)"
  [ "$(tr -d '[:space:]' <"$RUNE_PUB_FILE")" = "$COMMITTED_PUB" ] \
    || die "$PUBKEY_FILE doesn't match $RUNE_PUB_FILE: the app would reject this release's manifest"
fi
if [ "$BRIDGE" -eq 1 ]; then
  if [ "$DRY" -eq 1 ]; then
    TAURI_KEY="$KEYS/tauri.key"
    TAURI_SIGNING_PRIVATE_KEY_PASSWORD="dry-run-throwaway"
    if (cd "$ROOT" && pnpm exec tauri --version) >/dev/null 2>&1; then
      (cd "$ROOT" && pnpm exec tauri signer generate --ci -w "$TAURI_KEY" -p "$TAURI_SIGNING_PRIVATE_KEY_PASSWORD") >/dev/null
      stub "Tauri updater key: throwaway $TAURI_KEY"
    else
      TAURI_KEY=""
      stub "no @tauri-apps/cli here (pnpm install); the bridge signature is a placeholder"
    fi
  else
    [ -f "$TAURI_KEY" ] || die "Tauri updater key not found at $TAURI_KEY (docs/RELEASING.md)"
    [ -n "${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}" ] \
      || die "TAURI_SIGNING_PRIVATE_KEY_PASSWORD is empty. Export the updater key's password first (docs/RELEASING.md)."
    (cd "$ROOT" && pnpm exec tauri --version) >/dev/null 2>&1 \
      || die "the Tauri CLI isn't installed: run pnpm install (the bridge is signed with its signer)"
  fi
  export TAURI_SIGNING_PRIVATE_KEY_PASSWORD
fi

# --- Code-signing identity (as release.sh picks it) ----------------------------------------------

if [ "$DRY" -eq 0 ]; then
  IDENTITIES="$( (security find-identity -v -p codesigning 2>/dev/null || true) | sed -n 's/^[[:space:]]*[0-9][0-9]*) [0-9A-F]\{40\} "\(.*\)"$/\1/p' | sort -u)"
  if [ -n "${QB_SIGN_IDENTITY:-}" ]; then
    SIGN_ID="$QB_SIGN_IDENTITY"
    printf '%s\n' "$IDENTITIES" | grep -Fxq "$SIGN_ID" \
      || die "QB_SIGN_IDENTITY \"$SIGN_ID\" is not a valid code-signing identity in your keychain. Valid identities:
$IDENTITIES"
  else
    DEV_IDS="$(printf '%s\n' "$IDENTITIES" | grep '^Apple Development: ' || true)"
    COUNT="$(printf '%s' "$DEV_IDS" | grep -c . || true)"
    [ "$COUNT" -eq 1 ] || die "found $COUNT \"Apple Development:\" identities; set QB_SIGN_IDENTITY to the one to use.
${DEV_IDS:-(none: sign in to Xcode with your Apple ID and create an Apple Development certificate)}"
    SIGN_ID="$DEV_IDS"
  fi
  # The app checks updates are signed by this team, so the build needs it (never committed).
  [ -n "${QB_TEAM_ID:-}" ] || die "set QB_TEAM_ID to the signing identity's team: the app embeds it to check later updates"
  export QB_TEAM_ID
  step "Signing identity: $SIGN_ID (team $QB_TEAM_ID)"
else
  SIGN_ID=""
  stub "no code-signing identity; QB_TEAM_ID=${QB_TEAM_ID:-<unset>}"
fi

# --- Build and bundle -----------------------------------------------------------------------------

APP="$STAGE/$APP_NAME.app"
RUNE="$(tool rune rune-cli)"
# rune bundle reads [package.metadata.rune.bundle] in crates/quickboard-app/Cargo.toml (id,
# name, executable, icon, Assets.car, Info.plist keys, the production feature). It leaves the
# app unsigned (ad-hoc on a Mac): this script signs once the login agent is in, with the
# hardened runtime, the way rune bundle would.
if [ "$IS_MAC" -eq 1 ]; then
  step "rune bundle (production, release build)"
  (cd "$ROOT" && env -u APPLE_SIGN_IDENTITY -u RUNE_BUNDLE_SIGN_IDENTITY \
    "$RUNE" bundle -p quickboard-app --out-dir "$STAGE" --format app)
else
  step "cargo build --release (production)"
  (cd "$ROOT" && cargo build --release --locked -p quickboard-app --bin "$EXE" --features production)
  TARGET_DIR="$(cd "$ROOT" && cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"
  stub "rune bundle lays out the .app around this host's binary (a Mac builds the real one)"
  (cd "$ROOT" && env -u APPLE_SIGN_IDENTITY -u RUNE_BUNDLE_SIGN_IDENTITY \
    "$RUNE" bundle -p quickboard-app --target aarch64-apple-darwin \
    --bin-path "$TARGET_DIR/release/$EXE" --out-dir "$STAGE" --format app)
fi
[ -d "$APP" ] || die "no $APP_NAME.app in $STAGE"

# The login item's LaunchAgent (identity::LOGIN_AGENT_PLIST): login launches pass --hidden.
mkdir -p "$APP/Contents/Library/LaunchAgents"
cp "$CRATE/bundle/macos/$LOGIN_AGENT" "$APP/Contents/Library/LaunchAgents/$LOGIN_AGENT"

# --- Identity checks: the Tauri app's, so installs keep their data, key and permissions --------

plist_get() { # plist_get <key>
  if [ "$IS_MAC" -eq 1 ]; then
    /usr/libexec/PlistBuddy -c "Print :$1" "$APP/Contents/Info.plist" 2>/dev/null || true
  else
    sed -n "/<key>$1<\/key>/{n;s/.*<string>\(.*\)<\/string>.*/\1/p;}" "$APP/Contents/Info.plist"
  fi
}
[ "$(plist_get CFBundleIdentifier)" = "$BUNDLE_ID" ] || die "CFBundleIdentifier is $(plist_get CFBundleIdentifier), not $BUNDLE_ID"
[ "$(plist_get CFBundleExecutable)" = "$EXE" ] || die "CFBundleExecutable is $(plist_get CFBundleExecutable), not $EXE (the Tauri updater relaunches Contents/MacOS/$EXE)"
[ "$(plist_get CFBundleShortVersionString)" = "$VERSION" ] || die "the bundle says version $(plist_get CFBundleShortVersionString), not $VERSION"
[ "$(plist_get CFBundleIconName)" = "logo_glass" ] || die "CFBundleIconName isn't logo_glass"
[ -x "$APP/Contents/MacOS/$EXE" ] || die "no executable at Contents/MacOS/$EXE"
for f in Resources/icon.icns Resources/Assets.car "Library/LaunchAgents/$LOGIN_AGENT"; do
  [ -f "$APP/Contents/$f" ] || die "the bundle lacks Contents/$f"
done
step "Bundle identity: $BUNDLE_ID, executable $EXE, version $VERSION"

# --- Sign and verify --------------------------------------------------------------------------

if [ "$DRY" -eq 0 ]; then
  step "codesign (hardened runtime) as $SIGN_ID"
  xattr -cr "$APP" # codesign refuses Finder info and resource forks ("detritus")
  codesign --force --deep --options runtime --timestamp --sign "$SIGN_ID" "$APP"
  codesign --verify --deep --strict "$APP" || die "$APP fails codesign --verify"
  SIG_INFO="$(codesign -dvv "$APP" 2>&1)"
  printf '%s\n' "$SIG_INFO" | grep -q '^Signature=adhoc' && die "$APP is ad-hoc signed, not signed by $SIGN_ID"
  printf '%s\n' "$SIG_INFO" | grep -Fxq "Authority=$SIGN_ID" || die "$APP is not signed by $SIGN_ID:
$SIG_INFO"
  printf '%s\n' "$SIG_INFO" | grep -Fxq "Identifier=$BUNDLE_ID" || die "$APP's signing identifier isn't $BUNDLE_ID"
  printf '%s\n' "$SIG_INFO" | grep -q '^CodeDirectory .*flags=.*(runtime)' || die "$APP lacks the hardened runtime"
  TEAM="$(printf '%s\n' "$SIG_INFO" | sed -n 's/^TeamIdentifier=//p')"
  { [ -n "$TEAM" ] && [ "$TEAM" != "not set" ]; } || die "$APP has no Team ID"
  [ "$TEAM" = "$QB_TEAM_ID" ] || die "$APP is signed for team $TEAM, expected QB_TEAM_ID=$QB_TEAM_ID"
  step "Signed by $SIGN_ID (team $TEAM), verified"
else
  stub "codesign --force --deep --options runtime --timestamp --sign <identity> $APP_NAME.app"
  stub "codesign --verify --deep --strict, signer, team, hardened runtime checks"
fi

# --- The Rune updater's payload and manifest ------------------------------------------------------

ZIP_NAME="${APP_NAME}_${VERSION}_aarch64.app.zip"
step "Rune payload: $ZIP_NAME"
if [ "$IS_MAC" -eq 1 ]; then
  ditto -c -k --keepParent --norsrc --noextattr "$APP" "$OUT/$ZIP_NAME"
else
  (cd "$STAGE" && python3 -I -m zipfile -c "$OUT/$ZIP_NAME" "$APP_NAME.app")
fi

step "Rune manifest: $MANIFEST_ASSET (Ed25519, sequence $SEQUENCE)"
NOTES_FILE="$ROOT/docs/release-notes/$TAG.md"
NOTES_ARGS=(--notes "See the release notes on GitHub.")
[ -f "$NOTES_FILE" ] && NOTES_ARGS=(--notes-file "$NOTES_FILE")
"$SIGNER" manifest --app quickboard --artifact desktop --channel stable \
  --version "$VERSION" --sequence "$SEQUENCE" \
  --target "darwin-aarch64=$OUT/$ZIP_NAME@https://github.com/$REPO/releases/download/$TAG/$ZIP_NAME" \
  --key-file "$RUNE_KEY" "${NOTES_ARGS[@]}" -o "$OUT/$MANIFEST_ASSET"
grep -q "\"version\": *\"$VERSION\"" "$OUT/$MANIFEST_ASSET" || die "$MANIFEST_ASSET doesn't name version $VERSION"
grep -q '"signature"' "$OUT/$MANIFEST_ASSET" || die "$MANIFEST_ASSET carries no signature"

# --- The bridge: what v0.2.5 / v0.3.0's Tauri updater installs -----------------------------------

if [ "$BRIDGE" -eq 1 ]; then
  step "Tauri bridge: $BRIDGE_ASSET"
  # One top folder, quickboard.app/ (the Tauri updater drops the first path component and
  # moves the rest over the installed .app). No AppleDouble (._*) files or xattrs: they'd
  # land inside the bundle and break its signature.
  (cd "$STAGE" && COPYFILE_DISABLE=1 tar --no-xattrs -czf "$OUT/$BRIDGE_ASSET" "$APP_NAME.app")
  LISTING="$(tar -tzf "$OUT/$BRIDGE_ASSET")"
  BAD="$(printf '%s\n' "$LISTING" | grep -v "^$APP_NAME\.app/" || true)"
  [ -z "$BAD" ] || die "$BRIDGE_ASSET has entries outside $APP_NAME.app/: $BAD"
  [ -z "$(printf '%s\n' "$LISTING" | grep '/\._' || true)" ] || die "$BRIDGE_ASSET contains AppleDouble files"
  printf '%s\n' "$LISTING" | grep -Fqx "$APP_NAME.app/Contents/MacOS/$EXE" \
    || die "$BRIDGE_ASSET lacks $APP_NAME.app/Contents/MacOS/$EXE"
  printf '%s\n' "$LISTING" | grep -Fqx "$APP_NAME.app/Contents/Library/LaunchAgents/$LOGIN_AGENT" \
    || die "$BRIDGE_ASSET lacks the login LaunchAgent"

  if [ -n "$TAURI_KEY" ]; then
    (cd "$ROOT" && env -u TAURI_SIGNING_PRIVATE_KEY \
      pnpm exec tauri signer sign -f "$TAURI_KEY" "$OUT/$BRIDGE_ASSET") >/dev/null
  else
    printf 'DRY-RUN-PLACEHOLDER' >"$OUT/$BRIDGE_ASSET.sig"
  fi
  [ -s "$OUT/$BRIDGE_ASSET.sig" ] || die "the bridge signature $OUT/$BRIDGE_ASSET.sig is empty"

  cat >"$OUT/latest.json" <<JSON
{
  "version": "$VERSION",
  "pub_date": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "notes": "Quickboard $VERSION. See the release notes on GitHub.",
  "platforms": {
    "darwin-aarch64": {
      "signature": "$(cat "$OUT/$BRIDGE_ASSET.sig")",
      "url": "https://github.com/$REPO/releases/download/$TAG/$BRIDGE_ASSET"
    }
  }
}
JSON
fi

# --- Read it back the way the updaters will ------------------------------------------------------

step "Verifying the assets as the Tauri updater and the Rune app will"
CHECK_ENV=(QB_RELEASE_DIR="$OUT" QB_RELEASE_REPO="$REPO")
if [ "$DRY" -eq 1 ]; then
  CHECK_ENV+=(QB_RUNE_PUBKEY_FILE="$KEYS/rune-update.pub")
  if [ -n "${TAURI_KEY:-}" ]; then CHECK_ENV+=(QB_TAURI_PUBKEY_FILE="$TAURI_KEY.pub"); else CHECK_ENV+=(QB_TAURI_PUBKEY_FILE=""); fi
fi
(cd "$ROOT" && env "${CHECK_ENV[@]}" cargo test --locked --quiet -p quickboard-app --test release_check -- --ignored) \
  || die "the assembled release doesn't verify (see above)"

# --- Fresh installs ---------------------------------------------------------------------------------

DMG_NAME="${APP_NAME}_${VERSION}_aarch64.dmg"
if [ "$DRY" -eq 0 ]; then
  step "Disk image: $DMG_NAME"
  hdiutil create -quiet -volname "$APP_NAME" -srcfolder "$APP" -ov -format UDZO "$OUT/$DMG_NAME"
else
  stub "hdiutil create $DMG_NAME"
  DMG_NAME=""
fi

ASSETS=("$OUT/$MANIFEST_ASSET" "$OUT/$ZIP_NAME")
[ -n "$DMG_NAME" ] && ASSETS+=("$OUT/$DMG_NAME")
[ "$BRIDGE" -eq 1 ] && ASSETS+=("$OUT/latest.json" "$OUT/$BRIDGE_ASSET" "$OUT/$BRIDGE_ASSET.sig")
step "Assembled $OUT:"
for a in "${ASSETS[@]}"; do echo "    $(basename "$a")"; done

if [ "$PUBLISH" -eq 1 ]; then
  command -v gh >/dev/null || die "gh CLI not found -- install it or upload $OUT manually"
  step "Publishing $TAG to GitHub (marked Latest)"
  NOTES=(--notes "Release $TAG")
  [ -f "$NOTES_FILE" ] && NOTES=(--notes-file "$NOTES_FILE")
  gh release create "$TAG" "${ASSETS[@]}" --repo "$REPO" --title "$TAG" "${NOTES[@]}" --latest
  step "Published $TAG."
elif [ "$DRY" -eq 0 ]; then
  echo "--> Next: re-run with --publish, or create the GitHub Release $TAG (Latest) and upload the files above."
fi
