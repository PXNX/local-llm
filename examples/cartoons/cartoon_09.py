"""Cartoon 09 - Cactus Hug: a grumpy cactus refuses a hug from a balloon,
then the balloon pops and the cactus misses it."""

import math

from cartoon_lib import W, H, Buddy, bubble, burst, caption, cloud, dust, hop, mix, pop, sparkles, sun, wobble

TITLE = "Cactus Hug"

GREEN = "#5aa857"
RED = "#ff595e"


# ---------------------------------------------------------------- props
def sky_gradient(p, top, bottom, n=14):
    for i in range(n):
        p.rect((0, i * H / n, W, (i + 1) * H / n + 1), fill=mix(top, bottom, i / (n - 1)))


def desert(p, t, top="#8fd0ff", bot="#ffe3b0", sun_xy=(1080, 130), sun_r=50, sun_color="#ffd93b", sand="#f0b96b", cloud_color="#ffffff", rocks="#c98f4e"):
    sky_gradient(p, top, bot)
    sun(p, sun_xy[0], sun_xy[1], r=sun_r, t=t, color=sun_color)
    cloud(p, 260, 120, 0.9, t, color=cloud_color)
    cloud(p, 720, 90, 0.7, t + 1.7, color=cloud_color)
    # far rocks
    p.ellipse((-120, 470, 330, 590), fill=rocks)
    p.ellipse((900, 490, 1330, 610), fill=rocks)
    # sand
    p.rect((0, 545, W, H), fill=sand)
    p.ellipse((-260, 470, 460, 640), fill=sand)
    p.ellipse((640, 480, 1420, 660), fill=sand)
    # distance saguaros
    far_cactus(p, 200, 470, 0.8)
    far_cactus(p, 1120, 450, 1.0)
    # speckles
    for i in range(18):
        sx = (i * 137 + 60) % W
        sy = 590 + (i * 53) % 110
        p.line([(sx, sy), (sx + 14, sy)], fill=mix(sand, "#000000", 0.12), width=2)


def far_cactus(p, x, y, s=1.0, color="#7a9e5e"):
    p.rect((x - 12 * s, y - 120 * s, x + 12 * s, y), fill=color, radius=10 * s)
    p.rect((x - 52 * s, y - 80 * s, x - 8 * s, y - 62 * s), fill=color, radius=9 * s)
    p.rect((x - 52 * s, y - 118 * s, x - 34 * s, y - 62 * s), fill=color, radius=9 * s)
    p.rect((x + 8 * s, y - 100 * s, x + 52 * s, y - 82 * s), fill=color, radius=9 * s)
    p.rect((x + 34 * s, y - 138 * s, x + 52 * s, y - 82 * s), fill=color, radius=9 * s)


def _limb(p, pts, color, width=30):
    p.line(pts, fill="#222", width=width + 6)
    p.line(pts, fill=color, width=width)
    for ax, ay in (pts[0], pts[-1]):
        p.circle(ax, ay, width / 2 + 3, fill="#222")
        p.circle(ax, ay, width / 2, fill=color)


