"""Cartoon 20 - Moon Boots: an astronaut cat misses Earth pizza while a dog runs mission control.

Vertical short: flat 2D, thick outlines, expressive faces, conversational
dialogue with emotion tags on every line, logical 720x1280, rendered 1080x1920.

The acting follows the spoken audio: `python cartoon_audio.py cartoon_20.py
--prepare` speaks the lines first, then the render lip-syncs and switches
expressions per line (see acting.py).
"""

import math

from acting import Acting
from cartoon_lib import H, W, ease
from freeonis_lib import (
    BLUE, GREEN, INK, ORANGE, PINK, RED, SKY, YELLOW,
    Humanoid, card, face, impact_text, shock_marks, subtitle, sweat,
)

TITLE = "Moon Boots"

FUR = "#e8a33d"
CAT_S = Humanoid(skin=FUR, shirt="#e8eef2", hair="#d98b2b", hair_style="short", pants="#dfe5ea", r=46)
CAT_B = Humanoid(skin=FUR, shirt="#e8eef2", hair="#d98b2b", hair_style="short", pants="#dfe5ea", r=58)
DOG = Humanoid(skin="#c98f6a", shirt=GREEN, hair="#6b4b2f", hair_style="short", pants="#33415c", r=46)
TECH = Humanoid(skin="#8d5a3b", shirt=ORANGE, hair="#1b1b1b", hair_style="short", pants="#2f3b52",
                r=32, hat="cap", beard=True, glasses=True)

CAT_V = "kokoro:am_puck"
DOG_V = "sapi:Microsoft Zira Desktop"
SHIP_V = "supertonic:M3"

ACT = Acting(__file__)

FLOOR = 1060.0
CAT_X = W * 0.25
DOG_X = W * 0.64
TECH_X = W * 0.875


# ---------------------------------------------------------------- props
def stars(p, x0, y0, x1, y1, n=14, color="#ffffff"):
    for i in range(n):
        sx = x0 + ((i * 97 + 31) % max(1, int(x1 - x0)))
        sy = y0 + ((i * 53 + 17) % max(1, int(y1 - y0)))
        p.circle(sx, sy, 1.5 + (i % 3) * 1.3, fill=color)


def earth(p, x, y, r=50):
    p.circle(x, y, r, fill=BLUE, outline=INK, width=4)
    p.ellipse((x - r * 0.7, y - r * 0.6, x - r * 0.05, y + r * 0.1), fill=GREEN)
    p.ellipse((x - r * 0.1, y + r * 0.05, x + r * 0.55, y + r * 0.55), fill=GREEN)
    p.arc((x - r * 0.8, y - r * 0.8, x + r * 0.6, y + r * 0.4), 200, 300, fill="#ffffff", width=4)


def pizza_poster(p, x, y):
    p.rect((x, y, x + 96, y + 120), fill="#ffffff", outline=INK, width=4)
    p.poly([(x + 18, y + 24), (x + 78, y + 24), (x + 48, y + 100)], fill=YELLOW, outline=INK, width=3)
    p.circle(x + 46, y + 44, 6, fill=RED)
    p.circle(x + 38, y + 62, 5, fill=RED)
    p.circle(x + 54, y + 66, 5, fill=RED)
    p.text((x + 48, y + 110), "PIZZA", size=18, fill=INK)


def moon_side(p, t=0.0, wall="#23264d", poster=True):
    p.rect((0, 0, W / 2, H), fill=wall)
    p.rect((0, FLOOR, W / 2, H), fill="#9aa0b4")
    p.line([(0, FLOOR), (W / 2, FLOOR)], fill=INK, width=4)
    p.ellipse((20, FLOOR + 44, 150, FLOOR + 80), fill="#8a90a4", outline=INK, width=3)
    p.ellipse((120, FLOOR + 120, 250, FLOOR + 150), fill="#8a90a4", outline=INK, width=3)
    wx, wy, wr = W * 0.25, H * 0.235, 126
    p.circle(wx, wy, wr + 12, fill="#4a4f7a", outline=INK, width=6)
    p.circle(wx, wy, wr, fill="#0d1030", outline=INK, width=5)
    stars(p, wx - wr + 20, wy - wr + 20, wx + wr - 20, wy + wr - 20)
    earth(p, wx + 24, wy - 4, 50)
    if poster:
        pizza_poster(p, 30, 540)


