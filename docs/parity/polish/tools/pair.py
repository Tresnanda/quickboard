"""Before | after side by side, at 1x, captioned. Usage: pair.py BEFORE_DIR AFTER_DIR OUT_DIR"""
import os
import sys

from PIL import Image, ImageDraw

before, after, out = sys.argv[1:4]
os.makedirs(out, exist_ok=True)


def flat(path):
    """The panels are transparent windows: lay them on the M4 tooling's grey."""
    im = Image.open(path).convert("RGBA")
    bg = Image.new("RGBA", im.size, (212, 212, 216, 255))
    return Image.alpha_composite(bg, im).convert("RGB")



for name in sorted(os.listdir(after)):
    if not name.endswith(".png") or not os.path.exists(os.path.join(before, name)):
        continue
    a, b = (flat(os.path.join(d, name)) for d in (before, after))
    a = a.resize((a.width // 2, a.height // 2), Image.LANCZOS)
    b = b.resize((b.width // 2, b.height // 2), Image.LANCZOS)
    gap, cap = 16, 24
    im = Image.new("RGB", (a.width + b.width + gap, max(a.height, b.height) + cap), "white")
    im.paste(a, (0, cap))
    im.paste(b, (a.width + gap, cap))
    d = ImageDraw.Draw(im)
    d.text((4, 6), "before (43d5ef6)", fill=(90, 90, 90))
    d.text((a.width + gap + 4, 6), "after", fill=(90, 90, 90))
    im.save(os.path.join(out, name), optimize=True)
    print(name)
