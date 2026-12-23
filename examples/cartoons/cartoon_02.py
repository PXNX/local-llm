"""Cartoon 02 - Cat vs. Laser: a cat chases a red dot that turns out to be the sun."""

import math

from cartoon_lib import Buddy, W, H, bubble, burst, caption, cloud, dust, ease, ease_out, ground, mix, pop, sun, wobble

TITLE = "Cat vs. Laser"

CAT = "#f4a261"
CAT_DARK = "#e07a3f"
PINK = "#ff8fa3"


def seg(t, a, b):
    if b <= a:
        return 1.0 if t >= b else 0.0
    return max(0.0, min(1.0, (t - a) / (b - a)))


def look_at(x, y, tx, ty, k=240.0):
    return (max(-1.0, min(1.0, (tx - x) / k)), max(-1.0, min(1.0, (ty - y) / k)))


def laser(p, x, y, r=9):
    if r < 1:
        return
    p.circle(x, y, r * 2.4, outline="#ff9a9a", width=2)
    p.circle(x, y, r * 1.6, outline="#ff5a5a", width=2)
    p.circle(x, y, r, fill="#ff2020", outline="#a80000", width=2)
    p.circle(x - r * 0.3, y - r * 0.3, r * 0.3, fill="#ffe0e0")


def cat(p, x, y, t, s=1.0, mood="happy", squash=1.0, look=(0.0, 0.0), tail=0.0, glasses=False, arm_up=0.0):
    r = 58 * s
    wag = math.sin(t * 5 + tail)
    pts = [(x + r * 0.8, y + r * 0.55)]
    for i in range(1, 7):
        f = i / 6
        pts.append((x + r * 0.8 + f * r * 0.9 + wag * 18 * f, y + r * 0.55 - f * r * 1.35 + math.sin(f * 4 + t * 3) * 7))
    p.line(pts, fill=CAT, width=int(11 * s))
    Buddy(CAT, r=r, eyes=2).draw(p, x, y, t, mood=mood, squash=squash, look=look, arm_up=arm_up)
    top = y - r * squash
    for side in (-1, 1):
        ex = x + side * r * 0.55
        p.poly([(ex - side * 20 * s, top + r * 0.36), (ex + side * 6 * s, top - r * 0.30), (ex + side * 30 * s, top + r * 0.38)], fill=CAT, outline="#222", width=3)
        p.poly([(ex - side * 8 * s, top + r * 0.24), (ex + side * 5 * s, top - r * 0.10), (ex + side * 16 * s, top + r * 0.26)], fill=PINK)
    for i in range(3):
        sx = x + (i - 1) * 12 * s
        p.line([(sx, top + 6), (sx + 4, top + 20 * s)], fill=CAT_DARK, width=4)
    wy = y + r * 0.12
    for dy in (-6, 8):
        p.line([(x - r * 0.34, wy + dy), (x - r * 0.95, wy + dy - 8)], fill="#222", width=3)
        p.line([(x + r * 0.34, wy + dy), (x + r * 0.95, wy + dy - 8)], fill="#222", width=3)
    p.poly([(x - 8 * s, wy - 18), (x + 8 * s, wy - 18), (x, wy - 6)], fill=PINK, outline="#222", width=2)
    if glasses:
        ey = y - r * 0.18
        p.rect((x - r * 0.62, ey - 15, x + r * 0.62, ey + 15), fill="#1b1b1b", radius=12)
        p.line([(x, ey - 14), (x, ey + 14)], fill="#555555", width=3)


def couch(p, x, y, s=1.0):
    w, h = 320 * s, 150 * s
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#8d6bb8", outline="#222", radius=26, width=4)
    p.rect((x - w / 2 + 18, y - h - 46 * s, x + w / 2 - 18, y - h + 40), fill="#a988d0", outline="#222", radius=20, width=4)
    for side in (-1, 1):
        ax = x + side * (w / 2 - 34)
        p.rect((ax - 34, y - h + 20, ax + 34, y - 8), fill="#7a58a6", outline="#222", radius=16, width=3)
    p.line([(x - 30, y - h + 46), (x - 30, y - 14)], fill="#6b4a96", width=3)
    p.line([(x + 50, y - h + 46), (x + 50, y - 14)], fill="#6b4a96", width=3)
    for side in (-1, 1):
        lx = x + side * (w / 2 - 26)
        p.rect((lx - 8, y, lx + 8, y + 18), fill="#6b4a3a", outline="#222", width=2)