def control_side(p, t=0.0, wall="#f4e3c3", floor="#d9b98c"):
    p.rect((W / 2, 0, W, H), fill=wall)
    p.rect((W / 2, FLOOR, W, H), fill=floor)
    p.line([(W / 2, FLOOR), (W, FLOOR)], fill=INK, width=4)
    p.line([(W / 2, 0), (W / 2, H)], fill=INK, width=5)
    # mission sign
    p.rect((W / 2 + 40, 86, W - 40, 158), fill=RED, outline=INK, width=4, radius=6)
    p.text((W * 0.75, 122), "MISSION CONTROL", size=22, fill="#ffffff")
    # big wall screen with an orbit
    p.rect((W / 2 + 34, 200, W - 34, 420), fill="#0f1a30", outline=INK, width=5, radius=10)
    p.arc((W / 2 + 60, 240, W - 60, 400), 200, 340, fill=SKY, width=4)
    p.circle(W / 2 + 78, 338, 15, fill=BLUE, outline=INK, width=2)
    p.circle(W - 88, 268, 9, fill="#cfd8dd", outline=INK, width=2)
    for i in range(3):
        p.line([(W / 2 + 50, 246 + i * 46), (W - 50, 246 + i * 46)], fill="#1d2b4a", width=2)
    # wall button panel with blinking lights
    p.rect((W / 2 + 26, 470, W / 2 + 146, 610), fill="#cfd8dd", outline=INK, width=4, radius=8)
    for i in range(6):
        on = math.sin(t * 5 + i * 1.3) > 0
        p.circle(W / 2 + 50 + (i % 2) * 48, 496 + (i // 2) * 38, 7,
                 fill=(GREEN if on else "#5d7a5d") if i % 3 else (RED if on else "#7a5d5d"), outline=INK, width=2)


def split_set(p, t=0.0, moon="#23264d", ctrl="#f4e3c3", floor="#d9b98c", poster=True):
    moon_side(p, t, wall=moon, poster=poster)
    control_side(p, t, wall=ctrl, floor=floor)


def cat_astro(p, who, x, y, t, **kw):
    """The astronaut cat: a fur face, cat ears, whiskers and a bubble helmet."""
    who.draw(p, x, y, t, **kw)
    r = who.r
    hc = y - r * 5.6
    for side in (-1, 1):
        p.poly(
            [(x + side * r * 0.5, hc - r * 0.75), (x + side * r * 1.05, hc - r * 0.55), (x + side * r * 0.72, hc - r * 1.35)],
            fill=FUR, outline=INK, width=3,
        )
        p.poly(
            [(x + side * r * 0.64, hc - r * 0.82), (x + side * r * 0.92, hc - r * 0.7), (x + side * r * 0.74, hc - r * 1.14)],
            fill=PINK,
        )
        for dy in (-8, 0, 8):
            p.line(
                [(x + side * r * 0.55, hc + r * 0.34 + dy), (x + side * r * 1.22, hc + r * 0.28 + dy * 1.5)],
                fill=INK, width=2,
            )
    # suit chest panel
    p.rect((x - r * 0.55, y - r * 3.95, x + r * 0.55, y - r * 3.15), fill="#cfd8dd", outline=INK, width=3, radius=4)
    for i, c in enumerate((RED, YELLOW, GREEN)):
        p.circle(x + (i - 1) * r * 0.3, y - r * 3.55, r * 0.08, fill=c)
    # bubble helmet
    p.ellipse((x - r * 1.55, hc - r * 1.55, x + r * 1.55, hc + r * 1.55), fill=None, outline="#bfe3ff", width=7)
    p.ellipse((x - r * 1.62, hc - r * 1.62, x + r * 1.62, hc + r * 1.62), fill=None, outline=INK, width=2)
    p.arc((x - r * 1.3, hc - r * 1.3, x + r * 1.3, hc + r * 1.3), 205, 265, fill="#ffffff", width=4)


def dog_control(p, who, x, y, t, **kw):
    """The mission-control dog: floppy ears, a headset and a collar."""
    who.draw(p, x, y, t, **kw)
    r = who.r
    hc = y - r * 5.6
    for side in (-1, 1):
        p.ellipse(
            (x + side * r * 1.28 - r * 0.24, hc - r * 0.25, x + side * r * 1.28 + r * 0.24, hc + r * 0.5),
            fill=who.hair, outline=INK, width=3,
        )
    p.arc((x - r * 1.2, hc - r * 1.35, x + r * 1.2, hc + r * 0.45), 180, 360, fill=INK, width=5)
    for side in (-1, 1):
        p.circle(x + side * r * 1.05, hc - r * 0.2, r * 0.19, fill="#333333", outline=INK, width=3)
    p.line([(x + r * 1.05, hc - r * 0.05), (x + r * 0.55, hc + r * 0.6)], fill=INK, width=4)
    p.circle(x + r * 0.55, hc + r * 0.6, r * 0.08, fill="#333333")
    p.rect((x - r * 0.55, y - r * 4.1, x + r * 0.55, y - r * 3.86), fill=RED, outline=INK, width=3, radius=4)
    p.circle(x, y - r * 3.62, r * 0.14, fill=YELLOW, outline=INK, width=2)


def tech_control(p, who, x, y, t, mood="idle"):
    """The mission-control technician, holding a coffee mug."""
    who.draw(p, x, y, t, mood=mood, talk=0.0)
    r = who.r
    hx, hy = x + r * 1.7, y - r * 1.95
    p.rect((hx - r * 0.28, hy - r * 0.5, hx + r * 0.28, hy), fill="#ffffff", outline=INK, width=2, radius=3)
    p.arc((hx + r * 0.24, hy - r * 0.42, hx + r * 0.5, hy - r * 0.12), 270, 90, fill=INK, width=2)
    p.ellipse((hx - r * 0.22, hy - r * 0.56, hx + r * 0.22, hy - r * 0.44), fill="#6b3e1e")
    for i in range(2):
        yy = hy - r * 0.7 - (t * 24 + i * 12) % 22
        p.line([(hx - 5 + i * 10, yy), (hx - 1 + i * 10, yy - 10)], fill="#ffffff", width=2)


def ship_screen(p, x, y, t, r=38, mood="idle", talk=0.0, look=(0.0, 0.0), sync=False):
    """The ship computer on a wall monitor; `sync` is forwarded to face()."""
    p.rect((x - r * 1.6, y - r * 1.1, x + r * 1.6, y + r * 1.1), fill="#0f1a30", outline=INK, width=5, radius=10)
    for i in range(4):
        p.circle(x - r * 1.3 + i * r * 0.86, y - r * 0.92, 2.5, fill=SKY)
        p.circle(x - r * 1.3 + i * r * 0.86, y + r * 0.92, 2.5, fill=SKY)
    face(p, x, y, r * 0.85, t, mood=mood, talk=talk, look=look, sync=sync)


def pizza_cube(p, x, y, t, r=56):
    wob = math.sin(t * 4) * 2
    p.rect((x - r, y - r + wob, x + r, y + r + wob), fill="#f2c14e", outline=INK, width=5, radius=8)
    p.rect((x - r, y - r + wob, x + r, y - r * 0.55 + wob), fill="#e8a13c", outline=INK, width=4, radius=6)
    for cx, cy in ((-0.5, -0.4), (0.5, -0.35), (-0.45, 0.45), (0.45, 0.5)):
        p.circle(x + cx * r, y + cy * r + wob, r * 0.13, fill=RED, outline=INK, width=2)
    face(p, x, y + r * 0.05 + wob, r * 0.5, t, mood="deadpan")


def gift_box(p, x, y, t, open_=0.0, r=54):
    p.rect((x - r, y - r * 0.85, x + r, y), fill="#e8d9bf", outline=INK, width=5, radius=4)
    p.rect((x - r * 0.14, y - r * 0.85, x + r * 0.14, y), fill=RED)
    k = ease(open_)
    ly = y - r * 0.85 - 10 - k * r * 0.9
    p.poly(
        [(x - r - 6, ly + 14), (x + r + 6, ly + 14), (x + r - 2, ly - 14), (x - r + 2, ly - 14)],
        fill="#f2e6d0", outline=INK, width=4,
    )
    p.rect((x - r * 0.14, ly - 14, x + r * 0.14, ly + 14), fill=RED, outline=INK, width=2)
    if k > 0.25:
        p.text((x, ly - 44), "?", size=36, fill=YELLOW, stroke=4, stroke_fill=INK)


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "MOON BOOTS", "pizza on the moon.", t, bg="#2b2d42", fg=YELLOW, accent=ORANGE)


