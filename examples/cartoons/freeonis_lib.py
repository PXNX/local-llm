"""Flat 2D dialogue-cartoon kit in the 'freeonis' style.

Thick dark outlines, saturated flat colours, big expressive faces, snappy
two-hander skits and bold hand-lettered captions - the look of Ukrainian
satirical YouTube animation shorts. Sits on top of cartoon_lib's Pen:

    from cartoon_lib import W, H
    from freeonis_lib import Humanoid, face, wall_bg, lower_third, impact_text

    TITLE = "The Smart Fridge"
    SCENES = [(8.0, s1), (8.0, s2), ...]          # seconds, draw fn(p, t, dur)
    LINES = [(2.0, "What's for dinner?", "sapi:Microsoft Zira Desktop"), ...]

Works in landscape (1280x720) and portrait (720x1280, the shorts format);
everything is drawn through the Pen in logical canvas coordinates.
"""

from __future__ import annotations

import math

from cartoon_lib import H, W, Pen, clamp01, ease, mix, pop, wobble

INK = "#222222"
PAPER = "#fff8e8"

# the flat, saturated freeonis palette
RED = "#e63946"
YELLOW = "#ffd23f"
GREEN = "#43aa8b"
BLUE = "#4d96ff"
PURPLE = "#9b5de5"
ORANGE = "#ff8c42"
PINK = "#ff7aa2"
SKY = "#8ecae6"
CREAM = "#f4e3c3"


# ---------------------------------------------------------------- timing helpers
def talk_at(t: float, start: float, end: float, fade: float = 0.12) -> float:
    """Mouth flap amount (0..1) while a line plays between start and end."""
    if t < start - fade or t > end + fade:
        return 0.0
    return clamp01(min((t - (start - fade)) / fade, ((end + fade) - t) / fade, 1.0))


def poses(t: float, keys: list[tuple[float, dict]], ease_fn=None) -> dict:
    """Blend a timeline of pose dicts: [(t0, {"arm_r": 0.0}), (1.2, {"arm_r": 1.0}), ...].

    Every parameter is smoothed (ease in-out) between its neighbouring keys, so
    a character glides from pose to pose instead of snapping.
    """
    e = ease_fn or ease
    out: dict = {}
    if not keys:
        return out
    params = {k for _at, pose in keys for k in pose}
    for name in params:
        stops = [(at, pose[name]) for at, pose in keys if name in pose]
        if not stops:
            continue
        if t <= stops[0][0]:
            out[name] = stops[0][1]
            continue
        for (a, va), (b, vb) in zip(stops, stops[1:]):
            if a <= t < b:
                out[name] = va + (vb - va) * e((t - a) / max(1e-6, b - a))
                break
        else:
            out[name] = stops[-1][1]
    return out


def enter(t: float, at: float = 0.0, dur: float = 0.35) -> float:
    """0 -> 1 entrance progress, for sliding characters in."""
    return clamp01((t - at) / dur)


