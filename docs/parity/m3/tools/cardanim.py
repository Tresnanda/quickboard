"""Per frame: card opacity (alpha at an interior pixel), width (scale) and top edge (y), in points."""
import sys, glob
from PIL import Image
fps = float(sys.argv[2]) if len(sys.argv) > 2 else 60
t0 = float(sys.argv[3]) if len(sys.argv) > 3 else 0
for i, p in enumerate(sorted(glob.glob(sys.argv[1] + "/*.png"))):
    im = Image.open(p).convert("RGBA"); px = im.load(); W, H = im.size
    a = px[700, 600][3] / 255
    if a < 0.02: print(f"{t0 + i / fps * 1000:7.1f} ms  opacity {a:.3f}"); continue
    half = a * 255 * 0.5
    row = 600
    xs = [x for x in range(W) if px[x, row][3] >= half]
    col = 700
    ys = [y for y in range(H) if px[col, y][3] >= half]
    w = (xs[-1] - xs[0] + 1) / 2
    print(f"{t0 + i / fps * 1000:7.1f} ms  opacity {a:.3f}  width {w:6.1f} (scale {w / 620:.4f})  top {ys[0] / 2:5.1f}")
