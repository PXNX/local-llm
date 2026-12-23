"""Cartoon 05 - Snail Delivery: a snail runs a pizza delivery. The pizza arrives... eventually."""

import math

from cartoon_lib import (
    Buddy,
    H,
    W,
    bubble,
    burst,
    caption,
    cloud,
    dust,
    ease_out,
    ground,
    hop,
    mix,
    pop,
    sparkles,
    sun,
    wobble,
)

TITLE = "Snail Delivery"

CUSTOMER = Buddy("#ff8c2a", r=58)


# ------------------------------------------------------------------ props
def slime(p, x0, x1, y, t):
    """A shiny slime trail from x0 to x1."""
    if x1 - x0 < 8:
        return
    n = max(2, int((x1 - x0) / 16))
    pts = [(x0 + (x1 - x0) * i / n, y + math.sin(i * 0.9 + t * 2) * 2) for i in range(n + 1)]
    p.line(pts, fill="#d6f5b8", width=10)
    for i in range(0, n + 1, 3):
        px, py = pts[i]
        p.circle(px, py - 1, 2.5, fill="#ffffff")


def snail(p, x, y, t, s=1.0, mood="happy", cap=False, box=False, beard=0.0, headset=False, look=(0, 0)):
    y += math.sin(t * 3.0) * 3 * s
    sx, sy, sr = x - 10 * s, y - 34 * s, 46 * s
    # shell
    p.circle(sx, sy, sr, fill="#e8a04b", outline="#222", width=4)
    p.circle(sx, sy, sr * 0.62, fill="#f6c37a", outline="#222", width=3)
    p.arc((sx - sr * 0.34, sy - sr * 0.34, sx + sr * 0.34, sy + sr * 0.34), 40, 320, fill="#222", width=3)
    # body and head
    p.ellipse((x - 100 * s, y + 4 * s, x + 82 * s, y + 40 * s), fill="#b7e08a", outline="#222", width=4)
    hx, hy = x + 62 * s, y + 8 * s
    p.circle(hx, hy, 25 * s, fill="#b7e08a", outline="#222", width=4)
    # eye stalks
    for i, off in enumerate((-9, 9)):
        bx, by = hx + off * s, hy - 16 * s
        tx = hx + off * 1.9 * s + wobble(t + i, 2.5 * s, 2)
        ty = hy - 46 * s + math.sin(t * 3.2 + i) * 3 * s
        p.line([(bx, by), (tx, ty)], fill="#222", width=11 * s)
        p.line([(bx, by), (tx, ty)], fill="#b7e08a", width=7 * s)
        p.circle(tx, ty, 10 * s, fill="#ffffff", outline="#222", width=3)
        p.circle(tx + look[0] * 3 * s, ty + look[1] * 3 * s, 4.5 * s, fill="#1b1b1b")
    # mouth
    if mood == "happy":
        p.arc((hx - 12 * s, hy + 2 * s, hx + 12 * s, hy + 18 * s), 20, 160, fill="#222", width=3)
    elif mood == "sad":
        p.arc((hx - 12 * s, hy + 10 * s, hx + 12 * s, hy + 24 * s), 200, 340, fill="#222", width=3)
    elif mood == "o":
        p.circle(hx, hy + 10 * s, 6 * s, fill="#5d1a1a", outline="#222", width=2)
    else:
        p.ellipse((hx - 10 * s, hy + 4 * s, hx + 10 * s, hy + 16 * s), fill="#5d1a1a", outline="#222", width=2)
    # a beard grown over the long trip
    if beard > 0:
        bl = 52 * beard
        p.poly(
            [
                (hx - 16 * s, hy + 16 * s),
                (hx + 16 * s, hy + 16 * s),
                (hx + 10 * s, hy + 16 * s + bl * 0.8),
                (hx + 2 * s, hy + 16 * s + bl),
                (hx - 8 * s, hy + 16 * s + bl * 0.7),
            ],
            fill="#f4f4f4",
            outline="#c8c8c8",
            width=2,
        )
    # delivery cap
    if cap:
        p.rect((hx - 24 * s, hy - 32 * s, hx + 12 * s, hy - 18 * s), fill="#e6493d", outline="#222", radius=5, width=3)
        p.rect((hx, hy - 24 * s, hx + 34 * s, hy - 16 * s), fill="#e6493d", outline="#222", radius=3, width=3)
    # headset
    if headset:
        p.arc((hx - 26 * s, hy - 44 * s, hx + 26 * s, hy + 8 * s), 180, 360, fill="#333", width=4)
        p.rect((hx - 32 * s, hy - 12 * s, hx - 20 * s, hy + 4 * s), fill="#333", radius=3)
        p.line([(hx - 26 * s, hy + 2 * s), (hx - 6 * s, hy + 14 * s)], fill="#333", width=3)
        p.circle(hx - 4 * s, hy + 15 * s, 4 * s, fill="#333")
    # pizza box balanced on the shell
    if box:
        bx, by = sx - 36 * s, sy - sr - 32 * s
        p.rect((bx, by, bx + 72 * s, by + 28 * s), fill="#f2d49b", outline="#222", radius=4, width=3)
        p.line([(bx + 6 * s, by + 14 * s), (bx + 66 * s, by + 14 * s)], fill="#d9b26a", width=2)
        p.text((bx + 36 * s, by + 15 * s), "PIZZA", size=13 * s, fill="#c0392b")


