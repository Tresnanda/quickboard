#!/bin/bash
# Motion parity for Settings and onboarding: render each interaction's window of the two motion
# scripts headless at 60 fps in both motion sets, put it over the M0 backdrop, and run the M0
# analyser with the matching recording's --thr/--gap/--roi.
# Usage: docs/parity/m6/tools/measure.sh [WORKDIR] [ONLY]   (default ~/dev/tmp/m6-motion; never /tmp)
# ONLY, a grep -E pattern, re-measures just the matching clips and keeps the other results.
set -euo pipefail
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
TOOLS="$ROOT/docs/parity/m6/tools"
WORK=${1:-$HOME/dev/tmp/m6-motion}
ONLY=${2:-}
Q="$ROOT/target/debug/quickboard"
A="$ROOT/reference/m0/tools/analyze.py"
mkdir -p "$WORK" && cd "$WORK"
[ -z "$ONLY" ] && rm -rf ana clips
mkdir -p ana clips
# name  | launch flags | script | start s | frames | analyser params (the recording's)
CLIPS=(
  "onb-01-to-02|--first-run|motion-onb|0.5|150|--thr 0.25 --gap 20"
  "onb-02-typing-preview|--first-run|motion-onb|2.2|60|--thr 0.2 --gap 30"
  "onb-03-to-04|--first-run|motion-onb|8.0|120|--thr 0.25 --gap 20"
  "onb-04-to-05|--first-run|motion-onb|10.0|120|--thr 0.25 --gap 20"
  "onb-05-toggle-row-off-on|--first-run|motion-onb|13.5|150|--thr 0.3 --gap 10 --roi 344,651,920,140"
  "set-toggle-reduce-motion|--demo --scene settings|motion-set|1.5|150|--thr 0.5 --gap 6 --roi 1380,240,120,80"
  "set-density-segmented|--demo --scene settings|motion-set|4.5|60|--thr 0.3 --gap 10 --roi 1140,120,360,70"
)
for set in exact canonical; do
  for c in "${CLIPS[@]}"; do
    IFS='|' read -r name flags script start frames params <<<"$c"
    if [ -n "$ONLY" ] && ! grep -qE "$ONLY" <<<"$name"; then continue; fi
    rm -rf fr && mkdir fr
    # shellcheck disable=SC2086
    QUICKBOARD_MOTION=$set "$Q" $flags --script "$TOOLS/scripts/$script.json" --scale 2 \
      --start "$start" --frames "$frames" --fps 60 --out fr >/dev/null 2>&1
    d="clips/$name-$set"
    python3 "$TOOLS/clip.py" fr "$d" 0 "$frames" 0
    ffmpeg -loglevel error -y -framerate 60 -i "$d/f_%04d.png" -c:v ffv1 "clips/$name-$set.mkv"
    rm -rf "$d" fr
    # shellcheck disable=SC2086
    uv run -q "$A" "clips/$name-$set.mkv" ana "$name-$set" $params --note "$name ($set)" >/dev/null
  done
done
python3 - <<'PY'
import json, glob
for p in sorted(glob.glob("ana/*.json")):
    for s in json.load(open(p))["segments"]:
        print(p.split("/")[-1], "start", round(s["start_ms"]), "duration", round(s["duration_ms"]),
              "t50", s["t50_ms"], "t90", s["t90_ms"], "t100", s["t100_ms"], "overshoot", s["overshoot"])
PY
