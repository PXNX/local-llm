"""Lilith - the Persian-Siamese cat puppet, built from primitives in Blender.

Everything is a hierarchy of empties (the joints) with mesh children, so the
cat can be posed with plain object transforms and exported to glTF for the
Three.js companion scene without any skinning.

    import lilith_cat
    cat = lilith_cat.build(collection)          # -> dict of empties/parts
    cat["root"].location = (0, 0, 0)

Front of the cat is +X, up is +Z, the cat is ~1.4 units tall at the ears.
"""

from __future__ import annotations

import math

import bpy

# ------------------------------------------------------------------ palette
def _lin(c):
    """sRGB palette value -> linear, which is what Blender stores."""
    return tuple(((x + 0.055) / 1.055) ** 2.4 if x > 0.04045 else x / 12.92 for x in c)


CREAM = _lin((0.93, 0.89, 0.82))
CREAM_DARK = _lin((0.80, 0.73, 0.64))
MASK = _lin((0.33, 0.31, 0.31))
MASK_SOFT = _lin((0.46, 0.42, 0.40))
EAR_PINK = _lin((0.94, 0.66, 0.66))
NOSE_PINK = _lin((0.93, 0.55, 0.58))
EYE_BLUE = _lin((0.26, 0.54, 0.94))
EYE_DARK = _lin((0.05, 0.05, 0.06))
WHITE = (1.0, 1.0, 1.0)

# ---- eye rig (head-local): big blue eyes with lids that open wide
EYE_X, EYE_Y, EYE_Z = 0.155, 0.132, 0.025
EYE_R = 0.130
EYE_SCALE = (0.58, 1.0, 1.04)
LID_R = 0.132
LID_SCALE = (0.60, 1.04, 0.44)
LID_OPEN_EDGE = 0.086     # lower lid edge above the eye centre when wide open
LID_CLOSED_EDGE = -0.140  # ... when shut (covers the whole eye)
LID_OPEN_K = 1.0          # lid z-stretch when open
LID_CLOSED_K = 2.40       # ... when shut (tall enough to cover the eye)


def lid_pose(eyes: float):
    """Eyelid (z, z_scale) for an openness value: 0 = shut, 1 = wide open."""
    e = max(0.0, min(1.0, eyes * 1.18))  # alert values snap to fully open
    k = LID_OPEN_K + (LID_CLOSED_K - LID_OPEN_K) * (1.0 - e)
    edge = LID_OPEN_EDGE + (LID_CLOSED_EDGE - LID_OPEN_EDGE) * (1.0 - e)
    return EYE_Z + edge + LID_R * LID_SCALE[2] * k, k


# ------------------------------------------------------------------ helpers
def _collection(name: str):
    col = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(col)
    return col


def _link(ob, col):
    for c in list(ob.users_collection):
        c.objects.unlink(ob)
    col.objects.link(ob)


