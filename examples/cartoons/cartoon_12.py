"""Cartoon 12 - Wi-Fi Wars: the router holds the household hostage.

A freeonis-style vertical short: flat 2D, thick outlines, big faces and a
negotiation that ends in movie night.
"""

import math

from cartoon_lib import H, W
from freeonis_lib import (
    GREEN, INK, PURPLE, RED, SKY, YELLOW,
    Humanoid, card, closeup, face, impact_text, lower_third, shock_marks,
    speed_lines, subtitle, sweat, talk_at, wall_bg,
)

TITLE = "Wi-Fi Wars"

MOM_V = "supertonic:F1"
KID_V = "kokoro:am_puck"
ROUTER_V = "sapi:Microsoft David Desktop"

MOM = Humanoid(skin="#f2c9a0", shirt=PURPLE, hair="#6b3e2e", hair_style="bun", pants="#2f3b52", r=52)
KID = Humanoid(skin="#c68642", shirt=GREEN, hair="#1b1b1b", hair_style="spiky", pants="#33415c", r=44)

# 3 s title + 9 story scenes = 60 s.
SCENE_DURS = [3.0, 6.0, 6.0, 6.5, 6.5, 6.5, 6.0, 6.5, 6.5, 6.5]
STARTS = []
_acc = 0.0
for _d in SCENE_DURS:
    STARTS.append(_acc)
    _acc += _d
assert abs(_acc - 60.0) < 1e-9

# key: (scene, global start, global end, subtitle text, voice, speed)
DIALOGUE = {
    "mom_watch": (1, 3.5, 6.6, "Nobody move. The Wi-Fi is watching.", MOM_V, 1.05),
    "router_own": (1, 6.8, 8.9, "I own this house!", ROUTER_V, 1.1),
    "kid_cat": (2, 9.7, 12.4, "I just wanted one cat video.", KID_V, 1.0),
    "router_start": (2, 12.6, 14.8, "That's how it starts!", ROUTER_V, 1.1),
    "mom_price": (3, 15.7, 18.3, "Fine. Name your price, Router.", MOM_V, 1.05),
    "router_demand": (3, 18.5, 21.3, "Snacks. TV. Mine.", ROUTER_V, 1.4),
    "mom_internet": (4, 22.2, 24.9, "You can't take the internet!", MOM_V, 1.05),
    "router_now": (4, 25.1, 27.8, "I am the internet now!", ROUTER_V, 1.0),
    "kid_please": (5, 28.7, 31.1, "What if we say please?", KID_V, 1.0),
    "router_table": (5, 31.2, 34.2, "Please? I want a seat at the table!", ROUTER_V, 1.1),
    "kid_unplug": (6, 35.1, 37.4, "Then no more router games.", KID_V, 1.0),
    "router_wait": (6, 37.6, 40.1, "Wait! I can be reasonable!", ROUTER_V, 1.1),
    "mom_movie": (7, 41.1, 43.9, "We want movie night, not war.", MOM_V, 1.05),
    "router_invite": (7, 44.1, 46.8, "Nobody invites me.", ROUTER_V, 1.0),
    "kid_pick": (8, 47.7, 50.0, "You can pick the movie.", KID_V, 1.0),
    "router_chair": (8, 50.2, 53.0, "Deal. But I get the big chair.", ROUTER_V, 1.15),
    "mom_deal": (9, 54.1, 56.9, "Wi-Fi stays on. You get movie night.", MOM_V, 1.1),
    "router_snacks": (9, 57.1, 59.2, "And the crunchy snacks.", ROUTER_V, 1.0),
}

# How each line is delivered (see EMOTIONS in cartoon_audio.py).
LINE_MOOD = {
    "mom_watch": "nervous",
    "router_own": "angry",
    "kid_cat": "sad",
    "router_start": "angry",
    "mom_price": "deadpan",
    "router_demand": "smug",
    "mom_internet": "angry",
    "router_now": "smug",
    "kid_please": "curious",
    "router_table": "sad",
    "kid_unplug": "smug",
    "router_wait": "nervous",
    "mom_movie": "sad",
    "router_invite": "sad",
    "kid_pick": "happy",
    "router_chair": "smug",
    "mom_deal": "happy",
    "router_snacks": "happy",
}

LINES = sorted((g0, text, voice, speed, LINE_MOOD.get(k)) for k, (_, g0, _, text, voice, speed) in DIALOGUE.items())