def cactus(p, x, y, t=0.0, s=1.0, mood="grumpy", spikes=1.0, flower=True, look=0.0, lean=0.0, arms=None):
    """A grumpy saguaro. y is the middle of the trunk."""
    x += lean * 8
    sway = math.sin(t * 1.5) * 2.5
    pose = arms or mood
    # arms behind the trunk
    if pose == "hug":
        _limb(p, [(x - 20 * s, y - 15 * s), (x - 100 * s, y - 25 * s), (x - 112 * s, y - 88 * s)], GREEN, width=int(28 * s))
        _limb(p, [(x + 20 * s, y - 15 * s), (x + 100 * s, y - 25 * s), (x + 112 * s, y - 88 * s)], GREEN, width=int(28 * s))
    elif pose == "angry":
        _limb(p, [(x - 20 * s, y + 24 * s), (x - 78 * s, y + 20 * s), (x - 70 * s, y - 28 * s)], GREEN, width=int(28 * s))
        _limb(p, [(x + 20 * s, y + 24 * s), (x + 78 * s, y + 20 * s), (x + 70 * s, y - 28 * s)], GREEN, width=int(28 * s))
    elif pose == "sad":
        _limb(p, [(x - 20 * s, y - 6 * s), (x - 74 * s, y - 14 * s), (x - 74 * s, y + 38 * s)], GREEN, width=int(28 * s))
        _limb(p, [(x + 20 * s, y - 6 * s), (x + 74 * s, y - 14 * s), (x + 74 * s, y + 38 * s)], GREEN, width=int(28 * s))
    else:
        _limb(p, [(x - 20 * s, y - 12 * s), (x - 76 * s, y - 12 * s + sway), (x - 76 * s, y - 72 * s)], GREEN, width=int(28 * s))
        _limb(p, [(x + 20 * s, y - 12 * s), (x + 76 * s, y - 12 * s + sway), (x + 76 * s, y - 72 * s)], GREEN, width=int(28 * s))
    # trunk
    p.rect((x - 38 * s, y - 128 * s, x + 38 * s, y + 128 * s), fill=GREEN, outline="#222", radius=30 * s, width=4)
    # ridges
    for k in (-1, 0, 1):
        p.line([(x + k * 18 * s, y - 108 * s), (x + k * 18 * s, y + 106 * s)], fill="#4f964b", width=3)
    # spikes
    for i in range(8):
        yy = y - 104 * s + i * 30 * s
        for side in (-1, 1):
            bx = x + side * 37 * s
            ln = (11 + 4 * math.sin(i * 2.1 + t * 3)) * spikes * s
            p.line([(bx, yy), (bx + side * ln, yy - 12 * s)], fill="#e8f5d8", width=3)
            p.line([(bx, yy + 5 * s), (bx + side * ln * 0.8, yy + 14 * s)], fill="#e8f5d8", width=3)
    # face
    fx = x + look * 14 * s
    ey = y - 58 * s
    for side in (-1, 1):
        ex = fx + side * 18 * s
        if mood == "shock":
            p.circle(ex, ey, 15 * s, fill="white", outline="#222", width=3)
            p.circle(ex, ey + 2 * s, 5 * s, fill="#222")
        elif mood == "happy":
            p.arc((ex - 13 * s, ey - 10 * s, ex + 13 * s, ey + 8 * s), 200, 340, fill="#222", width=4)
        else:
            p.circle(ex, ey, 11 * s, fill="white", outline="#222", width=3)
            p.circle(ex + look * 4 * s, ey + 3 * s, 5 * s, fill="#222")
        # brows
        if mood in ("grumpy", "angry"):
            inner = -side
            p.line([(ex - inner * 13 * s, ey - 24 * s), (ex + inner * 11 * s, ey - 17 * s)], fill="#222", width=4)
        elif mood == "sad":
            inner = -side
            p.line([(ex - inner * 13 * s, ey - 16 * s), (ex + inner * 11 * s, ey - 25 * s)], fill="#222", width=4)
    # mouth
    my = y - 14 * s
    if mood == "shock":
        p.circle(fx, my + 4 * s, 10 * s, fill="#5d1a1a", outline="#222", width=3)
    elif mood == "sad":
        p.arc((fx - 18 * s, my, fx + 18 * s, my + 28 * s), 200, 340, fill="#222", width=4)
    elif mood == "happy":
        p.arc((fx - 18 * s, my - 10 * s, fx + 18 * s, my + 14 * s), 20, 160, fill="#222", width=4)
    elif mood == "smug":
        p.arc((fx - 6 * s, my - 6 * s, fx + 22 * s, my + 10 * s), 330, 150, fill="#222", width=4)
    else:
        p.line([(fx - 15 * s, my), (fx + 15 * s, my)], fill="#222", width=4)
    # blush
    if mood in ("angry", "happy"):
        for side in (-1, 1):
            p.ellipse((fx + side * 30 * s - 9, ey + 26 * s, fx + side * 30 * s + 9, ey + 36 * s), fill="#ff8fa8")
    # flower
    if flower:
        fy = y - 132 * s + math.sin(t * 2) * 2
        for i in range(5):
            a = i / 5 * math.tau + t * 0.3
            p.circle(x + math.cos(a) * 11 * s, fy + math.sin(a) * 8 * s, 8 * s, fill="#ff9ec9", outline="#d65c92", width=2)
        p.circle(x, fy, 6 * s, fill="#ffe14d", outline="#d6a800", width=2)