def s1(p, t, dur):
    split_set(p, t)
    cat_astro(p, CAT_S, CAT_X, FLOOR, t, **ACT.face(t, CAT_V))
    dog_control(p, DOG, DOG_X, FLOOR, t, **ACT.face(t, DOG_V))
    tech_control(p, TECH, TECH_X, FLOOR, t, mood=ACT.mood(t))
    subtitle(p, "Mission Control, do you read me?", t, 0.5, 2.3)
    subtitle(p, "It's Moon Boots.", t, 2.3, 3.5)
    subtitle(p, "Loud and clear, Mittens. What's wrong?", t, 3.7, 6.9)


def s2(p, t, dur):
    split_set(p, t, moon="#2a2d55")
    cat_astro(p, CAT_S, CAT_X, FLOOR, t, **ACT.face(t, CAT_V), look=(0.6, -0.3))
    dog_control(p, DOG, DOG_X, FLOOR, t, **ACT.face(t, DOG_V))
    tech_control(p, TECH, TECH_X, FLOOR, t, mood=ACT.mood(t))
    subtitle(p, "You're on the moon. There's no pizza up here,", t, 0.4, 2.6)
    subtitle(p, "and there never will be.", t, 2.6, 3.6)
    subtitle(p, "Then why does Earth look like a pepperoni?", t, 3.8, 6.4)


