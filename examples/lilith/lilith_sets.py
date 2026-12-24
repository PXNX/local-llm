"""Lilith's apartment - the living room set, built from primitives.

Same cat units as lilith_cat.py: the cat is ~1.6 tall, the sofa seat 0.9,
the window sill 1.7. The room lives around the origin, window wall at +Y,
sofa against -Y.
"""

from __future__ import annotations

import math

import bpy

from lilith_cat import _lin, _collection, _link, attach, empty, mat, sphere, cone, capsule

WOOD = (0.42, 0.28, 0.18)
WALL = (0.86, 0.80, 0.70)
RUG_A = (0.55, 0.22, 0.20)
RUG_B = (0.20, 0.24, 0.34)
SOFA = (0.28, 0.36, 0.30)
NIGHT = (0.06, 0.08, 0.16)


def _box(col, name, loc, size, material, bevel=0.05, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cube_add(size=1, location=loc, rotation=rot)
    ob = bpy.context.object
    ob.name = name
    ob.scale = (size[0] / 2, size[1] / 2, size[2] / 2)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if bevel:
        m = ob.modifiers.new("Bevel", "BEVEL")
        m.width = bevel
        m.segments = 3
    if material:
        ob.data.materials.append(material)
    _link(ob, col)
    return ob


def _cylinder(col, name, loc, r, depth, material, rot=(0, 0, 0), verts=32):
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=r, depth=depth, location=loc, rotation=rot)
    ob = bpy.context.object
    ob.name = name
    for poly in ob.data.polygons:
        poly.use_smooth = True
    if material:
        ob.data.materials.append(material)
    _link(ob, col)
    return ob


