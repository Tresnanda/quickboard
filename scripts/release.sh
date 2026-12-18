#!/usr/bin/env bash
# Build + package a signed Quickboard release for the in-app updater.
#
#   ./scripts/release.sh            build + assemble ./release (you upload manually)
#   ./scripts/release.sh --publish  also create the GitHub Release via `gh` + upload
#
# Prereqs (see docs/RELEASING.md):
#   - the updater signing key at ~/.tauri/quickboard.key and its password in
#     TAURI_SIGNING_PRIVATE_KEY_PASSWORD (an empty password is refused);
#   - an "Apple Development:" code-signing identity in the login keychain
#     (QB_SIGN_IDENTITY picks one by name; otherwise there must be exactly one).
# The updater offers a release only when tauri.conf.json `version` is higher than
# the installed one -- bump it before running.
#
# Fails hard -- nothing is assembled -- on an unsigned, ad-hoc signed or
# wrongly signed app, or a missing updater signature.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
KEY="${TAURI_SIGNING_PRIVATE_KEY_PATH:-$HOME/.tauri/quickboard.key}"
REPO="Tresnanda/quickboard"
PUBLISH="${1:-}"

die() { echo "ERROR: $*" >&2; exit 1; }

[ -f "$KEY" ] || die "updater signing key not found at $KEY (see docs/RELEASING.md)"
[ -n "${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}" ] \
  || die "TAURI_SIGNING_PRIVATE_KEY_PASSWORD is empty. Export the updater key's password first (see docs/RELEASING.md)."

VERSION="$(node -p "require('$ROOT/src-tauri/tauri.conf.json').version")"

# The three version manifests must agree (AGENTS.md release rule) — a partial bump
# ships an artifact whose internal metadata disagrees with the updater feed.
PKG_VERSION="$(node -p "require('$ROOT/package.json').version")"
CARGO_VERSION="$(grep -m1 '^version = ' "$ROOT/src-tauri/Cargo.toml" | sed 's/version = "\(.*\)"/\1/')"
LOCK_VERSION="$(awk '/^name = "quickboard"$/ { getline; gsub(/version = |"/, ""); print; exit }' "$ROOT/Cargo.lock")"
if [ "$VERSION" != "$PKG_VERSION" ] || [ "$VERSION" != "$CARGO_VERSION" ] || [ "$VERSION" != "$LOCK_VERSION" ]; then
  die "version mismatch: tauri.conf.json=$VERSION package.json=$PKG_VERSION src-tauri/Cargo.toml=$CARGO_VERSION Cargo.lock=$LOCK_VERSION. Bump all four before releasing."
fi

TAG="v$VERSION"
echo "==> Building quickboard $TAG"

export TAURI_SIGNING_PRIVATE_KEY="$(cat "$KEY")"
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD

# Apple code signing with the owner's personal Apple Development identity (ADR
# 0005). Its Team ID makes keychain access and macOS permissions follow the team
# rather than each exact binary, so updates stay silent. Never hardcode the
# identity here: this repo is public.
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
export APPLE_SIGNING_IDENTITY="$SIGN_ID"
echo "==> Signing identity: $SIGN_ID"

pnpm tauri build

# The repo is a Cargo workspace, so bundles land in the workspace target dir
# (repo-root `target/`, or $CARGO_TARGET_DIR) — ask cargo instead of guessing.
TARGET_DIR="$(cd "$ROOT" && cargo metadata --format-version 1 --no-deps | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>console.log(JSON.parse(s).target_directory))')"
BUNDLE="$TARGET_DIR/release/bundle"
TARGZ="$(ls "$BUNDLE"/macos/*.app.tar.gz 2>/dev/null | head -1 || true)"
SIG="$(ls "$BUNDLE"/macos/*.app.tar.gz.sig 2>/dev/null | head -1 || true)"
DMG="$(ls "$BUNDLE"/dmg/*.dmg 2>/dev/null | head -1 || true)"

[ -n "$TARGZ" ] && [ -f "$SIG" ] || die "updater artifacts missing -- is bundle.createUpdaterArtifacts true?"
[ -s "$SIG" ] || die "the updater signature $SIG is empty"

# The app must carry a real signature from SIGN_ID with a Team ID: an unsigned
# or ad-hoc build would make every installed Mac re-prompt for the keychain and
# reset Accessibility.
APP="$(ls -d "$BUNDLE"/macos/*.app 2>/dev/null | head -1 || true)"
[ -n "$APP" ] || die "no .app in $BUNDLE/macos"
codesign --verify --deep --strict "$APP" || die "$APP fails codesign --verify"
SIG_INFO="$(codesign -dvv "$APP" 2>&1)"
printf '%s\n' "$SIG_INFO" | grep -q '^Signature=adhoc' && die "$APP is ad-hoc signed, not signed by $SIGN_ID"
printf '%s\n' "$SIG_INFO" | grep -Fxq "Authority=$SIGN_ID" || die "$APP is not signed by $SIGN_ID:
$SIG_INFO"
TEAM="$(printf '%s\n' "$SIG_INFO" | sed -n 's/^TeamIdentifier=//p')"
{ [ -n "$TEAM" ] && [ "$TEAM" != "not set" ]; } || die "$APP has no Team ID"
if [ -n "${QB_TEAM_ID:-}" ] && [ "$TEAM" != "$QB_TEAM_ID" ]; then
  die "$APP is signed for team $TEAM, expected QB_TEAM_ID=$QB_TEAM_ID"
fi
echo "==> Signed by $SIGN_ID (team $TEAM)"

# Apple-Silicon build -> darwin-aarch64 (Intel would be darwin-x86_64; a universal
# build should list BOTH keys pointing at the same archive).
if [ "$(uname -m)" = "arm64" ]; then PLAT="darwin-aarch64"; else PLAT="darwin-x86_64"; fi

OUT="$ROOT/release"; rm -rf "$OUT"; mkdir -p "$OUT"
cp "$TARGZ" "$OUT/"; [ -n "$DMG" ] && cp "$DMG" "$OUT/"
TARGZ_NAME="$(basename "$TARGZ")"

cat > "$OUT/latest.json" <<JSON
{
  "version": "$VERSION",
  "pub_date": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "notes": "See the release notes on GitHub.",
  "platforms": {
    "$PLAT": {
      "signature": "$(cat "$SIG")",
      "url": "https://github.com/$REPO/releases/download/$TAG/$TARGZ_NAME"
    }
  }
}
JSON

echo "==> Assembled ./release ($TARGZ_NAME + latest.json${DMG:+ + dmg})"

if [ "$PUBLISH" = "--publish" ]; then
  command -v gh >/dev/null || { echo "ERROR: gh CLI not found -- install it or upload ./release manually"; exit 1; }
  echo "==> Publishing $TAG to GitHub"
  ASSETS=("$OUT/latest.json" "$OUT/$TARGZ_NAME"); [ -n "$DMG" ] && ASSETS+=("$OUT/$(basename "$DMG")")
  gh release create "$TAG" "${ASSETS[@]}" --repo "$REPO" --title "$TAG" --notes "Release $TAG" --latest
  echo "==> Published $TAG. Installed apps will offer it on next launch."
else
  echo "--> Next: create a GitHub Release tagged $TAG and upload the files in ./release,"
  echo "    or re-run with --publish to do it via gh."
fi
