#!/usr/bin/env bash
# One time, on the release Mac: make the Ed25519 key that signs the Rune updater's manifest.
#
#   ./scripts/rune-update-keygen.sh
#
# Writes the private seed to ~/.quickboard/rune-update.key (0600; QB_RUNE_UPDATE_KEY overrides)
# and its public half beside it (rune-update.pub), prints the public key, and puts it in
# crates/quickboard-app/bundle/rune-update.pub, which you commit: every build embeds it, and the
# app accepts only manifests it signed. Refuses to overwrite an existing key: a new key would
# strand every installed app (they'd reject all later updates). Back the key up (password
# manager) and never commit it.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
KEY="${QB_RUNE_UPDATE_KEY:-$HOME/.quickboard/rune-update.key}"
PUB="${KEY%.key}.pub"
COMMITTED="$ROOT/crates/quickboard-app/bundle/rune-update.pub"
RUNE_GIT="https://github.com/anomalyco/rune"
TOOLS="${QB_RUNE_TOOLS:-$ROOT/target/rune-tools}"

die() { echo "ERROR: $*" >&2; exit 1; }

[ "${KEY##*.}" = "key" ] || die "the key file's name must end in .key ($KEY)"
[ -e "$KEY" ] && die "$KEY already exists. Refusing to overwrite it: installed apps trust its public key."
[ -e "$PUB" ] && die "$PUB already exists without $KEY. Move it away first if that key is truly gone."
if grep -qv '^#' "$COMMITTED" 2>/dev/null && [ -n "$(grep -v '^#' "$COMMITTED" | tr -d '[:space:]')" ]; then
  die "$COMMITTED already holds a public key. Installed apps trust it; keep using its private half."
fi

RUNE_REV="$(sed -n 's/^rune = .*rev = "\([0-9a-f]*\)".*/\1/p' "$ROOT/crates/quickboard-app/Cargo.toml" | head -1)"
[ -n "$RUNE_REV" ] || die "can't find the pinned Rune rev in crates/quickboard-app/Cargo.toml"
SIGNER="$TOOLS/bin/rune-update-sign"
if ! grep -q "^\"rune-update .*rev=$RUNE_REV#" "$TOOLS/.crates.toml" 2>/dev/null || [ ! -x "$SIGNER" ]; then
  echo "==> Installing rune-update-sign from Rune $RUNE_REV into $TOOLS"
  cargo install --locked --quiet --git "$RUNE_GIT" --rev "$RUNE_REV" rune-update \
    --bin rune-update-sign --features manifest-sign --root "$TOOLS"
fi

mkdir -p "$(dirname "$KEY")"
chmod 700 "$(dirname "$KEY")"
# keygen refuses to overwrite (no --force) and writes the seed 0600.
OUTPUT="$("$SIGNER" keygen --out "$KEY")"
PUBLIC="$(printf '%s\n' "$OUTPUT" | sed -n 's/^public_key_base64: //p')"
[ -n "$PUBLIC" ] || die "rune-update-sign printed no public key"
printf '%s\n' "$PUBLIC" >"$PUB"
{
  grep '^#' "$COMMITTED" 2>/dev/null || true
  printf '%s\n' "$PUBLIC"
} >"$COMMITTED.tmp"
mv "$COMMITTED.tmp" "$COMMITTED"

echo "==> Private key: $KEY (back it up now; never commit it)"
echo "==> Public key:  $PUBLIC"
echo "    written to $PUB and $COMMITTED"
echo "--> Next: commit crates/quickboard-app/bundle/rune-update.pub before building a release."
