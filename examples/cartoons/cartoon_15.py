"""Cartoon 15 - The Last Slice: the office fridge's final pizza negotiates.

Landscape short: flat 2D, thick outlines, expressive faces, conversational
dialogue with emotion tags on every line, horizontal 1920x1080.

The acting follows the spoken audio: `python cartoon_audio.py cartoon_15.py
--prepare` speaks the lines first, then the render lip-syncs and switches
expressions per line (see acting.py).
"""

import math

from acting import Acting
from cartoon_lib import H, W, clamp01, ease, pop
from freeonis_lib import (
    BLUE, CREAM, GREEN, INK, ORANGE, PINK, PURPLE, RED, SKY, YELLOW,
    Humanoid, card, face, impact_text, lower_third, poses, shock_marks, speed_lines,
    subtitle, sweat, wall_bg,
)

TITLE = "The Last Slice"

INTERN = Humanoid(shirt=BLUE, hair="#241a12", hair_style="spiky", pants="#333", r=50)
BOSS = Humanoid(shirt=GREEN, hair="#1b1b1b", hair_style="bun", pants="#2f3b52", r=58, glasses=True)
COWORKER = Humanoid(skin="#c98f6b", shirt=PINK, hair="#5b3a29", hair_style="pigtails", pants="#444", r=46, hat="beanie")
JANITOR = Humanoid(skin="#e8b98a", shirt=ORANGE, hair="#c9c9c9", hair_style="bald", pants="#333", r=52, beard=True)

INTERN_V = "kokoro:am_puck"
SLICE_V = "supertonic:M3"

ACT = Acting(__file__)

FLOOR = H * 0.82
INTERN_X = W * 0.64
SLICE_X = W * 0.32
SLICE_Y = H * 0.52


# ---------------------------------------------------------------- props
def kitchen(p, t=0.0, tone="#fdf1dc"):
    p.bg(tone)
    p.rect((0, FLOOR, W, H), fill="#d9b98c")
    p.line([(0, FLOOR), (W, FLOOR)], fill=INK, width=4)
    # counter
    p.rect((0, H * 0.66, W * 0.5, FLOOR), fill="#c98f5a", outline=INK, width=5)
    p.line([(0, H * 0.70), (W * 0.5, H * 0.70)], fill=INK, width=3)
    # fridge with a slightly open door
    p.rect((W * 0.78, H * 0.30, W * 0.98, FLOOR), fill="#e8eef2", outline=INK, width=5, radius=14)
    p.line([(W * 0.79, H * 0.52), (W * 0.97, H * 0.52)], fill=INK, width=4)
    p.rect((W * 0.86, H * 0.42, W * 0.875, H * 0.48), fill="#9aa5b1", outline=INK, width=3, radius=3)
    # a lonely poster
    p.rect((W * 0.58, H * 0.12, W * 0.70, H * 0.32), fill="#ffffff", outline=INK, width=4)
    p.text((W * 0.64, H * 0.20), "PIZZA", size=34, fill=RED)
    p.text((W * 0.64, H * 0.26), "FRIDAY", size=24, fill=INK)


def slice_prop(p, x, y, t, mood="happy", talk=0.0, look=(0.0, 0.0), r=78, sync=False):
    """A pizza slice with a face - crust at the bottom, tip up."""
    wob = math.sin(t * 5) * 3
    p.poly(
        [(x - r, y + r * 0.55 + wob), (x, y - r + wob * 0.5), (x + r, y + r * 0.55 + wob)],
        fill="#ffc04d", outline=INK, width=5,
    )
    p.ellipse((x - r * 1.02, y + r * 0.18 + wob, x + r * 1.02, y + r * 0.92 + wob), fill="#e8a13c", outline=INK, width=4)
    for cx, cy, rr in ((-0.38, 0.0, 0.14), (0.34, 0.12, 0.12), (0.02, -0.42, 0.11)):
        p.circle(x + cx * r, y + cy * r + wob, rr * r, fill=RED, outline=INK, width=3)
    face(p, x, y + wob, r * 0.5, t, mood=mood, talk=talk, look=look, sync=sync)


