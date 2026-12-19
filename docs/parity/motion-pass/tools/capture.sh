#!/bin/bash
# Motion pass: render each interaction in clips.txt headless at 60 fps and 2× with its real trigger
# (hotkey, click, poll timer), over the M0 backdrop, as an ffv1 clip for the M0 analyser and an
# H.264 clip for the side-by-sides; then analyse it with the matching recording's parameters.
# Usage: capture.sh WORKDIR LABEL [ONLY]   (LABEL: before | after; never /tmp)
# QUICKBOARD_MOTION picks the set (default: the shipped canonical one).
set -euo pipefail
TOOLS=$(cd "$(dirname "$0")" && pwd)
ROOT=$(git -C "$TOOLS" rev-parse --show-toplevel)
WORK=$1; LABEL=$2; ONLY=${3:-}
Q=${Q:-$ROOT/target/debug/quickboard}
A="$ROOT/reference/m0/tools/analyze.py"
mkdir -p "$WORK/$LABEL/ana" "$WORK/$LABEL/clips"
cd "$WORK/$LABEL"
grep -v '^#' "$TOOLS/clips.txt" | while IFS='|' read -r name env flags window script start frames hidden params ref; do
  [ -n "$name" ] || continue
  if [ -n "$ONLY" ] && ! grep -qE "$ONLY" <<<"$name"; then continue; fi
  rm -rf fr && mkdir fr
  envs=(); [ "$env" != "-" ] && envs=("$env")
  # shellcheck disable=SC2086
  env "${envs[@]}" "$Q" $flags --script "$TOOLS/$script" --window "$window" --scale 2 \
    --start "$start" --frames "$frames" --fps 60 --out fr </dev/null >"clips/$name.log" 2>&1 || true
  if ! ls fr/frame_*.png >/dev/null 2>&1; then
    echo "$name: no frames (see clips/$name.log)"; rm -rf fr; continue
  fi
  python3 "$TOOLS/compose.py" fr "clips/$name" "$hidden"
  ffmpeg -nostdin -loglevel error -y -framerate 60 -i "clips/$name/f_%04d.png" -c:v ffv1 "clips/$name.mkv"
  ffmpeg -nostdin -loglevel error -y -framerate 60 -i "clips/$name/f_%04d.png" -c:v libopenh264 -pix_fmt yuv420p -b:v 8M \
    -vf "scale=trunc(iw/4)*2:trunc(ih/4)*2" "clips/$name.mp4"
  rm -rf "clips/$name" fr
  # shellcheck disable=SC2086
  uv run -q "$A" "clips/$name.mkv" ana "$name" $params --note "$name ($LABEL)" </dev/null >/dev/null || true
  rm -f "clips/$name.mkv"
done
python3 "$TOOLS/summary.py" "$WORK/$LABEL/ana"