def plant(p, x, y, t, s=1.0):
    p.rect((x - 28 * s, y - 44 * s, x + 28 * s, y), fill="#c96f4a", outline="#222", radius=10, width=3)
    p.rect((x - 34 * s, y - 52 * s, x + 34 * s, y - 34 * s), fill="#c96f4a", outline="#222", radius=6, width=3)
    for i in range(5):
        a = -math.pi / 2 + (i - 2) * 0.42 + wobble(t, 0.07, 2 + i)
        lx = x + math.cos(a) * 62 * s
        ly = y - 42 * s + math.sin(a) * 62 * s
        p.line([(x, y - 44 * s), (lx, ly)], fill="#3f9e4d", width=int(7 * s))
        p.ellipse((lx - 14 * s, ly - 10 * s, lx + 14 * s, ly + 10 * s), fill="#59b860", outline="#2e7a39", width=2)


def frame(p, x, y, w=120, h=90, t=0.0):
    p.rect((x - w / 2, y - h / 2, x + w / 2, y + h / 2), fill="#ffe8a3", outline="#8a5a2b", radius=6, width=8)
    tilt = wobble(t, 2, 1.4)
    p.ellipse((x - 26 + tilt, y - 10, x + 22 + tilt, y + 12), fill="#ff9a5a", outline="#222", width=2)
    p.poly([(x + 18 + tilt, y), (x + 36 + tilt, y - 12), (x + 36 + tilt, y + 12)], fill="#ff9a5a", outline="#222", width=2)
    p.circle(x - 12 + tilt, y - 2, 3, fill="#222")


def rug(p, x, y, w=300, color="#ffb3c1"):
    p.ellipse((x - w / 2, y - 26, x + w / 2, y + 26), fill=color, outline="#d96a82", width=3)
    p.ellipse((x - w / 2 + 26, y - 16, x + w / 2 - 26, y + 16), outline="#ffd6de", width=3)


def table(p, x, y, w=280):
    p.rect((x - w / 2, y - 14, x + w / 2, y), fill="#c08a5a", outline="#222", radius=6, width=3)
    for side in (-1, 1):
        lx = x + side * (w / 2 - 30)
        p.rect((lx - 12, y, lx + 12, y + 95), fill="#a87850", outline="#222", width=3)


def bookcase(p, x, y):
    w, h = 240, 330
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#a87850", outline="#222", radius=8, width=4)
    for i in range(3):
        sy = y - h + 90 + i * 100
        p.rect((x - w / 2 + 12, sy, x + w / 2 - 12, sy + 10), fill="#c08a5a", outline="#222", width=2)


def book(p, x, y, w, h, color):
    p.rect((x, y, x + w, y + h), fill=color, outline="#222", radius=3, width=2)
    p.line([(x + 4, y + 9), (x + w - 4, y + 9)], fill="#ffffff", width=2)


def vase(p, x, y, t, tilt=0.0):
    vx = x + tilt * 60
    vy = y + tilt * 70
    p.ellipse((vx - 26, vy - 30, vx + 26, vy + 40), fill="#7fb7e8", outline="#222", width=3)
    p.rect((vx - 14, vy - 42, vx + 14, vy - 26), fill="#7fb7e8", outline="#222", width=3)
    for i in range(3):
        fx = vx + (i - 1) * 18 + wobble(t, 5, 3 + i) + tilt * 24
        fy = vy - 62 - i * 8 + tilt * 34
        p.line([(vx + (i - 1) * 8, vy - 40), (fx, fy + 8)], fill="#3f9e4d", width=3)
        p.circle(fx, fy, 10, fill="#ff6b8a" if i != 1 else "#ffd93b", outline="#222", width=2)


