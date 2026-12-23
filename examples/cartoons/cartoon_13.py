"""Cartoon 13 - The Group Chat: a phone that cannot stop notifying, and its owner.

A freeonis-style vertical short (720x1280 logical, rendered 1080x1920).
"""

import math

from cartoon_lib import H, W, pop
from freeonis_lib import (
    BLUE, GREEN, INK, PINK, PURPLE, RED, YELLOW,
    Humanoid, card, closeup, face, impact_text, lower_third, shock_marks,
    speed_lines, subtitle, sweat, talk_at, wall_bg,
)

TITLE = "The Group Chat"

OWNER = Humanoid(shirt=GREEN, hair="#2b2118", hair_style="bun", pants="#33415c", r=58)

OWNER_V = "supertonic:M4"
PHONE_V = "sapi:Microsoft Hedda Desktop"
CHAT_V = "kokoro:af_heart"


# ---------------------------------------------------------------- timing helpers
def line_at(scene: int, i: int, t: float) -> float:
    """Mouth flap for line `i` of `scene`, on the scene's local clock."""
    a, b = LINES_LOCAL[scene][i][:2]
    return talk_at(t, a, b)


def subs(p, t: float, scene: int, y: float | None = None):
    """Burn in every subtitle of `scene` on its local clock."""
    for a, b, text, *_ in LINES_LOCAL.get(scene, []):
        subtitle(p, text, t, a, b, y=y)


# ---------------------------------------------------------------- props
def phone(p, x, y, t, mood="idle", talk=0.0, buzz=0.0, scale=1.0, look=(0.0, 0.0), glasses=False):
    """A smartphone character with a face on its screen. (x, y) = bottom centre."""
    w, h = 230 * scale, 440 * scale
    x += math.sin(t * 42) * 6 * buzz
    p.rect((x - w / 2, y - h, x + w / 2, y), fill="#2b2b3a", outline=INK, width=5, radius=26 * scale)
    p.rect((x - w / 2 + 14 * scale, y - h + 18 * scale, x + w / 2 - 14 * scale, y - 18 * scale), fill="#bfe3ff", outline=INK, width=3, radius=16 * scale)
    # speaker notch and home bar
    p.rect((x - 26 * scale, y - h + 27 * scale, x + 26 * scale, y - h + 36 * scale), fill="#2b2b3a", radius=7 * scale)
    p.rect((x - 30 * scale, y - 34 * scale, x + 30 * scale, y - 27 * scale), fill="#2b2b3a", radius=4 * scale)
    face(p, x, y - h * 0.55, 70 * scale, t, mood=mood, talk=talk, look=look, glasses=glasses)


def notification(p, x, y, title, body, t, at=0.0, accent=GREEN):
    """A sliding-in phone notification card, (x, y) = bottom centre."""
    k = pop(t - at, 2.6)
    if k <= 0.02:
        return
    y -= (1 - k) * 46
    w, h = 400, 104
    x0 = x - w / 2
    p.rect((x0, y - h, x0 + w, y), fill="#ffffff", outline=INK, width=4, radius=18)
    p.rect((x0 + 16, y - h + 16, x0 + 80, y - h + 80), fill=accent, outline=INK, width=3, radius=12)
    for i in range(3):
        p.circle(x0 + 34 + i * 14, y - h + 48, 5, fill="#ffffff")
    p.text((x0 + 96, y - h + 32), title, size=26, fill=INK, anchor="lm")
    p.text((x0 + 96, y - h + 68), body, size=21, fill="#555555", anchor="lm")


def badge(p, x, y, n, t, at=0.0, fill=RED):
    """A round notification badge that pops in."""
    k = pop(t - at, 3)
    if k <= 0.1:
        return
    p.circle(x, y, 28 * k, fill=fill, outline=INK, width=3)
    p.text((x, y), str(n), size=28 * k, fill="#ffffff")


def heart(p, x, y, s, fill=PINK):
    p.circle(x - s * 0.38, y - s * 0.15, s * 0.4, fill=fill)
    p.circle(x + s * 0.38, y - s * 0.15, s * 0.4, fill=fill)
    p.poly([(x - s * 0.76, y), (x + s * 0.76, y), (x, y + s * 0.9)], fill=fill)


