"""Cartoon 08 - Ocean Dreams: a fish in a bowl dreams of the ocean.
The bowl is the ocean. The cat outside is just... weather."""

import math

from cartoon_lib import W, H, bubble, burst, caption, cloud, dust, ease_out, hop, pop, sparkles, wobble

TITLE = "Ocean Dreams"

WATER = "#6cc4ff"
GLASS = "#d8f3ff"
FLOOR = "#d9a86c"


# ---------------------------------------------------------------- little stars
def fish(p, x, y, t, color="#ff9e3d", r=26, face=1, mood="happy", hat=None):
    """A round little fish. face=1 looks right, -1 looks left."""
    wag = math.sin(t * 7) * 18
    tx = x - face * r * 0.9
    # tail
    p.poly(
        [(tx + face * 4, y - 4), (tx - face * r * 0.7, y - r * 0.5 + wag), (tx - face * r * 0.45, y), (tx - face * r * 0.7, y + r * 0.5 + wag), (tx + face * 4, y + 4)],
        fill=color,
        outline="#222",
        width=3,
    )
    # top fin
    p.poly([(x - r * 0.15, y - r * 0.6), (x + r * 0.15, y - r * 1.05), (x + r * 0.45, y - r * 0.5)], fill=color, outline="#222", width=3)
    # body
    p.ellipse((x - r, y - r * 0.78, x + r, y + r * 0.78), fill=color, outline="#222", width=4)
    # belly
    p.ellipse((x - r * 0.5, y + r * 0.08, x + r * 0.55, y + r * 0.58), fill="#ffe3bd")
    # gill
    p.arc((x + face * r * 0.1 - r * 0.2, y - r * 0.25, x + face * r * 0.1 + r * 0.2, y + r * 0.3), 90 if face > 0 else 270, 270 if face > 0 else 90, fill="#c96a1e", width=3)
    # eye
    ex, ey = x + face * r * 0.42, y - r * 0.15
    blink = math.sin(t * 2.6 + x * 0.02) > 0.95
    p.circle(ex, ey, r * 0.22, fill="#ffffff", outline="#222", width=2)
    if blink:
        p.line([(ex - r * 0.18, ey), (ex + r * 0.18, ey)], fill="#222", width=3)
    else:
        p.circle(ex + face * 2, ey, r * 0.1, fill="#1b1b1b")
    # blush
    p.ellipse((x + face * r * 0.15 - 7, y + r * 0.22, x + face * r * 0.15 + 7, y + r * 0.36), fill="#ff8fa8")
    # mouth
    if mood == "happy":
        p.arc((x + face * r * 0.3 - 8, y + r * 0.02, x + face * r * 0.3 + 8, y + r * 0.3), 20, 160, fill="#222", width=3)
    elif mood == "sad":
        p.arc((x + face * r * 0.3 - 8, y + r * 0.18, x + face * r * 0.3 + 8, y + r * 0.46), 200, 340, fill="#222", width=3)
    elif mood == "scream":
        p.ellipse((x + face * r * 0.3 - 7, y + r * 0.08, x + face * r * 0.3 + 7, y + r * 0.38), fill="#5d1a1a", outline="#222", width=2)
    else:  # o
        p.circle(x + face * r * 0.3, y + r * 0.2, 5, fill="#5d1a1a", outline="#222", width=2)
    if hat == "captain":
        p.rect((x - r * 0.55, y - r * 1.12, x + r * 0.55, y - r * 0.92), fill="#ffffff", outline="#222", radius=3, width=3)
        p.rect((x - r * 0.42, y - r * 1.45, x + r * 0.42, y - r * 1.08), fill="#ffffff", outline="#222", radius=3, width=3)
        p.rect((x - r * 0.42, y - r * 1.26, x + r * 0.42, y - r * 1.12), fill="#1b5fa8")
        p.circle(x, y - r * 1.28, 5, fill="#ffd93b", outline="#222", width=2)
    elif hat == "crown":
        p.poly(
            [(x - r * 0.5, y - r * 1.0), (x - r * 0.5, y - r * 1.34), (x - r * 0.22, y - r * 1.1), (x, y - r * 1.42), (x + r * 0.22, y - r * 1.1), (x + r * 0.5, y - r * 1.34), (x + r * 0.5, y - r * 1.0)],
            fill="#ffd93b",
            outline="#222",
            width=3,
        )


