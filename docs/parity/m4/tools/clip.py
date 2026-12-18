"""Copy frames [a, b) of a dump into a clip dir over the M0 backdrop (#d4d4d8); frames before `blank` show the bare backdrop (the window is hidden)."""
import sys, os
from PIL import Image
src, dst, a, b, blank = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
os.makedirs(dst, exist_ok=True)
for k, i in enumerate(range(a, b)):
    im = Image.open(f"{src}/frame_{i:04d}.png").convert("RGBA")
    bg = Image.new("RGBA", im.size, (212, 212, 216, 255))
    out = bg if i < blank else Image.alpha_composite(bg, im)
    out.convert("RGB").save(f"{dst}/f_{k:04d}.png")