def chat_bubble(p, text, x, y, side=1, fill="#ffffff", t=0.0, at=0.0, size=26):
    """A group-chat message bubble. side 1 = tail on the left, -1 = on the right."""
    k = pop(t - at, 2.8)
    if k <= 0.02:
        return
    y -= (1 - k) * 26
    w = p.text_w(text, size) + 48
    h = size * 1.7
    x0 = x if side > 0 else x - w
    tx = x0 + (18 if side > 0 else w - 18)
    p.poly([(tx - 8, y + h / 2 - 4), (tx + 8, y + h / 2 - 4), (tx + side * 4, y + h / 2 + 16)], fill=fill)
    p.rect((x0, y - h / 2, x0 + w, y + h / 2), fill=fill, outline=INK, width=3, radius=h / 2)
    p.text((x0 + 24, y + 1), text, size=size, fill=INK, anchor="lm")


# ---------------------------------------------------------------- scenes
def s0(p, t, dur):
    card(p, "THE GROUP CHAT", "you have 47 messages.", t)


def s1(p, t, dur):
    wall_bg(p, color="#ffe8d6", floor="#e0b48a", poster=PINK)
    # wall clock: it is way too early
    p.circle(150, 250, 56, fill="#ffffff", outline=INK, width=4)
    p.line([(150, 250), (150, 212)], fill=INK, width=5)
    p.line([(150, 250), (180, 250)], fill=INK, width=5)
    p.text((150, 344), "6:00 AM", size=34, fill=INK)
    # nightstand with the phone on it
    p.rect((430, 860, 650, 1055), fill="#c98a5a", outline=INK, width=4, radius=10)
    p.rect((455, 930, 625, 1000), fill="#b5774a", outline=INK, width=3, radius=8)
    p.circle(540, 965, 12, fill=YELLOW, outline=INK, width=3)
    phone(p, 540, 860, t, mood="happy", talk=line_at(1, 0, t), buzz=1.0 if t < 1.4 else 0.3, look=(-0.4, 0))
    OWNER.draw(p, 200, 1050, t, mood="idle", talk=line_at(1, 1, t), look=(0.5, 0))
    subs(p, t, 1)


def s2(p, t, dur):
    wall_bg(p, color="#e3f0ff", floor="#c9d6e8", poster=BLUE)
    notification(p, 480, 470, "Group Chat", "12 new messages", t, at=0.4)
    badge(p, 630, 640, 47, t, at=0.2)
    heart(p, 320, 580, 24, PINK)
    heart(p, 296, 676, 16, RED)
    phone(p, 480, 1050, t, mood="smug", talk=line_at(2, 1, t), look=(-0.5, 0.1), buzz=0.3)
    OWNER.draw(p, 200, 1050, t, mood="deadpan", talk=line_at(2, 0, t), look=(0.6, -0.1))
    subs(p, t, 2)


def s3(p, t, dur):
    p.bg("#ffd8a8")
    speed_lines(p, W / 2, H * 0.4, t, color="#ffffff", n=28, r_in=250)
    closeup(p, W / 2, H * 0.4, 230, t, mood="shock", talk=line_at(3, 0, t), hair="#2b2118", hair_style="bun")
    p.circle(W / 2, H * 0.4 - 230 * 1.15, 230 * 0.3, fill="#2b2118", outline=INK, width=5)
    shock_marks(p, W / 2, H * 0.4, t, r=230)
    sweat(p, W * 0.2, H * 0.28, t)
    phone(p, W * 0.83, H * 0.9, t, scale=0.6, mood="smug", talk=line_at(3, 1, t), look=(-0.4, -0.2))
    subs(p, t, 3)


def s4(p, t, dur):
    wall_bg(p, color="#efe1f7", floor="#d8c3e8", poster=YELLOW)
    badge(p, 270, 640, 47, t, at=0.3, fill=PURPLE)
    badge(p, 600, 700, 12, t, at=0.5, fill=RED)
    phone(p, 430, 1050, t, mood="smug", talk=line_at(4, 0, t), look=(-0.2, 0.1))
    # dealer shades over the screen eyes
    _cy = 1050 - 440 * 0.55
    _ex, _ey = 70 * 0.42, -70 * 0.10
    for _side in (-1, 1):
        _x = 430 + _side * _ex
        p.rect((_x - 27, _cy + _ey - 24, _x + 27, _cy + _ey + 24), fill="#1b1b1b", outline=INK, width=3, radius=10)
        p.line([(_x - 16, _cy + _ey - 13), (_x - 6, _cy + _ey - 3)], fill="#ffffff", width=3)
    p.line([(430 - _ex + 27, _cy + _ey), (430 + _ex - 27, _cy + _ey)], fill=INK, width=6)
    OWNER.draw(p, 170, 1050, t, mood="angry", talk=line_at(4, 1, t), look=(0.6, 0))
    lower_third(p, "THE PHONE", "NOTIFICATION DEALER", t)
    subs(p, t, 4, y=H - 290)