# ---------------------------------------------------------------- the face
def face(
    p: Pen,
    cx: float,
    cy: float,
    r: float,
    t: float,
    mood: str = "idle",
    talk: float = 0.0,
    look: tuple[float, float] = (0.0, 0.0),
    glasses: bool = False,
    sync: bool = False,
):
    """A big freeonis face centred on (cx, cy) with 'head radius' r.

    Used for humanoid heads and for object characters (fridges, phones,
    toasters ...). Moods: idle, happy, angry, shock, sad, smug, deadpan, panic,
    listening, worried. `talk` (0..1) opens the mouth; with `sync` it is taken
    as the real loudness envelope (no extra flap), as `acting.Acting` provides.
    `look` shifts the pupils.
    """
    ex = r * 0.42  # eye distance from centre
    ey = -r * 0.10
    ew, eh = r * 0.30, r * 0.34  # eye half-size
    wide = mood in ("shock", "panic")
    blink = (not wide) and (math.sin(t * 2.3 + cx * 0.013) > 0.96)
    pupil = {"shock": r * 0.08, "panic": r * 0.09, "angry": r * 0.11, "happy": r * 0.14}.get(mood, r * 0.13)
    for side in (-1, 1):
        x = cx + side * ex
        p.ellipse((x - ew, cy + ey - eh, x + ew, cy + ey + eh), fill="#ffffff", outline=INK, width=max(2, r * 0.06))
        if blink:
            p.line([(x - ew * 0.8, cy + ey), (x + ew * 0.8, cy + ey)], fill=INK, width=max(2, r * 0.07))
        else:
            px = x + look[0] * r * 0.12
            py = cy + ey + look[1] * r * 0.12
            p.circle(px, py, pupil, fill="#1b1b1b")
            if mood == "happy":
                p.circle(px - pupil * 0.35, py - pupil * 0.4, pupil * 0.32, fill="#ffffff")
        if mood in ("smug", "deadpan", "sad") and not blink:
            # a heavy upper lid
            lid = cy + ey - eh * (0.15 if mood == "smug" else 0.35)
            p.line([(x - ew, lid), (x + ew, lid)], fill=INK, width=max(2, r * 0.06))

    # brows: outer end at `by`, inner end shifted by `inner` (down = angry)
    bw = r * 0.30
    by = cy - r * 0.58
    lift = {"shock": r * 0.16, "panic": r * 0.12, "worried": r * 0.07, "listening": r * 0.05}.get(mood, 0.0)
    inner = {"angry": r * 0.16, "sad": -r * 0.12, "worried": -r * 0.16}.get(mood, 0.0)
    for side in (-1, 1):
        xi = cx + side * (ex - bw)
        xo = cx + side * (ex + bw)
        yo = by - lift
        yi = by - lift + inner
        if mood == "smug" and side > 0:
            yi -= r * 0.22
            yo -= r * 0.22
        p.line([(xo, yo), (xi, yi)], fill=INK, width=max(2, r * 0.09))

    if glasses:
        for side in (-1, 1):
            x = cx + side * ex
            p.circle(x, cy + ey, ew * 1.35, fill=None, outline=INK, width=max(2, r * 0.05))
        p.line([(cx - ex + ew, cy + ey), (cx + ex - ew, cy + ey)], fill=INK, width=max(2, r * 0.05))

    # mouth
    my = cy + r * 0.46
    corner = {"happy": -0.10, "angry": 0.10, "sad": 0.14, "worried": 0.10, "smug": -0.06}.get(mood, 0.0) * r
    open_ = clamp01(talk)
    if not sync:
        open_ *= 0.35 + 0.65 * abs(math.sin(t * 21.0))
    if open_ > 0.08:
        mh = r * 0.40 * open_
        mw = r * (0.24 + 0.14 * open_)
        p.ellipse((cx - mw, my - mh + corner, cx + mw, my + mh + corner), fill="#5d1a1a", outline=INK, width=max(2, r * 0.06))
        if mood in ("happy", "angry", "panic", "worried"):
            th = mh * 0.45
            p.rect((cx - mw * 0.7, my - mh * 0.7 + corner, cx + mw * 0.7, my - mh * 0.7 + th + corner), fill="#ffffff")
        p.ellipse((cx - mw * 0.5, my + mh * 0.2 + corner, cx + mw * 0.5, my + mh * 0.85 + corner), fill="#e88")
        return
    if mood == "happy":
        p.arc((cx - r * 0.3, my - r * 0.2, cx + r * 0.3, my + r * 0.2), 20, 160, fill=INK, width=max(2, r * 0.08))
    elif mood == "angry":
        p.line([(cx - r * 0.28, my + r * 0.06), (cx + r * 0.28, my + r * 0.06)], fill=INK, width=max(2, r * 0.08))
        p.line([(cx - r * 0.28, my + r * 0.06), (cx - r * 0.34, my - r * 0.08)], fill=INK, width=max(2, r * 0.08))
    elif mood == "sad":
        p.arc((cx - r * 0.26, my, cx + r * 0.26, my + r * 0.24), 200, 340, fill=INK, width=max(2, r * 0.08))
    elif mood == "worried":
        p.line([(cx - r * 0.22, my + r * 0.05), (cx, my - r * 0.05), (cx + r * 0.22, my + r * 0.05)], fill=INK, width=max(2, r * 0.07))
    elif mood == "shock":
        p.ellipse((cx - r * 0.16, my - r * 0.18, cx + r * 0.16, my + r * 0.2), fill="#5d1a1a", outline=INK, width=max(2, r * 0.06))
    elif mood == "panic":
        p.ellipse((cx - r * 0.2, my - r * 0.14, cx + r * 0.2, my + r * 0.22), fill="#5d1a1a", outline=INK, width=max(2, r * 0.06))
        p.line([(cx - r * 0.12, my - r * 0.02), (cx + r * 0.12, my - r * 0.02)], fill="#ffffff", width=max(2, r * 0.05))
    elif mood == "smug":
        p.arc((cx - r * 0.24, my - r * 0.08, cx + r * 0.3, my + r * 0.16), 330, 150, fill=INK, width=max(2, r * 0.08))
    elif mood == "deadpan":
        p.line([(cx - r * 0.24, my), (cx + r * 0.24, my)], fill=INK, width=max(2, r * 0.08))
    elif mood == "listening":
        p.arc((cx - r * 0.2, my - r * 0.16, cx + r * 0.2, my + r * 0.1), 15, 165, fill=INK, width=max(2, r * 0.07))
    else:  # idle
        p.arc((cx - r * 0.22, my - r * 0.12, cx + r * 0.22, my + r * 0.14), 15, 165, fill=INK, width=max(2, r * 0.07))


