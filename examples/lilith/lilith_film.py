"""LILITH - a two-minute short film about a Persian-Siamese cat.

Blender side: builds the apartment and Lilith, then bakes a 106 second
performance (t = 7..113 s of the 120 s film) with time-of-day lighting,
camera cuts via timeline markers, a toy ball and a moth.

    blender -b --factory-startup -P lilith_film.py -- --stills 10,20,27.5,...
    blender -b --factory-startup -P lilith_film.py -- --frames <outdir> [start end]
    blender -b --factory-startup -P lilith_film.py -- --export-glb lilith.glb

Global time t in the story: 0..7 is the Three.js title, 7..113 this film,
113..120 the Three.js outro / credits.
"""

from __future__ import annotations

import math
import os
import random
import sys
from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import lilith_cat as lc
import lilith_sets as ls

FPS = 30
START, END = 7.0, 113.0
DUR = END - START
NFRAMES = int(round(DUR * FPS)) + 1


# ================================================================ timing helpers
def smooth(k: float) -> float:
    k = max(0.0, min(1.0, k))
    return k * k * (3.0 - 2.0 * k)


def K(t: float, keys):
    """Smoothstep-keyed scalar or tuple channel."""
    if t <= keys[0][0]:
        return keys[0][1]
    for (a, va), (b, vb) in zip(keys, keys[1:]):
        if t < b:
            k = smooth((t - a) / max(1e-6, b - a))
            if isinstance(va, (tuple, list)):
                return tuple(x + (y - x) * k for x, y in zip(va, vb))
            return va + (vb - va) * k
    return keys[-1][1]


def clamp(x, a, b):
    return max(a, min(b, x))


def wrap_angle(a):
    while a > math.pi:
        a -= 2 * math.pi
    while a < -math.pi:
        a += 2 * math.pi
    return a


def bump(t, center, half):
    return max(0.0, 1.0 - abs(t - center) / half)


# ================================================================ performance script
# ---- cat path & heading
LOC = [
    (7.0, (-1.65, -2.45, 0.92)), (12.0, (-1.65, -2.45, 0.92)), (14.6, (-1.60, -2.42, 0.92)),
    (20.6, (-1.58, -2.40, 0.92)), (21.2, (-1.55, -2.36, 0.92)), (26.15, (-1.50, -2.30, 0.92)),
    (26.42, (-1.35, -2.10, 1.22)), (26.72, (-0.95, -1.52, 1.48)), (27.05, (-0.62, -0.82, 0.0)),
    (27.35, (-0.30, -0.50, 0.0)), (27.9, (0.05, -0.10, 0.0)), (30.0, (0.05, -0.10, 0.0)),
    (39.4, (0.05, -0.10, 0.0)), (40.5, (0.12, -0.10, 0.0)), (44.3, (0.38, -0.02, 0.0)),
    (44.6, (0.58, 0.04, 0.26)), (44.9, (0.72, 0.06, 0.0)), (45.4, (0.72, 0.08, 0.0)),
    (45.7, (0.70, 0.14, 0.0)), (47.3, (0.35, 2.22, 0.0)), (49.2, (0.35, 2.24, 0.0)),
    (49.55, (0.28, 2.60, 1.10)), (49.9, (0.20, 3.02, 1.50)), (50.15, (0.05, 3.26, 1.24)),
    (54.8, (0.05, 3.26, 1.24)), (55.4, (0.04, 3.24, 1.42)), (57.8, (0.04, 3.24, 1.46)),
    (58.4, (0.05, 3.25, 1.44)), (58.72, (0.0, 2.95, 1.60)), (59.05, (-0.02, 2.45, 0.55)),
    (59.3, (-0.02, 2.15, 0.0)), (59.55, (-0.04, 1.98, 0.16)), (59.85, (-0.05, 1.95, 0.0)),
    (66.3, (-0.05, 1.95, 0.0)), (66.6, (-0.04, 2.02, 0.0)), (70.0, (0.10, 2.72, 0.0)),
    (70.35, (0.11, 2.86, 0.75)), (70.7, (0.08, 3.16, 1.46)), (71.0, (0.02, 3.42, 1.24)),
    (93.0, (0.02, 3.42, 1.24)), (96.5, (0.02, 3.42, 1.18)), (97.5, (0.02, 3.42, 1.18)),
    (113.0, (0.02, 3.42, 1.18)),
]
HEADING = [
    (7.0, 0.15), (12.0, 0.15), (13.5, 0.3), (14.5, 0.55), (20.6, 0.55), (21.2, 0.70),
    (26.15, 0.70), (27.05, 0.90), (27.9, 0.85), (29.6, 0.9), (30.6, 0.5), (32.0, 0.15),
    (36.0, 0.05), (37.2, 0.1), (39.4, 0.0), (40.5, 0.0), (44.3, 0.05), (44.9, 0.2),
    (45.5, 0.55), (46.3, 1.35), (47.3, 1.57), (49.2, 1.57), (50.15, 1.57), (71.0, 1.57),
    (113.0, 1.57),
]

SIT = [(7.0, 0.0), (11.3, 0.0), (11.5, 0.4), (12.1, 0.15), (12.7, 0.35), (13.5, 1.0), (20.7, 1.0),
       (21.3, 0.0), (27.0, 0.0), (27.9, 0.25), (29.9, 0.3), (30.8, 1.0), (39.5, 1.0),
       (40.2, 0.0), (48.0, 0.0), (48.9, 1.0), (49.35, 0.4), (50.15, 0.0), (54.9, 0.0),
       (59.3, 0.0), (60.3, 0.15), (61.0, 1.0), (66.4, 1.0), (66.8, 0.0), (70.6, 0.0),
       (71.25, 1.0), (113.0, 1.0)]