def build(col=None):
    col = col or _collection("Apartment")
    L = _lin
    m_floor = mat("Floor", L(WOOD), rough=0.8)
    m_wall = mat("Wall", L(WALL), rough=0.95)
    m_rug_a = mat("RugA", L(RUG_A), rough=1.0)
    m_rug_b = mat("RugB", L(RUG_B), rough=1.0)
    m_sofa = mat("Sofa", L(SOFA), rough=0.95)
    m_wood = mat("FurnitureWood", L((0.3, 0.2, 0.12)), rough=0.7)
    m_leaf = mat("Leaf", L((0.18, 0.42, 0.2)), rough=0.9)
    m_pot = mat("Pot", L((0.75, 0.42, 0.28)), rough=0.8)
    m_soil = mat("Soil", L((0.16, 0.11, 0.08)), rough=1.0)
    m_cup = mat("Cup", L((0.95, 0.93, 0.9)), rough=0.3)
    m_lamp = mat("Lamp", L((0.95, 0.82, 0.45)), rough=0.6, emit=0.6)
    m_metal = mat("Metal", L((0.25, 0.25, 0.27)), rough=0.4)
    m_sky = mat("NightSky", L(NIGHT), rough=1.0, emit=0.15)
    m_moon = mat("Moon", L((0.95, 0.95, 0.85)), rough=1.0, emit=2.2)

    props = {}

    # ---- room shell
    floor = _box(col, "Floor", (0, 0, -0.05), (14, 12, 0.1), m_floor, bevel=0)
    wall_back = _box(col, "WallBack", (0, 3.6, 2.5), (14, 0.2, 5), m_wall, bevel=0)
    wall_left = _box(col, "WallLeft", (-5.6, 0, 2.5), (0.2, 12, 5), m_wall, bevel=0)
    ceiling = _box(col, "Ceiling", (0, 0, 5.0), (14, 12, 0.1), m_wall, bevel=0)
    props["walls"] = (wall_back, wall_left)

    # window opening in the back wall: left/right wall panels, a top and a bottom strip
    wall_back.hide_render = True
    for name, loc, size in [
        ("WallBackL", (-3.8, 3.6, 2.5), (6.4, 0.2, 5)),
        ("WallBackR", (3.8, 3.6, 2.5), (6.4, 0.2, 5)),
        ("WallBackTop", (0, 3.6, 4.1), (1.2, 0.2, 1.8)),
        ("WallBackBottom", (0, 3.6, 0.6), (1.2, 0.2, 1.2)),
    ]:
        _box(col, name, loc, size, m_wall, bevel=0)

    # window frame + sill (opening spans x -0.6..0.6, z 1.2..3.2)
    _box(col, "Sill", (0, 3.35, 1.18), (1.7, 0.65, 0.12), m_wood)
    props["sill"] = (0, 3.2, 1.24)
    for name, loc, size in [
        ("FrameL", (-0.62, 3.5, 2.2), (0.09, 0.16, 2.1)),
        ("FrameR", (0.62, 3.5, 2.2), (0.09, 0.16, 2.1)),
        ("FrameT", (0, 3.5, 3.22), (1.33, 0.16, 0.09)),
        ("FrameB", (0, 3.5, 1.2), (1.33, 0.16, 0.09)),
        ("Mullion", (0, 3.52, 2.2), (0.05, 0.1, 2.0)),
        ("Crossbar", (0, 3.52, 2.2), (1.2, 0.1, 0.05)),
    ]:
        _box(col, name, loc, size, m_wood, bevel=0.01)

    # curtains framing the window
    m_curtain = mat("Curtain", _lin((0.80, 0.36, 0.34)), rough=0.95)
    for side, x in ((-1, -0.92), (1, 0.92)):
        for i in range(3):
            fold = _cylinder(col, f"Curtain{side}{i}", (x + side * (i - 1) * 0.1, 3.38, 2.35), 0.085, 2.5, m_curtain, verts=16)
    _box(col, "CurtainRod", (0, 3.38, 3.65), (2.4, 0.06, 0.06), m_metal)

    # baseboards
    _box(col, "BaseboardBack", (0, 3.48, 0.09), (13.6, 0.06, 0.18), m_wood, bevel=0)
    _box(col, "BaseboardLeft", (-5.48, 0, 0.09), (0.06, 11.6, 0.18), m_wood, bevel=0)

    # the night sky seen through the window + a moon
    sky = _box(col, "Sky", (0, 6.5, 2.6), (8, 0.1, 6), m_sky, bevel=0)
    moon = sphere(col, "Moon", (0.12, 6.2, 2.82), 0.4, segs=32, rings=16, material=m_moon)
    props["moon"] = moon
    props["sky"] = sky
    for i, (mx, mz, ms) in enumerate([(-0.42, 2.95, 0.03), (-0.2, 2.05, 0.025), (0.35, 2.4, 0.03), (-0.3, 1.6, 0.02), (0.52, 1.75, 0.02)]):
        star = sphere(col, f"Star{i}", (mx, 6.3, mz), ms, material=mat("Star", (1, 1, 0.9), emit=3.0), segs=8, rings=6)

    # ---- rug: layered flat boxes with a border and stripes
    _box(col, "RugBase", (0.4, 0.2, 0.012), (5.6, 4.0, 0.02), m_rug_a, bevel=0)
    _box(col, "RugBorder", (0.4, 0.2, 0.016), (5.2, 3.6, 0.02), m_rug_b, bevel=0)
    _box(col, "RugInner", (0.4, 0.2, 0.02), (4.6, 3.0, 0.02), m_rug_a, bevel=0)
    for i in range(5):
        _box(col, f"RugStripe{i}", (0.4 + (i - 2) * 0.8, 0.2, 0.024), (0.12, 2.8, 0.02), m_rug_b, bevel=0)

    # ---- sofa against -Y, facing +Y
    _box(col, "SofaBase", (-1.6, -2.6, 0.45), (2.6, 1.2, 0.5), m_sofa, bevel=0.12)
    _box(col, "SofaBack", (-1.6, -3.05, 1.05), (2.6, 0.35, 1.3), m_sofa, bevel=0.12)
    for side in (-1, 1):
        _box(col, f"SofaArm{side}", (-1.6 + side * 1.35, -2.6, 0.8), (0.3, 1.2, 0.8), m_sofa, bevel=0.1)
    for i, x in enumerate((-2.3, -1.6, -0.9)):
        _box(col, f"Cushion{i}", (x, -2.45, 0.8), (0.62, 0.9, 0.22), m_sofa, bevel=0.1)
    props["sofa"] = (-1.6, -2.4, 0.9)

    # ---- coffee table
    _box(col, "TableTop", (-0.6, 0.9, 0.62), (1.8, 1.0, 0.1), m_wood, bevel=0.03)
    for side in (-1, 1):
        for side_y in (-1, 1):
            _box(col, f"TableLeg{side}{side_y}", (-0.6 + side * 0.8, 0.9 + side_y * 0.4, 0.3), (0.08, 0.08, 0.6), m_wood, bevel=0.0)
    props["table"] = (-0.6, 0.9, 0.68)

    # cup on the table
    cup = _cylinder(col, "Cup", (-0.35, 0.75, 0.78), 0.11, 0.22, m_cup)
    props["cup"] = cup

    # ---- plant by the window
    pot = _cylinder(col, "Pot", (2.5, 2.4, 0.3), 0.42, 0.6, m_pot)
    soil = _cylinder(col, "Soil", (2.5, 2.4, 0.58), 0.36, 0.05, m_soil)
    props["pot"] = (2.5, 2.4)
    for i in range(7):
        a = i * 1.9
        leaf = sphere(col, f"Leaf{i}", (2.5 + math.cos(a) * 0.28, 2.4 + math.sin(a) * 0.28, 1.0 + (i % 3) * 0.22), 0.3,
                      scale=(0.35, 0.9, 1.4), segs=16, rings=10, material=m_leaf)
        leaf.rotation_euler = (math.sin(a) * 0.5, math.cos(a) * 0.5, a)
        stem = capsule(col, f"Stem{i}", (2.5 + math.cos(a) * 0.14, 2.4 + math.sin(a) * 0.14, 0.62 + (i % 3) * 0.11), 0.025, 0.45, axis="Z", material=mat("Stem", (0.2, 0.3, 0.15)))

    # ---- floor lamp by the sofa
    _cylinder(col, "LampPole", (-3.5, -1.2, 1.1), 0.04, 2.2, m_metal)
    _cylinder(col, "LampBase", (-3.5, -1.2, 0.04), 0.3, 0.06, m_metal)
    shade = cone(col, "LampShade", (-3.5, -1.2, 2.3), 0.42, 0.24, 0.5, material=m_lamp)
    props["lamp"] = (-3.5, -1.2, 2.3)

    # ---- wall art
    _box(col, "Frame1", (-2.0, 3.45, 3.0), (1.0, 0.08, 1.3), m_wood, bevel=0.02)
    _box(col, "Frame2", (2.0, 3.45, 3.2), (1.6, 0.08, 0.9), m_wood, bevel=0.02)
    _box(col, "Canvas1", (-2.0, 3.40, 3.0), (0.85, 0.06, 1.15), mat("Canvas1", (0.55, 0.65, 0.7)), bevel=0)
    _box(col, "Canvas2", (2.0, 3.40, 3.2), (1.45, 0.06, 0.75), mat("Canvas2", (0.7, 0.55, 0.45)), bevel=0)

    return props


