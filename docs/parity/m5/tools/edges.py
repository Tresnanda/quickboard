"""Edge offsets between a reference and our screenshot (both 2x, opaque window captures).

Scans the given lines (h:Y scans a row at Y pt, v:X a column at X pt), finds strong luminance
steps in each image, pairs each reference edge with our nearest one, and prints the offsets in
points. Usage: edges.py REF.png OURS.png h:91 v:120 ...
"""
import sys
from PIL import Image

def lum(p):
    return 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]

def edges(im, spec, thr=18):
    axis, at = spec.split(":")
    at = int(float(at) * 2)
    W, H = im.size
    px = im.load()
    n = W if axis == "h" else H
    vals = [lum(px[i, at] if axis == "h" else px[at, i]) for i in range(n)]
    out, last = [], -10
    for i in range(1, n):
        if abs(vals[i] - vals[i - 1]) > thr and i - last > 6:
            out.append(i / 2)
            last = i
    return out

ref = Image.open(sys.argv[1]).convert("RGB")
ours = Image.open(sys.argv[2]).convert("RGB").resize(ref.size)
worst = 0.0
for spec in sys.argv[3:]:
    r, o = edges(ref, spec), edges(ours, spec)
    pairs = []
    for e in r:
        near = min(o, key=lambda x: abs(x - e)) if o else None
        if near is not None and abs(near - e) <= 6:
            pairs.append((e, near - e))
    d = [abs(x) for _, x in pairs]
    worst = max([worst] + d)
    print(f"{spec:>8}: {len(pairs)}/{len(r)} edges paired, max |Δ| {max(d) if d else 0:.1f} pt, "
          f"median {sorted(d)[len(d)//2] if d else 0:.1f} pt  " + " ".join(f"{e:.0f}{x:+.1f}" for e, x in pairs[:40]))
print(f"worst paired offset: {worst:.1f} pt")
