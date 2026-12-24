"""Cartoon 21 - The Elevator Pitch: a stuck elevator, a founder and a bored investor.

Landscape short: flat 2D, thick outlines, big expressive faces, conversational
dialogue with emotion tags on every line, logical 1280x720.

The acting follows the spoken audio: `python cartoon_audio.py cartoon_21.py
--prepare` speaks the lines first, then the render lip-syncs and switches
expressions per line (see acting.py).
"""

import math

from acting import Acting
from cartoon_lib import H, W, clamp01, ease, pop
from freeonis_lib import (
    BLUE, GREEN, INK, ORANGE, PINK, PURPLE, RED, SKY, YELLOW,
    Humanoid, card, face, impact_text, shock_marks, subtitle, sweat,
)

TITLE = "The Elevator Pitch"

FOUNDER = Humanoid(skin="#f2c9a0", shirt=BLUE, hair="#241a12", hair_style="spiky", pants="#33415c", r=50)
INVESTOR = Humanoid(skin="#e8b98a", shirt="#2f3b52", hair="#1b1b1b", hair_style="bald", pants="#222222",
                    glasses=True, r=54)
KID = Humanoid(skin="#6b4b2f", shirt=YELLOW, hair=PINK, hair_style="mohawk", pants="#222222", r=38)

F_V = "kokoro:am_puck"
I_V = "sapi:Microsoft David Desktop"
ELEV_V = "supertonic:F2"

ACT = Acting(__file__)

FLOOR = 600.0
FX = W * 0.33
IX = W * 0.58
KID_X = W * 0.79


# ---------------------------------------------------------------- props
def elevator_bg(p, t=0.0, doors=0.0, tone="#cdbfa5", label="12", shake=0.0):
    sx = math.sin(t * 44) * shake * 3
    p.bg(tone)
    # ceiling panel and light
    p.rect((0, 0, W, 22), fill="#a8987c")
    p.rect((W * 0.34, 18, W * 0.66, 58), fill="#fff3c4", outline=INK, width=4, radius=6)
    # the doors, with a corridor of stairs behind them
    dtop, dbot = 170, FLOOR
    p.rect((W * 0.32, dtop, W * 0.68, dbot), fill="#fff2c0", outline=INK, width=5)
    for i in range(5):
        sy = dbot - 34 - i * 52
        p.rect((W * 0.38 - i * 12, sy, W * 0.62 + i * 12, sy + 26), fill="#d9b98c", outline=INK, width=3)
    p.text((W * 0.5, dtop + 44), "STAIRS", size=30, fill=RED)
    p.poly([(W * 0.5 - 26, dtop + 82), (W * 0.5 + 26, dtop + 82), (W * 0.5, dtop + 114)], fill=RED)
    # sliding panels
    k = ease(doors)
    span = W * 0.18
    p.rect((W * 0.32 - k * span, dtop + 4, W * 0.5 - k * span, dbot), fill="#b8c2cc", outline=INK, width=4)
    p.rect((W * 0.5 + k * span, dtop + 4, W * 0.68 + k * span, dbot), fill="#b8c2cc", outline=INK, width=4)
    p.line([(W * 0.5 - k * span, dtop + 20), (W * 0.5 - k * span, dbot - 20)], fill=INK, width=2)
    p.line([(W * 0.5 + k * span, dtop + 20), (W * 0.5 + k * span, dbot - 20)], fill=INK, width=2)
    # side walls in perspective
    p.poly([(0, 0), (150, 90), (150, 560), (0, H)], fill="#b7a888")
    p.poly([(W, 0), (W - 150, 90), (W - 150, 560), (W, H)], fill="#b7a888")
    p.line([(150, 90), (150, 560)], fill=INK, width=4)
    p.line([(W - 150, 90), (W - 150, 560)], fill=INK, width=4)
    # floor
    p.rect((0, FLOOR, W, H), fill="#6b5a45")
    p.line([(0, FLOOR), (W, FLOOR)], fill=INK, width=4)
    # handrail
    p.rect((170, 438, W - 170, 452), fill="#8a8f99", outline=INK, width=2)
    # floor indicator
    p.rect((W / 2 - 90 + sx, 100, W / 2 + 90 + sx, 152), fill="#1b1b1b", outline=INK, width=4, radius=6)
    p.text((W / 2 + sx, 126), label, size=34, fill="#ff6b5a")