def balloon(p, x, y, t=0.0, s=1.0, color=RED, mood="happy", squash=1.0, arms=0.0, sign=None):
    yy = y + math.sin(t * 2.4) * 7 * s
    # string
    pts = [(x + math.sin(t * 3 + i * 0.7) * 10 * s, yy + 52 * s + i * 15 * s) for i in range(6)]
    p.line(pts, fill="#222", width=3)
    # arms
    if arms:
        for side in (-1, 1):
            p.line([(x + side * 34 * s, yy + 12 * s), (x + side * (58 + arms * 14) * s, yy - 8 * s - arms * 16 * s)], fill=color, width=int(7 * s))
            p.circle(x + side * (58 + arms * 14) * s, yy - 8 * s - arms * 16 * s, 6 * s, fill=color, outline="#222", width=2)
    # body
    p.ellipse((x - 40 * s, yy - 52 * s * squash, x + 40 * s, yy + 44 * s * squash), fill=color, outline="#222", width=4)
    # knot
    p.poly([(x - 9 * s, yy + 42 * s * squash), (x + 9 * s, yy + 42 * s * squash), (x, yy + 56 * s * squash)], fill=color, outline="#222", width=3)
    # shine
    p.ellipse((x - 27 * s, yy - 34 * s, x - 8 * s, yy - 8 * s), fill="#ffffff")
    # face
    ey = yy - 6 * s
    for side in (-1, 1):
        p.circle(x + side * 13 * s, ey, 5 * s, fill="#222")
    if mood == "happy":
        p.arc((x - 14 * s, ey + 4 * s, x + 14 * s, ey + 24 * s), 20, 160, fill="#222", width=3)
    elif mood == "sad":
        p.arc((x - 12 * s, ey + 14 * s, x + 12 * s, ey + 30 * s), 200, 340, fill="#222", width=3)
    elif mood == "worry":
        p.line([(x - 10 * s, ey + 16 * s), (x + 10 * s, ey + 16 * s)], fill="#222", width=3)
        p.arc((x - 10 * s, ey + 16 * s, x + 10 * s, ey + 28 * s), 0, 180, fill="#222", width=3)
    else:
        p.circle(x, ey + 16 * s, 5 * s, fill="#5d1a1a")
    # optional sign
    if sign:
        p.line([(x + 30 * s, yy + 20 * s), (x + 30 * s, yy + 90 * s)], fill="#8a6134", width=4)
        tw = p.text_w(sign, 17) + 20
        p.rect((x + 30 * s - tw / 2, yy + 70 * s, x + 30 * s + tw / 2, yy + 100 * s), fill="#fffbe8", outline="#222", radius=5, width=3)
        p.text((x + 30 * s, yy + 85 * s), sign, size=17)


def heart(p, x, y, s=1.0, color="#ff5d73"):
    p.circle(x - 6 * s, y - 3 * s, 7 * s, fill=color)
    p.circle(x + 6 * s, y - 3 * s, 7 * s, fill=color)
    p.poly([(x - 12 * s, y + 1 * s), (x + 12 * s, y + 1 * s), (x, y + 18 * s)], fill=color)


def steam(p, x, y, t, s=1.0):
    for i in range(3):
        ph = (t * 0.8 + i / 3) % 1.0
        sx = x + math.sin(t * 4 + i * 2) * 10 * s
        sy = y - ph * 46 * s
        p.circle(sx, sy, (6 + ph * 8) * s, fill="#e8e8e8", outline="#cfcfcf", width=2)


def scraps(p, x, y, age, t):
    """The rubber pieces after a pop."""
    for i in range(7):
        a = i * 0.9 + 0.4
        vx, vy = math.cos(a) * 200, math.sin(a) * 130 - 170
        px = x + vx * age
        py = y + vy * age + 300 * age * age
        if py > 690:
            py = 690
        wob = math.sin(age * 8 + i) * 0.4
        p.poly(
            [(px - 11, py - 4 + wob * 6), (px + 9, py - 9), (px + 13, py + 4), (px - 6, py + 8)],
            fill=RED if i % 2 else "#e0444a",
            outline="#222",
            width=2,
        )


