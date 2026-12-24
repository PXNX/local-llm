"""Cartoon 16 - The Sock Dimension: a lost sock finds a portal in the dryer.

Vertical short: flat 2D, thick outlines, expressive faces, conversational
dialogue with emotion tags on every line, portrait 720x1280 (rendered 1080x1920).

The acting follows the spoken audio: `python cartoon_audio.py cartoon_16.py
--prepare` speaks the lines first, then the render lip-syncs and switches
expressions per line (see acting.py).
"""

import math

from acting import Acting
from cartoon_lib import H, W, clamp01, ease, mix, pop
from freeonis_lib import (
    BLUE, GREEN, INK, ORANGE, PINK, PURPLE, RED, SKY, YELLOW,
    Humanoid, card, face, impact_text, shock_marks, speed_lines, subtitle, sweat, wall_bg,
)

TITLE = "The Sock Dimension"

STANLEY_V = "kokoro:am_puck"
OVERLORD_V = "supertonic:M3"
BRENDA_V = "sapi:Microsoft Zira Desktop"

ACT = Acting(__file__)

FLOOR = H * 0.82

# The supporting cast: a human owner and two citizens of the Sock Dimension,
# each with a clearly different build, hair, hat and skin.
LAUNDRY_LADY = Humanoid(skin="#8d5524", shirt=PINK, hair="#1b1b1b", hair_style="pigtails",
                        pants="#2f3b52", hat="cap", glasses=True, r=42)
SUBJECT_A = Humanoid(skin="#f2c9a0", shirt=GREEN, hair="#e8b96a", hair_style="mohawk",
                     pants="#333333", beard=True, r=26)
SUBJECT_B = Humanoid(skin="#5c3a21", shirt=ORANGE, hair=PURPLE, hair_style="curly",
                     pants="#4a2f70", hat="beanie", r=26)


# ---------------------------------------------------------------- props
def sock_pts(x, y, r):
    """Outline of an L-shaped sock: sole on (x, y), toe to the right."""
    pts = [(x - 0.7 * r, y - 2.9 * r), (x + 0.7 * r, y - 2.9 * r), (x + 0.7 * r, y - 0.9 * r)]
    for i in range(7):
        a = math.radians(-90 + i * 30)
        pts.append((x + 1.45 * r + math.cos(a) * 0.45 * r, y - 0.45 * r + math.sin(a) * 0.45 * r))
    pts.append((x - 0.25 * r, y))
    for i in range(7):
        a = math.radians(90 + i * 15)
        pts.append((x - 0.25 * r + math.cos(a) * 0.45 * r, y - 0.45 * r + math.sin(a) * 0.45 * r))
    return pts


def plain_sock(p, x, y, r, color, stripe="#ffffff"):
    """A sock silhouette with a cuff and a stripe band, no face."""
    p.poly(sock_pts(x, y, r), fill=color, outline=INK, width=max(2, r * 0.08))
    p.rect((x - 0.66 * r, y - 2.25 * r, x + 0.66 * r, y - 1.8 * r), fill=stripe)
    p.rect((x - 0.85 * r, y - 3.12 * r, x + 0.85 * r, y - 2.5 * r), fill=stripe, outline=INK, width=max(2, r * 0.08), radius=r * 0.22)


def sock(p, x, y, t, mood="idle", talk=0.0, look=(0.0, 0.0), r=60, color=SKY,
         stripe="#ffffff", sync=False, crown=False, cape=False, wob=0.0):
    """A sock character with a big face. (x, y) = the sole, toe pointing right."""
    yy = y + math.sin(t * 4.0) * wob
    if cape:
        p.poly([(x - 0.8 * r, yy - 2.4 * r), (x - 1.9 * r, yy - 0.1 * r),
                (x - 1.1 * r, yy + 0.15 * r), (x - 0.3 * r, yy - 1.5 * r)],
               fill="#b23a48", outline=INK, width=max(3, r * 0.06))
    plain_sock(p, x, yy, r, color, stripe)
    if crown:
        pts = [(x - 0.62 * r, yy - 3.12 * r), (x - 0.62 * r, yy - 3.9 * r), (x - 0.3 * r, yy - 3.5 * r),
               (x, yy - 4.0 * r), (x + 0.3 * r, yy - 3.5 * r), (x + 0.62 * r, yy - 3.9 * r),
               (x + 0.62 * r, yy - 3.12 * r)]
        p.poly(pts, fill=YELLOW, outline=INK, width=max(3, r * 0.06))
        p.circle(x, yy - 3.34 * r, r * 0.07, fill=RED)
    face(p, x + 0.05 * r, yy - 1.42 * r, r * 0.68, t, mood=mood, talk=talk, look=look, sync=sync)