def shards(p, x, y, t):
    k = min(1.0, t * 2)
    p.ellipse((x - 46 * k, y - 8, x + 46 * k, y + 10), fill="#9fd0f5")
    for i in range(7):
        a = i / 7 * math.tau + 0.4
        sx = x + math.cos(a) * 46 * (0.5 + k)
        sy = y - 6 + abs(math.sin(a)) * 12
        p.poly([(sx, sy), (sx + 14, sy - 6), (sx + 10, sy + 8)], fill="#7fb7e8", outline="#222", width=2)


def window(p, x, y, w=210, h=170, t=0.0):
    p.rect((x - w / 2 - 12, y - h / 2 - 12, x + w / 2 + 12, y + h / 2 + 12), fill="#fff6e0", outline="#8a5a2b", radius=6, width=6)
    p.rect((x - w / 2, y - h / 2, x + w / 2, y + h / 2), fill="#bfe3ff", outline="#8a5a2b", width=4)
    p.line([(x, y - h / 2), (x, y + h / 2)], fill="#8a5a2b", width=4)
    p.line([(x - w / 2, y), (x + w / 2, y)], fill="#8a5a2b", width=4)
    for side in (-1, 1):
        cx = x + side * (w / 2 + 40)
        p.rect((cx - 38, y - h / 2 - 30, cx + 38, y + h / 2 + 20), fill="#c96f9a", outline="#222", radius=10, width=3)
        for i in range(3):
            fx = cx - 24 + i * 24
            p.line([(fx, y - h / 2 - 20), (fx + wobble(t, 6, 2 + i), y + h / 2 + 14)], fill="#a85278", width=4)


def doggy_door(p, x, y, t, swing=0.0):
    p.rect((x - 52, y - 92, x + 52, y), fill="#c08a5a", outline="#222", radius=8, width=3)
    p.rect((x - 64, y - 104, x + 64, y - 84), fill="#a87850", outline="#222", radius=6, width=3)
    s = math.sin(t * 9) * swing
    p.rect((x - 36, y - 78, x + 36, y - 6 + s * 6), fill="#7d5ba6", outline="#222", radius=8, width=3)
    p.circle(x, y - 48 + s * 3, 5, fill="#ffe14d", outline="#222", width=2)


# ------------------------------------------------------------------ scenes
def s1(p, t, dur):
    p.bg("#ffe3c2")
    p.rect((0, 560, W, H), fill="#e0b07a")
    p.line([(0, 560), (W, 560)], fill="#b9835a", width=5)
    rug(p, 640, 650)
    frame(p, 230, 210, t=t)
    plant(p, 130, 560, t)
    couch(p, 950, 560, 1.0)
    cx, cy = 430, 480
    k = ease_out(seg(t, 1.2, 1.8))
    dx = 720 + math.sin(t * 1.3) * 170
    dy = 500 + math.sin(t * 2.1 + 1) * 80
    laser(p, dx, dy, 9 * k)
    if k > 0.6:
        p.circle(dx, dy, 30 + 6 * math.sin(t * 9), outline="#ffd0d0", width=2)
    cat(p, cx, cy, t, mood="happy" if t < 8 else "o", look=look_at(cx, cy - 30, dx, dy), squash=1 - 0.1 * seg(t, 8, 10) * abs(math.sin(t * 8)), tail=0.5)
    if t < 4.2:
        bubble(p, "...", 430, 350, size=34)
    elif t < 7.6:
        bubble(p, "Ooh. Shiny.", 430, 350, size=30)
    else:
        bubble(p, "MINE.", 430, 350, size=32)
    if t > 4.0:
        caption(p, "The red dot: nature's cruellest toy.", size=30)


