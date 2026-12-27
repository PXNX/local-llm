"""Lilith - the fluffy seal-point cat puppet, built from primitives in Blender.

Everything is a hierarchy of empties (the joints) with mesh children, so the
cat can be posed with plain object transforms and exported to glTF for the
Three.js companion scene without any skinning. The coat is a cream longhair
body painted with vertex colours and covered in tapered strand tubes: a warm
fawn back, a wide seal-brown mask over the eyes and nose bridge, dark ears,
seal paws, a dark plume tail, a big ivory ruff around the neck and cheeks, and
big round sky-blue eyes.

    import lilith_cat
    cat = lilith_cat.build(collection)          # -> dict of empties/parts
    cat["root"].location = (0, 0, 0)

Front of the cat is +X, up is +Z, the cat is ~1.3 units tall at the ears.
"""

from __future__ import annotations

import math
import random

import bpy

# ------------------------------------------------------------------ palette
def _lin(c):
    """sRGB palette value -> linear, which is what Blender stores."""
    return tuple(((x + 0.055) / 1.055) ** 2.4 if x > 0.04045 else x / 12.92 for x in c)


CREAM_LIGHT = _lin((0.97, 0.92, 0.83))
CREAM = _lin((0.91, 0.83, 0.71))
CREAM_SHADE = _lin((0.78, 0.68, 0.56))
FAWN = _lin((0.62, 0.54, 0.47))
FAWN_DARK = _lin((0.40, 0.35, 0.31))
SEAL = _lin((0.24, 0.18, 0.16))
SEAL_DEEP = _lin((0.13, 0.10, 0.09))
SEAL_LIGHT = _lin((0.39, 0.31, 0.27))
EAR_PINK = _lin((0.42, 0.29, 0.30))
NOSE_MAUVE = _lin((0.18, 0.11, 0.12))
MOUTH_DARK = _lin((0.22, 0.09, 0.11))
IRIS_LIGHT = _lin((0.70, 0.88, 1.00))
IRIS = _lin((0.34, 0.64, 0.98))
IRIS_RIM = _lin((0.16, 0.36, 0.78))
EYE_BLUE = IRIS
EYE_GLOW = _lin((0.26, 0.56, 0.98))
EYE_DARK = _lin((0.035, 0.035, 0.05))
WHITE = (1.0, 1.0, 1.0)
WHISKER = _lin((0.97, 0.95, 0.90))

# ---- eye rig (head-local): big round sky-blue eyes, lids that open wide
EYE_X, EYE_Y, EYE_Z = 0.158, 0.132, 0.022
EYE_R = 0.104
EYE_SCALE = (0.58, 1.0, 1.0)
PUPIL_R = 0.054
LID_R = EYE_R
LID_SCALE = EYE_SCALE
LID_OPEN_EDGE = 0.0       # kept for callers: the lid is a shell concentric to the eye
LID_CLOSED_EDGE = 0.0
LID_OPEN_K = 0.30         # lid tucks away deep inside the eyeball, so it is hidden
LID_CLOSED_K = 1.12       # ... and swells right over it (uniformly) when shut
MOUTH_X = 0.242
MOUTH_Z = -0.088


def lid_pose(eyes: float):
    """Eyelid (z, scale) for an openness value: 0 = shut, 1 = wide open."""
    e = max(0.0, min(1.0, eyes * 1.18))
    f = 1.0 - e
    s = max(0.0, min(1.0, (f - 0.22) / 0.42))
    s = s * s * (3.0 - 2.0 * s)
    k = LID_OPEN_K + (LID_CLOSED_K - LID_OPEN_K) * s
    return EYE_Z, k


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
    """Soft matte fur with a little sheen, driven by the 'Col' vertex colours."""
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
    bsdf.inputs["Roughness"].default_value = 0.95
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = 0.025
    if "Sheen Weight" in bsdf.inputs:
        bsdf.inputs["Sheen Weight"].default_value = 0.22
    if "Sheen Roughness" in bsdf.inputs:
        bsdf.inputs["Sheen Roughness"].default_value = 0.60
    if "Sheen Tint" in bsdf.inputs:
        bsdf.inputs["Sheen Tint"].default_value = (0.88, 0.82, 0.74, 1.0)
    return m


def eye_material(name: str = "LilithEye"):
    """Glossy vertex-coloured iris with a faint blue self-glow so the eyes
    stay bright in the night scenes."""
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
    bsdf.inputs["Roughness"].default_value = 0.06
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = 0.7
    bsdf.inputs["Emission Color"].default_value = (*EYE_GLOW, 1.0)
    bsdf.inputs["Emission Strength"].default_value = 0.10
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


def _paint_attr(me):
    attr = me.color_attributes.get("Col")
    if attr is None:
        attr = me.color_attributes.new(name="Col", type="FLOAT_COLOR", domain="POINT")
    return attr


def paint(ob, fn):
    """Write per-vertex colours: fn((x, y, z), normal) -> (r, g, b) in mesh space."""
    me = ob.data
    attr = _paint_attr(me)
    for i, v in enumerate(me.vertices):
        n = v.normal
        c = fn((v.co.x, v.co.y, v.co.z), (n.x, n.y, n.z))
        attr.data[i].color = (c[0], c[1], c[2], 1.0)


def paint_part(ob, fn, scale=None, loc=(0.0, 0.0, 0.0)):
    """Write per-vertex colours from fn(part-local point, part-local normal),
    mapping mesh coordinates through the object's scale and offset."""
    me = ob.data
    attr = _paint_attr(me)
    sx, sy, sz = scale if scale is not None else tuple(ob.scale)
    lx, ly, lz = loc
    for i, v in enumerate(me.vertices):
        p = (lx + v.co.x * sx, ly + v.co.y * sy, lz + v.co.z * sz)
        n = v.normal
        nx, ny, nz = n.x / sx, n.y / sy, n.z / sz
        ln = math.sqrt(nx * nx + ny * ny + nz * nz) or 1.0
        c = fn(p, (nx / ln, ny / ln, nz / ln))
        attr.data[i].color = (c[0], c[1], c[2], 1.0)


def fluff(ob, strength: float = 0.03, size: float = 0.35, levels: int = 1):
    """A lumpy fur silhouette: subdivide, then displace with clouds."""
    sub = ob.modifiers.new("Subdivide", "SUBSURF")
    sub.levels = sub.render_levels = levels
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


def _clamp(x, a=0.0, b=1.0):
    return a if x < a else b if x > b else x


def _noise(p):
    """Cheap deterministic lumpiness for the coat colour, 0..1."""
    x, y, z = p
    return 0.5 + 0.5 * math.sin(x * 37.0 + math.sin(y * 29.0 + 1.7) * 2.1) * math.sin(z * 41.0 + y * 19.0 + math.sin(x * 13.0))


def _fluff_noise(co):
    """Old helper (Vector or tuple): cheap lumpiness, 0..1."""
    x, y, z = co[0], co[1], co[2]
    return 0.5 + 0.5 * math.sin(x * 41.0 + math.sin(y * 33.0) * 2.0) * math.sin(z * 37.0 + y * 21.0)


# ------------------------------------------------------------------ fur strands
def _perp(d):
    dx, dy, dz = d
    if abs(dz) < 0.85:
        hx, hy, hz = 0.0, 0.0, 1.0
    else:
        hx, hy, hz = 1.0, 0.0, 0.0
    ux = dy * hz - dz * hy
    uy = dz * hx - dx * hz
    uz = dx * hy - dy * hx
    l = math.sqrt(ux * ux + uy * uy + uz * uz) or 1.0
    return (ux / l, uy / l, uz / l)