# ---------------------------------------------------------------- the humanoid
# Gesture presets: extra pose on top of the call's own arm/lean arguments.
GESTURES = {
    "wave": lambda t: dict(arm_r=0.85 + 0.2 * math.sin(t * 10)),
    "point": lambda t: dict(arm_r=0.9, lean=0.12),
    "shrug": lambda t: dict(arm_l=0.75, arm_r=0.75, nod=-0.08),
    "think": lambda t: dict(arm_r=0.1, nod=0.1, lean=-0.05),
    "cheer": lambda t: dict(arm_l=1.0 + 0.1 * math.sin(t * 9), arm_r=1.0 + 0.1 * math.sin(t * 9 + 1)),
    "facepalm": lambda t: dict(arm_r=0.95, nod=0.18, lean=0.1),
    "talky": lambda t: dict(arm_r=0.3 + 0.15 * math.sin(t * 7), arm_l=0.15 + 0.1 * math.sin(t * 5 + 1)),
}


class Humanoid:
    """A flat, thick-outlined person. (x, y) is where the feet stand."""

    def __init__(
        self,
        skin: str = "#f2c9a0",
        shirt: str = RED,
        hair: str = "#2b2118",
        hair_style: str = "short",
        pants: str = "#33415c",
        glasses: bool = False,
        r: float = 44,
        hat: str | None = None,
        beard: bool = False,
    ):
        self.skin, self.shirt, self.hair = skin, shirt, hair
        self.hair_style, self.pants = hair_style, pants
        self.glasses, self.r = glasses, r
        self.hat, self.beard = hat, beard

    def draw(
        self,
        p: Pen,
        x: float,
        y: float,
        t: float,
        mood: str = "idle",
        talk: float = 0.0,
        flip: int = 1,
        arm_l: float = 0.0,
        arm_r: float = 0.0,
        look: tuple[float, float] = (0.0, 0.0),
        bounce: float = 0.0,
        sync: bool = False,
        lean: float = 0.0,
        nod: float = 0.0,
        walk: float = 0.0,
        gesture: str | None = None,
    ):
        r = self.r
        if gesture in GESTURES:
            g = GESTURES[gesture](t)
            arm_l = g.get("arm_l", arm_l)
            arm_r = g.get("arm_r", arm_r)
            lean = g.get("lean", lean)
            nod = g.get("nod", nod)
        breath = math.sin(t * 2.1) * r * 0.015
        y -= abs(math.sin(t * 6)) * bounce
        y += math.sin(t * 1.7 + x * 0.01) * r * 0.03 - breath  # idle sway + breathing
        head_cy = y - r * 5.6 + nod * r * 0.8 + breath + math.sin(t * 11) * talk * r * 0.05
        hx = x + lean * r * 0.9
        lw = max(2, r * 0.09)
        stride = math.sin(t * 9.0) * walk

        # feet
        for side in (-1, 1):
            fx = x + side * r * 0.5 + stride * side * r * 0.55
            fy = y - r * 0.18 - max(0.0, stride * side) * r * 0.3
            p.ellipse((fx - r * 0.34, fy, fx + r * 0.34, fy + r * 0.3), fill=INK)
        # legs
        for side in (-1, 1):
            fx = x + side * r * 0.5 + stride * side * r * 0.55
            fy = y - r * 0.1 - max(0.0, stride * side) * r * 0.3
            for fill, width in ((self.pants, int(r * 0.34)), (INK, max(2, int(r * 0.06)))):
                p.line([(x + side * r * 0.32, y - r * 2.2), (fx, fy)], fill=fill, width=width)

        # arms (behind the torso), thick lines with round hands
        for side, swing in ((-1, arm_l), (1, arm_r)):
            sx, sy = x + side * r * 0.95 + lean * r * 0.3, y - r * 3.3
            hxand = sx + side * r * 0.75
            hy = sy + r * 1.35 - swing * r * 1.6
            p.line([(sx, sy), (hxand, hy)], fill=self.skin, width=int(r * 0.3))
            p.line([(sx, sy), (hxand, hy)], fill=INK, width=max(2, int(r * 0.05)))
            p.circle(hxand, hy, r * 0.19, fill=self.skin, outline=INK, width=lw)

        # torso (leans half as far as the head)
        tx = lean * r * 0.35
        p.rect((x - r * 1.1 + tx, y - r * 4.4, x + r * 1.1 + tx, y - r * 1.9), fill=self.shirt, outline=INK, width=lw, radius=r * 0.45)

        # neck: a slanted quad from the torso up to the (leaning) head
        nw = r * 0.24
        p.poly(
            [(x - nw, y - r * 4.05), (x + nw, y - r * 4.05), (hx + nw, head_cy + r * 0.7), (hx - nw, head_cy + r * 0.7)],
            fill=self.skin, outline=INK, width=lw,
        )

        # from here on the head owns the x: it leans
        x = hx

        # head
        p.ellipse((x - r * 1.02, head_cy - r, x + r * 1.02, head_cy + r), fill=self.skin, outline=INK, width=lw)
        # ears
        for side in (-1, 1):
            p.circle(x + side * r * 1.2, head_cy + r * 0.15, r * 0.16, fill=self.skin, outline=INK, width=lw)

        # hair
        hs = self.hair_style
        if hs == "short":
            p.arc((x - r * 1.04, head_cy - r * 1.05, x + r * 1.04, head_cy + r * 0.55), 180, 360, fill=self.hair, width=int(r * 0.34))
        elif hs == "bald":
            p.arc((x - r * 0.45, head_cy - r * 0.95, x - r * 0.02, head_cy - r * 0.62), 150, 265, fill="#ffffffaa", width=max(2, int(r * 0.07)))
        elif hs == "curly":
            for i in range(6):
                a = math.pi + i * math.pi / 5
                p.circle(x + math.cos(a) * r * 0.82, head_cy + math.sin(a) * r * 0.9, r * 0.34, fill=self.hair, outline=INK, width=lw)
        elif hs == "spiky":
            pts = [(x - r * 1.05, head_cy - r * 0.35)]
            for i in range(7):
                pts.append((x - r * 1.05 + i * r * 0.35, head_cy - r * (1.35 if i % 2 else 0.95)))
            pts.append((x + r * 1.05, head_cy - r * 0.35))
            p.poly(pts, fill=self.hair, outline=INK, width=lw)
        elif hs == "bun":
            p.circle(x, head_cy - r * 1.15, r * 0.32, fill=self.hair, outline=INK, width=lw)
            p.arc((x - r * 1.04, head_cy - r * 1.05, x + r * 1.04, head_cy + r * 0.45), 180, 360, fill=self.hair, width=int(r * 0.3))
        elif hs == "ponytail":
            p.ellipse((x + r * 0.55, head_cy - r * 0.5, x + r * 1.6, head_cy + r * 0.95), fill=self.hair, outline=INK, width=lw)
            p.arc((x - r * 1.04, head_cy - r * 1.05, x + r * 1.04, head_cy + r * 0.45), 180, 360, fill=self.hair, width=int(r * 0.3))
        elif hs == "pigtails":
            for side in (-1, 1):
                p.circle(x + side * r * 1.18, head_cy - r * 0.05, r * 0.35, fill=self.hair, outline=INK, width=lw)
            p.arc((x - r * 1.04, head_cy - r * 1.05, x + r * 1.04, head_cy + r * 0.45), 180, 360, fill=self.hair, width=int(r * 0.3))
        elif hs == "mohawk":
            for i in range(4):
                hx = x - r * 0.5 + i * r * 0.33
                p.poly([(hx - r * 0.12, head_cy - r * 0.85), (hx, head_cy - r * 1.5), (hx + r * 0.12, head_cy - r * 0.85)], fill=self.hair, outline=INK, width=lw)
        elif hs == "long":
            p.rect((x - r * 1.15, head_cy - r * 0.9, x + r * 1.15, head_cy + r * 1.1), fill=self.hair, outline=INK, width=lw, radius=r * 0.5)
            p.ellipse((x - r * 0.85, head_cy - r * 0.75, x + r * 0.85, head_cy + r * 0.8), fill=self.skin, outline=None)

        if self.beard:
            p.ellipse((x - r * 0.78, head_cy + r * 0.3, x + r * 0.78, head_cy + r * 1.32), fill=self.hair, outline=INK, width=lw)
            p.ellipse((x - r * 0.45, head_cy + r * 0.5, x + r * 0.45, head_cy + r * 0.98), fill=self.skin)

        if self.hat == "cap":
            p.arc((x - r * 1.05, head_cy - r * 1.35, x + r * 1.05, head_cy + r * 0.1), 180, 360, fill=INK, width=int(lw * 2.2))
            p.arc((x - r * 1.05, head_cy - r * 1.35, x + r * 1.05, head_cy + r * 0.1), 180, 360, fill=RED, width=int(lw * 1.4))
            p.rect((x - r * 0.2, head_cy - r * 1.1, x + r * 1.4, head_cy - r * 0.78), fill=RED, outline=INK, width=lw, radius=r * 0.12)
        elif self.hat == "beanie":
            p.arc((x - r * 1.05, head_cy - r * 1.4, x + r * 1.05, head_cy + r * 0.15), 180, 360, fill=INK, width=int(lw * 2.2))
            p.arc((x - r * 1.05, head_cy - r * 1.4, x + r * 1.05, head_cy + r * 0.15), 180, 360, fill=GREEN, width=int(lw * 1.4))
            p.circle(x, head_cy - r * 1.45, r * 0.18, fill=YELLOW, outline=INK, width=lw)
        elif self.hat == "top":
            p.rect((x - r * 0.62, head_cy - r * 2.0, x + r * 0.62, head_cy - r * 0.95), fill=INK, outline=INK, width=lw, radius=r * 0.08)
            p.rect((x - r * 1.15, head_cy - r * 1.05, x + r * 1.15, head_cy - r * 0.82), fill=INK, outline=INK, width=lw, radius=r * 0.1)

        face(p, x, head_cy, r, t, mood=mood, talk=talk, look=(look[0] * flip, look[1]), glasses=self.glasses, sync=sync)


