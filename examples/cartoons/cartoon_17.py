"""Cartoon 17 - Wi-Fi Detective: a noir router interrogates a suspicious toaster.

Horizontal short: flat 2D, thick outlines, expressive faces, conversational
dialogue with emotion tags on every line, landscape 1280x720.

The acting follows the spoken audio: `python cartoon_audio.py cartoon_17.py
--prepare` speaks the lines first, then the render lip-syncs and switches
expressions per line (see acting.py).
"""

import math

from acting import Acting
from cartoon_lib import H, W, clamp01, ease, mix, pop
from freeonis_lib import (
    BLUE, GREEN, INK, ORANGE, PINK, PURPLE, RED, SKY, YELLOW,
    Humanoid, card, face, impact_text, lower_third, shock_marks, speed_lines,
    subtitle, sweat,
)

TITLE = "Wi-Fi Detective"

ROUTER_V = "supertonic:M3"
TOASTER_V = "kokoro:am_puck"
MICROWAVE_V = "sapi:Microsoft Zira Desktop"

ACT = Acting(__file__)

# Supporting cast: the precinct captain and the night janitor, two very
# different people from the two machines.
CAPTAIN = Humanoid(skin="#c98e6b", shirt="#2f4a7a", hair="#1b1b1b", hair_style="bald",
                   pants="#1b2333", hat="cap", beard=True, r=34)
JANITOR = Humanoid(skin="#e8b98a", shirt=BLUE, hair="#8a5a3b", hair_style="ponytail",
                   pants="#333333", hat="beanie", glasses=True, r=28)

TABLE_Y = H * 0.8


# ---------------------------------------------------------------- props
def noir_bg(p, t=0.0):
    p.bg("#232a3d")
    for i in range(9):
        y = 20 + i * 44
        p.rect((0, y, W * 0.46, y + 16), fill="#2c3550")
    # one-way mirror
    p.rect((W * 0.7, 120, W * 0.94, 330), fill="#3a4a63", outline=INK, width=5)
    p.line([(W * 0.7, 220), (W * 0.94, 220)], fill=INK, width=3)
    p.rect((0, H * 0.82, W, H), fill="#1a2030")
    p.line([(0, H * 0.82), (W, H * 0.82)], fill=INK, width=4)


def lamp(p, x=W / 2):
    """The hanging interrogation lamp and its cone of light."""
    p.poly([(x - 34, 118), (x + 34, 118), (x + 260, TABLE_Y), (x - 260, TABLE_Y)], fill="#2b3348")
    p.line([(x, 0), (x, 72)], fill=INK, width=5)
    p.poly([(x - 54, 118), (x + 54, 118), (x + 30, 72), (x - 30, 72)], fill="#2f3b52", outline=INK, width=4)
    p.circle(x, 126, 15, fill=YELLOW, outline=INK, width=2)


def table(p):
    p.rect((40, TABLE_Y, W - 40, H), fill="#5a3b2a", outline=INK, width=5, radius=12)
    p.line([(40, TABLE_Y + 20), (W - 40, TABLE_Y + 20)], fill="#3d2719", width=4)
    # a case folder and a mug on the table
    p.rect((250, TABLE_Y + 36, 420, TABLE_Y + 96), fill="#e8d9bf", outline=INK, width=3, radius=6)
    p.rect((980, TABLE_Y + 30, 1050, TABLE_Y + 100), fill="#ffffff", outline=INK, width=4, radius=8)
    p.arc((1046, TABLE_Y + 46, 1080, TABLE_Y + 82), 270, 90, fill=INK, width=5)
    p.ellipse((982, TABLE_Y + 26, 1048, TABLE_Y + 40), fill="#3b2b1b")