def mat(name: str, color, rough: float = 0.75, spec: float = 0.2, emit: float = 0.0):
    m = bpy.data.materials.get(name)
    if m:
        return m
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (*color, 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = spec
    if emit:
        bsdf.inputs["Emission Color"].default_value = (*color, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emit
    return m


def fur_material(name: str = "LilithFur"):
    """Principled shading driven by the 'Col' vertex colours."""
    m = bpy.data.materials.get(name)
    if m:
        return m
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    vc = nt.nodes.new("ShaderNodeVertexColor")
    vc.layer_name = "Col"
    nt.links.new(vc.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.92
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = 0.12
    return m


def _smooth(me):
    for poly in me.polygons:
        poly.use_smooth = True


def sphere(col, name, loc, r, scale=(1, 1, 1), segs=32, rings=20, material=None):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segs, ring_count=rings, radius=r, location=loc)
    ob = bpy.context.object
    ob.name = name
    ob.scale = scale
    _smooth(ob.data)
    if material:
        ob.data.materials.append(material)
    _link(ob, col)
    return ob


def cone(col, name, loc, r1, r2, depth, rot=(0, 0, 0), material=None, verts=24):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    ob = bpy.context.object
    ob.name = name
    _smooth(ob.data)
    if material:
        ob.data.materials.append(material)
    _link(ob, col)
    return ob


def capsule(col, name, loc, r, length, axis="Z", material=None):
    """A rounded limb: cylinder + two sphere caps, as one mesh."""
    bpy.ops.mesh.primitive_cylinder_add(vertices=20, radius=r, depth=length, location=loc)
    ob = bpy.context.object
    ob.name = name
    if axis == "X":
        ob.rotation_euler = (0, math.pi / 2, 0)
    elif axis == "Y":
        ob.rotation_euler = (math.pi / 2, 0, 0)
    bpy.ops.object.select_all(action="DESELECT")
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    for end in (-1, 1):
        off = [0, 0, 0]
        off[{"X": 0, "Y": 1, "Z": 2}[axis]] = end * length / 2
        bpy.ops.mesh.primitive_uv_sphere_add(segments=20, ring_count=12, radius=r, location=(loc[0] + off[0], loc[1] + off[1], loc[2] + off[2]))
        cap = bpy.context.object
        bpy.ops.object.select_all(action="DESELECT")
        cap.select_set(True)
        ob.select_set(True)
        bpy.context.view_layer.objects.active = ob
        bpy.ops.object.join()
    _smooth(ob.data)
    if material:
        ob.data.materials.append(material)
    _link(ob, col)
    return ob


def empty(col, name, loc=(0, 0, 0), parent=None):
    e = bpy.data.objects.new(name, None)
    e.empty_display_type = "PLAIN_AXES"
    e.empty_display_size = 0.1
    col.objects.link(e)
    e.location = loc
    if parent:
        e.parent = parent
    return e


def attach(ob, parent):
    ob.parent = parent
    return ob


def paint(ob, fn):
    """Write per-vertex colours: fn(local_co, normal) -> (r, g, b)."""
    me = ob.data
    col = me.color_attributes.get("Col")
    if col is None:
        col = me.color_attributes.new(name="Col", type="FLOAT_COLOR", domain="POINT")
    for i, v in enumerate(me.vertices):
        n = v.normal
        c = fn(v.co, n)
        col.data[i].color = (c[0], c[1], c[2], 1.0)


def fluff(ob, strength: float = 0.03, size: float = 0.35):
    """A lumpy fur silhouette: subdivide, then displace with clouds."""
    sub = ob.modifiers.new("Subdivide", "SUBSURF")
    sub.levels = sub.render_levels = 2
    tex = bpy.data.textures.new(f"{ob.name}Fur", type="CLOUDS")
    tex.noise_scale = size
    tex.noise_depth = 2
    disp = ob.modifiers.new("Fluff", "DISPLACE")
    disp.texture = tex
    disp.strength = strength
    disp.mid_level = 0.5
    return ob


def softstep(a, b, x):
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def mixc(a, b, k):
    return tuple(x + (y - x) * k for x, y in zip(a, b))


def _fluff_noise(co):
    """Cheap deterministic lumpiness for the coat colour."""
    return 0.5 + 0.5 * math.sin(co.x * 41.0 + math.sin(co.y * 33.0) * 2.0) * math.sin(co.z * 37.0 + co.y * 21.0)


# ------------------------------------------------------------------ the coat
def coat_color(co, n, mask_center=(0.45, 0.0, 1.0), mask_r=0.42, dark=MASK):
    """Cream body with a soft Siamese mask - co in the part's local space."""
    d = math.dist(co, mask_center)
    k = 1.0 - softstep(mask_r * 0.55, mask_r, d)
    base = mixc(CREAM, CREAM_DARK, _fluff_noise(co) * 0.6)
    c = mixc(base, dark, k)
    return mixc(c, CREAM_DARK, softstep(0.0, -0.4, n.z) * 0.25)


# ------------------------------------------------------------------ the cat
def build(col=None, scale: float = 1.0):
    col = col or _collection("Lilith")
    fur = fur_material()
    pink = mat("LilithPink", EAR_PINK, rough=0.6)
    nose_m = mat("LilithNose", NOSE_PINK, rough=0.45)
    eye_m = mat("LilithEye", EYE_BLUE, rough=0.12, spec=0.7, emit=0.08)
    eye_dark = mat("LilithPupil", EYE_DARK, rough=0.1, spec=0.8)
    glint = mat("LilithGlint", WHITE, rough=0.1, emit=2.0)
    whisker = mat("LilithWhisker", _lin((0.96, 0.94, 0.9)), rough=0.4)

    root = empty(col, "LilithRoot")
    body = empty(col, "Body", (0, 0, 0.46), root)
    parts = {"root": root, "body": body}

    # ---- torso: a low, round, fluffy bean
    torso = sphere(col, "Torso", (0, 0, 0), 1.0, scale=(0.50, 0.33, 0.31), segs=40, rings=24, material=fur)
    attach(torso, body)
    fluff(torso, 0.035, 0.3)
    paint(torso, lambda co, n: coat_color(co, n, mask_center=(0.8, 0, 0.5), mask_r=0.8))
    parts["torso"] = torso

    # haunch
    for side in (-1, 1):
        h = sphere(col, f"Haunch{side}", (-0.30, side * 0.16, -0.04), 0.26, scale=(1.05, 0.72, 0.9), material=fur)
        attach(h, body)
        fluff(h, 0.025, 0.3)
        paint(h, lambda co, n: coat_color(co, n, mask_center=(9, 0, 0), mask_r=1.0))

    # ---- the Persian ruff: a fluffy collar under the chin and around the cheeks
    neck = empty(col, "Neck", (0.26, 0, 0.26), body)
    for row, (count, rad, rr) in enumerate([(13, 0.30, 0.17), (9, 0.24, 0.15), (6, 0.16, 0.13)]):
        for i in range(count):
            th = -math.pi / 2 + i * (math.pi * 0.75 / (count - 1))  # chin to cheek height
            rx = 0.30 + math.cos(th) * 0.08 + row * 0.03
            ry = math.sin(th) * rad
            rz = 0.74 - math.cos(th) * 0.20 + row * 0.02
            ruff = sphere(col, f"Ruff{row}{i}", (rx - 0.26, ry, rz - 0.72), rr, scale=(0.9, 1.1, 1.0), segs=20, rings=12, material=fur)
            attach(ruff, neck)
            fluff(ruff, 0.02, 0.16)
            paint(ruff, lambda co, n: coat_color(co, n, mask_center=(9, 0, 0), mask_r=1.0))

    # ---- head, sunk into the ruff
    head = empty(col, "Head", (0.08, 0, 0.16), neck)
    parts["head"] = head
    skull = sphere(col, "Skull", (0, 0, 0), 0.30, scale=(0.62, 1.05, 0.88), segs=40, rings=26, material=fur)
    attach(skull, head)
    paint(skull, lambda co, n: coat_color(co, n, mask_center=(0.18, 0, -0.02), mask_r=0.30))
    parts["skull"] = skull

    # flat face: cheeks, a tiny muzzle
    for side in (-1, 1):
        cheek = sphere(col, f"Cheek{side}", (0.05, side * 0.14, -0.08), 0.16, scale=(0.62, 1.0, 0.80), material=fur)
        attach(cheek, head)
        fluff(cheek, 0.015, 0.15)
        paint(cheek, lambda co, n: coat_color(co, n, mask_center=(0.18, 0, -0.02), mask_r=0.30))
    muzzle = sphere(col, "Muzzle", (0.17, 0, -0.065), 0.085, scale=(0.5, 1.15, 0.70), material=fur)
    attach(muzzle, head)
    paint(muzzle, lambda co, n: coat_color(co, n, mask_center=(0.17, 0, -0.065), mask_r=0.20, dark=mixc(MASK, CREAM_DARK, 0.5)))

    nose = cone(col, "Nose", (0.21, 0, -0.028), 0.028, 0.0, 0.022, rot=(0, math.pi / 2, 0), material=nose_m)
    attach(nose, head)
    mouth = sphere(col, "Mouth", (0.21, 0, -0.09), 0.016, scale=(0.5, 2.0, 1.0), material=eye_dark)
    attach(mouth, head)
    parts["mouth"] = mouth

    # eyes - big blue eyes with slit pupils and a glint
    lid_open_z, lid_open_k = lid_pose(1.0)
    for side in (-1, 1):
        eye = sphere(col, f"Eye{side}", (EYE_X, side * EYE_Y, EYE_Z), EYE_R, scale=EYE_SCALE, material=eye_m)
        attach(eye, head)
        pupil_x = EYE_X + EYE_R * EYE_SCALE[0] + 0.006
        pupil = sphere(col, f"Pupil{side}", (pupil_x, side * EYE_Y, EYE_Z), 0.042, scale=(0.30, 0.45, 1.65),
                       material=eye_dark)
        attach(pupil, head)
        parts[f"pupil{side}"] = pupil
        g = sphere(col, f"Glint{side}", (EYE_X + 0.067, side * (EYE_Y - 0.030), EYE_Z + 0.060), 0.020,
                   material=glint, segs=12, rings=8)
        attach(g, head)
        lid = sphere(col, f"Lid{side}", (EYE_X, side * EYE_Y, lid_open_z), LID_R,
                     scale=(LID_SCALE[0], LID_SCALE[1], LID_SCALE[2] * lid_open_k), material=fur)
        attach(lid, head)
        paint(lid, lambda co, n: coat_color(co, n, mask_center=(0.18, 0, 0), mask_r=0.3))
        parts[f"lid{side}"] = lid
        brow = sphere(col, f"Brow{side}", (0.14, side * EYE_Y, 0.172), 0.045, scale=(0.5, 1.4, 0.42), material=fur)
        attach(brow, head)
        paint(brow, lambda co, n: MASK)

    # whiskers
    for side in (-1, 1):
        for i in range(3):
            w = capsule(col, f"Whisker{side}{i}", (0.24, side * 0.10, -0.06 - i * 0.03), 0.0035, 0.20, axis="Y", material=whisker)
            w.rotation_euler = (side * (0.3 - i * 0.22), side * 0.35, 0)
            attach(w, head)

    # ears
    for side in (-1, 1):
        ear = empty(col, f"Ear{side}", (0.02, side * 0.17, 0.17), head)
        outer = cone(col, f"EarOuter{side}", (0, 0, 0.08), 0.13, 0.0, 0.20, rot=(side * -0.30, 0.02, 0), material=fur, verts=12)
        outer.scale = (1.0, 0.5, 1.0)
        attach(outer, ear)
        paint(outer, lambda co, n: MASK)
        inner = cone(col, f"EarInner{side}", (0.05, 0, 0.07), 0.08, 0.0, 0.13, rot=(side * -0.30, 0.02, 0), material=pink, verts=12)
        inner.scale = (1.0, 0.4, 1.0)
        attach(inner, ear)
        parts[f"ear{side}"] = ear

    # ---- legs: short and stubby
    parts["legs"] = {}
    for name, (lx, ly) in {"FL": (0.30, 0.19), "FR": (0.30, -0.19), "BL": (-0.28, 0.19), "BR": (-0.28, -0.19)}.items():
        hip = empty(col, f"Leg{name}", (lx, ly, 0.26), root)
        leg = capsule(col, f"LegMesh{name}", (0, 0, -0.12), 0.085, 0.18, axis="Z", material=fur)
        attach(leg, hip)
        paint(leg, lambda co, n: coat_color(co, n, mask_center=(0, 0, -0.5), mask_r=0.45, dark=MASK_SOFT))
        paw = sphere(col, f"Paw{name}", (0.06, 0, -0.23), 0.095, scale=(1.3, 0.95, 0.6), material=fur)
        attach(paw, hip)
        paint(paw, lambda co, n: mixc(CREAM_DARK, MASK_SOFT, 0.6))
        parts["legs"][name] = hip

    # ---- tail: a chain of joints
    tail_joints = []
    prev = empty(col, "Tail0", (-0.40, 0, 0.02), body)
    tail_joints.append(prev)
    for i in range(1, 6):
        nxt = empty(col, f"Tail{i}", (-0.15, 0, 0.04), prev)
        seg = sphere(col, f"TailSeg{i}", (0, 0, 0), 0.11 - i * 0.012, scale=(1.5, 1.0, 1.0), material=fur)
        attach(seg, nxt)
        k = i / 5
        paint(seg, lambda co, n, k=k: coat_color(co, n, mask_center=(9, 0, 0), mask_r=1.0, dark=mixc(CREAM_DARK, MASK, k * k)))
        prev = nxt
        tail_joints.append(nxt)
    tip = sphere(col, "TailTip", (-0.15, 0, 0.04), 0.05, scale=(1.7, 1.0, 1.0), material=fur)
    attach(tip, tail_joints[-1])
    paint(tip, lambda co, n: MASK)
    parts["tail"] = tail_joints
    for i, j in enumerate(tail_joints):
        j.rotation_euler = (0, -0.5 if i else -0.9, 0)

    if scale != 1.0:
        root.scale = (scale, scale, scale)

    parts["neck"] = neck
    return parts


def add_ground(col, material=None):
    bpy.ops.mesh.primitive_plane_add(size=40, location=(0, 0, 0))
    ob = bpy.context.object
    ob.name = "Ground"
    if material:
        ob.data.materials.append(material)
    _link(ob, col)
    return ob


def add_camera(col, loc, look_at=(0, 0, 0.8), lens=50, name="Cam"):
    from mathutils import Vector

    cam_data = bpy.data.cameras.new(name)
    cam_data.lens = lens
    cam = bpy.data.objects.new(name, cam_data)
    col.objects.link(cam)
    cam.location = loc
    direction = Vector(look_at) - Vector(loc)
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    return cam


def add_light(col, kind="AREA", loc=(3, -3, 5), energy=300, color=(1, 1, 1), size=3.0, name="Key"):
    from mathutils import Vector

    data = bpy.data.lights.new(name, type=kind)
    data.energy = energy
    data.color = color
    if kind == "AREA":
        data.size = size
    ob = bpy.data.objects.new(name, data)
    col.objects.link(ob)
    ob.location = loc
    direction = Vector((0, 0, 0.7)) - Vector(loc)
    ob.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    return ob


def setup_render(res=(960, 540), samples=16, path="//render.png"):
    sc = bpy.context.scene
    engines = [e.identifier for e in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items]
    sc.render.engine = "BLENDER_EEVEE_NEXT" if "BLENDER_EEVEE_NEXT" in engines else "BLENDER_EEVEE"
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.resolution_percentage = 100
    sc.render.image_settings.file_format = "PNG"
    sc.render.filepath = path
    ee = sc.eevee
    if hasattr(ee, "taa_render_samples"):
        ee.taa_render_samples = samples
    if hasattr(ee, "use_raytracing"):
        ee.use_raytracing = False
    sc.view_settings.view_transform = "AgX"
    sc.view_settings.look = "AgX - Medium High Contrast"
    return sc


if __name__ == "__main__":
    # quick look: a neutral studio still
    bpy.ops.wm.read_factory_settings(use_empty=True)
    col = _collection("Stage")
    cat = build(col)
    add_ground(col, mat("Ground", _lin((0.55, 0.55, 0.58)), rough=0.9))
    add_light(col, "AREA", (3, -3, 4), 400, (1, 0.95, 0.9), 4.0)
    add_light(col, "AREA", (-3, 2, 3), 150, (0.8, 0.85, 1.0), 3.0, "Fill")
    cam = add_camera(col, (3.2, -3.0, 1.4), (0, 0, 0.7), 60)
    bpy.context.scene.camera = cam
    setup_render((720, 720), 16, "//cat_test.png")
    bpy.ops.render.render(write_still=True)