# ---------------------------------------------------------------- backgrounds
def wall_bg(p: Pen, t: float = 0.0, color: str = CREAM, floor: str = "#d9b98c", floor_y: float | None = None, poster: str | None = YELLOW):
    fy = floor_y if floor_y is not None else H * 0.82
    p.bg(color)
    p.rect((0, fy, W, H), fill=floor)
    p.line([(0, fy), (W, fy)], fill=INK, width=4)
    if poster:
        pw = min(150, W * 0.22)
        px, py = W * 0.66, fy * 0.2
        p.rect((px, py, px + pw, py + pw * 0.72), fill="#ffffff", outline=INK, width=4)
        p.rect((px + 12, py + 12, px + pw - 12, py + pw * 0.72 - 12), fill=poster)
        p.circle(px + pw / 2, py + pw * 0.36, pw * 0.16, fill="#ffffff")


def sky_bg(p: Pen, t: float = 0.0, sky: str = SKY, ground_color: str = "#7ecb5a", ground_y: float | None = None, sun: bool = True):
    gy = ground_y if ground_y is not None else H * 0.74
    p.bg(sky)
    p.rect((0, gy, W, H), fill=ground_color)
    p.line([(0, gy), (W, gy)], fill=INK, width=4)
    if sun:
        sx, sy = W * 0.84, H * 0.13
        for i in range(10):
            a = i / 10 * math.tau + t * 0.3
            p.line([(sx + math.cos(a) * 54, sy + math.sin(a) * 54), (sx + math.cos(a) * 70, sy + math.sin(a) * 70)], fill=YELLOW, width=5)
        p.circle(sx, sy, 44, fill=YELLOW, outline=INK, width=4)


