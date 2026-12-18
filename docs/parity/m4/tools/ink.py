"""Ink bbox (points) of dark pixels inside a region given in points: x0,y0,x1,y1."""
import sys
from PIL import Image
def ink(path, box, thr=120):
    im = Image.open(path).convert("RGBA"); px = im.load()
    x0, y0, x1, y1 = [int(v * 2) for v in box]
    pts = [(x, y) for y in range(y0, y1) for x in range(x0, x1) if px[x, y][3] > 200 and sum(px[x, y][:3]) / 3 < thr]
    if not pts: return None
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    return [min(xs) / 2, min(ys) / 2, (max(xs) + 1) / 2, (max(ys) + 1) / 2]
box = [float(v) for v in sys.argv[3].split(",")]
for p in sys.argv[1:3]: print(p.split("/")[-1], ink(p, box))