def router(p, x, y, t, mood="idle", talk=0.0, look=(0.0, 0.0), r=60, sync=False,
           hat=True, signal_strength=1.0):
    """A boxy Wi-Fi router in a fedora. (x, y) = where it sits."""
    w, h = r * 4.0, r * 2.4
    p.ellipse((x - w * 0.44, y - 8, x + w * 0.44, y + 12), fill="#00000033")
    # antennas
    for side in (-1, 1):
        ax = x + side * w * 0.3
        p.line([(ax, y - h), (ax + side * r * 0.85, y - h - r * 1.35)], fill=INK, width=max(4, r * 0.09))
        p.circle(ax + side * r * 0.85, y - h - r * 1.35, r * 0.11, fill=RED if side > 0 else GREEN, outline=INK, width=2)
    # body
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#2f3b52", outline=INK, width=max(3, r * 0.09), radius=r * 0.35)
    # vents on the left, status LEDs on the right
    for i in range(4):
        p.line([(x - w * 0.34, y - r * 0.4 + i * r * 0.13), (x - w * 0.12, y - r * 0.4 + i * r * 0.13)],
               fill="#1b2333", width=max(2, r * 0.05))
    for i, c in enumerate((GREEN, YELLOW, RED)):
        p.circle(x + w * 0.3, y - r * 0.55 - i * r * 0.26, r * 0.07,
                 fill=c if signal_strength > 0.2 else "#555555", outline=INK, width=2)
    # the face
    fx, fy, fr = x - w * 0.04, y - h * 0.5, r * 0.8
    face(p, fx, fy, fr, t, mood=mood, talk=talk, look=look, sync=sync)
    if hat:
        hy = fy - fr * 0.98
        p.rect((fx - fr * 0.52, hy - fr * 0.72, fx + fr * 0.52, hy - fr * 0.02),
               fill="#1b1b1b", outline=INK, width=max(2, r * 0.05), radius=fr * 0.1)
        p.rect((fx - fr * 0.52, hy - fr * 0.28, fx + fr * 0.52, hy - fr * 0.02), fill="#8a1d2b")
        p.ellipse((fx - fr * 1.05, hy - fr * 0.16, fx + fr * 1.05, hy + fr * 0.14),
                  fill="#1b1b1b", outline=INK, width=max(2, r * 0.05))


def toaster(p, x, y, t, mood="idle", talk=0.0, look=(0.0, 0.0), r=60, sync=False, pop_up=0.0):
    """A chrome toaster with a big face and bread that rises when nervous."""
    w, h = r * 3.6, r * 2.2
    p.ellipse((x - w * 0.44, y - 8, x + w * 0.44, y + 12), fill="#00000033")
    # the bread, rising out of the slot (the body covers its bottom)
    slot_y = y - h + r * 0.08
    lift = pop_up * r * 1.2
    if pop_up > 0.02:
        p.rect((x - w * 0.24, slot_y - lift - r * 0.9, x - w * 0.02, slot_y + r * 0.1), fill="#e8b96a", outline=INK, width=max(2, r * 0.06), radius=r * 0.18)
        p.rect((x + w * 0.04, slot_y - lift - r * 0.72, x + w * 0.24, slot_y + r * 0.1), fill="#e8b96a", outline=INK, width=max(2, r * 0.06), radius=r * 0.18)
    # chrome body
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#d7dee3", outline=INK, width=max(3, r * 0.09), radius=r * 0.4)
    p.line([(x - w * 0.34, y - h + r * 0.35), (x - w * 0.34, y - r * 0.35)], fill="#ffffff", width=max(3, r * 0.08))
    # the slot
    p.rect((x - w * 0.3, y - h - r * 0.05, x + w * 0.3, y - h + r * 0.12),
           fill="#3a3a3a", outline=INK, width=max(2, r * 0.05), radius=r * 0.08)
    # lever and dial
    p.rect((x + w / 2 - r * 0.1, y - h * 0.62, x + w / 2 + r * 0.16, y - h * 0.38), fill=INK, radius=r * 0.05)
    p.circle(x + w / 2 + r * 0.03, y - h * 0.5, r * 0.09, fill=RED, outline=INK, width=2)
    p.circle(x + w * 0.36, y - r * 0.3, r * 0.12, fill="#ffffff", outline=INK, width=max(2, r * 0.05))
    p.line([(x + w * 0.36, y - r * 0.3), (x + w * 0.36, y - r * 0.42)], fill=INK, width=max(2, r * 0.04))
    face(p, x - w * 0.03, y - h * 0.5, r * 0.76, t, mood=mood, talk=talk, look=look, sync=sync)


def microwave(p, x, y, t, mood="idle", talk=0.0, look=(0.0, 0.0), r=60, sync=False):
    """A microwave with a glowing window and a face on the door."""
    w, h = r * 4.2, r * 2.6
    p.ellipse((x - w * 0.44, y - 8, x + w * 0.44, y + 12), fill="#00000033")
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#e8eef2", outline=INK, width=max(3, r * 0.09), radius=r * 0.25)
    # the door window, glowing
    p.rect((x - w * 0.42, y - h * 0.8, x + w * 0.1, y - r * 0.25),
           fill="#3b2b5e", outline=INK, width=max(2, r * 0.06), radius=r * 0.12)
    p.circle(x - w * 0.16, y - h * 0.52, r * 0.4, fill=mix(RED, ORANGE, 0.5))
    # control panel
    p.rect((x + w * 0.18, y - h * 0.82, x + w * 0.42, y - r * 0.22),
           fill="#cfd8dd", outline=INK, width=max(2, r * 0.05), radius=r * 0.08)
    p.circle(x + w * 0.3, y - h * 0.66, r * 0.08, fill=GREEN, outline=INK, width=2)
    for i in range(3):
        p.rect((x + w * 0.22, y - h * 0.5 + i * r * 0.18, x + w * 0.38, y - h * 0.44 + i * r * 0.18),
               fill="#9aa5b1", outline=INK, width=1)
    face(p, x - w * 0.16, y - h * 0.5, r * 0.52, t, mood=mood, talk=talk, look=look, sync=sync)