def portal(p, cx, cy, R, t, n=8):
    """A swirling portal of rotating arcs."""
    for i in range(n):
        rr = R * (0.25 + 0.75 * i / n)
        a0 = t * (50 + i * 16) + i * 47
        p.arc((cx - rr, cy - rr, cx + rr, cy + rr), a0, a0 + 240,
              fill=mix(PURPLE, PINK, i / max(1, n - 1)), width=6)


def washer(p, x, y, t, r=50):
    w, h = r * 4.0, r * 4.0
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#f2f5f7", outline=INK, width=5, radius=r * 0.3)
    p.rect((x - w / 2 + 10, y - h + 10, x + w / 2 - 10, y - h + r * 0.75), fill="#dde5ea", outline=INK, width=3, radius=r * 0.15)
    p.circle(x - w * 0.28, y - h + r * 0.4, r * 0.12, fill=BLUE, outline=INK, width=2)
    p.circle(x, y - h * 0.45, r * 1.2, fill="#cfd8dd", outline=INK, width=4)
    p.circle(x, y - h * 0.45, r * 0.9, fill="#8fb7cf", outline=INK, width=3)
    p.arc((x - r * 0.6, y - h * 0.45 - r * 0.6, x + r * 0.6, y - h * 0.45 + r * 0.6), 200, 340, fill="#ffffff", width=4)


def dryer(p, x, y, t, r=60, open_=0.0):
    w, h = r * 4.0, r * 4.0
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#e8eef2", outline=INK, width=5, radius=r * 0.3)
    p.rect((x - w / 2 + 10, y - h + 10, x + w / 2 - 10, y - h + r * 0.75), fill="#cfd8dd", outline=INK, width=3, radius=r * 0.15)
    p.circle(x + w * 0.28, y - h + r * 0.4, r * 0.12, fill=GREEN if open_ > 0 else "#9aa5b1", outline=INK, width=2)
    dcx, dcy = x, y - h * 0.45
    p.circle(dcx, dcy, r * 1.25, fill="#9aa5b1", outline=INK, width=5)
    if open_ > 0:
        p.circle(dcx, dcy, r * 1.05, fill="#2b1b45", outline=INK, width=3)
        portal(p, dcx, dcy, r * 1.0, t)
    else:
        p.circle(dcx, dcy, r * 0.95, fill="#5b6b78", outline=INK, width=3)


def laundry_bg(p, t=0.0):
    wall_bg(p, t, color="#dfeaf2", floor="#c3ccd3", poster=None)
    # a shelf with detergent bottles
    p.rect((40, 180, 260, 196), fill="#c98f5a", outline=INK, width=4)
    p.rect((70, 116, 124, 180), fill=GREEN, outline=INK, width=3, radius=6)
    p.rect((144, 128, 192, 180), fill=ORANGE, outline=INK, width=3, radius=6)
    p.circle(222, 156, 24, fill=BLUE, outline=INK, width=3)


def throne_room(p, t=0.0):
    p.bg("#2b1b45")
    p.rect((0, FLOOR, W, H), fill="#3a2b5e")
    p.line([(0, FLOOR), (W, FLOOR)], fill=INK, width=4)
    for x in (70, W - 70):
        p.rect((x - 26, 170, x + 26, FLOOR), fill="#3f2d68", outline=INK, width=4, radius=8)
    p.poly([(W / 2 - 70, 0), (W / 2 + 70, 0), (W / 2 + 70, 210), (W / 2, 176), (W / 2 - 70, 210)],
           fill=PURPLE, outline=INK, width=4)
    p.circle(W / 2, 92, 30, fill=YELLOW, outline=INK, width=3)


def throne(p, x, y, t=0.0):
    p.rect((x - 150, y - 380, x + 150, y), fill="#5b3a86", outline=INK, width=5, radius=24)
    p.rect((x - 118, y - 340, x + 118, y - 120), fill="#7647a8", outline=INK, width=4, radius=16)
    p.rect((x - 172, y - 150, x + 172, y - 90), fill="#5b3a86", outline=INK, width=4, radius=12)
    p.rect((x - 140, y - 90, x + 140, y), fill="#4a2f70", outline=INK, width=4, radius=8)
    for side in (-1, 1):
        p.rect((x + side * 172 - 18, y - 210, x + side * 172 + 18, y - 90), fill="#6b4398", outline=INK, width=4, radius=8)
        p.circle(x + side * 172, y - 226, 20, fill=YELLOW, outline=INK, width=3)


