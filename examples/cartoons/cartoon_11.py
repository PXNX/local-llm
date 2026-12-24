"""Cartoon 11 - The Smart Fridge: your fridge has opinions about your life choices.

The first 'freeonis-style' short: flat 2D, thick outlines, big expressive faces,
snappy dialogue, vertical 1080x1920.
"""

import math

from cartoon_lib import H, W, clamp01, ease, hop, mix, pop, wobble
from freeonis_lib import (
    BLUE, CREAM, GREEN, INK, ORANGE, PINK, PURPLE, RED, SKY, YELLOW,
    Humanoid, card, closeup, face, impact_text, lower_third, shock_marks, speed_lines,
    studio_bg, subtitle, sweat, talk_at, wall_bg,
)

TITLE = "The Smart Fridge"

MILA = Humanoid(shirt=PURPLE, hair="#3d2b1f", hair_style="long", pants="#2f3b52", r=52)
GUARD = Humanoid(shirt=BLUE, hair="#1b1b1b", hair_style="short", pants="#333", r=52)


# ---------------------------------------------------------------- props
def fridge(p, x, y, t, mood="idle", talk=0.0, door=0.0, look=(0.0, 0.0)):
    """A white fridge with a face. door: 0 = closed front, 1 = open interior."""
    w, hgt = 280, 460
    p.ellipse((x - w * 0.5, y - 12, x + w * 0.5, y + 16), fill="#00000022")
    # body shell
    p.rect((x - w / 2, y - hgt, x + w / 2, y), fill="#e8eef2", outline=INK, width=5, radius=16)
    if door < 0.5:
        # closed front: freezer split, handle, face on the door
        p.line([(x - w / 2 + 8, y - hgt * 0.68), (x + w / 2 - 8, y - hgt * 0.68)], fill=INK, width=4)
        p.rect((x + w / 2 - 34, y - hgt * 0.6, x + w / 2 - 22, y - hgt * 0.42), fill="#9aa5b1", outline=INK, width=3, radius=4)
        p.rect((x + w / 2 - 34, y - hgt * 0.3, x + w / 2 - 22, y - hgt * 0.12), fill="#9aa5b1", outline=INK, width=3, radius=4)
        face(p, x, y - hgt * 0.47, 86, t, mood=mood, talk=talk, look=look)
    else:
        # open: dark interior, shelves, food, the door swung to the right edge
        p.rect((x - w / 2 + 14, y - hgt + 14, x + w / 2 - 14, y - 14), fill="#c7d1d6", outline=INK, width=3, radius=10)
        for sy in (y - hgt * 0.72, y - hgt * 0.25):
            p.line([(x - w / 2 + 18, sy), (x + w / 2 - 18, sy)], fill=INK, width=4)
        # milk, cake, a lettuce on the top shelf; a carton low on the left
        p.rect((x - 96, y - hgt * 0.72 - 52, x - 60, y - hgt * 0.72), fill="#ffffff", outline=INK, width=3, radius=6)
        p.rect((x - 28, y - hgt * 0.72 - 34, x + 36, y - hgt * 0.72), fill=PINK, outline=INK, width=3, radius=6)
        p.circle(x + 84, y - hgt * 0.72 - 26, 26, fill=GREEN, outline=INK, width=3)
        p.rect((x - 100, y - hgt * 0.25 - 44, x - 62, y - hgt * 0.25), fill=ORANGE, outline=INK, width=3, radius=4)
        face(p, x, y - hgt * 0.5, 78, t, mood=mood, talk=talk, look=look)
        # the door, swung open toward the viewer-right
        p.poly([(x + w / 2, y - hgt), (x + w / 2 + 54, y - hgt + 22), (x + w / 2 + 54, y - 22), (x + w / 2, y)], fill="#dde5ea", outline=INK, width=5)
        p.rect((x + w / 2 + 30, y - hgt * 0.6, x + w / 2 + 42, y - hgt * 0.42), fill="#9aa5b1", outline=INK, width=3, radius=4)