def studio_bg(p: Pen, t: float = 0.0, wall: str = "#26355c", desk_y: float | None = None):
    """A flat news-studio set: wall, big screen, desk."""
    dy = desk_y if desk_y is not None else H * 0.8
    p.bg(wall)
    # screen
    sw, sh = W * 0.5, H * 0.3
    sx, sy = W * 0.5 - sw / 2, H * 0.12
    p.rect((sx, sy, sx + sw, sy + sh), fill="#0f1a30", outline=INK, width=5, radius=10)
    p.circle(sx + sw / 2, sy + sh / 2, min(sw, sh) * 0.28, fill=RED, outline="#ffffff", width=4)
    p.text((sx + sw / 2, sy + sh / 2), "LIVE", size=min(sw, sh) * 0.2, fill="#ffffff")
    # desk
    p.rect((W * 0.18, dy, W * 0.82, H), fill="#1b2a4a", outline=INK, width=5, radius=14)
    p.rect((W * 0.18, dy, W * 0.82, dy + 26), fill="#e63946")
    p.circle(W * 0.5, dy + 90, 34, fill="#ffffff", outline=INK, width=4)
    p.text((W * 0.5, dy + 90), "N", size=34, fill=RED)


# ---------------------------------------------------------------- overlays
def lower_third(p: Pen, name: str, role: str = "", t: float = 0.0, accent: str = RED, bar: str = "#1b2a4a"):
    """The news chyron: name over role, sliding in from the left."""
    k = pop(t, 3)
    y0 = H - 168
    w = min(W - 60, max(p.text_w(name, 40) + 130, p.text_w(role, 26) + 90))
    x0 = 30 - (1 - k) * (w + 60)
    h1 = 66
    p.rect((x0, y0, x0 + w, y0 + h1), fill=bar, outline=INK, width=3, radius=8)
    p.rect((x0, y0, x0 + 16, y0 + h1), fill=accent)
    p.text((x0 + 38, y0 + h1 / 2), name, size=40, fill="#ffffff", anchor="lm")
    if role:
        p.rect((x0, y0 + h1, x0 + w * 0.8, y0 + h1 + 42), fill=accent, outline=INK, width=3)
        p.text((x0 + 38, y0 + h1 + 21), role, size=26, fill="#ffffff", anchor="lm")


