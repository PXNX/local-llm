"""Cartoon 03 - The Toaster Incident: two aliens try to understand a toaster."""

import math

from cartoon_lib import Buddy, W, H, bubble, burst, caption, dust, ease, ease_out, hop, pop, sparkles, wobble

TITLE = "The Toaster Incident"

ALIEN_A = Buddy("#7bd67b", r=54, eyes=3)
ALIEN_B = Buddy("#b794f4", r=66, eyes=2)


def seg(t, a, b):
    if b <= a:
        return 1.0 if t >= b else 0.0
    return max(0.0, min(1.0, (t - a) / (b - a)))


def look_at(x, y, tx, ty, k=240.0):
    return (max(-1.0, min(1.0, (tx - x) / k)), max(-1.0, min(1.0, (ty - y) / k)))


def say(p, text, x, y, t, t0, t1=None, size=30):
    if t >= t0 and (t1 is None or t < t1):
        bubble(p, text, x, y, size=size)


def kitchen(p, t, wall="#fff0d8"):
    p.bg(wall)
    for i in range(3):
        p.line([(0, 130 + i * 100), (W, 130 + i * 100)], fill="#f5e0c0", width=3)
    p.rect((0, 560, W, H), fill="#c08a5a")
    p.line([(0, 560), (W, 560)], fill="#8a5a2b", width=5)
    p.rect((0, 560, W, 584), fill="#d8a878")
    p.circle(1150, 110, 44, fill="#ffffff", outline="#222", width=4)
    p.line([(1150, 110), (1150 + math.cos(t * 1.5) * 26, 110 + math.sin(t * 1.5) * 26)], fill="#222", width=4)
    p.line([(1150, 110), (1150, 92)], fill="#222", width=5)


def alien(p, buddy, x, y, t, mood="happy", squash=1.0, look=(0.0, 0.0), arm_up=0.0):
    buddy.draw(p, x, y, t, mood=mood, squash=squash, look=look, arm_up=arm_up)
    top = y - buddy.r * squash
    for side in (-1, 1):
        bx = x + side * buddy.r * 0.4
        tipx = bx + side * 16 + wobble(t, 5, 3 + side)
        tipy = top - 30 + wobble(t, 3, 2 + side)
        p.line([(bx, top + 8), (tipx, tipy)], fill="#222", width=4)
        p.circle(tipx, tipy, 7, fill="#ffe14d", outline="#222", width=2)


def toast_poly(x, y, w, h, ang, n=26):
    pts = []
    for i in range(n):
        a = i / n * math.tau
        ca, sa = math.cos(a), math.sin(a)
        ex = math.copysign(abs(ca) ** 0.5, ca) * w / 2
        ey = math.copysign(abs(sa) ** 0.5, sa) * h / 2
        pts.append((x + ex * math.cos(ang) - ey * math.sin(ang), y + ex * math.sin(ang) + ey * math.cos(ang)))
    return pts


def toast(p, x, y, t=0.0, s=1.0, ang=0.0, burnt=0.0, face=False, steam=0.0):
    w, h = 100 * s, 92 * s
    crust = "#6b4a2b" if burnt > 0.5 else "#e8b36b"
    inner = "#8a5a2b" if burnt > 0.5 else "#f7d9a0"
    p.poly(toast_poly(x, y, w, h, ang), fill=crust, outline="#5a3a1b", width=4)
    p.poly(toast_poly(x, y, w * 0.72, h * 0.7, ang), fill=inner)
    if burnt > 0.5:
        for i in range(5):
            a = i * 1.3 + 0.5
            p.circle(x + math.cos(a) * w * 0.28, y + math.sin(a) * h * 0.25, 4 + i % 3, fill="#3f2a18")
    if face:
        p.circle(x - 16 * s, y - 8 * s, 8 * s, fill="white", outline="#222", width=2)
        p.circle(x + 16 * s, y - 8 * s, 8 * s, fill="white", outline="#222", width=2)
        p.circle(x - 16 * s, y - 6 * s, 3 * s, fill="#222")
        p.circle(x + 16 * s, y - 6 * s, 3 * s, fill="#222")
        p.arc((x - 16 * s, y + 4 * s, x + 16 * s, y + 24 * s), 20, 160, fill="#222", width=4)
    if steam > 0:
        for i in range(2):
            sy = y - 50 * s - ((t * 70 + i * 30) % 60) * s
            p.circle(x + (i - 0.5) * 22 * s + math.sin(t * 4 + i) * 6, sy, 6 * s, fill="#ffffff")


