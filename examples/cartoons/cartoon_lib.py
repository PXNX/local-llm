"""Shared drawing kit for the funny cartoons.

A cartoon module is a plain py file next to this one:

    TITLE = "The Robot Barista"
    SCENES = [(10.0, scene_one), (10.0, scene_two), ...]   # seconds, draw fn

    def scene_one(p, t, dur):
        p.bg("#9ad0f5")
        ...

Every draw fn gets a Pen `p` (all coordinates in 1280x720 space), the local time `t`
(0..dur) and the scene length. `main()` renders the frames with Pillow and encodes
them with ffmpeg, adding a music bed.

Run a cartoon with:  python cartoon_lib.py cartoon_01.py
"""

from __future__ import annotations

import math
import os
import shutil
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw, ImageFont

OUT_W = int(os.environ.get("CARTOON_W", "1920"))
OUT_H = int(os.environ.get("CARTOON_H", "1080"))
# The logical canvas: landscape by default, portrait for vertical shorts.
W, H = (720, 1280) if OUT_H > OUT_W else (1280, 720)
FPS = int(os.environ.get("CARTOON_FPS", "30"))
SECONDS = 60.0
SS = 2  # supersampling factor on top of the output scale
SCALE = OUT_W / W  # logical -> output pixels
K = SS * SCALE  # logical -> drawn pixels
FONT_BOLD = "C:/Windows/Fonts/comicbd.ttf"
FONT_PLAIN = "C:/Windows/Fonts/comic.ttf"
MUSIC = "C:/dev/local-llm/examples/sources/music.wav"  # the repo's example media folder

_fonts: dict[tuple[str, int], ImageFont.FreeTypeFont] = {}


def font(size: int, bold: bool = True) -> ImageFont.FreeTypeFont:
    key = ("b" if bold else "p", max(6, int(size)))
    if key not in _fonts:
        _fonts[key] = ImageFont.truetype(FONT_BOLD if bold else FONT_PLAIN, max(6, int(size)))
    return _fonts[key]


# ---------------------------------------------------------------- maths helpers
def clamp01(t: float) -> float:
    return max(0.0, min(1.0, t))


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def ease(t: float) -> float:
    """Smooth in-and-out on 0..1."""
    t = clamp01(t)
    return t * t * (3 - 2 * t)


def ease_out(t: float) -> float:
    t = clamp01(t)
    return 1 - (1 - t) ** 3


def pop(t: float, k: float = 2.2) -> float:
    """Overshooting 0 -> 1 pop, for entrances."""
    t = clamp01(t)
    return 1 - math.exp(-k * t) * math.cos(6.0 * t)


def hop(t: float, h: float = 18.0, speed: float = 2.0) -> float:
    """A bouncing offset in pixels."""
    return -abs(math.sin(t * speed * math.pi)) * h


def wobble(t: float, amount: float = 1.0, speed: float = 1.0) -> float:
    return math.sin(t * speed * 2.4) * amount


def mix(c1: str, c2: str, t: float) -> tuple[int, int, int]:
    """Blend two #rrggbb colours."""
    t = clamp01(t)
    a = tuple(int(c1[i : i + 2], 16) for i in (1, 3, 5))
    b = tuple(int(c2[i : i + 2], 16) for i in (1, 3, 5))
    return tuple(int(x + (y - x) * t) for x, y in zip(a, b))


