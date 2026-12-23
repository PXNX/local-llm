"""Cartoon 07 - Bug Hunt: a programmer hunts a literal bug crawling across the screen. It wins."""

import math

from cartoon_lib import Buddy, W, H, bubble, burst, caption, confetti, dust, hop, mix, pop, sparkles, wobble

TITLE = "Bug Hunt"

PROG = Buddy("#7bd67b", r=62)


# ------------------------------------------------------------------ props
def glasses(p, x, y, r=62, crack=0.0):
    ey = y - r * 0.18
    ex = r * 0.32
    for side in (-1, 1):
        p.circle(x + side * ex, ey, 24, outline="#222", width=4)
    p.line([(x - ex + 24, ey), (x + ex - 24, ey)], fill="#222", width=4)
    p.line([(x - ex - 24, ey), (x - ex - 34, ey - 6)], fill="#222", width=4)
    p.line([(x + ex + 24, ey), (x + ex + 34, ey - 6)], fill="#222", width=4)
    if crack > 0:
        for i in range(3):
            a = -0.6 + i * 0.6
            p.line([(x + ex, ey), (x + ex + math.cos(a) * 26, ey + math.sin(a) * 26)], fill="#ffffff", width=2)


def bug(p, x, y, t, s=1.0, shades=False, crown=False):
    # legs
    for i in range(3):
        for side in (-1, 1):
            lx = x + (i - 1) * 16 * s
            ph = t * 12 + i * 2 + (0 if side > 0 else 1.5)
            fx = lx + side * (16 + 6 * math.sin(ph)) * s
            fy = y + 14 * s + (8 + 4 * math.cos(ph)) * s
            p.line([(lx, y + 6 * s), (fx, fy)], fill="#222", width=4 * s)
    # body
    p.ellipse((x - 30 * s, y - 20 * s, x + 30 * s, y + 18 * s), fill="#7a3aa8", outline="#222", width=3)
    p.line([(x - 18 * s, y - 18 * s), (x - 18 * s, y + 16 * s)], fill="#222", width=2)
    # head
    p.circle(x + 34 * s, y - 2 * s, 16 * s, fill="#8a4ab8", outline="#222", width=3)
    # antennae
    for side in (-1, 1):
        p.arc((x + 40 * s, y - 30 * s + side * 10 * s, x + 62 * s, y - 6 * s + side * 10 * s), 180, 300, fill="#222", width=2)
        p.circle(x + 62 * s, y - 16 * s + side * 10 * s, 3 * s, fill="#222")
    # eyes
    for side in (-1, 1):
        ex = x + 32 * s + side * 4 * s
        p.circle(ex, y - 6 * s, 7 * s, fill="#ffffff", outline="#222", width=2)
        p.circle(ex + 1 * s, y - 6 * s, 3 * s, fill="#1b1b1b")
    if shades:
        p.rect((x + 20 * s, y - 14 * s, x + 46 * s, y - 4 * s), fill="#111", radius=2)
    if crown:
        p.poly(
            [
                (x + 18 * s, y - 18 * s),
                (x + 22 * s, y - 42 * s),
                (x + 32 * s, y - 26 * s),
                (x + 42 * s, y - 44 * s),
                (x + 46 * s, y - 18 * s),
            ],
            fill="#ffd93b",
            outline="#222",
            width=2,
        )
    # a smug little smile
    p.arc((x + 26 * s, y + 4 * s, x + 44 * s, y + 14 * s), 20, 160, fill="#222", width=2)


