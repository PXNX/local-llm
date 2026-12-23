"""Cartoon 14 - Monday.exe: an office worker vs his alarm clock and coffee machine.

A freeonis-style vertical short: flat 2D, thick outlines, big faces,
snappy dialogue. Logical 720x1280, rendered 1080x1920.
"""

import math

from cartoon_lib import H, W, clamp01, ease, mix, pop, wobble
from freeonis_lib import (
    BLUE, GREEN, INK, PURPLE, RED, YELLOW,
    Humanoid, card, closeup, face, impact_text, lower_third, shock_marks,
    speed_lines, studio_bg, subtitle, sweat, talk_at, wall_bg,
)

TITLE = "Monday.exe"

KEVIN = Humanoid(shirt=BLUE, hair="#3d2b1f", hair_style="short", pants="#33415c", r=52)

WORKER_V = "supertonic:M5"
CLOCK_V = "kokoro:am_onyx"
MACHINE_V = "supertonic:F3"


# ---------------------------------------------------------------- characters
def worker(p, x, y, t, **kw):
    """The office worker, with his little red tie."""
    KEVIN.draw(p, x, y, t, **kw)
    ty = y - KEVIN.r * 4.15
    p.poly([(x - 9, ty), (x + 9, ty), (x + 3, ty + 30), (x, ty + 40), (x - 3, ty + 30)], fill=RED, outline=INK, width=2)


def alarm_clock(p, x, y, t, mood="idle", talk=0.0, look=(0.0, 0.0), ring=0.0, r=64, time_str="6:00"):
    """A round alarm clock with a face. (x, y) = where it stands."""
    x += math.sin(t * 42) * ring * r * 0.06
    p.ellipse((x - r * 0.8, y - 10, x + r * 0.8, y + 12), fill="#00000022")
    # feet
    for side in (-1, 1):
        p.line([(x + side * r * 0.45, y - r * 0.18), (x + side * r * 0.6, y - 2)], fill=INK, width=max(4, r * 0.08))
        p.ellipse((x + side * r * 0.6 - r * 0.16, y - r * 0.06, x + side * r * 0.6 + r * 0.16, y + r * 0.14), fill=INK)
    # bells + hammer
    for side in (-1, 1):
        p.circle(x + side * r * 0.66, y - r * 1.98, r * 0.3, fill=YELLOW, outline=INK, width=max(3, r * 0.05))
    p.line([(x - r * 0.3, y - r * 2.02), (x + r * 0.3, y - r * 2.02)], fill=INK, width=max(4, r * 0.07))
    p.circle(x, y - r * 2.14, r * 0.08, fill=INK)
    # body
    p.circle(x, y - r, r, fill="#ffffff", outline=INK, width=max(3, r * 0.05))
    p.circle(x, y - r, r * 0.86, fill="#fff3d6", outline=INK, width=max(2, r * 0.03))
    # tick marks
    for i in range(12):
        a = i / 12 * math.tau
        p.line(
            [(x + math.cos(a) * r * 0.72, y - r + math.sin(a) * r * 0.72),
             (x + math.cos(a) * r * 0.8, y - r + math.sin(a) * r * 0.8)],
            fill=INK, width=max(2, r * 0.025),
        )
    # digital window
    p.rect((x - r * 0.44, y - r * 0.52, x + r * 0.44, y - r * 0.2), fill="#2a1a1a", outline=INK, width=max(2, r * 0.03), radius=r * 0.06)
    p.text((x, y - r * 0.36), time_str, size=r * 0.26, fill="#ff6b5a")
    # the face
    face(p, x, y - r * 1.08, r * 0.62, t, mood=mood, talk=talk, look=look)
    # alarm rings
    if ring > 0:
        for i in range(3):
            k = 0.6 + 0.4 * math.sin(t * 22 + i * 1.7)
            rr = r * (1.18 + 0.14 * i) * (1 + 0.04 * k)
            a0 = 205 + i * 38
            p.arc((x - rr, y - r - rr, x + rr, y - r + rr), a0, a0 + 26, fill=YELLOW, width=max(3, r * 0.045))


