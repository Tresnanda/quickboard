#!/bin/bash
# Motion parity for the Tray: render scripts/motion.json (Tray window) and motion-commit.json
# (main window) headless at 60 fps in both motion sets on the Tray demo, cut one clip per
# interaction over the M0 backdrop, and run the M0 analyser on each with the --thr/--gap of the
# matching recording.
# Usage: docs/parity/m4/tools/measure.sh [WORKDIR]   (default ~/dev/tmp/m4-tray; never /tmp)
set -euo pipefail
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
TOOLS="$ROOT/docs/parity/m4/tools"
WORK=${1:-$HOME/dev/tmp/m4-tray}
Q="$ROOT/target/debug/quickboard"
A="$ROOT/reference/m0/tools/analyze.py"
mkdir -p "$WORK" && cd "$WORK"
# Tray frames from t = 0.9 s: open 1.0, Trip → All 3.0, select 4.0, Clipboard 5.5, remove 7.5,
# Undo 8.5, close 9.8. Ranges are [first, last) frame and the frames the window is still hidden.
declare -A R=( [open]="0 54 6" [lane]="120 180 0" [select]="180 228 0" [view]="270 330 0"
               [rowexit]="390 450 0" [rowenter]="450 510 0" [close]="528 582 0" )
declare -A P=( [open]="--thr 0.1 --gap 15" [lane]="--thr 0.1 --gap 15" [select]="--thr 0.08 --gap 15"
               [view]="--thr 0.15 --gap 15" [close]="--thr 0.1 --gap 15"
               [rowexit]="--thr 0.1 --gap 15 --roi 40,340,720,90"
               [rowenter]="--thr 0.1 --gap 15 --roi 40,340,720,90"
               [commit]="--thr 0.15 --gap 20" )
rm -rf ana clips; mkdir -p ana clips
for set in exact canonical; do
  rm -rf "fr-$set" "fc-$set"; mkdir -p "fr-$set" "fc-$set"
  QUICKBOARD_DEMO=tray QUICKBOARD_MOTION=$set "$Q" --demo --script "$TOOLS/scripts/motion.json" \
    --window tray --scale 2 --start 0.9 --frames 582 --fps 60 --out "fr-$set" >/dev/null 2>&1
  # the commit sheet: Save all to board at 1.5 s, main window from 1.4 s
  QUICKBOARD_DEMO=tray QUICKBOARD_MOTION=$set "$Q" --demo --script "$TOOLS/scripts/motion-commit.json" \
    --scale 2 --start 1.4 --frames 60 --fps 60 --out "fc-$set" >/dev/null 2>&1
  for s in open lane select view rowexit rowenter close commit; do
    d="clips/$s-$set"
    if [ "$s" = commit ]; then python3 "$TOOLS/clip.py" "fc-$set" "$d" 0 60 0
    else python3 "$TOOLS/clip.py" "fr-$set" "$d" ${R[$s]}; fi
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