CURL = [(7.0, 1.0), (11.5, 1.0), (12.2, 0.0), (93.0, 0.0), (97.5, 1.0), (113.0, 1.0)]
CROUCH = [(21.6, 0.0), (22.3, 1.0), (26.1, 1.0), (26.4, 0.0), (27.3, 0.35), (27.9, 0.25),
          (40.6, 0.0), (41.3, 0.85), (44.3, 0.85), (44.55, 0.45), (44.9, 0.9), (45.5, 0.0),
          (50.6, 0.0), (53.0, 0.25), (54.4, 0.25), (54.9, 0.0), (71.3, 0.0), (74.0, 0.0)]
SPRAWL = [(27.3, 0.0), (27.9, 1.0), (29.3, 1.0), (30.3, 0.0), (59.25, 0.0), (59.35, 1.0),
          (60.25, 1.0), (60.9, 0.0)]
REACH = [(54.8, 0.0), (55.6, 1.0), (57.8, 1.0), (58.25, 0.55), (58.4, 0.25), (59.0, 0.0)]
WALK = [(45.65, 0.0), (45.8, 1.0), (47.2, 1.0), (47.45, 0.0), (66.5, 0.0), (66.75, 0.75),
        (69.9, 0.75), (70.15, 0.0), (40.5, 0.0), (40.65, 0.30), (44.25, 0.30), (44.45, 0.0)]
PITCH = [(7.0, 0.0), (26.15, 0.0), (26.45, -0.35), (26.9, 0.0), (27.05, 0.38), (27.5, 0.30),
         (27.9, 0.12), (29.4, 0.10), (30.2, 0.0), (44.3, 0.0), (44.55, -0.30), (44.9, 0.32),
         (45.5, 0.0), (49.25, 0.0), (49.6, -0.30), (50.1, 0.18), (50.5, 0.0), (55.0, 0.0),
         (58.4, 0.0), (58.72, -0.9), (59.05, -0.5), (59.3, 0.32), (59.6, 0.1), (60.2, 0.0),
         (70.15, 0.0), (70.4, -0.35), (71.0, 0.25), (71.3, 0.0), (113.0, 0.0)]
ROLL = [(7.0, 0.0), (58.4, 0.0), (58.6, 0.5), (58.75, 1.25), (58.95, 0.5), (59.1, -0.6),
        (59.3, -0.2), (59.6, 0.15), (59.9, 0.0), (60.35, 0.0), (60.6, 0.22), (61.0, -0.16),
        (61.4, 0.12), (61.8, -0.07), (62.2, 0.0), (113.0, 0.0)]
EYES = [(7.0, 0.0), (11.0, 0.0), (11.35, 0.75), (11.55, 0.35), (12.1, 0.3), (12.5, 1.0),
        (14.0, 0.9), (14.4, 1.0), (27.4, 0.75), (29.4, 0.55), (30.2, 0.45), (36.0, 0.45),
        (37.2, 0.5), (38.4, 0.6), (39.3, 1.0), (40.4, 0.75), (44.3, 0.95), (44.9, 0.9),
        (48.0, 0.85), (48.4, 1.0), (58.3, 1.0), (59.3, 1.0), (60.4, 0.45), (62.5, 0.55),
        (63.2, 0.9), (71.3, 0.9), (72.5, 1.0), (75.5, 0.95), (76.2, 0.8), (77.2, 0.95),
        (86.0, 0.85), (92.5, 0.7), (94.2, 0.5), (96.4, 0.1), (97.4, 0.0), (113.0, 0.0)]
DILATE = [(7.0, 0.2), (14.2, 0.2), (14.6, 0.85), (16.0, 0.7), (20.5, 0.9), (21.4, 1.0),
          (27.4, 0.6), (29.8, 0.25), (30.4, 0.15), (38.4, 0.2), (39.2, 0.5), (39.8, 0.95),
          (44.9, 0.7), (47.5, 0.35), (48.2, 0.5), (48.8, 1.0), (58.0, 0.95), (60.3, 0.42),
          (62.5, 0.5), (63.4, 0.65), (71.4, 0.7), (72.8, 0.95), (75.6, 0.95), (76.4, 0.8),
          (77.2, 0.75), (90.0, 0.6), (95.0, 0.35), (97.5, 0.15), (113.0, 0.15)]
EAR = [(7.0, 0.0), (14.0, 0.0), (14.5, 0.8), (21.2, 0.9), (26.2, 0.8), (27.5, -0.6),
       (30.0, -0.25), (31.0, -0.1), (38.8, 0.5), (40.3, 0.8), (44.2, 0.9), (48.3, 0.9),
       (58.2, 0.3), (58.6, -0.5), (59.3, -1.0), (60.4, -0.9), (62.6, -0.45), (63.6, 0.15),
       (71.4, 0.6), (72.8, 0.9), (76.5, 0.6), (77.4, 0.5), (90.0, 0.3), (94.5, 0.0),
       (97.5, -0.2), (113.0, -0.2)]
TAIL_WRAP = [(7.0, 1.0), (11.5, 1.0), (13.0, 0.0), (92.5, 0.0), (97.5, 1.0), (113.0, 1.0)]
TAIL_AMP = [(7.0, 0.0), (13.0, 0.15), (14.5, 0.3), (21.6, 0.35), (22.4, 1.0), (26.1, 1.0),
            (27.0, 0.15), (29.8, 0.1), (30.5, 0.45), (38.5, 0.3), (39.4, 0.5), (40.6, 0.85),
            (44.3, 0.9), (45.0, 0.25), (48.0, 0.5), (49.3, 0.6), (50.2, 0.3), (54.8, 0.5),
            (58.4, 0.5), (59.3, 0.15), (60.5, 0.35), (62.5, 0.2), (66.5, 0.15), (71.3, 0.25),
            (72.8, 0.18), (76.0, 0.12), (92.5, 0.12), (96.5, 0.0), (113.0, 0.0)]
