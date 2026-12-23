"""Cartoon 04 - Knock Knock, Dog: every knock sends the door into the dog."""

import math

from cartoon_lib import Buddy, W, H, bubble, burst, caption, confetti, dust, ease, ease_out, hop, pop, wobble

TITLE = "Knock Knock, Dog"

DOG = "#e8b36b"
DOG_DARK = "#c9974a"


def seg(t, a, b):
    if b <= a:
        return 1.0 if t >= b else 0.0
    return max(0.0, min(1.0, (t - a) / (b - a)))


def look_at(x, y, tx, ty, k=240.0):
    return (max(-1.0, min(1.0, (tx - x) / k)), max(-1.0, min(1.0, (ty - y) / k)))


def say(p, text, x, y, t, t0, t1=None, size=30):
    if t >= t0 and (t1 is None or t < t1):
        bubble(p, text, x, y, size=size)


def swing(t, t0):
    if t <= t0:
        return 0.0
    a = ease_out(seg(t, t0, t0 + 0.35)) * 1.2
    if t > t0 + 0.9:
        a *= 1 - ease(seg(t, t0 + 0.9, t0 + 1.5))
    return a


def dog(p, x, y, t, s=1.0, mood="happy", squash=1.0, look=(0.0, 0.0), wag=8.0, ears=0.0, arm_up=0.0, hat=None):
    r = 58 * s
    w = math.sin(t * wag)
    p.line([(x + r * 0.8, y + r * 0.5), (x + r * 1.25, y + r * 0.15 + w * 16), (x + r * 1.45 + w * 12, y - r * 0.35 + w * 8)], fill=DOG, width=int(12 * s))
    Buddy(DOG, r=r, eyes=2, hat=hat).draw(p, x, y, t, mood=mood, squash=squash, look=look, arm_up=arm_up)
    for side in (-1, 1):
        ex = x + side * r * 0.9
        p.ellipse((ex - 16 * s, y - r * 0.66 - ears * 6, ex + 16 * s, y + r * 0.1 + ears * 14), fill=DOG_DARK, outline="#222", width=3)
    p.ellipse((x - 13 * s, y - r * 0.02, x + 13 * s, y + r * 0.14), fill="#3a2a1a", outline="#222", width=2)
    p.line([(x - r * 0.5, y + r * 0.7), (x + r * 0.5, y + r * 0.7)], fill="#d63031", width=int(9 * s))
    p.circle(x, y + r * 0.76, 7 * s, fill="#ffe14d", outline="#222", width=2)


def room(p, t):
    p.bg("#ffe8d6")
    for i in range(16):
        p.line([(i * 80, 0), (i * 80, 560)], fill="#ffd9c0", width=3)
    p.rect((0, 560, W, H), fill="#c9a06a")
    p.line([(0, 560), (W, 560)], fill="#8a6a45", width=5)
    p.rect((0, 540, W, 560), fill="#f0e0cc")
    p.ellipse((380, 620, 900, 690), fill="#ffb3c1", outline="#d96a82", width=3)


def couch(p, x, y, t, s=1.0):
    w, h = 260 * s, 130 * s
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#7d9bd6", outline="#222", radius=24, width=4)
    p.rect((x - w / 2 + 16, y - h - 40 * s, x + w / 2 - 16, y - h + 34), fill="#9db8e8", outline="#222", radius=18, width=4)
    for side in (-1, 1):
        ax = x + side * (w / 2 - 30)
        p.rect((ax - 30, y - h + 18, ax + 30, y - 8), fill="#6a86c2", outline="#222", radius=14, width=3)
    for side in (-1, 1):
        lx = x + side * (w / 2 - 24)
        p.rect((lx - 8, y, lx + 8, y + 16), fill="#6b4a3a", outline="#222", width=2)