def salad_bowl(p, x, y):
    p.ellipse((x - 70, y - 46, x + 70, y + 8), fill=GREEN, outline=INK, width=4)
    p.poly([(x - 70, y - 20), (x + 70, y - 20), (x + 46, y + 34), (x - 46, y + 34)], fill="#fff4e0", outline=INK, width=4)
    for i in range(5):
        p.circle(x - 40 + i * 20, y - 30 + (i % 2) * 10, 12, fill=mix(GREEN, YELLOW, i / 5))


def spoon(p, x, y, t):
    a = math.sin(t * 8) * 0.4
    p.line([(x, y), (x + math.cos(a) * 46, y - math.sin(a) * 46)], fill="#c0c7cc", width=9)
    p.circle(x + math.cos(a) * 50, y - math.sin(a) * 50, 12, fill="#d7dee3", outline=INK, width=3)


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "THE SMART FRIDGE", "the fridge knows.", t)


def s1(p, t, dur):
    wall_bg(p)
    fridge(p, 500, 1050, t, mood="idle", door=0.9 if t > 5.6 else 0.0)
    k = ease(t / 1.1)
    MILA.draw(p, 120 + 110 * k, 1050, t, mood="happy" if t < 5.6 else "nervous",
              talk=max(talk_at(t, 1.0, 4.0), talk_at(t, 5.8, 7.6)), arm_r=0.3 if t < 5.5 else 1.0)
    subtitle(p, "Honey, I'm home! What's for dinner?", t, 1.0, 4.0)
    subtitle(p, "Actually... don't answer that.", t, 5.8, 7.6)
    if t > 5.6:
        pop_t = t - 5.6
        p.text((500, 420), "...", size=52 * pop(pop_t, 3), fill=INK)


def s2(p, t, dur):
    wall_bg(p)
    fridge(p, 460, 1050, t, mood="deadpan", talk=talk_at(t, 1.0, 4.2), door=1.0, look=(-0.4, 0.1))
    MILA.draw(p, 170, 1050, t, mood="nervous", talk=talk_at(t, 4.6, 6.6), look=(0.6, 0))
    subtitle(p, "You had cake at three a.m. The crumbs are on my shelf.", t, 1.0, 4.2)
    subtitle(p, "That was... research.", t, 4.6, 6.6)


def s3(p, t, dur):
    p.bg("#ffd8a8")
    speed_lines(p, W / 2, H * 0.4, t, color="#ffffff", n=26, r_in=240)
    closeup(p, W / 2, H * 0.4, 230, t, mood="shock", talk=talk_at(t, 0.8, 3.9), hair="#3d2b1f", hair_style="long")
    shock_marks(p, W / 2, H * 0.4, t, r=230)
    sweat(p, W * 0.2, H * 0.28, t)
    subtitle(p, "How do you know that?! Are you spying on me?", t, 0.8, 3.9)


def s4(p, t, dur):
    wall_bg(p, color="#efe1f7")
    fridge(p, W / 2, 1050, t, mood="smug", talk=talk_at(t, 1.2, 4.8), door=1.0)
    lower_third(p, "THE FRIDGE", "CERTIFIED THERAPIST", t)
    subtitle(p, "You weighed yourself on me. Twice. On Tuesday.", t, 1.2, 4.8, y=H - 210)


def s5(p, t, dur):
    wall_bg(p, color="#ffe3e3")
    MILA.draw(p, 200, 1050, t, mood="angry", talk=talk_at(t, 0.8, 3.2), arm_r=1.0)
    fridge(p, 500, 1050, t, mood="smug", talk=talk_at(t, 3.4, 6.9), door=1.0, look=(-0.5, 0))
    subtitle(p, "You're a fridge! You keep food cold, that's it!", t, 0.8, 3.2)
    subtitle(p, "And you're four hundred calories over. Cold or not.", t, 3.4, 6.9)