def toaster(p, x, y, t=0.0, vibe=0.0, glow=0.0, lever=0.0, toast_up=0.0, s=1.0, burnt_up=0.0):
    ox = wobble(t, 6 * vibe, 14)
    oy = wobble(t + 0.2, 3 * vibe, 16)
    p.ellipse((x - 90 * s, y - 6, x + 90 * s, y + 18), fill="#00000033")
    if toast_up > 0:
        toast(p, x + ox, y - 108 * s - toast_up, t, s=0.9 * s, burnt=burnt_up, steam=glow)
    p.rect((x - 84 * s + ox, y - 110 * s + oy, x + 84 * s + ox, y + oy), fill="#d7dde5", outline="#222", radius=24 * s, width=4)
    p.rect((x - 70 * s + ox, y - 118 * s + oy, x + 70 * s + ox, y - 100 * s + oy), fill="#b9c2cc", outline="#222", radius=10 * s, width=3)
    for i in (-1, 1):
        sx = x + i * 34 * s + ox
        p.rect((sx - 26 * s, y - 118 * s + oy, sx + 26 * s, y - 106 * s + oy), fill="#3a3a3a", radius=6 * s)
        if glow > 0.2:
            p.line([(sx - 20 * s, y - 112 * s + oy), (sx + 20 * s, y - 112 * s + oy)], fill="#ff6b2a", width=4)
    p.rect((x + 84 * s + ox, y - 70 * s + oy + lever * 30 * s, x + 96 * s + ox, y - 30 * s + oy + lever * 30 * s), fill="#8d99a6", outline="#222", radius=4 * s, width=2)
    p.circle(x + 90 * s + ox, y - 74 * s + oy + lever * 30 * s, 10 * s, fill="#e64980", outline="#222", width=3)
    p.circle(x - 40 * s + ox, y - 40 * s + oy, 16 * s, fill="#fff7e0", outline="#222", width=3)
    p.line([(x - 40 * s + ox, y - 40 * s + oy), (x - 40 * s + ox + math.cos(t * (3 + 8 * vibe)) * 10 * s, y - 40 * s + oy + math.sin(t * (3 + 8 * vibe)) * 10 * s)], fill="#d63031", width=3)
    for i in (-1, 1):
        p.rect((x + i * 54 * s - 10 * s + ox, y + oy, x + i * 54 * s + 10 * s + ox, y + 12 * s + oy), fill="#8d99a6", outline="#222", width=2)
    if glow > 0.4:
        for i in range(3):
            sy = y - 140 * s - ((t * 80 + i * 36) % 80) * s
            sx = x + (i - 1) * 34 * s + math.sin(t * 3 + i * 2) * 10 * s
            p.circle(sx, sy, 7 * s, fill="#ffffff")


def clipboard(p, x, y, scribble=0.0):
    p.rect((x - 34, y - 44, x + 34, y + 44), fill="#a87850", outline="#222", radius=6, width=3)
    p.rect((x - 26, y - 36, x + 26, y + 34), fill="#ffffff", outline="#222", width=2)
    p.rect((x - 12, y - 50, x + 12, y - 38), fill="#8d99a6", outline="#222", radius=4, width=2)
    for i in range(4):
        if scribble > i / 4:
            p.line([(x - 18, y - 24 + i * 14), (x + 18 - i * 6, y - 24 + i * 14)], fill="#222", width=2)