def plant(p, x, y, t, s=1.0, lean=0.0):
    ox = lean * 40
    p.rect((x - 28 * s + ox, y - 44 * s, x + 28 * s + ox, y), fill="#c96f4a", outline="#222", radius=10, width=3)
    p.rect((x - 34 * s + ox, y - 52 * s, x + 34 * s + ox, y - 34 * s), fill="#c96f4a", outline="#222", radius=6, width=3)
    for i in range(5):
        a = -math.pi / 2 + (i - 2) * 0.42 + wobble(t, 0.07, 2 + i) + lean * 0.9
        lx = x + ox + math.cos(a) * 62 * s
        ly = y - 42 * s + math.sin(a) * 62 * s
        p.line([(x + ox, y - 44 * s), (lx, ly)], fill="#3f9e4d", width=int(7 * s))
        p.ellipse((lx - 14 * s, ly - 10 * s, lx + 14 * s, ly + 10 * s), fill="#59b860", outline="#2e7a39", width=2)


def lamp(p, x, y, t, s=1.0, fallen=0.0):
    ox = fallen * 60
    p.line([(x + ox * 0.4, y), (x + ox * 0.4, y - 150 * s + fallen * 110)], fill="#8d99a6", width=8)
    p.ellipse((x - 30 + ox * 0.4, y - 8, x + 30 + ox * 0.4, y + 6), fill="#8d99a6", outline="#222", width=3)
    shx = x + ox * 0.8
    shy = y - 150 * s + fallen * 110
    p.poly([(shx - 44, shy), (shx + 44, shy), (shx + 30, shy - 56), (shx - 30, shy - 56)], fill="#ffca3a", outline="#222", width=4)
    p.circle(shx, shy - 10, 10, fill="#fff7c0")


def picture(p, x, y, t):
    p.rect((x - 60, y - 45, x + 60, y + 45), fill="#ffe8a3", outline="#8a5a2b", radius=6, width=8)
    p.ellipse((x - 20 + wobble(t, 2, 1.4), y - 6, x + 16 + wobble(t, 2, 1.4), y + 12), fill="#ff9a5a", outline="#222", width=2)
    p.poly([(x + 12, y + 2), (x + 28, y - 8), (x + 28, y + 12)], fill="#ff9a5a", outline="#222", width=2)


def doorway(p, x0, x1, top, floor_y, ang, visitor=None, shake=0.0):
    x0 += shake
    x1 += shake
    p.rect((x0, top, x1, floor_y), fill="#bfe3ff")
    p.rect((x0, floor_y - 70, x1, floor_y), fill="#7ecb5a")
    p.poly([(x0 + 30, floor_y), (x1 - 30, floor_y), (x1 - 110, floor_y - 70), (x0 + 110, floor_y - 70)], fill="#e8c89a")
    p.circle(x1 - 54, top + 54, 22, fill="#ffd93b", outline="#e0a800", width=3)
    p.circle(x0 + 36, floor_y - 50, 30, fill="#3f9e4d")
    p.circle(x0 + 72, floor_y - 36, 22, fill="#59b860")
    if visitor is not None:
        visitor(p)
    p.rect((x0 - 20, top - 22, x1 + 20, top), fill="#f0e0cc", outline="#8a5a2b", width=4)
    p.rect((x0 - 20, top, x0, floor_y), fill="#f0e0cc", outline="#8a5a2b", width=4)
    p.rect((x1, top, x1 + 20, floor_y), fill="#f0e0cc", outline="#8a5a2b", width=4)
    w = x1 - x0
    h = floor_y - top
    c, s = math.cos(ang), math.sin(ang)
    fx = x1 - w * c
    lift = w * s * 0.16
    pts = [(x1, top), (fx, top - lift), (fx, floor_y + lift * 0.3), (x1, floor_y)]
    p.poly(pts, fill="#c08a5a", outline="#5a3a1b", width=4)
    if ang < 0.06:
        for f in (0.12, 0.58):
            p.rect((x0 + 24, top + h * f, x1 - 24, top + h * (f + 0.3)), fill=None, outline="#8a5a2b", radius=6, width=3)
        p.circle(x0 + 30, top + h * 0.52, 8, fill="#ffe14d", outline="#222", width=3)
    else:
        p.circle(fx + (x1 - fx) * 0.08, top + h * 0.52 + lift * 0.15, 8, fill="#ffe14d", outline="#222", width=3)


