"""One line per clip: each motion segment's start, duration, t50/t90/t100 and overshoot (ms)."""
import json, glob, sys
for p in sorted(glob.glob(f"{sys.argv[1]}/*.json")):
    segs = json.load(open(p))["segments"]
    name = p.split("/")[-1][:-5]
    print(name.ljust(20), " | ".join(
        f"@{round(s['start_ms'])} dur {round(s['duration_ms'])} t50 {s['t50_ms']} t90 {s['t90_ms']} t100 {s['t100_ms']} os {s['overshoot']}"
        for s in segs) or "no motion")