def bubbles(p, x, y, t, n=6, spread=26, rise=60, color="#dff4ff", speed=1.0):
    for i in range(n):
        ph = (t * 0.45 * speed + i / n) % 1.0
        bx = x + math.sin(i * 2.3 + t * 1.7) * spread * (0.3 + ph)
        by = y - ph * rise * 3.2
        rad = 3 + (i % 3) * 2.5 + ph * 4
        p.circle(bx, by, rad, outline=color, width=2)


def cat(p, x, y, s, t, mood="curious", look=(0, 0)):
    """A big grey cartoon cat head."""
    fur, dark = "#8f8f9e", "#6f6f7e"
    tw = math.sin(t * 2.5) * 5
    # ears
    for side in (-1, 1):
        p.poly([(x + side * 62 * s, y - 52 * s), (x + side * 92 * s, y - 138 * s - tw * s), (x + side * 22 * s, y - 88 * s)], fill=fur, outline="#222", width=3)
        p.poly([(x + side * 62 * s, y - 62 * s), (x + side * 80 * s, y - 116 * s - tw * s), (x + side * 40 * s, y - 86 * s)], fill="#f0a8b8")
    # head
    p.circle(x, y, 88 * s, fill=fur, outline="#222", width=4)
    # forehead stripes
    for k in (-1, 0, 1):
        p.line([(x + k * 22 * s, y - 62 * s), (x + k * 26 * s, y - 84 * s)], fill=dark, width=4)
    # eyes
    ex, ey = 34 * s, -16 * s
    blink = math.sin(t * 2.2 + 1) > 0.93
    for side in (-1, 1):
        exx = x + side * ex
        if mood == "sneeze":
            p.line([(exx - 20 * s, y + ey - 8 * s), (exx, y + ey + 6 * s), (exx + 20 * s, y + ey - 8 * s)], fill="#222", width=4)
            continue
        p.ellipse((exx - 25 * s, y + ey - 27 * s, exx + 25 * s, y + ey + 27 * s), fill="#ffe14d", outline="#222", width=3)
        if blink:
            p.line([(exx - 20 * s, y + ey), (exx + 20 * s, y + ey)], fill="#222", width=4)
        else:
            px = exx + look[0] * 9 * s
            py = y + ey + look[1] * 9 * s
            p.ellipse((px - 6 * s, py - 19 * s, px + 6 * s, py + 19 * s), fill="#1b1b1b")
            p.circle(px - 2 * s, py - 8 * s, 3 * s, fill="#ffffff")
    # nose + mouth
    p.poly([(x - 10 * s, y + 20 * s), (x + 10 * s, y + 20 * s), (x, y + 32 * s)], fill="#f07a9a", outline="#222", width=2)
    if mood == "sneeze":
        p.ellipse((x - 12 * s, y + 34 * s, x + 12 * s, y + 50 * s), fill="#5d1a1a", outline="#222", width=2)
    elif mood == "grin":
        p.arc((x - 26 * s, y + 26 * s, x + 26 * s, y + 56 * s), 20, 160, fill="#222", width=4)
    else:
        p.arc((x - 16 * s, y + 30 * s, x + 4 * s, y + 46 * s), 0, 120, fill="#222", width=3)
        p.arc((x - 4 * s, y + 30 * s, x + 16 * s, y + 46 * s), 60, 180, fill="#222", width=3)
    # whiskers
    for side in (-1, 1):
        for k in range(3):
            p.line(
                [(x + side * 34 * s, y + (24 + k * 8) * s), (x + side * 112 * s, y + (4 + k * 24) * s + math.sin(t * 3 + k) * 4 * s)],
                fill="#222",
                width=2,
            )