def mailman(p):
    Buddy("#8ac926", r=42, eyes=2, hat="top").draw(p, 540, 500, 0.0, mood="happy")
    p.rect((580, 470, 640, 525), fill="#c08a5a", outline="#222", radius=4, width=3)
    p.line([(580, 498), (640, 498)], fill="#8a5a2b", width=3)


def neighbor(p):
    Buddy("#e64980", r=44, eyes=2, hat="party").draw(p, 540, 500, 0.0, mood="happy")
    p.rect((578, 480, 648, 518), fill="#1982c4", outline="#222", radius=6, width=3)
    p.circle(613, 480, 16, fill="#ffca3a", outline="#222", width=3)


def pizza_guy(p):
    Buddy("#ffca3a", r=44, eyes=2).draw(p, 530, 500, 0.0, mood="happy")
    p.rect((566, 452, 656, 522), fill="#f0e0cc", outline="#222", radius=4, width=3)
    p.line([(566, 487), (656, 487)], fill="#c08a5a", width=3)


def feather(p, x, y, t, i):
    a = i * 2.4 + 0.6
    age = max(0.0, t - 4.2)
    rr = age * 95 * (0.5 + 0.5 * math.sin(i * 3.7 + 1))
    fx = x + math.cos(a) * rr + math.sin(t * 4 + i) * 14
    fy = y + math.sin(a) * rr * 0.7 + age * age * 60 + math.sin(t * 5 + i * 2) * 8
    if rr < 430:
        p.ellipse((fx - 10, fy - 5, fx + 10, fy + 5), fill="#ffffff", outline="#d8d8d8", width=1)
        p.line([(fx - 8, fy), (fx + 8, fy)], fill="#cfcfcf", width=1)


def heart(p, x, y, s=1.0, color="#ff5d73"):
    p.circle(x - 7 * s, y - 4 * s, 8 * s, fill=color)
    p.circle(x + 7 * s, y - 4 * s, 8 * s, fill=color)
    p.poly([(x - 14 * s, y), (x + 14 * s, y), (x, y + 18 * s)], fill=color)


def stars(p, x, y, t, n=4, spread=44):
    for i in range(n):
        a = i / n * math.tau + t * 2
        sx, sy = x + math.cos(a) * spread, y + math.sin(a) * spread * 0.4
        p.line([(sx - 8, sy), (sx + 8, sy)], fill="#ffe14d", width=3)
        p.line([(sx, sy - 8), (sx, sy + 8)], fill="#ffe14d", width=3)


# ------------------------------------------------------------------ scenes
def s1(p, t, dur):
    room(p, t)
    shake = 5 * math.sin(t * 60) if (2.0 < t < 2.6 or 2.9 < t < 3.5) else 0.0
    doorway(p, 460, 740, 220, 560, 0.0, shake=shake)
    couch(p, 180, 560, t)
    picture(p, 180, 180, t)
    plant(p, 1160, 560, t)
    for i, tk in enumerate((2.0, 2.9)):
        k = pop(seg(t, tk, tk + 0.35))
        if k > 0.05:
            p.text((840 + i * 30, 260 - i * 30), "KNOCK", size=40, fill="#d63031", stroke=6, stroke_fill="#ffffff")
    if t < 5:
        dx = 330
    else:
        dx = 330 + 230 * ease(seg(t, 5, 7))
    dy = 480 + hop(t, 5 if t < 5 else 9)
    dog(p, dx, dy, t, mood="happy", look=look_at(dx, dy, 700, 400), wag=8)
    say(p, "Best day ever!", 330, 330, t, 0.5, 3.0)
    say(p, "Who's there?", 400, 330, t, 3.0, 5.2)
    say(p, "Hi! Hi! Hi!", dx, 330, t, 5.4)
    if t > 4.0:
        caption(p, "A quiet afternoon. Then: knocking.", size=30)