def _beat(key):
    scene, g0, g1, text, voice, speed = DIALOGUE[key]
    start = STARTS[scene]
    assert start - 1e-6 <= g0 < g1 <= start + SCENE_DURS[scene] + 1e-6, key
    return scene, g0 - start, g1 - start, text, voice, speed


def mouth(t, key):
    _, a, b, _, _, _ = _beat(key)
    return talk_at(t, a, b)


def say(p, t, key, y=None, size=34):
    _, a, b, text, _, _ = _beat(key)
    subtitle(p, text, t, a, b, y=y, size=size)


TABLE_Y = 900


# ---------------------------------------------------------------- props
def tv(p, x, y, w, h, t, on=False, label="NO SIGNAL"):
    p.rect((x, y, x + w, y + h), fill="#2b2b3a", outline=INK, width=5, radius=14)
    p.rect((x + 12, y + 12, x + w - 12, y + h - 12), fill=SKY if on else "#3a3a46", outline=INK, width=3, radius=8)
    if on:
        p.poly([(x + w * 0.40, y + h * 0.34), (x + w * 0.40, y + h * 0.66), (x + w * 0.63, y + h * 0.50)], fill=YELLOW, outline=INK, width=3)
        p.text((x + w / 2, y + h - 34), label, size=18, fill="#ffffff")
    else:
        for i in range(5):
            yy = y + 28 + i * 18
            p.line([(x + 22, yy), (x + w - 22, yy + 8)], fill="#6b6b78", width=3)
        p.text((x + w / 2, y + h / 2), label, size=20, fill="#ffffff")
    p.line([(x + w * 0.42, y), (x + w * 0.32, y - 28)], fill=INK, width=5)
    p.line([(x + w * 0.58, y), (x + w * 0.68, y - 28)], fill=INK, width=5)


def hostage_note(p, x, y, t):
    wob = math.sin(t * 4) * 2
    p.rect((x, y + wob, x + 220, y + 112 + wob), fill="#fff8e8", outline=INK, width=4, radius=4)
    p.text((x + 110, y + 30 + wob), "NO WI-FI", size=30, fill=RED)
    p.text((x + 110, y + 68 + wob), "until further notice", size=17, fill=INK)
    p.text((x + 110, y + 94 + wob), "- THE ROUTER", size=15, fill=INK)


def side_table(p, x, top):
    p.rect((x - 150, top, x + 150, top + 18), fill="#b07d4f", outline=INK, width=4, radius=6)
    p.line([(x - 120, top + 18), (x - 110, top + 112)], fill=INK, width=12)
    p.line([(x + 120, top + 18), (x + 110, top + 112)], fill=INK, width=12)


def wifi_waves(p, x, y, t, color=GREEN, off=False):
    if off:
        p.line([(x - 24, y - 24), (x + 24, y + 24)], fill=RED, width=6)
        p.line([(x + 24, y - 24), (x - 24, y + 24)], fill=RED, width=6)
        return
    for i in range(3):
        r = 18 + i * 16 + math.sin(t * 5 + i) * 2
        p.arc((x - r, y - r, x + r, y + r), 205, 335, fill=color, width=4)


