"""Motion metrics for one keyed element's rect field through a rune --trace, one segment per
trigger time (ms). Reports, from the first changed frame (as the M0 recordings do): t50, t90,
settle (first frame from which it stays within 0.25 pt of rest) and overshoot."""
import json, sys, re
path, pat, field = sys.argv[1], re.compile(sys.argv[2]), int(sys.argv[3])  # 0 x, 1 y, 2 w, 3 h
triggers = [float(x) for x in sys.argv[4].split(",")]
names, series, val = {}, [], None
for line in open(path):
    f = json.loads(line)
    if "t" not in f: continue
    for m in f.get("m", []): names[m["id"]] = m["nm"]
    for e in f.get("e", []):
        if pat.search(names.get(e[0], "")): val = e[1 + field]
    series.append((f["t"], val))
ends = triggers[1:] + [series[-1][0] + 1]
for tr, end in zip(triggers, ends):
    seg = [(t, v) for t, v in series if tr - 20 <= t < end and v is not None]
    v0 = seg[0][1]; v1 = seg[-1][1]; span = v1 - v0
    if abs(span) < 0.5: print(f"trigger {tr:.0f}: no travel"); continue
    k0 = next(k for k in range(1, len(seg)) if abs(seg[k][1] - v0) > 1e-3)
    t0 = seg[k0][0]
    prog = [(t - t0, (v - v0) / span) for t, v in seg[k0:]]
    first = lambda th: next(dt for dt, p in prog if p >= th)
    settle = next(dt for k, (dt, p) in enumerate(prog) if all(abs(q - 1) * abs(span) <= 0.25 for _, q in prog[k:]))
    over = max(0, max(p for _, p in prog) - 1)
    print(f"key {tr:5.0f} ms  first change {t0:6.1f}  travel {span:+7.2f} pt  t50 {first(.5):5.1f}  t90 {first(.9):5.1f}  settle {settle:5.1f} ms  overshoot {over*100:.1f}%  {[round(p,3) for _,p in prog[:10]]}")