def s2(p, t, dur):
    p.bg("#ffe3c2")
    p.rect((0, 560, W, H), fill="#e0b07a")
    p.line([(0, 560), (W, 560)], fill="#b9835a", width=5)
    couch(p, 800, 560, 1.2)
    if t < 4.9:
        dx = 760 + math.sin(t * 2.4) * 55
        dy = 420 + abs(math.sin(t * 3.1)) * 26
    else:
        k = ease(seg(t, 4.9, 5.6))
        dx = 860 + (700 - 860) * k
        dy = 380 + (288 - 380) * k
    if t < 3.2:
        cx, cy = 300, 480
        squash = 1 - 0.07 * abs(math.sin(t * 12))
        mood, arm = "happy", 0.0
    elif t < 4.8:
        k = seg(t, 3.2, 4.8)
        cx = 300 + 400 * ease_out(k)
        cy = 480 + (360 - 480) * k - 190 * math.sin(math.pi * k)
        squash, mood, arm = 1.18, "grin", 0.8
    else:
        k = seg(t, 4.8, 5.6)
        cx, cy = 700, 360 + 46 * ease(k)
        squash = 1 - 0.22 * ease(k)
        mood = "o" if t < 6.4 else "smirk"
        arm = 0.0
    if t >= 4.8:
        dust(p, 700, 400, min(1.2, t - 4.8) * 1.4, color="#d9c4a0", n=6)
    cat(p, cx, cy, t, mood=mood, squash=squash, look=look_at(cx, cy - 20, dx, dy), arm_up=arm, tail=1.0)
    laser(p, dx, dy)
    if t < 3.2:
        bubble(p, "Ready...", cx, cy - 150, size=30)
    elif t < 4.8:
        bubble(p, "Gotcha!", cx, cy - 170, size=32)
    else:
        bubble(p, "?!", cx, cy - 140, size=36)
    if 3.4 < t < 5.0:
        for i in range(3):
            p.line([(cx - 90 - i * 26, cy - 10 + i * 18), (cx - 60 - i * 26, cy - 10 + i * 18)], fill="#b9835a", width=4)
    if 4.9 < t < 6.2:
        p.text((dx + 44, dy - 40), "zip!", size=28, fill="#d63031")


