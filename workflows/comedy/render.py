"""Draws the plan frame by frame (a pure function of time) and encodes it in parallel: the timeline
is split into chunks, each worker process pipes raw frames into its own ffmpeg (H.264), the chunks
are joined without re-encoding and the mixed audio is added."""
import hashlib
import json
import math
import os
import random
import subprocess
import sys
from collections import OrderedDict
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageOps

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
sys.path.insert(0, str(REPO / "topvideos"))
import make_top5 as top5  # noqa: E402

import cast as cast_mod  # noqa: E402
import scene as scene_mod  # noqa: E402

FONT = REPO / "stickers" / "fonts" / "Fredoka.ttf"
ZOOM_MAX = 3.2


def ease_out(k):
    k = min(1.0, max(0.0, k))
    return 1 - (1 - k) ** 3


def ease_in(k):
    k = min(1.0, max(0.0, k))
    return k * k


def at(changes, t, default=None):
    """Value of the last (time, value) change at or before t."""
    v = default
    for ct, cv in changes:
        if ct <= t:
            v = cv
        else:
            break
    return v


def sub_font(size):
    try:
        f = ImageFont.truetype(str(FONT), size)
        try:
            f.set_variation_by_axes([600])
        except Exception:
            pass
        return f
    except OSError:
        return scene_mod.font(size)


