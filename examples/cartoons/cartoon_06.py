"""Cartoon 06 - Boo Who?: a ghost is scared of its own shadow and hides in a lampshade."""

import math

from cartoon_lib import W, H, bubble, burst, caption, clamp01, cloud, dust, ground, hop, mix, pop, sparkles, wobble

TITLE = "Boo Who?"


# ------------------------------------------------------------------ props
def ghost(p, x, y, t, s=1.0, mood="happy", shadow=False, wave=0.0, look=(0, 0)):
    """A floating sheet ghost. `shadow=True` draws the spooky dark version."""
    y += math.sin(t * 2.4) * 6 * s
    body = "#3b3556" if shadow else "#f4f4ff"
    outline = "#241f38" if shadow else "#222"
    pts = []
    for i in range(13):
        a = math.pi + i / 12 * math.pi
        pts.append((x + math.cos(a) * 56 * s, y - 24 * s + math.sin(a) * 56 * s))
    pts.append((x + 56 * s, y + 46 * s))
    n = 6
    for i in range(n + 1):
        fx = x + 56 * s - i * (112 * s / n)
        fy = y + 46 * s + (10 * s if i % 2 == 0 else -2 * s) * (0.6 + 0.4 * math.sin(t * 5 + i))
        pts.append((fx, fy))
    p.poly(pts, fill=body, outline=outline, width=3)
    # little arms
    for side in (-1, 1):
        ax = x + side * (58 * s + (wave * 14 * s if side == 1 else 0))
        ay = y + 8 * s - (wave * 22 * s if side == 1 else 0)
        p.line([(x + side * 44 * s, y + 10 * s), (ax, ay)], fill=body, width=12 * s)
        p.circle(ax, ay, 7 * s, fill=body, outline=outline, width=2)
    # eyes
    ey = y - 34 * s
    for i in range(2):
        exi = x + (i - 0.5) * 36 * s
        p.ellipse((exi - 13 * s, ey - 15 * s, exi + 13 * s, ey + 15 * s), fill="#ffffff" if not shadow else "#c9c3e0", outline=outline, width=2)
        blink = math.sin(t * 2.3 + i) > 0.96
        if blink and not shadow:
            p.line([(exi - 10 * s, ey), (exi + 10 * s, ey)], fill="#222", width=3)
        else:
            p.circle(exi + look[0] * 4 * s, ey + look[1] * 4 * s, 5 * s, fill="#1b1b1b")
    # mouth
    my = y - 2 * s
    if mood == "happy":
        p.arc((x - 16 * s, my - 6 * s, x + 16 * s, my + 18 * s), 20, 160, fill=outline, width=3)
    elif mood == "scream":
        p.ellipse((x - 12 * s, my, x + 12 * s, my + 26 * s), fill="#5d1a1a", outline=outline, width=2)
    elif mood == "sad":
        p.arc((x - 14 * s, my + 10 * s, x + 14 * s, my + 26 * s), 200, 340, fill=outline, width=3)
    elif mood == "o":
        p.circle(x, my + 10 * s, 7 * s, fill="#5d1a1a", outline=outline, width=2)
    else:  # smirk
        p.arc((x - 14 * s, my - 2 * s, x + 18 * s, my + 14 * s), 330, 150, fill=outline, width=3)
    # blush
    if not shadow:
        for side in (-1, 1):
            p.ellipse((x + side * 34 * s - 8 * s, my + 4 * s, x + side * 34 * s + 8 * s, my + 12 * s), fill="#ffb3c6")