def s2(p, t, dur):
    room(p, t)
    doorway(p, 460, 740, 220, 560, swing(t, 0.6), visitor=mailman)
    couch(p, 180, 560, t)
    picture(p, 180, 180, t)
    plant(p, 1160, 560, t)
    if t < 0.6:
        dx, dy, sq, mood = 560, 480, 1.0, "happy"
    elif t < 1.8:
        k = seg(t, 0.6, 1.8)
        dx = 560 - 330 * ease_out(k)
        dy = 480 - 150 * math.sin(math.pi * k)
        sq, mood = 1.2, "scream"
    else:
        dx, dy = 250, 480
        sq = 0.6 + 0.4 * ease(seg(t, 1.8, 2.6))
        mood = "sad"
    if t >= 1.8:
        dust(p, dx, 520, min(1.2, t - 1.8) * 1.4, color="#d9c4a0", n=6)
        stars(p, dx, 380, t)
    dog(p, dx, dy, t, mood=mood, squash=sq, look=(-1, 0.2) if t > 1.8 else look_at(dx, dy, 700, 400), wag=2 if t > 1.8 else 8)
    if 0.7 < t < 1.6:
        burst(p, 640, 360, "BONK!", t=t, size=44)
    say(p, "Delivery!", 600, 300, t, 0.9, 2.6)
    say(p, "Ow.", dx, 340, t, 3.0, 5.0, size=32)
    if t > 4.6:
        caption(p, "The door is an inside-door.", size=30)


def s3(p, t, dur):
    room(p, t)
    doorway(p, 460, 740, 220, 560, swing(t, 2.4), visitor=neighbor)
    couch(p, 180, 560, t)
    picture(p, 180, 180, t)
    plant(p, 1160, 560, t)
    if t < 2.4:
        dx = 300 + 260 * ease(seg(t, 0.5, 2.4))
        dy = 480 + hop(t, 4, 3)
        sq = 0.94 + 0.06 * math.sin(t * 12)
        mood = "happy"
        look = look_at(dx, dy, 700, 400)
    elif t < 3.4:
        k = seg(t, 2.4, 3.4)
        dx = 560 - 330 * ease_out(k)
        dy = 480 - 190 * math.sin(math.pi * k)
        sq, mood, look = 1.15, "scream", (-1, 0)
    else:
        dx, dy = 230, 420
        sq = 0.7
        mood = "sad"
        look = (0, 0.4)
    if t >= 3.4:
        stars(p, dx, 330, t, n=5, spread=55)
        dust(p, dx + 40, 480, min(1.0, t - 3.4), color="#d9c4a0", n=5)
    dog(p, dx, dy, t, mood=mood, squash=sq, look=look, wag=1.5 if t > 3.4 else 7, ears=1.0 if t > 3.4 else 0.0)
    if 2.5 < t < 3.3:
        burst(p, 640, 340, "BONK!", t=t, size=44)
    say(p, "Careful... careful...", dx, 330, t, 0.8, 2.4, size=28)
    say(p, "Hello? Anyone home?", 560, 300, t, 2.8, 5.0, size=28)
    say(p, "Not again...", dx, 300, t, 5.4)
    if t > 6.4:
        caption(p, "Knock two. Same door. Same dog.", size=30)


