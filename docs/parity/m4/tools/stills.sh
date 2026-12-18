#!/bin/bash
# Stills parity for the Tray: snap each scripts/*.json headless at scale 2 on the Tray demo
# (QUICKBOARD_DEMO=tray), then build reference | ours | diff ×4 into docs/parity/m4/.
# Usage: docs/parity/m4/tools/stills.sh [WORKDIR]   (default ~/dev/tmp/m4-tray; never /tmp)
set -euo pipefail
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
TOOLS="$ROOT/docs/parity/m4/tools"
OUT="$ROOT/docs/parity/m4"
WORK=${1:-$HOME/dev/tmp/m4-tray}
Q="$ROOT/target/debug/quickboard"
mkdir -p "$WORK"
cd "$ROOT"   # scripts name their dropped file relative to the repository
# snap time per state: after any notice has gone (3.2 s), or while it shows (tray-03, tray-12)
declare -A AT=( [tray-01]=6 [tray-02]=5 [tray-03]=5.2 [tray-12]=2.6 [tray-13]=3.4 )
# the main-window states compare one region (points: x0 y0 x1 y1)
declare -A CROP=( [cmt-01]="150 115 650 485" [brd-12]="320 10 790 76" )
for s in "$TOOLS"/scripts/*.json; do
  n=$(basename "$s" .json)
  case $n in motion*) continue ;; esac
  ref=$(ls "$ROOT"/reference/m0/screens/"$n"-*.png)
  if [ -n "${CROP[$n]:-}" ]; then
    QUICKBOARD_DEMO=tray "$Q" --demo --script "$s" --at 3 --scale 2 --snap "$WORK/$n.png" >/dev/null 2>&1
    python3 - "$ref" "$WORK/$n.png" "$WORK/$n" ${CROP[$n]} <<'PY'
import sys
from PIL import Image
ref, ours, stem, *box = sys.argv[1:]
box = tuple(int(v) * 2 for v in box)
Image.open(ref).crop(box).save(stem + "-ref-crop.png")
Image.open(ours).crop(box).save(stem + "-crop.png")
PY
    python3 "$TOOLS/sbs.py" "$WORK/$n-ref-crop.png" "$WORK/$n-crop.png" "$OUT/$(basename "$ref")"
  else
    QUICKBOARD_DEMO=tray "$Q" --demo --script "$s" --window tray --at "${AT[$n]:-3}" --scale 2 \
      --snap "$WORK/$n.png" >/dev/null 2>&1
    if [ "$n" = tray-12 ]; then
      # the reference is a screen region with the OS drag image: show ours on its own
      python3 - "$WORK/$n.png" "$OUT/tray-12-drop-overlay-rune.png" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("RGBA")
bg = Image.new("RGBA", im.size, (212, 212, 216, 255))
Image.alpha_composite(bg, im).convert("RGB").save(sys.argv[2])
PY
    else
      python3 "$TOOLS/sbs.py" "$ref" "$WORK/$n.png" "$OUT/$(basename "$ref")"
    fi
  fi
  echo "$n"
done