# ---------------------------------------------------------------- scenes
def s1(p, t, dur):
    desert(p, t)
    cactus(p, 760, 470, t, mood="grumpy", look=-0.5)
    bx = -120 + min(1.0, t / 2.4) * 460
    balloon(p, bx, 400, t, mood="happy", arms=1.0)
    if t > 2.2:
        bubble(p, "Hi! Hug?", bx + 10, 300, size=30, max_chars=12)
    if t > 4.2:
        bubble(p, "No.", 800, 280, size=40, max_chars=8)
    if t > 6:
        steam(p, 790, 330, t)
    caption(p, "In the desert, everyone is a little prickly.")


def s2(p, t, dur):
    desert(p, t, top="#9fd8ff", bot="#ffe8b8")
    cactus(p, 760, 480, t, mood="grumpy", look=-0.4)
    bx = 760 + math.cos(t * 0.9) * 300
    by = 380 + math.sin(t * 1.8) * 60
    balloon(p, bx, by, t, mood="happy", arms=1.0)
    if t > 4:
        bubble(p, "Absolutely not.", 800, 270, size=30, max_chars=14)
    if t > 1.5:
        bubble(p, "But I'm soft!", bx, by - 90, size=26, max_chars=14)
    if t > 5:
        steam(p, 790, 340, t, s=1.2)
    if t > 6.5:
        balloon(p, bx, by, t, mood="worry", arms=0.3)
    caption(p, "The balloon is very persistent. The cactus is very pointy.")


def s3(p, t, dur):
    desert(p, t, top="#ffcf8f", bot="#ffb36b", sun_xy=(1000, 210), sun_r=54, sun_color="#ffb347", sand="#e8a95c", cloud_color="#ffe8d0")
    cactus(p, 700, 480, t, mood="angry", spikes=1.6, look=-0.2)
    bx = 320 + math.sin(t * 1.4) * 40
    balloon(p, bx, 380, t, mood="happy", arms=0.8, sign="FREE HUGS")
    if t > 1:
        bubble(p, "I have BOUNDARIES.", 780, 250, size=30, max_chars=15)
    if t > 4.5:
        bubble(p, "So do I! Mine are fluffy.", bx + 20, 250, size=24, max_chars=14)
    if t > 6:
        steam(p, 730, 330, t, s=1.5)
        steam(p, 660, 350, t + 0.5, s=1.2)
    caption(p, "Boundaries: established. Ignored: completely.")


def s4(p, t, dur):
    desert(p, t, top="#7a5fa0", bot="#ff9e6b", sun_xy=(240, 430), sun_r=64, sun_color="#ff7b54", sand="#c98a5a", cloud_color="#f7c6d9", rocks="#8a5f4a")
    cactus(p, 780, 470, t, mood="grumpy", look=0.3)
    bx = 420 - t * 26 + math.sin(t * 1.6) * 12
    by = 380 + math.sin(t * 2) * 14
    balloon(p, bx, by, t, mood="sad", arms=0.2, squash=0.9 - t * 0.02)
    if t < 3:
        bubble(p, "Okay... I'll go.", bx + 30, 280, size=26, max_chars=14)
    if 3.2 < t < 4.6:
        bubble(p, "...wait.", 820, 260, size=34, max_chars=8)
        balloon(p, bx, by, t, mood="happy", arms=1.0)
    if t > 4.8:
        bubble(p, "No. I meant: wait, I want to watch you leave.", 840, 270, size=22, max_chars=18)
        balloon(p, bx, by, t, mood="sad", arms=0.0, squash=0.85)
    if t > 7:
        p.ellipse((760, 470, 800, 486), fill="#4f964b")
    caption(p, "A tender moment, ruined on purpose.")


def s5(p, t, dur):
    desert(p, t, top="#5a4a8a", bot="#ff8f6b", sun_xy=(220, 450), sun_r=60, sun_color="#ff6b4a", sand="#b87a52", cloud_color="#e8a8c8", rocks="#7a5242")
    # the balloon sneaks back
    bx = 1150 - min(1.0, t / 3.0) * 350
    by = 380 + math.sin(t * 2) * 10
    popped = t > 3.4
    cactus(p, 700, 470, t, mood="grumpy" if not popped else ("shock" if t < 6 else "sad"), look=-0.2 if not popped else -0.6, spikes=1.2)
    if not popped:
        balloon(p, bx, by, t, mood="happy", arms=1.0, squash=1.0)
        if t > 0.8:
            bubble(p, "Just one tiny hug...", bx, 270, size=24, max_chars=14)
    else:
        age = t - 3.4
        scraps(p, bx, by, age, t)
        if t < 5.8:
            burst(p, bx, by, "POP!", t=t, size=48)
        if t > 5.5:
            bubble(p, "I didn't even get to say no.", 820, 260, size=24, max_chars=16)
        # the string drifts down
        pts = [(bx + math.sin(t + i * 0.6) * 14, by + 40 + i * 22 + age * 8) for i in range(5)]
        p.line(pts, fill="#222", width=3)
    caption(p, "Tragedy strikes. At least it was pointy.")


