"""Cartoon 10 - Penguin Dance: a penguin tries to learn the Flamingo Spin.
Every attempt flops. Then one lands."""

import math

from cartoon_lib import W, H, Buddy, bubble, burst, caption, confetti, dust, ease, ease_out, hop, mix, pop, sparkles, wobble

TITLE = "Penguin Dance"

SEAL = Buddy("#9aa5b1", r=44, blush="#ffb3c1")
SEAL_PARTY = Buddy("#9aa5b1", r=44, hat="party", blush="#ffb3c1")


# ---------------------------------------------------------------- scenery
def sky_gradient(p, top, bottom, n=14):
    for i in range(n):
        p.rect((0, i * H / n, W, (i + 1) * H / n + 1), fill=mix(top, bottom, i / (n - 1)))


def snow(p, t, n=34, wind=0.0, color="#ffffff"):
    for i in range(n):
        x = (i * 137 + t * (26 + (i % 4) * 18) + wind * t * 120) % (W + 60) - 30
        y = (i * 89 + t * (50 + (i % 3) * 25)) % (H + 40) - 20
        p.circle(x, y, 2 + (i % 3) * 1.5, fill=color)


def snowfield(p, t, top="#8fd0ff", bot="#e8f6ff", ground="#f4fbff", hill="#d8eefc", mountain="#c8e4f7"):
    sky_gradient(p, top, bot)
    # mountains
    p.poly([(0, 500), (180, 330), (380, 500)], fill=mountain)
    p.poly([(260, 500), (500, 300), (740, 500)], fill="#d4eafa")
    p.poly([(620, 500), (880, 350), (1140, 500)], fill=mountain)
    for mx, my in ((180, 330), (500, 300), (880, 350)):
        p.poly([(mx - 45, my + 38), (mx, my), (mx + 45, my + 38), (mx + 18, my + 30), (mx, my + 42), (mx - 18, my + 30)], fill="#ffffff")
    # snow ground
    p.rect((0, 500, W, H), fill=ground)
    p.ellipse((-260, 460, 520, 600), fill=hill)
    p.ellipse((520, 470, 1400, 620), fill=hill)
    p.ellipse((80, 520, 600, 660), fill=ground)


def aurora(p, t):
    for k in range(3):
        pts = [(x, 90 + k * 46 + math.sin(x * 0.008 + t * 0.8 + k * 2) * 26 + math.sin(x * 0.02 - t) * 8) for x in range(0, W + 1, 40)]
        p.line(pts, fill=["#5cffb1", "#7ad7ff", "#c98bff"][k], width=24 - k * 6)


def ice_block(p, x, y, t, s=1.0):
    p.poly([(x - 70 * s, y), (x - 50 * s, y - 40 * s), (x + 50 * s, y - 40 * s), (x + 70 * s, y)], fill="#cdeefc", outline="#7cc4ee", width=3)
    p.poly([(x - 50 * s, y - 40 * s), (x + 50 * s, y - 40 * s), (x + 36 * s, y - 62 * s), (x - 36 * s, y - 62 * s)], fill="#e8f8ff", outline="#7cc4ee", width=3)
    p.line([(x - 30 * s, y - 12 * s), (x - 10 * s, y - 12 * s)], fill="#ffffff", width=3)
    p.line([(x + 12 * s, y - 26 * s), (x + 34 * s, y - 26 * s)], fill="#ffffff", width=3)


def notes(p, x, y, t, n=3, wind=0.0):
    for i in range(n):
        ph = (t * 0.6 + i / n) % 1.0
        nx = x + math.sin(t * 2 + i * 2) * 30 + ph * wind * 260
        ny = y - ph * 150
        note(p, nx, ny, 1.0 - ph * 0.3)


def note(p, x, y, s=1.0, color="#222"):
    p.ellipse((x - 8 * s, y - 6 * s, x + 4 * s, y + 6 * s), fill=color)
    p.line([(x + 3 * s, y), (x + 3 * s, y - 30 * s)], fill=color, width=3)
    p.line([(x + 3 * s, y - 30 * s), (x + 14 * s, y - 21 * s)], fill=color, width=3)