def impact_text(p: Pen, text: str, cx: float, cy: float, t: float, color: str = YELLOW, fg: str = INK, size: float = 78, tilt: float = 0.0):
    """A big popping word with a thick coloured outline."""
    k = pop(t, 2.6)
    if k <= 0.01:
        return
    sz = size * (0.55 + 0.45 * k)
    p.text((cx + tilt * 30 * (1 - k), cy), text, size=sz, fill=fg, stroke=max(2, sz * 0.13), stroke_fill=color)


def speed_lines(p: Pen, cx: float, cy: float, t: float = 0.0, n: int = 30, color: str = "#ffffff", r_in: float = 150, r_out: float | None = None, width: float = 5):
    """Radial manga focus lines around (cx, cy)."""
    rout = r_out or max(W, H) * 0.9
    for i in range(n):
        a = i / n * math.tau + (i % 3) * 0.11
        ri = r_in * (0.75 + 0.5 * ((i * 7) % 5) / 5) * (1 + 0.04 * math.sin(t * 10 + i))
        p.line(
            [(cx + math.cos(a) * ri, cy + math.sin(a) * ri * 0.82), (cx + math.cos(a) * rout, cy + math.sin(a) * rout * 0.82)],
            fill=color,
            width=width,
        )


def sweat(p: Pen, x: float, y: float, t: float, color: str = "#bfe3ff"):
    yy = y + (t * 70) % 46
    p.ellipse((x - 9, yy - 9, x + 9, yy + 9), fill=color, outline=INK, width=2)
    p.poly([(x - 8, yy - 3), (x + 8, yy - 3), (x, yy - 28)], fill=color, outline=INK, width=2)