def coffee_machine(p, x, y, t, mood="deadpan", talk=0.0, look=(0.0, 0.0), r=48, steam=0.0, mug_on=True, brew=0.0):
    """A boxy espresso machine with a face and a mug. (x, y) = where it stands."""
    w, hgt = r * 4.4, r * 6.2
    p.ellipse((x - w * 0.45, y - 10, x + w * 0.45, y + 12), fill="#00000022")
    # body
    p.rect((x - w / 2, y - hgt, x + w / 2, y), fill="#e8eef2", outline=INK, width=max(3, r * 0.12), radius=r * 0.4)
    # top lid + bean hopper
    p.rect((x - w / 2 - 8, y - hgt - 16, x + w / 2 + 8, y - hgt + 10), fill="#cfd8dd", outline=INK, width=max(3, r * 0.1), radius=r * 0.16)
    p.rect((x - w * 0.22, y - hgt - 52, x + w * 0.22, y - hgt - 14), fill="#6b4b2f", outline=INK, width=max(2, r * 0.08), radius=r * 0.12)
    # display
    p.rect((x - w * 0.32, y - hgt + 22, x + w * 0.32, y - hgt + 62), fill="#20303a", outline=INK, width=max(2, r * 0.08), radius=r * 0.12)
    p.text((x, y - hgt + 42), "HOT" if brew > 0 else "BREW", size=r * 0.26, fill="#7ce0a0")
    # face
    face(p, x, y - hgt * 0.5, r * 0.94, t, mood=mood, talk=talk, look=look)
    # buttons
    for i, c in enumerate((RED, YELLOW, GREEN)):
        p.circle(x - w * 0.34, y - hgt * 0.36 + i * r * 0.42, r * 0.09, fill=c, outline=INK, width=3)
    # spout
    p.rect((x + w * 0.1, y - hgt * 0.34, x + w * 0.3, y - hgt * 0.26), fill="#9aa5b1", outline=INK, width=max(2, r * 0.08), radius=r * 0.08)
    # drip tray
    p.rect((x - w * 0.4, y - 30, x + w * 0.4, y), fill="#cfd8dd", outline=INK, width=max(3, r * 0.1), radius=r * 0.16)
    # mug
    if mug_on:
        mx, my = x + w * 0.2, y - 30
        p.rect((mx - r * 0.42, my - r * 0.95, mx + r * 0.42, my), fill="#ffffff", outline=INK, width=max(2, r * 0.08), radius=r * 0.12)
        p.arc((mx + r * 0.38, my - r * 0.8, mx + r * 1.0, my - r * 0.2), 270, 90, fill=INK, width=max(3, r * 0.1))
        p.ellipse((mx - r * 0.32, my - r * 1.0, mx + r * 0.32, my - r * 0.86), fill="#6b3e1e")
        if brew > 0:
            p.line([(mx, my - r * 1.0), (mx, my - r * 1.35)], fill="#6b3e1e", width=max(2, r * 0.08))
    # steam
    if steam > 0:
        for i in range(3):
            sx = x + w * 0.2 + (i - 1) * r * 0.3
            yy = y - r * 1.5 - ((t * 70 + i * 24) % 60)
            p.line([(sx + math.sin(t * 3 + i) * 6, yy), (sx + math.sin(t * 3 + i + 1) * 9, yy - 24)], fill="#ffffff", width=max(3, r * 0.1))


def mug(p, x, y, t, steam=True):
    p.rect((x - 40, y - 80, x + 40, y), fill="#ffffff", outline=INK, width=4, radius=8)
    p.arc((x + 36, y - 60, x + 74, y - 20), 270, 90, fill=INK, width=6)
    p.ellipse((x - 32, y - 84, x + 32, y - 72), fill="#6b3e1e")
    if steam:
        for i in range(2):
            sx = x - 14 + i * 26
            yy = y - 92 - (t * 40 + i * 18) % 34
            p.line([(sx, yy), (sx + math.sin(t * 4 + i) * 8, yy - 22)], fill="#ffffff", width=5)


