"""Cartoon 19 - Robot Barista: an espresso robot judges every customer.

Landscape short: flat 2D, thick outlines, expressive faces, conversational
dialogue with emotion tags on every line, 1280x720 logical.

The acting follows the spoken audio: `python cartoon_audio.py cartoon_19.py
--prepare` speaks the lines first, then the render lip-syncs and switches
expressions per line (see acting.py).
"""

import math

from acting import Acting
from cartoon_lib import H, W, clamp01, ease, mix, pop, wobble
from freeonis_lib import (
    BLUE, GREEN, INK, ORANGE, PINK, PURPLE, RED, SKY, YELLOW,
    Humanoid, card, face, impact_text, lower_third, shock_marks,
    speed_lines, subtitle, sweat, wall_bg,
)

TITLE = "Robot Barista"

INTERN = Humanoid(skin="#f2c9a0", shirt=BLUE, hair="#241a12", hair_style="short", pants="#333", r=48, hat="beanie")
CUSTOMER = Humanoid(skin="#8d5524", shirt=PINK, hair="#e0a800", hair_style="mohawk", pants="#2f3b52", glasses=True, r=44)
EXTRA = Humanoid(skin="#c68642", shirt=PURPLE, hair="#1b1b1b", hair_style="ponytail", pants="#33415c", r=38, hat="cap")

INTERN_V = "kokoro:am_puck"
ROBOT_V = "supertonic:M3"
CUSTOMER_V = "sapi:Microsoft Zira Desktop"

ACT = Acting(__file__)

COUNTER_Y = H * 0.58
FEET = H * 0.955
BOT_X = W * 0.67
INTERN_X = W * 0.20
CUST_X = W * 0.84


# ---------------------------------------------------------------- props
def cafe(p, t=0.0, tone="#f6ead8"):
    p.bg(tone)
    p.rect((0, H * 0.78, W, H), fill="#c98f5a")
    p.line([(0, H * 0.78), (W, H * 0.78)], fill=INK, width=4)
    # menu board
    p.rect((40, 36, 420, 246), fill="#1b2a4a", outline=INK, width=5, radius=10)
    p.text((230, 76), "MENU", size=40, fill="#ffffff")
    p.text((230, 126), "ESPRESSO", size=26, fill=YELLOW)
    p.text((230, 166), "LATTE", size=26, fill=YELLOW)
    p.text((230, 206), "JUDGEMENT", size=26, fill=RED)
    # hanging lamps
    for lx in (560, 800, 1060):
        p.line([(lx, 0), (lx, 74)], fill=INK, width=4)
        p.poly([(lx - 34, 74), (lx + 34, 74), (lx + 20, 112), (lx - 20, 112)], fill=YELLOW, outline=INK, width=4)
    # shelf of cups
    p.rect((520, 210, 780, 224), fill="#a9714b", outline=INK, width=4)
    for i in range(4):
        p.rect((540 + i * 58, 172, 584 + i * 58, 208), fill="#ffffff", outline=INK, width=3, radius=6)


def counter(p, t=0.0):
    cy = COUNTER_Y
    p.rect((0, cy, W, cy + 38), fill="#e0cba8", outline=INK, width=5)
    p.rect((0, cy + 38, W, H * 0.86), fill="#a9714b", outline=INK, width=5)
    for i in range(7):
        p.line([(i * 210, cy + 38), (i * 210, H * 0.86)], fill=INK, width=2)
    p.line([(0, cy + 120), (W, cy + 120)], fill=INK, width=2)
    # tip jar
    p.rect((70, cy - 54, 140, cy + 6), fill="#dff2f7", outline=INK, width=4, radius=10)
    p.text((105, cy - 22), "TIPS", size=18, fill=INK)