def boombox(p, x, y, t, shake=1.0, notes_on=True):
    ox = wobble(t, 3 * shake, 9)
    p.rect((x - 58 + ox, y - 42, x + 58 + ox, y + 30), fill="#555566", outline="#222", radius=10, width=4)
    p.circle(x - 30 + ox, y - 4, 18, fill="#333344", outline="#222", width=3)
    p.circle(x + 30 + ox, y - 4, 18, fill="#333344", outline="#222", width=3)
    p.circle(x - 30 + ox, y - 4, 6 + 2 * math.sin(t * 8), fill="#8899aa")
    p.circle(x + 30 + ox, y - 4, 6 + 2 * math.sin(t * 8 + 1), fill="#8899aa")
    p.rect((x - 20 + ox, y - 32, x + 20 + ox, y - 12), fill="#8fd0ff", outline="#222", radius=3, width=2)
    p.line([(x - 26 + ox, y - 42), (x - 16 + ox, y - 64)], fill="#222", width=4)
    p.circle(x - 16 + ox, y - 66, 5, fill="#ff595e")
    if notes_on:
        notes(p, x + 40, y - 70, t)


def poster(p, x, y, t):
    p.rect((x - 92, y - 124, x + 92, y + 124), fill="#fffbe8", outline="#222", radius=6, width=4)
    p.text((x, y - 96), "THE", size=20)
    p.text((x, y - 70), "FLAMINGO", size=24)
    p.text((x, y - 42), "SPIN!", size=28, fill="#d6336c")
    # flamingo
    p.line([(x, y + 76), (x, y + 108)], fill="#ff9ec9", width=5)
    p.line([(x, y + 84), (x - 16, y + 100)], fill="#ff9ec9", width=5)
    p.circle(x, y + 114, 11, fill="#e8f6ff")
    p.circle(x + 4, y + 56, 22, fill="#ff9ec9", outline="#222", width=3)
    p.line([(x + 12, y + 44), (x + 20, y - 2), (x + 10, y - 12)], fill="#ff9ec9", width=8)
    p.circle(x + 8, y - 14, 8, fill="#ff9ec9", outline="#222", width=2)
    p.line([(x + 12, y - 14), (x + 22, y - 12)], fill="#222", width=2)


# ---------------------------------------------------------------- the stars
def penguin(p, x, y, t, s=1.0, mood="happy", pose="stand", spin=0.0, squash=1.0, tutu=False):
    facing = math.cos(spin) if spin else 1.0
    bob = math.sin(t * 3) * 2.5 * s
    yy = y + bob
    # feet
    if pose in ("stand", "balance", "hero"):
        for side in (-1, 1):
            if pose == "balance" and side == 1:
                continue
            p.ellipse((x + side * 18 * s - 14 * s, yy + 58 * s, x + side * 18 * s + 14 * s, yy + 80 * s), fill="#ff9e3d", outline="#222", width=3)
        if pose == "balance":
            p.line([(x + 20 * s, yy + 58 * s), (x + 34 * s, yy + 26 * s)], fill="#ff9e3d", width=int(8 * s))
            p.ellipse((x + 28 * s, yy + 12 * s, x + 48 * s, yy + 30 * s), fill="#ff9e3d", outline="#222", width=2)
    # body
    bw = 46 * s * max(0.26, abs(facing))
    bh = 76 * s * squash
    p.ellipse((x - bw, yy - bh, x + bw, yy + bh), fill="#2b2b3a", outline="#111", width=4)
    # belly
    if facing > 0.1:
        p.ellipse((x - 30 * s * min(1.0, abs(facing)), yy - 22 * s, x + 30 * s * min(1.0, abs(facing)), yy + 60 * s), fill="#ffffff")
    else:
        p.ellipse((x - 10 * s, yy + 46 * s, x + 10 * s, yy + 66 * s), fill="#2b2b3a", outline="#111", width=2)
    # tutu
    if tutu:
        p.ellipse((x - 52 * s, yy + 16 * s, x + 52 * s, yy + 46 * s), fill="#ffb3d9", outline="#d65c92", width=3)
        for k in range(5):
            p.arc((x - 52 * s + k * 20 * s, yy + 10 * s, x - 12 * s + k * 20 * s, yy + 40 * s), 180, 360, fill="#ffd6ec", width=3)
    # flippers
    if pose == "hero":
        p.line([(x + 26 * s, yy - 24 * s), (x + 70 * s, yy - 96 * s)], fill="#2b2b3a", width=int(14 * s))
        p.circle(x + 70 * s, yy - 96 * s, 8 * s, fill="#2b2b3a", outline="#111", width=2)
        p.line([(x - 26 * s, yy - 16 * s), (x - 62 * s, yy + 20 * s)], fill="#2b2b3a", width=int(14 * s))
    else:
        for side in (-1, 1):
            flap = math.sin(t * 4 + side) * 5
            fx = x + side * 55 * s
            p.ellipse((fx - 14 * s, yy - 10 * s + flap, fx + 14 * s, yy + 42 * s + flap), fill="#2b2b3a", outline="#111", width=3)
    # face
    if facing > 0.1:
        ey = yy - 36 * s
        for side in (-1, 1):
            ex = x + side * 15 * s * min(1.0, abs(facing))
            if mood == "dizzy":
                for k in range(3):
                    rr = (9 - k * 3) * s
                    p.arc((ex - rr, ey - rr, ex + rr, ey + rr), 0, 320, fill="#222", width=2)
            elif mood == "proud":
                p.arc((ex - 10 * s, ey - 8 * s, ex + 10 * s, ey + 8 * s), 200, 340, fill="#222", width=3)
            else:
                p.circle(ex, ey, 9 * s, fill="white", outline="#222", width=2)
                p.circle(ex + facing * 2, ey + 2, 4 * s, fill="#222")
        # beak
        p.poly([(x - 10 * s, yy - 16 * s), (x + 10 * s, yy - 16 * s), (x, yy + 4 * s)], fill="#ff9e3d", outline="#222", width=2)
        if mood == "determined":
            for side in (-1, 1):
                p.line([(x + side * 24 * s, yy - 54 * s), (x + side * 8 * s, yy - 47 * s)], fill="#222", width=3)
    # spin swoosh
    if spin and abs(math.sin(spin)) > 0.6:
        for k in range(2):
            p.arc((x - 70 * s, yy - 50 + k * 30, x + 70 * s, yy + 50 + k * 30), 0, 180, fill="#bfeaff", width=3)