def s3(p, t, dur):
    p.bg("#d9f2ea")
    p.rect((0, 560, W, H), fill="#d8a878")
    p.line([(0, 560), (W, 560)], fill="#a87850", width=5)
    for i in range(4):
        p.line([(0, 110 + i * 90), (W, 110 + i * 90)], fill="#c4e5da", width=3)
    table(p, 300, 470)
    bookcase(p, 1010, 560)
    if t < 2.6:
        dx, dy = 360 + math.sin(t * 3) * 26, 400 + math.sin(t * 4) * 20
    elif t < 4.4:
        k = seg(t, 2.6, 4.4)
        dx = 360 + 400 * ease(k)
        dy = 400 + 100 * k + math.sin(k * math.pi * 2) * 40
    elif t < 6.0:
        k = seg(t, 4.4, 6.0)
        dx = 760 + 200 * ease(k)
        dy = 500 - 170 * ease(k)
    else:
        dx, dy = 960 + math.sin(t * 2) * 30, 330 + math.sin(t * 3) * 18
    # vase
    if t < 4.4:
        vase(p, 330, 410, t, tilt=ease(seg(t, 2.9, 4.2)))
    else:
        shards(p, 380, 530, t - 4.4)
        if t < 6.2:
            burst(p, 390, 420, "CRASH!", t=t, size=36)
    # books
    BOOKS = [
        (930, 320, 24, 60, "#e64980"), (958, 320, 20, 50, "#1982c4"), (982, 320, 22, 56, "#8ac926"),
        (930, 420, 20, 52, "#6a4c93"), (954, 420, 24, 58, "#ffca3a"), (982, 420, 18, 44, "#1982c4"),
        (930, 520, 22, 60, "#ff595e"), (956, 520, 20, 48, "#8ac926"),
    ]
    # cat
    if t < 3.0:
        cx, cy, squash, mood, arm = 240, 400, 1.0, "happy", 0.0
    elif t < 3.6:
        cx, cy, squash, mood = 240, 400, 1.0, "grin"
        arm = math.sin(math.pi * seg(t, 3.0, 3.6))
    elif t < 5.0:
        k = seg(t, 3.6, 5.0)
        cx = 240 + 320 * ease_out(k)
        cy = 400 + 80 * k - 120 * math.sin(math.pi * k)
        squash, mood, arm = 1.12, "grin", 0.5
    elif t < 6.3:
        k = seg(t, 5.0, 6.3)
        cx = 560 + 320 * ease_out(k)
        cy, squash, mood, arm = 480, 0.88, "scream", 0.0
        dust(p, cx - 40, 530, t * 1.5, color="#c9b090", n=5)
    else:
        k = seg(t, 6.3, 7.0)
        cx, cy = 880, 480 + 24 * k
        squash, mood, arm = 1 - 0.35 * k, "sad", 0.0
        if t < 6.9:
            burst(p, 910, 360, "BONK!", t=t, size=42)
    cat(p, cx, cy, t, mood=mood, squash=squash, look=look_at(cx, cy - 20, dx, dy), arm_up=arm, tail=2.0)
    for i, (bx, by, bw, bh, col) in enumerate(BOOKS):
        if t < 6.5 + i * 0.08:
            book(p, bx, by - bh, bw, bh, col)
        else:
            k = seg(t, 6.5 + i * 0.08, 8.0 + i * 0.08)
            fx = 900 + (i % 3) * 22
            fy = 536 - (i % 4) * 15
            x = bx + (fx - bx) * ease(k)
            y = (by - bh) + (fy - (by - bh)) * k - 100 * math.sin(math.pi * k)
            book(p, x, y, bw, bh, col)
    laser(p, dx, dy)
    if t > 2.4 and t < 4.6:
        p.text((dx + 40, dy - 46), "nyoom", size=26, fill="#d63031")
    if t > 7.0:
        caption(p, "Physics: 1. Cat: 0.", size=32)


def s4(p, t, dur):
    p.bg("#ece4f7")
    p.rect((0, 560, W, H), fill="#b9a07a")
    p.line([(0, 560), (W, 560)], fill="#8a7455", width=5)
    p.rect((0, 538, W, 560), fill="#d8cbb8")
    window(p, 900, 250, t=t)
    doggy_door(p, 1090, 560, t, swing=1.0 if t > 8.8 else 0.0)
    frame(p, 250, 240, t=t)
    if t < 4.2:
        dx, dy = 900 + math.sin(t * 2.2) * 46, 250 + math.sin(t * 3) * 44
    else:
        k = seg(t, 4.2, 5.0)
        dx, dy = 900 + 120 * k, 250 - 200 * k
    laser(p, dx, dy, 9 * (1 - seg(t, 4.4, 5.0)))
    if t < 1.0:
        cx = -120 + 520 * ease_out(seg(t, 0.2, 1.0))
        cy, squash, mood = 480, 1.0, "happy"
    elif t < 2.8:
        cx, cy, squash, mood = 400 + wobble(t, 6, 8), 480, 1 - 0.05 * abs(math.sin(t * 10)), "happy"
    elif t < 3.6:
        k = seg(t, 2.8, 3.6)
        cx = 400 + 480 * ease_out(k)
        cy = 480 - 180 * k - 90 * math.sin(math.pi * k)
        squash, mood = 1.15, "grin"
    elif t < 6.4:
        k = seg(t, 3.6, 6.4)
        cx, cy = 880 + wobble(t, 4, 3), 300 + 190 * ease(k)
        squash, mood = 0.82, "scream"
    elif t < 7.2:
        cx, cy, squash, mood = 880, 480, 1.0, "sad"
    else:
        k = seg(t, 7.2, 9.0)
        cx = 880 + 210 * ease(k)
        cy = 480
        squash = 1 - 0.4 * math.sin(math.pi * k)
        mood = "sad"
    cat(p, cx, cy, t, mood=mood, squash=squash, look=look_at(cx, cy - 20, dx, dy), arm_up=1.0 if 3.6 < t < 6.4 else 0.0, tail=3.0)
    if 3.6 < t < 6.4:
        for i in range(3):
            p.line([(cx - 70, cy + 40 + i * 16), (cx - 40, cy + 40 + i * 16)], fill="#b9a07a", width=4)
    if t < 3.6:
        bubble(p, "Wait! Come back!", 430, 320, size=30)
    elif t < 4.6:
        bubble(p, "...", 880, 170, size=34)
    elif t < 6.4:
        bubble(p, "No fair!", 880, 170, size=30)
    if t > 5.0:
        caption(p, "The dot has left the building.", size=30)