def turtle(p, x, y, t, s=1.0):
    y += math.sin(t * 12) * 2
    for dx in (-28, 0, 28):
        p.ellipse((x + dx * s - 9 * s, y + 8 * s, x + dx * s + 9 * s, y + 24 * s), fill="#8bc34a", outline="#222", width=2)
    p.ellipse((x - 46 * s, y - 40 * s, x + 46 * s, y + 16 * s), fill="#4caf50", outline="#222", width=4)
    p.arc((x - 30 * s, y - 28 * s, x + 30 * s, y + 4 * s), 200, 340, fill="#2e7d32", width=3)
    p.circle(x + 54 * s, y - 6 * s, 17 * s, fill="#8bc34a", outline="#222", width=3)
    p.circle(x + 60 * s, y - 12 * s, 4 * s, fill="#1b1b1b")
    p.arc((x + 46 * s, y - 4 * s, x + 66 * s, y + 8 * s), 20, 160, fill="#222", width=2)


def clock(p, x, y, r, t, spin=1.0):
    p.circle(x, y, r, fill="#fff7e8", outline="#222", width=4)
    for i in range(12):
        a = i / 12 * math.tau
        p.line(
            [(x + math.cos(a) * (r - 12), y + math.sin(a) * (r - 12)), (x + math.cos(a) * (r - 4), y + math.sin(a) * (r - 4))],
            fill="#222",
            width=3,
        )
    a = t * spin * math.tau / 6 - math.pi / 2
    p.line([(x, y), (x + math.cos(a) * r * 0.5, y + math.sin(a) * r * 0.5)], fill="#222", width=4)
    a2 = t * spin * math.tau - math.pi / 2
    p.line([(x, y), (x + math.cos(a2) * r * 0.8, y + math.sin(a2) * r * 0.8)], fill="#d63031", width=3)
    p.circle(x, y, 4, fill="#222")