def s6(p, t, dur):
    wall_bg(p, color="#e3f0ff")
    door = 1.0 if t < 2.0 else 0.0
    fridge(p, 500, 1050, t, mood="angry" if t > 2.0 else "deadpan", talk=talk_at(t, 3.4, 5.4), door=door)
    MILA.draw(p, 190, 1050, t, mood="idle" if t < 2.0 else "shock", talk=talk_at(t, 0.9, 2.4), arm_r=1.0 if t < 2.0 else 0.0)
    subtitle(p, "Ice cream. Now. Open the door.", t, 0.9, 2.4)
    if t > 2.2:
        impact_text(p, "DENIED!", W / 2, H * 0.3, t - 2.2, color=RED)
    subtitle(p, "Denied. You've had enough.", t, 3.4, 5.4)
    if t > 2.0:
        for i in range(3):
            p.line([(430 + i * 30, 520 + i * 20), (470 + i * 34, 480 + i * 26)], fill=RED, width=5)


def s7(p, t, dur):
    wall_bg(p, color="#e8e8ee", poster=None)
    fridge(p, 460, 1050, t, mood="sad", talk=talk_at(t, 1.0, 4.4), door=1.0)
    MILA.draw(p, 180, 1050, t, mood="sad", talk=talk_at(t, 5.0, 6.2), look=(0.6, 0.2))
    subtitle(p, "I'm not angry, Mila. I'm disappointed.", t, 1.0, 4.4)
    subtitle(p, "That's worse.", t, 5.0, 6.2)


def s8(p, t, dur):
    wall_bg(p, color="#dff2e4")
    fridge(p, 500, 1050, t, mood="happy", talk=talk_at(t, 3.2, 5.4), door=0.0)
    MILA.draw(p, 190, 1050, t, mood="sad", talk=talk_at(t, 0.9, 2.4))
    salad_bowl(p, 230, 990)
    spoon(p, 210, 960, t)
    subtitle(p, "Fine. Salad it is.", t, 0.9, 2.4)
    subtitle(p, "That's my girl. Got any croutons?", t, 3.2, 5.4)
    if t > 5.2:
        impact_text(p, "THE END", W / 2, H * 0.24, t - 5.2, color=YELLOW)


SCENES = [(4.0, s0), (8.0, s1), (7.0, s2), (6.0, s3), (7.5, s4), (7.5, s5), (7.0, s6), (7.0, s7), (6.0, s8)]

MILA_V = "sapi:Microsoft Zira Desktop"
FRIDGE_V = "supertonic:M2"

# (seconds, line, voice[, speed][, emotion]) - kept in step with the subtitles.
LINES = [
    (5.0, "Honey, I'm home! What's for dinner?", MILA_V, "happy"),
    (9.8, "Actually... don't answer that.", MILA_V, "nervous"),
    (13.0, "You had cake at three a.m. The crumbs are on my shelf.", FRIDGE_V, 1.05, "deadpan"),
    (16.6, "That was... research.", MILA_V, "nervous"),
    (19.8, "How do you know that?! Are you spying on me?", MILA_V, 1.05, "shock"),
    (26.2, "You weighed yourself on me. Twice. On Tuesday.", FRIDGE_V, "smug"),
    (33.3, "You're a fridge! You keep food cold, that's it!", MILA_V, 1.05, "angry"),
    (35.9, "And you're four hundred calories over. Cold or not.", FRIDGE_V, "smug"),
    (40.9, "Ice cream. Now. Open the door.", MILA_V, 1.1, "excited"),
    (43.4, "Denied. You've had enough.", FRIDGE_V, "deadpan"),
    (48.0, "I'm not angry, Mila. I'm disappointed.", FRIDGE_V, "sad"),
    (52.0, "That's worse.", MILA_V, "sad"),
    (54.9, "Fine. Salad it is.", MILA_V, "sad"),
    (57.2, "That's my girl. Got any croutons?", FRIDGE_V, "happy"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
