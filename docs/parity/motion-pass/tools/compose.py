"""Put a frame dump (frame_NNNN.png) over the M0 backdrop (#d4d4d8) as f_NNNN.png; the first
`hidden` frames show the bare backdrop (the panel window is still hidden)."""
import os, sys, glob
from PIL import Image
src, dst, hidden = sys.argv[1], sys.argv[2], int(sys.argv[3])
os.makedirs(dst, exist_ok=True)
for k, p in enumerate(sorted(glob.glob(f"{src}/frame_*.png"))):
    im = Image.open(p).convert("RGBA")
    bg = Image.new("RGBA", im.size, (212, 212, 216, 255))
    out = bg if k < hidden else Image.alpha_composite(bg, im)
    out.convert("RGB").save(f"{dst}/f_{k:04d}.png")