# ---------------------------------------------------------------- the pen
class Pen:
    """Draws in 1280x720 coordinates onto a supersampled image."""

    def __init__(self, draw: ImageDraw.ImageDraw):
        self.d = draw
        self.k = K

    # -- geometry
    def rect(self, box, fill=None, outline=None, width=3, radius=0):
        x0, y0, x1, y1 = [v * self.k for v in box]
        if radius:
            self.d.rounded_rectangle([x0, y0, x1, y1], radius=radius * self.k, fill=fill, outline=outline, width=int(width * self.k))
        else:
            self.d.rectangle([x0, y0, x1, y1], fill=fill, outline=outline, width=int(width * self.k))

    def ellipse(self, box, fill=None, outline=None, width=3):
        self.d.ellipse([v * self.k for v in box], fill=fill, outline=outline, width=int(width * self.k))

    def circle(self, cx, cy, r, fill=None, outline=None, width=3):
        self.ellipse((cx - r, cy - r, cx + r, cy + r), fill=fill, outline=outline, width=width)

    def poly(self, pts, fill=None, outline=None, width=3):
        self.d.polygon([(x * self.k, y * self.k) for x, y in pts], fill=fill)
        if outline:
            self.d.line([(x * self.k, y * self.k) for x, y in pts] + [(pts[0][0] * self.k, pts[0][1] * self.k)], fill=outline, width=int(width * self.k), joint="curve")

    def line(self, pts, fill="black", width=4):
        self.d.line([(x * self.k, y * self.k) for x, y in pts], fill=fill, width=int(width * self.k), joint="curve")

    def arc(self, box, start, end, fill="black", width=4):
        self.d.arc([v * self.k for v in box], start, end, fill=fill, width=int(width * self.k))

    # -- background and text
    def bg(self, color):
        self.d.rectangle([0, 0, W * self.k, H * self.k], fill=color)

    def text(self, xy, s, size=40, fill="black", anchor="mm", bold=True, stroke=0, stroke_fill="black"):
        x, y = xy
        self.d.text((x * self.k, y * self.k), s, font=font(size * self.k, bold), fill=fill, anchor=anchor, stroke_width=int(stroke * self.k), stroke_fill=stroke_fill)

    def text_w(self, s, size=40, bold=True) -> float:
        return self.d.textlength(s, font=font(size * self.k, bold)) / self.k


# ---------------------------------------------------------------- reusable props
def cloud(p: Pen, x, y, s=1.0, t=0.0, color="#ffffff"):
    drift = wobble(t, 6 * s, 0.3)
    for dx, dy, r in ((-34, 6, 26), (0, -8, 34), (36, 4, 24), (10, 12, 22)):
        p.circle(x + dx * s + drift, y + dy * s, r * s, fill=color)


def sun(p: Pen, x, y, r=46, t=0.0, color="#ffd93b"):
    for i in range(10):
        a = i / 10 * math.tau + t * 0.4
        p.line([(x + math.cos(a) * (r + 8), y + math.sin(a) * (r + 8)), (x + math.cos(a) * (r + 26), y + math.sin(a) * (r + 26))], fill=color, width=5)
    p.circle(x, y, r, fill=color, outline="#e0a800", width=3)


def sparkles(p: Pen, x, y, t, color="#fff27a", n=6, spread=60):
    for i in range(n):
        a = i / n * math.tau + t * 1.5
        r = spread * (0.6 + 0.4 * math.sin(t * 3 + i))
        px, py = x + math.cos(a) * r, y + math.sin(a) * r * 0.6
        k = 6 + 4 * math.sin(t * 6 + i * 2)
        p.line([(px - k, py), (px + k, py)], fill=color, width=3)
        p.line([(px, py - k), (px, py + k)], fill=color, width=3)


def bubble(p: Pen, text, cx, cy, size=32, fill="#ffffff", outline="#222222", tail=(0, 1), max_chars=24, alpha_color="#222"):
    """A speech bubble with a tail pointing down from (cx, cy)."""
    words = text.split()
    lines, line = [], ""
    for w in words:
        probe = (line + " " + w).strip()
        if len(probe) > max_chars and line:
            lines.append(line)
            line = w
        else:
            line = probe
    if line:
        lines.append(line)
    th = size * 1.3
    bw = max(p.text_w(l, size) for l in lines) + 46
    bh = th * len(lines) + 26
    x0, y0 = cx - bw / 2, cy - bh
    p.rect((x0, y0, x0 + bw, y0 + bh), fill=fill, outline=outline, width=3, radius=18)
    tx = cx + tail[0] * 20
    p.poly([(tx - 14, y0 + bh - 2), (tx + 14, y0 + bh - 2), (tx + tail[0] * 6, y0 + bh + 24 * tail[1])], fill=fill, outline=outline, width=3)
    for i, l in enumerate(lines):
        p.text((cx, y0 + 13 + th * (i + 0.5)), l, size=size, fill=alpha_color)


def caption(p: Pen, text, y=None, size=34, fill="#fffbe8", bg="#222222"):
    y = y if y is not None else H - 54
    w = p.text_w(text, size) + 56
    p.rect(((W - w) / 2, y - size * 0.8, (W + w) / 2, y + size * 0.8), fill=bg, radius=14)
    p.text((W / 2, y), text, size=size, fill=fill)


