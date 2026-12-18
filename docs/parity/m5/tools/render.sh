#!/bin/bash
# Render every M5 parity state and its side-by-side. Usage: render.sh ROOT WORKDIR
set -euo pipefail
T=$1; W=$2; Q=$T/target/debug/quickboard; S=$T/docs/parity/m5/tools/scripts; R=$T/reference/m0/screens
cd "$W"
declare -A REF=( [brd-02]=brd-02-accessibility-banner [brd-13]=brd-13-home-all-envs [brd-08]=brd-08-inside-folder [brd-16]=brd-16-favorites [sht-newitem-note-empty]=sht-newitem-note-empty [sht-newenv-empty]=sht-newenv-empty [sht-profile-editor]=sht-profile-editor [cmd-01]=cmd-01-palette-open [sht-detail-note-pinned]=sht-detail-note-pinned [sht-detail-confidential-hidden]=sht-detail-confidential-hidden [sht-folder-editor]=sht-folder-editor )
for n in "${!REF[@]}"; do
  ax=on; [ "$n" = brd-02 ] && ax=off
  QUICKBOARD_DEMO_AX=$ax QUICKBOARD_DEMO_HOUR=19 "$Q" --demo --script "$S/$n.json" --snap "ours-$n.png" --at 3.2 --scale 2 >/dev/null 2>&1
  python3 "$T/docs/parity/m5/tools/sbs.py" "$R/${REF[$n]}.png" "ours-$n.png" "sbs-$n.png"
done