# ------------------------------------------------------------------ scenes
def s1(p, t, dur):
    p.bg("#9ad0f5")
    sun(p, 1120, 110, t=t)
    cloud(p, 220, 130, 1.1, t)
    cloud(p, 760, 90, 0.8, t + 1.5)
    ground(p, 570, "#7ecb5a")
    # the SNAIL EXPRESS stand
    sx, sy = 880, 570
    p.rect((sx - 190, sy - 200, sx + 190, sy), fill="#ffe8c8", outline="#222", radius=10, width=4)
    p.rect((sx - 140, sy - 150, sx + 140, sy - 40), fill="#cfe8f7", outline="#222", width=3)
    for i in range(3):
        p.rect((sx - 110 + i * 12, sy - 62 - i * 8, sx - 10 + i * 12, sy - 40 - i * 8), fill="#f2d49b", outline="#222", radius=3, width=2)
    # awning
    for i in range(6):
        c = "#e6493d" if i % 2 == 0 else "#fff7e8"
        p.rect((sx - 200 + i * 67, sy - 250, sx - 133 + i * 67, sy - 198), fill=c, outline="#222", width=2)
    # sign
    p.rect((sx - 160, sy - 320, sx + 160, sy - 258), fill="#fff7e8", outline="#222", radius=10, width=4)
    p.text((sx, sy - 289), "SNAIL EXPRESS", size=34, fill="#c0392b")
    # the snail, ever so slowly
    x = 150 + 80 * (t / dur)
    slime(p, 40, x - 55, 566, t)
    snail(p, x, 525, t, s=1.1, cap=True, mood="happy")
    # title
    k = pop(t, 2.5)
    p.text((W / 2, 120 - (1 - k) * 40), "SNAIL DELIVERY", size=66, fill="#2b2b2b", stroke=10, stroke_fill="#ffffff")
    p.text((W / 2, 196), "fast food, slow snail", size=30, fill="#5c4a2e")
    caption(p, "We deliver... eventually.", size=32)


def s2(p, t, dur):
    p.bg("#ffe8c8")
    for i in range(4):
        p.rect((0, 90 + i * 120, W, 98 + i * 120), fill="#f6d9ae")
    p.rect((0, 600, W, H), fill="#d9a15b")
    p.line([(0, 600), (W, 600)], fill="#a8763a", width=4)
    # wall clock
    clock(p, 880, 170, 58, t, spin=1.0)
    # ringing wall phone
    ring = wobble(t, 6, 12)
    p.rect((160 + ring, 180, 244 + ring, 262), fill="#5c3b2a", outline="#222", radius=8, width=4)
    p.rect((170 + ring, 170, 234 + ring, 196), fill="#e6493d", outline="#222", radius=8, width=3)
    p.line([(200 + ring, 262), (210, 320), (190, 380), (230, 430)], fill="#222", width=3)
    if t < 5:
        for i in range(3):
            rr = 30 + i * 18 + (t * 40) % 18
            p.arc((202 + ring - rr, 220 - rr, 202 + ring + rr, 220 + rr), 300, 60, fill="#d63031", width=3)
    # desk
    p.rect((420, 500, 780, 540), fill="#b07d4a", outline="#222", radius=6, width=4)
    p.rect((450, 540, 480, 600), fill="#8a5f36", outline="#222", width=3)
    p.rect((720, 540, 750, 600), fill="#8a5f36", outline="#222", width=3)
    # notepad and pencil
    p.rect((450, 466, 552, 500), fill="#ffffff", outline="#222", radius=3, width=3)
    for i in range(3):
        p.line([(460, 476 + i * 8), (540, 476 + i * 8)], fill="#99a", width=2)
    p.line([(560, 496), (586, 470)], fill="#f0b429", width=6)
    # snail on the phone
    snail(p, 620, 468, t, s=1.0, mood="happy", headset=True, look=(0, -0.4))
    # speech
    if t < 5.5:
        bubble(p, "One pepperoni, extra hot!", 300, 330, size=28, max_chars=18)
    else:
        bubble(p, "On it! ... -ish.", 760, 380, size=30, max_chars=16)
    caption(p, "Order #1, 2:00 pm.", size=30)