def s5(p, t, dur):
    p.bg("#bfe3ff")
    cloud(p, 220, 120, 1.0, t)
    cloud(p, 900, 90, 0.8, t + 1.2)
    ground(p, 560, "#7ecb5a", "#4f9e34")
    for i in range(10):
        hx = 660 + i * 64
        p.circle(hx, 486 + wobble(t, 2, 1.5 + i * 0.2), 56, fill="#3f9e4d", outline="#2e7a39", width=3)
    for i in range(8):
        gx = 60 + i * 90
        p.line([(gx, 560), (gx - 6, 536)], fill="#4f9e34", width=4)
        p.line([(gx, 560), (gx + 8, 532)], fill="#4f9e34", width=4)
    # dot around the gnome
    if t < 6.0:
        dx, dy = 1010 + math.sin(t * 3) * 30, 392 + math.sin(t * 2) * 16
    else:
        k = ease(seg(t, 6.0, 9.5))
        dx = 1010 + 170 * k + math.sin(t * 5) * 14
        dy = 392 - 150 * k + math.sin(t * 4) * 10
    # gnome
    lean = ease(seg(t, 5.2, 6.2))
    gy = 556
    gdx = lean * 86
    gdy = lean * 26
    p.rect((1010 - 24 + gdx * 0.4, gy - 60 + gdy * 0.4, 1010 + 24 + gdx * 0.4, gy), fill="#1982c4", outline="#222", radius=8, width=3)
    p.ellipse((1010 - 30 + gdx * 0.7, gy - 110 + gdy * 0.7, 1010 + 30 + gdx * 0.7, gy - 34 + gdy * 0.7), fill="#ffffff", outline="#222", width=3)
    p.circle(1010 + gdx * 0.8, gy - 118 + gdy * 0.8, 20, fill="#ffd9b0", outline="#222", width=3)
    p.poly([(1010 - 30 + gdx, gy - 130 + gdy), (1010 + 30 + gdx, gy - 130 + gdy), (1010 + 6 + gdx * 1.2, gy - 200 + gdy)], fill="#d63031", outline="#222", width=3)
    if lean > 0.2:
        dust(p, 1050, 540, t - 5.2, color="#c9b090", n=6)
        p.text((1120, 430), "oof.", size=30, fill="#7a4a2b")
    # cat
    if t < 4.2:
        cx = 200 + 520 * ease(seg(t, 0.5, 4.2))
        cy, squash, mood = 480, 0.86 - 0.05 * abs(math.sin(t * 9)), "happy"
    elif t < 5.2:
        k = seg(t, 4.2, 5.2)
        cx = 720 + 150 * ease_out(k)
        cy = 480 - 150 * math.sin(math.pi * k)
        squash, mood = 1.18, "grin"
    else:
        cx, cy, squash = 900 + wobble(t, 3, 4), 480, 1.0
        mood = "smirk"
    cat(p, cx, cy, t, mood=mood, squash=squash, look=look_at(cx, cy - 20, dx, dy), tail=4.0)
    if t > 6.2:
        top = cy - 58
        p.poly([(cx - 26, top + 8), (cx + 26, top + 8), (cx + 4, top - 54)], fill="#d63031", outline="#222", width=3)
        p.circle(cx + 4, top - 58, 8, fill="#ffffff", outline="#222", width=2)
    laser(p, dx, dy)
    if t < 3.8:
        bubble(p, "Sneaky... sneaky...", cx, cy - 150, size=28)
    elif 5.2 < t < 6.6:
        bubble(p, "Hah!", cx, cy - 170, size=32)
    if t > 6.6:
        caption(p, "The dot: 47. The cat: 0.", size=32)