def s4(p, t, dur):
    room(p, t)
    doorway(p, 460, 740, 220, 560, swing(t, 3.6), visitor=pizza_guy)
    couch(p, 180, 560, t)
    picture(p, 180, 180, t)
    plant(p, 1160, 560, t)
    if t < 3.6:
        dx = 280 + 300 * ease(seg(t, 0.5, 2.6))
        dy = 480 + hop(t, 6)
        sq, mood, pillow = 1.0, "smirk", True
    elif t < 4.4:
        dx, dy, sq, mood, pillow = 560, 480, 1.1, "scream", True
    elif t < 7.6:
        k = t - 4.4
        dx = 640 + math.sin(k * 6) * 340
        dy = 420 - abs(math.sin(k * 6)) * 190
        sq = 1 + 0.15 * math.sin(k * 12)
        mood, pillow = "scream", False
    else:
        dx, dy, sq, mood, pillow = 620, 480, 0.6 + 0.4 * ease(seg(t, 7.6, 8.4)), "sad", False
    dog(p, dx, dy, t, mood=mood, squash=sq, look=look_at(dx, dy, 700, 400), wag=9, arm_up=0.8 if t < 2.6 else 0.0)
    if pillow:
        p.rect((dx + 14, dy - 52, dx + 96, dy + 20), fill="#ffffff", outline="#222", radius=16, width=4)
        p.line([(dx + 30, dy - 34), (dx + 80, dy - 34)], fill="#e0e0e0", width=3)
    if t > 4.2:
        for i in range(12):
            feather(p, 640, 400, t, i)
    if 3.7 < t < 4.5:
        burst(p, 660, 330, "POOF!", t=t, size=38)
    if t > 7.8:
        stars(p, dx, 380, t)
    say(p, "Not this time.", dx, 330, t, 0.6, 2.4, size=30)
    say(p, "Knock knock!", dx, 330, t, 2.6, 3.6, size=30)
    say(p, "Pizza!", 600, 290, t, 4.0, 5.4)
    say(p, "...why.", dx, 320, t, 8.2)
    if t > 8.6:
        caption(p, "The door is undefeated.", size=30)


def s5(p, t, dur):
    room(p, t)
    doorway(p, 460, 740, 220, 560, swing(t, 4.6))
    couch(p, 180, 560, t)
    picture(p, 180, 180, t)
    wob = wobble(t, 3, 9) if t > 4.6 else 0.0
    coll = ease(seg(t, 6.3, 7.6))
    items = [
        (540, 500, "pillow", 430, 545, 0.0),
        (590, 470, "pillow", 500, 550, 0.1),
        (640, 560, "chair", 610, 540, 0.2),
        (690, 560, "plant", 700, 545, 0.3),
        (720, 560, "lamp", 800, 545, 0.4),
    ]
    for x, y, kind, fx, fy, delay in items:
        k = ease(seg(t, 6.3 + delay, 7.6 + delay))
        x = x + (fx - x) * k + wob * (1 - k)
        y = y + (fy - y) * k - 60 * math.sin(math.pi * k) * (1 - k)
        if kind == "pillow":
            p.rect((x - 52, y - 32, x + 52, y + 32), fill="#ffffff" if delay < 0.05 else "#ffb3c1", outline="#222", radius=18, width=4)
        elif kind == "chair":
            p.rect((x - 40, y - 20, x + 40, y), fill="#a87850", outline="#222", radius=6, width=3)
            p.rect((x - 40, y - 120, x - 26, y), fill="#a87850", outline="#222", width=3)
            p.rect((x + 26, y - 120, x + 40, y), fill="#a87850", outline="#222", width=3)
            p.rect((x - 40, y - 120, x + 40, y - 104), fill="#c08a5a", outline="#222", radius=4, width=3)
        elif kind == "plant":
            plant(p, x, y, t, lean=k)
        elif kind == "lamp":
            lamp(p, x, y, t, fallen=k)
    if t > 6.9:
        dust(p, 640, 520, min(1.4, t - 6.9) * 1.4, color="#d9c4a0", n=9)
    # dog pushes the chair in, then hides
    if t < 2.2:
        dx = 700 - 60 * ease(seg(t, 0.6, 2.0))
        mood = "happy"
    elif t < 3.2:
        dx, mood = 640, "smirk"
    elif t < 6.6:
        dx, mood = 620, "o"
    else:
        dx = 600 + 20 * ease(seg(t, 6.6, 7.4))
        mood = "sad"
    dog(p, dx, 480 - 60 * coll, t, mood=mood, squash=1 - 0.5 * coll, look=(0, -0.6) if t < 3.2 else look_at(dx, 460, 700, 400), wag=6, arm_up=0.6 if t < 2.2 else 0.0)
    if t > 7.2:
        p.poly([(dx - 50, 430), (dx + 50, 430), (dx + 34, 380), (dx - 34, 380)], fill="#ffca3a", outline="#222", width=4)
        p.circle(dx, 378, 8, fill="#fff7c0")
    k = pop(seg(t, 3.2, 3.5))
    if k > 0.05:
        p.text((840, 260), "KNOCK", size=40, fill="#d63031", stroke=6, stroke_fill="#ffffff")
    say(p, "Safe.", 640, 330, t, 2.4, 3.4, size=32)
    say(p, "Uh oh.", dx, 350, t, 3.6, 4.8, size=30)
    say(p, "help.", dx, 420, t, 8.4)
    if t > 8.0:
        caption(p, "The door remains undefeated.", size=30)