def s3(p, t, dur):
    k = t / dur
    p.bg(mix("#9ad0f5", "#2f3061", k))
    # stars come out
    if k > 0.3:
        for i in range(26):
            x = (i * 397 + 50) % W
            y = (i * 173 + 30) % 300
            tw = 0.5 + 0.5 * math.sin(t * 5 + i)
            p.circle(x, y, 1.5 + tw * 2, fill="#fff7c0")
    sun(p, 1100, 100 + k * 240, r=44, t=t, color=mix("#ffd93b", "#ff9f43", k))
    if k > 0.35:
        p.circle(200, 520 - (k - 0.35) * 520, 42, fill="#f4f4dc", outline="#ddd", width=3)
        p.circle(185, 505, 10, fill="#e6e6c8")
    # the road
    p.rect((0, 560, W, H), fill="#8a8f98")
    p.line([(0, 560), (W, 560)], fill="#5c6068", width=4)
    for i in range(6):
        p.rect((150 + i * 70, 610, 192 + i * 70, 690), fill="#f0f0f0", outline="#cccccc", width=2)
    # the snail, barely moving
    x = 260 + 70 * k
    slime(p, 60, x - 55, 560, t)
    snail(p, x, 524, t, s=0.9, cap=True, box=True, mood="happy")
    # a turtle overtakes it twice
    for i, tt in enumerate((2.0, 5.6)):
        k2 = (t - tt) / 1.1
        if 0 <= k2 < 1.15:
            tx = -160 + k2 * 1650
            turtle(p, tx, 536, t, s=1.0)
            for j in range(4):
                p.line([(tx - 70 - j * 26, 546 + j * 9), (tx - 130 - j * 26, 546 + j * 9)], fill="#ffffff", width=4)
    # a floating clock, spinning way too fast
    clock(p, 920, 160, 54, t, spin=1.2)
    # calendar pages flying off
    for i in range(4):
        ph = (t * 0.7 + i * 0.25) % 1
        px = 1130 + math.sin(ph * 6 + i) * 30
        py = 320 - ph * 180
        p.rect((px - 24, py - 14, px + 24, py + 14), fill="#ffffff", outline="#222", radius=3, width=2)
        p.text((px, py), ("MON", "TUE", "WED", "THU")[i], size=14, fill="#222")
    bubble(p, "Making great time!", x + 40, 430, size=28, max_chars=18)
    caption(p, "Six hours later.", size=32)


def s4(p, t, dur):
    p.bg("#ffd8a8")
    p.rect((0, 600, W, H), fill="#e8b04b")
    clock(p, 300, 170, 62, t, spin=1.6)
    # window, day and night flickering
    wx, wy = 1000, 220
    night = int(t / 1.25) % 2 == 1
    p.rect((wx - 120, wy - 100, wx + 120, wy + 100), fill="#2b2b4a" if night else "#9ad0f5", outline="#222", radius=6, width=4)
    if night:
        p.circle(wx - 40, wy - 40, 26, fill="#f4f4dc")
        for i in range(6):
            p.circle(wx + (i * 53) % 200 - 100, wy + (i * 31) % 140 - 70, 2.5, fill="#fff7c0")
    else:
        p.circle(wx - 40, wy - 40, 24, fill="#ffd93b", outline="#e0a800", width=3)
    p.line([(wx, wy - 100), (wx, wy + 100)], fill="#222", width=4)
    p.line([(wx - 120, wy), (wx + 120, wy)], fill="#222", width=4)
    # calendar on the wall, pages flapping
    p.rect((1060, 380, 1180, 470), fill="#ffffff", outline="#222", radius=4, width=3)
    p.rect((1060, 380, 1180, 404), fill="#e6493d", outline="#222", radius=4, width=3)
    p.text((1120, 438), "2024", size=22, fill="#222")
    flap = wobble(t, 12, 3)
    p.poly([(1064, 404), (1176, 404), (1170 + flap, 420), (1070 + flap, 420)], fill="#f0f0f0", outline="#222", width=2)
    # the table
    p.rect((300, 500, 980, 540), fill="#b07d4a", outline="#222", radius=8, width=4)
    p.rect((330, 540, 360, 610), fill="#8a5f36", outline="#222", width=3)
    p.rect((920, 540, 950, 610), fill="#8a5f36", outline="#222", width=3)
    # plate with crumbs
    p.ellipse((600, 468, 700, 504), fill="#ffffff", outline="#222", width=3)
    for i in range(5):
        p.circle(620 + i * 15, 486, 3, fill="#c9a15b")
    # customer, getting hungrier
    mood = "happy" if t < 3 else "o" if t < 5 else "sad" if t < 8 else "scream"
    cy = 430 + hop(t, 4)
    CUSTOMER.draw(p, 650, cy, t, mood=mood, squash=1 - 0.04 * abs(math.sin(t * 4)))
    beard = max(0.0, min(1.0, (t - 2) / 6))
    if beard > 0:
        bl = 50 * beard
        p.poly(
            [(605, 452), (695, 452), (688, 452 + bl * 0.7), (650, 452 + bl), (612, 452 + bl * 0.6)],
            fill="#e8e8e8",
            outline="#c8c8c8",
            width=2,
        )
    # fork tapping the plate
    fx, fy = 560 + wobble(t, 3, 6), 470
    p.line([(fx, fy), (fx - 26, fy + 30)], fill="#9aa5b1", width=5)
    for i in range(3):
        p.line([(fx - 6 + i * 5, fy + 2), (fx - 12 + i * 5, fy + 12)], fill="#9aa5b1", width=3)
    # tummy growl
    if t > 2.5:
        p.text((820 + wobble(t, 10, 6), 380), "GRRRR", size=26 + 6 * abs(math.sin(t * 3)), fill="#c0392b")
    if t > 6:
        bubble(p, "ANY DAY NOW!", 650, 300, size=30, max_chars=14)
    caption(p, "The customer waits.", size=30)