def burst(p: Pen, cx, cy, text, t=0.0, size=34, fill="#ffe14d", outline="#d63b1f"):
    """A starburst callout (POW! / OOPS!)."""
    pts = []
    n = 14
    for i in range(n * 2):
        a = i / (n * 2) * math.tau + t
        r = (96 if i % 2 == 0 else 68) * (1 + 0.03 * math.sin(t * 8 + i))
        pts.append((cx + math.cos(a) * r * 1.35, cy + math.sin(a) * r))
    p.poly(pts, fill=fill, outline=outline, width=4)
    p.text((cx, cy), text, size=size, fill="#7a1c0a")


# ---------------------------------------------------------------- the star
class Buddy:
    """A round cartoon character with eyes, a mouth and little feet."""

    def __init__(self, color="#ff8c2a", r=64, eyes=2, hat=None, blush="#ff5d73"):
        self.color, self.r, self.eyes, self.hat, self.blush = color, r, eyes, hat, blush

    def draw(self, p: Pen, x, y, t, mood="happy", squash=1.0, look=(0.0, 0.0), arm_up=0.0):
        r = self.r
        sy = squash
        sx = 1 / max(0.4, sy)
        # shadow
        p.ellipse((x - r * 0.9, y + r * 0.92 - 6, x + r * 0.9, y + r * 1.12), fill=(0, 0, 0, 40) if False else "#00000033")
        # feet
        for side in (-1, 1):
            fx = x + side * r * 0.45
            p.ellipse((fx - 22, y + r * 0.86, fx + 22, y + r * 0.86 + 28), fill=self.color, outline="#222", width=3)
        # arms
        for side in (-1, 1):
            up = arm_up if side == 1 else -arm_up * 0.4
            ax, ay = x + side * r * 1.32, y + r * 0.05 - up * 44
            p.line([(x + side * r * 0.72, y + r * 0.15), (ax, ay)], fill=self.color, width=16)
            p.circle(ax, ay, 11, fill=self.color, outline="#222", width=3)
        # body
        p.ellipse((x - r * sx, y - r * sy, x + r * sx, y + r * sy), fill=self.color, outline="#222", width=4)
        # face
        ex = r * 0.32
        ey = -r * 0.18
        blink = (math.sin(t * 2.1 + x * 0.01) > 0.965)
        for i in range(self.eyes):
            exi = x + (i - (self.eyes - 1) / 2) * ex * 2
            p.ellipse((exi - 17, y + ey - 20, exi + 17, y + ey + 20), fill="white", outline="#222", width=3)
            if blink:
                p.line([(exi - 14, y + ey), (exi + 14, y + ey)], fill="#222", width=4)
            else:
                px = exi + look[0] * 6
                py = y + ey + look[1] * 6
                p.circle(px, py, 8, fill="#1b1b1b")
        # blush
        for side in (-1, 1):
            p.ellipse((x + side * r * 0.62 - 11, y + ey + 24, x + side * r * 0.62 + 11, y + ey + 36), fill=self.blush)
        # mouth
        m = y + r * 0.28
        if mood == "happy":
            p.arc((x - 24, m - 18, x + 24, m + 18), 20, 160, fill="#222", width=5)
        elif mood == "sad":
            p.arc((x - 24, m, x + 24, m + 32), 200, 340, fill="#222", width=5)
        elif mood == "scream":
            p.ellipse((x - 16, m - 10, x + 16, m + 26), fill="#5d1a1a", outline="#222", width=3)
        elif mood == "o":
            p.circle(x, m + 4, 11, fill="#5d1a1a", outline="#222", width=3)
        elif mood == "smirk":
            p.arc((x - 20, m - 10, x + 26, m + 16), 330, 150, fill="#222", width=5)
        else:  # grin
            p.ellipse((x - 26, m - 8, x + 26, m + 22), fill="#5d1a1a", outline="#222", width=3)
            p.arc((x - 26, m - 8, x + 26, m + 12), 0, 180, fill="white", width=8)
        if self.hat == "party":
            p.poly([(x - 26, y - r * sy), (x + 26, y - r * sy), (x + 2, y - r * sy - 62)], fill="#e64980", outline="#222", width=3)
            p.circle(x + 2, y - r * sy - 66, 8, fill="#ffe14d", outline="#222", width=2)
        elif self.hat == "top":
            p.rect((x - 30, y - r * sy - 40, x + 30, y - r * sy), fill="#1b1b1b")
            p.rect((x - 46, y - r * sy - 8, x + 46, y - r * sy + 6), fill="#1b1b1b")