# ---------------------------------------------------------------- sets
def window(p):
    p.rect((420, 160, 660, 420), fill="#a8cdeb", outline=INK, width=5, radius=8)
    p.circle(600, 350, 34, fill=YELLOW, outline=INK, width=3)
    p.line([(540, 160), (540, 420)], fill=INK, width=4)
    p.line([(420, 290), (660, 290)], fill=INK, width=4)


def bedroom_bg(p):
    p.bg("#cfd8ea")
    p.rect((0, 1050, W, H), fill="#b98b5e")
    p.line([(0, 1050), (W, 1050)], fill=INK, width=4)
    window(p)


def bed_back(p):
    p.rect((60, 640, 110, 1090), fill="#8a5a3b", outline=INK, width=5, radius=8)
    p.rect((100, 950, 470, 1030), fill="#ffffff", outline=INK, width=5, radius=12)
    p.ellipse((95, 760, 275, 870), fill="#ffffff", outline=INK, width=4)


def blanket(p):
    p.rect((110, 880, 470, 1045), fill=RED, outline=INK, width=5, radius=20)
    p.rect((110, 880, 470, 922), fill="#ffffff", outline=INK, width=4, radius=10)


def bed_front(p):
    p.rect((80, 1020, 470, 1100), fill="#6b4b2f", outline=INK, width=5, radius=8)


def nightstand(p, x, y):
    p.rect((x, y - 170, x + 140, y), fill="#a9714b", outline=INK, width=5, radius=8)
    p.rect((x + 14, y - 140, x + 126, y - 84), fill="#8a5a3b", outline=INK, width=3, radius=6)
    p.circle(x + 70, y - 112, 7, fill=YELLOW, outline=INK, width=2)
    for dx in (10, 116):
        p.rect((x + dx, y, x + dx + 14, y + 24), fill="#6b4b2f", outline=INK, width=3)


def kitchen_bg(p, t):
    wall_bg(p, t, color="#ffe9c7", floor="#d9b98c", poster=GREEN)
    p.rect((40, 150, 300, 330), fill="#f2b56b", outline=INK, width=5, radius=10)
    p.line([(170, 150), (170, 330)], fill=INK, width=4)
    p.circle(140, 240, 8, fill=INK)
    p.circle(200, 240, 8, fill=INK)


def counter(p):
    p.rect((360, 1000, W, H), fill="#c98f52", outline=INK, width=5)
    p.rect((350, 980, W, 1010), fill="#e0cba8", outline=INK, width=5, radius=6)


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "MONDAY.EXE", "an office worker vs. his appliances", t, bg=YELLOW)
    alarm_clock(p, 150, 1200, t, mood="smug", r=62, time_str="MON", ring=0.5)
    mug(p, 560, 1200, t)


def s1(p, t, dur):
    bedroom_bg(p)
    bed_back(p)
    worker(p, 205, 1090, t, mood="sad", talk=talk_at(t, 1.6, 3.6), look=(0.2, 0.3))
    blanket(p)
    bed_front(p)
    nightstand(p, 555, 1090)
    alarm_clock(p, 625, 920, t, mood="angry", ring=1.0, r=64, time_str="6:00", talk=talk_at(t, 4.4, 6.6))
    subtitle(p, "Five more minutes...", t, 1.6, 3.7)
    subtitle(p, "Rise and shine, Kevin!", t, 4.4, 6.6)


def s2(p, t, dur):
    p.bg("#3a2b4d")
    for i in range(7):
        rr = 300 + i * 46 + math.sin(t * 5 + i) * 8
        p.arc((W / 2 - rr, 830 - rr, W / 2 + rr, 830 + rr), 205, 335, fill=mix(PURPLE, YELLOW, i / 7), width=6)
    alarm_clock(p, W / 2, 1210, t, mood="smug", ring=1.0, r=380, time_str="6:40",
                talk=max(talk_at(t, 0.8, 2.8), talk_at(t, 3.2, 5.6)))
    subtitle(p, "Five more minutes?", t, 0.8, 2.8)
    subtitle(p, "You said that forty minutes ago.", t, 3.2, 5.6)