def socket(p, x, y):
    p.rect((x - 34, y - 26, x + 34, y + 26), fill="#fff6e0", outline="#222", radius=8, width=3)
    p.circle(x - 10, y, 5, fill="#222")
    p.circle(x + 10, y, 5, fill="#222")


def plug(p, x, y):
    for i in (-1, 1):
        p.line([(x + i * 8, y - 12), (x + i * 8, y - 26)], fill="#8d99a6", width=5)
    p.rect((x - 18, y - 14, x + 18, y + 14), fill="#ffe14d", outline="#222", radius=5, width=3)
    p.line([(x, y + 14), (x, y + 24)], fill="#222", width=5)


# ------------------------------------------------------------------ scenes
def s1(p, t, dur):
    kitchen(p, t)
    toaster(p, 640, 560, t, s=0.9, vibe=0.03)
    ax = -100 + 350 * ease_out(seg(t, 0, 1.2))
    bx = 1380 - 350 * ease_out(seg(t, 0.3, 1.5))
    ay = 480 + hop(t, 6)
    by = 480 + hop(t + 0.5, 6)
    alien(p, ALIEN_A, ax, ay, t, look=look_at(ax, ay, 640, 460), arm_up=0.25)
    alien(p, ALIEN_B, bx, by, t, look=look_at(bx, by, 640, 460))
    say(p, "What is it?", ax + 20, 330, t, 2.6, 5.0)
    say(p, "A crumb oven?", bx, 330, t, 5.2)
    if t > 7.5:
        p.text((640, 370 + wobble(t, 6, 3)), "?", size=58, fill="#d63031")
    if t > 6.0:
        caption(p, "Earth: a very confusing place.", size=30)


def s2(p, t, dur):
    kitchen(p, t)
    poke = math.sin(math.pi * seg(t, 1.0, 3.0))
    boing = abs(math.sin(math.pi * seg(t, 3.2, 4.4) * 3)) * (1 - seg(t, 3.2, 4.4))
    toaster(p, 640, 560, t, s=0.9, vibe=0.08 + poke * 0.5, lever=1.0 if t > 3.2 else 0.0, toast_up=30 * boing, glow=0.3)
    jump = ease(seg(t, 3.3, 4.1))
    ax = 430 - 90 * jump + hop(t, 5) * jump
    bx = 930 + 80 * jump + hop(t + 0.4, 5) * jump
    alien(p, ALIEN_A, ax, 480, t, mood="happy" if t < 3.2 else "scream", look=look_at(ax, 480, 640, 460), arm_up=0.7 * poke)
    alien(p, ALIEN_B, bx, 480, t, mood="happy", look=look_at(bx, 480, 640, 460), arm_up=0.2)
    clipboard(p, bx + 92, 430, scribble=seg(t, 0.5, 4.5))
    if 0.8 < t < 3.2:
        p.line([(ax + 60, 450), (616 + wobble(t, 6, 10), 455)], fill="#8a5a2b", width=6)
    if t > 3.2:
        burst(p, 640, 330, "BOING!", t=t, size=36)
    say(p, "Poke it.", ax, 330, t, 0.5, 2.4)
    say(p, "Carefully.", bx, 330, t, 2.4, 3.3)
    say(p, "It lives!", bx, 300, t, 4.6, 7.0)
    say(p, "Your turn.", ax, 330, t, 7.2)
    if t > 8.0:
        caption(p, "The crumb oven reacts.", size=30)