WIGGLE = [(21.6, 0.0), (22.2, 1.0), (26.05, 1.0), (26.25, 0.0), (40.6, 0.0), (41.0, 0.8),
          (44.3, 0.8), (44.45, 0.0), (54.6, 0.0), (55.0, 0.5), (55.6, 0.0), (67.0, 0.0),
          (71.6, 0.0), (74.0, 0.0)]
YAWN = [(11.15, 0.0), (11.5, 1.0), (12.0, 1.0), (12.3, 0.0), (113.0, 0.0)]
PAW_R = [(56.0, 0.0), (56.5, 1.0), (56.8, 0.2), (57.1, 1.0), (57.6, 0.3), (58.0, 0.0),
         (73.8, 0.0), (75.6, 1.0), (76.6, 1.0), (77.4, 0.0), (113.0, 0.0)]
TILT = [(7.0, 0.25), (11.5, 0.25), (12.5, 0.0), (14.4, 0.12), (34.8, 0.0), (35.6, 0.18),
        (36.4, 0.0), (48.4, 0.15), (50.2, 0.0), (53.5, -0.12), (55.0, 0.0), (74.8, 0.0),
        (75.8, 0.25), (76.8, 0.25), (77.6, 0.0), (90.0, 0.0), (103.0, 0.18), (113.0, 0.18)]

# gaze targets (world points)
LOOK = [
    (7.0, (-1.2, -3.5, 0.8)), (11.0, (-1.2, -3.5, 0.8)), (11.8, (0.5, -4.5, 1.8)),
    (12.6, (2.9, -4.6, 2.2)), (13.4, (0.3, -1.0, 1.0)), (14.2, (2.3, 1.05, 0.2)),
    (15.6, (2.3, 1.05, 0.2)), (16.4, (1.3, 0.35, 0.25)), (17.4, (0.3, -0.3, 0.2)),
    (18.6, (-0.35, -0.65, 0.15)), (26.2, (-0.35, -0.65, 0.15)), (27.0, (-0.35, -0.65, 0.10)), (27.6, (-0.55, 0.55, 0.25)),
    (28.6, (-0.72, 0.88, 0.2)), (34.4, (-0.72, 0.88, 0.2)), (34.9, (2.4, -1.7, 0.85)),
    (36.3, (2.4, -1.7, 0.85)), (37.0, (-0.72, 0.88, 0.2)), (38.6, (-0.72, 0.88, 0.2)),
    (39.4, (0.75, 0.05, 0.15)), (44.3, (0.75, 0.05, 0.15)), (44.9, (0.75, 0.05, 0.10)),
    (45.4, (0.30, 2.95, 0.15)), (47.5, (0.30, 2.95, 0.15)), (48.2, (0.1, 3.3, 2.2)),
    (49.3, (0.1, 3.3, 2.2)), (50.2, (0.15, 3.3, 2.15)), (52.0, (0.0, 3.3, 2.3)),
    (53.5, (0.25, 3.3, 2.1)), (55.0, (0.15, 3.3, 2.15)), (55.8, (0.15, 3.3, 2.55)),
    (56.5, (0.25, 3.3, 2.75)), (57.5, (0.1, 3.3, 2.8)), (58.3, (0.15, 3.3, 2.65)),
    (59.3, (0.0, 2.0, 0.9)), (60.4, (0.05, 3.3, 1.6)), (61.4, (0.05, 3.3, 2.3)),
    (66.0, (0.05, 3.3, 2.3)), (70.0, (0.1, 3.3, 2.3)), (71.2, (0.2, 3.3, 1.6)),
    (72.4, (0.42, 3.15, 1.35)), (76.9, (0.42, 3.15, 1.35)), (78.4, (0.3, 3.3, 2.35)),
    (80.5, (0.55, 3.9, 3.1)), (83.0, (0.8, 4.7, 3.7)), (86.2, (0.95, 6.0, 3.9)),
    (91.0, (0.95, 6.0, 3.9)), (94.0, (0.4, 3.6, 1.3)), (97.5, (0.2, 3.5, 1.25)),
    (113.0, (0.2, 3.5, 1.25)),
]

BLINKS = [11.3, 12.3, 21.3, 30.6, 33.4, 35.9, 40.2, 47.4, 52.0, 60.8, 64.0, 71.5, 74.6,
          80.6, 84.0, 88.0, 91.2, 95.2]
TWITCHES = [10.6, 14.0, 20.9, 22.8]

# ---- ball
BALL_LOC = [
    (7.0, (2.3, 1.05, 0.11)), (15.6, (2.3, 1.05, 0.11)), (16.4, (1.3, 0.35, 0.11)), (17.4, (0.3, -0.3, 0.11)), (18.6, (-0.35, -0.65, 0.11)),
    (27.12, (-0.35, -0.65, 0.11)), (27.45, (-0.45, -0.25, 0.40)), (27.8, (-0.58, 0.22, 0.11)),
    (28.25, (-0.66, 0.62, 0.26)), (28.75, (-0.72, 0.88, 0.11)), (38.3, (-0.72, 0.88, 0.11)),
    (38.6, (-0.45, 0.80, 0.24)), (39.1, (0.20, 0.55, 0.11)), (39.6, (0.75, 0.05, 0.11)),
    (44.68, (0.75, 0.05, 0.11)), (44.85, (0.70, 0.45, 0.14)), (45.1, (0.55, 1.20, 0.11)),
    (45.8, (0.42, 2.20, 0.13)), (46.5, (0.32, 2.80, 0.11)), (47.1, (0.30, 2.95, 0.11)),
    (113.0, (0.30, 2.95, 0.11)),
]
BALL_Z = [
    (15.6, 0.11), (15.85, 0.42), (16.15, 0.11), (16.38, 0.29), (16.6, 0.11), (16.75, 0.17),
    (16.95, 0.11), (18.6, 0.11),
]
# ball hops mid-flight (override z with arcs)
def ball_pos(t):
    x, y, z = K(t, BALL_LOC)
    if 15.6 <= t <= 16.95:
        z = K(t, BALL_Z)
    return x, y, z