def panel(p, t=0.0, r=32, mood="idle", talk=0.0, look=(0.0, 0.0), sync=False):
    """The call panel, with the building's tired AI on its speaker grille; `sync` goes to face()."""
    x, y = W - 96, 330
    p.rect((x - 56, y - 112, x + 56, y + 128), fill="#e8eef2", outline=INK, width=5, radius=10)
    for i in range(12):
        bx = x - 30 + (i % 3) * 30
        by = y - 86 + (i // 3) * 24
        p.circle(bx, by, 7, fill=YELLOW if i == 7 else "#cfd8dd", outline=INK, width=2)
    p.rect((x - 42, y + 18, x + 42, y + 102), fill="#cfd8dd", outline=INK, width=3, radius=6)
    face(p, x, y + 60, r * 0.62, t, mood=mood, talk=talk, look=look, sync=sync)


def founder(p, x, y, t, **kw):
    FOUNDER.draw(p, x, y, t, **kw)
    r = FOUNDER.r
    # hoodie strings and a CEO badge
    p.line([(x - r * 0.28, y - r * 3.95), (x - r * 0.22, y - r * 2.95)], fill=INK, width=3)
    p.line([(x + r * 0.28, y - r * 3.95), (x + r * 0.22, y - r * 2.95)], fill=INK, width=3)
    p.rect((x + r * 0.2, y - r * 2.85, x + r * 0.85, y - r * 2.25), fill="#ffffff", outline=INK, width=2, radius=3)
    p.text((x + r * 0.52, y - r * 2.55), "CEO", size=13, fill=INK)


def investor(p, x, y, t, **kw):
    INVESTOR.draw(p, x, y, t, **kw)
    r = INVESTOR.r
    # the expensive tie
    p.poly(
        [(x - r * 0.1, y - r * 3.95), (x + r * 0.1, y - r * 3.95), (x + r * 0.06, y - r * 2.5),
         (x, y - r * 2.3), (x - r * 0.06, y - r * 2.5)],
        fill=RED, outline=INK, width=2,
    )
    # phone in hand
    hx, hy = x - r * 1.7, y - r * 1.95
    p.rect((hx - r * 0.18, hy - r * 0.32, hx + r * 0.18, hy + r * 0.32), fill="#333333", outline=INK, width=2, radius=3)
    p.rect((hx - r * 0.12, hy - r * 0.24, hx + r * 0.12, hy + r * 0.2), fill=SKY)


def kid(p, x, y, t, mood="idle"):
    KID.draw(p, x, y, t, mood=mood, bounce=KID.r * 0.1)
    r = KID.r
    hc = y - r * 5.6
    # headphones
    p.arc((x - r * 1.25, hc - r * 1.3, x + r * 1.25, hc + r * 0.3), 180, 360, fill=INK, width=5)
    for side in (-1, 1):
        p.ellipse((x + side * r * 1.15 - r * 0.22, hc - r * 0.25, x + side * r * 1.15 + r * 0.22, hc + r * 0.3),
                  fill=PINK, outline=INK, width=3)
    # skateboard at his feet
    p.rect((x - r * 1.35, y - r * 0.4, x + r * 0.15, y - r * 0.18), fill=PURPLE, outline=INK, width=3, radius=4)
    p.circle(x - r * 1.05, y - r * 0.12, r * 0.12, fill=INK)
    p.circle(x - r * 0.15, y - r * 0.12, r * 0.12, fill=INK)
    # music notes bobbing along
    for i in range(2):
        nx = x + r * 1.5 + i * r * 0.55
        ny = hc - r * (1.0 + 0.35 * math.sin(t * 3 + i * 2))
        p.ellipse((nx - 6, ny - 4, nx + 2, ny + 4), fill=INK)
        p.line([(nx + 1, ny), (nx + 1, ny - 18)], fill=INK, width=2)
        p.line([(nx + 1, ny - 18), (nx + 8, ny - 14)], fill=INK, width=2)


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "THE ELEVATOR PITCH", "going up. nowhere.", t, bg=YELLOW, fg=INK, accent=RED)