def house(p, x, y, t):
    p.rect((x + 80, y - 400, x + 140, y - 320), fill="#4a3f68", outline="#222", width=4)
    p.rect((x - 170, y - 280, x + 170, y), fill="#5a4a78", outline="#222", width=5)
    p.poly([(x - 210, y - 280), (x, y - 430), (x + 210, y - 280)], fill="#3f3560", outline="#222", width=5)
    p.rect((x - 45, y - 130, x + 45, y), fill="#2b2440", outline="#222", radius=20, width=4)
    p.circle(x + 28, y - 66, 6, fill="#f0b429")
    for i, (wx, wy) in enumerate(((x - 110, y - 210), (x + 110, y - 210), (x, y - 80))):
        lit = 0.6 + 0.4 * math.sin(t * 3 + i * 2)
        p.rect((wx - 36, wy - 44, wx + 36, wy + 30), fill=mix("#8a6a20", "#ffd93b", lit), outline="#222", radius=10, width=4)
        p.line([(wx, wy - 44), (wx, wy + 30)], fill="#222", width=3)
        p.line([(wx - 36, wy - 8), (wx + 36, wy - 8)], fill="#222", width=3)


def bat(p, x, y, t, s=1.0):
    flap = math.sin(t * 11) * 8
    p.arc((x - 36 * s, y - 20 * s - flap, x, y + 14 * s), 200, 340, fill="#2b2440", width=4)
    p.arc((x, y - 20 * s - flap, x + 36 * s, y + 14 * s), 200, 340, fill="#2b2440", width=4)
    p.circle(x, y, 9 * s, fill="#2b2440", outline="#222", width=2)
    for side in (-1, 1):
        p.poly([(x + side * 4 * s, y - 6 * s), (x + side * 10 * s, y - 18 * s), (x + side * 12 * s, y - 3 * s)], fill="#2b2440")


def cobweb(p, x, y, t):
    for i in range(4):
        a = i / 3 * math.pi / 2
        p.line([(x, y), (x + math.cos(a) * 100, y + math.sin(a) * 100)], fill="#d8d0c0", width=2)
    for r in (32, 58, 84):
        p.arc((x - r, y - r, x + r, y + r), 0, 90, fill="#d8d0c0", width=2)


def portrait(p, x, y, t, who="spooky"):
    p.rect((x - 60, y - 80, x + 60, y + 80), fill="#8a5a3a", outline="#222", width=5)
    p.rect((x - 46, y - 66, x + 46, y + 66), fill="#cfe8f7")
    if who == "carrot":
        p.poly([(x - 16, y + 40), (x + 16, y + 40), (x, y - 40)], fill="#ff8c2a", outline="#222", width=3)
        p.line([(x - 10, y - 20), (x + 10, y - 20)], fill="#222", width=3)
        p.line([(x - 8, y - 6), (x + 8, y - 6)], fill="#222", width=3)
    else:
        for side in (-1, 1):
            p.ellipse((x + side * 18 - 10, y - 6, x + side * 18 + 10, y + 16), fill="#ffffff", outline="#222", width=2)
            p.circle(x + side * 18, y + 5 + math.sin(t * 3 + side) * 3, 4, fill="#1b1b1b")
        p.arc((x - 12, y + 24, x + 12, y + 46), 200, 340, fill="#222", width=3)


def room(p, t, wall="#e8d8c8", floor="#c9a15b"):
    p.bg(wall)
    for i in range(7):
        p.rect((60 + i * 190, 0, 80 + i * 190, 620), fill=mix(wall, "#d8c0a8", 0.5))
    p.rect((0, 620, W, H), fill=floor)
    p.line([(0, 620), (W, 620)], fill="#8a5f36", width=4)
    p.rect((0, 596, W, 622), fill="#b08a5a")


