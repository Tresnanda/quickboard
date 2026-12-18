"""Edges (points, 2x pixels / 2) of a Tray screenshot: the card box from alpha, then bands of
pixels that differ from the card fill (#fbfbfa) along one axis inside a strip of the other.

  bands.py IMG y  X0,X1      vertical spans of content within columns X0..X1 (points)
  bands.py IMG x  Y0,Y1      horizontal spans of content within rows Y0..Y1
  bands.py IMG card          the card box

Pass two images to print both, one line each. A span shorter than 1 pt is ignored; gaps under
`--gap` points (default 2) join spans."""
import sys
from PIL import Image

FILL = (0xFB, 0xFB, 0xFA)


def load(p):
    im = Image.open(p).convert("RGBA")
    return im, im.load()


def card(px, W, H):
    opaque = lambda x, y: px[x, y][3] > 250
    cx = W // 2
    top = next(y for y in range(H) if opaque(cx, y))
    bottom = max(y for y in range(H) if opaque(cx, y))
    my = (top + bottom) // 2
    left = next(x for x in range(W) if opaque(x, my))
    right = max(x for x in range(W) if opaque(x, my))
    return [left / 2, top / 2, (right + 1) / 2, (bottom + 1) / 2]


def differs(p, thr):
    r, g, b, a = p
    return a > 200 and max(abs(r - FILL[0]), abs(g - FILL[1]), abs(b - FILL[2])) > thr


def spans(px, axis, lo, hi, length, thr, gap):
    lo, hi = int(lo * 2), int(hi * 2)
    hits = []
    for i in range(length):
        rng = range(lo, hi)
        if axis == "y":
            hit = any(differs(px[x, i], thr) for x in rng)
        else:
            hit = any(differs(px[i, y], thr) for y in rng)
        hits.append(hit)
    out, i = [], 0
    while i < length:
        if hits[i]:
            s = i
            while i < length and hits[i]:
                i += 1
            out.append([s / 2, i / 2])
        else:
            i += 1
    merged = []
    for s in out:
        if merged and s[0] - merged[-1][1] < gap:
            merged[-1][1] = s[1]
        else:
            merged.append(s)
    return [s for s in merged if s[1] - s[0] >= 1]


def main():
    args = sys.argv[1:]
    gap = 2.0
    thr = 6
    if "--gap" in args:
        i = args.index("--gap"); gap = float(args[i + 1]); del args[i:i + 2]
    if "--thr" in args:
        i = args.index("--thr"); thr = int(args[i + 1]); del args[i:i + 2]
    imgs = [a for a in args if a.endswith(".png")]
    rest = [a for a in args if not a.endswith(".png")]
    for p in imgs:
        im, px = load(p)
        W, H = im.size
        if rest[0] == "card":
            print(p.split("/")[-1], card(px, W, H))
            continue
        lo, hi = [float(v) for v in rest[1].split(",")]
        n = H if rest[0] == "y" else W
        print(p.split("/")[-1], spans(px, rest[0], lo, hi, n, thr, gap))


main()