# ---- moth (body centre, scale)
MOTH = [
    (47.5, (0.6, 3.25, 3.05)), (48.6, (0.15, 3.3, 2.25)), (49.6, (0.10, 3.3, 2.10)),
    (51.0, (0.0, 3.3, 2.30)), (52.5, (0.30, 3.3, 2.15)), (54.0, (0.12, 3.3, 2.35)),
    (55.5, (0.20, 3.3, 2.30)), (56.4, (0.30, 3.3, 2.75)), (57.5, (0.15, 3.3, 2.80)),
    (58.3, (0.20, 3.3, 2.72)), (60.0, (0.0, 3.3, 2.40)), (62.0, (0.35, 3.3, 2.0)),
    (64.0, (0.5, 3.3, 1.7)), (66.0, (0.3, 3.28, 1.9)), (69.0, (0.38, 3.15, 1.6)),
    (71.5, (0.42, 3.15, 1.36)), (77.0, (0.42, 3.15, 1.36)), (77.6, (0.40, 3.2, 1.65)),
    (79.0, (0.25, 3.35, 2.30)), (81.0, (0.55, 3.8, 3.0)), (83.0, (0.8, 4.6, 3.7)),
    (86.0, (1.0, 5.8, 3.95)), (87.4, (1.15, 6.2, 4.0)), (88.0, (1.15, 6.2, 4.0)),
    (113.0, (1.15, 6.2, 4.0)),
]
MOTH_SCALE = [(47.4, 0.0), (47.8, 1.0), (87.2, 1.0), (87.8, 0.0), (113.0, 0.0)]
MOTH_LANDED = [(71.5, 0.0), (71.6, 1.0), (76.95, 1.0), (77.0, 0.0)]

# ---- cameras: name, t0, t1, pos keys, look keys, lens
SHOTS = [
    ("WideSofa", 7.0, 15.0, [(7.0, (1.5, 0.6, 1.95)), (15.0, (0.7, -0.1, 1.75))],
     [(7.0, (-1.55, -2.45, 1.30)), (15.0, (-1.55, -2.40, 1.30))], 42),
    ("RugLow", 15.0, 21.0, [(15.0, (3.55, -2.3, 0.95)), (18.2, (3.3, -2.2, 0.85)), (21.0, (2.6, -0.9, 1.25))],
     [(15.0, (1.2, 0.4, 0.45)), (17.2, (0.4, 0.0, 0.35)), (18.8, (-0.35, -0.65, 0.25)), (21.0, (-1.5, -2.4, 1.25))], 40),
    ("SofaMedium", 21.0, 26.2, [(21.0, (0.9, 0.5, 1.65)), (26.2, (0.45, 0.0, 1.55))],
     [(21.0, (-1.5, -2.35, 1.25)), (26.2, (-1.5, -2.30, 1.25))], 44),
    ("LeapWide", 26.2, 32.0, [(26.2, (2.5, -0.4, 1.8)), (29.0, (2.2, -0.9, 1.5)), (32.0, (1.9, -1.5, 1.3))],
     [(26.2, (-1.2, -2.2, 1.35)), (26.72, (-0.95, -1.5, 1.55)), (27.4, (-0.2, -0.5, 0.6)), (29.5, (0.05, -0.1, 0.45)), (32.0, (0.15, 0.1, 0.45))], 36),
    ("SprawlClose", 32.0, 38.0, [(32.0, (2.85, -2.95, 1.05)), (38.0, (2.5, -2.6, 0.95))],
     [(32.0, (0.15, 0.0, 0.38)), (38.0, (0.12, 0.0, 0.38))], 46),
    ("StalkWide", 38.0, 47.2, [(38.0, (2.9, -3.5, 1.85)), (44.5, (2.6, -3.0, 1.55)), (47.2, (2.3, -2.6, 1.35))],
     [(38.0, (0.35, 0.2, 0.5)), (44.3, (0.5, 0.1, 0.4)), (45.5, (0.45, 1.4, 0.4)), (47.2, (0.35, 2.8, 0.3))], 38),
    ("WindowTrack", 47.2, 54.8, [(47.2, (2.5, -2.9, 1.45)), (54.8, (1.7, -1.5, 1.6))],
     [(47.2, (0.3, 2.5, 0.75)), (49.0, (0.3, 2.6, 0.8)), (50.2, (0.12, 3.3, 1.85)), (54.8, (0.12, 3.3, 1.9))], 42),
    ("SillSwat", 54.8, 66.0, [(54.8, (1.75, -0.9, 1.85)), (58.2, (1.6, -0.75, 1.9)), (59.6, (1.9, -1.2, 1.25)), (66.0, (1.75, -1.45, 1.05))],
     [(54.8, (0.05, 3.25, 1.95)), (58.2, (0.05, 3.25, 2.05)), (59.4, (-0.02, 2.1, 0.7)), (61.0, (-0.05, 1.98, 0.85)), (66.0, (-0.05, 2.0, 0.9))], 42),
    ("WalkNight", 66.0, 71.0, [(66.0, (2.4, -2.6, 1.25)), (71.0, (2.0, -1.9, 1.55))],
     [(66.0, (0.0, 2.0, 0.8)), (69.0, (0.06, 2.6, 0.85)), (71.0, (0.05, 3.3, 1.7))], 42),
    ("SillNight", 71.0, 93.0, [(71.0, (1.15, -1.6, 1.95)), (77.0, (0.95, -1.25, 1.98)), (86.0, (0.6, -0.6, 2.05)), (93.0, (0.55, -0.5, 2.02))],
     [(71.0, (0.05, 3.25, 1.75)), (76.0, (0.08, 3.22, 1.78)), (80.0, (0.25, 3.6, 2.4)), (86.0, (0.35, 4.6, 2.9)), (93.0, (0.25, 3.8, 1.9))], 46),
    ("Goodnight", 93.0, 113.0, [(93.0, (0.9, -1.3, 1.98)), (103.0, (0.62, -0.9, 1.98)), (113.0, (3.0, -4.3, 2.25))],
     [(93.0, (0.05, 3.2, 1.65)), (103.0, (0.04, 3.25, 1.6)), (113.0, (0.0, 3.0, 1.55))], 44),
]

