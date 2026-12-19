#!/bin/bash
# Render the polish pass's states headless at 2x on the realistic fake dataset
# (QUICKBOARD_DEMO=real, crates/quickboard-app/src/real_demo.rs) with one binary.
# Usage: docs/parity/polish/tools/shots.sh BINARY OUTDIR   (OUTDIR under ~/dev/tmp, never /tmp)
set -euo pipefail
Q=$1; OUT=$2
S=$(cd "$(dirname "$0")" && pwd)/scripts
mkdir -p "$OUT"
export QUICKBOARD_DEMO=real QUICKBOARD_DEMO_HOUR=19
snap() { # name size ax script [extra args...]
  local name=$1 size=$2 ax=$3 script=$4; shift 4
  QUICKBOARD_DEMO_AX=$ax "$Q" --demo --script "$S/$script" --size "$size" --at 3.6 --scale 2 \
    --snap "$OUT/$name.png" "$@" >/dev/null 2>&1
}
for size in 800x600 640x480; do
  snap "board-$size" "$size" off ready.json
  snap "commit-$size" "$size" off cmt.json
  snap "commit-suggest-$size" "$size" off cmt-suggest.json
  snap "folder-$size" "$size" on folder.json
  snap "settings-$size" "$size" off ready.json --scene settings
done
snap tray 404x600 on tray.json --window tray
snap summon 700x540 on summon.json --window summon
