#!/usr/bin/env bash
# Regenerates src/icons/generated.rs and docs/design/icon-map.png from the
# pinned Hugeicons package. Fetches the npm packages into a scratch folder
# (never the app's package.json), runs gen-icons.mjs, then deletes the folder.
#
#   crates/quickboard-theme/tools/gen-icons.sh            # module + review sheet
#   crates/quickboard-theme/tools/gen-icons.sh --no-sheet # module only
#
# Scratch defaults to ~/dev/tmp/qb-gen-icons (QB_SCRATCH overrides it). The
# pnpm store is whatever `pnpm config get store-dir` says.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo="$(cd "$here/../../.." && pwd)"
scratch="${QB_SCRATCH:-$HOME/dev/tmp/qb-gen-icons}"

pkgs=("@hugeicons/core-free-icons@4.5.0")
sheet=(--sheet "$repo/docs/design/icon-map.png")
if [[ "${1:-}" == "--no-sheet" ]]; then
  sheet=()
else
  pkgs+=("lucide-static@1.21.0" "@resvg/resvg-js@2.6.2")
fi

mkdir -p "$scratch"
trap 'rm -rf "$scratch"' EXIT
echo '{"name":"qb-gen-icons","private":true}' >"$scratch/package.json"
(cd "$scratch" && pnpm add --silent "${pkgs[@]}")
node "$here/gen-icons.mjs" "$scratch/node_modules" "${sheet[@]}"
