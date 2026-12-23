"""Renders sample frames of the freeonis kit for a visual check."""

import os
import sys

os.environ.setdefault("CARTOON_W", "1080")
os.environ.setdefault("CARTOON_H", "1920")

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from PIL import Image, ImageDraw

import cartoon_lib as cl
from cartoon_lib import H, W, Pen
from freeonis_lib import (BLUE, GREEN, ORANGE, PINK, PURPLE, RED, YELLOW, Humanoid, card, face,
                          impact_text, lower_third, sky_bg, speed_lines, studio_bg, sweat, wall_bg)

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "_check")
os.makedirs(OUT, exist_ok=True)


def frame(fn, name):
    img = Image.new("RGB", (int(W * cl.K), int(H * cl.K)), "#ffffff")
    p = Pen(ImageDraw.Draw(img))
    fn(p)
    img = img.resize((cl.OUT_W, cl.OUT_H), Image.LANCZOS)
    img.save(os.path.join(OUT, name))
    print("wrote", name)


mila = Humanoid(shirt=PURPLE, hair="#3d2b1f", hair_style="long", r=44)
fridge_guy = Humanoid(shirt=RED, hair="#111111", hair_style="spiky", r=44)


def sheet(p):
    wall_bg(p, poster=YELLOW)
    moods = ["idle", "happy", "angry", "shock", "sad", "smug", "deadpan", "panic"]
    for i, m in enumerate(moods):
        x = 130 + (i % 4) * 220
        y = 420 + (i // 4) * 560
        face(p, x, y, 62, 1.0, mood=m, talk=0.7 if i % 3 == 0 else 0.0, look=(0.4, 0))
    mila.draw(p, 200, H - 80, 1.2, mood="happy", talk=0.8, arm_r=0.7)
    fridge_guy.draw(p, 540, H - 80, 2.0, mood="angry", arm_l=0.4, arm_r=-0.2)


def scene(p):
    wall_bg(p)
    speed_lines(p, 340, 260, t=1.0, color="#ffffff", n=20, r_in=180)
    mila.draw(p, 260, H * 0.82, 2.0, mood="shock", talk=0.9, arm_r=1.0)
    fridge_guy.draw(p, 520, H * 0.82, 2.4, mood="smug", arm_l=0.6)
    sweat(p, 320, 210, 1.0)
    impact_text(p, "WHAT?!", W * 0.5, H * 0.3, 1.2)
    lower_third(p, "MILA", "CAKE ENTHUSIAST", t=1.0)


def card_test(p):
    card(p, "THE SMART FRIDGE", "a freeonis-style short", t=1.4)


frame(sheet, "sheet.png")
frame(scene, "scene.png")
frame(card_test, "card.png")