# ---- lights: (t, sun_energy, sun_color, fill, rim, lamp, world_col, world_str, sky_col, sky_emit, moon_emit, star_emit)
NIGHT_T0, NIGHT_T1 = 60.8, 66.5


def day_night(t):
    k = smooth((t - NIGHT_T0) / (NIGHT_T1 - NIGHT_T0))
    C = lambda a, b: tuple(x + (y - x) * k for x, y in zip(a, b))
    return {
        "sun": (4.0 + (1.15 - 4.0) * k, C((1.0, 0.85, 0.65), (0.55, 0.65, 1.0))),
        "fill": (300 + (115 - 300) * k, C((0.95, 0.92, 1.0), (0.55, 0.63, 1.0))),
        "rim": (180 + (150 - 180) * k, C((1.0, 0.9, 0.8), (0.6, 0.7, 1.0))),
        "lamp": (50 + (320 - 50) * k, (1.0, 0.82, 0.55)),
        "world": (C((0.62, 0.58, 0.52), (0.20, 0.25, 0.42)), 0.55 + (0.50 - 0.55) * k),
        "moon_scale": (0.001 + 0.999 * k,),
        "sky": (C((0.45, 0.68, 0.95), (0.03, 0.05, 0.14)), 0.95 + (0.25 - 0.95) * k),
        "moon": (0.35 + (3.6 - 0.35) * k, C((1.0, 0.97, 0.88), (0.92, 0.94, 1.0))),
        "stars": (0.0 + 5.0 * k,),
        "lamp_shade": (0.25 + 1.8 * k,),
    }


# ================================================================ props
def build_props(col):
    import lilith_cat as lc2
    props = {}
    blue = lc2.mat("BallBlue", lc2._lin((0.16, 0.45, 0.92)), rough=0.35, spec=0.6)
    white = lc2.mat("BallWhite", lc2._lin((0.95, 0.95, 0.95)), rough=0.4)
    ball = lc2.sphere(col, "Ball", (8.0, 2.6, 0.14), 0.13, segs=28, rings=18, material=blue)
    stripe = lc2.sphere(col, "BallStripe", (0, 0, 0), 0.132, scale=(1.0, 0.26, 1.0), segs=24, rings=16, material=white)
    stripe.parent = ball
    props["ball"] = ball

    moth = lc2.empty(col, "Moth", (0.6, 3.25, 3.05))
    m_body = lc2.sphere(col, "MothBody", (0, 0, 0), 0.035, scale=(1.6, 0.5, 0.5), material=lc2.mat("MothBody", lc2._lin((0.45, 0.38, 0.3)), rough=0.9))
    m_body.parent = moth
    wing_m = lc2.mat("MothWing", lc2._lin((0.98, 0.93, 0.72)), rough=0.6, emit=0.35)
    wings = []
    for side in (-1, 1):
        pivot = lc2.empty(col, f"WingPivot{side}", (0, side * 0.02, 0.01), moth)
        wing = lc2.sphere(col, f"Wing{side}", (0.0, side * 0.09, 0), 0.09, scale=(0.9, 1.25, 0.06), segs=16, rings=10, material=wing_m)
        wing.parent = pivot
        wings.append((pivot, side))
    props["moth"] = moth
    props["wings"] = wings
    return props


# ================================================================ animation
def wrap(a):
    return wrap_angle(a)