def s1(p, t, dur):
    elevator_bg(p, t)
    panel(p, t, **ACT.face(t, ELEV_V))
    kid(p, KID_X, FLOOR, t, mood=ACT.mood(t))
    founder(p, FX, FLOOR, t, **ACT.face(t, F_V), gesture="talky")
    investor(p, IX, FLOOR, t, **ACT.face(t, I_V), gesture="think")
    subtitle(p, "So, my startup is called Elevate.", t, 0.7, 2.7)
    subtitle(p, "We do AI for elevators.", t, 2.8, 4.8)
    subtitle(p, "Everyone's doing AI for elevators.", t, 5.0, 6.9)


def s2(p, t, dur):
    jolt = 1.0 if t > 5.4 else 0.0
    sx = math.sin(t * 46) * 3 * jolt
    elevator_bg(p, t, shake=jolt, label="12" if t < 5.4 else "??")
    panel(p, t, **ACT.face(t, ELEV_V))
    kid(p, KID_X + sx, FLOOR, t, mood=ACT.mood(t))
    founder(p, FX + sx, FLOOR, t, **ACT.face(t, F_V))
    investor(p, IX + sx, FLOOR, t, **ACT.face(t, I_V))
    if t > 5.5:
        shock_marks(p, FX, 230, t, r=90)
    subtitle(p, "Elevators already work. You press a button, you go up.", t, 0.6, 3.5)
    subtitle(p, "Do they? Because this one just stopped.", t, 5.5, 6.9)


def s3(p, t, dur):
    elevator_bg(p, t, tone="#c2b394", label="!!")
    panel(p, t, **ACT.face(t, ELEV_V))
    kid(p, KID_X, FLOOR, t, mood=ACT.mood(t))
    founder(p, FX, FLOOR, t, **ACT.face(t, F_V), arm_r=0.9)
    investor(p, IX, FLOOR, t, **ACT.face(t, I_V), arm_l=0.8)
    subtitle(p, "Please remain calm. Please remain calm.", t, 1.0, 3.6)
    subtitle(p, "Great. We're stuck in a metal box with a pitch deck.", t, 4.0, 6.9)


def s4(p, t, dur):
    elevator_bg(p, t, tone="#b9c7cf", label="??")
    panel(p, t, **ACT.face(t, ELEV_V))
    kid(p, KID_X, FLOOR, t, mood=ACT.mood(t))
    founder(p, FX, FLOOR, t, **ACT.face(t, F_V), gesture="talky")
    investor(p, IX, FLOOR, t, **ACT.face(t, I_V), look=(-0.5, 0.2))
    subtitle(p, "Perfect time for my demo!", t, 0.6, 2.0)
    subtitle(p, "Our product predicts elevator downtime before it happens.", t, 2.2, 5.2)
    subtitle(p, "It's happening right now.", t, 5.6, 6.9)


def s5(p, t, dur):
    elevator_bg(p, t, tone="#d8c6d0", label="??")
    panel(p, t, **ACT.face(t, ELEV_V))
    kid(p, KID_X, FLOOR, t, mood=ACT.mood(t))
    founder(p, FX, FLOOR, t, **ACT.face(t, F_V), arm_l=1.0, arm_r=0.6)
    investor(p, IX, FLOOR, t, **ACT.face(t, I_V))
    sweat(p, FX - 80, 210, t)
    subtitle(p, "Please do not panic. The doors are... considering it.", t, 1.0, 4.8)
    subtitle(p, "I'm not panicking. I'm bored.", t, 5.2, 6.9)


def s6(p, t, dur):
    elevator_bg(p, t, tone="#cfd8c9")
    panel(p, t, **ACT.face(t, ELEV_V))
    kid(p, KID_X, FLOOR, t, mood=ACT.mood(t))
    founder(p, FX, FLOOR, t, **ACT.face(t, F_V), gesture="talky")
    investor(p, IX, FLOOR, t, **ACT.face(t, I_V), look=(-0.3, 0.0))
    subtitle(p, "How much do you need?", t, 0.9, 2.2)
    subtitle(p, "Two million. Seed round. For AI that predicts elevator downtime!", t, 2.3, 6.0)
    subtitle(p, "For an elevator app.", t, 6.3, 6.9)


