"""Cartoon 01 - The Robot Barista: a robot makes coffee. It goes about as well as you'd expect."""

import math
import random

from cartoon_lib import Buddy, W, H, bubble, burst, caption, cloud, dust, ground, hop, pop, sparkles, sun, wobble

TITLE = "The Robot Barista"

ROBOT = Buddy("#9aa5b1", r=62)
CUSTOMER = Buddy("#ff8c2a", r=58)


def machine(p, x, y, t, shake=0.0, steam=0.0, gauge=0.0):
    ox = wobble(t, 7 * shake, 5)
    oy = wobble(t + 0.3, 4 * shake, 6)
    # body
    p.rect((x - 90 + ox, y - 210 + oy, x + 90 + ox, y + oy), fill="#c9ced6", outline="#222", radius=16, width=4)
    # top hopper
    p.rect((x - 40 + ox, y - 250 + oy, x + 40 + ox, y - 210 + oy), fill="#8d99a6", outline="#222", radius=8, width=4)
    # spout
    p.rect((x - 12 + ox, y - 150 + oy, x + 12 + ox, y - 120 + oy), fill="#555", outline="#222", width=3)
    # gauge with a spinning needle
    gx, gy = x + 52 + ox, y - 175 + oy
    p.circle(gx, gy, 22, fill="#fff7e0", outline="#222", width=3)
    a = gauge * math.tau * 3 - math.pi / 2
    p.line([(gx, gy), (gx + math.cos(a) * 15, gy + math.sin(a) * 15)], fill="#d63031", width=4)
    # button
    lit = "#ff5e5e" if shake > 0.4 else "#7bd67b"
    p.circle(x - 52 + ox, y - 175 + oy, 12, fill=lit, outline="#222", width=3)
    # cup
    p.rect((x - 34, y - 118, x + 34, y - 40), fill="#ffffff", outline="#222", radius=6, width=4)
    # coffee level
    lvl = min(0.75, steam * 0.75)
    if lvl > 0.02:
        p.rect((x - 28, y - 48 - lvl * 62, x + 28, y - 48), fill="#6f4e37")
    # steam puffs
    for i in range(3):
        sy = y - 260 - ((t * 90 + i * 40) % 90)
        sx = x + math.sin(t * 3 + i * 2) * 16 + (i - 1) * 14
        p.circle(sx, sy, 8 + i * 2, fill="#ffffff")


def splat(p, x, y, t, seed=3):
    rnd = random.Random(seed)
    for i in range(14):
        a = rnd.random() * math.tau
        r = (18 + rnd.random() * 70) * min(1.0, t * 2)
        p.circle(x + math.cos(a) * r, y + math.sin(a) * r * 0.7, 8 + rnd.random() * 16, fill="#6f4e37")


def s1(p, t, dur):
    p.bg("#9ad0f5")
    sun(p, 1120, 110, t=t)
    cloud(p, 220, 130, 1.1, t)
    cloud(p, 760, 90, 0.8, t + 1.5)
    ground(p, 570)
    k = pop(t, 3)
    p.text((W / 2, 130 - (1 - k) * 30), "THE ROBOT BARISTA", size=62, fill="#2b2b2b", stroke=9, stroke_fill="#ffffff")
    machine(p, 900, 570, t, steam=0.2)
    CUSTOMER.draw(p, 330, 480 + hop(t, 8), t, mood="happy", arm_up=0.4)
    bubble(p, "One coffee, please!", 380, 350, size=30)


def s2(p, t, dur):
    p.bg("#c9e7f7")
    ground(p, 570, "#8fd06a")
    machine(p, 640, 570, t, shake=0.15 + min(0.4, t / 30), steam=min(1.0, t / 5), gauge=t / 6)
    ROBOT.draw(p, 300, 500 + hop(t, 6), t, mood="happy", arm_up=0.7)
    bubble(p, "Easy-peasy!", 330, 330, size=30)
    if t > 4:
        sparkles(p, 640, 380, t, n=5)


def s3(p, t, dur):
    p.bg("#ffd8a8")
    ground(p, 570, "#e8b04b")
    shake = min(1.0, t / 3)
    machine(p, 800, 570, t, shake=shake, steam=1.0, gauge=1 + t / 2)
    ROBOT.draw(p, 330, 510 + wobble(t, 8, 9), t, mood="scream", squash=1 - 0.1 * math.sin(t * 9))
    bubble(p, "Uh oh...", 380, 330, size=32)
    for i in range(4):
        p.text((760 + wobble(t * (1 + i), 24, 2), 180 + i * 58), "zap", size=26, fill="#e64980")
    if t > 6:
        burst(p, 800, 330, "BZZT!", t=t)


def s4(p, t, dur):
    p.bg("#ffe3ec")
    ground(p, 570, "#f0a0b8")
    k = min(1.0, t / 1.6)
    if k >= 1.0:
        k = 1.0
    splat(p, 800, 430, t, seed=5)
    burst(p, 800, 330, "KA-BLOOEY!", t=t, size=44)
    ROBOT.draw(p, 300, 520, t, mood="o", squash=0.85)
    dust(p, 800, 560, t, color="#a08060", n=7)
    caption(p, "The espresso machine has opinions.", size=30)


def s5(p, t, dur):
    p.bg("#d0f0c0")
    ground(p, 570, "#7ecb5a")
    # robot covered in coffee, offering a cup
    ROBOT.draw(p, 420, 500 + hop(t, 5), t, mood="smirk", arm_up=0.9)
    splat(p, 400, 430, min(t, 1.2), seed=9)
    p.rect((520, 470, 570, 540), fill="#ffffff", outline="#222", radius=6, width=4)
    p.rect((524, 486, 566, 536), fill="#6f4e37")
    CUSTOMER.draw(p, 900, 480 + hop(t + 0.5, 8), t, mood="happy", arm_up=0.5)
    bubble(p, "For you!", 430, 300, size=30)
    bubble(p, "Ooh, thanks!", 930, 300, size=28)


def s6(p, t, dur):
    p.bg("#e9d8fd")
    ground(p, 570, "#b794f4")
    CUSTOMER.draw(p, 640, 470 + wobble(t, 4, 8), t, mood="o" if t < 4 else "scream", squash=1 - 0.12 * abs(math.sin(t * 6)))
    if t > 3:
        for i in range(6):
            p.line([(600 + i * 16, 330), (590 + i * 18, 380)], fill="#d63031", width=4)
    if t > 5:
        burst(p, 640, 300, "SPICY!", t=t, size=34)
    caption(p, "Same time tomorrow?", size=32)
    ROBOT.draw(p, 250, 520, t, mood="happy", arm_up=0.3)


SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
LINES = [
    (2.0, "One coffee, please!", "am_puck"),
    (12.0, "Easy-peasy!", "am_onyx"),
    (21.5, "Uh oh...", "am_onyx"),
    (33.0, "Kablooey!", "am_onyx", 1.25),
    (42.0, "For you!", "am_onyx"),
    (45.0, "Ooh, thanks!", "am_puck"),
    (55.0, "Spicy!", "am_puck", 1.2),
    (57.0, "Same time tomorrow?", "am_onyx"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