def sock_pile(p, cx, base, n=24):
    """A mountain of faceless lost socks."""
    colors = [PINK, SKY, GREEN, YELLOW, ORANGE, PURPLE, BLUE, RED]
    items = []
    for i in range(n):
        r = 22 + (i * 13) % 14
        px = cx - 250 + (i * 89) % 500
        py = base - (i * 47) % 320
        items.append((py, px, r, colors[i % len(colors)]))
    for py, px, r, c in sorted(items):
        plain_sock(p, px, py, r, c, "#ffffff")


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "THE SOCK DIMENSION", "one sock. one dryer. one destiny.", t, bg=PURPLE, fg=INK, accent=PINK)


def s1(p, t, dur):
    laundry_bg(p, t)
    washer(p, 105, FLOOR, t, r=34)
    dryer(p, 585, FLOOR, t, r=38)
    LAUNDRY_LADY.draw(p, 430, FLOOR, t, mood="idle", look=(-0.5, 0.1), arm_r=0.5)
    sock(p, 200, H - 150, t, **ACT.face(t, STANLEY_V), r=46, look=(0.4, -0.2))
    subtitle(p, "Left sock, right sock... one always vanishes. Today it's my turn!", t, 0.8, 4.9)
    subtitle(p, "Into the dryer I go. Wish me luck!", t, 5.1, 6.9)


def s2(p, t, dur):
    laundry_bg(p, t)
    dryer(p, 430, H * 0.79, t, r=92, open_=1.0)
    sock(p, 150, H - 170, t, **ACT.face(t, STANLEY_V), r=50, look=(0.6, -0.2))
    shock_marks(p, 430, H * 0.35, t, r=110)
    subtitle(p, "The dryer... it's glowing! That's not lint - that's a portal!", t, 0.8, 3.6)
    subtitle(p, "A portal to where? The lint dimension?", t, 3.8, 6.4)


def s3(p, t, dur):
    p.bg("#2b1b45")
    portal(p, W / 2, H * 0.42, W * 0.75, t, n=9)
    cols = [PINK, SKY, GREEN, YELLOW, ORANGE, PURPLE]
    for i in range(6):
        a = t * 0.8 + i * 1.05
        plain_sock(p, W / 2 + math.cos(a) * W * 0.36, H * 0.42 + math.sin(a) * H * 0.22, 24, cols[i])
    sock(p, W / 2, H * 0.64, t, **ACT.face(t, STANLEY_V), r=64, wob=12)
    subtitle(p, "Whoa... everything here smells like fabric softener. And everyone... is a sock?", t, 0.8, 5.3)
    subtitle(p, "A whole dimension of socks!", t, 5.5, 6.5)


def s4(p, t, dur):
    throne_room(p, t)
    throne(p, 470, FLOOR, t)
    sock(p, 470, FLOOR - 20, t, **ACT.face(t, OVERLORD_V), r=88, color=PURPLE, stripe=YELLOW,
         crown=True, cape=True, look=(-0.4, 0.1))
    sock(p, 150, FLOOR + 60, t, **ACT.face(t, STANLEY_V), r=42, look=(0.5, 0))
    subtitle(p, "Welcome to the Sock Dimension. I am the Overlord.", t, 0.8, 5.2)
    subtitle(p, "The Overlord? Of all socks?", t, 5.4, 6.9)


def s5(p, t, dur):
    throne_room(p, t)
    sock_pile(p, W / 2, FLOOR - 10, n=22)
    sock(p, 560, FLOOR + 40, t, **ACT.face(t, OVERLORD_V), r=76, color=PURPLE, stripe=YELLOW,
         crown=True, look=(-0.5, 0))
    sock(p, 140, FLOOR + 80, t, **ACT.face(t, STANLEY_V), r=40, look=(0.6, -0.1))
    SUBJECT_A.draw(p, 84, FLOOR + 110, t, mood="shock", look=(0.6, -0.2), arm_l=0.4)
    SUBJECT_B.draw(p, 636, FLOOR + 110, t, mood="happy", look=(-0.6, -0.2), arm_r=0.6)
    impact_text(p, "BILLIONS!", W / 2, H * 0.3, t - 4.6, color=YELLOW)
    subtitle(p, "Ate? I collect. Every missing sock ends up here.", t, 0.8, 5.5)
    subtitle(p, "Billions of socks... Brenda must be in there!", t, 5.6, 7.6)