def signal(p, x, y, t, strength=1.0, r=60):
    """The Wi-Fi glyph above an antenna; an X when the signal is gone."""
    for i in range(3):
        rr = r * (0.5 + i * 0.4)
        p.arc((x - rr, y - rr, x + rr, y + rr), 225, 315,
              fill=GREEN if strength > i / 3 else "#555555", width=max(3, r * 0.08))
    p.circle(x, y, r * 0.12, fill=GREEN if strength > 0 else "#555555")
    if strength <= 0:
        p.line([(x - r * 0.7, y - r * 0.7), (x + r * 0.7, y + r * 0.7)], fill=RED, width=max(4, r * 0.1))
        p.line([(x - r * 0.7, y + r * 0.7), (x + r * 0.7, y - r * 0.7)], fill=RED, width=max(4, r * 0.1))


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "WI-FI DETECTIVE", "the signal is weak tonight.", t, bg="#1e2740", fg="#f4e3c3", accent=RED)


def s1(p, t, dur):
    noir_bg(p, t)
    lamp(p)
    CAPTAIN.draw(p, 92, 570, t, mood="deadpan", look=(0.6, 0), arm_l=0.2)
    router(p, 340, 585, t, **ACT.face(t, ROUTER_V), r=54)
    toaster(p, 940, 585, t, **ACT.face(t, TOASTER_V), r=58, pop_up=0.15)
    table(p)
    subtitle(p, "Have a seat, Toaster. This is a five-G precinct.", t, 0.8, 4.6)
    subtitle(p, "I ain't done nothin'!", t, 5.2, 6.7)


def s2(p, t, dur):
    p.bg("#2b3348")
    speed_lines(p, W / 2, 380, t, color="#3d4a63", n=24, r_in=260)
    toaster(p, W / 2, 690, t, **ACT.face(t, TOASTER_V), r=135, pop_up=0.35)
    sweat(p, W / 2 - 210, 360, t)
    sweat(p, W / 2 + 190, 420, t)
    subtitle(p, "Then explain the bagel-shaped spike in my logs at nine oh two.", t, 0.8, 4.2)
    subtitle(p, "That... could be anybody's bagel.", t, 4.9, 6.9)


def s3(p, t, dur):
    p.bg("#3d2430")
    speed_lines(p, W / 2, 360, t, color="#5a3742", n=26, r_in=280)
    router(p, W / 2, 680, t, **ACT.face(t, ROUTER_V), r=130)
    subtitle(p, "Don't lie to me! I have four hundred megabit reflexes!", t, 0.8, 3.8)
    subtitle(p, "Okay! Okay! I'll talk!", t, 4.0, 5.5)


def s4(p, t, dur):
    noir_bg(p, t)
    lamp(p)
    router(p, 340, 585, t, **ACT.face(t, ROUTER_V), r=54)
    toaster(p, 940, 585, t, **ACT.face(t, TOASTER_V), r=58, pop_up=0.5)
    table(p)
    subtitle(p, "I was downloading a bagel. A whole bagel. It smelled like hope.", t, 0.9, 4.4)
    subtitle(p, "A whole bagel?! Do you know what that does to my ping?", t, 4.6, 7.0)


def s5(p, t, dur):
    noir_bg(p, t)
    lamp(p)
    router(p, 400, 585, t, **ACT.face(t, ROUTER_V), r=95, signal_strength=0.0)
    signal(p, 400, 165, t, strength=0.0, r=44)
    sweat(p, 300, 330, t)
    toaster(p, 1020, 585, t, **ACT.face(t, TOASTER_V), r=54, pop_up=1.0)
    table(p)
    subtitle(p, "Wait... my signal. It's gone!", t, 0.9, 3.2)
    subtitle(p, "Told you it wasn't me.", t, 3.4, 5.1)
    subtitle(p, "Then who is eating my bandwidth?", t, 5.3, 7.0)