def flop(p, x, y, t, s=1.0):
    p.ellipse((x - 70 * s, y - 22 * s, x + 52 * s, y + 26 * s), fill="#2b2b3a", outline="#111", width=4)
    p.ellipse((x - 48 * s, y - 10 * s, x + 6 * s, y + 20 * s), fill="#ffffff")
    # feet up
    for side in (-1, 1):
        fx = x - 20 * s + side * 20 * s
        fy = y - 52 * s + math.sin(t * 6 + side) * 5
        p.ellipse((fx - 12 * s, fy, fx + 12 * s, fy + 26 * s), fill="#ff9e3d", outline="#222", width=3)
        for k in (-1, 0, 1):
            p.line([(fx + k * 6 * s, fy + 18 * s), (fx + k * 7 * s, fy + 26 * s)], fill="#222", width=2)
    # spiralled eyes
    for side in (-1, 1):
        ex, ey = x + 10 * s + side * 12 * s, y - 2 * s
        p.arc((ex - 7 * s, ey - 7 * s, ex + 7 * s, ey + 7 * s), 0, 320, fill="#222", width=2)
    # snow mound
    p.ellipse((x - 84 * s, y + 8 * s, x + 60 * s, y + 48 * s), fill="#ffffff", outline="#d8eefc", width=3)


def feet_out(p, x, y, t, s=1.0):
    p.ellipse((x - 110 * s, y - 46 * s, x + 110 * s, y + 54 * s), fill="#ffffff", outline="#d8eefc", width=4)
    for side in (-1, 1):
        wob = math.sin(t * 7 + side * 2) * 8
        p.ellipse((x + side * 26 * s - 14 * s, y - 66 * s + wob, x + side * 26 * s + 14 * s, y - 30 * s + wob), fill="#ff9e3d", outline="#222", width=3)


def judge(p, x, y, t, score="?", flip=0.0, mood="smirk", party=False):
    who = SEAL_PARTY if party else SEAL
    who.draw(p, x, y + math.sin(t * 2) * 3, t, mood=mood, arm_up=0.35)
    h = 28 * max(0.08, abs(math.cos(flip)))
    p.rect((x + 34, y - 96 - h / 2, x + 116, y - 96 + h / 2), fill="#ffffff", outline="#222", radius=6, width=3)
    if abs(math.cos(flip)) > 0.4:
        p.text((x + 75, y - 96), score, size=min(20, h * 0.62), fill="#d6336c")


# ---------------------------------------------------------------- scenes
def s1(p, t, dur):
    snowfield(p, t)
    boombox(p, 220, 520, t)
    poster(p, 1080, 300, t)
    judge(p, 900, 470, t, "?", mood="smirk")
    # the penguin limbers up
    k = ease(min(1.0, t / 2.5))
    pose = "stand" if t < 4 else "balance"
    penguin(p, 560, 470, t, s=1.0, mood="determined", pose=pose)
    if t > 1.2:
        bubble(p, "Today I master...", 540, 320, size=26, max_chars=14)
    if t > 3.5:
        bubble(p, "THE FLAMINGO SPIN.", 560, 240, size=28, max_chars=12)
    if t > 5.5:
        caption(p, "Step 1: watch the move. Step 2: ???")
    snow(p, t)