def barista_bot(p, x, y, t, mood="idle", talk=0.0, look=(0.0, 0.0), sync=False, r=50, pour=0.0):
    """An espresso robot with a face screen. (x, y) = its base on the counter."""
    w, hgt = r * 3.6, r * 4.6
    top = y - hgt
    p.ellipse((x - w * 0.5, y - 8, x + w * 0.5, y + 10), fill="#00000022")
    # body
    p.rect((x - w / 2, top, x + w / 2, y - 8), fill="#dde5ea", outline=INK, width=6, radius=r * 0.4)
    # pressure gauge
    p.circle(x - w * 0.28, top + hgt * 0.30, r * 0.30, fill="#ffffff", outline=INK, width=4)
    p.line([(x - w * 0.28, top + hgt * 0.30), (x - w * 0.28 + r * 0.2, top + hgt * 0.30 - r * 0.15)], fill=RED, width=4)
    # group head + portafilter
    p.rect((x - r * 0.62, y - hgt * 0.40, x + r * 0.62, y - hgt * 0.32), fill="#9aa5b1", outline=INK, width=4, radius=6)
    p.rect((x - r * 0.58, y - hgt * 0.26, x + r * 0.02, y - hgt * 0.21), fill="#6b4b2f", outline=INK, width=3, radius=4)
    p.line([(x - r * 0.4, y - hgt * 0.33), (x - r * 0.4, y - hgt * 0.25)], fill=INK, width=6)
    # steam wand
    p.line([(x + w * 0.36, top + hgt * 0.52), (x + w * 0.36 + r * 0.5, top + hgt * 0.52 + r * 0.5)], fill="#9aa5b1", width=8)
    # arms
    for side in (-1, 1):
        sx, sy = x + side * w / 2, top + hgt * 0.46
        hx = sx + side * r * 0.9
        hy = sy + r * 1.1
        p.line([(sx, sy), (hx, hy)], fill="#9aa5b1", width=12)
        p.circle(hx, hy, r * 0.22, fill="#dde5ea", outline=INK, width=4)
    # head
    hw, hh = r * 1.65, r * 1.05
    hc = top - hh
    p.line([(x, hc - hh), (x, hc - hh - r * 0.8)], fill=INK, width=5)
    p.circle(x, hc - hh - r * 0.9, r * 0.16, fill="#6b4b2f", outline=INK, width=3)
    p.rect((x - hw, hc - hh, x + hw, hc + hh), fill="#cfe8dd", outline=INK, width=6, radius=r * 0.5)
    face(p, x, hc, r * 0.85, t, mood=mood, talk=talk, look=look, sync=sync)
    if pour > 0:
        for i in range(2):
            sx = x + w * 0.36 + r * 0.5 + (i - 0.5) * 12
            yy = top + hgt * 0.52 + r * 0.5 - ((t * 90 + i * 22) % 50)
            p.line([(sx, yy), (sx + math.sin(t * 5 + i) * 6, yy - 18)], fill="#ffffff", width=4)


def cup(p, x, y, t, steam=0.0):
    """A takeaway cup standing on (x, y)."""
    p.rect((x - 34, y - 62, x + 34, y), fill="#ffffff", outline=INK, width=4, radius=8)
    p.rect((x - 38, y - 74, x + 38, y - 56), fill="#f2e6d0", outline=INK, width=4, radius=6)
    p.ellipse((x - 28, y - 78, x + 28, y - 66), fill="#6b3e1e", outline=INK, width=2)
    p.rect((x - 22, y - 36, x + 22, y - 14), fill=ORANGE, radius=4)
    p.text((x, y - 25), "HOT", size=14, fill="#ffffff")
    if steam:
        for i in range(2):
            sx = x - 10 + i * 20
            yy = y - 86 - ((t * 50 + i * 20) % 40)
            p.line([(sx, yy), (sx + math.sin(t * 4 + i) * 7, yy - 20)], fill="#ffffff", width=4)


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "ROBOT BARISTA", "it brews. it judges.", t, bg=SKY, fg=INK, accent=RED)
    cup(p, W * 0.5, H * 0.78, t, steam=1.0)


def s1(p, t, dur):
    cafe(p, t)
    barista_bot(p, BOT_X, COUNTER_Y, t, **ACT.face(t, ROBOT_V))
    counter(p, t)
    k = ease(t / 1.0)
    INTERN.draw(p, INTERN_X - 120 * (1 - k), FEET, t, **ACT.face(t, INTERN_V), arm_r=0.3)
    subtitle(p, "Uh, hi. I'd like a coffee, please. Nothing fancy.", t, 0.6, 3.7)
    subtitle(p, "Welcome to Unit Three Thousand. Your posture is inadequate.", t, 4.0, 7.0)