def s3(p, t, dur):
    bedroom_bg(p)
    bed_back(p)
    blanket(p)
    bed_front(p)
    nightstand(p, 500, 1090)
    hit = ease(clamp01((t - 1.2) / 0.6))
    cx = 560 + math.sin(hit * math.pi) * 70 + wobble(t, 3, 4)
    cy = 920 - math.sin(hit * math.pi) * 70
    alarm_clock(p, cx, cy, t, mood="shock" if t < 1.9 else "smug", r=64, time_str="6:41" if t > 1.2 else "6:09",
                talk=talk_at(t, 3.2, 6.2), ring=1.0 if t < 1.2 else 0.0)
    worker(p, 240, 1090, t, mood="angry", talk=talk_at(t, 0.9, 2.1), arm_r=1.0 if t < 1.4 else 0.15)
    if t < 1.5:
        p.line([(330, 905), (470, 860)], fill="#ffffff", width=6)
    impact_text(p, "BONK!", 430, 820, t - 1.2, color=YELLOW, size=64)
    subtitle(p, "Snooze!", t, 0.9, 2.1)
    subtitle(p, "You can't snooze Monday.", t, 3.2, 6.2)


def s4(p, t, dur):
    kitchen_bg(p, t)
    counter(p)
    coffee_machine(p, 545, 995, t, mood="deadpan", talk=talk_at(t, 2.9, 6.4), r=48)
    worker(p, 190, 1050, t, mood="angry", talk=talk_at(t, 0.9, 2.4), arm_r=1.0 if t < 2.8 else 0.2)
    subtitle(p, "Coffee. Now.", t, 0.9, 2.4)
    subtitle(p, "Please confirm you read the terms.", t, 2.9, 6.4)


def s5(p, t, dur):
    studio_bg(p, t)
    alarm_clock(p, 280, 1024, t, mood="smug", r=95, time_str="7:15",
                talk=max(talk_at(t, 0.9, 3.2), talk_at(t, 3.5, 5.0)))
    worker(p, 640, 1050, t, mood="deadpan", talk=talk_at(t, 5.3, 6.6), look=(-0.6, 0))
    lower_third(p, "THE ALARM CLOCK", "YOUR UNPAID MANAGER", t, accent=RED)
    subtitle(p, "I'm not just an alarm clock.", t, 0.9, 3.2, y=680)
    subtitle(p, "I'm your manager.", t, 3.5, 5.0, y=680)
    subtitle(p, "That's worse.", t, 5.3, 6.6, y=680)


def s6(p, t, dur):
    p.bg("#ffd8a8")
    speed_lines(p, W / 2, H * 0.42, t, n=34, color="#ffffff", r_in=280)
    closeup(p, W / 2, H * 0.42, 250, t, mood="panic", talk=talk_at(t, 0.9, 4.0), hair="#3d2b1f")
    shock_marks(p, W / 2, H * 0.42, t, r=250, color=YELLOW)
    sweat(p, W * 0.16, H * 0.3, t)
    sweat(p, W * 0.85, H * 0.34, t)
    subtitle(p, "The meeting is in ten minutes?!", t, 0.9, 4.0)
    subtitle(p, "Tick tock.", t, 4.5, 6.0)


def s7(p, t, dur):
    kitchen_bg(p, t)
    counter(p)
    coffee_machine(p, 545, 995, t, mood="smug", talk=talk_at(t, 0.9, 3.0), r=48, steam=1.0)
    worker(p, 210, 1050, t, mood="shock", talk=talk_at(t, 3.1, 4.6), arm_r=0.9, look=(0.5, 0))
    impact_text(p, "DECAF!", W / 2, 430, t - 3.4, color=RED, size=84)
    subtitle(p, "Here's your decaf.", t, 0.9, 3.0)
    subtitle(p, "DECAF?!", t, 3.1, 4.6)