def s2(p, t, dur):
    snowfield(p, t, top="#a8d8ff", bot="#f0faff")
    boombox(p, 210, 520, t)
    judge(p, 1010, 470, t, "2/10" if t > 5.5 else "?", flip=0 if t < 5.5 else (t - 5.5) * 5, mood="smirk")
    if t < 4.6:
        penguin(p, 620, 460, t, mood="determined", pose="balance", squash=1 + 0.06 * math.sin(t * 6))
        if t > 2.5:
            bubble(p, "Wobble... wobble...", 620, 300, size=26, max_chars=13)
    else:
        flop(p, 640, 510, t)
        if t > 4.6 and t < 6:
            burst(p, 640, 380, "SPLAT!", t=t, size=40, fill="#ffffff", outline="#7cc4ee")
        if t > 6.5:
            bubble(p, "I meant to do that.", 660, 330, size=25, max_chars=14)
    snow(p, t)
    caption(p, "Attempt 1: the flamingo has one leg. The penguin has two left feet.")


def s3(p, t, dur):
    snowfield(p, t, top="#ffb98f", bot="#ffe8d0", ground="#f8f2ff", hill="#e8d8f4", mountain="#e0b8d8")
    judge(p, 1110, 460, t, "1/10" if t > 5.2 else "?", flip=0 if t < 5.2 else (t - 5.2) * 5, mood="smirk")
    # snowman
    sx = 950
    if t < 4.6:
        p.circle(sx, 530, 44, fill="#ffffff", outline="#cfe8f7", width=4)
        p.circle(sx, 462, 32, fill="#ffffff", outline="#cfe8f7", width=4)
        p.circle(sx, 410, 24, fill="#ffffff", outline="#cfe8f7", width=4)
        p.circle(sx - 8, 404, 3, fill="#222")
        p.circle(sx + 8, 404, 3, fill="#222")
        p.poly([(sx, 414), (sx + 18, 418), (sx, 422)], fill="#ff9e3d")
        p.rect((sx - 26, 386, sx + 26, 396), fill="#222")
        p.rect((sx - 18, 366, sx + 18, 386), fill="#222")
        p.line([(sx - 40, 462), (sx - 66, 444)], fill="#8a6134", width=4)
        p.line([(sx + 40, 462), (sx + 66, 476)], fill="#8a6134", width=4)
    else:
        age = t - 4.6
        for i in range(8):
            a = i * 0.8
            bx = sx + math.cos(a) * 140 * age
            by = 450 + math.sin(a) * 90 * age - 160 * age + 220 * age * age
            p.circle(bx, by, 14 - age * 1.5, fill="#ffffff", outline="#cfe8f7", width=2)
        p.circle(sx, 530, 44, fill="#ffffff", outline="#cfe8f7", width=4)
        if t > 5.2 and t < 7:
            burst(p, sx, 380, "CRASH!", t=t, size=44, fill="#ffffff", outline="#7cc4ee")
        feet_out(p, 880, 545, t)
        if t > 7:
            bubble(p, "Worth it.", 880, 400, size=26, max_chars=10)
    # the sliding penguin
    if t < 3:
        penguin(p, 300, 470, t, mood="determined", spin=t * 7, tutu=True)
    elif t < 4.6:
        px = 300 + ease_out((t - 3) / 1.6) * 560
        penguin(p, px, 470, t, mood="dizzy", spin=t * 14, tutu=True)
        for k in range(3):
            p.line([(px - 80 - k * 18, 440 + k * 20), (px - 40 - k * 18, 440 + k * 20)], fill="#ffffff", width=4)
    snow(p, t)
    if t < 3:
        caption(p, "Attempt 2: this time, with feeling.")


