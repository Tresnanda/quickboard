# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Measure a 60 fps screen recording of one microinteraction.

usage: uv run analyze.py VIDEO OUTDIR NAME [--thr 0.35] [--gap 8] [--strip 10] [--roi x,y,w,h]

Writes OUTDIR/NAME.json and OUTDIR/NAME.jpg (frame strip, one row per motion segment).

Method
- Every frame is decoded at 1/4 scale, greyscale (float 0..255). pts come from ffprobe
  (the recording keeps capture timestamps: -fps_mode passthrough).
- diff[i] = mean |f[i] - f[i-1]|. A frame is "active" when diff > thr. Active runs closer
  than `gap` frames merge into one segment (one animation, e.g. open; a later run = close).
- For a segment: start = pts of the first changed frame, settle = pts of the last changed
  frame, duration = settle - start.
- progress[t] = <f[t]-f0, f1-f0> / |f1-f0|^2 with f0 the frame before start and f1 the
  frame after settle: 0 -> 1 for a fade, roughly monotone for a move/scale. Overshoot is
  max(progress) - 1 when > 0.01 (a spring that passes its target). It is a pixel-space
  proxy, exact for opacity, approximate for transforms.
- bbox[t] = bounding box (full-res px of the cropped video) of pixels differing from f1
  by > 8 levels: where motion still is, per frame.