def shock_marks(p: Pen, x: float, y: float, t: float, r: float = 120, color: str = YELLOW):
    for i, (dx, dy) in enumerate(((-1.05, -0.85), (1.05, -0.85), (-1.2, 0.1), (1.2, 0.1))):
        k = 1 + 0.18 * math.sin(t * 14 + i * 2)
        sz = r * 0.38 * k
        p.text((x + dx * r, y + dy * r), "!", size=sz, fill=color, stroke=max(2, sz * 0.16), stroke_fill=INK)


def closeup(
    p: Pen,
    cx: float,
    cy: float,
    r: float,
    t: float,
    mood: str = "shock",
    talk: float = 0.0,
    skin: str = "#f2c9a0",
    hair: str = "#2b2118",
    hair_style: str = "short",
    look: tuple[float, float] = (0.0, 0.0),
    sync: bool = False,
):
    """A giant reaction face filling the frame, hair and ears included."""
    lw = max(3, r * 0.05)
    if hair_style == "long":
        p.ellipse((cx - r * 1.3, cy - r * 1.05, cx + r * 1.3, cy + r * 1.45), fill=hair, outline=INK, width=lw)
    # ears
    for side in (-1, 1):
        p.circle(cx + side * r * 1.16, cy + r * 0.1, r * 0.18, fill=skin, outline=INK, width=lw)
    # head
    p.ellipse((cx - r, cy - r, cx + r, cy + r), fill=skin, outline=INK, width=lw)
    # hair on top
    if hair_style == "long":
        p.arc((cx - r * 1.04, cy - r * 1.02, cx + r * 1.04, cy + r * 0.3), 180, 360, fill=hair, width=int(r * 0.26))
    elif hair_style == "spiky":
        pts = [(cx - r * 1.02, cy - r * 0.3)]
        for i in range(7):
            pts.append((cx - r * 1.02 + i * r * 0.34, cy - r * (1.3 if i % 2 else 0.95)))
        pts.append((cx + r * 1.02, cy - r * 0.3))
        p.poly(pts, fill=hair, outline=INK, width=lw)
    else:
        p.arc((cx - r * 1.02, cy - r * 1.02, cx + r * 1.02, cy + r * 0.4), 180, 360, fill=hair, width=int(r * 0.3))
    face(p, cx, cy, r, t, mood=mood, talk=talk, look=look, sync=sync)


def card(p: Pen, title: str, sub: str = "", t: float = 0.0, bg: str = YELLOW, fg: str = INK, accent: str = RED):
    """A full-screen flat title card."""
    p.bg(bg)
    stripe = mix(bg, "#ffffff", 0.22)
    for i in range(-2, 8):
        p.poly([(i * 190, 0), (i * 190 + 90, 0), (i * 190 + 90 - 240, H), (i * 190 - 240, H)], fill=stripe)
    k = pop(t, 2.4)
    size = 96.0
    while size > 24 and p.text_w(title, size) > W * 0.88:
        size -= 4
    p.text((W / 2, H * 0.42), title, size=size * (0.6 + 0.4 * k), fill=fg, stroke=max(4, size * 0.1), stroke_fill="#ffffff")
    if sub:
        p.text((W / 2, H * 0.58), sub, size=40, fill=fg)


def prop_rect(p: Pen, box, fill: str, radius: float = 10, width: float = 4):
    p.rect(box, fill=fill, outline=INK, width=width, radius=radius)


def subtitle(p: Pen, text: str, t: float, start: float, end: float, y: float | None = None, size: float = 34, fill: str = "#ffffff", stroke: str = INK):
    """Shorts-style burned-in subtitles: wrapped, centred, only while a line plays."""
    if t < start or t > end:
        return
    y = y if y is not None else H - 46
    words = text.split()
    lines, line = [], ""
    for w in words:
        probe = (line + " " + w).strip()
        if p.text_w(probe, size) > W * 0.9 and line:
            lines.append(line)
            line = w
        else:
            line = probe
    if line:
        lines.append(line)
    for i, l in enumerate(lines):
        yy = y - (len(lines) - 1 - i) * size * 1.3
        p.text((W / 2, yy), l, size=size, fill=fill, stroke=max(2, size * 0.14), stroke_fill=stroke)