def cat_pose(t):
    """The whole performance as a dict of joint values at global time t."""
    loc = K(t, LOC)
    heading = K(t, HEADING)
    sit = K(t, SIT)
    curl = K(t, CURL)
    crouch = K(t, CROUCH)
    sprawl = K(t, SPRAWL)
    reach = K(t, REACH)
    walk = K(t, WALK)
    pitch = K(t, PITCH)
    roll = K(t, ROLL)
    eyes = K(t, EYES)
    dilate = K(t, DILATE)
    ear = K(t, EAR)
    tail_wrap = K(t, TAIL_WRAP)
    tail_amp = K(t, TAIL_AMP)
    wiggle = K(t, WIGGLE)
    yawn = K(t, YAWN)
    paw_r = K(t, PAW_R)
    tilt = K(t, TILT)

    # twitches, blinks
    tw = sum(bump(t, c, 0.16) for c in TWITCHES)
    blink = any(abs(t - b) < 0.075 for b in BLINKS)

    phase = 2 * math.pi * 2.9 * t
    walk_s = math.sin(phase)

    breathe = 0.012 * math.sin(t * 2.2)
    dz = (0.46 + breathe + 0.028 * walk * abs(math.sin(phase)) - 0.17 * crouch - 0.2 * sprawl
          + 0.24 * reach - 0.16 * curl + 0.05 * sit)
    body_ry = pitch - 0.55 * sit - 0.10 * crouch - 0.92 * reach + 0.10 * sprawl - 0.06 * curl
    body_rx = roll + 0.10 * math.sin(t * 2.6) * wiggle + 0.05 * math.sin(t * 1.1)
    body_rz = 0.075 * math.sin(t * 15.0) * wiggle

    # gaze
    tgt = K(t, LOOK)
    hx = loc[0] + math.cos(heading) * 0.45
    hy = loc[1] + math.sin(heading) * 0.45
    hz = loc[2] + dz + 0.42
    dx, dy, dzl = tgt[0] - hx, tgt[1] - hy, tgt[2] - hz
    rel_yaw = clamp(wrap(math.atan2(dy, dx) - heading), -1.15, 1.15)
    w_pitch = math.atan2(dzl, max(0.25, math.hypot(dx, dy)))
    w_pitch = clamp(w_pitch, -0.85, 0.85)
    total_pitch = -w_pitch - body_ry
    # while curled asleep the head rests on the paws
    sleep_head = 0.45 * curl + 0.25 * sit * (1 if t < 13 else 0)
    neck_z = 0.42 * rel_yaw
    head_z = 0.58 * rel_yaw
    neck_y = 0.40 * total_pitch
    head_y = 0.60 * total_pitch + sleep_head * 0.6 - 0.25 * yawn
    head_x = tilt + 0.05 * math.sin(t * 0.8)

    # ears
    ear_y = -0.55 * max(0.0, -ear) + 0.12 * max(0.0, ear) - 0.35 * tw

    # legs
    front_base = -0.55 * sit - 0.25 * crouch - 1.9 * reach - 1.25 * sprawl - 0.45 * curl - 0.45 * paw_r * 0
    back_base = 0.60 * sit + 0.22 * crouch + 0.15 * reach + 0.55 * sprawl + 0.70 * curl
    legs = {
        "LegFL": [0.5 * sprawl, front_base + 0.55 * walk * walk_s - 0.55 * paw_r * 0.0, 0.0],
        "LegFR": [-0.5 * sprawl, front_base - 0.55 * walk * walk_s - 0.95 * paw_r, 0.0],
        "LegBL": [0.45 * sprawl, back_base - 0.55 * walk * walk_s, 0.0],
        "LegBR": [-0.45 * sprawl, back_base + 0.55 * walk * walk_s, 0.0],
    }

    # tail
    tail = []
    for i in range(6):
        base_y = -0.9 if i == 0 else -0.5
        sway = math.sin(t * 2.4 + i * 0.55) * tail_amp * (0.55 if i else 1.0)
        wob = math.sin(t * 2.2 + i * 0.4) * 0.04 * (1.0 - 0.7 * tail_wrap)
        ry = base_y * (1.0 - 0.85 * tail_wrap) + wob - 0.10 * math.sin(t * 2.4 - 0.6) * tail_amp
        rz = (0.28 if i == 0 else 0.14) * sway - 0.44 * i * tail_wrap
        tail.append([0.0, ry, rz])

    # eyes / pupils / mouth
    lid_eyes = eyes
    if blink and eyes > 0.35:
        lid_eyes = 0.0
    if curl > 0.9 and t > 97.0:
        lid_eyes = 0.0
    lid_z, lid_k = lc.lid_pose(lid_eyes)

    return {
        "root_loc": (loc[0], loc[1], loc[2]), "root_rz": heading,
        "body_loc": (0.0, 0.0, dz), "body_rot": (body_rx, body_ry, body_rz),
        "neck_rot": (0.0, neck_y, neck_z), "head_rot": (head_x, head_y, head_z),
        "ear_rot": (-0.35 * tw + 0.06 * math.sin(t * 1.3), ear_y, 0.0),
        "legs": legs, "tail": tail,
        "lid_z": lid_z, "lid_k": lid_k,
        "pupil_scale": (0.30, 0.68 + 0.26 * dilate, 0.68 + 0.26 * dilate),
        "mouth_scale": (0.32, 1.6 + 0.5 * yawn, 0.50 + 2.8 * yawn),
        "mouth_z": lc.MOUTH_Z - 0.022 * yawn,
        "ear_side": 0.12 * tw,
    }


def _insert(ob, path, frame, index=-1, options=set()):
    ob.keyframe_insert(data_path=path, frame=frame, index=index, options=options)