def s5(p, t, dur):
    p.bg("#8a7ac0")
    p.circle(160, 110, 46, fill="#f4f4dc", outline="#ddd", width=3)
    for i in range(20):
        x = (i * 301 + 90) % W
        y = (i * 131 + 40) % 260
        p.circle(x, y, 1.5 + abs(math.sin(t * 4 + i)) * 2, fill="#fff7c0")
    # house wall
    p.rect((0, 240, W, 570), fill="#c9a9e8")
    p.rect((0, 236, W, 268), fill="#8a6ab8")
    ground(p, 570, "#7a6aa8")
    # door
    p.rect((520, 320, 760, 570), fill="#ffe8a8" if t > 5 else "#8a5a3a", outline="#222", width=5)
    if t <= 5:
        p.rect((540, 350, 740, 545), fill="#7a4a2a", outline="#222", radius=4, width=3)
        p.circle(720, 450, 8, fill="#f0b429", outline="#222", width=2)
    else:
        k = min(1.0, (t - 5) / 0.7)
        dx = 240 * (1 - k)
        p.poly([(520, 320), (520 + dx, 320 + 60 * k), (520 + dx, 570 - 40 * k), (520, 570)], fill="#8a5a3a", outline="#222", width=4)
        CUSTOMER.draw(p, 660, 470 + hop(t, 4), t, mood="scream" if t > 7 else "o")
    # knocking
    if 3.6 < t < 5:
        for i in range(3):
            rr = 20 + i * 14 + (t * 30) % 14
            p.arc((505 - rr, 440 - rr, 505 + rr, 440 + rr), 120, 240, fill="#ffffff", width=3)
    # the snail finally arrives
    x = -120 + 585 * ease_out(min(1.0, t / 4.0))
    if t > 3.5:
        dust(p, x - 90, 561, t, n=4)
    slime(p, -40, x - 60, 566, t)
    snail(p, x, 530, t, s=1.0, cap=True, box=True, beard=1.0, mood="happy" if t < 7 else "sad")
    # dialogue
    if 4.6 < t < 7.2:
        bubble(p, "SNAIL EXPRESS!", 330, 330, size=30, max_chars=16)
    if t > 7.2:
        bubble(p, "It's been TWO YEARS!", 960, 300, size=30, max_chars=14)
    if t > 8.8:
        bubble(p, "Traffic.", 300, 250, size=28, max_chars=12)
    if t < 4.5:
        caption(p, "Two years later...", size=32)