class Fur:
    """Batch of tapered, curved strand tubes built into one vertex-coloured mesh."""

    def __init__(self, rng: random.Random):
        self.rng = rng
        self.verts = []
        self.cols = []
        self.faces = []

    def strand(self, base, direction, length, root, tip, r0=0.012, r1=0.0012,
               bend=(0.0, 0.0, 0.0), sides=3, twist=None):
        dx, dy, dz = direction
        dl = math.sqrt(dx * dx + dy * dy + dz * dz) or 1.0
        dx, dy, dz = dx / dl, dy / dl, dz / dl
        ux, uy, uz = _perp((dx, dy, dz))
        vx = dy * uz - dz * uy
        vy = dz * ux - dx * uz
        vz = dx * uy - dy * ux
        bx, by, bz = bend
        ang0 = twist if twist is not None else self.rng.uniform(0.0, 2.0 * math.pi)
        base_idx = len(self.verts)
        rings = ((0.0, 1.0), (0.36, 0.92), (0.68, 0.70), (0.90, 0.36))
        for t, rf in rings:
            cx = base[0] + dx * length * t + bx * t * t
            cy = base[1] + dy * length * t + by * t * t
            cz = base[2] + dz * length * t + bz * t * t
            r = r0 * rf + r1
            col = mixc(root, tip, 0.15 * t + 0.85 * t * t)
            for k in range(sides):
                a = ang0 + k * 2.0 * math.pi / sides
                ca, sa = math.cos(a), math.sin(a)
                self.verts.append((
                    cx + (ux * ca + vx * sa) * r,
                    cy + (uy * ca + vy * sa) * r,
                    cz + (uz * ca + vz * sa) * r,
                ))
                self.cols.append(col)
        ti = len(self.verts)
        self.verts.append((base[0] + dx * length + bx, base[1] + dy * length + by, base[2] + dz * length + bz))
        self.cols.append(tip)
        for ring in range(len(rings) - 1):
            a0 = base_idx + ring * sides
            b0 = base_idx + (ring + 1) * sides
            for k in range(sides):
                k2 = (k + 1) % sides
                self.faces.append((a0 + k, a0 + k2, b0 + k2, b0 + k))
        last = base_idx + (len(rings) - 1) * sides
        for k in range(sides):
            k2 = (k + 1) % sides
            self.faces.append((last + k, last + k2, ti))

    def emit(self, col, name, material, parent=None):
        me = bpy.data.meshes.new(name)
        me.from_pydata(self.verts, [], self.faces)
        me.update()
        for poly in me.polygons:
            poly.use_smooth = True
        attr = _paint_attr(me)
        for i, c in enumerate(self.cols):
            attr.data[i].color = (c[0], c[1], c[2], 1.0)
        ob = bpy.data.objects.new(name, me)
        col.objects.link(ob)
        me.materials.append(material)
        if parent:
            ob.parent = parent
        return ob


def _dir(rng):
    z = rng.uniform(-1.0, 1.0)
    a = rng.uniform(0.0, 2.0 * math.pi)
    r = math.sqrt(max(0.0, 1.0 - z * z))
    return (r * math.cos(a), r * math.sin(a), z)


def _ell_normal(d, radii):
    n = (d[0] / radii[0], d[1] / radii[1], d[2] / radii[2])
    l = math.sqrt(n[0] ** 2 + n[1] ** 2 + n[2] ** 2) or 1.0
    return (n[0] / l, n[1] / l, n[2] / l)


def strand_cols(c, rng, lift=0.32, dark=0.84, target=None):
    """Root (in shadow) and tip (catching light) colours for a strand.

    The root sits in the shadow of the lock and the tip is a slightly lighter
    version of the same colour, so neighbouring strands merge into soft plush
    locks instead of glinting like needles.
    """
    j = rng.uniform(0.90, 1.06)
    root = tuple(min(1.0, x * dark * j) for x in c)
    if target is None:
        target = tuple(min(1.0, x * 1.20 + 0.025) for x in c)
    k = lift * rng.uniform(0.65, 1.15)
    tip = tuple(min(1.0, x + (y - x) * k) for x, y in zip(root, target))
    return root, tip


def _clump(p, f=15.0):
    """Low-frequency shared sway so neighbouring hairs lock into soft clumps."""
    x, y, z = p
    return (math.sin(x * f + 1.3) * math.sin(y * f * 1.13 + 2.1)
            + 0.6 * math.sin(z * f * 0.91 + y * f * 0.7))


def scatter_fur(fur, rng, center, radii, count, coat, *, keep=None,
                length=(0.05, 0.09), flow=(0.0, 0.0, -0.5), flare=0.06,
                jitter=0.06, radius=(0.0018, 0.0036), bend=(0.0, 0.0, -0.05),
                curl=0.036, lift=0.32, dark=0.82, target=None, sides=3,
                embed=0.002, sway=0.46, clump_f=26.0, droop=0.014, root_out=0.006):
    """Sprinkle soft, clumped strands over an ellipsoid surface.

    center/radii/coat are in the part's local space; flow and length may be
    constants or callables of (point, surface_dir, surface_normal). The flow
    is projected onto the surface so the coat lies flat like brushed plush;
    `clump_f`/`sway` make neighbouring strands share a sideways lean, a length
    and a tip curl (soft locks), `flare` lifts the roots a little, `jitter`
    adds a small per-strand variation and `droop` curls the tips back toward
    the body so the silhouette stays rounded.
    """
    made = 0
    tries = 0
    max_tries = count * 40 + 80
    while made < count and tries < max_tries:
        tries += 1
        d = _dir(rng)
        if keep is not None and not keep(d):
            continue
        n = _ell_normal(d, radii)
        p = (center[0] + d[0] * radii[0], center[1] + d[1] * radii[1], center[2] + d[2] * radii[2])
        c = coat(p, n)
        if callable(flow):
            fx, fy, fz = flow(p, d, n)
        else:
            fx, fy, fz = flow
        fn = fx * n[0] + fy * n[1] + fz * n[2]
        tx, ty, tz = fx - n[0] * fn, fy - n[1] * fn, fz - n[2] * fn
        tl = math.sqrt(tx * tx + ty * ty + tz * tz) or 1.0
        tx, ty, tz = tx / tl, ty / tl, tz / tl
        sx = n[1] * tz - n[2] * ty
        sy = n[2] * tx - n[0] * tz
        sz = n[0] * ty - n[1] * tx
        sw = _clump(p, clump_f)
        swc = _clamp(sw, -1.0, 1.0)
        swy = sway * swc + rng.uniform(-jitter, jitter)
        dx = n[0] * flare + tx + sx * swy
        dy = n[1] * flare + ty + sy * swy
        dz = n[2] * flare + tz + sz * swy
        ln = math.sqrt(dx * dx + dy * dy + dz * dz) or 1.0
        if callable(length):
            L = length(p, d, n) * rng.uniform(0.92, 1.08)
        else:
            L = rng.uniform(length[0], length[1])
        L *= 0.84 + 0.24 * (0.5 + 0.5 * swc)
        r0 = rng.uniform(radius[0], radius[1])
        root, tip = strand_cols(c, rng, lift=lift, dark=dark, target=target)
        k = L / 0.14
        cw = curl * (0.75 * swc + rng.uniform(-0.35, 0.35))
        bx = bend[0] * k + sx * cw - n[0] * droop * k + rng.uniform(-0.003, 0.003)
        by = bend[1] * k + sy * cw - n[1] * droop * k + rng.uniform(-0.003, 0.003)
        bz = bend[2] * k + sz * cw - n[2] * droop * k + rng.uniform(-0.003, 0.003)
        ro = root_out * (0.30 + 0.70 * (0.5 + 0.5 * swc)) - embed
        base = (p[0] + n[0] * ro, p[1] + n[1] * ro, p[2] + n[2] * ro)
        fur.strand(base, (dx / ln, dy / ln, dz / ln), L + max(0.0, -ro), root, tip,
                   r0=r0, r1=r0 * 0.30 + 0.0003, bend=(bx, by, bz), sides=sides,
                   twist=rng.uniform(0.0, 6.2832))
        made += 1