def s4(p, t, dur):
    snowfield(p, t, top="#1b2b5c", bot="#4a5a9c", ground="#e8f2ff", hill="#cfe0f8", mountain="#2b3b78")
    aurora(p, t)
    p.circle(1080, 140, 40, fill="#fff3b0")
    p.circle(1000, 110, 4, fill="#fff8d0")
    p.circle(880, 250, 3, fill="#fff8d0")
    p.circle(200, 160, 3, fill="#fff8d0")
    ice_block(p, 640, 540, t)
    judge(p, 1080, 500, t, "0.5" if t > 6.6 else "?", flip=0 if t < 6.6 else (t - 6.6) * 5, mood="smirk")
    boombox(p, 180, 540, t, shake=0.6)
    if t < 5.2:
        spin = t * 9
        penguin(p, 640, 395, t, mood="happy" if t > 2.5 else "determined", spin=spin, squash=1 + 0.05 * math.sin(t * 9))
        if t > 2.8:
            sparkles(p, 640, 380, t, n=6, spread=90)
            bubble(p, "I'm doing it!", 640, 260, size=28, max_chars=13)
    else:
        feet_out(p, 640, 570, t, s=1.1)
        if t > 6.6:
            bubble(p, "AGAIN!", 640, 440, size=32, max_chars=8)
    snow(p, t)
    caption(p, "Attempt 3: briefly magnificent.")


def s5(p, t, dur):
    snowfield(p, t, top="#5a6a8a", bot="#a8b8c8", ground="#f0f6ff", hill="#d0e0f0", mountain="#7a8aa8")
    # blizzard streaks
    for i in range(14):
        wx = (i * 97 + t * 420) % 1400 - 100
        wy = (i * 61 + t * 190) % 720
        p.line([(wx, wy), (wx - 60, wy + 14)], fill="#ffffff", width=3)
    judge(p, 1080, 480, t, "10?" if t > 6 else "?", flip=(t * 4) % 6.28 if t > 6 else 0, mood="happy" if t > 6 else "smirk")
    boombox(p, 230, 560, t, shake=2.0)
    # tornado swirl around the penguin
    for i in range(5):
        pts = [(640 + math.cos(t * 6 + i + j * 0.5) * (60 + j * 16), 560 - j * 22 - i * 10) for j in range(6)]
        p.line(pts, fill="#ffffff", width=3)
    penguin(p, 640, 480 + math.sin(t * 5) * 12, t, mood="dizzy", spin=t * 18, squash=0.9 + 0.15 * math.sin(t * 12))
    if t > 4:
        burst(p, 640, 320, "WOBBLE!", t=t, size=40, fill="#ffffff", outline="#7cc4ee")
    if t > 6.5:
        bubble(p, "The wind is helping!", 640, 240, size=26, max_chars=14)
    snow(p, t, n=50, wind=2.0)
    caption(p, "Attempt 4: the blizzard tried to help.")


def s6(p, t, dur):
    snowfield(p, t, top="#ffd1a1", bot="#fff6e0", ground="#fffaf0", hill="#ffe8d0", mountain="#ffc8a0")
    p.circle(1040, 150, 46, fill="#ffe08a")
    landed = t > 5.5
    if not landed:
        spin = t * 6.5
        penguin(p, 640, 470, t, mood="determined", spin=spin, squash=1 + 0.06 * math.sin(t * 7))
        if t > 2:
            bubble(p, "Breathe... spin... breathe...", 640, 280, size=24, max_chars=16)
    else:
        confetti(p, t, n=36, seed=4)
        judge(p, 1030, 480, t, "10!", flip=0, mood="happy", party=True)
        if t <= 8.6:
            tremble = min(1.0, (t - 5.5) / 3.5) * 4
            penguin(p, 640, 470 + wobble(t, tremble, 6), t, mood="proud", pose="hero", squash=1 + 0.02 * math.sin(t * 10))
            sparkles(p, 640, 400, t, n=8, spread=140)
            bubble(p, "Nailed it.", 640, 300, size=34, max_chars=10)
        else:
            flop(p, 640, min(540, 500 + (t - 8.6) * 90), t, s=0.95)
            # the snowflake that did it
            p.circle(600, 532, 3, fill="#ffffff", outline="#7cc4ee", width=2)
            for k in range(6):
                a = k / 6 * math.tau
                p.line([(600, 532), (600 + math.cos(a) * 12, 532 + math.sin(a) * 12)], fill="#bfeaff", width=2)
    snow(p, t, n=20)
    caption(p, "The spin: mastered. The standing: pending.")


SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
LINES = [
    (1.5, "Today I master...", "am_puck"),
    (3.9, "The Flamingo Spin!", "am_puck", 1.05),
    (12.8, "Wobble... wobble...", "am_puck", 0.95),
    (16.8, "I meant to do that.", "am_puck"),
    (27.3, "Worth it.", "am_puck", 0.9),
    (32.9, "I'm doing it!", "am_puck", 1.05),
    (36.8, "Again!", "am_puck", 1.1),
    (46.6, "The wind is helping!", "am_puck", 1.05),
    (52.2, "Breathe... spin... breathe...", "am_puck", 0.9),
    (55.8, "Nailed it.", "am_puck", 0.95),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