def paw(p, x, y, s, t):
    p.ellipse((x - 50 * s, y - 34 * s, x + 50 * s, y + 52 * s), fill="#8f8f9e", outline="#222", width=4)
    for k in (-1, 0, 1):
        p.ellipse((x + k * 30 * s - 13 * s, y - 52 * s + abs(k) * 6 * s, x + k * 30 * s + 13 * s, y - 6 * s), fill="#8f8f9e", outline="#222", width=3)
    for k in (-1, 0, 1):
        p.circle(x + k * 30 * s, y - 40 * s + abs(k) * 6 * s, 4 * s, fill="#f0a8b8")


def bowl(p, cx, cy, R, t, slosh=0.0, water=WATER, fish_kw=None, fish_face=None, level=1.0):
    wob = math.sin(t * 4.0) * 7 * slosh
    tilt = math.sin(t * 3.1) * 6 * slosh
    # shadow
    p.ellipse((cx - R * 0.85, cy + R * 0.9, cx + R * 0.85, cy + R * 1.05), fill="#c9b58f")
    # water
    p.ellipse((cx - R * 0.78 + tilt, cy - R * 0.5 * level + wob, cx + R * 0.78 + tilt, cy + R * 0.79), fill=water)
    # surface waves
    pts = []
    for i in range(15):
        px = cx - R * 0.74 + i / 14 * R * 1.48 + tilt * 0.5
        py = cy - R * 0.48 * level + wob + math.sin(t * 3 + i * 0.8) * 4 * (0.4 + slosh)
        pts.append((px, py))
    p.line(pts, fill="#bfeaff", width=4)
    # fish inside
    if fish_kw is not None:
        fx = cx + math.cos(t * 0.9) * R * 0.33
        fy = cy + R * 0.14 + math.sin(t * 0.9) * R * 0.24
        face = fish_face if fish_face is not None else (1 if math.sin(t * 0.9) < 0 else -1)
        fish(p, fx, fy, t, face=face, **fish_kw)
        bubbles(p, cx, cy + R * 0.2, t, n=5, spread=R * 0.18, rise=R * 0.5, speed=0.8)
    # glass
    p.circle(cx, cy, R, outline=GLASS, width=6)
    p.arc((cx - R + 12, cy - R + 12, cx + R - 12, cy + R - 12), 105, 165, fill="#ffffff", width=7)
    # rim
    p.ellipse((cx - R * 0.55, cy - R * 0.94, cx + R * 0.55, cy - R * 0.72), outline=GLASS, width=5)
    p.ellipse((cx - R * 0.55, cy - R * 0.94, cx + R * 0.55, cy - R * 0.72), fill="#bfeaff")


def room(p, t, wall="#f6e3c4", floor=FLOOR):
    p.bg(wall)
    p.rect((0, 560, W, H), fill=floor)
    p.line([(0, 560), (W, 560)], fill="#a97b45", width=4)
    # skirting wobble of a baseboard
    p.rect((0, 560, W, 578), fill="#c08f55")


def window(p, x, y, w, h, t):
    p.rect((x, y, x + w, y + h), fill="#1d2b5c", outline="#b98a55", radius=10, width=10)
    p.rect((x + w / 2 - 7, y, x + w / 2 + 7, y + h), fill="#b98a55")
    p.rect((x, y + h / 2 - 7, x + w, y + h / 2 + 7), fill="#b98a55")
    p.circle(x + w * 0.25, y + h * 0.3, 22, fill="#fff3b0")
    for i in range(5):
        sx = x + 20 + (i * 47) % (w - 30)
        sy = y + 25 + (i * 61) % (h * 0.8)
        p.circle(sx, sy, 2.5 + 1.5 * (0.5 + 0.5 * math.sin(t * 3 + i)), fill="#fff8d0")