def s3(p, t, dur):
    split_set(p, t, moon="#22203f", ctrl="#efe1f7")
    cat_astro(p, CAT_S, CAT_X, FLOOR, t, **ACT.face(t, CAT_V), look=(0.0, -0.5))
    dog_control(p, DOG, DOG_X, FLOOR, t, **ACT.face(t, DOG_V), look=(-0.6, 0.0))
    tech_control(p, TECH, TECH_X, FLOOR, t, mood=ACT.mood(t))
    sweat(p, CAT_X - 74, 740, t)
    subtitle(p, "I can almost smell it. Garlic, cheese,", t, 0.4, 2.8)
    subtitle(p, "a little bit of burnt crust...", t, 2.8, 4.4)
    subtitle(p, "You're smelling your own helmet.", t, 5.0, 6.9)


def s4(p, t, dur):
    split_set(p, t, moon="#292b4a", ctrl="#e3f0ff")
    cat_astro(p, CAT_S, CAT_X, FLOOR, t, **ACT.face(t, CAT_V), look=(0.5, 0.0), arm_r=0.8)
    dog_control(p, DOG, DOG_X, FLOOR, t, **ACT.face(t, DOG_V), look=(-0.5, 0.0))
    tech_control(p, TECH, TECH_X, FLOOR, t, mood=ACT.mood(t))
    subtitle(p, "That explains the onions. Anyway -", t, 0.4, 2.4)
    subtitle(p, "can we order delivery? Just once?", t, 2.4, 4.2)
    subtitle(p, "Delivery to the moon takes three days.", t, 4.7, 6.9)


def s5(p, t, dur):
    split_set(p, t, ctrl="#fff4d6")
    cat_astro(p, CAT_S, CAT_X, FLOOR, t, **ACT.face(t, CAT_V), look=(0.0, 0.6))
    dog_control(p, DOG, DOG_X, FLOOR, t, **ACT.face(t, DOG_V))
    tech_control(p, TECH, TECH_X, FLOOR, t, mood=ACT.mood(t))
    gift_box(p, CAT_X, FLOOR, t, open_=(t - 3.8) / 0.6, r=54)
    subtitle(p, "I'll wait.", t, 0.4, 1.4)
    subtitle(p, "Don't wait. We packed something for you.", t, 1.6, 3.8)
    subtitle(p, "Is it round? Is it warm?", t, 4.3, 6.8)


def s6(p, t, dur):
    p.bg("#2a2d55")
    p.rect((0, FLOOR, W, H), fill="#9aa0b4")
    p.line([(0, FLOOR), (W, FLOOR)], fill=INK, width=4)
    wx, wy, wr = W * 0.24, H * 0.2, 150
    p.circle(wx, wy, wr + 12, fill="#4a4f7a", outline=INK, width=6)
    p.circle(wx, wy, wr, fill="#0d1030", outline=INK, width=5)
    stars(p, wx - wr + 24, wy - wr + 24, wx + wr - 24, wy + wr - 24, n=18)
    earth(p, wx + 30, wy - 6, 60)
    pizza_poster(p, W - 130, 500)
    ship_screen(p, 520, 330, t, r=52, **ACT.face(t, SHIP_V))
    cat_astro(p, CAT_B, 240, FLOOR, t, **ACT.face(t, CAT_V), arm_r=1.0, look=(0.4, 0.2))
    pizza_cube(p, 390, 880, t)
    subtitle(p, "Oh! It's a pizza! It's actually a pizza!", t, 0.4, 2.5)
    subtitle(p, "Hydration complete.", t, 3.3, 4.0)
    subtitle(p, "It's a freeze-dried pizza cube.", t, 4.4, 6.2)


