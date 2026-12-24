"""Cartoon 18 - Plant Parent Panic: a fern begs its owner to stop overwatering.

Vertical short: flat 2D, thick outlines, expressive faces, conversational
dialogue with emotion tags on every line, 720x1280 logical (1080x1920 out).

The acting follows the spoken audio: `python cartoon_audio.py cartoon_18.py
--prepare` speaks the lines first, then the render lip-syncs and switches
expressions per line (see acting.py).
"""

import math

from acting import Acting
from cartoon_lib import H, W, clamp01, ease, mix, pop, wobble
from freeonis_lib import (
    BLUE, GREEN, INK, ORANGE, PINK, PURPLE, RED, SKY, YELLOW,
    Humanoid, card, face, impact_text, lower_third, shock_marks, speed_lines,
    subtitle, sweat, wall_bg,
)

TITLE = "Plant Parent Panic"

SAM = Humanoid(skin="#8d5524", shirt=ORANGE, hair="#1b1b1b", hair_style="curly", pants="#2f3b52", glasses=True, r=58)
NINA = Humanoid(skin="#f2c9a0", shirt=PINK, hair="#e0a800", hair_style="pigtails", pants="#33415c", r=52, hat="beanie")

SAM_V = "kokoro:am_puck"
FERN_V = "supertonic:F2"
SPIKE_V = "sapi:Microsoft Zira Desktop"

ACT = Acting(__file__)

FLOOR = H * 0.82
FEET = H * 0.86
FERN_X = W * 0.38
SAM_X = W * 0.72
SPIKE_X = W * 0.18
NINA_X = W * 0.90


# ---------------------------------------------------------------- props
def living_room(p, t=0.0, tone="#fdf1dc"):
    wall_bg(p, t, color=tone, floor="#d9b98c", poster=None)
    # a sunny window
    p.rect((W * 0.08, H * 0.10, W * 0.54, H * 0.33), fill=SKY, outline=INK, width=6, radius=10)
    p.circle(W * 0.46, H * 0.145, 36, fill=YELLOW, outline=INK, width=4)
    p.line([(W * 0.31, H * 0.10), (W * 0.31, H * 0.33)], fill=INK, width=5)
    p.line([(W * 0.08, H * 0.235), (W * 0.54, H * 0.235)], fill=INK, width=5)
    # shelf with a tiny plant
    p.rect((W * 0.60, H * 0.36, W * 0.94, H * 0.375), fill="#a9714b", outline=INK, width=4)
    p.rect((W * 0.66, H * 0.325, W * 0.72, H * 0.36), fill=ORANGE, outline=INK, width=3, radius=4)
    p.circle(W * 0.69, H * 0.305, 16, fill=GREEN, outline=INK, width=3)


def frond(p, x, y, angle, length, droop=0.0, color=GREEN):
    """One curved fern frond: a stem with leaflets on both sides."""
    pts = []
    for i in range(10):
        k = i / 9
        px = x + math.sin(angle) * length * k * (1.0 - 0.18 * droop * k)
        py = y - math.cos(angle) * length * k + droop * length * 0.35 * k * k
        pts.append((px, py))
    p.line(pts, fill=color, width=9)
    for i in range(1, 9):
        k = i / 9
        px = x + math.sin(angle) * length * k * (1.0 - 0.18 * droop * k)
        py = y - math.cos(angle) * length * k + droop * length * 0.35 * k * k
        leaf = max(7.0, length * 0.13 * (1.0 - 0.55 * k))
        for side in (-1, 1):
            lx = px + side * math.cos(angle) * leaf
            ly = py + side * math.sin(angle) * leaf * 0.8 - 4
            p.ellipse((lx - leaf, ly - leaf * 0.45, lx + leaf, ly + leaf * 0.45), fill=color, outline=INK, width=3)


