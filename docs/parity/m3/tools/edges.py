"""Key edges (in points, 2x pixels / 2) of a Summon screenshot: card box from alpha,
row/selection boxes from the white fill, footer border, chip pills."""
import sys, json
from PIL import Image
def edges(path):
    im = Image.open(path).convert("RGBA")
    W, H = im.size
    px = im.load()
    # card: rows/cols where alpha is ~opaque (the shadow is translucent)
    opaque = lambda x, y: px[x, y][3] > 250
    cx = W // 2
    top = next(y for y in range(H) if opaque(cx, y))
    bottom = max(y for y in range(H) if opaque(cx, y))
    my = (top + bottom) // 2
    left = next(x for x in range(W) if opaque(x, my))
    right = max(x for x in range(W) if opaque(x, my))
    # white runs down a line through the rows at x=200px (inside rows, left of text)
    x = 200
    white = lambda y: px[x, y][:3] == (255, 255, 255)
    runs, y = [], top
    while y < bottom:
        if white(y):
            s = y
            while y < bottom and white(y): y += 1
            if y - s > 20: runs.append((s / 2, y / 2))
        y += 1
    # footer border: first row from the bottom where the card's fill darkens (the hairline)
    footer = None
    for y in range(bottom - 2, top, -1):
        r, g, b, a = px[cx, y]
        if (r, g, b) != px[cx, y + 1][:3] and r < 240:
            footer = y / 2; break
    # dark pill(s) on the chip row: scan the chip row's centre
    chip_y = None
    for y in range(top + 100, top + 200):
        if px[left + 60, y][:3] < (40, 40, 40): chip_y = y; break
    return {"card": [left / 2, top / 2, right / 2, bottom / 2, (right - left + 1) / 2, (bottom - top + 1) / 2],
            "white_runs": runs, "footer_border": footer, "chip_ink_top": None if chip_y is None else chip_y / 2}
print(json.dumps(edges(sys.argv[1])))
