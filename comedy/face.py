"""Where the face and mouth are in a character drawing, and the mouth / expression overlays drawn on it.

Flow 7 caricatures are flat cartoons with a clear outline: the face is the largest skin-coloured area in
the upper middle of the cutout, the mouth the dark line in its lower middle. find() measures both on
the cutout (fractions of its alpha bounding box, so they fit any size it is drawn at) and falls back to
typical cartoon proportions when it can't tell - e.g. a cat, or a face turned to the side. A script.json
cast member may set "mouth": [x, y, w] (fractions) to override it by hand.
"""
import math

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

def _fallback(alpha):
    """Typical proportions from the silhouette: the head is what is above the narrowest row (the neck)
    in the upper part, the mouth sits low in it - for cats and drawings whose face isn't skin coloured."""
    h, w = alpha.shape
    widths = alpha[:, int(w * 0.2):int(w * 0.8)].sum(axis=1).astype(float)
    lo, hi = int(h * 0.3), int(h * 0.75)
    neck = lo + int(np.argmin(widths[lo:hi])) if hi > lo else int(h * 0.55)
    rows = np.nonzero(alpha[: max(1, neck)].any(axis=1))[0]
    top = rows.min() if rows.size else 0
    cols = np.nonzero(alpha[top:neck].any(axis=0))[0] if neck > top else np.arange(w)
    x0, x1 = (cols.min(), cols.max() + 1) if cols.size else (0, w)
    hw = x1 - x0
    face = (x0 / w, top / h, x1 / w, neck / h)
    return {"face": face, "mouth": ((x0 + x1) / 2 / w, (top + (neck - top) * 0.86) / h, 0.2 * hw / w), "found": False}