def fern(p, x, y, t, mood="idle", talk=0.0, look=(0.0, 0.0), sync=False, droop=0.0, water=0.0, r=52):
    """A potted fern with a big face on its centre leaf. (x, y) = pot base."""
    sway = math.sin(t * 2.1) * 0.06
    pot_h = 96
    if water > 0:
        pw = 34 + water * 62
        p.ellipse((x - pw, y - 10, x + pw, y + 20), fill="#7fc8f8", outline=INK, width=3)
    top_y = y - pot_h
    for i, ang in enumerate((-1.9, -1.35, -0.8, -0.3, 0.25, 0.8, 1.35, 1.9)):
        length = 150 + (i % 3) * 30
        frond(p, x, top_y - 20, ang + sway, length, droop=0.35 + droop * 1.3, color=mix(GREEN, "#2f7d5c", (i % 3) * 0.16))
    # pot
    p.poly([(x - 70, top_y), (x + 70, top_y), (x + 52, y), (x - 52, y)], fill="#c96f4a", outline=INK, width=5)
    p.rect((x - 78, top_y - 20, x + 78, top_y + 8), fill="#d9825c", outline=INK, width=5, radius=6)
    p.ellipse((x - 68, top_y - 14, x + 68, top_y + 6), fill="#5b3a24", outline=INK, width=3)
    # the big face leaf
    cy = top_y - 200 + droop * 70
    p.ellipse((x - r * 1.35, cy - r * 1.05, x + r * 1.35, cy + r * 0.95), fill=GREEN, outline=INK, width=6)
    face(p, x, cy, r, t, mood=mood, talk=talk, look=look, sync=sync)


def cactus(p, x, y, t, mood="idle", talk=0.0, look=(0.0, 0.0), sync=False, r=40):
    """A small potted cactus. (x, y) = pot base."""
    pot_h = 56
    p.poly([(x - 42, y - pot_h), (x + 42, y - pot_h), (x + 32, y), (x - 32, y)], fill="#e0a800", outline=INK, width=5)
    p.rect((x - 48, y - pot_h - 10, x + 48, y - pot_h + 8), fill=YELLOW, outline=INK, width=4, radius=5)
    body_top = y - pot_h - 12
    p.rect((x - r * 0.85, body_top - r * 2.5, x + r * 0.85, body_top), fill=GREEN, outline=INK, width=5, radius=r * 0.6)
    p.rect((x - r * 1.7, body_top - r * 1.9, x - r * 0.7, body_top - r * 1.3), fill=GREEN, outline=INK, width=4, radius=r * 0.3)
    p.rect((x + r * 0.7, body_top - r * 1.6, x + r * 1.6, body_top - r * 1.0), fill=GREEN, outline=INK, width=4, radius=r * 0.3)
    for i in range(7):
        yy = body_top - r * 0.3 - i * r * 0.3
        for side in (-1, 1):
            p.line([(x + side * r * 0.85, yy), (x + side * (r * 0.85 + 9), yy - 5)], fill=INK, width=2)
    face(p, x, body_top - r * 1.55, r * 0.85, t, mood=mood, talk=talk, look=look, sync=sync)


def watering_can(p, x, y, t, tilt=0.0, pour=0.0, dirn=-1, color=BLUE):
    """A watering can centred on (x, y); the spout points `dirn` and tips by `tilt`."""
    w, h = 52, 62
    p.arc((x - 30, y - h / 2 - 40, x + 30, y - h / 2 + 12), 180, 360, fill=INK, width=9)
    p.rect((x - w / 2, y - h / 2, x + w / 2, y + h / 2), fill=color, outline=INK, width=5, radius=12)
    sx = x + dirn * w / 2
    sy = y - 6
    ex = sx + dirn * 72
    ey = sy - 46 * tilt
    p.poly([(sx, sy - 9), (ex, ey - 7), (ex, ey + 7), (sx, sy + 13)], fill=color, outline=INK, width=4)
    p.circle(ex, ey, 8, fill=color, outline=INK, width=3)
    if pour > 0:
        for i in range(4):
            yy = ey + 12 + ((t * 240 + i * 42) % 150)
            p.ellipse((ex - 5, yy, ex + 5, yy + 13), fill="#7fc8f8", outline=INK, width=2)


def heart(p, x, y, s, color=PINK):
    p.circle(x - s * 0.42, y - s * 0.2, s * 0.44, fill=color)
    p.circle(x + s * 0.42, y - s * 0.2, s * 0.44, fill=color)
    p.poly([(x - s * 0.82, y - s * 0.08), (x + s * 0.82, y - s * 0.08), (x, y + s * 0.8)], fill=color)


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "PLANT PARENT PANIC", "please stop watering me", t, bg=GREEN, fg=INK, accent=YELLOW)
    watering_can(p, W * 0.5, H * 0.78, t, tilt=0.5, pour=0.3)