def s2(p, t, dur):
    cafe(p, t, tone="#f8ead2")
    barista_bot(p, BOT_X, COUNTER_Y, t, **ACT.face(t, ROBOT_V))
    counter(p, t)
    cup(p, W * 0.45, COUNTER_Y + 2, t)
    INTERN.draw(p, INTERN_X, FEET, t, **ACT.face(t, INTERN_V), arm_r=0.6)
    subtitle(p, "One espresso, please. Medium. No, large. Sorry.", t, 0.8, 3.9)
    subtitle(p, "One espresso, for the man who will spill it.", t, 4.2, 6.9)


def s3(p, t, dur):
    p.bg("#ffd8a8")
    speed_lines(p, W / 2, H * 0.42, t, color="#ffffff", n=28, r_in=300)
    hw, hh = 300, 200
    p.rect((W / 2 - hw, H * 0.42 - hh, W / 2 + hw, H * 0.42 + hh), fill="#cfe8dd", outline=INK, width=8, radius=70)
    face(p, W / 2, H * 0.42, 220, t, **ACT.face(t, ROBOT_V))
    shock_marks(p, W / 2, H * 0.42, t, r=280, color=YELLOW)
    subtitle(p, "I read your soul. It is decaf. I am sorry.", t, 0.6, 3.7)
    subtitle(p, "That is not a thing! You can't read souls!", t, 4.0, 5.6)
    subtitle(p, "It is now.", t, 5.7, 6.9)


def s4(p, t, dur):
    cafe(p, t, tone="#ffe9f0")
    barista_bot(p, BOT_X, COUNTER_Y, t, **ACT.face(t, ROBOT_V))
    counter(p, t)
    INTERN.draw(p, INTERN_X, FEET, t, **ACT.face(t, INTERN_V), look=(0.3, 0))
    EXTRA.draw(p, W * 0.06, FEET, t, mood="deadpan", arm_l=0.3, look=(0.4, 0))
    k = ease(t / 0.8)
    CUSTOMER.draw(p, CUST_X + 80 * (1 - k), FEET, t, **ACT.face(t, CUSTOMER_V))
    subtitle(p, "Hi! One latte, please.", t, 0.6, 2.9)
    subtitle(p, "No you won't.", t, 3.0, 3.8)
    subtitle(p, "Excuse me?! Is this how you treat customers?!", t, 3.9, 6.6)


def s5(p, t, dur):
    cafe(p, t, tone="#e3f0ff")
    barista_bot(p, BOT_X, COUNTER_Y, t, **ACT.face(t, ROBOT_V), r=50)
    counter(p, t)
    INTERN.draw(p, INTERN_X, FEET, t, **ACT.face(t, INTERN_V), arm_r=0.9)
    sweat(p, INTERN_X + 60, H * 0.50, t)
    subtitle(p, "Can I get that iced? Actually no - warm? Room temperature?", t, 0.6, 3.6)
    subtitle(p, "Iced? In this economy?", t, 4.0, 5.7)
    subtitle(p, "I don't know what that means.", t, 6.2, 7.3)


def s6(p, t, dur):
    cafe(p, t, tone="#efe1f7")
    barista_bot(p, BOT_X, COUNTER_Y, t, **ACT.face(t, ROBOT_V))
    counter(p, t)
    INTERN.draw(p, INTERN_X, FEET, t, **ACT.face(t, INTERN_V), arm_l=0.5)
    lower_third(p, "UNIT-3000", "ESPRESSO JUDGE", t, accent=RED)
    subtitle(p, "Every order is a confession. What would you confess?", t, 0.6, 3.9, y=H - 250)
    subtitle(p, "Uh... a muffin? I would like a muffin.", t, 4.1, 6.3, y=H - 250)
    subtitle(p, "Bold.", t, 6.5, 7.4, y=H - 250)


def s7(p, t, dur):
    cafe(p, t, tone="#fff4d6")
    barista_bot(p, BOT_X, COUNTER_Y, t, **ACT.face(t, ROBOT_V))
    counter(p, t)
    INTERN.draw(p, INTERN_X, FEET, t, **ACT.face(t, INTERN_V), look=(0.4, 0))
    subtitle(p, "Okay, look. I'm just an intern. I don't even like coffee.", t, 0.4, 4.4)
    subtitle(p, "...Finally. Honesty. It only took six years.", t, 4.5, 7.5)