def router(p, x, y, t, mood="angry", talk=0.0, plug=1.0, look=(0.0, 0.0), arms=0.0):
    """A pale router box with a face, antennae, LEDs and a mains cable."""
    w, h = 250, 126
    on = plug > 0.5

    p.ellipse((x - w * 0.55, y - 10, x + w * 0.55, y + 12), fill="#00000022")

    # antennae (behind the body)
    sway = math.sin(t * 3.2) * 6
    for s in (-1, 1):
        bx, by = x + s * 78, y - h
        if on:
            tx, ty = x + s * (100 + sway), y - h - 70
        else:
            tx, ty = x + s * 116, y - h - 14
        p.line([(bx, by), (tx, ty)], fill=INK, width=7)
        p.circle(tx, ty, 8, fill=RED if on else "#777777", outline=INK, width=3)
    wifi_waves(p, x, y - h - 88, t, color=GREEN, off=not on)

    # pale appliance body with a vent strip
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#e8eef2", outline=INK, width=5, radius=16)
    p.rect((x - w / 2 + 10, y - h + 8, x + w / 2 - 10, y - h + 22), fill="#c7d1d6", outline=INK, width=2, radius=6)
    p.text((x, y - h + 15), "WI-FI 6", size=13, fill=INK)

    face(p, x, y - h * 0.48, 40, t, mood=mood, talk=talk, look=look)

    # LED strip
    p.rect((x - w / 2 + 8, y - 28, x + w / 2 - 8, y - 8), fill="#2f3e5c", outline=INK, width=3, radius=7)
    for i in range(4):
        lit = on and (int(t * 5) + i) % 2 == 0
        p.circle(x - 54 + i * 36, y - 18, 5, fill=GREEN if lit else RED, outline=INK, width=2)

    # little stick arms for negotiating
    if arms > 0.01:
        for s in (-1, 1):
            sx, sy = x + s * w / 2, y - h * 0.45
            hx = sx + s * 42 * arms
            hy = sy - 30 * arms + math.sin(t * 5 + s) * 6
            p.line([(sx, sy), (hx, hy)], fill=INK, width=8)
            p.circle(hx, hy, 9, fill=YELLOW, outline=INK, width=3)

    # cable
    if on:
        p.line([(x + w / 2 - 18, y - 6), (x + w / 2 + 18, y + 30), (x + w / 2 + 8, y + 72)], fill=INK, width=6)
        p.rect((x + w / 2 - 2, y + 66, x + w / 2 + 18, y + 82), fill=RED, outline=INK, width=3, radius=3)
    else:
        p.line([(x + w / 2 - 18, y - 6), (x + w / 2 + 30, y + 38), (x + w / 2 + 12, y + 86)], fill=INK, width=6)
        p.rect((x + w / 2 + 2, y + 80, x + w / 2 + 22, y + 96), fill=RED, outline=INK, width=3, radius=3)


def sparks(p, x, y, t):
    for i in range(5):
        a = i / 5 * math.tau + t * 3
        r0 = 12 + (i % 3) * 6
        r1 = r0 + 18 + 6 * math.sin(t * 10 + i)
        p.line(
            [(x + math.cos(a) * r0, y + math.sin(a) * r0), (x + math.cos(a) * r1, y + math.sin(a) * r1)],
            fill=YELLOW,
            width=4,
        )


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "WI-FI WARS", "household hostage crisis.", t)


def s1(p, t, dur):
    wall_bg(p, color="#ffe8c2")
    tv(p, 70, 170, 250, 150, t, on=False)
    MOM.draw(
        p, 180, 1050, t,
        mood="angry" if t > 3.0 else "idle",
        talk=mouth(t, "mom_watch"),
        arm_r=0.5,
        bounce=8 * mouth(t, "mom_watch"),
    )
    side_table(p, 520, TABLE_Y)
    router(p, 520, TABLE_Y, t, mood="smug" if t < 5.0 else "angry", talk=mouth(t, "router_own"), plug=1.0, look=(-0.2, 0.1))
    say(p, t, "mom_watch")
    say(p, t, "router_own")


def s2(p, t, dur):
    wall_bg(p, color="#e3f0ff")
    hostage_note(p, 60, 340, t)
    KID.draw(
        p, 185, 1050, t,
        mood="happy" if t < 3.0 else "shock",
        talk=mouth(t, "kid_cat"),
        arm_r=0.8 if t < 3.0 else 0.2,
    )
    side_table(p, 520, TABLE_Y)
    router(p, 520, TABLE_Y, t, mood="angry", talk=mouth(t, "router_start"), plug=1.0, look=(0.3, 0.0))
    say(p, t, "kid_cat")
    say(p, t, "router_start")


def s3(p, t, dur):
    wall_bg(p, color="#efe1f7")
    tv(p, 70, 170, 250, 150, t, on=False, label="ROUTER TV")
    MOM.draw(p, 175, 1050, t, mood="deadpan", talk=mouth(t, "mom_price"), arm_r=0.7)
    side_table(p, 520, TABLE_Y)
    router(p, 520, TABLE_Y, t, mood="smug", talk=mouth(t, "router_demand"), plug=1.0, arms=1.0)
    lower_third(p, "THE ROUTER", "HOUSEHOLD CEO", max(0.0, t - 0.6), accent=RED)
    say(p, t, "mom_price", y=H - 250)
    say(p, t, "router_demand", y=H - 250)