def s1(p, t, dur):
    living_room(p)
    fern(p, FERN_X, FEET, t, **ACT.face(t, FERN_V))
    k = ease(t / 1.0)
    SAM.draw(p, SAM_X + 90 * (1 - k), FEET, t, **ACT.face(t, SAM_V), arm_l=0.4)
    watering_can(p, SAM_X - 120, FEET - 150, t)
    subtitle(p, "Oh no, oh no. Here comes the watering can. Act natural...", t, 0.6, 4.6)
    subtitle(p, "Good morning, my little green baby! Did you miss me?", t, 5.0, 7.2)


def s2(p, t, dur):
    living_room(p, t, tone="#f8ead2")
    fern(p, FERN_X, FEET, t, **ACT.face(t, FERN_V), water=0.3)
    SAM.draw(p, SAM_X, FEET, t, **ACT.face(t, SAM_V), arm_l=1.0)
    watering_can(p, SAM_X - 144, FEET - 210, t, tilt=0.9, pour=1.0)
    subtitle(p, "Time for your morning drink! Open wide!", t, 0.6, 2.2)
    subtitle(p, "Wait, stop, that's plenty! I'm floating in here!", t, 2.8, 5.6)
    subtitle(p, "Nonsense! Plants love water.", t, 6.0, 7.4)


def s3(p, t, dur):
    living_room(p, t, tone="#efe1f7")
    fern(p, FERN_X, FEET, t, **ACT.face(t, FERN_V), droop=0.6, water=0.8)
    SAM.draw(p, SAM_X, FEET, t, **ACT.face(t, SAM_V), arm_l=0.7)
    watering_can(p, SAM_X - 132, FEET - 175, t, tilt=0.4, pour=0.4)
    subtitle(p, "Look at you! So lush, so green! That is one happy plant.", t, 0.6, 3.3)
    subtitle(p, "I am drowning. My roots are soup. There is a puddle.", t, 3.8, 6.9)


def s4(p, t, dur):
    p.bg("#8fceb0")
    speed_lines(p, W / 2, H * 0.36, t, color="#ffffff", n=24, r_in=250)
    p.ellipse((W / 2 - 330, H * 0.36 - 250, W / 2 + 330, H * 0.36 + 270), fill=GREEN, outline=INK, width=8)
    face(p, W / 2, H * 0.36, 235, t, **ACT.face(t, FERN_V))
    shock_marks(p, W / 2, H * 0.36, t, r=280)
    sweat(p, W * 0.16, H * 0.24, t)
    sweat(p, W * 0.86, H * 0.28, t)
    subtitle(p, "Enough! Put the can down and back away!", t, 0.6, 2.7)
    subtitle(p, "But the internet says ferns need moisture!", t, 3.0, 6.3)


def s5(p, t, dur):
    living_room(p, t, tone="#e3f0ff")
    fern(p, W * 0.46, FEET, t, **ACT.face(t, FERN_V), droop=0.4, water=0.9)
    cactus(p, W * 0.13, FEET, t, **ACT.face(t, SPIKE_V), r=42)
    SAM.draw(p, W * 0.76, FEET, t, **ACT.face(t, SAM_V), arm_l=0.3)
    lower_third(p, "SPIKE", "LOW MAINTENANCE", t, accent=YELLOW)
    subtitle(p, "Hey. New guy. He did this to me too, you know.", t, 0.6, 4.5, y=H - 230)
    subtitle(p, "Spike! Looking wonderful as always, buddy!", t, 5.0, 7.3, y=H - 230)


def s6(p, t, dur):
    living_room(p, t, tone="#ffe3e3")
    fern(p, FERN_X, FEET, t, **ACT.face(t, FERN_V), droop=0.8, water=1.3)
    sweat(p, FERN_X - 60, H * 0.62, t)
    SAM.draw(p, SAM_X, FEET, t, **ACT.face(t, SAM_V), arm_l=0.9)
    watering_can(p, SAM_X - 138, FEET - 195, t, tilt=0.6, pour=0.6)
    subtitle(p, "Please, Sam. One dry day. Just one.", t, 0.2, 3.4)
    subtitle(p, "Okay, okay. No water today. I promise.", t, 3.6, 6.6)
    subtitle(p, "Maybe just a little...", t, 6.8, 7.4)


