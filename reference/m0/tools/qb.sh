#!/usr/bin/env bash
# Capture helpers for the M0 reference set. Source it: `source qb.sh`.
#   QB_PROC   process name of the app under capture (default quickboard-m0ref)
#   QB_TOOLS  folder holding the compiled winlist/backdrop binaries
#   QB_OUT    where stills go;  QB_RAW  where raw videos go
QB_PROC=${QB_PROC:-quickboard-m0ref}
QB_TOOLS=${QB_TOOLS:-$HOME/dev/tmp/quickboard-m0/tools}
QB_OUT=${QB_OUT:-$HOME/dev/tmp/quickboard-m0/shots}
QB_RAW=${QB_RAW:-$HOME/dev/tmp/quickboard-m0/reference-raw}
QB_SCREEN_DEV=${QB_SCREEN_DEV:-2}   # avfoundation "Capture screen 0" index

# qbwin <title>  -> "id x y w h" of the app's on-screen window with that title (main=quickboard, Summon, Tray)
qbwin() { "$QB_TOOLS/winlist" "$QB_PROC" | awk -F'\t' -v t="$1" '$4==t {split($6,b,","); print $1, b[1], b[2], b[3], b[4]; exit}'; }

# qbshot <name> <title>  -> Retina PNG of that window (no OS shadow; transparent panels keep alpha)
qbshot() { local w; w=$(qbwin "$2"); [ -z "$w" ] && { echo "no window '$2'" >&2; return 1; }
  screencapture -x -o -l "${w%% *}" "$QB_OUT/$1.png" && echo "$QB_OUT/$1.png"; }

# qbregion <name> x y w h (points) -> Retina PNG of a screen region (for menus/tooltips that live in child windows)
qbregion() { screencapture -x -R "$2,$3,$4,$5" "$QB_OUT/$1.png" && echo "$QB_OUT/$1.png"; }

# qbrec <name> <seconds> x y w h (points) -> 60 fps H.264 of that region, in the background; prints the pid
qbrec() { local n=$1 d=$2 x=$(( $3*2 )) y=$(( $4*2 )) w=$(( $5*2 )) h=$(( $6*2 ))
  ffmpeg -hide_banner -loglevel error -y -f avfoundation -capture_cursor 0 -framerate 60 -pixel_format nv12 \
    -i "${QB_SCREEN_DEV}:none" -t "$d" -vf "crop=$w:$h:$x:$y" -c:v libx264 -preset ultrafast -crf 14 \
    -fps_mode passthrough "$QB_RAW/$n.mp4" & echo $!; }

# qbd <command...>  -> send one input command to the running M0Driver.app (m0driver.swift) and wait until done.
#   move x y [ms] | warp x y | down | up | click x y [count] | rclick x y | key <keycode> [cmd,alt,shift,ctrl]
#   type <text> | scroll <dy px> | sleep <ms>      (global points, top-left origin)
QB_DRV=${QB_DRV:-$HOME/dev/tmp/quickboard-m0}
qbd() { local s="$RANDOM$RANDOM"; echo "$s $*" > "$QB_DRV/driver.fifo"; until grep -qx "$s" "$QB_DRV/driver.ack"; do sleep 0.02; done; }
# key codes: space 49, return 36, esc 53, tab 48, delete 51, left 123, right 124, down 125, up 126,
#            a 0, c 8, v 9, k 40, n 45, comma 43, 1 18, 2 19