def s6(p, t, dur):
    noir_bg(p, t)
    lamp(p)
    JANITOR.draw(p, 1200, 560, t, mood="idle", look=(-0.6, 0))
    router(p, 250, 585, t, **ACT.face(t, ROUTER_V), r=50, signal_strength=0.0)
    toaster(p, 640, 585, t, **ACT.face(t, TOASTER_V), r=48)
    microwave(p, 1000, 585, t, **ACT.face(t, MICROWAVE_V), r=62)
    table(p)
    subtitle(p, "The microwave! Every time it runs, my Wi-Fi dies!", t, 1.3, 4.5)
    subtitle(p, "I'm 2.4 gigahertz of pure chaos, darling.", t, 4.8, 6.9)


def s7(p, t, dur):
    noir_bg(p, t)
    lamp(p)
    router(p, 360, 585, t, **ACT.face(t, ROUTER_V), r=56)
    toaster(p, 920, 585, t, **ACT.face(t, TOASTER_V), r=58, pop_up=1.0)
    table(p)
    lower_third(p, "THE ROUTER", "5G PRECINCT", t, accent=BLUE)
    subtitle(p, "Toaster... I'm sorry I suspected you.", t, 1.5, 4.0)
    subtitle(p, "It's okay. You were just... buffering.", t, 4.6, 7.0)


def s8(p, t, dur):
    noir_bg(p, t)
    lamp(p)
    router(p, 500, 585, t, **ACT.face(t, ROUTER_V), r=58)
    toaster(p, 810, 585, t, **ACT.face(t, TOASTER_V), r=60, pop_up=1.0)
    table(p)
    subtitle(p, "Case closed.", t, 1.2, 2.6)
    subtitle(p, "Can I go home now? My bread is cold.", t, 3.1, 5.7)
    if t > 5.9:
        impact_text(p, "THE END", W / 2, H * 0.22, t - 5.9, color=YELLOW)


SCENES = [
    (3.0, s0), (7.0, s1), (7.0, s2), (6.5, s3), (7.0, s4),
    (7.0, s5), (7.0, s6), (7.0, s7), (8.5, s8),
]

# (seconds, kind) - one-shot effects on top of the score, matching what happens
# on screen. Kinds are listed in SFX_KINDS in cartoon_audio.py.
SFX = [
    (3.5, "footstep"), (3.8, "footstep"),  # the detective walks in
    (14.5, "thud"),       # the case folder hits the table
    (17.2, "whoosh"),     # snap to the closeup
    (32.1, "glitch"),     # the signal dies
    (42.3, "ding"),       # the microwave chimes
    (48.5, "pop"),        # the toast pops up
    (57.3, "ding"),       # THE END
]

# (global seconds, line, voice[, speed][, emotion]) - global time = scene start
# + the subtitle window in that scene.
LINES = [
    (3.8, "Have a seat, Toaster. This is a five-G precinct.", ROUTER_V, "deadpan"),
    (8.2, "I ain't done nothin'!", TOASTER_V, "nervous"),
    (10.8, "Then explain the bagel-shaped spike in my logs at nine oh two.", ROUTER_V, "smug"),
    (14.9, "That... could be anybody's bagel.", TOASTER_V, "nervous"),
    (17.8, "Don't lie to me! I have four hundred megabit reflexes!", ROUTER_V, "angry"),
    (21.0, "Okay! Okay! I'll talk!", TOASTER_V, "shock"),
    (23.9, "I was downloading a bagel. A whole bagel. It smelled like hope.", TOASTER_V, "sad"),
    (28.1, "A whole bagel?! Do you know what that does to my ping?", ROUTER_V, "angry"),
    (31.4, "Wait... my signal. It's gone!", ROUTER_V, "shock"),
    (33.9, "Told you it wasn't me.", TOASTER_V, "smug"),
    (35.8, "Then who is eating my bandwidth?", ROUTER_V, "curious"),
    (38.8, "The microwave! Every time it runs, my Wi-Fi dies!", ROUTER_V, "angry"),
    (42.3, "I'm 2.4 gigahertz of pure chaos, darling.", MICROWAVE_V, 1.3, "smug"),
    (46.0, "Toaster... I'm sorry I suspected you.", ROUTER_V, "sad"),
    (49.1, "It's okay. You were just... buffering.", TOASTER_V, "happy"),
    (52.7, "Case closed.", ROUTER_V, "smug"),
    (54.6, "Can I go home now? My bread is cold.", TOASTER_V, "deadpan"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