def s7(p, t, dur):
    living_room(p, t, tone="#fff4d6")
    fern(p, FERN_X, FEET, t, **ACT.face(t, FERN_V), droop=0.7, water=1.6)
    SAM.draw(p, SAM_X, FEET, t, **ACT.face(t, SAM_V), arm_l=0.2)
    NINA.draw(p, NINA_X, FEET, t, mood="deadpan", arm_l=0.2, look=(-0.5, 0))
    watering_can(p, SAM_X - 110, FEET - 120, t, tilt=0.2)
    for i in range(3):
        yy = H * 0.42 + i * 90 + math.sin(t * 3 + i) * 10
        heart(p, SAM_X - 80 + i * 70, yy, 26 + i * 4)
    subtitle(p, "I am not overwatering you. I am expressing love.", t, 0.6, 2.8)
    subtitle(p, "Help. Please.", t, 2.9, 5.2)
    subtitle(p, "You're welcome!", t, 5.3, 6.9)


def s8(p, t, dur):
    living_room(p, t, tone="#dff2e4")
    fern(p, FERN_X, FEET, t, **ACT.face(t, FERN_V), water=1.0, r=52)
    SAM.draw(p, SAM_X, FEET, t, **ACT.face(t, SAM_V))
    watering_can(p, W * 0.62, FEET - 30, t)
    subtitle(p, "Fine. Once a week. Deal? And I'll throw away the extra can.", t, 0.6, 3.7)
    subtitle(p, "Deal. Now step away from the can, Sam.", t, 4.0, 6.8)
    if t > 5.0:
        impact_text(p, "THE END", W / 2, H * 0.22, t - 5.0, color=YELLOW)


SCENES = [
    (3.0, s0), (7.5, s1), (7.5, s2), (7.0, s3), (6.5, s4),
    (7.5, s5), (7.5, s6), (7.0, s7), (6.5, s8),
]

# (seconds, kind) - one-shot effects on top of the score, matching the action.
SFX = [
    (0.6, "pop"),          # the title card
    (3.4, "footstep"), (3.7, "footstep"), (4.0, "footstep"),
    (10.9, "pop"),         # the can tips over the fern
    (25.3, "impact"),      # the closeup slams in
    (32.1, "pop"),         # the chyron
    (47.3, "magic"),       # the love hearts
    (58.5, "ding"),        # THE END
]

# (seconds, line, voice[, speed][, emotion]) - global time = scene start + the
# subtitle window in that scene.
LINES = [
    (3.6, "Oh no, oh no. Here comes the watering can. Act natural...", FERN_V, 1.2, "nervous"),
    (8.0, "Good morning, my little green baby! Did you miss me?", SAM_V, "happy"),
    (11.1, "Time for your morning drink! Open wide!", SAM_V, "excited"),
    (13.3, "Wait, stop, that's plenty! I'm floating in here!", FERN_V, 1.2, "nervous"),
    (16.5, "Nonsense! Plants love water.", SAM_V, "happy"),
    (18.6, "Look at you! So lush, so green! That is one happy plant.", SAM_V, "smug"),
    (21.8, "I am drowning. My roots are soup. There is a puddle.", FERN_V, 1.15, "sad"),
    (25.6, "Enough! Put the can down and back away!", FERN_V, 1.2, "angry"),
    (28.0, "But the internet says ferns need moisture!", SAM_V, "nervous"),
    (32.1, "Hey. New guy. He did this to me too, you know.", SPIKE_V, 1.15, "deadpan"),
    (36.5, "Spike! Looking wonderful as always, buddy!", SAM_V, "happy"),
    (39.2, "Please, Sam. One dry day. Just one.", FERN_V, 1.3, "sad"),
    (42.6, "Okay, okay. No water today. I promise.", SAM_V, 1.1, "sad"),
    (45.8, "Maybe just a little...", SAM_V, "nervous"),
    (47.1, "I am not overwatering you. I am expressing love.", SAM_V, "smug"),
    (49.4, "Help. Please.", FERN_V, 1.3, "whisper"),
    (51.8, "You're welcome!", SAM_V, "happy"),
    (54.1, "Fine. Once a week. Deal? And I'll throw away the extra can.", SAM_V, "sad"),
    (57.5, "Deal. Now step away from the can, Sam.", FERN_V, 1.2, "deadpan"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
