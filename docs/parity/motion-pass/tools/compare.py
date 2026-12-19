"""Markdown table of each clip's motion against its v0.2.5 recording, before and after.

usage: python3 compare.py BEFORE_DIR AFTER_DIR

Each cell lists the clip's motion segments as `t90 / settle ms, overshoot %`: t90 is when
90% of the change has happened, settle is when it stops (t100), both from the segment's start
(analyze.py). The reference cell is the recording's segment the clip matches (clips.txt's
`recording[:segment]`), or all of them.
"""
import json, os, sys

TOOLS = os.path.dirname(os.path.abspath(__file__))
REC = os.path.join(TOOLS, "../../../../reference/m0/recordings")


def cell(segs):
    if not segs:
        return "no motion"
    return "; ".join(
        f"{round(s['t90_ms'])} / {round(s['t100_ms'])}"
        + (f", {s['overshoot'] * 100:.1f}%" if s["overshoot"] >= 0.005 else "")
        for s in segs)


def clip(d, name):
    p = os.path.join(d, "ana", f"{name}.json")
    return cell(json.load(open(p))["segments"]) if os.path.exists(p) else "not captured"


before, after = sys.argv[1], sys.argv[2]
print("| clip | v0.2.5 recording | v0.2.5 | before | after |")
print("|---|---|---|---|---|")
for line in open(os.path.join(TOOLS, "clips.txt")):
    if line.startswith("#") or not line.strip():
        continue
    f = line.rstrip("\n").split("|")
    name, ref = f[0], f[9]
    rec, _, seg = ref.partition(":")
    segs = json.load(open(os.path.join(REC, f"{rec}.json")))["segments"]
    if seg:
        segs = [segs[int(seg)]]
    print(f"| {name} | `{ref}` | {cell(segs)} | {clip(before, name)} | {clip(after, name)} |")