def ground(p: Pen, y, color="#7ecb5a", edge="#4f9e34"):
    p.rect((0, y, W, H), fill=color)
    p.line([(0, y), (W, y)], fill=edge, width=4)


def dust(p: Pen, x, y, t, color="#d9c4a0", n=5):
    for i in range(n):
        a = t * 3 + i * 1.7
        r = 18 + (t * 60 + i * 13) % 40
        px, py = x + math.cos(a) * r, y - abs(math.sin(a)) * 18
        p.circle(px, py, 6 + (i % 3) * 2, fill=color)


def confetti(p: Pen, t, n=40, seed=7):
    import random

    rnd = random.Random(seed)
    colors = ["#ff595e", "#ffca3a", "#8ac926", "#1982c4", "#6a4c93"]
    for i in range(n):
        x = (rnd.random() * W + t * (40 + rnd.random() * 90)) % (W + 40) - 20
        y = (rnd.random() * H + t * (120 + rnd.random() * 160)) % (H + 40) - 20
        s = 6 + rnd.random() * 8
        c = colors[i % len(colors)]
        if i % 3 == 0:
            p.circle(x, y, s / 2, fill=c)
        else:
            p.rect((x, y, x + s, y + s * 0.6), fill=c)


# ---------------------------------------------------------------- rendering
def _encode(frames_dir: str, out: str, music: str | None):
    ff = shutil.which("ffmpeg") or "ffmpeg"
    args = [ff, "-hide_banner", "-loglevel", "error", "-y", "-framerate", str(FPS), "-i", os.path.join(frames_dir, "f_%05d.png")]
    if music:
        args += ["-stream_loop", "-1", "-i", music]
    args += ["-c:v", "libx264", "-preset", "medium", "-crf", "16", "-pix_fmt", "yuv420p"]
    if music:
        args += ["-shortest", "-c:a", "aac", "-b:a", "160k", "-af", "volume=0.10,afade=t=in:d=1.5,afade=t=out:st=57:d=3"]
    args += [out]
    subprocess.run(args, check=True)


def render(cartoon, out: str | None = None, music: str | None = MUSIC, fps: int = FPS):
    """Renders a cartoon module to an mp4 next to its script (or at `out`)."""
    scenes = cartoon.SCENES
    total = sum(d for d, _ in scenes)
    assert abs(total - SECONDS) < 0.01, f"{cartoon.TITLE}: scenes add up to {total}s, not {SECONDS}s"
    n = int(total * fps)
    out = out or os.path.join(os.path.dirname(os.path.abspath(cartoon.__file__)), os.path.basename(cartoon.__file__).replace(".py", ".mp4"))
    frames = tempfile.mkdtemp(prefix="cartoon-frames-")
    try:
        for i in range(n):
            t = i / fps
            img = Image.new("RGB", (int(W * K), int(H * K)), "#ffffff")
            p = Pen(ImageDraw.Draw(img))
            acc = 0.0
            for dur, fn in scenes:
                if t < acc + dur or (dur, fn) is scenes[-1]:
                    try:
                        import acting
                        acting.set_scene_start(acc)
                    except Exception:
                        pass
                    fn(p, t - acc, dur)
                    break
                acc += dur
            img = img.resize((OUT_W, OUT_H), Image.LANCZOS)
            img.save(os.path.join(frames, f"f_{i:05d}.png"))
            if i % 150 == 0:
                print(f"[{cartoon.TITLE}] frame {i}/{n}", flush=True)
        _encode(frames, out, music if music and os.path.isfile(music) else None)
    finally:
        shutil.rmtree(frames, ignore_errors=True)
    print(f"[{cartoon.TITLE}] wrote {out}", flush=True)
    return out


def main():
    path = sys.argv[1]
    import importlib.util

    spec = importlib.util.spec_from_file_location(os.path.basename(path).replace(".py", ""), path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    music = None if "--no-music" in sys.argv else MUSIC
    render(mod, music=music)


if __name__ == "__main__":
    main()