def monitor(p, x, y, t, w=420, h=260, angry=0.0, code=True, message=None):
    # stand
    p.rect((x - 30, y + h / 2, x + 30, y + h / 2 + 60), fill="#555", outline="#222", width=3)
    p.rect((x - 90, y + h / 2 + 50, x + 90, y + h / 2 + 72), fill="#444", outline="#222", radius=8, width=3)
    # screen
    p.rect((x - w / 2 - 14, y - h / 2 - 14, x + w / 2 + 14, y + h / 2 + 14), fill="#333", outline="#222", radius=14, width=4)
    p.rect((x - w / 2, y - h / 2, x + w / 2, y + h / 2), fill=mix("#0f2a1a", "#3a0f0f", angry), radius=6)
    if code:
        for i in range(9):
            ly = y - h / 2 + 16 + ((i * 26 + t * 40) % (h - 30))
            lw = 60 + ((i * 97) % 160)
            c = "#7bd67b" if i % 3 else "#6ab0ff"
            p.rect((x - w / 2 + 18, ly, x - w / 2 + 18 + lw, ly + 10), fill=c)
            p.rect((x - w / 2 + 28 + lw, ly, x - w / 2 + 58 + lw, ly + 10), fill="#e0e0e0")
    if message:
        p.text((x, y), message, size=42, fill="#7bd67b" if angry < 0.5 else "#ff5e5e", stroke=6, stroke_fill="#1b1b2a")
    # power light
    p.circle(x + w / 2 - 20, y + h / 2 - 16, 5, fill="#7bd67b" if angry < 0.5 else "#ff5e5e")


def keyboard(p, x, y, t, press=0.0):
    p.rect((x - 150, y - 40, x + 150, y + 36), fill="#e8e8f0", outline="#222", radius=8, width=4)
    for row in range(3):
        for col in range(8):
            kx = x - 132 + col * 34
            ky = y - 26 + row * 20
            p.rect((kx, ky, kx + 26, ky + 14), fill="#c8c8d8", outline="#444", radius=3, width=1)
    p.rect((x + 90, y - 2, x + 138, y + 30 - press * 6), fill="#ff8c2a" if press > 0.1 else "#c8c8d8", outline="#222", radius=3, width=2)
    p.text((x + 114, y + 13 - press * 3), "ENTER", size=10, fill="#222")


def cheese(p, x, y, s=1.0):
    p.poly([(x - 40 * s, y), (x + 40 * s, y), (x + 40 * s, y - 44 * s), (x - 40 * s, y - 10 * s)], fill="#ffd93b", outline="#222", width=3)
    for i in range(4):
        p.circle(x - 20 * s + i * 14 * s, y - 12 * s - (i % 2) * 10 * s, 4 * s, fill="#e6b800")


def flyswatter(p, hx, hy, t):
    a = -0.7 + 0.7 * math.sin(t * 5)
    hd = (hx + math.cos(a) * 110, hy + math.sin(a) * 110)
    p.line([(hx, hy), hd], fill="#b07d4a", width=8)
    p.ellipse((hd[0] - 42, hd[1] - 34, hd[0] + 42, hd[1] + 34), fill="#e64980", outline="#222", width=4)
    for i in range(-1, 2):
        p.line([(hd[0] - 30, hd[1] + i * 14), (hd[0] + 30, hd[1] + i * 14)], fill="#c2255c", width=2)
    for i in range(-1, 2):
        p.line([(hd[0] + i * 14, hd[1] - 24), (hd[0] + i * 14, hd[1] + 24)], fill="#c2255c", width=2)


def magnifier(p, x, y, r, t, hand=(0, 0)):
    p.line([(x - r * 0.7, y + r * 0.7), hand], fill="#b07d4a", width=14)
    p.circle(x, y, r, outline="#222", width=8)
    p.arc((x - r + 18, y - r + 18, x + r - 30, y + r - 30), 200, 300, fill="#ffffff", width=6)


def jar(p, x, y, t, shake=0.0):
    ox = wobble(t, 6 * shake, 8)
    p.rect((x - 90 + ox, y - 150, x + 90 + ox, y), fill="#cfe8f7", outline="#222", radius=18, width=5)
    p.rect((x - 98 + ox, y - 168, x + 98 + ox, y - 140), fill="#8a9bb1", outline="#222", radius=8, width=4)
    p.line([(x - 60 + ox, y - 120), (x - 60 + ox, y - 30)], fill="#ffffff", width=6)
    p.line([(x - 70 + ox, y - 110), (x - 70 + ox, y - 50)], fill="#ffffff", width=3)