def box(p, x, y, lift=0.0, t=0.0):
    """A pizza box, lid tilted open by `lift` (0..1)."""
    w, h = 210, 64
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#f2e6d0", outline=INK, width=5, radius=6)
    lid = h * (0.35 + 0.8 * lift)
    p.poly(
        [(x - w / 2, y - h), (x + w / 2, y - h), (x + w / 2 - 16, y - h - lid), (x - w / 2 - 16, y - h - lid)],
        fill="#e8d9bf", outline=INK, width=5,
    )
    p.text((x, y - h / 2), "PIZZA", size=26, fill=RED)


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "THE LAST SLICE", "one slice. one chance.", t, bg=ORANGE, fg=INK, accent=RED)


def s1(p, t, dur):
    kitchen(p)
    k = ease(t / 1.0)
    INTERN.draw(p, INTERN_X + 90 * (1 - k), FLOOR, t, **ACT.face(t, INTERN_V), arm_r=0.6, walk=1.0 - k)
    box(p, SLICE_X, SLICE_Y + 130, lift=0.6, t=t)
    slice_prop(p, SLICE_X, SLICE_Y, t, **ACT.face(t, SLICE_V))
    subtitle(p, "Oh! One slice left. Mine.", t, 1.0, 4.0)
    subtitle(p, "Excuse me? I'm not food.", t, 4.4, 7.6)


def s2(p, t, dur):
    kitchen(p)
    JANITOR.draw(p, W * 0.92, FLOOR, t, mood="deadpan", look=(-0.6, 0))
    p.line([(W * 0.92 + 30, FLOOR - 90), (W * 0.92 + 90, FLOOR + 40)], fill="#9a6b3f", width=6)
    p.ellipse((W * 0.92 + 60, FLOOR + 20, W * 0.92 + 130, FLOOR + 52), fill="#c9a26e", outline=INK, width=3)
    INTERN.draw(p, INTERN_X, FLOOR, t, **ACT.face(t, INTERN_V), look=(-0.5, 0),
                **poses(t, [(0.0, {"lean": 0.0}), (0.8, {"lean": -0.18}), (3.4, {"lean": -0.18}), (4.2, {"lean": 0.0})]))
    slice_prop(p, SLICE_X, SLICE_Y, t, **ACT.face(t, SLICE_V), look=(0.4, 0))
    shock_marks(p, INTERN_X, H * 0.35, t, r=120)
    subtitle(p, "The pizza... talks?", t, 0.8, 3.4)
    subtitle(p, "And it listens. Put me down.", t, 3.8, 6.8)


def s3(p, t, dur):
    kitchen(p, tone="#efe1f7")
    slice_prop(p, SLICE_X, SLICE_Y - 20, t, **ACT.face(t, SLICE_V), look=(-0.3, 0))
    INTERN.draw(p, INTERN_X, FLOOR, t, **ACT.face(t, INTERN_V), arm_r=0.9)
    lower_third(p, "THE SLICE", "LAST OF ITS KIND", t)
    subtitle(p, "Do you know who I am? I'm the last slice.", t, 0.8, 4.6, y=H - 210)
    subtitle(p, "...the last slice of a three-day-old pizza.", t, 4.9, 6.8, y=H - 210)


def s4(p, t, dur):
    kitchen(p, tone="#ffe3e3")
    speed_lines(p, SLICE_X, SLICE_Y, t, color="#ffffff", n=22, r_in=120)
    BOSS.draw(p, W * 0.9, FLOOR, t, mood="worried", look=(-0.5, 0))
    INTERN.draw(p, INTERN_X, FLOOR, t, **ACT.face(t, INTERN_V),
                **poses(t, [(0.0, {"arm_r": 0.2, "lean": 0.0}), (0.8, {"arm_r": 0.95, "lean": 0.14}), (3.9, {"arm_r": 0.95, "lean": 0.14}), (4.8, {"arm_r": 0.2, "lean": 0.0})]))
    slice_prop(p, SLICE_X, SLICE_Y, t, **ACT.face(t, SLICE_V))
    subtitle(p, "You've been in that fridge since Friday!", t, 0.8, 3.9)
    subtitle(p, "I've been aging. Like fine cheese.", t, 4.2, 6.8)


def s5(p, t, dur):
    kitchen(p, tone="#e3f0ff")
    INTERN.draw(p, INTERN_X, FLOOR, t, **ACT.face(t, INTERN_V), look=(-0.4, 0))
    slice_prop(p, SLICE_X, SLICE_Y, t, **ACT.face(t, SLICE_V))
    sweat(p, SLICE_X - 70, SLICE_Y - 60, t)
    subtitle(p, "Okay, okay. I'll be honest with you.", t, 0.8, 4.0)
    subtitle(p, "Please do.", t, 4.3, 5.3)
    subtitle(p, "I'm scared of the dishwasher.", t, 5.5, 6.9)


