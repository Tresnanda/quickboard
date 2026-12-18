#!/bin/bash
# Stills for M6 parity: render each state headless at scale 2 and build the side-by-sides in
# docs/parity/m6/ (reference | ours | difference ×4, over the M0 backdrop).
# Usage: docs/parity/m6/tools/stills.sh [WORKDIR]   (default ~/dev/tmp/m6-stills; never /tmp)
set -euo pipefail
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
TOOLS="$ROOT/docs/parity/m6/tools"
WORK=${1:-$HOME/dev/tmp/m6-stills}
Q="$ROOT/target/debug/quickboard"
REF="$ROOT/reference/m0/screens"
mkdir -p "$WORK"
# Settings: the demo board with the Settings scene, snapped 3 s in.
declare -A SET=( [set-01]=set-01-top [set-02]=set-02-page2 [set-03]=set-03-density-compact [set-04]=set-04-bottom )
for s in "${!SET[@]}"; do
  "$Q" --demo --scene settings --script "$TOOLS/scripts/$s.json" --at 3.0 --scale 2 --snap "$WORK/${SET[$s]}.png" >/dev/null 2>&1
  python3 "$TOOLS/sbs.py" "$REF/${SET[$s]}.png" "$WORK/${SET[$s]}.png" "$ROOT/docs/parity/m6/${SET[$s]}.png"
done
# Onboarding: a fresh first run; each state's script and snap time come from onb_scripts.py.
python3 "$TOOLS/onb_scripts.py" | while read -r name at; do
  "$Q" --first-run --script "$TOOLS/scripts/$name.json" --at "$at" --scale 2 --snap "$WORK/$name.png" >/dev/null 2>&1
  python3 "$TOOLS/sbs.py" "$REF/$name.png" "$WORK/$name.png" "$ROOT/docs/parity/m6/$name.png"
done