# ---------------------------------------------------------------- sprites
class Sprite:
    """A drawing kept at the largest size it is ever shown at, plus halved mip levels; any size is
    then one cheap bilinear resize away."""

    def __init__(self, img, max_h):
        img = img.convert("RGBA")
        box = img.getchannel("A").getbbox()
        if box:
            img = img.crop(box)
        h = max(8, int(min(max_h, 2600)))
        img = img.resize((max(1, round(img.width * h / img.height)), h), Image.LANCZOS)
        self.mips = [img]
        while self.mips[-1].height > 64:
            m = self.mips[-1]
            self.mips.append(m.resize((max(1, m.width // 2), max(1, m.height // 2)), Image.BILINEAR))
        self.aspect = img.width / img.height
        self.cache = OrderedDict()

    def get(self, w, h):
        w, h = max(1, int(w)), max(1, int(h))
        key = (w, h)
        if key in self.cache:
            self.cache.move_to_end(key)
            return self.cache[key]
        src = self.mips[0]
        for m in self.mips:
            if m.height >= h:
                src = m
        im = src.resize((w, h), Image.BILINEAR)
        self.cache[key] = im
        if len(self.cache) > 12:
            self.cache.popitem(last=False)
        return im


class SvgSprite:
    """A vector drawing re-rasterized at the size it is shown at, so close-ups stay sharp. Heights
    are rounded up to ~5% steps (rasterized once per step, then scaled down a little to the exact
    size), so a slow camera push-in doesn't re-render the SVG every frame."""

    STEP = 1.05

    def __init__(self, path):
        self.svg = Path(path).read_text(encoding="utf-8")
        ref = cast_mod.render_svg(self.svg, 1024)
        x0, y0, x1, y1 = ref.getchannel("A").getbbox() or (0, 0, ref.width, ref.height)
        self.box = (x0 / ref.width, y0 / ref.height, x1 / ref.width, y1 / ref.height)
        self.aspect = (x1 - x0) / (y1 - y0)
        self.rasters = OrderedDict()
        self.cache = OrderedDict()

    def _raster(self, h):
        step = self.STEP ** math.ceil(math.log(h, self.STEP))
        if step not in self.rasters:
            x0, y0, x1, y1 = self.box
            full = cast_mod.render_svg(self.svg, round(step / (y1 - y0)))
            W, H = full.size
            self.rasters[step] = full.crop((round(x0 * W), round(y0 * H), round(x1 * W), round(y1 * H)))
            if len(self.rasters) > 4:
                self.rasters.popitem(last=False)
        self.rasters.move_to_end(step)
        return self.rasters[step]

    def get(self, w, h):
        w, h = max(1, int(w)), max(1, int(h))
        key = (w, h)
        if key in self.cache:
            self.cache.move_to_end(key)
            return self.cache[key]
        im = self._raster(h).resize((w, h), Image.LANCZOS)
        self.cache[key] = im
        if len(self.cache) > 12:
            self.cache.popitem(last=False)
        return im


class Rig:
    """A character cutout auto-split at the neck into a head and a body Sprite, so the head can nod
    and bob on its own instead of the whole cutout squashing as one piece (--limbs).

    The neck is found as the narrowest silhouette row in a plausible band, measured only in the
    middle third of the width so a raised arm or pointing hand off to the side can't be mistaken
    for it. Generated caricatures vary a lot in crop and pose (bust shot vs. full body, arms up or
    down), so when no confident narrowing shows up - or it lands somewhere implausible - this falls
    back to/clamps toward a middle guess rather than risk cutting through the face."""

    OVERLAP = 0.06
    FALLBACK = 0.6

    def __init__(self, img, max_h):
        img = img.convert("RGBA")
        box = img.getchannel("A").getbbox()
        if box:
            img = img.crop(box)
        h, w = img.height, img.width
        a = np.asarray(img.getchannel("A"))
        widths = (a[:, int(w * 0.32):int(w * 0.68)] > 16).sum(axis=1).astype(float)
        win = max(5, h // 45)
        smooth = np.convolve(widths, np.ones(win) / win, mode="same")
        lo, hi = int(h * 0.30), int(h * 0.88)
        confirm = max(3, h // 30)
        seam = self.FALLBACK
        best_y, best_w = lo, smooth[lo] if lo < len(smooth) else 0
        for y in range(lo, max(lo, hi - confirm)):
            if smooth[y] < best_w:
                best_y, best_w = y, smooth[y]
            elif best_w > 0 and smooth[y:y + confirm].min() > best_w * 1.15:
                seam = min(0.76, max(0.48, best_y / h))
                break
        y = int(h * seam)
        pad = max(1, int(h * self.OVERLAP))
        self.head_frac = min(0.85, seam + self.OVERLAP)
        self.body_frac = min(0.95, 1 - seam + self.OVERLAP)
        self.head = Sprite(img.crop((0, 0, img.width, min(h, y + pad))), max_h * self.head_frac)
        self.body = Sprite(img.crop((0, max(0, y - pad), img.width, h)), max_h * self.body_frac)


class Renderer:
    def __init__(self, plan):
        self.p = plan
        self.W, self.H = plan["W"], plan["H"]
        self.sprites = {}
        self.rigs = {}
        self.bgs = {}
        self.bg_view = (None, None)
        self.subs = {}
        self.unit = min(self.W, self.H)
        self.brand_kit = plan.get("brand_kit") or {}
        self.handle_img = None
        handle = plan.get("handle") or self.brand_kit.get("handle") or self.brand_kit.get("name") or ""
        if handle:
            f = scene_mod.font(int(self.unit * 0.035))
            d = ImageDraw.Draw(Image.new("L", (1, 1)))
            w = int(d.textlength(handle, font=f)) + 8
            im = Image.new("RGBA", (w, int(f.size * 1.4)), (0, 0, 0, 0))
            ImageDraw.Draw(im).text((4, 0), handle, font=f, fill=(190, 190, 190, 210))
            self.handle_img = im
        self.brand_logo = None
        logo_path = self.brand_kit.get("logo") or self.brand_kit.get("watermark")
        if logo_path and Path(logo_path).exists():
            try:
                lg = Image.open(logo_path).convert("RGBA")
                tw = int(self.unit * 0.12)
                lg.thumbnail((tw, tw), Image.LANCZOS)
                self.brand_logo = lg
            except Exception:
                self.brand_logo = None

    # ------------------------------------------------------------ assets
    def sprite(self, name, state, kind, h):
        key = (name, state)
        if key not in self.sprites:
            path = self.p["sprites"].get(name, {}).get(state)
            if path and Path(path).suffix.lower() == ".svg":
                self.sprites[key] = SvgSprite(path)
                return self.sprites[key]
            if path:
                img = Image.open(path)
            elif kind == "char":
                img = cast_mod.placeholder_person(name, state)
            elif kind == "flyer" and cast_mod.missile_like(name):
                img = cast_mod.placeholder_projectile()
            else:
                img = cast_mod.placeholder_thing(name, state)
            self.sprites[key] = Sprite(img, h * ZOOM_MAX)
        return self.sprites[key]

    def rig(self, name, state, h):
        key = (name, state)
        if key not in self.rigs:
            path = self.p["sprites"].get(name, {}).get(state)
            img = cast_mod.open_image(path, h * ZOOM_MAX * 1.5) if path else cast_mod.placeholder_person(name, state)
            self.rigs[key] = Rig(img, h * ZOOM_MAX)
        return self.rigs[key]

    def background(self, si):
        if si not in self.bgs:
            sc = self.p["scenes"][si]
            self.bgs = {si: scene_mod.background(sc["kind"], sc["label"], self.W, self.H, 2, sc["seed"], sc["bg_path"])}
            self.bg_view = (None, None)
        return self.bgs[si]

    # ------------------------------------------------------------ camera
    def camera(self, sc, t):
        W, H = self.W, self.H
        shot_t, kind, focus = sc["shots"][0]
        zoom_punch = None
        for st, k, f in sc["shots"]:
            if st > t:
                break
            if k == "zoom":
                zoom_punch = st
            else:
                shot_t, kind, focus, zoom_punch = st, k, f, None
        items = {i["name"]: i for i in sc["items"]}
        it = items.get(focus)
        if kind == "wide" or it is None:
            cx, cy, z = W / 2, H / 2, 1.0
        else:
            h = it["h"]
            part = 0.58 if kind == "close" else 0.95
            z = min(ZOOM_MAX, max(1.15, 0.92 * H / (part * h)))
            top = it["y"] - h
            cx, cy = it["x"], top + part * h / 2 + 0.03 * h
            z *= 1 + 0.03 * min(1.0, (t - shot_t) / 4)  # slow push-in
        if zoom_punch is not None:
            z *= 1 + 0.3 * ease_out((t - zoom_punch) / 0.2)
        # screen shake after explosions
        for b in sc["booms"]:
            k = t - b["t"]
            if 0 <= k < 0.6:
                a = self.unit * 0.018 * (1 - k / 0.6)
                cx += a * math.sin(k * 97) / z
                cy += a * math.cos(k * 71) / z
        hw, hh = W / (2 * z), H / (2 * z)
        cx = min(W - hw, max(hw, cx))
        cy = min(H - hh, max(hh, cy))
        return cx, cy, z

    # ------------------------------------------------------------ frame
    def frame(self, t):
        p = self.p
        si = next((i for i, s in enumerate(p["scenes"]) if s["t0"] <= t < s["t1"]), len(p["scenes"]) - 1)
        sc = p["scenes"][si]
        cx, cy, z = self.camera(sc, t)
        W, H = self.W, self.H
        box = tuple(round(v * 2, 1) for v in (cx - W / (2 * z), cy - H / (2 * z), cx + W / (2 * z), cy + H / (2 * z)))
        if self.bg_view[0] != (si, box):
            self.bg_view = ((si, box), self.background(si).resize((W, H), Image.BILINEAR, box=box))
        canvas = self.bg_view[1].copy()

        def to_screen(x, y):
            return (x - cx) * z + W / 2, (y - cy) * z + H / 2

        order = sorted(sc["items"], key=lambda i: i["type"] == "char")  # things behind characters
        for it in order:
            self.draw_item(canvas, it, t, to_screen, z)
        for fl in sc["flights"]:
            self.draw_flight(canvas, fl, t, to_screen, z)
        for b in sc["booms"]:
            self.draw_boom(canvas, b, t, to_screen, z)
        if sc["end"]:
            self.draw_end(canvas, t - sc["t0"])
        if p["subtitles"]:
            self.draw_subtitle(canvas, t)
        if self.handle_img is not None:
            canvas.paste(self.handle_img, (int(W - self.handle_img.width - self.unit * 0.03), int(self.unit * 0.025)),
                         self.handle_img)
        return canvas

    def pose(self, it, t, talk=True):
        """(dx, dy, angle, sx, sy, alpha-scale) from actions, talking and idle breathing. talk=False
        (rig mode) leaves the talk wobble to head_wobble() instead, so the head can move on its own."""
        h = it["h"]
        dx = dy = ang = 0.0
        sx = sy = 1.0
        scale = 1.0
        phase = (hash(it["name"]) % 100) / 16
        sy *= 1 + 0.008 * math.sin(t * 2 * math.pi * 0.45 + phase)
        if talk and it["type"] == "char":
            for ln in self.p["lines"]:
                if ln["who"] == it["name"] and ln["t0"] <= t < ln["t1"]:
                    env = ln["env"]
                    a = env[min(len(env) - 1, int((t - ln["t0"]) * self.p["fps"]))]
                    a = round(a * 8) / 8
                    sy *= 1 + 0.045 * a
                    sx *= 1 - 0.02 * a
                    ang += 1.2 * a * math.sin(t * 7 + phase)
                    break
        fallen = 0.0
        for st, kind, d in it["actions"]:
            k = (t - st) / d if d else 1
            if kind == "fall" and t >= st:
                fallen = 88 * ease_in(k / 1)
                continue
            if not 0 <= k < 1:
                if kind.startswith("exit_") and k >= 1:
                    dx += (-1 if kind == "exit_left" else 1) * (self.W + it["w"])
                continue
            tt = t - st
            if kind == "jump":
                dy -= 0.22 * h * math.sin(math.pi * k)
                if k > 0.8:
                    sy *= 1 - 0.1 * math.sin(math.pi * (k - 0.8) / 0.2)
            elif kind == "shake":
                dx += 0.03 * h * math.sin(tt * 2 * math.pi * 9) * (1 - k)
            elif kind == "shrug":
                sy *= 1 + 0.06 * math.sin(2 * math.pi * k * 2)
                dy -= 0.02 * h * abs(math.sin(2 * math.pi * k))
            elif kind == "nod":
                ang += 5 * math.sin(2 * math.pi * 2 * k) * (1 - k)
            elif kind == "tremble":
                dx += 0.008 * h * math.sin(tt * 2 * math.pi * 23)
            elif kind == "spin":
                sx *= math.cos(2 * math.pi * k)
                dy -= 0.08 * h * math.sin(math.pi * k)
            elif kind.startswith("enter_"):
                side = -1 if kind == "enter_left" else 1
                off = (it["x"] + it["w"]) if side < 0 else (self.W - it["x"] + it["w"])
                dx += side * off * (1 - ease_out(k))
                dy -= 0.05 * h * abs(math.sin(3 * math.pi * k))
            elif kind.startswith("exit_"):
                side = -1 if kind == "exit_left" else 1
                off = (it["x"] + it["w"]) if side < 0 else (self.W - it["x"] + it["w"])
                dx += side * off * ease_in(k)
                dy -= 0.05 * h * abs(math.sin(3 * math.pi * k))
            elif kind == "pop_in":
                scale *= max(0.02, top5.ease_back(k))
            elif kind == "pop_out":
                scale *= max(0.02, 1 - k)
        if fallen:
            ang += fallen * (1 if it["x"] < self.W / 2 else -1)
        return dx, dy, ang, sx, sy, scale

    def head_wobble(self, it, t):
        """Extra nod/bob for the head layer only (rig mode), on top of the shared body pose: a
        talk-driven nod while a line plays, plus a slow idle tilt so it isn't static between lines."""
        ang = dy = 0.0
        phase = (hash(it["name"]) % 100) / 16 + 10
        for ln in self.p["lines"]:
            if ln["who"] == it["name"] and ln["t0"] <= t < ln["t1"]:
                env = ln["env"]
                a = env[min(len(env) - 1, int((t - ln["t0"]) * self.p["fps"]))]
                a = round(a * 8) / 8
                ang += 3.5 * a * math.sin(t * 9 + phase)
                dy -= 0.05 * it["h"] * a * abs(math.sin(t * 9 + phase))
                break
        ang += 1.5 * math.sin(t * 2 * math.pi * 0.18 + phase)
        return ang, dy

    def draw_item(self, canvas, it, t, to_screen, z):
        if not at(it["visible"], t, True):
            return
        if it["type"] == "char" and self.p.get("rig"):
            self.draw_rig(canvas, it, t, to_screen, z)
            return
        dx, dy, ang, sx, sy, scale = self.pose(it, t)
        if it["type"] == "char":
            state = at(it["faces"], t, "neutral")
        else:
            burning = at(it["states"], t, "normal") == "burning"
            paths = self.p["sprites"].get(it["name"], {})
            state = next((s for s in ("fire", "damaged") if paths.get(s)), "normal") if burning else "normal"
        spr = self.sprite(it["name"], state, it["type"], it["h"])
        h = it["h"] * z * sy * scale
        w = h * spr.aspect * abs(sx) / sy
        if h < 2 or w < 2:
            return
        fx, fy = to_screen(it["x"] + dx, it["y"] + dy)
        self.paste(canvas, spr.get(w, h), fx, fy, ang, mirror=sx < 0)
        if it["type"] == "thing" and at(it["states"], t, "normal") == "burning":
            since = t - next(st for st, s in it["states"] if s == "burning")
            self.flames(canvas, fx, fy - h, w, h, t, since)

    def draw_rig(self, canvas, it, t, to_screen, z):
        """Body pasted at the feet as usual, head pasted separately on top of it with its own extra
        nod/bob (head_wobble) so it reads as two posable parts instead of one squashed cutout."""
        dx, dy, ang, sx, sy, scale = self.pose(it, t, talk=False)
        state = at(it["faces"], t, "neutral")
        rg = self.rig(it["name"], state, it["h"])
        total_h = it["h"] * z * sy * scale
        if total_h < 2:
            return
        fx, fy = to_screen(it["x"] + dx, it["y"] + dy)
        body_h = total_h * rg.body_frac
        body_w = body_h * rg.body.aspect * abs(sx) / sy
        self.paste(canvas, rg.body.get(body_w, body_h), fx, fy, ang, mirror=sx < 0)
        head_ang, head_dy = self.head_wobble(it, t)
        head_h = total_h * rg.head_frac
        head_w = head_h * rg.head.aspect * abs(sx) / sy
        neck_fy = fy - body_h + head_h * Rig.OVERLAP + head_dy
        self.paste(canvas, rg.head.get(head_w, head_h), fx, neck_fy, ang + head_ang, mirror=sx < 0)

    def paste(self, canvas, im, fx, fy, ang=0.0, mirror=False):
        """Paste with the bottom-centre (feet) at (fx, fy), rotated around the feet."""
        if mirror:
            im = ImageOps.mirror(im)
        ang = round(ang * 2) / 2
        if abs(ang) >= 0.5:
            h = im.height
            r = im.rotate(ang, resample=Image.BICUBIC, expand=True)
            th = math.radians(ang)
            vx, vy = h / 2 * math.sin(th), h / 2 * math.cos(th)
            cxr, cyr = fx - vx, fy - vy
            canvas.paste(r, (int(cxr - r.width / 2), int(cyr - r.height / 2)), r)
        else:
            canvas.paste(im, (int(fx - im.width / 2), int(fy - im.height)), im)

    def flames(self, canvas, x, top, w, h, t, since):
        d = ImageDraw.Draw(canvas)
        grow = ease_out(since / 0.4)
        lw = max(2, int(h / 90))
        for i in range(4):
            fxp = x + (i - 1.5) * w * 0.18
            fh = h * 0.32 * grow * (0.8 + 0.2 * math.sin(t * 11 + i * 1.7))
            fw = w * 0.13
            base = top + h * 0.2
            for col, s in (((255, 138, 31), 1.0), ((255, 217, 59), 0.55)):
                d.polygon([(fxp - fw * s, base), (fxp - fw * 0.6 * s, base - fh * s * 0.5),
                           (fxp + fw * 0.15 * math.sin(t * 9 + i), base - fh * s),
                           (fxp + fw * 0.6 * s, base - fh * s * 0.5), (fxp + fw * s, base)],
                          fill=col, outline="black" if s == 1.0 else None, width=lw)
        rng = random.Random(int(x))
        for k in range(5):
            age = (t - k * 0.5) % 2.5
            px = x + rng.uniform(-0.2, 0.2) * w + age * w * 0.1
            py = top - age * h * 0.35
            r = h * (0.05 + 0.05 * age) * grow
            g = int(120 + 40 * age)
            d.ellipse((px - r, py - r, px + r, py + r), fill=(g, g, g), outline=(70, 70, 70), width=lw)

    def draw_flight(self, canvas, fl, t, to_screen, z):
        k = (t - fl["t0"]) / (fl["t1"] - fl["t0"])
        if not 0 <= k < 1:
            return
        (x0, y0), (x1, y1) = fl["from"], fl["to"]
        x = x0 + (x1 - x0) * k
        y = y0 + (y1 - y0) * k + fl["arc"] * math.sin(math.pi * k) + fl["h"] * 0.05 * math.sin(t * 9)
        vx = x1 - x0
        vy = (y1 - y0) + fl["arc"] * math.pi * math.cos(math.pi * k)
        spr = self.sprite(fl["thing"], "normal", "flyer", fl["h"])
        h = fl["h"] * z
        im = spr.get(h * spr.aspect, h)
        left = vx < 0
        ang = -math.degrees(math.atan2(vy, abs(vx)))
        sx, sy = to_screen(x, y)
        self.paste(canvas, im, sx, sy + h / 2, ang if not left else -ang, mirror=left)

    def draw_boom(self, canvas, b, t, to_screen, z):
        k = t - b["t"]
        if not 0 <= k < 1.3:
            return
        x, y = to_screen(b["x"], b["y"])
        s = b["size"] * z * 0.6
        d = ImageDraw.Draw(canvas)
        lw = max(2, int(s / 60))
        if k < 0.07:
            canvas.paste(Image.blend(canvas, Image.new("RGB", canvas.size, "white"), 0.6))
            d = ImageDraw.Draw(canvas)
        rng = random.Random(int(b["t"] * 1000))
        # smoke puffs drifting out
        if k > 0.2:
            for i in range(7):
                a = 2 * math.pi * i / 7 + rng.uniform(-0.3, 0.3)
                kk = (k - 0.2) / 1.1
                dist = s * (0.4 + 0.6 * ease_out(kk))
                r = s * 0.28 * (1 - kk) + 1
                g = int(110 + 90 * kk)
                px, py = x + math.cos(a) * dist, y + math.sin(a) * dist * 0.7 - s * 0.3 * kk
                d.ellipse((px - r, py - r, px + r, py + r), fill=(g, g, g), outline=(60, 60, 60), width=lw)
        # debris
        for i in range(8):
            a = rng.uniform(0, 2 * math.pi)
            v = rng.uniform(0.8, 1.6) * s
            px = x + math.cos(a) * v * k
            py = y + math.sin(a) * v * k - v * 0.8 * k + 1.8 * s * k * k
            r = s * 0.04
            d.polygon([(px - r, py - r), (px + r, py - r * 0.5), (px + r * 0.5, py + r), (px - r * 0.8, py + r * 0.6)],
                      fill=(50, 45, 40))
        # fireball: three stacked starbursts, pops in and shrinks away
        if k < 0.75:
            g = top5.ease_back(k / 0.22) if k < 0.22 else 1 - ease_in((k - 0.22) / 0.53)
            for col, rr, pts in (((255, 90, 30), 1.0, 12), ((255, 170, 30), 0.72, 10), ((255, 236, 110), 0.42, 8)):
                r = max(1.0, s * rr * g)
                d.polygon(cast_mod.star_points(x, y, r, pts, 0.62, k * 1.5 + rr), fill=col,
                          outline="black" if rr == 1.0 else None, width=lw)

    def draw_subtitle(self, canvas, t):
        ln = next((l for l in self.p["lines"] if l["t0"] <= t < l["t1"] + 0.15), None)
        if ln is None:
            return
        words = ln["text"].split()
        per = 12 if self.W > self.H else 7
        chunks = [words[i:i + per] for i in range(0, len(words), per)] or [[]]
        # split into roughly equal chunks, each shown for its share of the line
        n = len(chunks)
        size = len(words) / n
        chunks = [words[round(i * size):round((i + 1) * size)] for i in range(n)]
        k = min(n - 1, int((t - ln["t0"]) / max(0.01, ln["t1"] - ln["t0"]) * n))
        key = (id(ln), k)
        if key not in self.subs:
            self.subs.clear()
            self.subs[key] = self.subtitle_img(" ".join(chunks[k]))
        im = self.subs[key]
        y = self.H * (0.955 if self.W > self.H else 0.86) - im.height
        canvas.paste(im, (int((self.W - im.width) / 2), int(y)), im)

    def subtitle_img(self, text):
        f = sub_font(int(self.unit * (0.058 if self.W > self.H else 0.05)))
        d = ImageDraw.Draw(Image.new("L", (1, 1)))
        max_w = self.W * 0.86
        lines, cur = [], ""
        for w in text.split():
            test = (cur + " " + w).strip()
            if d.textlength(test, font=f) > max_w and cur:
                lines.append(cur)
                cur = w
            else:
                cur = test
        lines.append(cur)
        stroke = max(2, f.size // 9)
        lh = int(f.size * 1.2)
        width = int(max(d.textlength(l, font=f) for l in lines)) + stroke * 4
        im = Image.new("RGBA", (width, lh * len(lines) + stroke * 4), (0, 0, 0, 0))
        di = ImageDraw.Draw(im)
        for i, l in enumerate(lines):
            lw = d.textlength(l, font=f)
            di.text(((width - lw) / 2, stroke + i * lh), l, font=f, fill="white", stroke_width=stroke, stroke_fill="black")
        return im

    def draw_end(self, canvas, k):
        if not hasattr(self, "_end"):
            bk = getattr(self, "brand_kit", {}) or {}
            colors = bk.get("colors", {}) if isinstance(bk, dict) else {}
            accent = colors.get("accent", "#FFD400")
            primary = colors.get("primary", "#FF3B3B")
            text_col = colors.get("text", "#FFFFFF")
            outro = bk.get("outro_text") or bk.get("cta") or "SUBSCRIBE FOR MORE!"
            f = top5.font(int(self.unit * 0.11))
            title = top5.fancy_text(self.p["title"].upper(), f, text_col, accent, stroke=max(4, self.unit // 110),
                                    shadow=max(4, self.unit // 100))
            self._end_title = top5.fit_width(title, self.W * 0.9)
            rib = top5.ribbon(str(outro).upper(), top5.font(int(self.unit * 0.07)), fill=primary, fg="white")
            self._end_rib = top5.fit_width(rib, self.W * 0.8)
            self._end = True
        kk = top5.ease_back(k / 0.4)
        im = self._end_title
        s = max(0.05, kk)
        im = im.resize((max(1, int(im.width * s)), max(1, int(im.height * s))), Image.BILINEAR)
        canvas.paste(im, (int((self.W - im.width) / 2), int(self.H * 0.16 - im.height / 2)), im)
        if k > 0.5:
            rib = self._end_rib
            pulse = 1 + 0.04 * math.sin((k - 0.5) * 7)
            rib = rib.resize((int(rib.width * pulse), int(rib.height * pulse)), Image.BILINEAR)
            canvas.paste(rib, (int((self.W - rib.width) / 2), int(self.H * 0.16 + self._end_title.height * 0.6)), rib)
        if getattr(self, "brand_logo", None) is not None and k > 0.2:
            lg = self.brand_logo
            canvas.paste(lg, (int(self.W - lg.width - self.unit * 0.04), int(self.H - lg.height - self.unit * 0.04)), lg)


# ---------------------------------------------------------------- encoding
_worker = None


def _init(plan):
    global _worker
    _worker = Renderer(plan)


def _chunk(job):
    a, b, path, venc = job
    p = _worker.p
    W, H, fps = p["W"], p["H"], p["fps"]
    part = path.with_suffix(".part")  # renamed when complete, so a cancelled run never leaves a broken chunk
    cmd = [top5.FFMPEG, "-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24",
           "-s", f"{W}x{H}", "-r", str(fps), "-i", "-",
           "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p", *venc,
           "-g", str(fps * 2), "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
           "-r", str(fps), "-f", "mp4", str(part)]
    proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        for i in range(a, b):
            proc.stdin.write(_worker.frame(i / fps).tobytes())
        proc.stdin.close()
    except BrokenPipeError:
        pass
    except BaseException:
        proc.kill()
        raise
    err = proc.stderr.read().decode(errors="replace")
    if proc.wait():
        raise RuntimeError(f"ffmpeg failed: {err[-1500:]}")
    os.replace(part, path)
    return b - a


def _stamp(path):
    """Changes when a drawing is replaced by another one under the same name."""
    try:
        st = os.stat(path)
        return [str(path), st.st_size, st.st_mtime_ns]
    except (OSError, TypeError):
        return [str(path), 0, 0]


def _scene_keys(plan, venc):
    """One hash per scene of everything its frames are drawn from: the scene, its lines, the drawings
    (path, size, date), the look of the whole video and this renderer's code."""
    code = hashlib.sha1(b"".join(Path(f).read_bytes() for f in (__file__, scene_mod.__file__, cast_mod.__file__)))
    look = {k: v for k, v in plan.items() if k not in ("scenes", "lines", "end", "total", "sprites")}
    files = {n: {s: _stamp(f) if f else None for s, f in sorted(states.items())}
             for n, states in sorted(plan["sprites"].items())}
    keys = []
    for sc in plan["scenes"]:
        lines = [ln for ln in plan["lines"] if ln["t1"] >= sc["t0"] and ln["t0"] < sc["t1"]]
        spec = [code.hexdigest(), look, venc, sc, lines, files, _stamp(sc["bg_path"]) if sc["bg_path"] else None]
        keys.append(hashlib.sha1(json.dumps(spec, sort_keys=True, default=str).encode()).hexdigest()[:16])
    return keys


def encode(plan, workers, preset, crf, tmp, cache, force=False, rerender_scenes=None):
    """Renders all frames into tmp/video.mp4 (H.264, no sound). Chunks never cross a scene and are kept in
    `cache`, named by what they show: rendering again only draws the scenes that changed, and a render
    that was cancelled or crashed continues with the chunks it had finished."""
    import multiprocessing as mp

    fps = plan["fps"]
    frames = int(math.ceil(plan["total"] * fps))
    per = max(fps * 2, frames // max(1, workers * 3))  # frames per chunk
    venc = ["-c:v", "libx264", "-preset", preset, "-crf", str(crf)]
    tmp.mkdir(parents=True, exist_ok=True)
    cache.mkdir(parents=True, exist_ok=True)
    rerender = set(rerender_scenes or [])
    if force:
        for f in cache.glob("*.mp4"):
            f.unlink(missing_ok=True)
        print("[render ] force rerender: cleared scene cache", flush=True)
    jobs = []
    for i, (sc, key) in enumerate(zip(plan["scenes"], _scene_keys(plan, venc))):
        if rerender and i in rerender:
            for f in cache.glob(f"{key}_*.mp4"):
                f.unlink(missing_ok=True)
        a = min(frames, int(math.ceil(sc["t0"] * fps)))
        b = frames if i == len(plan["scenes"]) - 1 else min(frames, int(math.ceil(sc["t1"] * fps)))
        n = max(1, round((b - a) / per))
        for k in range(n):
            x, y = a + round(k * (b - a) / n), a + round((k + 1) * (b - a) / n)
            if y > x:
                jobs.append((x, y, cache / f"{key}_{x - a}_{y - a}.mp4", venc))
    todo = [j for j in jobs if not j[2].exists()]
    done = sum(j[1] - j[0] for j in jobs) - sum(j[1] - j[0] for j in todo)
    if done:
        print(f"[render ] {done}/{frames} frames reused from the last render ({len(jobs) - len(todo)} of {len(jobs)} parts)",
              flush=True)
    if todo and workers <= 1:
        _init(plan)
        for j in todo:
            done += _chunk(j)
            print(f"[render ] {done}/{frames} frames ({100 * done // frames}%)", flush=True)
    elif todo:
        with mp.get_context("spawn").Pool(min(workers, len(todo)), initializer=_init, initargs=(plan,)) as pool:
            for k in pool.imap_unordered(_chunk, todo):
                done += k
                print(f"[render ] {done}/{frames} frames ({100 * done // frames}%)", flush=True)
    video = tmp / "video.mp4"
    top5.concat([j[2] for j in jobs], video)
    keep = {j[2] for j in jobs}
    for f in cache.iterdir():  # parts of scenes that no longer exist, and leftovers of cancelled runs
        if f not in keep:
            f.unlink(missing_ok=True)
    return video


THUMB_FACES = ["shocked", "angry", "crying", "laughing", "smug", "neutral"]


def _thumb_cast(plan):
    """The (up to) two characters with the most lines, each in their most expressive drawn face."""
    count = {}
    for ln in plan["lines"]:
        count[ln["who"]] = count.get(ln["who"], 0) + 1
    names = sorted(count, key=lambda n: -count[n])[:2]
    names.sort(key=lambda n: next(i for i, ln in enumerate(plan["lines"]) if ln["who"] == n))
    out = []
    for name in names:
        paths = plan["sprites"].get(name, {})
        face = next((f for f in THUMB_FACES if paths.get(f) and
                     cast_mod._variant_key(cast_mod.FACE_PROMPTS[f]) in Path(paths[f]).stem), None)
        out.append((name, face or next((f for f in THUMB_FACES if paths.get(f)), "shocked")))
    return out


def _thumb_thing(plan):
    """The object of the punchline: the one that burns (explodes or gets hit), else any object."""
    things = [it for sc in plan["scenes"] for it in sc["items"] if it["type"] == "thing"]
    return next((it["name"] for it in things if any(s == "burning" for _, s in it["states"])),
                things[0]["name"] if things else None)


def _sticker(im, border):
    """Cutout with a thick white outline and a soft dark drop shadow, like a sticker."""
    pad = border * 3
    a = Image.new("L", (im.width + 2 * pad, im.height + 2 * pad))
    a.paste(im.getchannel("A"), (pad, pad))
    grown = a.filter(ImageFilter.MaxFilter(border * 2 + 1))
    out = Image.new("RGBA", a.size, (0, 0, 0, 0))
    shadow = grown.filter(ImageFilter.GaussianBlur(border)).point(lambda v: v * 0.55)
    out.paste((0, 0, 0, 255), (border, border), shadow)
    out.paste((255, 255, 255, 255), (0, 0), grown)
    out.alpha_composite(im, (pad, pad))
    return out


def thumbnail(plan, path):
    """Cover: comic sunburst, the punchline object burning on an explosion in the middle, the two main
    characters big in their most expressive face on either side, and the title on top."""
    r = Renderer(plan)
    W, H, u = r.W, r.H, r.unit
    im = Image.new("RGBA", (W, H), "#FFC21A")
    d = ImageDraw.Draw(im)
    cx, cy = W / 2, H * 0.58
    rays, far = 18, math.hypot(W, H)
    for i in range(rays):
        a0, a1 = 2 * math.pi * i / rays, 2 * math.pi * (i + 0.5) / rays
        d.polygon([(cx, cy), (cx + far * math.cos(a0), cy + far * math.sin(a0)),
                   (cx + far * math.cos(a1), cy + far * math.sin(a1))], fill="#FF8A1F")
    vignette = Image.new("L", (W, H), 0)
    ImageDraw.Draw(vignette).ellipse((-W * 0.25, -H * 0.35, W * 1.25, H * 1.35), fill=255)
    vignette = vignette.filter(ImageFilter.GaussianBlur(u * 0.12))
    im = Image.composite(im, Image.new("RGBA", (W, H), "#B8300E"), vignette)
    d = ImageDraw.Draw(im)
    lw = max(3, int(u / 160))

    thing = _thumb_thing(plan)
    if thing:
        for col, rr, pts in (((255, 70, 30), 0.42, 14), ((255, 160, 30), 0.31, 12), ((255, 236, 110), 0.19, 10)):
            d.polygon(cast_mod.star_points(cx, cy, H * rr, pts, 0.62, rr * 3), fill=col,
                      outline="black" if rr == 0.42 else None, width=lw)
        paths = plan["sprites"].get(thing, {})
        state = "fire" if paths.get("fire") else "normal"
        th = H * (0.18 if cast_mod.missile_like(thing) else 0.40)
        spr = r.sprite(thing, state, "thing", th / ZOOM_MAX * 1.2)
        th_im = _sticker(spr.get(th * spr.aspect, th), max(4, int(u * 0.008)))
        fx, fy = cx, cy + th * 0.55
        im.alpha_composite(th_im, (int(fx - th_im.width / 2), int(fy - th_im.height + th_im.height * 0.06)))
        if state != "fire":
            r.flames(im, fx, fy - th, th * spr.aspect, th, 1.3, 2.0)

    cast = _thumb_cast(plan)
    slots = [(0.16, 6), (0.84, -6)] if len(cast) == 2 else [(0.2, 4)]
    for (name, face), (x, tilt) in zip(cast, slots):
        ch = H * 0.74
        spr = r.sprite(name, face, "char", ch / ZOOM_MAX * 1.2)
        c_im = _sticker(spr.get(ch * spr.aspect, ch), max(6, int(u * 0.012)))
        c_im = c_im.rotate(tilt, resample=Image.BICUBIC, expand=True)
        im.alpha_composite(c_im, (int(W * x - c_im.width / 2), int(H * 1.07 - c_im.height)))

    f = top5.font(int(u * 0.17))
    title = top5.fancy_text(plan["title"].upper(), f, "#FFFFFF", "#FFD400",
                            stroke=max(6, u // 70), shadow=max(6, u // 70))
    title = top5.fit_width(title, W * 0.92).rotate(-3, resample=Image.BICUBIC, expand=True)
    im.alpha_composite(title, (int((W - title.width) / 2), int(H * 0.03)))
    im.convert("RGB").save(path, quality=92)
    return path
