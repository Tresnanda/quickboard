# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow"]
# ///
"""Side-by-side MP4: v0.2.5's reference frames | Rune before | Rune after, on one timescale.

usage: uv run sbs.py NAME REF[:SEG] BEFORE_DIR AFTER_DIR OUT.mp4

- REF is a recording in reference/m0/recordings/ (its .jpg strip and .json). The strip holds
  10 frames per segment, sampled evenly from the frame before the change to the frame after it
  settles (analyze.py). Each one is held from its recorded time until the next one's, so the
  reference runs at its real speed, in steps.
- BEFORE_DIR and AFTER_DIR are capture.sh LABEL folders: clips/NAME.mp4 (60 fps) and
  ana/NAME.json (the analyser's segments). Each clip is aligned on its first motion segment's
  start, as the reference is on SEG's; a missing clip leaves its panel blank.
- Writes 60 fps H.264 (openh264) frames 720 pt tall in total, with a caption over each panel.
"""
import json, os, subprocess, sys, tempfile
from PIL import Image, ImageDraw, ImageFont

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True,
                      cwd=os.path.dirname(os.path.abspath(__file__))).stdout.strip()
REC = os.path.join(ROOT, "reference/m0/recordings")
H = 480          # panel height in px
LEAD = 0.25      # seconds shown before the motion starts
TAIL = 0.6       # seconds after the longest one settles
FPS = 60


def strip_tiles(name, seg):
    """The strip's tiles for segment `seg`, with their frame indices."""
    im = Image.open(f"{REC}/{name}.jpg").convert("RGB")
    meta = json.load(open(f"{REC}/{name}.json"))
    s = meta["segments"][seg]
    first, last = s["first_frame"], s["last_frame"]
    n = 10
    idx = [round((first - 1) + (last + 1 - (first - 1)) * k / (n - 1)) for k in range(n)]
    times = meta["frame_times_ms"]
    t0 = times[first]
    w, h = im.size
    # One row per segment, about 256 px each (less when the screenshots are short).
    rh = h // max(1, len(meta["segments"]))
    y0 = seg * rh
    grey = im.convert("L")
    # Ten tiles side by side; each one's screenshot is the non-white box under its label.
    tiles = []
    for k in range(n):
        a, b = round(k * w / n), round((k + 1) * w / n)
        xs = [x for x in range(a, b) if any(grey.getpixel((x, y)) < 240 for y in range(y0 + rh * 5 // 16, y0 + rh - 6, 10))]
        top = y0
        for y in range(y0 + 10, y0 + min(90, rh // 3)):
            row = [grey.getpixel((x, y)) for x in range(a + 20, b - 20, 3)]
            if sum(1 for v in row if v < 252) > 0.8 * len(row):
                top = y
                break
        tiles.append(im.crop((xs[0], top, xs[-1] + 1, y0 + rh)) if xs else im.crop((a, y0, b, y0 + rh)))
    tt = [(times[i] - t0) / 1000.0 if 0 <= i < len(times) else 0.0 for i in idx]
    return tiles, tt, (s["duration_ms"] / 1000.0)


def clip_frames(folder, name):
    """(frames dir, motion start s, motion duration s) of a capture, or None."""
    mp4 = f"{folder}/clips/{name}.mp4"
    ana = f"{folder}/ana/{name}.json"
    if not os.path.exists(mp4):
        return None
    tmp = tempfile.mkdtemp(dir=os.path.dirname(os.path.abspath(folder)))
    subprocess.run(["ffmpeg", "-nostdin", "-loglevel", "error", "-i", mp4, f"{tmp}/f_%05d.png"], check=True)
    start, dur = 0.0, 0.0
    if os.path.exists(ana):
        segs = json.load(open(ana))["segments"]
        if segs:
            start = segs[0]["start_ms"] / 1000.0
            dur = (segs[-1]["start_ms"] + segs[-1]["duration_ms"]) / 1000.0 - start
    files = sorted(os.listdir(tmp))
    return tmp, files, start, dur


def fit(im, h):
    w = max(1, round(im.width * h / im.height))
    return im.resize((w, h), Image.LANCZOS)


def main():
    name, ref, before_dir, after_dir, out = sys.argv[1:6]
    seg = 0
    if ":" in ref:
        ref, seg = ref.split(":")
        seg = int(seg)
    tiles, tt, ref_dur = strip_tiles(ref, seg)
    clips = [clip_frames(before_dir, name), clip_frames(after_dir, name)]
    total = LEAD + max([ref_dur] + [c[3] for c in clips if c]) + TAIL
    font = ImageFont.load_default(size=18)
    labels = ["v0.2.5 (reference frames)", "Rune, before", "Rune, after"]
    sample = fit(tiles[0], H)
    widths = [sample.width] + [fit(Image.open(f"{c[0]}/{c[1][0]}"), H).width if c else sample.width for c in clips]
    W = sum(widths) + 16 * 2
    W += W % 2
    work = tempfile.mkdtemp(dir=os.path.dirname(os.path.abspath(out)))
    for k in range(int(total * FPS)):
        t = k / FPS - LEAD
        canvas = Image.new("RGB", (W, H + 40), (24, 24, 27))
        d = ImageDraw.Draw(canvas)
        x = 0
        i = max([j for j, v in enumerate(tt) if v <= t] or [0])
        panels = [tiles[i].resize((widths[0], H), Image.LANCZOS)]
        for c in clips:
            if not c:
                panels.append(None)
                continue
            tmp, files, start, _ = c
            f = min(len(files) - 1, max(0, round((start + t) * FPS)))
            panels.append(fit(Image.open(f"{tmp}/{files[f]}"), H))
        for p, wdt, lab in zip(panels, widths, labels):
            if p is not None:
                canvas.paste(p, (x, 40))
            d.text((x + 8, 10), lab, fill=(235, 235, 240), font=font)
            x += wdt + 16
        d.text((W - 150, 10), f"t = {t * 1000:+5.0f} ms", fill=(160, 160, 170), font=font)
        canvas.save(f"{work}/f_{k:05d}.png")
    subprocess.run(["ffmpeg", "-nostdin", "-loglevel", "error", "-y", "-framerate", str(FPS), "-i",
                    f"{work}/f_%05d.png", "-c:v", "libopenh264", "-b:v", "6M", "-pix_fmt", "yuv420p",
                    out], check=True)
    for d_ in [work] + [c[0] for c in clips if c]:
        for f in os.listdir(d_):
            os.remove(os.path.join(d_, f))
        os.rmdir(d_)
    print(out)


if __name__ == "__main__":
    main()