def office(p, t, wall="#3a3a4a", floor="#2b2b3a"):
    p.bg(wall)
    p.rect((0, 620, W, H), fill=floor)
    p.line([(0, 620), (W, 620)], fill="#1b1b2a", width=4)
    # a poster and a clock
    p.rect((980, 100, 1180, 240), fill="#fff7e8", outline="#222", width=4)
    p.text((1080, 150), "SHIP IT", size=30, fill="#c0392b")
    p.poly([(1060, 200), (1100, 200), (1080, 170)], fill="#6ab0ff", outline="#222", width=2)
    p.circle(250, 130, 52, fill="#fff7e8", outline="#222", width=4)
    a = t * math.tau / 6 - math.pi / 2
    p.line([(250, 130), (250 + math.cos(a) * 26, 130 + math.sin(a) * 26)], fill="#222", width=4)
    a2 = t * math.tau - math.pi / 2
    p.line([(250, 130), (250 + math.cos(a2) * 40, 130 + math.sin(a2) * 40)], fill="#d63031", width=3)


def desk(p):
    p.rect((0, 520, W, 560), fill="#8a5f36", outline="#222", width=4)
    p.rect((60, 560, 100, 680), fill="#6a4426")
    p.rect((1180, 560, 1220, 680), fill="#6a4426")


def mug(p, x, y, t):
    p.rect((x - 30, y - 46, x + 30, y), fill="#ffffff", outline="#222", radius=6, width=3)
    p.arc((x + 22, y - 34, x + 52, y - 8), 270, 90, fill="#222", width=3)
    p.rect((x - 26, y - 30, x + 26, y - 8), fill="#6f4e37")
    for i in range(2):
        k = (t * 0.9 + i / 2) % 1
        p.circle(x - 8 + i * 16 + math.sin(t * 5 + i) * 6, y - 50 - k * 40, 5 + k * 5, fill="#e8e8e8")


# ------------------------------------------------------------------ scenes
def s1(p, t, dur):
    office(p, t)
    monitor(p, 780, 380, t)
    desk(p)
    mug(p, 440, 520, t)
    PROG.draw(p, 300, 470 + hop(t, 4), t, mood="happy", arm_up=0.5)
    glasses(p, 300, 470 + hop(t, 4))
    k = pop(t, 2.5)
    p.text((W / 2, 105 - (1 - k) * 40), "BUG HUNT", size=76, fill="#fff7e8", stroke=10, stroke_fill="#222")
    bubble(p, "Ship day! Nothing can break this build.", 360, 340, size=28, max_chars=18)
    # something tiny peeks over the monitor
    if t > 8:
        ey = 252 + wobble(t, 4, 8)
        for side in (-1, 1):
            p.circle(860 + side * 16, ey, 9, fill="#ffffff", outline="#222", width=2)
            p.circle(860 + side * 16, ey, 4, fill="#1b1b1b")
        p.arc((872, ey - 30, 900, ey - 2), 180, 300, fill="#222", width=2)
    caption(p, "Meet the programmer. Meet the bug.", size=28)


def s2(p, t, dur):
    office(p, t)
    shake = 0.0
    for ti in (4.0, 7.5):
        if abs(t - ti) < 0.35:
            shake = (0.35 - abs(t - ti)) / 0.35
    monitor(p, 780 + wobble(t, 8, 40) * shake, 380, t)
    # the bug, crawling across the screen
    bx = 620 + 260 * (t / dur)
    by = 350 + math.sin(t * 2.5) * 60
    for ti in (4.0, 7.5):
        by -= 50 * max(0.0, 1 - abs(t - ti) * 4)
    bug(p, bx, by, t, s=0.9, shades=t > 6)
    p.line([(bx - 40, by + 34), (bx + 30, by + 34)], fill="#ff5e5e", width=3)
    desk(p)
    mug(p, 300, 520, t)
    # the programmer and the flyswatter
    px = 520
    PROG.draw(p, px, 470 + hop(t, 5), t, mood="happy" if t < 2 else "o" if t < 4 else "scream", arm_up=0.8)
    glasses(p, px, 470 + hop(t, 5), crack=1.0 if t > 5 else 0.0)
    flyswatter(p, px + 70, 490, t)
    for ti in (4.0, 7.5):
        if abs(t - ti) < 0.4:
            burst(p, 780, 330, "SWAT!", t=t, size=30)
            dust(p, 780, 500, t, n=6)
    if t < 3:
        bubble(p, "A bug? In MY code?!", 380, 300, size=29, max_chars=16)
    elif t > 8.4:
        bubble(p, "Gotcha!", 380, 300, size=30, max_chars=10)
    caption(p, "The hunt begins.", size=30)