def lampshade(p, x, y, t, squeeze=0.0, hop_=0.0, flicker=1.0, eyes=True, eye_look=(0, 0)):
    y -= hop_
    # base and pole
    p.ellipse((x - 46, y + 250, x + 46, y + 280), fill="#b07d4a", outline="#222", width=3)
    p.rect((x - 6, y + 60, x + 6, y + 258), fill="#c9a15b", outline="#222", width=3)
    # the bulb
    glow = mix("#fff3a0", "#ffd93b", 0.5 + 0.5 * math.sin(t * 17))
    if flicker > 0.5:
        p.circle(x, y + 52, 26 + 6 * math.sin(t * 13), fill=glow)
        for i in range(6):
            a = i / 6 * math.tau + t
            p.line([(x + math.cos(a) * 34, y + 52 + math.sin(a) * 34), (x + math.cos(a) * 48, y + 52 + math.sin(a) * 48)], fill="#ffe98a", width=3)
    # the shade
    wob = wobble(t, 5, 6)
    bot = 102 + squeeze * 30
    p.poly([(x - 62, y), (x + 62, y), (x + bot + wob, y + 84), (x - bot + wob, y + 84)], fill="#e64980", outline="#222", width=4)
    p.line([(x - 30, y + 2), (x - 42 + wob * 0.5, y + 82)], fill="#c2255c", width=4)
    p.line([(x + 30, y + 2), (x + 42 + wob * 0.5, y + 82)], fill="#c2255c", width=4)
    p.line([(x - bot + wob, y + 84), (x + bot + wob, y + 84)], fill="#222", width=4)
    if eyes:
        ey = y + 94
        for side in (-1, 1):
            ex = x + wob + side * 22
            p.ellipse((ex - 11, ey - 12, ex + 11, ey + 12), fill="#ffffff", outline="#222", width=2)
            p.circle(ex + eye_look[0] * 4, ey + eye_look[1] * 4, 4.5, fill="#1b1b1b")
        for side in (-1, 1):
            hx = x + wob + side * (bot - 12)
            p.circle(hx, y + 86, 8, fill="#f4f4ff", outline="#222", width=2)


def mirror(p, x, y, t, w=150, h=210, clean=0.0):
    p.ellipse((x - w, y - h, x + w, y + h), fill="#f0b429", outline="#222", width=5)
    p.ellipse((x - w + 18, y - h + 18, x + w - 18, y + h - 18), fill=mix("#b9c7d6", "#e8f6ff", clean), outline="#222", width=3)
    p.arc((x - w + 34, y - h + 30, x + w - 44, y + h - 50), 200, 300, fill="#ffffff", width=5)
    p.circle(x, y - h, 10, fill="#e64980", outline="#222", width=2)


def plant(p, x, y, t, shake=0.0):
    p.rect((x - 26, y - 40, x + 26, y), fill="#b07d4a", outline="#222", radius=4, width=3)
    for i in range(5):
        a = -math.pi / 2 + (i - 2) * 0.35 + math.sin(t * 6 + i) * 0.06 * shake
        p.line([(x, y - 40), (x + math.cos(a) * 80, y - 40 + math.sin(a) * 80)], fill="#4caf50", width=6)
        p.ellipse(
            (x + math.cos(a) * 72 - 14, y - 40 + math.sin(a) * 72 - 10, x + math.cos(a) * 72 + 14, y - 40 + math.sin(a) * 72 + 10),
            fill="#7ecb5a",
            outline="#2e7d32",
            width=2,
        )


# ------------------------------------------------------------------ scenes
def s1(p, t, dur):
    p.bg("#2b2440")
    for i in range(40):
        x = (i * 271 + 40) % W
        y = (i * 137 + 20) % 500
        tw = 0.5 + 0.5 * math.sin(t * 4 + i)
        p.circle(x, y, 1 + tw * 2, fill="#fff7c0")
    # the moon
    p.circle(210, 140, 70, fill="#f4f4dc")
    p.circle(190, 120, 12, fill="#e6e6c8")
    p.circle(235, 165, 8, fill="#e6e6c8")
    # drifting clouds and bats
    cloud(p, 520 + wobble(t, 10, 1), 170, 1.2, t, color="#4a4060")
    cloud(p, 1030 + wobble(t + 2, 12, 1), 110, 0.9, t + 1, color="#4a4060")
    for i in range(3):
        bx = (i * 400 + t * 90) % (W + 200) - 100
        by = 150 + i * 70 + math.sin(t * 2 + i) * 20
        bat(p, bx, by, t + i, s=1.0)
    ground(p, 620, "#3a3350")
    house(p, 900, 620, t)
    # Boo, in front, very confident
    ghost(p, 360, 500 + math.sin(t * 2) * 8, t, s=1.15, mood="smirk", wave=0.3 + 0.3 * math.sin(t * 4))
    k = pop(t, 2.5)
    p.text((W / 2, 120 - (1 - k) * 40), "BOO WHO?", size=72, fill="#fff7e8", stroke=10, stroke_fill="#222")
    bubble(p, "I'm SO scary.", 380, 360, size=30, max_chars=16)
    caption(p, "Meet Boo. Professional scarer.", size=30)