def poster(p, x, y, t, s=1.0):
    p.rect((x - 80 * s, y - 112 * s, x + 80 * s, y + 112 * s), fill="#9fd8ff", outline="#222", radius=6, width=4)
    for i, yy in enumerate((34, 58, 82)):
        pts = [(x - 62 * s + k * 10 * s, y + yy * s + math.sin(t * 2 + k * 0.8 + i) * 5 * s) for k in range(13)]
        p.line(pts, fill="#1f6fb0", width=3)
    p.ellipse((x - 14 * s, y - 18 * s, x + 26 * s, y + 14 * s), fill="#ff9e3d", outline="#222", width=2)
    p.poly([(x - 14 * s, y - 2 * s), (x - 38 * s, y - 20 * s), (x - 38 * s, y + 16 * s)], fill="#ff9e3d", outline="#222", width=2)
    p.circle(x + 14 * s, y - 8 * s, 3 * s, fill="#222")
    p.text((x, y - 84 * s), "THE OCEAN", size=int(20 * s), fill="#123")
    p.text((x, y - 58 * s), "10,000 leagues of fun", size=int(11 * s), fill="#123")


def whale(p, x, y, t, s=1.0, color="#5b7fb9"):
    p.ellipse((x - 130 * s, y - 52 * s, x + 108 * s, y + 52 * s), fill=color, outline="#222", width=3)
    p.poly([(x - 122 * s, y), (x - 176 * s, y - 38 * s), (x - 156 * s, y), (x - 178 * s, y + 34 * s)], fill=color, outline="#222", width=3)
    p.ellipse((x - 30 * s, y + 18 * s, x + 70 * s, y + 50 * s), fill="#8fb0d8")
    p.poly([(x + 6 * s, y + 4 * s), (x - 32 * s, y + 42 * s), (x + 34 * s, y + 32 * s)], fill=color, outline="#222", width=2)
    p.circle(x + 56 * s, y - 12 * s, 7 * s, fill="#ffffff", outline="#222", width=2)
    p.circle(x + 58 * s, y - 12 * s, 3.5 * s, fill="#1b1b1b")
    p.arc((x + 36 * s, y + 4 * s, x + 84 * s, y + 30 * s), 20, 160, fill="#222", width=3)
    # spout
    for k in (-1, 1):
        pts = [(x + 64 * s + k * 8 * s, y - 40 * s + math.sin(t * 4 + k) * 6 * s - i * 12 * s) for i in range(4)]
        p.line(pts, fill="#9fdcff", width=5)


def jelly(p, x, y, t, s=1.0, color="#ff9ee0"):
    pulse = 1 + 0.09 * math.sin(t * 3 + x * 0.01)
    top = [(x + math.cos(math.pi + i / 12 * math.pi) * 44 * s * pulse, y + math.sin(math.pi + i / 12 * math.pi) * 34 * s * pulse) for i in range(13)]
    dome = [(x - 44 * s * pulse, y + 6 * s)] + top + [(x + 44 * s * pulse, y + 6 * s)]
    p.poly(dome, fill=color, outline="#222", width=3)
    p.circle(x - 16 * s, y - 10 * s, 5 * s, fill="#ffffff")
    p.circle(x + 10 * s, y - 14 * s, 4 * s, fill="#ffffff")
    for i in range(4):
        pts = [(x - 30 * s + i * 20 * s + math.sin(t * 3 + i + k * 0.7) * 7 * s, y + 8 * s + k * 16 * s) for k in range(4)]
        p.line(pts, fill=color, width=4)


def weed(p, x, y, t, h=140, color="#2f9e63"):
    pts = [(x + math.sin(t * 2 + i * 0.6 + x * 0.02) * 10, y - i * h / 8) for i in range(9)]
    p.line(pts, fill=color, width=7)


def splash(p, x, y, t, power=1.0, color="#bfeaff"):
    for i in range(14):
        a = -math.pi / 2 + (i - 6.5) / 7 * 1.25
        r = (25 + (i * 53) % 80) * power * (0.7 + 0.3 * math.sin(t * 6 + i))
        px = x + math.cos(a) * r
        py = y + math.sin(a) * r * 0.9 + 30 * (1 - math.sin(t * 4 + i) ** 2)
        p.circle(px, py, 5 + (i % 3) * 3, fill=color, outline="#7cc4ee", width=2)