def s6(p, t, dur):
    desert(p, t, top="#ffd1c1", bot="#fff0c0", sun_xy=(1040, 140), sun_r=52, sun_color="#ffe08a", sand="#f0c07a")
    hugging = 4.6 < t < 7.0
    # where the popped rubber is
    if t < 4.6:
        hx, hy = 860, 400
    elif t < 5.4:
        k = (t - 4.6) / 0.8
        hx, hy = 860 - 128 * k, 400 + 20 * k
    elif t < 7.0:
        hx, hy = 732, 420
    else:
        hx, hy = 732 + (t - 7.0) * 280, 420 - (t - 7.0) * 70
    # puffed up a bit after being blown into
    if t < 2.4:
        rx, ry = 26, 8
    elif t < 4.4:
        k = math.sin((t - 2.4) / 2.0 * math.pi)
        rx, ry = 26 + 10 * k, 8 + 11 * k
    else:
        rx, ry = 30, 20
    cactus(p, 620, 480, t, mood="sad" if t < 4.2 else ("happy" if hugging else "shock"), look=0.4, arms="hug" if hugging else None, lean=min(1.0, max(0.0, (t - 7) / 0.6)))
    # the scrap
    p.ellipse((hx - rx, hy - ry, hx + rx, hy + ry), fill=RED, outline="#222", width=3)
    p.circle(hx - 8, hy - 2, 3, fill="#222")
    p.circle(hx + 8, hy - 2, 3, fill="#222")
    if t < 3.6:
        p.arc((hx - 8, hy + 1, hx + 8, hy + 10), 200, 340, fill="#222", width=2)
    else:
        p.arc((hx - 8, hy - 3, hx + 8, hy + 6), 20, 160, fill="#222", width=2)
    # blowing into it
    if 2.4 < t < 4.4:
        for i in range(3):
            p.circle(hx + 46 + i * 12, hy + 4 + math.sin(t * 8 + i) * 5, 5 + i * 2, outline="#9fdcff", width=2)
    # hearts during the hug
    if hugging:
        for i in range(4):
            ph = (t * 0.7 + i / 4) % 1.0
            heart(p, hx + math.sin(i * 2 + t) * 40, 340 - ph * 90, s=0.8 + ph * 0.6)
    # it slips away
    if t > 7:
        pts = [(hx - 30, hy + 6), (hx - 80, hy + 22), (hx - 130, hy + 6)]
        p.line(pts, fill="#ffffff", width=6)
        p.line(pts, fill="#bfeaff", width=2)
        burst(p, 950, 330, "SQUEAK!", t=t, size=30, fill="#bfeaff", outline="#1f6fb0")
        dust(p, 660, 590, t, color="#e0c090", n=6)
    if t > 7.6:
        bubble(p, "Come back! I was almost nice!", 640, 280, size=24, max_chars=17)
    if t > 8.6:
        buddy = Buddy("#c49a5c", r=26)
        buddy.draw(p, 180 + (t - 8.6) * 200, 560, t, mood="happy")
    caption(p, "He never was good at holding on.")


SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
LINES = [
    (2.3, "Hi! Hug?", "af_bella"),
    (4.3, "No.", "bm_george"),
    (11.5, "But I'm soft!", "af_bella"),
    (14.2, "Absolutely not.", "bm_george"),
    (21.1, "I have boundaries!", "bm_george"),
    (24.6, "So do I! Mine are fluffy!", "af_bella"),
    (30.2, "Okay... I'll go.", "af_bella", 0.95),
    (33.3, "Wait.", "bm_george"),
    (34.9, "No. I meant: I want to watch you leave.", "bm_george"),
    (40.9, "Just one tiny hug...", "af_bella", 0.95),
    (45.6, "I didn't even get to say no.", "bm_george"),
    (57.2, "Come back! I was almost nice!", "bm_george", 1.1),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