def s8(p, t, dur):
    kitchen_bg(p, t)
    counter(p)
    coffee_machine(p, 450, 995, t, mood="deadpan", r=40)
    alarm_clock(p, 650, 995, t, mood="angry", ring=0.6, r=54, time_str="9:59", talk=talk_at(t, 0.9, 2.4))
    for i in range(4):
        yy = 780 + i * 70
        p.line([(10, yy), (170 + i * 15, yy)], fill="#ffffff", width=5)
    worker(p, 270, 1050, t, mood="panic", talk=talk_at(t, 2.7, 5.2), arm_l=1.0, arm_r=0.6, look=(0.6, 0))
    subtitle(p, "You're late.", t, 0.9, 2.4)
    subtitle(p, "I'm not late - I'm caffeinated!", t, 2.7, 5.2)


def s9(p, t, dur):
    wall_bg(p, color="#dfe6ee", floor="#b9c2cf", poster=None)
    worker(p, 360, 1160, t, mood="sad", look=(0.0, 0.5))
    p.rect((120, 910, 600, 1180), fill="#8a5a3b", outline=INK, width=5, radius=10)
    p.rect((100, 890, 620, 922), fill="#a9714b", outline=INK, width=5, radius=8)
    alarm_clock(p, 170, 885, t, mood="smug", r=48, time_str="MON", talk=talk_at(t, 3.4, 4.8))
    coffee_machine(p, 545, 885, t, mood="deadpan", r=34, mug_on=False, talk=talk_at(t, 0.9, 3.0))
    for i in range(3):
        k = clamp01((t - 0.8 - i * 0.5) / 0.8)
        if k > 0:
            p.text((430 + i * 26, 760 - i * 34 - t * 6), "Z", size=30 + i * 10, fill=INK)
    impact_text(p, "THE END", W / 2, 300, t - 3.4, color=YELLOW)
    subtitle(p, "Same time tomorrow?", t, 0.9, 3.0)


SCENES = [
    (3.0, s0),   # 0.0
    (7.0, s1),   # 3.0
    (6.0, s2),   # 10.0
    (6.5, s3),   # 16.0
    (7.0, s4),   # 22.5
    (7.0, s5),   # 29.5
    (7.0, s6),   # 36.5
    (6.0, s7),   # 43.5
    (5.5, s8),   # 49.5
    (5.0, s9),   # 55.0
]

# (global seconds, line, voice[, speed][, emotion])
LINES = [
    (4.6, "Five more minutes...", WORKER_V, "sad"),
    (7.4, "Rise and shine, Kevin!", CLOCK_V, "happy"),
    (10.8, "Five more minutes?", CLOCK_V, "deadpan"),
    (13.2, "You said that forty minutes ago.", CLOCK_V, 1.05, "deadpan"),
    (16.9, "Snooze!", WORKER_V, "sad"),
    (19.2, "You can't snooze Monday.", CLOCK_V, "deadpan"),
    (23.4, "Coffee. Now.", WORKER_V, "angry"),
    (25.4, "Please confirm you read the terms.", MACHINE_V, "deadpan"),
    (30.4, "I'm not just an alarm clock.", CLOCK_V, "sad"),
    (33.0, "I'm your manager.", CLOCK_V, "smug"),
    (34.8, "That's worse.", WORKER_V, "deadpan"),
    (37.4, "The meeting is in ten minutes?!", WORKER_V, 1.1, "shock"),
    (41.0, "Tick tock.", CLOCK_V, "smug"),
    (44.4, "Here's your decaf.", MACHINE_V, "happy"),
    (46.6, "DECAF?!", WORKER_V, 1.1, "shock"),
    (50.4, "You're late.", CLOCK_V, "deadpan"),
    (52.2, "I'm not late - I'm caffeinated!", WORKER_V, 1.05, "excited"),
    (55.9, "Same time tomorrow?", MACHINE_V, "happy"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
