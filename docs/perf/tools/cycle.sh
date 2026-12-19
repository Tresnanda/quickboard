#!/bin/bash
# Linux: a hidden launch on the heavy demo data, the board opened at 10 s, closed at 40 s and
# opened again at 55 s, sampled for 75 s; prints each phase's peak and end RSS/PSS and CPU.
# BIN is a release build with `--features perf-demo`; run it in a desktop session
# (DISPLAY set; on fedora a screen-relay session, see docs/parity). The data folder is seeded on
# the first run and reused after. Usage: cycle.sh BIN LABEL DATA_DIR
set -u
bin=$1; label=$2; data=$3; here=$(dirname "$0")
QUICKBOARD_DEMO=heavy QUICKBOARD_DEMO_DIR=$data QUICKBOARD_DEMO_CYCLE=10,40,55 "$bin" --demo --hidden >/dev/null 2>&1 &
pid=$!
sleep 0.3
"$here/sample.sh" $pid 75 "$label" > "$label.log"
kill $pid
awk -v L="$label" '
/t=/{split($2,a,"=");t=a[2]+0; split($3,r,"=");rss=r[2]+0; split($4,p,"=");pss=p[2]+0; split($6,c,"=");cpu=c[2]+0;
 ph = t<10?"1-hidden":(t<40?"2-open":(t<55?"3-closed":"4-reopened"));
 if(rss>pk[ph])pk[ph]=rss; last[ph]=rss; lastp[ph]=pss; cs[ph]+=cpu; cn[ph]++}
END{for(k in pk) printf "%s %s: peakRSS=%d endRSS=%d endPSS=%d avgCPU=%.1f%%\n", L,k,pk[k],last[k],lastp[k],cs[k]/cn[k]}' "$label.log" | sort