def s4(p, t, dur):
    p.bg("#ffd8a8")
    speed_lines(p, W / 2, H * 0.4, t, color="#ffffff", n=30, r_in=220)
    closeup(
        p, W / 2, H * 0.4, 235, t,
        mood="panic" if t < 3.2 else "shock",
        talk=0.0,
        skin=KID.skin,
        hair=KID.hair,
        hair_style="spiky",
        look=(0.1, 0.1),
    )
    shock_marks(p, W / 2, H * 0.4, t, r=250)
    sweat(p, W * 0.18, H * 0.25, t)
    sweat(p, W * 0.82, H * 0.22, t + 0.6)
    say(p, t, "mom_internet")
    say(p, t, "router_now")


def s5(p, t, dur):
    wall_bg(p, color="#fff2cc")
    KID.draw(p, 185, 1050, t, mood="happy" if t < 3.5 else "idle", talk=mouth(t, "kid_please"), arm_l=0.8)
    side_table(p, 520, TABLE_Y)
    router(p, 520, TABLE_Y, t, mood="angry" if t < 4.0 else "sad", talk=mouth(t, "router_table"), plug=1.0, arms=1.0, look=(0.0, 0.1))
    say(p, t, "kid_please")
    say(p, t, "router_table")


def s6(p, t, dur):
    wall_bg(p, color="#f3d6d6", poster=None)
    plugged = 0.0 if t > 1.6 else 1.0
    KID.draw(
        p, 185, 1050, t,
        mood="angry" if t < 2.8 else "smug",
        talk=mouth(t, "kid_unplug"),
        arm_r=1.0 if t < 2.2 else 0.2,
    )
    side_table(p, 520, TABLE_Y)
    router(p, 520, TABLE_Y, t, mood="smug" if t < 1.6 else "panic", talk=mouth(t, "router_wait"), plug=plugged, look=(0.0, 0.3))
    if t > 1.4:
        impact_text(p, "UNPLUGGED!", W / 2, H * 0.28, t - 1.4, color=RED, size=84)
    if t > 1.6:
        sparks(p, 640, 980, t - 1.6)
    say(p, t, "kid_unplug")
    say(p, t, "router_wait")


def s7(p, t, dur):
    wall_bg(p, color="#e8e8ee", poster=None)
    tv(p, 70, 170, 250, 150, t, on=False)
    MOM.draw(p, 175, 1050, t, mood="sad", talk=mouth(t, "mom_movie"), arm_r=0.3)
    side_table(p, 520, TABLE_Y)
    router(p, 520, TABLE_Y, t, mood="sad", talk=mouth(t, "router_invite"), plug=0.0, look=(-0.2, 0.2))
    say(p, t, "mom_movie")
    say(p, t, "router_invite")


def s8(p, t, dur):
    wall_bg(p, color="#e3f0ff")
    tv(p, 70, 170, 250, 150, t, on=False, label="PICK A MOVIE")
    KID.draw(p, 185, 1050, t, mood="happy", talk=mouth(t, "kid_pick"), arm_r=0.8)
    side_table(p, 520, TABLE_Y)
    router(
        p, 520, TABLE_Y, t,
        mood="happy" if t > 3.2 else "smug",
        talk=mouth(t, "router_chair"),
        plug=1.0 if t > 3.2 else 0.0,
        arms=0.8 if t > 3.2 else 0.2,
    )
    if t > 3.2:
        sparks(p, 640, 980, t - 3.2)
    say(p, t, "kid_pick")
    say(p, t, "router_chair")


def s9(p, t, dur):
    wall_bg(p, color="#dff2e4")
    tv(p, 70, 170, 250, 150, t, on=True, label="MOVIE NIGHT")
    MOM.draw(p, 135, 1050, t, mood="happy", talk=mouth(t, "mom_deal"), arm_r=0.4)
    KID.draw(p, 325, 1050, t, mood="happy", talk=0.0, arm_l=0.5)
    side_table(p, 575, TABLE_Y)
    router(p, 575, TABLE_Y, t, mood="happy", talk=mouth(t, "router_snacks"), plug=1.0, arms=1.0)
    say(p, t, "mom_deal")
    say(p, t, "router_snacks")
    if t > 4.0:
        impact_text(p, "DEAL!", W / 2, H * 0.36, t - 4.0, color=YELLOW, size=92)


SCENES = [
    (SCENE_DURS[0], s0),
    (SCENE_DURS[1], s1),
    (SCENE_DURS[2], s2),
    (SCENE_DURS[3], s3),
    (SCENE_DURS[4], s4),
    (SCENE_DURS[5], s5),
    (SCENE_DURS[6], s6),
    (SCENE_DURS[7], s7),
    (SCENE_DURS[8], s8),
    (SCENE_DURS[9], s9),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