def s6(p, t, dur):
    kitchen(p, tone="#e8e8ee")
    INTERN.draw(p, INTERN_X, FLOOR, t, **ACT.face(t, INTERN_V), look=(-0.3, 0.2))
    slice_prop(p, SLICE_X, SLICE_Y, t, **ACT.face(t, SLICE_V), look=(0.4, 0.1))
    subtitle(p, "My cat ate my sandwich today.", t, 0.8, 3.5)
    subtitle(p, "Oh no... that's rough, buddy.", t, 3.8, 6.6)


def s7(p, t, dur):
    kitchen(p, tone="#dff2e4")
    INTERN.draw(p, INTERN_X, FLOOR, t, **ACT.face(t, INTERN_V), arm_r=0.5)
    slice_prop(p, SLICE_X, SLICE_Y, t, **ACT.face(t, SLICE_V))
    subtitle(p, "You know what? You're the only one who listens.", t, 0.8, 4.6)
    subtitle(p, "And I'm a great listener. I have no ears.", t, 4.9, 6.9)


def s8(p, t, dur):
    kitchen(p, tone="#fff4d6")
    BOSS.draw(p, W * 0.93, FLOOR, t, mood="happy", arm_r=0.4)
    COWORKER.draw(p, W * 0.07, FLOOR, t, mood="happy", arm_l=0.5)
    INTERN.draw(p, INTERN_X, FLOOR, t, **ACT.face(t, INTERN_V), arm_r=1.0)
    slice_prop(p, SLICE_X, SLICE_Y, t, **ACT.face(t, SLICE_V))
    subtitle(p, "Let's just order tacos.", t, 0.8, 3.0)
    subtitle(p, "Finally, a wise decision.", t, 3.2, 5.2)
    if t > 3.2:
        impact_text(p, "THE END", W / 2, H * 0.22, t - 3.2, color=YELLOW)


SCENES = [
    (4.0, s0), (8.0, s1), (7.0, s2), (7.0, s3), (7.0, s4),
    (7.0, s5), (7.0, s6), (7.0, s7), (6.0, s8),
]

# (seconds, kind) - one-shot effects on top of the score, matching what happens
# on screen. Kinds are listed in SFX_KINDS in cartoon_audio.py.
SFX = [
    (4.15, "footstep"), (4.45, "footstep"), (4.75, "footstep"), (5.05, "footstep"),
    (9.6, "pop"),          # the fridge door swings open
    (42.0, "whoosh"),      # the fridge slams shut
    (42.3, "thud"),        # DENIED! hits the screen
    (55.0, "ding"),        # THE END
]

INTERN_V = "kokoro:am_puck"
SLICE_V = "supertonic:M3"

# (seconds, line, voice[, speed][, emotion]) - global time = scene start + the
# subtitle window in that scene.
LINES = [
    (5.0, "Oh! One slice left. Mine.", INTERN_V, "happy"),
    (8.4, "Excuse me? I'm not food.", SLICE_V, "shock"),
    (12.8, "The pizza... talks?", INTERN_V, "shock"),
    (15.8, "And it listens. Put me down.", SLICE_V, "deadpan"),
    (19.8, "Do you know who I am? I'm the last slice.", SLICE_V, "smug"),
    (23.9, "...the last slice of a three-day-old pizza.", INTERN_V, "deadpan"),
    (26.8, "You've been in that fridge since Friday!", INTERN_V, "angry"),
    (30.2, "I've been aging. Like fine cheese.", SLICE_V, "smug"),
    (33.8, "Okay, okay. I'll be honest with you.", SLICE_V, "nervous"),
    (37.3, "Please do.", INTERN_V, "deadpan"),
    (38.5, "I'm scared of the dishwasher.", SLICE_V, "sad"),
    (40.8, "My cat ate my sandwich today.", INTERN_V, "sad"),
    (43.8, "Oh no... that's rough, buddy.", SLICE_V, "sad"),
    (47.8, "You know what? You're the only one who listens.", INTERN_V, "happy"),
    (51.9, "And I'm a great listener. I have no ears.", SLICE_V, "happy"),
    (54.8, "Let's just order tacos.", INTERN_V, "excited"),
    (57.2, "Finally, a wise decision.", SLICE_V, "smug"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
