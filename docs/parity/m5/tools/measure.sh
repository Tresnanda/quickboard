#!/bin/bash
# Motion parity for the main window: render motion/*.json headless at 60 fps in both motion sets,
# cut one clip per interaction, and run the M0 analyser on each with the parameters its
# reference recording was measured with. Writes ana/*.json, strips, and a summary table.
# Usage: docs/parity/m5/tools/measure.sh [WORKDIR]   (default ~/dev/tmp/m5-board/motion; never /tmp)
# ONLY="hover toast" re-runs just those scripts and keeps the other results.
set -euo pipefail
ROOT=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
TOOLS="$ROOT/docs/parity/m5/tools"
WORK=${1:-$HOME/dev/tmp/m5-board/motion}
Q="$ROOT/target/debug/quickboard"
A="$ROOT/reference/m0/tools/analyze.py"
mkdir -p "$WORK" && cd "$WORK"
[ -n "${ONLY:-}" ] || rm -rf ana clips
mkdir -p ana clips
# clip name: script, first frame, last frame (frames dumped from t = 0.9 s), analyser params
CLIPS=(
  "sheet-open    sheet   0 90   --thr 0.2 --gap 20"
  "sheet-close   sheet   90 180 --thr 0.2 --gap 20"
  "env-open      env     0 90   --thr 0.2 --gap 20"
  "env-close     env     90 180 --thr 0.2 --gap 20"
  "detail-open   detail  0 90   --thr 0.15 --gap 20"
  "detail-close  detail  90 180 --thr 0.15 --gap 20"
  "folder-hover  hover   0 90   --thr 0.15 --gap 30 --roi 500,330,400,300"
  "folder-leave  hover   90 180 --thr 0.15 --gap 30 --roi 500,330,400,300"
  "newitem-press press   0 180  --thr 0.03 --gap 30 --roi 20,140,440,100"
  "folder-drill  drill   0 90   --thr 0.2 --gap 20"
  "folder-back   drill   90 180 --thr 0.2 --gap 20"
  "toast         toast   0 180  --thr 0.06 --gap 30 --roi 400,1060,800,140"
)
for set in exact canonical; do
  for script in ${ONLY:-sheet env detail hover press drill toast}; do
    rm -rf "fr"; mkdir -p fr
    QUICKBOARD_DEMO_HOUR=19 QUICKBOARD_MOTION=$set "$Q" --demo --script "$TOOLS/motion/$script.json" \
      --scale 2 --start 0.9 --frames 180 --fps 60 --out fr >/dev/null 2>&1
    for c in "${CLIPS[@]}"; do
      read -r name s a b params <<<"$c"
      [ "$s" = "$script" ] || continue
      ffmpeg -loglevel error -y -framerate 60 -start_number "$a" -i fr/frame_%04d.png \
        -frames:v $((b - a)) -c:v ffv1 "clips/$name-$set.mkv"
      uv run -q "$A" "clips/$name-$set.mkv" ana "$name-$set" $params --note "$name ($set)" >/dev/null
    done
  done
done
rm -rf fr
python3 - <<'PY'
import json, glob
for p in sorted(glob.glob("ana/*.json")):
    segs = json.load(open(p))["segments"]
    print(p.split("/")[-1][:-5].ljust(26), " | ".join(
        f"start {round(s['start_ms'])} dur {round(s['duration_ms'])} t50 {s['t50_ms']} t90 {s['t90_ms']} t100 {s['t100_ms']} os {s['overshoot']}"
        for s in segs) or "no motion")
PY