def s2(p, t, dur):
    p.bg("#5a4632")
    for i in range(9):
        p.line([(0, 80 + i * 70), (W, 80 + i * 70)], fill="#4a3826", width=3)
    # round attic window
    p.circle(1080, 160, 100, fill="#2b2440", outline="#222", width=6)
    p.circle(1060, 140, 46, fill="#f4f4dc")
    p.circle(1044, 126, 8, fill="#e6e6c8")
    p.line([(1080, 60), (1080, 260)], fill="#222", width=5)
    p.line([(980, 160), (1180, 160)], fill="#222", width=5)
    p.rect((0, 620, W, H), fill="#3a2b1c")
    p.line([(0, 620), (W, 620)], fill="#2b1f14", width=4)
    cobweb(p, 40, 40, t)
    cobweb(p, 1240, 40, t + 2)
    # junk in the attic
    p.rect((120, 500, 300, 620), fill="#8a5a3a", outline="#222", width=4)
    p.line([(120, 560), (300, 560)], fill="#222", width=3)
    p.rect((900, 540, 1040, 620), fill="#7a6a4a", outline="#222", width=4)
    p.poly([(400, 620), (420, 540), (500, 500), (580, 545), (600, 620)], fill="#d8d0c0", outline="#222", width=3)
    # Boo and its shadow
    look = (0, 0) if t < 3.5 else (1, 0)
    mood = "happy" if t < 3.5 else "o" if t < 5 else "scream"
    gx = 350 - max(0.0, t - 7.5) * 110
    wave = 0.2 + 0.2 * math.sin(t * 5)
    ghost(p, 880, 340, t, s=1.35 + 0.15 * clamp01(t - 5), mood=mood, shadow=True, wave=wave * 1.4, look=(-1, 0))
    ghost(p, gx, 520 + math.sin(t * 2.4) * 6, t, s=1.0, mood=mood, wave=wave, look=look)
    if t > 7.5:
        for i in range(4):
            p.line([(gx + 90 + i * 26, 500 + i * 14), (gx + 160 + i * 26, 500 + i * 14)], fill="#ffffff", width=4)
    if t > 5.2:
        burst(p, 700, 250, "AHHH!", t=t, size=34)
    if t > 6.2:
        bubble(p, "NOPE!", 300, 380, size=32, max_chars=8)
    caption(p, "Something is in the attic.", size=30)