def bake(cat, props, fps=FPS):
    root, body, neck, head = cat["root"], cat["body"], cat["neck"], cat["head"]
    ear_l, ear_r = cat["ear-1"], cat["ear1"]
    mouth = cat["mouth"]
    ball, moth = props["ball"], props["moth"]
    wings = props["wings"]

    # camera markers first
    for name, t0, t1, _pk, _lk, _lens in SHOTS:
        f = int(round(1 + (t0 - START) * fps))
        bpy.context.scene.timeline_markers.new(name, frame=max(1, f))

    # bake at every frame: simple, dense, smooth
    for f in range(1, NFRAMES + 1):
        t = START + (f - 1) / fps
        P = cat_pose(t)

        root.location = P["root_loc"]
        root.rotation_euler = (0.0, 0.0, P["root_rz"])
        _insert(root, "location", f)
        _insert(root, "rotation_euler", f)

        body.location = P["body_loc"]
        body.rotation_euler = P["body_rot"]
        _insert(body, "location", f)
        _insert(body, "rotation_euler", f)

        neck.rotation_euler = P["neck_rot"]
        head.rotation_euler = P["head_rot"]
        _insert(neck, "rotation_euler", f)
        _insert(head, "rotation_euler", f)

        for ear in (ear_l, ear_r):
            ear.rotation_euler = (P["ear_rot"][0] + P["ear_side"], P["ear_rot"][1], P["ear_rot"][2])
            _insert(ear, "rotation_euler", f)

        for nm, rot in P["legs"].items():
            leg = cat["legs"][nm[3:]]
            leg.rotation_euler = (rot[0], rot[1], rot[2])
            _insert(leg, "rotation_euler", f)

        for i, rot in enumerate(P["tail"]):
            j = cat["tail"][i]
            j.rotation_euler = rot
            _insert(j, "rotation_euler", f)

        for nm in ("lid-1", "lid1"):
            pass
        # lids are meshes: find by object name
        for part in bpy.data.objects:
            nm = part.name
            if nm.startswith("Lid"):
                base_y = -lc.EYE_Y if nm == "Lid-1" else lc.EYE_Y
                k = P["lid_k"]
                part.location = (lc.EYE_X, base_y, P["lid_z"])
                part.scale = (lc.LID_SCALE[0] * k, lc.LID_SCALE[1] * k, lc.LID_SCALE[2] * k)
                # the lid shell stays tucked inside the eyeball until it has swelled past its surface
                part.hide_render = k < 1.03
                _insert(part, "location", f)
                _insert(part, "scale", f)
                _insert(part, "hide_render", f, options={"INSERTKEY_NEEDED"})
            elif nm.startswith("Pupil") or nm.startswith("Glint"):
                if nm.startswith("Pupil"):
                    part.scale = P["pupil_scale"]
                    _insert(part, "scale", f)
                # pupils and glints live on the eyeball surface; hide them under a shut lid
                part.hide_render = P["lid_k"] >= 1.03
                _insert(part, "hide_render", f, options={"INSERTKEY_NEEDED"})

        mouth.scale = P["mouth_scale"]
        mouth.location = (lc.MOUTH_X, 0.0, P["mouth_z"])
        _insert(mouth, "scale", f)
        _insert(mouth, "location", f)

        # ball
        bx, by, bz = ball_pos(t)
        ball.location = (bx, by, bz)
        # rolling: approximate with rotation from accumulated travel
        if t < 15.6:
            ang = 0.0
        elif t < 27.1:
            ang = (5.9 - bx) / 0.13 * 0.35 if bx < 5.9 else 0.0
        else:
            ang = (t - 27.1) * 4.0
        ball.rotation_euler = (ang, ang * 0.4, 0.0)
        ball.keyframe_insert("location", frame=f)
        ball.keyframe_insert("rotation_euler", frame=f)

        # moth
        mx, my, mz = K(t, MOTH)
        landed = K(t, MOTH_LANDED)
        sc = K(t, MOTH_SCALE)
        fl = 1.0 - landed
        mx += fl * 0.04 * math.sin(t * 29.0)
        my += fl * 0.05 * math.sin(t * 37.0)
        mz += fl * 0.06 * math.sin(t * 33.0)
        moth.location = (mx, my, mz)
        moth.scale = (sc, sc, sc)
        moth.keyframe_insert("location", frame=f)
        moth.keyframe_insert("scale", frame=f)
        flap = (0.95 * math.sin(t * 62.0) + 0.3) * fl + 0.15 * math.sin(t * 2.0) * landed + 0.35 * landed
        for pivot, side in wings:
            pivot.rotation_euler = (side * flap, 0.0, 0.0)
            pivot.keyframe_insert("rotation_euler", frame=f)

    # visibility switches snap rather than blend
    for ob in bpy.data.objects:
        ad = ob.animation_data
        if ad and ad.action:
            for fc in ad.action.fcurves:
                if fc.data_path == "hide_render":
                    for kp in fc.keyframe_points:
                        kp.interpolation = "CONSTANT"

    # cameras & their targets
    for idx, (name, t0, t1, pk, lk, lens) in enumerate(SHOTS):
        cam_data = bpy.data.cameras.new(name)
        cam_data.lens = lens
        cam = bpy.data.objects.new(name, cam_data)
        bpy.data.collections["Film"].objects.link(cam)
        tgt = bpy.data.objects.new(f"Tgt_{name}", None)
        bpy.data.collections["Film"].objects.link(tgt)
        con = cam.constraints.new("TRACK_TO")
        con.target = tgt
        con.track_axis = "TRACK_NEGATIVE_Z"
        con.up_axis = "UP_Y"
        cam.keyframe_insert("location", frame=int(round(1 + (t0 - START) * fps)))
        for f in range(1, NFRAMES + 1):
            t = START + (f - 1) / fps
            if t0 - 1e-6 <= t <= t1 + 1e-6:
                cam.location = K(t, pk)
                tgt.location = K(t, lk)
                cam.keyframe_insert("location", frame=f)
                tgt.keyframe_insert("location", frame=f)
        marker = bpy.context.scene.timeline_markers.get(name)
        if marker:
            marker.camera = cam
        if idx == 0:
            bpy.context.scene.camera = cam

    # lights
    lights = [bpy.data.objects[n] for n in ("Sun", "Fill", "Rim", "LampLight")]
    sun_o, fill_o, rim_o, lamp_o = lights
    world = bpy.context.scene.world
    bg = world.node_tree.nodes.get("Background")
    sky_m = bpy.data.materials.get("NightSky")
    moon_m = bpy.data.materials.get("Moon")
    star_m = bpy.data.materials.get("Star")
    lamp_m = bpy.data.materials.get("Lamp")
    sky_bsdf = sky_m.node_tree.nodes["Principled BSDF"]
    moon_bsdf = moon_m.node_tree.nodes["Principled BSDF"]
    star_bsdf = star_m.node_tree.nodes["Principled BSDF"]
    lamp_bsdf = lamp_m.node_tree.nodes["Principled BSDF"]

    for f in range(1, NFRAMES + 1, 6):
        t = START + (f - 1) / fps
        D = day_night(t)
        sun_o.data.energy, sun_o.data.color = D["sun"]
        fill_o.data.energy, fill_o.data.color = D["fill"]
        rim_o.data.energy, rim_o.data.color = D["rim"]
        lamp_o.data.energy = D["lamp"][0]
        bg.inputs["Color"].default_value = (*D["world"][0], 1.0)
        bg.inputs["Strength"].default_value = D["world"][1]
        sky_bsdf.inputs["Base Color"].default_value = (*D["sky"][0], 1.0)
        sky_bsdf.inputs["Emission Color"].default_value = (*D["sky"][0], 1.0)
        sky_bsdf.inputs["Emission Strength"].default_value = D["sky"][1]
        moon_bsdf.inputs["Emission Color"].default_value = (*D["moon"][1], 1.0)
        moon_bsdf.inputs["Emission Strength"].default_value = D["moon"][0]
        star_bsdf.inputs["Emission Strength"].default_value = D["stars"][0]
        moon_o = bpy.data.objects["Moon"]
        ms = D["moon_scale"][0]
        moon_o.scale = (ms, ms, ms)
        moon_o.keyframe_insert("scale", frame=f)
        lamp_bsdf.inputs["Emission Strength"].default_value = D["lamp_shade"][0]
        for ob in (sun_o, fill_o, rim_o, lamp_o):
            ob.data.keyframe_insert("energy", frame=f)
            ob.data.keyframe_insert("color", frame=f)
        bg.inputs["Color"].keyframe_insert("default_value", frame=f)
        bg.inputs["Strength"].keyframe_insert("default_value", frame=f)
        for bsdf, names in (
            (sky_bsdf, ["Base Color", "Emission Color", "Emission Strength"]),
            (moon_bsdf, ["Emission Color", "Emission Strength"]),
            (star_bsdf, ["Emission Strength"]),
            (lamp_bsdf, ["Emission Strength"]),
        ):
            for nm in names:
                bsdf.inputs[nm].keyframe_insert("default_value", frame=f)