# ------------------------------------------------------------------ the coats
SKULL_S = (0.62, 1.05, 0.88)
HEAD_A, HEAD_B, HEAD_C = 0.30 * SKULL_S[0], 0.30 * SKULL_S[1], 0.30 * SKULL_S[2]
BODY_R = (0.50, 0.34, 0.31)
HAUNCH_C = (-0.30, 0.17, -0.055)
HAUNCH_R = (0.273, 0.192, 0.239)


def head_coat(p, n=None):
    """Face, cheeks, skull fur and fur strands - head-local point p."""
    x, y, z = p
    ay = abs(y)
    ux = x / HEAD_A
    nz = _noise(p)
    front = softstep(-0.10, 0.40, ux)
    # base: ivory face/muzzle, warm fawn only on the back of the head
    crown = softstep(0.02, 0.24, z) * 0.75 + softstep(0.02, -0.30, x) * 0.70
    base = mixc(CREAM_LIGHT, CREAM, 0.12 + 0.30 * nz)
    base = mixc(base, mixc(FAWN, FAWN_DARK, 0.45), _clamp(crown * 0.45 + 0.10 * (nz - 0.5)))
    base = mixc(base, CREAM_SHADE, 0.18 * softstep(-0.08, -0.25, z) * softstep(0.05, 0.22, ay))

    def blob(cy, cz, ry, rz):
        q = math.sqrt(((ay - cy) / ry) ** 2 + ((z - cz) / rz) ** 2)
        return 1.0 - softstep(0.62, 1.08, q)

    k = max(
        blob(0.132, 0.030, 0.165, 0.178),   # eye patches
        blob(0.214, 0.018, 0.070, 0.095),   # outer eye corners
        blob(0.000, 0.030, 0.095, 0.210),   # bridge between the eyes
        blob(0.000, 0.165, 0.210, 0.150),   # forehead and crown between the ears
        blob(0.162, 0.112, 0.095, 0.108),   # brows and temples
        blob(0.000, -0.062, 0.068, 0.095),  # down to the nose
        blob(0.085, 0.120, 0.140, 0.110),   # forehead fill
    )
    k = softstep(0.14, 0.78, k * front * (0.92 + 0.20 * nz))
    seal = mixc(SEAL, SEAL_DEEP, 0.45 + 0.45 * nz)
    return mixc(base, seal, k)


def body_coat(p, n=None):
    """Torso coat - body-local point p: ivory chest and belly, grey-fawn back."""
    x, y, z = p
    ux, uy, uz = x / BODY_R[0], y / BODY_R[1], z / BODY_R[2]
    nz = _noise(p)
    back = softstep(-0.05, 0.60, 0.85 * uz - 0.18 * ux + 0.20 + 0.28 * (nz - 0.5))
    c = mixc(CREAM_LIGHT, CREAM, 0.15 + 0.35 * nz)
    c = mixc(c, FAWN, back * 0.88)
    c = mixc(c, FAWN_DARK, 0.38 * back * softstep(0.15, 0.95, uz) * (0.7 + 0.3 * nz))
    belly = softstep(0.10, -0.75, uz) * (0.55 + 0.25 * softstep(0.0, 0.6, ux))
    c = mixc(c, CREAM_LIGHT, belly * 0.35)
    c = mixc(c, CREAM_SHADE, belly * 0.20)
    return c


def haunch_coat(p, n=None):
    """Haunch trousers - haunch-local point p."""
    z = p[2] / HAUNCH_R[2]
    nz = _noise(p)
    k = softstep(-0.55, 0.45, 0.72 * z + 0.25 * (nz - 0.5))
    c = mixc(CREAM, FAWN, k)
    c = mixc(c, FAWN_DARK, 0.45 * k * softstep(-0.10, 0.90, z))
    return c


def ruff_coat(p, n=None):
    """Chest ruff - bib-local point p."""
    nz = _fluff_noise(p)
    c = mixc(CREAM_LIGHT, CREAM, 0.04 + 0.22 * nz)
    c = mixc(c, CREAM_SHADE, 0.18 * softstep(0.04, -0.85, p[2] / 0.205))
    return c


def muzzle_coat(p, n=None):
    nz = _noise(p)
    c = mixc(CREAM_LIGHT, CREAM, 0.25 + 0.35 * nz)
    c = mixc(c, CREAM_SHADE, 0.30 * softstep(-0.075, -0.128, p[2]))
    return c


def leg_coat(p, n=None):
    """Leg - hip-local point p: fawn top fading through cream to seal paws."""
    z = p[2]
    nz = _noise(p)
    top = mixc(FAWN, FAWN_DARK, 0.22 + 0.30 * nz)
    top = mixc(top, CREAM, 0.22 * softstep(-0.02, -0.12, z))
    c = mixc(top, SEAL, softstep(-0.06, -0.19, z))
    c = mixc(c, SEAL_DEEP, 0.45 * softstep(-0.16, -0.28, z))
    return c


def paw_coat(p, n=None):
    nz = _noise(p)
    c = mixc(SEAL, SEAL_DEEP, 0.30 + 0.40 * nz)
    c = mixc(c, SEAL_LIGHT, 0.30 * softstep(-0.28, -0.20, p[2]))
    return c


def tail_coat(p, k):
    """Tail coat - joint-local point p; k = 0 at the rump, 1 at the dark tip."""
    c = mixc(FAWN_DARK, SEAL, 0.20 + 0.35 * k)
    c = mixc(c, SEAL_DEEP, 0.35 * k)
    c = mixc(c, SEAL_LIGHT, 0.38 * _noise(p) + 0.12)
    return c


def eye_coat(co, n=None):
    """Iris painted on the eyeball: pale sky blue, slightly deeper rim."""
    x, y, z = co[0] / EYE_R, co[1] / EYE_R, co[2] / EYE_R
    if x < 0.0:
        return SEAL_DEEP
    u = math.hypot(y, z)
    t = softstep(0.34, 0.74, u)
    c = mixc(IRIS_LIGHT, IRIS, t)
    low = softstep(0.15, -0.70, z)
    c = mixc(c, IRIS_LIGHT, 0.30 * low * (1.0 - t))
    c = mixc(c, IRIS_RIM, softstep(0.86, 0.97, u))
    c = mixc(c, SEAL_DEEP, softstep(0.965, 0.999, u))
    return c


def lid_coat(co, n=None):
    """Eyelid - mesh-local point on the lid ellipsoid: seal fur, darker at the rim."""
    v = _clamp(co[2] / LID_R)
    nz = _noise((co[0] * 4.0, co[1] * 4.0, co[2] * 4.0))
    c = mixc(SEAL, SEAL_DEEP, 0.25 + 0.35 * nz)
    c = mixc(c, SEAL_DEEP, 0.60 * softstep(0.10, -0.90, v))
    c = mixc(c, SEAL_LIGHT, 0.30 * softstep(0.30, 1.0, v))
    return c


def _shade(fn, k=0.80):
    def f(p, n):
        c = fn(p, n)
        return (c[0] * k, c[1] * k, c[2] * k)
    return f


def ear_coat(co, n=None):
    """Outer ear cone - mesh-local coords, z = -depth/2 at the base."""
    v = _clamp((co[2] + 0.086) / 0.172)
    nz = _noise((co[0] * 8.0, co[1] * 8.0, co[2] * 8.0))
    c = mixc(SEAL_LIGHT, SEAL, softstep(0.0, 0.25, v))
    c = mixc(c, SEAL_DEEP, 0.80 * softstep(0.30, 1.0, v))
    return mixc(c, SEAL_LIGHT, 0.20 * nz - 0.04)


def ear_inner_coat(co, n=None):
    v = _clamp((co[2] + 0.045) / 0.090)
    nz = _noise((co[0] * 8.0, co[1] * 8.0, co[2] * 8.0))
    c = mixc(EAR_PINK, SEAL, 0.35)
    c = mixc(c, CREAM_SHADE, 0.28 * nz)
    c = mixc(c, SEAL, 0.45 * softstep(0.15, 1.0, v))
    return c