def s3(p, t, dur):
    room(p, t)
    # couch
    p.rect((80, 470, 420, 620), fill="#7a5aa8", outline="#222", radius=24, width=4)
    p.rect((100, 520, 400, 620), fill="#8a6ab8", outline="#222", radius=20, width=4)
    p.rect((60, 540, 110, 620), fill="#7a5aa8", outline="#222", radius=12, width=4)
    p.rect((390, 540, 440, 620), fill="#7a5aa8", outline="#222", radius=12, width=4)
    # rug and picture
    p.ellipse((420, 606, 900, 660), fill="#e64980", outline="#c2255c", width=4)
    portrait(p, 620, 200, t, who="spooky")
    # side table with the lamp
    p.rect((760, 470, 940, 500), fill="#b07d4a", outline="#222", radius=6, width=4)
    p.rect((790, 500, 816, 620), fill="#8a5f36", outline="#222", width=3)
    p.rect((884, 500, 910, 620), fill="#8a5f36", outline="#222", width=3)
    # Boo dashes in and stuffs itself into the shade
    k = min(1.0, t / 2.0)
    gx = -120 + 930 * (k * k * (3 - 2 * k))
    gy = 540 - 120 * (k * k * (3 - 2 * k))
    if t < 2.2:
        ghost(p, gx, gy, t, s=1.0, mood="scream", wave=0.8)
        for i in range(4):
            p.line([(gx - 90 - i * 24, gy - 10 + i * 12), (gx - 150 - i * 24, gy - 10 + i * 12)], fill="#ffffff", width=4)
    squeeze = pop(clamp01((t - 2.0) / 1.2))
    lampshade(
        p,
        850,
        190,
        t,
        squeeze=squeeze,
        hop_=abs(math.sin(t * 5)) * 4 * clamp01(t - 3),
        flicker=0.5 + 0.5 * math.sin(t * 9),
        eyes=t > 3.6,
        eye_look=(0, 0),
    )
    # the shadow creeps in
    if t > 6.5:
        sx = -260 + (t - 6.5) * 170
        ghost(p, sx, 330, t, s=1.5, mood="scream", shadow=True, wave=math.sin(t * 6) * 0.5)
    if t > 4.5:
        bubble(p, "Safe in here.", 850, 150, size=26, max_chars=14)
    if t > 8.6:
        p.text((850 + wobble(t, 6, 8), 320), "!", size=46, fill="#d63031")
    caption(p, "Hiding.", size=30)


def s4(p, t, dur):
    room(p, t, wall="#c9b0d8", floor="#8a6a9a")
    # stormy window
    p.rect((120, 170, 320, 370), fill="#2b2440", outline="#222", width=6)
    p.line([(220, 170), (220, 370)], fill="#222", width=5)
    p.line([(120, 270), (320, 270)], fill="#222", width=5)
    if math.sin(t * 7) > 0.6:
        p.poly([(190, 190), (240, 250), (210, 260), (260, 330)], fill="#fff27a")
    plant(p, 1080, 620, t, shake=2.5)
    # the lamp, shaking for its life
    hop_ = abs(math.sin(t * 6)) * 12
    squeeze = 0.5 + 0.5 * math.sin(t * 8)
    flicker = 0.5 + 0.5 * math.sin(t * 17)
    eyes = int(t * 4) % 3 != 1
    lampshade(p, 850, 190, t, squeeze=squeeze, hop_=hop_, flicker=flicker, eyes=eyes, eye_look=(-1, 0))
    # the enormous shadow
    ghost(p, 620, 300, t, s=1.8 + 0.1 * math.sin(t * 3), mood="scream", shadow=True, wave=math.sin(t * 6) * 0.8)
    if t > 1.5:
        burst(p, 640, 170, "EEK!", t=t, size=38)
    if t > 5:
        bubble(p, "Go away, spooky!", 1030, 120, size=26, max_chars=12)
    caption(p, "It followed Boo home.", size=30)