"""
import argparse, json, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont


def probe(video):
    out = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
                          "stream=width,height,avg_frame_rate:frame=pts_time", "-of", "json", video],
                         capture_output=True, text=True, check=True).stdout
    j = json.loads(out)
    s = j["streams"][0]
    pts = [float(f["pts_time"]) for f in j["frames"]]
    return s["width"], s["height"], s["avg_frame_rate"], pts


def decode_small(video, w, h, roi):
    sw, sh = w // 4, h // 4
    vf = f"scale={sw}:{sh},format=gray"
    if roi:
        x, y, rw, rh = roi
        vf = f"crop={rw}:{rh}:{x}:{y}," + f"scale={rw//4}:{rh//4},format=gray"
        sw, sh = rw // 4, rh // 4
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", video, "-vf", vf, "-fps_mode", "passthrough",
                          "-f", "rawvideo", "-"], capture_output=True, check=True).stdout
    n = len(raw) // (sw * sh)
    return np.frombuffer(raw[: n * sw * sh], np.uint8).reshape(n, sh, sw).astype(np.float32)


def grab(video, idxs, width):
    sel = "+".join(f"eq(n\\,{i})" for i in idxs)
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", video, "-vf", f"select='{sel}',scale={width}:-2",
                          "-fps_mode", "passthrough", "-f", "image2pipe", "-vcodec", "png", "-"],
                         capture_output=True, check=True).stdout
    imgs, start = [], 0
    sig = b"\x89PNG\r\n\x1a\n"
    parts = raw.split(sig)[1:]
    import io
    for p in parts:
        imgs.append(Image.open(io.BytesIO(sig + p)).convert("RGB"))
    return imgs


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("video"); ap.add_argument("outdir"); ap.add_argument("name")
    ap.add_argument("--thr", type=float, default=0.12)
    ap.add_argument("--gap", type=int, default=12)
    ap.add_argument("--strip", type=int, default=10)
    ap.add_argument("--minlen", type=int, default=2, help="drop segments shorter than this many frames")
    ap.add_argument("--width", type=int, default=300)
    ap.add_argument("--roi", type=str, default=None)
    ap.add_argument("--note", type=str, default="")
    a = ap.parse_args()
    roi = tuple(int(v) for v in a.roi.split(",")) if a.roi else None

    w, h, afr, pts = probe(a.video)
    F = decode_small(a.video, w, h, roi)
    n = min(len(F), len(pts)); F = F[:n]; pts = pts[:n]
    t0 = pts[0]
    diff = np.zeros(n)
    diff[1:] = np.abs(F[1:] - F[:-1]).mean(axis=(1, 2))
    active = np.where(diff > a.thr)[0]
    segs = []
    for i in active:
        if segs and i - segs[-1][1] <= a.gap:
            segs[-1][1] = i
        else:
            segs.append([i, i])
    segs = [sg for sg in segs if sg[1] - sg[0] >= a.minlen]

    dts = np.diff(pts)
    result = {
        "video": a.video.split("/")[-1], "note": a.note,
        "size_px": [w, h], "roi": roi, "avg_frame_rate": afr, "frames": n,
        "frame_interval_ms": {"mean": round(float(dts.mean()) * 1000, 3), "min": round(float(dts.min()) * 1000, 3),
                              "max": round(float(dts.max()) * 1000, 3),
                              "dropped_est": int((dts > 1.5 / 60).sum())},
        "params": {"thr": a.thr, "gap": a.gap},
        "frame_times_ms": [round((p - t0) * 1000, 2) for p in pts],
        "segments": [],
    }
    strips = []
    for k, (s, e) in enumerate(segs):
        f0 = F[max(s - 1, 0)]; f1 = F[min(e + 1, n - 1)]
        d = (f1 - f0).ravel(); dd = float(d @ d) or 1.0
        lo, hi = max(s - 3, 0), min(e + 4, n)
        prog = [round(float((F[i] - f0).ravel() @ d / dd), 4) for i in range(lo, hi)]
        bbox = []
        for i in range(lo, hi):
            m = np.abs(F[i] - f1) > 8
            if m.any():
                ys, xs = np.where(m); bbox.append([int(xs.min()) * 4, int(ys.min()) * 4, int(xs.max()) * 4 + 4, int(ys.max()) * 4 + 4])
            else:
                bbox.append(None)
        pk = max(prog)
        start = pts[s] - t0; settle = pts[e] - t0
        # time to reach 90% / 100% (first crossing) of the projected progress
        def cross(th):
            for j, p in enumerate(prog):
                if p >= th: return round((pts[lo + j] - pts[s]) * 1000, 1)
            return None
        seg = {
            "index": k, "first_frame": int(s), "last_frame": int(e),
            "start_ms": round(start * 1000, 1), "settle_ms": round(settle * 1000, 1),
            "duration_ms": round((settle - start) * 1000, 1),
            "t50_ms": cross(0.5), "t90_ms": cross(0.9), "t100_ms": cross(1.0),
            "overshoot": round(pk - 1, 4) if pk > 1.01 else 0.0,
            "peak_progress_ms": round((pts[lo + int(np.argmax(prog))] - pts[s]) * 1000, 1),
            "progress": {"from_frame": lo, "values": prog},
            "frame_diff": [round(float(x), 3) for x in diff[lo:hi]],
            "changed_bbox_px": bbox,
        }
        result["segments"].append(seg)
        idxs = sorted(set(int(round(v)) for v in np.linspace(max(s - 1, 0), min(e + 1, n - 1), a.strip)))
        imgs = grab(a.video, idxs, a.width)
        strips.append((k, idxs, imgs, s))

    json.dump(result, open(f"{a.outdir}/{a.name}.json", "w"), indent=1, default=lambda o: o.item() if hasattr(o, "item") else str(o))

    if strips:
        try:
            font = ImageFont.truetype("/System/Library/Fonts/SFNSMono.ttf", 14)
        except Exception:
            font = ImageFont.load_default()
        cw = a.width; ch = max(im.height for _, _, ims, _ in strips for im in ims)
        cols = max(len(ims) for _, _, ims, _ in strips)
        sheet = Image.new("RGB", (cols * (cw + 4) + 4, len(strips) * (ch + 26) + 4), (255, 255, 255))
        dr = ImageDraw.Draw(sheet)
        for r, (k, idxs, imgs, s) in enumerate(strips):
            for c, (i, im) in enumerate(zip(idxs, imgs)):
                x = 4 + c * (cw + 4); y = 4 + r * (ch + 26)
                sheet.paste(im, (x, y + 22))
                dr.text((x, y + 3), f"seg{k} f{i} {round((pts[i]-pts[s])*1000):+d}ms", fill=(0, 0, 0), font=font)
        sheet.save(f"{a.outdir}/{a.name}.jpg", quality=86, optimize=True)

    for s in result["segments"]:
        print(a.name, "seg", s["index"], "start", s["start_ms"], "dur", s["duration_ms"], "t90", s["t90_ms"], "overshoot", s["overshoot"])
    print("frames", n, "interval", result["frame_interval_ms"])


if __name__ == "__main__":
    main()