def _eye_surface_x(dy, dz):
    r2 = (dy * dy + dz * dz) / (EYE_R * EYE_R)
    return EYE_X + EYE_R * EYE_SCALE[0] * math.sqrt(max(0.0, 1.0 - r2))


# ------------------------------------------------------------------ the cat
def build(col=None, scale: float = 1.0):
    col = col or _collection("Lilith")
    fur = fur_material()
    eye_m = eye_material()
    eye_dark = mat("LilithPupil", EYE_DARK, rough=0.08, spec=0.8)
    glint = mat("LilithGlint", WHITE, rough=0.1, emit=2.0)
    nose_m = mat("LilithNose", NOSE_MAUVE, rough=0.38, spec=0.45)
    mouth_m = mat("LilithMouth", MOUTH_DARK, rough=0.5)

    root = empty(col, "LilithRoot")
    body = empty(col, "Body", (0, 0, 0.46), root)
    parts = {"root": root, "body": body}

    def near_eye(p, pad):
        for s in (-1, 1):
            if math.hypot(p[1] - s * EYE_Y, p[2] - EYE_Z) < pad:
                return True
        return False

    # ---- torso: a low, round, shaggy bean
    torso = sphere(col, "Torso", (0, 0, 0), 1.0, scale=BODY_R, segs=44, rings=28, material=fur)
    attach(torso, body)
    fluff(torso, 0.012, 0.11)
    paint_part(torso, _shade(body_coat, 0.80), scale=BODY_R)
    parts["torso"] = torso

    bfur = Fur(random.Random(101))
    torso_keep = lambda d: d[2] > -0.76
    # dense short underfur so the body never shows bare between locks
    scatter_fur(
        bfur, random.Random(102), (0.0, 0.0, 0.0), BODY_R, 3600, body_coat,
        keep=torso_keep,
        length=lambda p, d, n: 0.030 + 0.014 * softstep(-0.15, -0.80, d[2]),
        flow=lambda p, d, n: (-0.55, 0.16 * d[1], -0.44),
        flare=0.05, jitter=0.07, radius=(0.0034, 0.0060), bend=(0.0, 0.0, -0.030),
        curl=0.026, lift=0.24, dark=0.90, clump_f=30.0, sway=0.40, droop=0.012,
    )
    # long soft brushed locks lying back and down the flank
    scatter_fur(
        bfur, random.Random(103), (0.0, 0.0, 0.0), BODY_R, 4800, body_coat,
        keep=torso_keep,
        length=lambda p, d, n: 0.060 + 0.042 * softstep(-0.15, -0.80, d[2]) + 0.020 * softstep(0.35, 0.95, d[0]),
        flow=lambda p, d, n: (-0.55, 0.16 * d[1], -0.44),
        flare=0.05, jitter=0.06, radius=(0.0032, 0.0062), bend=(0.0, 0.0, -0.050),
        curl=0.044, lift=0.30, dark=0.86, clump_f=24.0, sway=0.46, droop=0.020,
    )

    # haunches: fawn fluffy trousers
    for side in (-1, 1):
        hc = (HAUNCH_C[0], side * HAUNCH_C[1], HAUNCH_C[2])
        hs = (0.26 * 1.05, 0.26 * 0.74, 0.26 * 0.92)
        h = sphere(col, f"Haunch{side}", hc, 0.26, scale=(1.05, 0.74, 0.92), segs=36, rings=24, material=fur)
        attach(h, body)
        fluff(h, 0.010, 0.09)
        paint_part(h, _shade(haunch_coat, 0.82), scale=(1.05, 0.74, 0.92))
        hcoat = lambda p, n, c=hc: haunch_coat((p[0] - c[0], p[1] - c[1], p[2] - c[2]), n)
        hkeep = lambda d, s=side: d[1] * s > -0.50 and d[2] < 0.94
        scatter_fur(
            bfur, random.Random(110 + side), hc, hs, 800, hcoat, keep=hkeep,
            length=lambda p, d, n: 0.030 + 0.018 * softstep(0.45, -0.75, d[2]),
            flow=lambda p, d, n, s=side: (-0.42, s * 0.32, -0.50),
            flare=0.05, jitter=0.07, radius=(0.0034, 0.0058), bend=(0.0, 0.0, -0.030),
            curl=0.026, lift=0.24, dark=0.90, clump_f=30.0, sway=0.40, droop=0.012,
        )
        scatter_fur(
            bfur, random.Random(120 + side), hc, hs, 1500, hcoat, keep=hkeep,
            length=lambda p, d, n: 0.062 + 0.042 * softstep(0.45, -0.75, d[2]),
            flow=lambda p, d, n, s=side: (-0.42, s * 0.32, -0.50),
            flare=0.055, jitter=0.06, radius=(0.0030, 0.0058), bend=(0.0, 0.0, -0.050),
            curl=0.042, lift=0.30, dark=0.86, clump_f=24.0, sway=0.46, droop=0.020,
        )
    bfur.emit(col, "BodyFur", fur, parent=body)

    # ---- the Persian ruff: a big ivory bib under the chin and around the chest
    neck = empty(col, "Neck", (0.26, 0, 0.26), body)
    parts["neck"] = neck
    bib_c = (0.085, 0.0, -0.040)
    bib_r = (0.185, 0.315, 0.225)
    bib = sphere(col, "RuffBib", bib_c, 1.0, scale=bib_r, segs=40, rings=26, material=fur)
    attach(bib, neck)
    fluff(bib, 0.016, 0.10)
    paint_part(bib, _shade(ruff_coat, 0.86), scale=bib_r)

    rfur = Fur(random.Random(201))
    ruff_keep = lambda d: not (d[2] > 0.45 and d[0] < 0.55) and not (d[0] < -0.60 and d[2] > 0.15)
    ruff_coat_n = lambda p, n: ruff_coat((p[0] - bib_c[0], p[1] - bib_c[1], p[2] - bib_c[2]), n)
    ruff_len = lambda p, d, n: 0.064 + 0.052 * softstep(0.35, -0.70, d[2]) + 0.022 * softstep(0.0, 0.75, d[0])
    ruff_flow = lambda p, d, n: (0.08, 0.24 * d[1], -0.56)
    scatter_fur(rfur, random.Random(202), bib_c, bib_r, 3200, ruff_coat_n, keep=ruff_keep,
                length=lambda p, d, n: ruff_len(p, d, n) * 0.62, flow=ruff_flow, flare=0.045, jitter=0.06,
                radius=(0.0036, 0.0062), bend=(0.006, 0.0, -0.032), curl=0.026, lift=0.22, dark=0.90,
                clump_f=32.0, sway=0.38, droop=0.014)
    scatter_fur(rfur, random.Random(203), bib_c, bib_r, 5800, ruff_coat_n, keep=ruff_keep,
                length=ruff_len, flow=lambda p, d, n: (0.08, 0.26 * d[1], -0.60), flare=0.05, jitter=0.055,
                radius=(0.0030, 0.0058), bend=(0.008, 0.0, -0.064), curl=0.044, lift=0.28, dark=0.86,
                clump_f=25.0, sway=0.44, droop=0.024)
    rfur.emit(col, "RuffFur", fur, parent=neck)

    # ---- head, sunk into the ruff
    head = empty(col, "Head", (0.08, 0, 0.16), neck)
    parts["head"] = head
    skull = sphere(col, "Skull", (0, 0, 0), 0.30, scale=SKULL_S, segs=44, rings=28, material=fur)
    attach(skull, head)
    fluff(skull, 0.004, 0.06)
    paint_part(skull, _shade(head_coat, 0.78), scale=SKULL_S)
    parts["skull"] = skull

    # puffy cream cheeks
    cheek_c = (0.045, 0.155, -0.088)
    cheek_s = (0.75, 1.20, 0.90)
    cheek_r = (0.15 * cheek_s[0], 0.15 * cheek_s[1], 0.15 * cheek_s[2])
    for side in (-1, 1):
        c = (cheek_c[0], side * cheek_c[1], cheek_c[2])
        ch = sphere(col, f"Cheek{side}", c, 0.15, scale=cheek_s, segs=36, rings=24, material=fur)
        attach(ch, head)
        fluff(ch, 0.010, 0.08)
        paint_part(ch, _shade(head_coat, 0.82), scale=cheek_s, loc=c)
        parts[f"cheek{side}"] = ch

    # cream muzzle, whisker pads, chin
    muz_c = (0.198, 0.0, -0.064)
    muz_s = (0.62, 1.15, 0.72)
    muz = sphere(col, "Muzzle", muz_c, 0.080, scale=muz_s, segs=32, rings=20, material=fur)
    attach(muz, head)
    paint_part(muz, _shade(muzzle_coat, 0.80), scale=muz_s, loc=muz_c)
    for side in (-1, 1):
        pad_c = (0.230, side * 0.042, -0.076)
        pad = sphere(col, f"WhiskerPad{side}", pad_c, 0.040, scale=(0.66, 1.0, 0.80), segs=24, rings=16, material=fur)
        attach(pad, head)
        paint_part(pad, _shade(muzzle_coat, 0.82), scale=(0.66, 1.0, 0.80), loc=pad_c)
    chin_c = (0.206, 0.0, -0.114)
    chin = sphere(col, "Chin", chin_c, 0.036, scale=(0.85, 1.0, 0.75), segs=20, rings=14, material=fur)
    attach(chin, head)
    paint_part(chin, _shade(muzzle_coat, 0.78), scale=(0.85, 1.0, 0.75), loc=chin_c)

    nose = cone(col, "Nose", (0.236, 0, -0.028), 0.020, 0.0, 0.024, rot=(0, math.pi / 2, 0), material=nose_m, verts=20)
    nose.scale = (1.0, 1.20, 0.85)
    attach(nose, head)
    mouth = sphere(col, "Mouth", (MOUTH_X, 0, MOUTH_Z), 0.010, scale=(0.32, 1.6, 0.50), material=mouth_m, segs=20, rings=12)
    attach(mouth, head)
    parts["mouth"] = mouth

    # eyes - big round sky-blue eyes, round pupils, twin glints, seal lids
    lid_open_z, lid_open_k = lid_pose(1.0)
    for side in (-1, 1):
        eye = sphere(col, f"Eye{side}", (EYE_X, side * EYE_Y, EYE_Z), EYE_R, scale=EYE_SCALE,
                     segs=48, rings=30, material=eye_m)
        attach(eye, head)
        paint(eye, eye_coat)
        parts[f"eye{side}"] = eye

        px = _eye_surface_x(0.0, 0.0) - 0.004
        pupil = sphere(col, f"Pupil{side}", (px, side * EYE_Y, EYE_Z), PUPIL_R,
                       scale=(0.30, 0.68, 0.68), material=eye_dark, segs=28, rings=18)
        attach(pupil, head)
        parts[f"pupil{side}"] = pupil

        dy, dz = -side * 0.028, 0.042
        g = sphere(col, f"Glint{side}", (_eye_surface_x(dy, dz) + 0.004, side * EYE_Y + dy, EYE_Z + dz),
                   0.0150, scale=(0.5, 1.0, 1.0), material=glint, segs=16, rings=10)
        attach(g, head)
        dy, dz = side * 0.030, -0.034
        gb = sphere(col, f"GlintB{side}", (_eye_surface_x(dy, dz) + 0.002, side * EYE_Y + dy, EYE_Z + dz),
                    0.0070, scale=(0.6, 1.0, 1.0), material=glint, segs=12, rings=8)
        attach(gb, head)

        lid = sphere(col, f"Lid{side}", (EYE_X, side * EYE_Y, lid_open_z), LID_R,
                     scale=(LID_SCALE[0] * lid_open_k, LID_SCALE[1] * lid_open_k, LID_SCALE[2] * lid_open_k),
                     segs=36, rings=22, material=fur)
        attach(lid, head)
        paint(lid, lid_coat)
        lid.hide_render = lid_open_k < 1.0
        parts[f"lid{side}"] = lid

    # ---- head fur: velvet mask, shaggy cheeks, chin tufts and whiskers
    hfur = Fur(random.Random(303))

    def skull_keep(d):
        p = (d[0] * HEAD_A, d[1] * HEAD_B, d[2] * HEAD_C)
        return not (p[0] > 0.02 and near_eye(p, 0.086))

    def skull_len(p, d, n):
        if d[0] > 0.25:
            return 0.022 + 0.014 * softstep(0.30, 0.66, abs(d[1])) + 0.010 * softstep(0.5, 0.9, d[2])
        return 0.050 + 0.050 * softstep(0.5, -0.4, d[2])

    def skull_flow(p, d, n):
        if d[0] > 0.25:
            return (-0.10, 0.28 * d[1], -0.36)
        return (-0.36, 0.20 * d[1], -0.12 + 0.18 * d[2])

    scatter_fur(hfur, random.Random(304), (0, 0, 0), (HEAD_A, HEAD_B, HEAD_C), 2600, head_coat,
                keep=skull_keep, length=skull_len, flow=skull_flow, flare=0.045, jitter=0.05,
                radius=(0.0026, 0.0048), bend=(0.0, 0.0, -0.024), curl=0.024,
                lift=0.28, dark=0.86, clump_f=34.0, sway=0.42, droop=0.012)

    # dense velvet fuzz across the face and forehead so the mask is never bare
    def face_keep(d, pad=0.080):
        p = (d[0] * HEAD_A, d[1] * HEAD_B, d[2] * HEAD_C)
        return d[0] > 0.08 and not near_eye(p, pad)

    scatter_fur(hfur, random.Random(305), (0, 0, 0), (HEAD_A, HEAD_B, HEAD_C), 3200, head_coat,
                keep=face_keep, length=(0.014, 0.030),
                flow=lambda p, d, n: (0.02, 0.42 * d[1], -0.58), flare=0.045, jitter=0.05,
                radius=(0.0018, 0.0032), bend=(0.0, 0.0, -0.008), curl=0.012,
                lift=0.24, dark=0.86, clump_f=40.0, sway=0.36, droop=0.006)

    for side in (-1, 1):
        c = (cheek_c[0], side * cheek_c[1], cheek_c[2])

        def cheek_keep(d, s=side, cc=c):
            p = (cc[0] + d[0] * cheek_r[0], cc[1] + d[1] * cheek_r[1], cc[2] + d[2] * cheek_r[2])
            if p[0] > 0.02 and near_eye(p, 0.070):
                return False
            return d[0] > -0.45 and d[2] < 0.72 and d[1] * s > -0.35

        scatter_fur(
            hfur, random.Random(310 + side), c, cheek_r, 2800, head_coat, keep=cheek_keep,
            length=lambda p, d, n, s=side: 0.048 + 0.052 * softstep(0.10, 0.95, d[1] * s) + 0.036 * softstep(0.25, -0.65, d[2]),
            flow=lambda p, d, n, s=side: (0.20, s * 0.52, -0.82),
            flare=0.05, jitter=0.055, radius=(0.0030, 0.0056), bend=(0.010, side * 0.010, -0.050),
            curl=0.038, lift=0.31, dark=0.85, clump_f=24.0, sway=0.44, droop=0.022,
        )
        pc = (0.230, side * 0.042, -0.076)
        scatter_fur(
            hfur, random.Random(320 + side), pc, (0.0264, 0.040, 0.032), 60, muzzle_coat,
            keep=lambda d: d[0] > -0.2,
            length=(0.012, 0.024), flow=lambda p, d, n, s=side: (0.20, s * 0.55, -0.40),
            flare=0.06, jitter=0.05, radius=(0.0016, 0.0028), bend=(0.0, 0.0, -0.010),
            curl=0.014, lift=0.28, dark=0.86, clump_f=40.0, sway=0.30, droop=0.005,
        )

    # velvet fuzz over the muzzle and nose bridge
    scatter_fur(
        hfur, random.Random(325), muz_c, (muz_s[0] * 0.08, muz_s[1] * 0.08, muz_s[2] * 0.08), 240, muzzle_coat,
        keep=lambda d: d[0] > -0.1 and d[2] > -0.35,
        length=(0.008, 0.018), flow=lambda p, d, n: (0.10, 0.45 * d[1], -0.55),
        flare=0.06, jitter=0.05, radius=(0.0014, 0.0026), bend=(0.0, 0.0, -0.006),
        curl=0.010, lift=0.28, dark=0.86, clump_f=44.0, sway=0.28, droop=0.004,
    )

    scatter_fur(
        hfur, random.Random(330), chin_c, (0.032, 0.036, 0.027), 80, muzzle_coat,
        keep=lambda d: d[2] < 0.55,
        length=(0.022, 0.044), flow=lambda p, d, n: (0.15, 0.10 * d[1], -0.75),
        flare=0.07, jitter=0.06, radius=(0.0018, 0.0032), bend=(0.0, 0.0, -0.014),
        curl=0.020, lift=0.30, dark=0.82, clump_f=36.0, sway=0.36, droop=0.010,
    )

    # whiskers (long white tapered strands)
    for side in (-1, 1):
        for i in range(4):
            base = (0.236, side * (0.054 + 0.009 * i), -0.060 - 0.012 * i)
            d = (0.32, side * 1.0, (i - 1.5) * 0.09)
            L = 0.240 + 0.020 * i - 0.012 * abs(i - 1.5)
            hfur.strand(base, d, L, WHISKER, WHISKER, r0=0.0020, r1=0.0003,
                        bend=(0.02, side * 0.015, -0.060), sides=4, twist=0.0)
        for i in range(2):
            base = (0.120, side * (0.108 + 0.012 * i), 0.100 + 0.010 * i)
            d = (0.20, side * 0.90, 0.42 - 0.14 * i)
            L = 0.095 - 0.018 * i
            hfur.strand(base, d, L, WHISKER, WHISKER, r0=0.0014, r1=0.0003,
                        bend=(0.01, side * 0.015, -0.02), sides=4, twist=0.0)
    hfur.emit(col, "HeadFur", fur, parent=head)

    # ---- ears: soft dark seal triangles, dusty-rose inner ear, plush ear fur
    from mathutils import Euler as _Euler
    from mathutils import Vector as _Vec
    for side in (-1, 1):
        ear = empty(col, f"Ear{side}", (0.02, side * 0.185, 0.180), head)
        parts[f"ear{side}"] = ear
        erot = (side * -0.26, -0.08, 0.0)
        R = _Euler(erot).to_matrix()
        ec = (0.0, 0.0, 0.088)
        OR, OD, OSX = 0.098, 0.172, 0.80
        outer = cone(col, f"EarOuter{side}", ec, OR, 0.0, OD, rot=erot, material=fur, verts=24)
        outer.scale = (OSX, 1.0, 1.0)
        attach(outer, ear)
        paint(outer, ear_coat)
        # pink inner ear: a small cone whose front face sits just proud of the outer cone's front slant
        inner = cone(col, f"EarInner{side}", (0.036, 0.0, 0.063), 0.040, 0.004, 0.090, rot=erot, material=fur, verts=18)
        attach(inner, ear)
        paint(inner, ear_inner_coat)

        efr = Fur(random.Random(340 + side))
        er = random.Random(342 + side)

        def ear_pt(v, R=R, ec=ec):
            w = R @ _Vec(v)
            return (ec[0] + w.x, ec[1] + w.y, ec[2] + w.z)

        def ear_dir(v, R=R):
            w = R @ _Vec(v)
            return (w.x, w.y, w.z)

        # cream tufts lying up the pink inner ear toward the tip
        for _ in range(30):
            zl = er.uniform(0.030, 0.084)
            t = max(0.0, min(1.0, (zl - 0.018) / 0.090))
            r = 0.040 * (1.0 - t)
            y = er.uniform(-0.75, 0.75) * r
            x = 0.036 + math.sqrt(max(0.0, r * r - y * y))
            base = ear_pt((x + 0.001, y, zl - 0.088))
            d = ear_dir((-0.40 + er.uniform(-0.08, 0.08), er.uniform(-0.12, 0.12), 1.0))
            L = er.uniform(0.014, 0.024)
            croot, ctip = strand_cols(CREAM_SHADE, er, lift=0.28, dark=0.88)
            efr.strand(base, d, L, croot, ctip, r0=er.uniform(0.0010, 0.0018), r1=0.0004,
                       bend=ear_dir((0.012, 0.0, 0.006)), sides=3, twist=er.uniform(0, 6.283))
        # dense short seal velvet all over the outer ear, hugging the cone up to the tip
        for _ in range(700):
            ang = er.uniform(0.0, 2.0 * math.pi)
            zl = er.uniform(-0.090, 0.070)
            ca, sa = math.cos(ang), math.sin(ang)
            t = max(0.0, min(1.0, (zl + OD * 0.5) / OD))
            r = OR * (1.0 - t)
            b = er.uniform(-0.10, 0.10)
            # cone surface tangent (up the slant) + a little outward normal lift
            tx, ty = -0.456 * ca + b * sa, -0.570 * sa - b * ca
            nx, ny, nz = 1.25 * ca, sa, 0.57
            nl = math.sqrt(nx * nx + ny * ny + nz * nz) or 1.0
            nx, ny, nz = nx / nl, ny / nl, nz / nl
            lift_k = 0.20 + 0.22 * max(0.0, -t)   # the base flares a little like a plush ear rim
            d = ear_dir((tx + lift_k * nx, ty + lift_k * ny, 1.0 + lift_k * nz))
            base = ear_pt((OSX * (r + 0.0012) * ca, (r + 0.0012) * sa, zl))
            L = er.uniform(0.012, 0.022) * (1.25 if zl < -0.045 else 1.0)
            croot, ctip = strand_cols(ear_coat((0.0, 0.0, zl)), er, lift=0.26, dark=0.86)
            bd = ear_dir((-0.008 * ca + er.uniform(-0.008, 0.008),
                          -0.008 * sa + er.uniform(-0.008, 0.008), 0.004))
            efr.strand(base, d, L, croot, ctip, r0=er.uniform(0.0014, 0.0028), r1=0.0005,
                       bend=bd, sides=3, twist=er.uniform(0, 6.283))
        efr.emit(col, f"EarFur{side}", fur, parent=ear)

    # ---- legs: cream/fawn tops fading to seal mitten paws with three toes
    parts["legs"] = {}
    for name, (lx, ly) in {"FL": (0.30, 0.19), "FR": (0.30, -0.19), "BL": (-0.28, 0.19), "BR": (-0.28, -0.19)}.items():
        hip = empty(col, f"Leg{name}", (lx, ly, 0.26), root)
        parts["legs"][name] = hip
        leg = capsule(col, f"LegMesh{name}", (0, 0, -0.12), 0.088, 0.17, axis="Z", material=fur)
        fluff(leg, 0.010, 0.06)
        attach(leg, hip)
        paint_part(leg, _shade(leg_coat, 0.78), scale=(1.0, 1.0, 1.0), loc=(0.0, 0.0, -0.12))

        paw_c = (0.06, 0.0, -0.23)
        paw_s = (1.30, 0.95, 0.60)
        paw_r = (0.095 * paw_s[0], 0.095 * paw_s[1], 0.095 * paw_s[2])
        paw = sphere(col, f"Paw{name}", paw_c, 0.095, scale=paw_s, segs=28, rings=18, material=fur)
        attach(paw, hip)
        paint_part(paw, _shade(paw_coat, 0.78), scale=paw_s, loc=paw_c)
        for k in (-1, 0, 1):
            tc = (0.150, k * 0.050, -0.240)
            ts = (1.05, 0.82, 0.74)
            toe = sphere(col, f"Toe{name}{k + 1}", tc, 0.033, scale=ts, segs=18, rings=12, material=fur)
            attach(toe, hip)
            paint_part(toe, _shade(paw_coat, 0.78), scale=ts, loc=tc)

        lfr = Fur(random.Random(350 + len(name) * 7 + len(name)))
        lr = random.Random(352 + len(name) * 7 + sum(ord(ch) for ch in name))
        def leg_r(z):
            # capsule radius at height z: cylinder wall, then the rounded hip cap
            if z > -0.035:
                return math.sqrt(max(0.0, 0.088 * 0.088 - (z + 0.035) ** 2))
            return 0.088

        # short underfur hugging the leg
        for _ in range(420):
            a = lr.uniform(0.0, 2.0 * math.pi)
            z = lr.uniform(-0.24, 0.050)
            ca, sa = math.cos(a), math.sin(a)
            r0z = leg_r(z)
            p = (r0z * ca, r0z * sa, z)
            c = leg_coat(p)
            L = lr.uniform(0.024, 0.038)
            croot, ctip = strand_cols(c, lr, lift=0.22, dark=0.90)
            lfr.strand((p[0] - ca * 0.004, p[1] - sa * 0.004, p[2]), (ca * 0.14, sa * 0.14, -0.92), L + 0.005, croot, ctip,
                       r0=lr.uniform(0.0036, 0.0062), r1=0.0012, bend=(-ca * 0.008, -sa * 0.008, -0.010),
                       sides=3, twist=lr.uniform(0, 6.283))
        # long soft locks brushed down the leg in clumps
        for _ in range(620):
            a = lr.uniform(0.0, 2.0 * math.pi)
            z = lr.uniform(-0.26, 0.050)
            ca, sa = math.cos(a), math.sin(a)
            r0z = leg_r(z) + 0.001
            p = (r0z * ca, r0z * sa, z)
            c = leg_coat(p)
            sw = _clump(p, 34.0)
            swc = max(-1.0, min(1.0, sw))
            d = (ca * 0.14 + (-sa) * 0.24 * swc, sa * 0.14 + ca * 0.24 * swc, -0.92 + lr.uniform(-0.06, 0.06))
            L = lr.uniform(0.038, 0.066) * (0.86 + 0.24 * (0.5 + 0.5 * swc))
            croot, ctip = strand_cols(c, lr, lift=0.28, dark=0.86)
            lfr.strand((p[0] - ca * 0.004, p[1] - sa * 0.004, p[2]), d, L + 0.005, croot, ctip,
                       r0=lr.uniform(0.0028, 0.0054), r1=0.0010,
                       bend=(-sa * 0.020 * swc - ca * 0.010, ca * 0.020 * swc - sa * 0.010, -0.020),
                       sides=3, twist=lr.uniform(0, 6.283))
        # hip tuft over the rounded top of the leg so its dome is never bare
        for _ in range(180):
            zz = lr.uniform(0.02, 1.0)
            aa = lr.uniform(0.0, 2.0 * math.pi)
            rr = math.sqrt(max(0.0, 1.0 - zz * zz))
            dv = (rr * math.cos(aa), rr * math.sin(aa), zz)
            nv = (dv[0], dv[1], dv[2])
            p = (0.088 * dv[0], 0.088 * dv[1], -0.035 + 0.088 * dv[2])
            c = leg_coat(p)
            sw = _clump(p, 34.0)
            swc = max(-1.0, min(1.0, sw))
            d = (dv[0] * 0.45 - dv[1] * 0.22 * swc, dv[1] * 0.45 + dv[0] * 0.22 * swc, -0.72 + lr.uniform(-0.08, 0.08))
            L = lr.uniform(0.040, 0.062) * (0.88 + 0.22 * (0.5 + 0.5 * swc))
            croot, ctip = strand_cols(c, lr, lift=0.28, dark=0.86)
            lfr.strand((p[0] - nv[0] * 0.004, p[1] - nv[1] * 0.004, p[2] - nv[2] * 0.004), d, L + 0.004,
                       croot, ctip, r0=lr.uniform(0.0030, 0.0055), r1=0.0010,
                       bend=(dv[0] * 0.010 - dv[1] * 0.014 * swc, dv[1] * 0.010 + dv[0] * 0.014 * swc, -0.018),
                       sides=3, twist=lr.uniform(0, 6.283))
        # velvet fuzz over the dark mitten paw
        made = 0
        while made < 220:
            zz = lr.uniform(-0.15, 1.0)
            aa = lr.uniform(0.0, 2.0 * math.pi)
            rr = math.sqrt(max(0.0, 1.0 - zz * zz))
            dv = (rr * math.cos(aa), rr * math.sin(aa), zz)
            nv = (dv[0] / paw_r[0], dv[1] / paw_r[1], dv[2] / paw_r[2])
            nl = math.sqrt(nv[0] ** 2 + nv[1] ** 2 + nv[2] ** 2) or 1.0
            nv = (nv[0] / nl, nv[1] / nl, nv[2] / nl)
            p = (paw_c[0] + dv[0] * paw_r[0], paw_c[1] + dv[1] * paw_r[1], paw_c[2] + dv[2] * paw_r[2])
            c = paw_coat(p)
            swp = _clump(p, 42.0)
            croot, ctip = strand_cols(c, lr, lift=0.24, dark=0.86)
            fx, fy, fz = 0.65, 0.18 * dv[1] - 0.25 * swp, -0.30
            fn = fx * nv[0] + fy * nv[1] + fz * nv[2]
            tx, ty, tz = fx - nv[0] * fn, fy - nv[1] * fn, fz - nv[2] * fn
            tl = math.sqrt(tx * tx + ty * ty + tz * tz) or 1.0
            d = (nv[0] * 0.15 + tx / tl, nv[1] * 0.15 + ty / tl, nv[2] * 0.15 + tz / tl)
            L = lr.uniform(0.014, 0.028)
            lfr.strand((p[0] - nv[0] * 0.003, p[1] - nv[1] * 0.003, p[2] - nv[2] * 0.003), d, L + 0.003,
                       croot, ctip, r0=lr.uniform(0.0022, 0.0040), r1=0.0008,
                       bend=(-nv[0] * 0.012, -nv[1] * 0.012, -0.010), sides=3, twist=lr.uniform(0, 6.283))
            made += 1
        # soft fuzz on the toes too
        for k in (-1, 0, 1):
            tc = (0.150, k * 0.050, -0.240)
            ts = (1.05, 0.82, 0.74)
            tr = (0.033 * ts[0], 0.033 * ts[1], 0.033 * ts[2])
            made = 0
            while made < 36:
                zz = lr.uniform(-0.10, 1.0)
                aa = lr.uniform(0.0, 2.0 * math.pi)
                rr = math.sqrt(max(0.0, 1.0 - zz * zz))
                dv = (rr * math.cos(aa), rr * math.sin(aa), zz)
                nv = (dv[0] / tr[0], dv[1] / tr[1], dv[2] / tr[2])
                nl = math.sqrt(nv[0] ** 2 + nv[1] ** 2 + nv[2] ** 2) or 1.0
                nv = (nv[0] / nl, nv[1] / nl, nv[2] / nl)
                p = (tc[0] + dv[0] * tr[0], tc[1] + dv[1] * tr[1], tc[2] + dv[2] * tr[2])
                c = paw_coat(p)
                croot, ctip = strand_cols(c, lr, lift=0.24, dark=0.86)
                L = lr.uniform(0.010, 0.020)
                lfr.strand((p[0] - nv[0] * 0.002, p[1] - nv[1] * 0.002, p[2] - nv[2] * 0.002),
                           (nv[0] * 0.22 + 0.66, nv[1] * 0.22 + 0.12 * dv[1], nv[2] * 0.22 - 0.35),
                           L + 0.002, croot, ctip, r0=lr.uniform(0.0016, 0.0028), r1=0.0006,
                           bend=(-nv[0] * 0.006, -nv[1] * 0.006, -0.006), sides=3, twist=lr.uniform(0, 6.283))
                made += 1
        lfr.emit(col, f"LegFur{name}", fur, parent=hip)

    # ---- tail: a chain of joints carrying a big dark fluffy plume
    tail_joints = []
    prev = empty(col, "Tail0", (-0.40, 0, 0.02), body)
    tail_joints.append(prev)
    tb_r = 0.115
    tb_s = (1.55, 1.0, 1.0)
    tbase = sphere(col, "TailBase", (0, 0, 0), tb_r, scale=tb_s, segs=28, rings=18, material=fur)
    attach(tbase, prev)
    fluff(tbase, 0.010, 0.09)
    paint_part(tbase, _shade(lambda p, n: tail_coat(p, 0.05), 0.78), scale=tb_s)
    t0f = Fur(random.Random(405))
    tb_r3 = (tb_r * tb_s[0], tb_r * tb_s[1], tb_r * tb_s[2])
    tb_coat = lambda p, n: tail_coat(p, 0.0)
    scatter_fur(
        t0f, random.Random(406), (0, 0, 0), tb_r3, 220, tb_coat, keep=lambda d: d[0] < 0.82,
        length=(0.040, 0.064), flow=lambda p, d, n: (-0.55, 0.14 * d[1], 0.02),
        flare=0.06, jitter=0.06, radius=(0.0034, 0.0058), bend=(0.0, 0.0, -0.030),
        curl=0.028, lift=0.24, dark=0.88, clump_f=30.0, sway=0.40, droop=0.012,
        target=mixc(SEAL_LIGHT, FAWN, 0.45),
    )
    scatter_fur(
        t0f, random.Random(407), (0, 0, 0), tb_r3, 300, tb_coat, keep=lambda d: d[0] < 0.82,
        length=(0.070, 0.110), flow=lambda p, d, n: (-0.55, 0.16 * d[1], 0.03),
        flare=0.07, jitter=0.06, radius=(0.0028, 0.0052), bend=(0.0, 0.0, -0.050),
        curl=0.044, lift=0.30, dark=0.82, clump_f=24.0, sway=0.46, droop=0.014,
        target=mixc(SEAL_LIGHT, FAWN, 0.45),
    )
    t0f.emit(col, "TailFur0", fur, parent=prev)
    for i in range(1, 6):
        nxt = empty(col, f"Tail{i}", (-0.15, 0, 0.04), prev)
        tail_joints.append(nxt)
        rr = 0.122 - 0.0065 * i
        s = (1.50, 1.10, 1.10)
        radii = (rr * s[0], rr * s[1], rr * s[2])
        seg = sphere(col, f"TailSeg{i}", (0, 0, 0), rr, scale=s, segs=32, rings=20, material=fur)
        attach(seg, nxt)
        fluff(seg, 0.012, 0.09)
        kk = ((i - 1) / 4.0) ** 1.1
        paint_part(seg, _shade(lambda p, n, k=kk: tail_coat(p, k), 0.84), scale=s)
        tf = Fur(random.Random(410 + i))
        tf_keep = lambda d: d[0] < 0.86
        tf_coat = lambda p, n, k=kk: tail_coat(p, k)
        scatter_fur(
            tf, random.Random(420 + i), (0, 0, 0), radii, 280, tf_coat, keep=tf_keep,
            length=(0.034, 0.056), flow=lambda p, d, n: (-0.55, 0.14 * d[1], 0.02),
            flare=0.06, jitter=0.06, radius=(0.0030, 0.0052), bend=(0.0, 0.0, -0.028),
            curl=0.026, lift=0.24, dark=0.90, clump_f=30.0, sway=0.40, droop=0.012,
            target=mixc(SEAL_LIGHT, FAWN, 0.40),
        )
        scatter_fur(
            tf, random.Random(430 + i), (0, 0, 0), radii, 520, tf_coat, keep=tf_keep,
            length=(0.072, 0.120), flow=lambda p, d, n: (-0.55, 0.16 * d[1], 0.03),
            flare=0.07, jitter=0.06, radius=(0.0024, 0.0048), bend=(0.0, 0.0, -0.050),
            curl=0.046, lift=0.30, dark=0.86, clump_f=24.0, sway=0.46, droop=0.014,
            target=mixc(SEAL_LIGHT, FAWN, 0.40),
        )
        tf.emit(col, f"TailFur{i}", fur, parent=nxt)
        prev = nxt
    tip_s = (1.45, 1.15, 1.15)
    tip_c = (-0.15, 0.0, 0.04)
    tip = sphere(col, "TailTip", tip_c, 0.058, scale=tip_s, segs=24, rings=16, material=fur)
    attach(tip, tail_joints[-1])
    fluff(tip, 0.010, 0.08)
    paint_part(tip, _shade(lambda p, n: tail_coat(p, 1.0), 0.84), scale=tip_s, loc=tip_c)
    tfr = Fur(random.Random(431))
    tip_r = (0.058 * tip_s[0], 0.058 * tip_s[1], 0.058 * tip_s[2])
    tip_coat = lambda p, n: tail_coat(p, 1.0)
    scatter_fur(
        tfr, random.Random(432), tip_c, tip_r, 160, tip_coat, keep=lambda d: d[0] < 0.8,
        length=(0.032, 0.050), flow=lambda p, d, n: (-0.55, 0.12 * d[1], 0.0),
        flare=0.06, jitter=0.06, radius=(0.0028, 0.0048), bend=(0.0, 0.0, -0.026),
        curl=0.024, lift=0.24, dark=0.90, clump_f=30.0, sway=0.40, droop=0.010,
        target=mixc(SEAL_LIGHT, FAWN, 0.40),
    )
    scatter_fur(
        tfr, random.Random(433), tip_c, tip_r, 400, tip_coat, keep=lambda d: d[0] < 0.8,
        length=(0.068, 0.115), flow=lambda p, d, n: (-0.55, 0.14 * d[1], 0.0),
        flare=0.07, jitter=0.06, radius=(0.0022, 0.0044), bend=(0.0, 0.0, -0.046),
        curl=0.044, lift=0.30, dark=0.86, clump_f=24.0, sway=0.46, droop=0.012,
        target=SEAL_LIGHT,
    )
    tfr.emit(col, "TailTipFur", fur, parent=tail_joints[-1])
    parts["tail"] = tail_joints
    for i, j in enumerate(tail_joints):
        j.rotation_euler = (0, -0.5 if i else -0.9, 0)

    if scale != 1.0:
        root.scale = (scale, scale, scale)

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
    # quick look: a neutral studio still and a face close-up
    bpy.ops.wm.read_factory_settings(use_empty=True)
    col = _collection("Stage")
    cat = build(col)
    add_ground(col, mat("Ground", _lin((0.52, 0.52, 0.55)), rough=0.9))
    add_light(col, "AREA", (3.2, -3.0, 4.0), 500, (1.0, 0.95, 0.9), 4.0)
    add_light(col, "AREA", (-3.0, 2.0, 3.2), 220, (0.82, 0.86, 1.0), 3.0, "Fill")
    add_light(col, "AREA", (2.5, 3.5, 2.2), 180, (1.0, 0.92, 0.82), 2.5, "Rim")
    cam = add_camera(col, (3.1, -2.7, 1.35), (0.0, 0.0, 0.70), 58, "StudioCam")
    face = add_camera(col, (1.75, -0.75, 1.02), (0.42, 0.0, 0.90), 85, "FaceCam")
    sc = setup_render((900, 900), 24, "//cat_test.png")
    sc.camera = cam
    bpy.ops.render.render(write_still=True)
    sc.camera = face
    sc.render.filepath = "//cat_face.png"
    bpy.ops.render.render(write_still=True)