# ================================================================ scene assembly
def make_scene(samples=8, res=(1280, 720)):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    col = lc._collection("Film")
    ls.build(col)
    cat = lc.build(col)
    props = build_props(col)
    ls.lighting(col, "day")
    sc = lc.setup_render(res, samples, "//_render/f_")
    sc.render.fps = FPS
    sc.frame_start, sc.frame_end = 1, NFRAMES
    sc.render.image_settings.color_mode = "RGB"
    sc.render.film_transparent = False
    return cat, props, sc


def export_glb(path: str):
    """Export a clean static day-lit snapshot of the room + cat for Three.js."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    col = lc._collection("Export")
    ls.build(col)
    cat = lc.build(col)
    props = build_props(col)
    ls.lighting(col, "day")
    # put the ball somewhere visible, hide the moth
    props["ball"].location = (-0.6, -0.9, 0.13)
    props["moth"].location = (0.45, 3.1, 1.7)
    # apply mesh modifiers (fluff/subsurf) on export
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "_lilith_export.blend")) if False else None
    for ob in bpy.data.objects:
        if ob.type == "MESH":
            for m in list(ob.modifiers):
                try:
                    bpy.context.view_layer.objects.active = ob
                    bpy.ops.object.modifier_apply(modifier=m.name)
                except Exception:
                    pass
    bpy.ops.export_scene.gltf(
        filepath=path, export_format="GLB", use_selection=False,
        export_apply=True, export_lights=True, export_cameras=True,
        export_yup=True, export_materials="EXPORT",
    )
    print("wrote", path)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    if "--export-glb" in argv:
        export_glb(argv[argv.index("--export-glb") + 1])
        return

    cat, props, sc = make_scene(samples=8, res=(1280, 720))
    bake(cat, props)

    if "--stills" in argv:
        times = [float(x) for x in argv[argv.index("--stills") + 1].split(",")]
        out = HERE / "_stills"
        out.mkdir(exist_ok=True)
        sc.render.resolution_x, sc.render.resolution_y = 960, 540
        sc.render.image_settings.file_format = "PNG"
        for t in times:
            f = int(round(1 + (t - START) * FPS))
            sc.frame_set(f)
            for name, t0, t1, *_rest in SHOTS:
                if t0 - 1e-6 <= t <= t1 + 1e-6:
                    sc.camera = bpy.data.objects[name]
                    break
            sc.render.filepath = str(out / f"t{t:05.1f}.png")
            bpy.ops.render.render(write_still=True)
            print("still", t, flush=True)
        return

    if "--frames" in argv:
        out = Path(argv[argv.index("--frames") + 1])
        out.mkdir(parents=True, exist_ok=True)
        sc.render.image_settings.file_format = "PNG"
        sc.render.filepath = str(out / "f_")
        if "--range" in argv:
            i = argv.index("--range")
            sc.frame_start, sc.frame_end = int(argv[i + 1]), int(argv[i + 2])
        bpy.ops.render.render(animation=True)
        return

    print("nothing to do - pass --stills, --frames or --export-glb")


if __name__ == "__main__":
    main()