def s3(p, t, dur):
    kitchen(p, t)
    socket(p, 300, 470)
    glow = seg(t, 3.2, 4.2)
    toaster(p, 640, 560, t, s=0.9, vibe=0.1 + glow * 0.8, glow=glow, lever=0.3)
    k = ease(seg(t, 0.6, 3.2))
    plugx = 480 + (300 - 480) * k
    plugy = 500
    pts = []
    for i in range(12):
        f = i / 11
        pts.append((640 + (plugx - 640) * f, 520 + (plugy - 520) * f + math.sin(f * math.pi) * 70))
    p.line(pts, fill="#222", width=5)
    plug(p, plugx, plugy)
    ax = plugx - 70
    alien(p, ALIEN_A, ax, 480 + hop(t, 5), t, look=(-1, 0), arm_up=0.4)
    alien(p, ALIEN_B, 960, 480 + hop(t + 0.4, 5), t, look=(-1, 0), arm_up=0.3 + 0.4 * glow)
    if t > 3.3:
        sparkles(p, 300, 430, t, color="#fff27a", n=6, spread=52)
        burst(p, 360, 350, "ZAP!", t=t, size=38)
    say(p, "More power!", ax, 330, t, 1.2, 3.2)
    say(p, "Even more power!", ax, 330, t, 4.4)
    if t > 5.0:
        caption(p, "They pressed every button. Twice.", size=30)


def s4(p, t, dur):
    kitchen(p, t)
    vibe = 0.3 + 0.7 * seg(t, 1.5, 3.5)
    toaster(p, 640, 560, t, s=0.9, vibe=vibe, glow=0.8, lever=1.0 if t > 2.5 else 0.4)
    ax, bx = 300 + hop(t, 4), 960 + hop(t + 0.3, 4)
    b_squash = 1 - 0.18 * math.sin(math.pi * seg(t, 5.1, 5.9))
    alien(p, ALIEN_A, ax, 480, t, mood="happy" if t < 6.0 else "o", look=look_at(ax, 480, 640, 420), arm_up=0.9 if 1.0 < t < 3.0 else 0.0)
    alien(p, ALIEN_B, bx, 480, t, mood="scream" if 5.0 < t < 6.5 else "happy", squash=b_squash, look=look_at(bx, 480, 640, 420))
    # first toast: toaster -> B's head
    if 3.5 < t < 5.2:
        k = seg(t, 3.5, 5.2)
        tx = 640 + 320 * k
        ty = 430 + (380 - 430) * k - 300 * math.sin(math.pi * k)
        toast(p, tx, ty, t, s=0.9, ang=k * 6, steam=0.4)
    elif t >= 5.2:
        toast(p, bx, 380, t, s=0.9, ang=6.0, burnt=0.2)
        for i in range(5):
            a = i / 5 * math.tau + t * 2
            p.circle(bx + math.cos(a) * 50, 330 + math.sin(a) * 22, 6, fill="#ffe14d", outline="#222", width=2)
    # second toast: toaster -> A's face
    if 5.5 < t < 7.0:
        k = seg(t, 5.5, 7.0)
        tx = 640 + (300 - 640) * k
        ty = 430 - 220 * math.sin(math.pi * k)
        toast(p, tx, ty, t, s=0.9, ang=-k * 7, steam=0.4)
    elif t >= 7.0:
        toast(p, ax, 410, t, s=0.9, ang=-7.0, burnt=0.3)
    if 3.5 < t < 4.2:
        burst(p, 660, 300, "POP!", t=t, size=36)
    if 5.1 < t < 5.8:
        burst(p, 900, 300, "BONK!", t=t, size=38)
    if 6.9 < t < 7.7:
        burst(p, 300, 320, "SPLAT!", t=t, size=36)
    say(p, "Behold!", ax, 330, t, 0.8, 2.6)
    say(p, "Is that safe?", bx, 330, t, 2.0, 3.4)
    if t >= 5.4:
        say(p, "mmph.", bx, 290, t, 5.6, 7.0)
    if t > 7.5:
        caption(p, "Toast: 1. Aliens: 0.", size=32)