def s3(p, t, dur):
    office(p, t)
    monitor(p, 820, 380, t, angry=0.2)
    desk(p)
    # the magnifier, and what is inside it
    gx = 640 + wobble(t, 6, 2)
    gy = 360 + wobble(t + 1, 5, 2)
    bug(p, gx, gy, t, s=1.35, shades=t > 5)
    magnifier(p, gx, gy, 95, t, hand=(470, 500))
    # the programmer, leaning away
    px = 380
    PROG.draw(p, px, 470 + wobble(t, 5, 9), t, mood="o" if t < 5 else "scream", squash=1 - 0.05 * abs(math.sin(t * 5)))
    glasses(p, px, 470 + wobble(t, 5, 9), crack=1.0 if t > 6 else 0.0)
    # sweat drops
    if t > 3:
        for i in range(4):
            k = (t * 1.4 + i / 4) % 1
            p.ellipse((px + 60 + i * 14 + k * 30, 400 - k * 60, px + 68 + i * 14 + k * 30, 412 - k * 60), fill="#6ab0ff")
    if t > 5:
        burst(p, 460, 280, "AAH!", t=t, size=34)
    if t < 5:
        bubble(p, "That's a BIG bug...", 340, 300, size=28, max_chars=16)
    caption(p, "Closer inspection.", size=30)


def s4(p, t, dur):
    office(p, t)
    # the monitor, watching
    monitor(p, 900, 330, t, w=360, h=230, angry=1.0 if t > 6.6 else 0.0, code=t <= 6.6, message="ERROR 404" if t > 6.6 else None)
    desk(p)
    # the trap on the desk
    keyboard(p, 560, 490, t, press=1.0 if 6.4 < t < 7.2 else 0.0)
    cs = max(0.15, 1.0 - max(0.0, t - 4.0) * 0.3)
    if t < 6.2:
        cheese(p, 790, 520, cs)
    # the bug strolls in
    bx = 1150 - 360 * min(1.0, t / 5.0)
    if t > 6.2:
        bx = 790 - 116 * min(1.0, (t - 6.2) / 0.5)
    by = 498 - 28 * max(0.0, min(1.0, (t - 6.2) / 0.5)) + math.sin(t * 6) * 4
    bug(p, bx, by, t, s=0.85, shades=True)
    # the programmer, hiding behind the desk
    PROG.draw(p, 200, 480 + wobble(t, 4, 5), t, mood="o" if t < 7 else "scream", squash=0.85)
    glasses(p, 200, 480 + wobble(t, 4, 5))
    if t > 7:
        burst(p, 760, 250, "OOPS!", t=t, size=36)
    if t < 4:
        bubble(p, "Quiet... it's coming...", 300, 330, size=26, max_chars=16)
    elif t > 7.4:
        bubble(p, "MY CODE!", 300, 300, size=30, max_chars=12)
    caption(p, "The trap, 3:00 pm.", size=30)