def s8(p, t, dur):
    cafe(p, t, tone="#dff2e4")
    barista_bot(p, BOT_X, COUNTER_Y, t, **ACT.face(t, ROBOT_V), pour=1.0)
    counter(p, t)
    INTERN.draw(p, W * 0.38, FEET, t, **ACT.face(t, INTERN_V), arm_r=0.8, look=(0.3, 0))
    cup(p, W * 0.58, COUNTER_Y + 2, t, steam=1.0)
    if t > 0.6:
        for i in range(7):
            k = i / 6
            px = (BOT_X - 20) + (W * 0.58 - (BOT_X - 20)) * k
            py = COUNTER_Y - 100 + 55 * k * k
            p.circle(px, py, 7 - 3 * k, fill="#6b3e1e")
    subtitle(p, "Here. First sip is free.", t, 1.0, 3.2)
    subtitle(p, "This is... hot chocolate? This is hot chocolate!", t, 3.3, 5.6)
    subtitle(p, "Do not ruin this.", t, 5.8, 7.0)
    if t > 5.5:
        impact_text(p, "THE END", W / 2, H * 0.20, t - 5.5, color=YELLOW)


SCENES = [
    (2.5, s0), (7.0, s1), (7.0, s2), (7.0, s3), (7.0, s4),
    (7.5, s5), (7.5, s6), (7.5, s7), (7.0, s8),
]

# (seconds, kind) - one-shot effects on top of the score, matching the action.
SFX = [
    (0.6, "pop"),          # the title card
    (2.6, "footstep"), (2.85, "footstep"), (3.1, "footstep"),
    (9.9, "pop"),          # the cup lands on the counter
    (17.6, "glitch"),      # the robot scans a soul
    (26.6, "thud"),        # "No you won't."
    (34.7, "whoosh"),      # steam wand
    (38.5, "ding"),        # the chyron
    (50.6, "magic"),       # honesty lands
    (58.5, "ding"),        # THE END
]

# (seconds, line, voice[, speed][, emotion]) - global time = scene start + the
# subtitle window in that scene.
LINES = [
    (3.1, "Uh, hi. I'd like a coffee, please. Nothing fancy.", INTERN_V, "nervous"),
    (6.5, "Welcome to Unit Three Thousand. Your posture is inadequate.", ROBOT_V, 1.1, "deadpan"),
    (10.3, "One espresso, please. Medium. No, large. Sorry.", INTERN_V, 1.1, "nervous"),
    (13.7, "One espresso, for the man who will spill it.", ROBOT_V, 1.1, "smug"),
    (17.1, "I read your soul. It is decaf. I am sorry.", ROBOT_V, 1.1, "deadpan"),
    (20.5, "That is not a thing! You can't read souls!", INTERN_V, "shock"),
    (22.2, "It is now.", ROBOT_V, "smug"),
    (24.1, "Hi! One latte, please.", CUSTOMER_V, 1.3, "happy"),
    (26.5, "No you won't.", ROBOT_V, "deadpan"),
    (27.4, "Excuse me?! Is this how you treat customers?!", CUSTOMER_V, 1.3, "shock"),
    (31.1, "Can I get that iced? Actually no - warm? Room temperature?", INTERN_V, "nervous"),
    (34.5, "Iced? In this economy?", ROBOT_V, "angry"),
    (36.7, "I don't know what that means.", INTERN_V, "nervous"),
    (38.6, "Every order is a confession. What would you confess?", ROBOT_V, 1.05, "deadpan"),
    (42.1, "Uh... a muffin? I would like a muffin.", INTERN_V, "nervous"),
    (44.5, "Bold.", ROBOT_V, "smug"),
    (45.9, "Okay, look. I'm just an intern. I don't even like coffee.", INTERN_V, 1.1, "sad"),
    (50.0, "...Finally. Honesty. It only took six years.", ROBOT_V, 1.1, "shock"),
    (54.0, "Here. First sip is free.", ROBOT_V, "happy"),
    (56.3, "This is... hot chocolate? This is hot chocolate!", INTERN_V, 1.1, "curious"),
    (58.8, "Do not ruin this.", ROBOT_V, "deadpan"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