def s6(p, t, dur):
    p.bg("#ffe3ec")
    p.rect((0, 560, W, H), fill="#f0a0b8")
    p.line([(0, 560), (W, 560)], fill="#d97a9a", width=4)
    clock(p, 1140, 120, 46, t, spin=1.0)
    # table
    p.rect((300, 480, 980, 520), fill="#b07d4a", outline="#222", radius=8, width=4)
    p.rect((330, 520, 360, 600), fill="#8a5f36", outline="#222", width=3)
    p.rect((920, 520, 950, 600), fill="#8a5f36", outline="#222", width=3)
    # open pizza box
    p.poly([(520, 400), (880, 400), (840, 310), (560, 310)], fill="#ffe8c8", outline="#222", width=4)
    p.rect((520, 400, 880, 452), fill="#f2d49b", outline="#222", width=4)
    # the pizza
    p.circle(700, 430, 54, fill="#f2c14e", outline="#c98a2b", width=3)
    p.circle(700, 430, 46, fill="#ffd166")
    for i in range(7):
        a = i / 7 * math.tau + 0.4
        px, py = 700 + math.cos(a) * 32, 430 + math.sin(a) * 30
        p.circle(px, py, 8, fill="#d64545", outline="#a52a2a", width=2)
    for i in range(4):
        dx = 660 + i * 22
        p.ellipse((dx, 474, dx + 12, 486 + 4 * math.sin(t * 3 + i)), fill="#ffd166")
    p.rect((520, 452, 880, 480), fill="#f2d49b", outline="#222", width=4)
    # steam
    for i in range(4):
        k = (t * 0.8 + i / 4) % 1
        sy = 400 - k * 90
        sx = 700 + math.sin(t * 4 + i * 2) * 16 + (i - 1.5) * 22
        p.circle(sx, sy, 6 + k * 7, fill="#ffffff")
    # a stack of empty boxes behind the snail
    for i in range(3):
        p.rect((150, 540 - i * 20, 290, 560 - i * 20), fill="#f2d49b", outline="#222", radius=4, width=3)
    # the snail, covered in crumbs
    snail(p, 400, 530, t, s=0.95, mood="happy", cap=True)
    for i in range(5):
        p.circle(452 + i * 8, 512 + (i % 2) * 6, 3, fill="#c0392b")
    # the customer
    CUSTOMER.draw(p, 1060, 470 + hop(t, 5), t, mood="happy" if t < 6.5 else "scream", arm_up=0.5)
    # the conversation
    if t < 3.4:
        bubble(p, "It's... hot and fresh?!", 1030, 330, size=29, max_chars=15)
    elif t < 6.4:
        bubble(p, "Shell oven. 400 degrees.", 330, 350, size=28, max_chars=16)
    elif t < 8.4:
        bubble(p, "Then what took two years?!", 1020, 330, size=28, max_chars=15)
    else:
        bubble(p, "I stopped for a snack.", 330, 350, size=29, max_chars=16)
    if t > 8.4:
        caption(p, "Five stars. Would wait again.", size=30)
    else:
        caption(p, "Two years. One pizza.", size=30)


SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
# Snail = am_onyx (slow and deadpan), customer = af_heart.
LINES = [
    (10.3, "One pepperoni, extra hot!", "af_heart"),
    (15.6, "On it! ... ish.", "am_onyx", 0.9),
    (20.4, "Making great time!", "am_onyx"),
    (36.0, "ANY DAY NOW!", "af_heart", 1.1),
    (44.6, "SNAIL EXPRESS!", "am_onyx", 1.15),
    (47.2, "It's been TWO YEARS!", "af_heart", 1.1),
    (48.9, "Traffic.", "am_onyx", 0.85),
    (50.3, "It's... hot and fresh?!", "af_heart"),
    (53.4, "Shell oven. 400 degrees.", "am_onyx"),
    (56.4, "Then what took two years?!", "af_heart", 1.15),
    (58.3, "I stopped for a snack.", "am_onyx", 1.15),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