def s5(p, t, dur):
    office(p, t)
    monitor(p, 900, 380, t, w=360, h=230)
    desk(p)
    # the bug on the desk
    if t < 6:
        bug(p, 640 + math.sin(t * 3) * 120, 480 + math.sin(t * 5) * 6, t, s=0.9)
    # the jar comes down
    if t < 3.2:
        jy = 300 + wobble(t, 6, 3)
    else:
        jy = min(520, 300 + (t - 3.2) * 900)
    if t < 5.8:
        jar(p, 640, jy, t, shake=1.0 if 3.2 < t < 5.8 else 0.0)
    if 3.2 < t < 5.8:
        bug(p, 640 + wobble(t, 20, 10), 495 + wobble(t + 1, 12, 12), t, s=0.8)
        if t < 4.0:
            burst(p, 640, 300, "CLONK!", t=t, size=32)
    elif t > 5.8:
        jar(p, 640, 520, t, shake=0.0)
    # the programmer
    px = 1000
    PROG.draw(p, px, 460 + hop(t, 4), t, mood="happy" if t < 3 else "o" if t < 6.5 else "scream", arm_up=0.9 if t < 3 else 0.2)
    glasses(p, px, 460 + hop(t, 4))
    # ...where did it go?
    if t > 6.5:
        bug(p, px + 4, 460 - 8, t, s=0.45)
        PROG.draw(p, px, 460 + hop(t, 4), t, mood="scream", squash=0.92)
        glasses(p, px, 460 + hop(t, 4), crack=1.0)
        bubble(p, "hi.", px + 90, 330, size=22, max_chars=6)
    if 0.5 < t < 3.2:
        bubble(p, "Nowhere to run, little bug.", 800, 220, size=26, max_chars=18)
    elif 3.2 < t < 6.4:
        bubble(p, "GOTCHA!", 1000, 330, size=30, max_chars=10)
    elif t > 6.5:
        bubble(p, "hi.", 1020, 380, size=22, max_chars=6)
    caption(p, "The showdown.", size=30)


def s6(p, t, dur):
    office(p, t)
    monitor(p, 780, 380, t, code=False, message="0 BUGS FOUND")
    desk(p)
    # spilled coffee
    p.ellipse((330, 505, 470, 535), fill="#6f4e37")
    p.rect((430, 470, 470, 505), fill="#ffffff", outline="#222", radius=5, width=3)
    # the defeated programmer
    PROG.draw(p, 300, 450 + wobble(t, 2, 3), t, mood="smirk", arm_up=0.15)
    glasses(p, 300, 450 + wobble(t, 2, 3), crack=1.0)
    # the victorious bug
    confetti(p, t, n=26, seed=11)
    bx, by = 780 + wobble(t, 8, 2), 232 + math.sin(t * 3) * 5
    bug(p, bx, by, t, s=1.0, crown=True, shades=True)
    p.rect((bx + 40, by + 6, bx + 66, by + 24), fill="#ffd166", outline="#222", radius=3, width=2)
    p.circle(bx + 48, by + 15, 3, fill="#d64545")
    p.circle(bx + 58, by + 13, 3, fill="#d64545")
    sparkles(p, bx, by - 20, t, n=4, spread=50)
    if t < 5:
        bubble(p, "Finally! Zero bugs!", 330, 330, size=28, max_chars=16)
    else:
        bubble(p, "See you in prod!", bx + 40, 150, size=26, max_chars=14)
    caption(p, "Bug status: moved to production.", size=30)


SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
# Programmer = am_michael, bug = am_puck (fast and smug).
LINES = [
    (0.8, "Ship day! Nothing can break this build.", "am_michael"),
    (10.2, "A bug? In MY code?!", "am_michael", 1.05),
    (18.5, "Gotcha!", "am_michael"),
    (20.2, "That's a BIG bug...", "am_michael", 0.95),
    (25.2, "AAH!", "am_michael", 1.25),
    (30.2, "Quiet... it's coming...", "am_michael", 0.9),
    (37.5, "MY CODE!", "am_michael", 1.15),
    (40.5, "Nowhere to run, little bug.", "am_michael"),
    (43.2, "GOTCHA!", "am_michael", 1.1),
    (46.5, "hi.", "am_puck", 0.9),
    (50.2, "Finally! Zero bugs!", "am_michael", 1.05),
    (55.0, "See you in prod!", "am_puck", 1.1),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