def lighting(col, mode: str = "day"):
    """Sun through the window by day, cool moon by night - returns the lights."""
    from lilith_cat import add_light

    # soft ambient fill so interiors never go black
    world = bpy.context.scene.world or bpy.data.worlds.new("World")
    bpy.context.scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs["Color"].default_value = (0.62, 0.58, 0.52, 1.0) if mode == "day" else (0.30, 0.38, 0.60, 1.0)
        bg.inputs["Strength"].default_value = 0.55 if mode == "day" else 0.35

    sun_data = bpy.data.lights.new("Sun", type="SUN")
    sun = bpy.data.objects.new("Sun", sun_data)
    col.objects.link(sun)
    sun.rotation_euler = (math.radians(55), 0, math.radians(-35))
    sun_data.energy = 4.0
    sun_data.color = (1.0, 0.85, 0.65)
    sun_data.angle = math.radians(8)
    if hasattr(sun_data, "use_shadow"):
        sun_data.use_shadow = True

    fill = add_light(col, "AREA", (0.5, -4.0, 3.0), 300, (0.95, 0.92, 1.0), 5.0, "Fill")
    rim = add_light(col, "AREA", (0.5, 2.8, 3.6), 180, (1.0, 0.9, 0.8), 3.0, "Rim")
    lamp = add_light(col, "POINT", (-3.5, -1.2, 2.3), 90, (1.0, 0.82, 0.55), 0.5, "LampLight")

    if mode == "night":
        sun_data.energy = 1.6
        sun_data.color = (0.55, 0.65, 1.0)
        sun.rotation_euler = (math.radians(70), 0, math.radians(160))
        fill.data.energy = 70
        fill.data.color = (0.5, 0.6, 1.0)
        rim.data.energy = 120
        rim.data.color = (0.6, 0.7, 1.0)
        lamp.data.energy = 140
        lamp.data.color = (1.0, 0.72, 0.42)
    return {"sun": sun, "fill": fill, "rim": rim, "lamp": lamp, "world": world, "mode": [mode]}