def s5(p, t, dur):
    wall_bg(p, color="#e8f7ee", floor="#bfe0c9", poster=None)
    phone(p, 480, 1050, t, mood="smug", talk=max(line_at(5, 0, t), line_at(5, 1, t), line_at(5, 3, t)), look=(-0.5, 0))
    OWNER.draw(p, 170, 1050, t, mood="deadpan", talk=line_at(5, 2, t), look=(0.5, 0.1))
    chat_bubble(p, "Who brought snacks?", 200, 340, 1, "#ffffff", t, at=0.7)
    chat_bubble(p, "lol same", 560, 470, -1, "#d9f2ff", t, at=2.4)
    chat_bubble(p, "who is this", 200, 590, 1, "#ffffff", t, at=5.7)
    subs(p, t, 5)


def s6(p, t, dur):
    wall_bg(p, color="#fff3d6", floor="#d9b98c", poster=GREEN)
    # the shelf where the phone is supposed to stay
    p.rect((470, 930, 710, 952), fill="#b5774a", outline=INK, width=4, radius=6)
    phone(p, 600, 930, t, scale=0.9, mood="smug", talk=line_at(6, 3, t), buzz=1.0, look=(-0.6, 0))
    OWNER.draw(p, 220, 1050, t, mood="angry" if t > 1.4 else "idle", talk=max(line_at(6, 0, t), line_at(6, 2, t)), arm_r=1.0 if t > 1.4 else 0.2, look=(0.6, 0))
    for i in range(3):
        k = pop(t - (2.2 + i * 0.35), 3) if t > 2.2 + i * 0.35 else 0
        if k > 0.05:
            p.text((420 + i * 14, 680 - i * 60 - (1 - k) * 30), "ding!", size=26, fill=RED, stroke=3, stroke_fill="#ffffff")
    subs(p, t, 6)


def s7(p, t, dur):
    wall_bg(p, color="#ffe3e3", floor="#e8c0c0", poster=None)
    speed_lines(p, W / 2, H * 0.45, t, color="#ffffff", n=22, r_in=260)
    # the offending group chat, about to be crossed out
    p.rect((240, 380, 480, 470), fill="#ffffff", outline=INK, width=4, radius=14)
    p.text((360, 410), "THE GROUP CHAT", size=24, fill=INK)
    p.text((360, 444), "47 messages", size=20, fill="#666666")
    if t > 4.8:
        p.line([(250, 390), (470, 462)], fill=RED, width=10)
        p.line([(470, 390), (250, 462)], fill=RED, width=10)
    impact_text(p, "DELETE!", W / 2, H * 0.2, t - 4.8, color=RED)
    OWNER.draw(p, 180, 1050, t, mood="angry", talk=line_at(7, 0, t), arm_r=1.2, look=(0.5, 0))
    phone(p, 500, 1050, t, mood="panic", talk=line_at(7, 1, t), look=(0.3, 0), buzz=0.6)
    sweat(p, 370, 730, t)
    subs(p, t, 7)


def s8(p, t, dur):
    wall_bg(p, color="#e8e8ee", floor="#cfcfd6", poster=None)
    notification(p, 480, 520, "Group Chat 2", "everyone is here again", t, at=3.1)
    phone(p, 500, 1050, t, mood="sad" if t < 3.1 else "happy", talk=max(line_at(8, 1, t), line_at(8, 2, t)), look=(0.2, 0.4))
    OWNER.draw(p, 190, 1050, t, mood="happy" if t < 3.1 else "shock", talk=max(line_at(8, 0, t), line_at(8, 3, t)), look=(0.5, 0))
    subs(p, t, 8)