# ---------------------------------------------------------------- scenes
def s1(p, t, dur):
    room(p, t)
    window(p, 70, 110, 280, 280, t)
    # cat peeks up from behind the table
    k = ease_out(max(0.0, (t - 4.2) / 2.6))
    cat(p, 1090, 640 - 190 * k, 1.1, t, mood="curious", look=(-1, 0.2))
    # table
    p.rect((430, 552, 850, 590), fill="#a97b45", outline="#6b4a26", radius=8, width=4)
    p.rect((470, 590, 505, 720), fill="#8a6134")
    p.rect((775, 590, 810, 720), fill="#8a6134")
    bowl(p, 640, 428, 124, t, slosh=0.25, fish_kw=dict(color="#ff9e3d", r=25, mood="happy"))
    caption(p, "Meet Finn. Small bowl. Big dreams.")


def s2(p, t, dur):
    room(p, t, wall="#f2d9b8")
    poster(p, 210, 290, t)
    # cat looms at the right
    cat(p, 1130, 400, 1.35, t, mood="curious", look=(-1, 0.1))
    p.rect((420, 552, 900, 590), fill="#a97b45", outline="#6b4a26", radius=8, width=4)
    bowl(p, 740, 430, 116, t, slosh=0.2, fish_kw=dict(color="#ff9e3d", r=23, mood="sad"), fish_face=-1)
    # thought cloud
    k = pop(min(1.0, t / 2.2))
    if k > 0.05:
        for i, (bx, by, br) in enumerate(((590, 342, 7), (555, 318, 10), (520, 292, 13))):
            p.circle(bx, by, br * k, fill="#ffffff", outline="#c9c9c9", width=2)
        cloud(p, 400, 190, 1.15 * k, t, color="#ffffff")
        if k > 0.6:
            for i, yy in enumerate((150, 185, 220)):
                pts = [(300 + j * 18, yy + math.sin(t * 2 + j * 0.7 + i) * 6) for j in range(12)]
                p.line(pts, fill="#4aa8e0", width=4)
            whale(p, 380, 235, t, s=0.32, color="#5b7fb9")
    caption(p, "Finn has never left the bowl. He has, however, left reality.")


def s3(p, t, dur):
    p.bg("#0b3d6b")
    # light rays
    for i in range(5):
        x0 = 120 + i * 260
        p.poly([(x0 + math.sin(t + i) * 20, 0), (x0 + 90 + math.sin(t + i) * 20, 0), (x0 + 250, H), (x0 + 120, H)], fill="#1a5a94")
    p.rect((0, 610, W, H), fill="#d9c48a")
    p.ellipse((60, 600, 400, 680), fill="#c9b070")
    p.ellipse((820, 610, 1220, 700), fill="#c9b070")
    for i, wx in enumerate((90, 330, 1010, 1170)):
        weed(p, wx, 640, t + i, h=130 + i * 25)
    jelly(p, 250 + wobble(t, 14, 0.5), 300 + math.sin(t * 1.2) * 18, t, s=1.0, color="#ff9ee0")
    jelly(p, 1050 + wobble(t, 10, 0.7), 220 + math.sin(t * 1.4) * 14, t, s=0.8, color="#c9a0ff")
    whale(p, 300 + t * 34, 210 + wobble(t, 6, 0.4), t, s=1.0)
    bubbles(p, 500, 560, t, n=8, spread=60, rise=80, speed=1.4)
    bubbles(p, 900, 590, t + 2, n=6, spread=40, rise=70, speed=1.1)
    # Finn, ocean explorer
    fish(p, 640, 430 + hop(t, 16, 1.2), t, r=50, mood="happy", hat="captain", color="#ff9e3d")
    sparkles(p, 640, 400, t, color="#bff0ff", n=5, spread=90)
    bubble(p, "Ahoy! The briny deep!", 640, 320, size=32)
    # we are inside the bowl
    p.circle(640, 380, 355, outline="#d8f3ff", width=8)
    p.arc((640 - 355 + 25, 380 - 355 + 25, 640 + 355 - 25, 380 + 355 - 25), 110, 170, fill="#ffffff", width=9)
    caption(p, "Meanwhile, inside Finn's head...")