def s6(p, t, dur):
    throne_room(p, t)
    sock_pile(p, W / 2, FLOOR - 10)
    sock(p, 240, FLOOR + 40, t, **ACT.face(t, STANLEY_V), r=52, look=(0.6, 0))
    sock(p, 470, FLOOR + 40, t, **ACT.face(t, BRENDA_V), r=52, color=PINK, look=(-0.6, 0))
    if t > 3.0:
        for i in range(5):
            a = i * 1.26 + t
            rr = 95 + 12 * math.sin(t * 6 + i)
            px, py = 470 + math.cos(a) * rr, 970 + math.sin(a) * rr * 0.6
            p.line([(px - 9, py), (px + 9, py)], fill=YELLOW, width=4)
            p.line([(px, py - 9), (px, py + 9)], fill=YELLOW, width=4)
    subtitle(p, "Brenda? Brenda! Is that you?", t, 0.8, 2.9)
    subtitle(p, "Stanley! Three years in this pile! Where have you been?", t, 3.0, 6.9)


def s7(p, t, dur):
    throne_room(p, t)
    throne(p, 400, FLOOR, t)
    sock(p, 400, FLOOR - 20, t, **ACT.face(t, OVERLORD_V), r=86, color=PURPLE, stripe=YELLOW,
         crown=True, cape=True, look=(0, 0.1))
    sock(p, 140, FLOOR + 70, t, **ACT.face(t, STANLEY_V), r=38, look=(0.5, 0))
    subtitle(p, "You may take her home. On one condition.", t, 0.9, 3.9)
    subtitle(p, "Anything! Name it!", t, 4.0, 5.6)
    subtitle(p, "Clean the lint filter. Every month.", t, 5.8, 7.9)


def s8(p, t, dur):
    laundry_bg(p, t)
    dryer(p, 560, FLOOR, t, r=54, open_=max(0.0, 1.0 - t / 4.0))
    sock(p, 250, H - 130, t, **ACT.face(t, STANLEY_V), r=46, look=(0.3, 0))
    sock(p, 400, H - 130, t, **ACT.face(t, BRENDA_V), r=44, color=PINK, look=(-0.3, 0))
    subtitle(p, "Brenda... we're home! I can't believe it!", t, 1.0, 3.8)
    subtitle(p, "Never again. From now on, I'm hand-washing forever.", t, 3.9, 6.9)
    if t > 5.9:
        impact_text(p, "THE END", W / 2, H * 0.28, t - 5.9, color=YELLOW)


SCENES = [
    (3.0, s0), (7.0, s1), (6.5, s2), (6.5, s3), (7.0, s4),
    (7.0, s5), (7.0, s6), (8.0, s7), (8.0, s8),
]

# (seconds, kind) - one-shot effects on top of the score, matching what happens
# on screen. Kinds are listed in SFX_KINDS in cartoon_audio.py.
SFX = [
    (3.5, "footstep"), (3.8, "footstep"), (4.1, "footstep"),  # the owner crosses the room
    (10.2, "magic"),     # the dryer lights up
    (17.1, "whoosh"),    # Stanley tumbles through the portal
    (23.7, "impact"),    # the Overlord makes his entrance
    (34.6, "thud"),      # BILLIONS! hits the screen
    (39.6, "pop"),       # Brenda pops out of the pile
    (49.8, "ding"),      # the one condition
    (57.9, "ding"),      # THE END
]

# (global seconds, line, voice[, speed][, emotion]) - global time = scene start
# + the subtitle window in that scene.
LINES = [
    (3.8, "Left sock, right sock... one always vanishes. Today it's my turn!", STANLEY_V, "sad"),
    (8.1, "Into the dryer I go. Wish me luck!", STANLEY_V, "nervous"),
    (10.8, "The dryer... it's glowing! That's not lint - that's a portal!", STANLEY_V, "shock"),
    (13.8, "A portal to where? The lint dimension?", STANLEY_V, "curious"),
    (17.3, "Whoa... everything here smells like fabric softener. And everyone... is a sock?", STANLEY_V, "curious"),
    (22.05, "A whole dimension of socks!", STANLEY_V, "whisper"),
    (23.8, "Welcome to the Sock Dimension. I am the Overlord.", OVERLORD_V, "smug"),
    (28.4, "The Overlord? Of all socks?", STANLEY_V, "nervous"),
    (30.8, "Ate? I collect. Every missing sock ends up here.", OVERLORD_V, "deadpan"),
    (35.6, "Billions of socks... Brenda must be in there!", STANLEY_V, "shock"),
    (37.8, "Brenda? Brenda! Is that you?", STANLEY_V, "excited"),
    (40.0, "Stanley! Three years in this pile! Where have you been?", BRENDA_V, "happy"),
    (44.9, "You may take her home. On one condition.", OVERLORD_V, "smug"),
    (48.1, "Anything! Name it!", STANLEY_V, "happy"),
    (49.8, "Clean the lint filter. Every month.", OVERLORD_V, "angry"),
    (53.0, "Brenda... we're home! I can't believe it!", STANLEY_V, "happy"),
    (55.9, "Never again. From now on, I'm hand-washing forever.", BRENDA_V, "nervous"),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