def s9(p, t, dur):
    wall_bg(p, color="#dff2e4", floor="#b8dcc2", poster=PINK)
    heart(p, 336, 640, 20, PINK)
    heart(p, 300, 566, 13, RED)
    phone(p, 500, 1050, t, mood="happy", talk=line_at(9, 1, t), look=(-0.4, 0))
    OWNER.draw(p, 220, 1050, t, mood="deadpan", talk=max(line_at(9, 0, t), line_at(9, 2, t)), look=(0.5, 0))
    impact_text(p, "THE END", W / 2, H * 0.2, t - 4.4, color=YELLOW)
    subs(p, t, 9)


SCENES = [
    (3.5, s0),
    (6.5, s1),
    (6.5, s2),
    (6.0, s3),
    (6.5, s4),
    (6.5, s5),
    (6.0, s6),
    (7.0, s7),
    (6.0, s8),
    (5.5, s9),
]

# Per-scene dialogue on the LOCAL scene clock: (start, end, text, voice[, speed][, emotion]).
# `subs()` burns these in and LINES below turns them into GLOBAL times for audio.
LINES_LOCAL = {
    1: [
        (1.2, 3.8, "Good morning! You have forty-seven messages.", PHONE_V, "happy"),
        (4.0, 6.4, "It's six in the morning.", OWNER_V, "deadpan"),
    ],
    2: [
        (0.8, 2.8, "Who is even messaging me?", OWNER_V, "curious"),
        (3.0, 6.0, "Everyone. You're extremely popular.", PHONE_V, "smug"),
    ],
    3: [
        (0.7, 2.6, "Forty-seven?!", OWNER_V, 1.1, "shock"),
        (2.8, 5.6, "Eleven are just stickers.", PHONE_V, "deadpan"),
    ],
    4: [
        (0.9, 3.6, "One more notification won't hurt you.", PHONE_V, "smug"),
        (3.8, 6.2, "That's what you said forty-seven times.", OWNER_V, "deadpan"),
    ],
    5: [
        (0.7, 2.2, "Who brought snacks?", CHAT_V, "excited"),
        (2.4, 3.6, "lol same", CHAT_V, 1.15, "happy"),
        (3.9, 5.4, "I don't know any of these people.", OWNER_V, "sad"),
        (5.6, 6.4, "who is this", CHAT_V, 1.15, "happy"),
    ],
    6: [
        (0.6, 2.0, "Okay. Phone stays on the shelf.", OWNER_V, "deadpan"),
        (2.2, 3.0, "ding!", PHONE_V, 1.2, "happy"),
        (3.2, 4.6, "I can hear you!", OWNER_V, 1.05, "angry"),
        (4.8, 5.8, "That's the point.", PHONE_V, "smug"),
    ],
    7: [
        (0.6, 3.0, "That's it! I'm deleting the group chat!", OWNER_V, 1.05, "angry"),
        (3.2, 5.2, "No! My whole family is in that chat!", PHONE_V, "shock"),
        (5.5, 6.9, "Gone.", OWNER_V, "deadpan"),
    ],
    8: [
        (0.6, 1.8, "See? Peace and quiet.", OWNER_V, "happy"),
        (1.9, 2.9, "You monster.", PHONE_V, "sad"),
        (3.1, 5.2, "New group chat: The Group Chat 2.", CHAT_V, "excited"),
        (5.3, 5.9, "NOOO!", OWNER_V, 1.1, "angry"),
    ],
    9: [
        (0.6, 2.4, "Fine. One notification.", OWNER_V, "deadpan"),
        (2.6, 4.2, "You have forty-eight messages.", PHONE_V, "happy"),
        (4.4, 5.4, "I hate you.", OWNER_V, "angry"),
    ],
}

# Global start of each scene, so local dialogue times can become LINES times.
STARTS: dict[int, float] = {}
_acc = 0.0
for _i, (_dur, _fn) in enumerate(SCENES):
    STARTS[_i] = _acc
    _acc += _dur
del _i, _dur, _fn

# (seconds, line, voice[, speed]) - GLOBAL seconds, kept in step with the subtitles.
LINES = [
    (STARTS[i] + item[0], item[2], item[3], *item[4:])
    for i, items in LINES_LOCAL.items()
    for item in items
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