def find(img):
    """{"face": (x0, y0, x1, y1), "mouth": (cx, cy, w), "found": bool, "skin": (r, g, b) | None,
    "mouth_box": (x0, y0, x1, y1) | None} as fractions of the drawing's alpha bounding box. found is
    False for the silhouette guess; mouth_box is the drawn mouth, painted over while talking."""
    img = img.convert("RGBA")
    box = img.getchannel("A").getbbox()
    if box:
        img = img.crop(box)
    s = 256 / max(img.size)
    small = img.resize((max(8, round(img.width * s)), max(8, round(img.height * s))), Image.BILINEAR)
    a = np.asarray(small).astype(np.float32)
    rgb, alpha = a[..., :3], a[..., 3] > 128
    h, w = alpha.shape
    lum = rgb @ np.array([0.299, 0.587, 0.114])
    # skin: the commonest light, warm colour in the upper middle (where the face of a cutout is)
    band = np.zeros_like(alpha)
    band[int(h * 0.15):int(h * 0.7), int(w * 0.3):int(w * 0.7)] = True
    warm = alpha & band & (lum > 90) & (rgb[..., 0] > rgb[..., 2] + 12)
    if warm.sum() < 50:
        return _fallback(alpha)
    q = (rgb[warm] // 24).astype(int)
    keys, counts = np.unique(q[:, 0] * 10000 + q[:, 1] * 100 + q[:, 2], return_counts=True)
    k = keys[counts.argmax()]
    skin = np.array([k // 10000, k // 100 % 100, k % 100]) * 24 + 12
    near = alpha & (np.abs(rgb - skin).sum(axis=2) < 75)
    labels, n = ndimage.label(near)
    if n == 0:
        return _fallback(alpha)
    sizes = ndimage.sum(near, labels, range(1, n + 1))
    # the biggest skin blob that reaches into the upper middle = the face (hands are smaller / lower)
    order = np.argsort(sizes)[::-1]
    face = None
    for i in order[:4]:
        m = labels == i + 1
        ys, xs = np.nonzero(m)
        if ys.min() < h * 0.6 and sizes[i] > 0.02 * alpha.sum():
            face = m
            break
    if face is None:
        return _fallback(alpha)
    ys, xs = np.nonzero(face)
    fx0, fx1, fy0, fy1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
    # the face blob has holes where eyes, nose and mouth are drawn: fill it, the holes are the features
    filled = ndimage.binary_fill_holes(face)
    feats = filled & ~face
    fw, fh = fx1 - fx0, fy1 - fy0
    # fur all over a cat, or a whole body in one colour, is no face
    if fh > 0.85 * h or fw < 0.15 * w:
        return _fallback(alpha)
    mouth = box = None
    lo, hi = fy0 + int(fh * 0.55), fy0 + int(fh * 0.97)
    cx0, cx1 = fx0 + int(fw * 0.25), fx0 + int(fw * 0.75)
    region = feats[lo:hi, cx0:cx1]
    if region.any():
        lab, m = ndimage.label(region)
        best = None
        for j in range(1, m + 1):
            yy, xx = np.nonzero(lab == j)
            width, height = xx.max() - xx.min() + 1, yy.max() - yy.min() + 1
            if width < fw * 0.08 or width < height * 0.6 or lum[yy + lo, xx + cx0].min() > 110:
                continue  # dots (nostrils), vertical lines (chin crease), blush without an outline
            # the biggest centred dark shape is the mouth (an open one is big, a closed one a long line)
            centred = max(0.0, 1 - 2 * abs((xx.mean() + cx0) - (fx0 + fx1) / 2) / fw)
            score = (len(xx) + width * 2) * centred
            if best is None or score > best[0]:
                best = (score, xx.min() + cx0, yy.min() + lo, xx.max() + 1 + cx0, yy.max() + 1 + lo)
        if best:
            _, bx0, by0, bx1, by1 = best
            box = (bx0 / w, by0 / h, bx1 / w, by1 / h)
            mouth = ((bx0 + bx1) / 2 / w, (by0 + by1) / 2 / h, min(0.45 * fw, max(0.2 * fw, bx1 - bx0)) / w)
    face_box = (fx0 / w, fy0 / h, fx1 / w, fy1 / h)
    if mouth is None:
        mouth = ((fx0 + fx1) / 2 / w, (fy0 + fh * 0.8) / h, 0.3 * fw / w)
    return {"face": face_box, "mouth": mouth, "found": True, "skin": tuple(int(c) for c in skin), "mouth_box": box}


def mouth_shape(env, shape, i):
    """(open 0..1, wide 0..1) for frame i of a line: the talk envelope opens it, the brightness of the
    sound (wide "ee" vs round "oo") sets the width."""
    if not env:
        return 0.0, 0.5
    i = max(0, min(len(env) - 1, i))
    o = env[i]
    o = 0.0 if o < 0.12 else min(1.0, (o - 0.12) / 0.7)
    wide = shape[i] if shape and i < len(shape) else 0.5
    return o, wide


# the closed mouth while talking, per face: how much the line curves up (smile) or down (frown)
CURVE = {"laughing": 0.5, "smug": 0.3, "neutral": 0.0, "shocked": -0.1, "angry": -0.3, "crying": -0.45}


def draw_mouth(im, info, open_, wide, face="neutral"):
    """Lip sync on the drawing, in place (im = the sprite at its current size, alpha bounding box =
    the whole image): the drawn mouth is painted over in skin colour, then a cartoon mouth is drawn
    open as far as the sound is loud - closed it is a line curved to fit the face."""
    W, H = im.size
    cx, cy, mw = info["mouth"]
    d = ImageDraw.Draw(im)
    skin, box = info.get("skin"), info.get("mouth_box")
    if skin and box:
        bx0, by0, bx1, by1 = box[0] * W, box[1] * H, box[2] * W, box[3] * H
        pad = max(2.0, (bx1 - bx0) * 0.12)
        d.ellipse((bx0 - pad, by0 - pad, bx1 + pad, by1 + pad), fill=(*skin, 255))
    elif open_ <= 0.02:
        return  # nothing to cover: leave the drawing's own mouth alone between syllables
    if open_ <= 0.02:
        w = mw * W * 0.8
        curve = CURVE.get(face, 0.0) * w * 0.35
        line = max(2, round(w / 12))
        x0, x1 = cx * W - w / 2, cx * W + w / 2
        y = cy * H
        pts = [(x0 + (x1 - x0) * k / 10, y - curve * (1 - ((k - 5) / 5) ** 2)) for k in range(11)]
        d.line(pts, fill=(45, 18, 18, 255), width=line, joint="curve")
        return
    w = mw * W * (0.72 + 0.4 * wide)
    h = mw * W * (0.12 + 0.62 * open_) * (1.15 - 0.4 * wide)
    if w < 3 or h < 2:
        return
    x0, y0, x1, y1 = cx * W - w / 2, cy * H - h * 0.35, cx * W + w / 2, cy * H + h * 0.65
    d = ImageDraw.Draw(im)
    line = max(1, round(w / 14))
    d.ellipse((x0, y0, x1, y1), fill=(92, 24, 30, 255), outline=(45, 18, 18, 255), width=line)
    if open_ > 0.35:  # tongue at the bottom, teeth at the top
        d.chord((x0 + w * 0.2, y0 + h * 0.5, x1 - w * 0.2, y1 + h * 0.25), 180, 360, fill=(214, 96, 104, 255))
        d.chord((x0 + line, y0 + line, x1 - line, y0 + h * 0.45), 180, 360, fill=(250, 250, 245, 255))
        d.ellipse((x0, y0, x1, y1), outline=(45, 18, 18, 255), width=line)


# ---------------------------------------------------------------- expression effects (emanata)
def effects(canvas, face, t, since, head, unit):
    """Cartoon marks for a face around the head: head = (x0, y0, x1, y1) on screen, since = seconds the
    face has been on. Drawn on the canvas, so they can leave the drawing's bounds."""
    if face in (None, "neutral") or head[2] - head[0] < 8:
        return
    d = ImageDraw.Draw(canvas)
    x0, y0, x1, y1 = head
    hw, hh = x1 - x0, y1 - y0
    s = max(2.0, hw / 6)
    if face == "angry":
        # anger mark on the forehead corner, pulsing, and steam puffs rising from the top
        k = 1 + 0.15 * math.sin(t * 12)
        _vein(d, x1 - hw * 0.12, y0 + hh * 0.1, s * 0.7 * k)
        for i in range(3):
            p = (t * 1.3 + i / 3) % 1
            r = s * (0.3 + 0.5 * p)
            for side in (-1, 1):
                cx = (x0 + x1) / 2 + side * hw * (0.25 + 0.2 * p)
                cy = y0 - hh * 0.05 - p * hh * 0.45
                a = int(200 * (1 - p))
                d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(235, 235, 235, a), outline=(160, 160, 160, a))
    elif face == "shocked":
        # surprise lines bursting from the top (for the first second) and a sweat drop
        if since < 1.2:
            k = min(1.0, since / 0.15)
            for ang in (-60, -30, 0, 30, 60):
                r = math.radians(ang - 90)
                bx, by = (x0 + x1) / 2 + math.cos(r) * hw * 0.55, y0 + hh * 0.35 + math.sin(r) * hh * 0.55
                ex, ey = bx + math.cos(r) * s * 1.6 * k, by + math.sin(r) * s * 1.6 * k
                d.line((bx, by, ex, ey), fill=(30, 30, 30, 255), width=max(2, round(s / 4)))
        _drop(d, x1 - hw * 0.05, y0 + hh * 0.3 + (since * 0.15 % 0.3) * hh, s * 0.55, (120, 190, 245, 230))
    elif face == "crying":
        # tear drops falling from both eyes
        for side in (-1, 1):
            for i in range(2):
                p = (t * 1.6 + i / 2 + (0.25 if side > 0 else 0)) % 1
                ex = (x0 + x1) / 2 + side * hw * 0.2
                ey = y0 + hh * 0.42 + p * hh * 0.7
                _drop(d, ex, ey, s * 0.4, (90, 170, 245, int(230 * (1 - p * 0.6))))
    elif face == "laughing":
        # "HA" letters hopping up beside the head
        font = _font(max(10, int(s * 1.4)))
        for i in range(2):
            p = (t * 0.9 + i / 2) % 1
            x = x1 + hw * 0.05 if i == 0 else x0 - hw * 0.05 - s * 2.4
            y = y0 + hh * 0.2 - p * hh * 0.5
            d.text((x, y), "HA", font=font, fill=(255, 210, 60, int(255 * (1 - p))), stroke_width=max(1, int(s / 6)),
                   stroke_fill=(40, 30, 10, int(255 * (1 - p))))
    elif face == "smug":
        # a twinkle by the cheek
        k = abs(math.sin(t * 4))
        _sparkle(d, x1 - hw * 0.05, y0 + hh * 0.35, s * (0.4 + 0.5 * k))


def _vein(d, cx, cy, r):
    col = (220, 40, 40, 255)
    w = max(2, round(r / 3))
    for ang in (45, 135, 225, 315):
        a = math.radians(ang)
        bx, by = cx + math.cos(a) * r * 0.25, cy + math.sin(a) * r * 0.25
        ex, ey = cx + math.cos(a) * r, cy + math.sin(a) * r
        d.line((bx, by, ex, ey), fill=col, width=w)


def _drop(d, cx, cy, r, col):
    d.polygon([(cx, cy - r * 1.6), (cx - r, cy), (cx + r, cy)], fill=col)
    d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=col)


def _sparkle(d, cx, cy, r):
    pts = []
    for i in range(8):
        a = math.pi * i / 4
        rr = r if i % 2 == 0 else r * 0.3
        pts.append((cx + math.cos(a) * rr, cy + math.sin(a) * rr))
    d.polygon(pts, fill=(255, 245, 160, 255), outline=(200, 160, 30, 255))


_FONTS = {}


def _font(size):
    if size not in _FONTS:
        from render import sub_font
        _FONTS[size] = sub_font(size)
    return _FONTS[size]
