"""Contact sheets for the cartoon series.

For every cartoon_*.mp4:
- _check/contact_<name>.png : a 3x3 grid of frames across the episode
- _check/overview.png      : one strip per cartoon (mid frame + label), all
                             cartoons stacked, for comparing the whole series
"""

import os
import subprocess
import tempfile

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
CHECK = os.path.join(HERE, "_check")
FONT = ImageFont.truetype("C:/Windows/Fonts/comicbd.ttf", 26)
FONT_S = ImageFont.truetype("C:/Windows/Fonts/comicbd.ttf", 20)


def duration(mp4):
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", mp4],
        capture_output=True, text=True, check=True,
    ).stdout.strip()
    return float(out)


def frame(mp4, t, w=300):
    fd, path = tempfile.mkstemp(suffix=".png")
    os.close(fd)
    subprocess.run(
        ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-ss", f"{t:.2f}", "-i", mp4,
         "-frames:v", "1", "-vf", f"scale={w}:-1", path],
        check=True,
    )
    img = Image.open(path).convert("RGB")
    img.load()
    os.unlink(path)
    return img


def contact(mp4, name):
    dur = duration(mp4)
    tiles = [frame(mp4, dur * (i + 0.5) / 9) for i in range(9)]
    tw, th = tiles[0].size
    pad, label = 6, 46
    img = Image.new("RGB", (tw * 3 + pad * 4, th * 3 + pad * 4 + label), "#14161c")
    d = ImageDraw.Draw(img)
    d.text((12, 10), name, font=FONT, fill="#f0f0f8")
    for i, tile in enumerate(tiles):
        x = pad + (i % 3) * (tw + pad)
        y = label + pad + (i // 3) * (th + pad)
        img.paste(tile, (x, y))
    out = os.path.join(CHECK, f"contact_{name}.png")
    img.save(out)
    return out


def main():
    os.makedirs(CHECK, exist_ok=True)
    mp4s = sorted(f for f in os.listdir(HERE) if f.startswith("cartoon_") and f.endswith(".mp4"))
    strips = []
    for m in mp4s:
        name = m[:-4]
        path = os.path.join(HERE, m)
        contact(path, name)
        mid = frame(path, duration(path) / 2, w=260)
        strips.append((name, mid))
    row_h = max(s.height for _, s in strips) + 18
    width = 260 + 24 + 420
    img = Image.new("RGB", (width, row_h * len(strips) + 10), "#14161c")
    d = ImageDraw.Draw(img)
    for i, (name, s) in enumerate(strips):
        y = 5 + i * row_h
        img.paste(s, (14, y))
        d.text((260 + 40, y + s.height / 2 - 12), name, font=FONT_S, fill="#f0f0f8")
    img.save(os.path.join(CHECK, "overview.png"))
    print("wrote overview +", len(strips), "contact sheets")


if __name__ == "__main__":
    main()
