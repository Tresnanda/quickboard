#!/bin/bash
# Motion parity for the Summon panel: render scripts/motion.json headless in both motion sets,
# cut one clip per interaction (over the M0 backdrop), and run the M0 analyser on each.
# Usage: docs/parity/m3/tools/measure.sh [WORKDIR]   (default ~/dev/tmp/m3-summon; never /tmp)
set -euo pipefail
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
TOOLS="$ROOT/docs/parity/m3/tools"
WORK=${1:-$HOME/dev/tmp/m3-summon}
Q="$ROOT/target/debug/quickboard"
A="$ROOT/reference/m0/tools/analyze.py"
mkdir -p "$WORK" && cd "$WORK"
# frames are dumped from t = 0.9 s: open at 1.0, ↓ 2.0, ↓ 2.5, ↑ 3.0, Work 4.0, Engineering 5.0, back 6.0
declare -A R=( [open]="0 60 6" [nav]="60 150 0" [drill]="180 240 0" [pill]="240 300 0" [back]="300 390 0" )
declare -A P=( [open]="--thr 0.15 --gap 15" [nav]="--thr 0.1 --gap 6" [drill]="--thr 0.1 --gap 15" [pill]="--thr 0.1 --gap 15" [back]="--thr 0.1 --gap 15" )
rm -rf ana clips; mkdir -p ana clips
for set in exact canonical; do
  rm -rf "fr-$set"; mkdir -p "fr-$set"
  QUICKBOARD_MOTION=$set "$Q" --demo --script "$TOOLS/scripts/motion.json" --window summon --scale 2 \
    --start 0.9 --frames 390 --fps 60 --out "fr-$set" >/dev/null 2>&1
  for s in open nav drill pill back; do
    d="clips/$s-$set"
    python3 "$TOOLS/clip.py" "fr-$set" "$d" ${R[$s]}
    ffmpeg -loglevel error -y -framerate 60 -i "$d/f_%04d.png" -c:v ffv1 "clips/$s-$set.mkv"
    uv run -q "$A" "clips/$s-$set.mkv" ana "$s-$set" ${P[$s]} --note "$s ($set)" >/dev/null
  done
done
python3 - <<'PY'
import json, glob
for p in sorted(glob.glob("ana/*.json")):
    for s in json.load(open(p))["segments"]:
        print(p.split("/")[-1], "start", round(s["start_ms"]), "duration", round(s["duration_ms"]),
              "t50", s["t50_ms"], "t90", s["t90_ms"], "t100", s["t100_ms"], "overshoot", s["overshoot"])
PY
