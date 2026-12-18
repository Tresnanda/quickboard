"""Side-by-side: reference | ours | per-pixel difference (amplified), with labels."""
import sys
from PIL import Image, ImageChops, ImageDraw, ImageFont
ref_p, ours_p, out_p = sys.argv[1:4]
ref = Image.open(ref_p).convert("RGBA")
ours = Image.open(ours_p).convert("RGBA")
bg = Image.new("RGBA", ref.size, (212, 212, 216, 255))  # the M0 backdrop #d4d4d8
r = Image.alpha_composite(bg, ref).convert("RGB")
o = Image.alpha_composite(bg, ours.resize(ref.size)).convert("RGB")
d = ImageChops.difference(r, o).point(lambda v: min(255, v * 4))
W, H = ref.size
pad, head = 16, 72
out = Image.new("RGB", (W * 3 + pad * 4, H + head + pad), (255, 255, 255))
dr = ImageDraw.Draw(out)
try:
    font = ImageFont.truetype("/usr/share/fonts/google-noto-vf/NotoSans[wght].ttf", 44)
except OSError:
    font = ImageFont.load_default()
for i, (img, label) in enumerate([(r, "reference (v0.2.5)"), (o, "Rune (M4)"), (d, "difference ×4")]):
    x = pad + i * (W + pad)
    out.paste(img, (x, head))
    dr.text((x, 12), label, fill=(20, 20, 20), font=font)
out = out.resize((out.width // 2, out.height // 2), Image.LANCZOS)
out.save(out_p, optimize=True)