def s7(p, t, dur):
    split_set(p, t, ctrl="#dff2e4")
    cat_astro(p, CAT_S, CAT_X, FLOOR, t, **ACT.face(t, CAT_V), look=(0.3, 0.4))
    dog_control(p, DOG, DOG_X, FLOOR, t, **ACT.face(t, DOG_V), look=(-0.5, 0.2))
    tech_control(p, TECH, TECH_X, FLOOR, t, mood=ACT.mood(t))
    pizza_cube(p, CAT_X + 92, FLOOR - 26, t, r=30)
    subtitle(p, "It's crunchy. And dusty. And somehow cold.", t, 0.4, 3.6)
    subtitle(p, "How does it taste?", t, 4.2, 4.9)
    subtitle(p, "Like Earth. If Earth were a cracker.", t, 5.3, 7.0)


def s8(p, t, dur):
    split_set(p, t, moon="#2d2450", ctrl="#ffe3e3")
    cat_astro(p, CAT_S, CAT_X, FLOOR, t, **ACT.face(t, CAT_V), look=(0.6, -0.1), arm_r=0.7)
    dog_control(p, DOG, DOG_X, FLOOR, t, **ACT.face(t, DOG_V), look=(-0.4, 0.0))
    tech_control(p, TECH, TECH_X, FLOOR, t, mood=ACT.mood(t))
    if 3.2 < t < 4.4:
        shock_marks(p, CAT_X, 780, t, r=110)
    impact_text(p, "THE END", W / 2, H * 0.18, t - 6.4, color=YELLOW)
    subtitle(p, "Okay, okay. I ordered real pizza for you too.", t, 0.6, 2.7)
    subtitle(p, "To the moon?!", t, 3.2, 3.8)
    subtitle(p, "No, to mission control. It's delicious.", t, 4.1, 6.9)
    subtitle(p, "You monster.", t, 7.2, 8.0)


SCENES = [
    (3.0, s0),   # 0.0
    (7.0, s1),   # 3.0
    (7.0, s2),   # 10.0
    (7.0, s3),   # 17.0
    (7.0, s4),   # 24.0
    (7.0, s5),   # 31.0
    (7.0, s6),   # 38.0
    (7.0, s7),   # 45.0
    (8.0, s8),   # 52.0
]

# (seconds, kind) - one-shot effects on top of the score, matching what happens
# on screen. Kinds are listed in SFX_KINDS in cartoon_audio.py.
SFX = [
    (34.9, "pop"),       # the gift box lid pops open
    (41.3, "powerup"),   # the ship hydrates the pizza cube
    (58.5, "ding"),      # THE END lands
]

# (seconds, line, voice[, speed][, emotion]) - global time = scene start + the
# subtitle window in that scene.
LINES = [
    (3.5, "Mission Control, do you read me?", CAT_V, "curious"),
    (5.3, "It's Moon Boots.", CAT_V, "sad"),
    (6.7, "Loud and clear, Mittens. What's wrong?", DOG_V, 1.18, "happy"),
    (10.4, "You're on the moon. There's no pizza up here, and there never will be.", DOG_V, 1.18, "deadpan"),
    (13.8, "Then why does Earth look exactly like a pepperoni from here?", CAT_V, "curious"),
    (17.4, "I can almost smell it. Garlic, cheese, a little bit of burnt crust...", CAT_V, "sad"),
    (22.0, "You're smelling your own helmet.", DOG_V, 1.18, "smug"),
    (24.4, "That explains the onions. Anyway, can we order delivery? Just once?", CAT_V, "deadpan"),
    (28.7, "Delivery to the moon takes three days.", DOG_V, 1.18, "deadpan"),
    (31.4, "I'll wait.", CAT_V, "nervous"),
    (32.6, "Don't wait. We packed something for you.", DOG_V, 1.18, "happy"),
    (35.3, "Is it round? Is it warm?", CAT_V, "excited"),
    (38.4, "Oh! It's a pizza! It's actually a pizza!", CAT_V, "excited"),
    (41.3, "Hydration complete.", SHIP_V, "deadpan"),
    (42.4, "It's a freeze-dried pizza cube.", CAT_V, "deadpan"),
    (45.4, "It's crunchy. And dusty. And somehow cold.", CAT_V, "sad"),
    (49.2, "How does it taste?", DOG_V, 1.18, "curious"),
    (50.3, "Like Earth. If Earth were a cracker.", CAT_V, "deadpan"),
    (52.6, "Okay, okay. I ordered real pizza for you too.", DOG_V, 1.18, "happy"),
    (55.2, "To the moon?!", CAT_V, "shock"),
    (56.1, "No, to mission control. It's delicious.", DOG_V, 1.3, "smug"),
    (59.2, "You monster.", CAT_V, 1.2, "angry"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
