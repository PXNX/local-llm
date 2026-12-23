"""Renders stills of chosen moments from a cartoon for a quick visual check."""

import importlib.util
import os
import sys

os.environ.setdefault("CARTOON_W", "540")
os.environ.setdefault("CARTOON_H", "960")

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from PIL import Image, ImageDraw

import cartoon_lib as cl
from cartoon_lib import Pen

path = sys.argv[1]
moments = [float(x) for x in sys.argv[2].split(",")]

spec = importlib.util.spec_from_file_location(os.path.basename(path).replace(".py", ""), path)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

out = os.path.join(HERE, "_check")
os.makedirs(out, exist_ok=True)
scenes = mod.SCENES
for m in moments:
    img = Image.new("RGB", (int(cl.W * cl.K), int(cl.H * cl.K)), "#ffffff")
    p = Pen(ImageDraw.Draw(img))
    acc = 0.0
    for dur, fn in scenes:
        if m < acc + dur or (dur, fn) is scenes[-1]:
            try:
                import acting
                acting.set_scene_start(acc)
            except Exception:
                pass
            fn(p, m - acc, dur)
            break
        acc += dur
    img = img.resize((cl.OUT_W, cl.OUT_H), Image.LANCZOS)
    name = f"{os.path.basename(path)[:-3]}_t{m:05.1f}.png"
    img.save(os.path.join(out, name))
    print("wrote", name)