def s6(p, t, dur):
    for i in range(12):
        p.rect((0, i * 60, W, (i + 1) * 60), fill=mix("#ffe1a8", "#ff8fa3", i / 11))
    cloud(p, 200, 120, 0.9, t, color="#ffd9d9")
    cloud(p, 1050, 150, 0.7, t + 2, color="#ffd9d9")
    r = 110 * pop(seg(t, 5.3, 6.4))
    dy_sun = 470 + 200 * ease(seg(t, 7.6, 9.2))
    if t < 5.3:
        laser(p, 940, 470 + math.sin(t * 2) * 6, 9 + 2 * math.sin(t * 6))
    else:
        sun(p, 940, dy_sun, r=r, t=t, color="#ffd93b")
        if r > 60:
            ey = dy_sun - 20
            p.arc((940 - 62, ey - 20, 940 - 14, ey + 16), 200, 340, fill="#8a5a00", width=6)
            p.line([(940 + 22, ey), (940 + 52, ey)], fill="#8a5a00", width=6)
            p.arc((940 - 36, dy_sun + 4, 940 + 42, dy_sun + 50), 20, 160, fill="#8a5a00", width=6)
    # hills after the sun so it can set behind them
    p.ellipse((-320, 560, 700, 1400), fill="#5aad42")
    p.ellipse((80, 560, 1440, 1420), fill="#6bbf4f")
    p.ellipse((520, 600, 1600, 1420), fill="#61b547")
    if t < 4.0:
        cx = 250 + 220 * ease(seg(t, 0.5, 4.0))
        cy, squash, mood = 490, 0.86 - 0.05 * abs(math.sin(t * 9)), "happy"
    elif t < 5.3:
        k = seg(t, 4.0, 5.3)
        cx = 470 + 290 * ease_out(k)
        cy = 490 - 170 * math.sin(math.pi * k)
        squash, mood = 1.2, "grin"
    elif t < 6.4:
        k = seg(t, 5.3, 6.4)
        cx, cy = 760, 330 + 160 * k * k
        squash, mood = 1.0, "scream"
    else:
        cx, cy = 760, 490
        squash = 0.55 if t < 7.2 else (1.12 if t > 8.6 else 0.8)
        mood = "sad" if t < 8.6 else "o"
    cat(p, cx, cy, t, mood=mood, squash=squash, look=look_at(cx, cy - 20, 940, dy_sun if t > 5.3 else 470), tail=5.0)
    if t > 8.6:
        k = ease(seg(t, 8.6, 9.1))
        laser(p, cx + 4, cy - 62 * squash - 10, 7 * k)
    if t > 6.6 and t < 8.0:
        bubble(p, "Gotcha.", 940, 330, size=34)
    if t > 6.4:
        caption(p, "It was the sun. It's always the sun.", size=30)


# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
# Cat: af_sky. The sun: am_onyx.
LINES = [
    (2.0, "Hmm?", "af_sky"),
    (4.6, "Ooh. Shiny.", "af_sky"),
    (8.0, "Mine.", "af_sky"),
    (11.0, "Ready...", "af_sky"),
    (13.6, "Gotcha!", "af_sky"),
    (15.4, "Huh?!", "af_sky"),
    (30.6, "Wait! Come back!", "af_sky", 1.1),
    (33.8, "Oof.", "af_sky"),
    (35.0, "No fair!", "af_sky"),
    (41.0, "Sneaky... sneaky...", "af_sky", 0.85),
    (45.4, "Hah!", "af_sky"),
    (56.8, "Gotcha.", "am_onyx", 0.9),
]

SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