def owner(p, x, y, t):
    Buddy("#ff8c2a", r=72, eyes=2, hat="top").draw(p, x, y, t, mood="happy", look=(0, 0.4), arm_up=0.35)
    p.arc((x - 26, y + 2, x + 26, y + 24), 200, 340, fill="#5a3a1b", width=5)
    p.rect((x + 80, y + 10, x + 158, y + 92), fill="#c08a5a", outline="#222", radius=10, width=3)
    p.text((x + 119, y + 42), "TREATS", size=17, fill="#5a3a1b")
    p.circle(x - 104, y + 54, 22, fill="#e64980", outline="#222", width=3)
    p.arc((x - 118, y + 44, x - 90, y + 64), 30, 120, fill="#ffffff", width=4)


def s6(p, t, dur):
    room(p, t)
    opened = t > 3.8
    doorway(p, 460, 740, 220, 560, 0.0 if not opened else 1.2, visitor=None)
    if opened:
        owner(p, 560, 480, t)
    couch(p, 180, 560, t)
    picture(p, 180, 180, t)
    plant(p, 1160, 560, t, lean=ease(seg(t, 8.4, 9.0)))
    if t > 5.0:
        confetti(p, t - 5.0, n=26, seed=4)
    if t < 3.8:
        dx = 640 - 40 * ease(seg(t, 1.0, 3.6))
        mood = "o" if t < 1.2 else "smirk"
        dog(p, dx, 480 + hop(t, 4), t, mood=mood, look=(0, 0.3), wag=6)
        say(p, "Fine. I'll do it.", dx, 330, t, 1.2, 3.4, size=30)
    else:
        dx = 420 + 20 * wobble(t, 1, 6)
        dog(p, dx, 480 + hop(t, 16, 3.2), t, mood="happy", look=(1, -0.4), wag=14)
        say(p, "!", dx, 330, t, 4.2, 5.0, size=40)
        say(p, "I'm home!", 600, 250, t, 5.2, 7.6, size=32)
        for i in range(4):
            hx = 420 + i * 26 + wobble(t, 8, 2 + i)
            hy = 330 - ((t * 40 + i * 30) % 90)
            heart(p, hx, hy, 0.8 + 0.2 * math.sin(t * 3 + i))
    if 3.6 < t < 4.3:
        burst(p, 700, 380, "click!", t=t, size=30)
    if t > 6.0:
        caption(p, "Good boy.", size=32)


# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
# Dog: am_puck. Mailman: bm_george. Neighbour: af_bella. Pizza guy: am_onyx. Owner: am_michael.
LINES = [
    (1.0, "Best day ever!", "am_puck"),
    (3.5, "Who's there?", "am_puck"),
    (6.0, "Hi! Hi! Hi!", "am_puck", 1.1),
    (11.2, "Delivery!", "bm_george"),
    (13.4, "Ow.", "am_puck"),
    (21.0, "Careful... careful...", "am_puck", 0.9),
    (23.4, "Hello? Anyone home?", "af_bella"),
    (25.8, "Not again...", "am_puck"),
    (31.0, "Not this time.", "am_puck"),
    (32.8, "Knock knock!", "am_puck"),
    (34.4, "Pizza!", "am_onyx"),
    (38.6, "Why.", "am_puck"),
    (42.6, "Safe.", "am_puck"),
    (44.2, "Uh oh.", "am_puck"),
    (48.8, "Help.", "am_puck"),
    (51.6, "Fine. I'll do it.", "am_puck"),
    (54.4, "Yay!", "am_puck", 1.15),
    (55.8, "I'm home!", "am_michael"),
]

SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