def s5(p, t, dur):
    kitchen(p, t)
    tox = 640 + wobble(t, 10, 2)
    toy = 560 + hop(t, 10, 1.2)
    toaster(p, tox, toy, t, s=0.9, vibe=1.0, glow=1.0, lever=1.0, toast_up=18 + 18 * abs(math.sin(t * 5)))
    for i in range(6):
        ph = t * 1.6 + i * 1.7
        x = (120 + i * 190 + t * 80) % 1160
        y = 470 - abs(math.sin(ph)) * 290
        toast(p, x, y, t, s=0.75, ang=ph * 2.0, steam=0.3)
    for i in range(8):
        toast(p, 230 + i * 46, 636 - (i % 3) * 20, t, s=0.8, ang=0.2 * (i % 3))
    alien(p, ALIEN_A, 200, 480, t, mood="scream", squash=0.7, look=(0.6, -0.4), arm_up=1.0)
    alien(p, ALIEN_B, 1050, 480, t, mood="scream", look=(-0.6, -0.4), arm_up=0.8)
    clipboard(p, 1150, 440, scribble=1.0)
    say(p, "Too much bread!", 1050, 300, t, 1.0, 4.0)
    say(p, "Take cover!", 200, 300, t, 3.0, 6.0)
    if t > 5.0:
        caption(p, "The bread was not grateful.", size=30)


def s6(p, t, dur):
    kitchen(p, t)
    for i in range(9):
        toast(p, 150 + i * 125, 640 - (i % 3) * 22, t, s=0.85, ang=0.3 * (i % 4))
    toaster(p, 640, 560, t, s=0.9, vibe=0.05, glow=0.15)
    ax, bx = 300 + hop(t, 3), 980 + hop(t + 0.5, 3)
    alien(p, ALIEN_A, ax, 480, t, mood="o" if t > 3.6 else "sad", look=(0, -0.5))
    alien(p, ALIEN_B, bx, 480, t, mood="sad", look=(-0.3, 0))
    if t > 2.2 and t < 3.4:
        burst(p, 640, 350, "DING!", t=t, size=42)
    # toast hat for A
    if 3.0 < t < 4.6:
        k = seg(t, 3.0, 4.6)
        tx = 640 + (ax - 640) * k
        ty = 430 - 240 * math.sin(math.pi * k) + (390 - 430) * k
        toast(p, tx, ty, t, s=0.9, ang=k * math.tau, burnt=0.8)
    elif t >= 4.6:
        toast(p, ax, 392, t, s=0.9, ang=math.tau, burnt=0.8)
    # toast hat for B
    if 7.6 < t < 8.6:
        k = seg(t, 7.6, 8.6)
        tx = 640 + (bx - 640) * k
        ty = 430 - 200 * math.sin(math.pi * k) + (400 - 430) * k
        toast(p, tx, ty, t, s=0.85, ang=k * 5, burnt=0.7)
    elif t >= 8.6:
        toast(p, bx, 400, t, s=0.85, ang=5, burnt=0.7)
    say(p, "I am bread.", ax, 320, t, 5.0, 7.4)
    say(p, "...I'll allow it.", bx, 330, t, 7.6)
    if t > 6.4:
        caption(p, "No bread was understood.", size=32)


# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
# Alien A (green): am_puck. Alien B (purple, the scientist): bf_emma.
LINES = [
    (4.2, "What is it?", "am_puck"),
    (6.8, "A crumb oven?", "bf_emma"),
    (10.5, "Poke it.", "am_puck"),
    (12.6, "Carefully.", "bf_emma"),
    (14.8, "It lives!", "bf_emma"),
    (17.4, "Your turn.", "am_puck"),
    (21.4, "More power!", "am_puck"),
    (24.6, "Even more power!", "am_puck"),
    (31.0, "Behold!", "am_puck"),
    (32.6, "Is that safe?", "bf_emma"),
    (35.8, "Ow!", "bf_emma"),
    (41.2, "Too much bread!", "bf_emma"),
    (43.4, "Take cover!", "am_puck"),
    (55.2, "I am bread.", "am_puck"),
    (57.8, "...I'll allow it.", "bf_emma"),
]

SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