def s7(p, t, dur):
    elevator_bg(p, t, tone="#c9c2b4")
    panel(p, t, **ACT.face(t, ELEV_V))
    kid(p, KID_X, FLOOR, t, mood=ACT.mood(t))
    founder(p, FX, FLOOR, t, **ACT.face(t, F_V), arm_r=1.0)
    investor(p, IX, FLOOR, t, **ACT.face(t, I_V), look=(-0.5, 0.0))
    subtitle(p, "It's a platform! Elevators, escalators, moving walkways...", t, 1.0, 3.1)
    subtitle(p, "Stairs are the competition.", t, 4.2, 5.8)
    subtitle(p, "We don't talk about stairs.", t, 6.0, 6.9)


def s8(p, t, dur):
    doors = clamp01((t - 6.3) / 0.8)
    elevator_bg(p, t, doors=doors, tone="#d8cbb0", label="12")
    panel(p, t, **ACT.face(t, ELEV_V))
    kid(p, KID_X, FLOOR, t, mood=ACT.mood(t))
    founder(p, FX, FLOOR, t, **ACT.face(t, F_V), arm_r=0.8)
    investor(p, IX, FLOOR, t, **ACT.face(t, I_V), arm_l=0.6)
    impact_text(p, "THE END", W / 2, H * 0.16, t - 7.0, color=YELLOW)
    subtitle(p, "Twelfth floor. Please hold.", t, 1.0, 2.7)
    subtitle(p, "You know what? I'll invest.", t, 3.3, 4.8)
    subtitle(p, "Really?!", t, 6.0, 6.5)
    subtitle(p, "On one condition.", t, 6.7, 7.9)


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
    (15.4, "thud"),      # the elevator jolts to a stop
    (15.8, "glitch"),    # the floor display freaks out
    (58.2, "ding"),      # the doors finally open
    (58.5, "door"),
    (59.0, "impact"),    # THE END
]

# (seconds, line, voice[, speed][, emotion]) - global time = scene start + the
# subtitle window in that scene.
LINES = [
    (3.7, "So, my startup is called Elevate.", F_V, "excited"),
    (5.8, "We do AI for elevators.", F_V, "happy"),
    (8.0, "Everyone's doing AI for elevators.", I_V, "deadpan"),
    (10.6, "Elevators already work. You press a button, you go up.", I_V, 1.12, "deadpan"),
    (15.5, "Do they? Because this one just stopped.", F_V, "nervous"),
    (18.0, "Please remain calm. Please remain calm.", ELEV_V, "deadpan"),
    (21.0, "Great. We're stuck in a metal box with a pitch deck.", I_V, 1.1, "angry"),
    (24.6, "Perfect time for my demo!", F_V, "excited"),
    (26.2, "Our product predicts elevator downtime before it happens.", F_V, "smug"),
    (29.6, "It's happening right now.", I_V, "deadpan"),
    (32.0, "Please do not panic. The doors are... considering it.", ELEV_V, 1.25, "deadpan"),
    (36.2, "I'm not panicking. I'm bored.", I_V, 1.25, "deadpan"),
    (38.9, "How much do you need?", I_V, "curious"),
    (40.3, "Two million. Seed round. For AI that predicts elevator downtime!", F_V, "nervous"),
    (44.3, "For an elevator app.", I_V, "smug"),
    (46.0, "It's a platform! Elevators, escalators, moving walkways...", F_V, "excited"),
    (49.2, "Stairs are the competition.", I_V, "smug"),
    (51.0, "We don't talk about stairs.", F_V, "whisper"),
    (53.0, "Twelfth floor. Please hold.", ELEV_V, 1.2, "deadpan"),
    (55.3, "You know what? I'll invest.", I_V, "smug"),
    (58.0, "Really?!", F_V, "shock"),
    (58.7, "On one condition.", I_V, "smug"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