def s4(p, t, dur):
    room(p, t, wall="#e8d3b0")
    # huge cat pressed against the glass
    k = pop(min(1.0, t / 1.6))
    cat(p, 980 + (1 - k) * 420, 330, 2.0, t, mood="curious", look=(-1, 0.1))
    p.rect((300, 552, 720, 590), fill="#a97b45", outline="#6b4a26", radius=8, width=4)
    bowl(p, 410, 430, 138, t, slosh=1.0, fish_kw=dict(color="#ff9e3d", r=26, mood="scream"), fish_face=1)
    # drops on the glass
    for i in range(3):
        dy = (t * 26 + i * 60) % 150
        p.ellipse((470 + i * 38, 330 + dy, 484 + i * 38, 352 + dy), fill="#bfeaff", outline="#7cc4ee", width=2)
    bubble(p, "THE KRAKEN STIRS!", 330, 280, size=30)
    caption(p, "Outside the bowl, the weather is getting... furry.")


def s5(p, t, dur):
    room(p, t, wall="#e8d3b0")
    cat(p, 1030, 330, 1.5, t, mood="grin", look=(-1, 0.5))
    p.rect((240, 552, 900, 590), fill="#a97b45", outline="#6b4a26", radius=8, width=4)
    bowl(p, 620, 470, 150, t, slosh=1.6, fish_kw=None)
    # the giant paw dips in from above
    down = ease_out(min(1.0, t / 2.5))
    px, py = 640 + wobble(t, 20, 1.5), 160 + down * 220
    p.line([(px + 150, -120), (px + 22, py - 30)], fill="#8f8f9e", width=78)
    paw(p, px, py, 1.2, t)
    if t > 1.2:
        splash(p, 620, 460, t, power=min(1.0, (t - 1.2) / 2), color="#bfeaff")
    # Finn leaps out of the way
    fx = 620 + math.sin(t * 2.4) * 260
    fy = 430 - abs(math.sin(t * 3)) * 120
    fish(p, fx, fy, t, r=28, mood="scream", face=1 if math.sin(t * 2.4) >= 0 else -1)
    bubble(p, "SHARK!", 300, 300, size=38)
    bubble(p, "Mine?", 1140, 190, size=30)
    caption(p, "It's not a shark. It's worse. It has thumbs.")


def s6(p, t, dur):
    room(p, t, wall="#ffe8d6")
    p.rect((300, 552, 900, 590), fill="#a97b45", outline="#6b4a26", radius=8, width=4)
    # the splash hits the cat
    cat_x = 1000 + ease_out(max(0.0, (t - 5.4) / 2.2)) * 430
    cat(p, cat_x, 360, 1.6, t, mood="sneeze" if 3.4 < t < 5.4 else "curious", look=(-1, 0.2))
    bowl(p, 520, 450, 132, t, slosh=0.9, fish_face=1, fish_kw=dict(color="#ff9e3d", r=26, mood="happy" if t > 6 else "scream", hat="crown" if t > 6.2 else None))
    if 1.6 < t < 4.4:
        splash(p, 600, 430, t, power=0.9)
    if 2.2 < t < 4.4:
        burst(p, 740, 300, "SPLOOSH!", t=t, size=34, fill="#bfeaff", outline="#1f6fb0")
    if 4.9 < t < 6.1:
        burst(p, cat_x - 60, 250, "ACHOO!", t=t, size=40)
    if t > 5.4:
        dust(p, cat_x - 90, 520, t, color="#d9c4a0", n=6)
    if t > 6.2:
        bubble(p, "And THAT is how you tame a kraken.", 520, 300, size=27, max_chars=20)
        sparkles(p, 520, 360, t, n=6, spread=110)
    caption(p, "The ocean: 1. The cat: soggy.")


SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
LINES = [
    (21.5, "Ahoy! The briny deep!", "af_sky"),
    (31.0, "The kraken stirs!", "af_sky", 0.95),
    (40.4, "Shark!", "af_sky", 1.15),
    (42.2, "Mine?", "am_onyx", 0.9),
    (56.6, "And that is how you tame a kraken.", "af_sky"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