def s5(p, t, dur):
    p.bg("#cfe0f0")
    for i in range(7):
        p.rect((40 + i * 190, 0, 62 + i * 190, 620), fill="#b9cfe4")
    p.rect((0, 620, W, H), fill="#8a6a4a")
    p.line([(0, 620), (W, 620)], fill="#5a4028", width=4)
    p.rect((0, 596, W, 622), fill="#b08a5a")
    p.ellipse((330, 612, 760, 656), fill="#e64980", outline="#c2255c", width=3)
    plant(p, 130, 620, t, shake=0.6)
    # the big hallway mirror
    clean = clamp01((t - 6) / 2)
    mirror(p, 900, 330, t, w=150, h=210, clean=clean)
    wave = 0.4 + 0.4 * math.sin(t * 4)
    # the reflection
    ghost(p, 900, 390, t, s=0.62, mood="happy" if t < 6.5 else "o", wave=wave)
    # the real Boo walks up to it
    gx = 250 + 310 * (min(1.0, t / 3.5) ** 0.7)
    ghost(p, gx, 540 + math.sin(t * 2.2) * 6, t, s=1.0, mood="happy" if t < 4.5 else "o", wave=wave)
    if 4.5 < t < 6.5:
        bubble(p, "It's copying me!", 520, 380, size=28, max_chars=16)
    elif t > 6.8:
        bubble(p, "That's ME!", 520, 380, size=30, max_chars=14)
        sparkles(p, 900, 330, t, n=6, spread=140)
    caption(p, "The spooky shadow... was Boo.", size=30)


def s6(p, t, dur):
    room(p, t)
    # side table with the lamp
    p.rect((910, 470, 1090, 500), fill="#b07d4a", outline="#222", radius=6, width=4)
    p.rect((940, 500, 966, 620), fill="#8a5f36", outline="#222", width=3)
    p.rect((1034, 500, 1060, 620), fill="#8a5f36", outline="#222", width=3)
    hide = t > 7
    hop_t = hop(t, 12, 1.6) if 5 < t < 7 else 0
    if not hide:
        mood = "happy" if t < 3 else "o" if t < 5 else "scream"
        ghost(p, 480, 520 + hop_t, t, s=1.0, mood=mood, wave=0.3 + 0.2 * math.sin(t * 4))
    # the hand mirror
    if t > 2.5:
        mx, my = 640, 440
        p.line([(mx, my + 40), (mx - 10, my + 100)], fill="#8a5a3a", width=8)
        p.circle(mx, my, 46, fill="#f0b429", outline="#222", width=4)
        p.circle(mx, my, 38, fill="#dff0ff", outline="#222", width=3)
        face_mood = "happy" if t < 4 else "scream"
        ghost(p, mx, my + 20, t, s=0.34, mood=face_mood, wave=0.0)
        p.arc((mx - 26, my - 30, mx + 18, my + 6), 200, 290, fill="#ffffff", width=4)
    if t > 4:
        burst(p, 640, 300, "BOO!", t=t, size=34)
    # the lampshade, waiting
    lampshade(
        p,
        1000,
        190,
        t,
        squeeze=pop(clamp01((t - 7) / 1.0)) if hide else 0.0,
        hop_=abs(math.sin(t * 5)) * 3,
        flicker=0.5 + 0.5 * math.sin(t * 9),
        eyes=hide,
        eye_look=(1, 0),
    )
    if hide:
        bubble(p, "Nope nope nope!", 1000, 150, size=24, max_chars=12)
    if t > 8.5:
        caption(p, "Professional scarer. Amateur brave.", size=28)
    elif t > 3:
        caption(p, "Boo meets the mirror.", size=28)


SCENES = [(10.0, s1), (10.0, s2), (10.0, s3), (10.0, s4), (10.0, s5), (10.0, s6)]

# (seconds, line, Kokoro voice[, speed]) - kept in step with the bubbles.
# Boo = af_sky (light, nervous ghost).
LINES = [
    (1.0, "I'm SO scary.", "af_sky", 1.05),
    (15.2, "AHHH!", "af_sky", 1.3),
    (16.4, "NOPE!", "af_sky", 1.2),
    (24.6, "Safe in here.", "af_sky"),
    (35.0, "Go away, spooky!", "af_sky", 1.1),
    (44.5, "It's copying me!", "af_sky"),
    (46.9, "That's ME!", "af_sky"),
    (54.2, "BOO!", "af_sky", 1.1),
    (57.0, "Nope nope nope!", "af_sky", 1.15),
]

if __name__ == "__main__":
    import sys

    from cartoon_lib import render

    render(sys.modules[__name__])
