#!/bin/bash
# Linux: every 0.5 s, a process's RSS, PSS and anonymous memory (MB) and its CPU % since the
# last sample; then the peaks. Usage: sample.sh PID SECONDS LABEL
pid=$1; secs=$2; label=$3
hz=$(getconf CLK_TCK); prev=""; peak_rss=0; peak_pss=0
for i in $(seq 1 $((secs * 2))); do
  [ -d /proc/$pid ] || { echo "gone"; break; }
  read -r rss pss anon < <(awk '/^Rss:/{r=$2}/^Pss:/{p=$2}/^Anonymous:/{a=$2}END{print int(r/1024),int(p/1024),int(a/1024)}' /proc/$pid/smaps_rollup)
  t=$(awk '{print $14+$15}' /proc/$pid/stat)
  if [ -n "$prev" ]; then cpu=$(( (t - prev) * 100 * 2 / hz )); else cpu=0; fi
  prev=$t
  [ $rss -gt $peak_rss ] && peak_rss=$rss; [ $pss -gt $peak_pss ] && peak_pss=$pss
  echo "$label t=$(awk "BEGIN{print $i/2}") rss=$rss pss=$pss anon=$anon cpu=$cpu%"
  sleep 0.5
done
echo "$label PEAK rss=$peak_rss pss=$peak_pss  FINAL rss=$rss pss=$pss anon=$anon"
