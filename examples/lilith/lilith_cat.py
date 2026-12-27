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


CREAM_LIGHT = _lin((0.99, 0.93, 0.81))
CREAM = _lin((0.94, 0.84, 0.69))
CREAM_SHADE = _lin((0.82, 0.69, 0.54))
FAWN = _lin((0.72, 0.58, 0.42))
FAWN_DARK = _lin((0.51, 0.40, 0.29))
SEAL = _lin((0.25, 0.19, 0.17))
SEAL_DEEP = _lin((0.14, 0.11, 0.10))
SEAL_LIGHT = _lin((0.37, 0.30, 0.26))
EAR_PINK = _lin((0.44, 0.30, 0.31))
NOSE_MAUVE = _lin((0.28, 0.18, 0.19))
MOUTH_DARK = _lin((0.22, 0.09, 0.11))
IRIS_LIGHT = _lin((0.66, 0.84, 0.99))
IRIS = _lin((0.40, 0.66, 0.95))
IRIS_RIM = _lin((0.20, 0.40, 0.75))
EYE_BLUE = IRIS
EYE_GLOW = _lin((0.30, 0.56, 0.96))
EYE_DARK = _lin((0.035, 0.035, 0.05))
WHITE = (1.0, 1.0, 1.0)
WHISKER = _lin((0.97, 0.95, 0.90))

# ---- eye rig (head-local): big round sky-blue eyes, lids that open wide
EYE_X, EYE_Y, EYE_Z = 0.158, 0.130, 0.022
EYE_R = 0.100
EYE_SCALE = (0.58, 1.0, 1.0)
PUPIL_R = 0.052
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
    bsdf.inputs["Roughness"].default_value = 0.96
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = 0.04
    if "Sheen Weight" in bsdf.inputs:
        bsdf.inputs["Sheen Weight"].default_value = 0.55
    if "Sheen Roughness" in bsdf.inputs:
        bsdf.inputs["Sheen Roughness"].default_value = 0.55
    if "Sheen Tint" in bsdf.inputs:
        bsdf.inputs["Sheen Tint"].default_value = (1.0, 0.93, 0.82, 1.0)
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
        rings = ((0.0, 1.0), (0.46, 0.84), (0.82, 0.46))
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


def strand_cols(c, rng, lift: float = 0.32, dark: float = 0.90, target=None):
    """Root (in shadow) and tip (catching light) colours for a strand.

    Low contrast on purpose: a strand should blend into the coat, not glint
    like a needle.
    """
    lum = 0.3 * (c[0] + c[1] + c[2])
    j = rng.uniform(0.94, 1.05)
    root = tuple(min(1.0, x * dark * j) for x in c)
    tgt = target if target is not None else (CREAM_LIGHT if lum > 0.12 else SEAL_LIGHT)
    k = lift * rng.uniform(0.7, 1.15)
    tip = tuple(min(1.0, x + (y - x) * k) for x, y in zip(root, tgt))
    return root, tip


def _clump(p, f=15.0):
    """Low-frequency shared sway so neighbouring hairs lock into soft clumps."""
    x, y, z = p
    return (math.sin(x * f + 1.3) * math.sin(y * f * 1.13 + 2.1)
            + 0.6 * math.sin(z * f * 0.91 + y * f * 0.7))


def scatter_fur(fur, rng, center, radii, count, coat, *, keep=None,
                length=(0.05, 0.09), flow=(0.0, 0.0, -0.5), flare=0.10,
                jitter=0.15, radius=(0.0018, 0.0036), bend=(0.0, 0.0, -0.05),
                curl=0.030, lift=0.32, dark=0.90, target=None, sides=3,
                embed=0.003):
    """Sprinkle soft, clumped strands over an ellipsoid surface.

    center/radii/coat are in the part's local space; flow and length may be
    constants or callables of (point, surface_dir, surface_normal). The flow
    is projected onto the surface so the coat lies flat like combed plush;
    `flare` lifts the roots a little, `jitter` scatters strands sideways and
    `curl` bends the tips sideways in shared locks.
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
        sw = _clump(p)
        sway = 0.34 * sw + rng.uniform(-jitter, jitter)
        dx = n[0] * flare + tx + sx * sway
        dy = n[1] * flare + ty + sy * sway
        dz = n[2] * flare + tz + sz * sway
        ln = math.sqrt(dx * dx + dy * dy + dz * dz) or 1.0
        if callable(length):
            L = length(p, d, n) * rng.uniform(0.86, 1.14)
        else:
            L = rng.uniform(length[0], length[1])
        L *= 0.84 + 0.30 * (0.5 + 0.5 * sw)
        r0 = rng.uniform(radius[0], radius[1])
        root, tip = strand_cols(c, rng, lift=lift, dark=dark, target=target)
        k = L / 0.14
        cw = curl * (0.60 * sw + rng.uniform(-0.70, 0.70))
        bx = bend[0] * k + sx * cw + rng.uniform(-0.005, 0.005)
        by = bend[1] * k + sy * cw + rng.uniform(-0.005, 0.005)
        bz = bend[2] * k + sz * cw + rng.uniform(-0.005, 0.005)
        base = (p[0] - n[0] * embed, p[1] - n[1] * embed, p[2] - n[2] * embed)
        fur.strand(base, (dx / ln, dy / ln, dz / ln), L + embed * 0.5, root, tip,
                   r0=r0, r1=r0 * 0.34 + 0.0003, bend=(bx, by, bz), sides=sides,
                   twist=rng.uniform(0.0, 6.2832))
        made += 1


# ------------------------------------------------------------------ the coats
SKULL_S = (0.62, 1.05, 0.88)
HEAD_A, HEAD_B, HEAD_C = 0.30 * SKULL_S[0], 0.30 * SKULL_S[1], 0.30 * SKULL_S[2]
BODY_R = (0.50, 0.34, 0.31)
HAUNCH_C = (-0.30, 0.17, -0.04)
HAUNCH_R = (0.273, 0.192, 0.239)


def head_coat(p, n=None):
    """Face, cheeks, skull fur and fur strands - head-local point p."""
    x, y, z = p
    ay = abs(y)
    ux = x / HEAD_A
    nz = _noise(p)
    front = softstep(-0.08, 0.42, ux)
    # base: ivory face, warm fawn crown and back of the head
    crown = softstep(0.05, 0.26, z) * 0.70 + softstep(0.06, -0.30, x) * 0.70
    base = mixc(CREAM_LIGHT, CREAM, 0.25 + 0.45 * nz)
    base = mixc(base, mixc(FAWN, FAWN_DARK, 0.35), _clamp(crown + 0.12 * (nz - 0.5)))
    base = mixc(base, FAWN_DARK, 0.40 * softstep(0.16, 0.30, z) * front)

    def blob(cy, cz, ry, rz):
        q = math.sqrt(((ay - cy) / ry) ** 2 + ((z - cz) / rz) ** 2)
        return 1.0 - softstep(0.66, 1.08, q)

    k = max(
        blob(0.125, 0.030, 0.135, 0.150),   # eye patches
        blob(0.200, 0.020, 0.055, 0.080),   # outer eye corners
        blob(0.000, 0.020, 0.075, 0.180),   # bridge between the eyes
        blob(0.000, 0.175, 0.100, 0.085),   # forehead peak between the eyes
        blob(0.000, -0.055, 0.052, 0.080),  # down to the nose
    )
    k = softstep(0.22, 0.86, k * front * (0.84 + 0.32 * nz))
    seal = mixc(SEAL, SEAL_DEEP, 0.30 + 0.40 * nz)
    return mixc(base, seal, k)


def body_coat(p, n=None):
    """Torso coat - body-local point p: ivory chest and belly, fawn back."""
    x, y, z = p
    ux, uy, uz = x / BODY_R[0], y / BODY_R[1], z / BODY_R[2]
    nz = _noise(p)
    back = softstep(-0.32, 0.85, 0.60 * uz - 0.48 * ux + 0.10 + 0.28 * (nz - 0.5))
    c = mixc(CREAM_LIGHT, CREAM, 0.30 + 0.45 * nz)
    c = mixc(c, FAWN, back * 0.95)
    c = mixc(c, FAWN_DARK, 0.45 * back * softstep(0.30, 1.0, uz))
    belly = softstep(0.0, -0.85, uz) * (0.4 + 0.3 * softstep(0.0, 0.6, ux))
    c = mixc(c, CREAM_SHADE, belly * 0.55)
    return c


def haunch_coat(p, n=None):
    """Haunch trousers - haunch-local point p."""
    z = p[2] / HAUNCH_R[2]
    nz = _noise(p)
    k = softstep(-0.55, 0.72, 0.66 * z + 0.12 * (nz - 0.5))
    c = mixc(CREAM, FAWN, k)
    c = mixc(c, FAWN_DARK, 0.40 * k * softstep(0.15, 1.0, z))
    return c


def ruff_coat(p, n=None):
    """Chest ruff - bib-local point p."""
    nz = _fluff_noise(p)
    c = mixc(CREAM, CREAM_LIGHT, 0.35 + 0.5 * nz)
    c = mixc(c, CREAM_SHADE, 0.30 * softstep(0.02, -0.85, p[2] / 0.17))
    return c


def muzzle_coat(p, n=None):
    nz = _noise(p)
    c = mixc(CREAM, CREAM_LIGHT, 0.45 + 0.40 * nz)
    c = mixc(c, CREAM_SHADE, 0.35 * softstep(-0.075, -0.128, p[2]))
    return c


def leg_coat(p, n=None):
    """Leg - hip-local point p: cream/fawn at the top fading to seal paws."""
    z = p[2]
    nz = _noise(p)
    top = mixc(CREAM, FAWN, 0.30 + 0.35 * nz)
    c = mixc(top, SEAL, softstep(-0.04, -0.25, z))
    c = mixc(c, SEAL_DEEP, 0.45 * softstep(-0.18, -0.29, z))
    return c


def paw_coat(p, n=None):
    nz = _noise(p)
    c = mixc(SEAL, SEAL_DEEP, 0.35 + 0.40 * nz)
    c = mixc(c, SEAL_LIGHT, 0.35 * softstep(-0.27, -0.20, p[2]))
    return c


def tail_coat(p, k):
    """Tail coat - joint-local point p; k = 0 at the rump, 1 at the dark tip."""
    c = mixc(FAWN, SEAL, 0.55 + 0.25 * k)
    c = mixc(c, SEAL_DEEP, k * 0.85)
    c = mixc(c, SEAL_LIGHT, 0.28 * (_noise(p) - 0.35))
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
    c = mixc(SEAL_LIGHT, SEAL, softstep(0.0, 0.40, v))
    c = mixc(c, SEAL_DEEP, 0.85 * softstep(0.35, 1.0, v))
    return mixc(c, SEAL_LIGHT, 0.22 * nz - 0.06)


def ear_inner_coat(co, n=None):
    v = _clamp((co[2] + 0.041) / 0.082)
    nz = _noise((co[0] * 8.0, co[1] * 8.0, co[2] * 8.0))
    c = mixc(EAR_PINK, SEAL, 0.45)
    c = mixc(c, CREAM_SHADE, 0.25 * nz)
    c = mixc(c, SEAL, 0.50 * softstep(0.1, 1.0, v))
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
    fluff(torso, 0.075, 0.10)
    paint_part(torso, _shade(body_coat, 0.80), scale=BODY_R)
    parts["torso"] = torso

    bfur = Fur(random.Random(101))
    scatter_fur(
        bfur, random.Random(102), (0.0, 0.0, 0.0), BODY_R, 5600, body_coat,
        keep=lambda d: d[2] > -0.74,
        length=lambda p, d, n: 0.058 + 0.040 * softstep(-0.15, -0.80, d[2]) + 0.020 * softstep(0.35, 0.95, d[0]),
        flow=lambda p, d, n: (-0.55, 0.16 * d[1], -0.44),
        flare=0.10, jitter=0.16, radius=(0.0018, 0.0036), bend=(0.0, 0.0, -0.050),
        curl=0.034, lift=0.32, dark=0.90,
    )

    # haunches: fawn fluffy trousers
    for side in (-1, 1):
        hc = (HAUNCH_C[0], side * HAUNCH_C[1], HAUNCH_C[2])
        hs = (0.26 * 1.05, 0.26 * 0.74, 0.26 * 0.92)
        h = sphere(col, f"Haunch{side}", hc, 0.26, scale=(1.05, 0.74, 0.92), segs=36, rings=24, material=fur)
        attach(h, body)
        fluff(h, 0.065, 0.085)
        paint_part(h, _shade(haunch_coat, 0.80), scale=(1.05, 0.74, 0.92))
        scatter_fur(
            bfur, random.Random(110 + side), hc, hs, 1100,
            lambda p, n, c=hc: haunch_coat((p[0] - c[0], p[1] - c[1], p[2] - c[2]), n),
            keep=lambda d, s=side: d[1] * s > -0.45 and d[2] < 0.72,
            length=lambda p, d, n: 0.062 + 0.042 * softstep(0.45, -0.75, d[2]),
            flow=lambda p, d, n, s=side: (-0.42, s * 0.32, -0.50),
            flare=0.10, jitter=0.16, radius=(0.0018, 0.0036), bend=(0.0, 0.0, -0.050),
            curl=0.034, lift=0.32, dark=0.90,
        )
    bfur.emit(col, "BodyFur", fur, parent=body)

    # ---- the Persian ruff: a big ivory bib under the chin and around the chest
    neck = empty(col, "Neck", (0.26, 0, 0.26), body)
    parts["neck"] = neck
    bib_c = (0.08, 0.0, -0.02)
    bib_r = (0.15, 0.25, 0.17)
    bib = sphere(col, "RuffBib", bib_c, 1.0, scale=bib_r, segs=40, rings=26, material=fur)
    attach(bib, neck)
    fluff(bib, 0.070, 0.085)
    paint_part(bib, _shade(ruff_coat, 0.86), scale=bib_r)

    rfur = Fur(random.Random(201))
    ruff_keep = lambda d: not (d[2] > 0.42 and d[0] < 0.50) and not (d[0] < -0.55 and d[2] > 0.20)
    ruff_coat_n = lambda p, n: ruff_coat((p[0] - bib_c[0], p[1] - bib_c[1], p[2] - bib_c[2]), n)
    ruff_len = lambda p, d, n: 0.050 + 0.036 * softstep(0.35, -0.70, d[2]) + 0.018 * softstep(0.0, 0.75, d[0])
    ruff_flow = lambda p, d, n: (0.10, 0.16 * d[1], -0.44)
    scatter_fur(rfur, random.Random(202), bib_c, bib_r, 3200, ruff_coat_n, keep=ruff_keep,
                length=ruff_len, flow=ruff_flow, flare=0.10, jitter=0.16, radius=(0.0018, 0.0038),
                bend=(0.010, 0.0, -0.045), curl=0.030, lift=0.30, dark=0.90)
    scatter_fur(rfur, random.Random(203), bib_c, bib_r, 3600, ruff_coat_n, keep=ruff_keep,
                length=lambda p, d, n: ruff_len(p, d, n) * 1.12,
                flow=lambda p, d, n: (0.10, 0.20 * d[1], -0.48), flare=0.12, jitter=0.18,
                radius=(0.0014, 0.0030), bend=(0.015, 0.0, -0.055), curl=0.036, lift=0.34, dark=0.90)
    rfur.emit(col, "RuffFur", fur, parent=neck)

    # ---- head, sunk into the ruff
    head = empty(col, "Head", (0.08, 0, 0.16), neck)
    parts["head"] = head
    skull = sphere(col, "Skull", (0, 0, 0), 0.30, scale=SKULL_S, segs=44, rings=28, material=fur)
    attach(skull, head)
    fluff(skull, 0.026, 0.05)
    paint_part(skull, _shade(head_coat, 0.84), scale=SKULL_S)
    parts["skull"] = skull

    # puffy cream cheeks
    cheek_c = (0.05, 0.155, -0.09)
    cheek_s = (0.68, 1.05, 0.82)
    cheek_r = (0.14 * cheek_s[0], 0.14 * cheek_s[1], 0.14 * cheek_s[2])
    for side in (-1, 1):
        c = (cheek_c[0], side * cheek_c[1], cheek_c[2])
        ch = sphere(col, f"Cheek{side}", c, 0.14, scale=cheek_s, segs=36, rings=24, material=fur)
        attach(ch, head)
        fluff(ch, 0.060, 0.07)
        paint_part(ch, _shade(head_coat, 0.86), scale=cheek_s, loc=c)
        parts[f"cheek{side}"] = ch

    # cream muzzle, whisker pads, chin
    muz_c = (0.198, 0.0, -0.064)
    muz_s = (0.62, 1.15, 0.72)
    muz = sphere(col, "Muzzle", muz_c, 0.080, scale=muz_s, segs=32, rings=20, material=fur)
    attach(muz, head)
    paint_part(muz, _shade(muzzle_coat, 0.90), scale=muz_s, loc=muz_c)
    for side in (-1, 1):
        pad_c = (0.230, side * 0.042, -0.076)
        pad = sphere(col, f"WhiskerPad{side}", pad_c, 0.040, scale=(0.66, 1.0, 0.80), segs=24, rings=16, material=fur)
        attach(pad, head)
        paint_part(pad, _shade(muzzle_coat, 0.92), scale=(0.66, 1.0, 0.80), loc=pad_c)
    chin_c = (0.206, 0.0, -0.114)
    chin = sphere(col, "Chin", chin_c, 0.036, scale=(0.85, 1.0, 0.75), segs=20, rings=14, material=fur)
    attach(chin, head)
    paint_part(chin, _shade(muzzle_coat, 0.86), scale=(0.85, 1.0, 0.75), loc=chin_c)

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
            return 0.024 + 0.014 * softstep(0.30, 0.66, abs(d[1])) + 0.010 * softstep(0.5, 0.9, d[2])
        return 0.045 + 0.045 * softstep(0.5, -0.4, d[2])

    def skull_flow(p, d, n):
        if d[0] > 0.25:
            return (-0.10, 0.28 * d[1], -0.36)
        return (-0.36, 0.20 * d[1], -0.12 + 0.18 * d[2])

    scatter_fur(hfur, random.Random(304), (0, 0, 0), (HEAD_A, HEAD_B, HEAD_C), 3600, head_coat,
                keep=skull_keep, length=skull_len, flow=skull_flow, flare=0.08, jitter=0.14,
                radius=(0.0016, 0.0032), bend=(0.0, 0.0, -0.022), curl=0.018,
                lift=0.30, dark=0.90)

    # dense velvet fuzz across the face and forehead so the mask is never bare
    def face_keep(d, pad=0.082):
        p = (d[0] * HEAD_A, d[1] * HEAD_B, d[2] * HEAD_C)
        return d[0] > 0.08 and not near_eye(p, pad)

    scatter_fur(hfur, random.Random(305), (0, 0, 0), (HEAD_A, HEAD_B, HEAD_C), 1800, head_coat,
                keep=face_keep, length=(0.012, 0.024),
                flow=lambda p, d, n: (0.02, 0.42 * d[1], -0.62), flare=0.06, jitter=0.10,
                radius=(0.0011, 0.0021), bend=(0.0, 0.0, -0.006), curl=0.008,
                lift=0.30, dark=0.92)

    for side in (-1, 1):
        c = (cheek_c[0], side * cheek_c[1], cheek_c[2])

        def cheek_keep(d, s=side, cc=c):
            p = (cc[0] + d[0] * cheek_r[0], cc[1] + d[1] * cheek_r[1], cc[2] + d[2] * cheek_r[2])
            if p[0] > 0.02 and near_eye(p, 0.066):
                return False
            return d[0] > -0.45 and d[2] < 0.72 and d[1] * s > -0.35

        scatter_fur(
            hfur, random.Random(310 + side), c, cheek_r, 1600, head_coat, keep=cheek_keep,
            length=lambda p, d, n, s=side: 0.044 + 0.040 * softstep(0.10, 0.95, d[1] * s) + 0.030 * softstep(0.25, -0.65, d[2]),
            flow=lambda p, d, n, s=side: (0.10, s * 0.75, -0.50),
            flare=0.10, jitter=0.16, radius=(0.0018, 0.0036), bend=(0.008, side * 0.018, -0.045),
            curl=0.034, lift=0.34, dark=0.90,
        )
        pc = (0.230, side * 0.042, -0.076)
        scatter_fur(
            hfur, random.Random(320 + side), pc, (0.0264, 0.040, 0.032), 26, muzzle_coat,
            keep=lambda d: d[0] > -0.2,
            length=(0.012, 0.024), flow=lambda p, d, n, s=side: (0.20, s * 0.55, -0.40),
            flare=0.08, jitter=0.14, radius=(0.0012, 0.0024), bend=(0.0, 0.0, -0.010),
            curl=0.014, lift=0.34, dark=0.90,
        )

    # velvet fuzz over the muzzle and nose bridge
    scatter_fur(
        hfur, random.Random(325), muz_c, (muz_s[0] * 0.08, muz_s[1] * 0.08, muz_s[2] * 0.08), 160, muzzle_coat,
        keep=lambda d: d[0] > -0.1 and d[2] > -0.35,
        length=(0.007, 0.015), flow=lambda p, d, n: (0.10, 0.45 * d[1], -0.55),
        flare=0.08, jitter=0.12, radius=(0.0009, 0.0018), bend=(0.0, 0.0, -0.006),
        curl=0.010, lift=0.36, dark=0.92,
    )

    scatter_fur(
        hfur, random.Random(330), chin_c, (0.032, 0.036, 0.027), 36, muzzle_coat,
        keep=lambda d: d[2] < 0.55,
        length=(0.020, 0.036), flow=lambda p, d, n: (0.15, 0.10 * d[1], -0.75),
        flare=0.10, jitter=0.14, radius=(0.0013, 0.0026), bend=(0.0, 0.0, -0.012),
        curl=0.018, lift=0.34, dark=0.90,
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
        outer = cone(col, f"EarOuter{side}", ec, OR, 0.0, OD, rot=erot, material=fur, verts=20)
        outer.scale = (OSX, 1.0, 1.0)
        attach(outer, ear)
        paint(outer, ear_coat)
        inner = cone(col, f"EarInner{side}", (0.040, 0.0, 0.094), 0.036, 0.0, 0.082, rot=erot, material=fur, verts=16)
        inner.scale = (0.36, 1.0, 1.0)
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

        # cream tufts lying up the pink inner ear
        for _ in range(20):
            zl = er.uniform(0.056, 0.112)
            t = max(0.0, min(1.0, (zl - 0.053) / 0.082))
            r = 0.036 * (1.0 - t)
            y = er.uniform(-0.75, 0.75) * r
            x = 0.040 + 0.36 * math.sqrt(max(0.0, r * r - y * y))
            base = ear_pt((x, y, zl))
            d = ear_dir((0.34 + er.uniform(-0.10, 0.10), er.uniform(-0.20, 0.20), 1.0))
            L = er.uniform(0.018, 0.036)
            croot, ctip = strand_cols(CREAM_SHADE, er, lift=0.34, dark=0.92)
            efr.strand(base, d, L, croot, ctip, r0=er.uniform(0.0013, 0.0026), r1=0.0005,
                       bend=ear_dir((-0.030, 0.0, 0.012)), sides=3, twist=er.uniform(0, 6.283))
        # short seal fur all over the outer ear, hugging the cone up to the tip
        for _ in range(220):
            ang = er.uniform(0.0, 2.0 * math.pi)
            zl = er.uniform(-0.092, 0.048)
            ca, sa = math.cos(ang), math.sin(ang)
            t = (zl + OD * 0.5) / OD
            r = OR * (1.0 - t)
            b = er.uniform(-0.10, 0.10)
            # cone surface tangent (up the slant) + a little outward normal lift
            tx, ty = -0.456 * ca + b * sa, -0.570 * sa - b * ca
            nx, ny, nz = 1.25 * ca, sa, 0.57
            nl = math.sqrt(nx * nx + ny * ny + nz * nz) or 1.0
            nx, ny, nz = nx / nl, ny / nl, nz / nl
            d = ear_dir((tx + 0.36 * nx, ty + 0.36 * ny, 1.0 + 0.36 * nz))
            base = ear_pt((OSX * (r + 0.0015) * ca, (r + 0.0015) * sa, zl))
            L = er.uniform(0.018, 0.034)
            croot, ctip = strand_cols(SEAL, er, lift=0.30, dark=0.92)
            bd = ear_dir((-0.018 * ca + er.uniform(-0.015, 0.015),
                          -0.018 * sa + er.uniform(-0.015, 0.015), 0.008))
            efr.strand(base, d, L, croot, ctip, r0=er.uniform(0.0014, 0.0028), r1=0.0006,
                       bend=bd, sides=3, twist=er.uniform(0, 6.283))
        efr.emit(col, f"EarFur{side}", fur, parent=ear)

    # ---- legs: cream/fawn tops fading to seal mitten paws with three toes
    parts["legs"] = {}
    for name, (lx, ly) in {"FL": (0.30, 0.19), "FR": (0.30, -0.19), "BL": (-0.28, 0.19), "BR": (-0.28, -0.19)}.items():
        hip = empty(col, f"Leg{name}", (lx, ly, 0.26), root)
        parts["legs"][name] = hip
        leg = capsule(col, f"LegMesh{name}", (0, 0, -0.12), 0.088, 0.17, axis="Z", material=fur)
        fluff(leg, 0.030, 0.055)
        attach(leg, hip)
        paint_part(leg, _shade(leg_coat, 0.86), scale=(1.0, 1.0, 1.0), loc=(0.0, 0.0, -0.12))

        paw_c = (0.06, 0.0, -0.23)
        paw_s = (1.30, 0.95, 0.60)
        paw = sphere(col, f"Paw{name}", paw_c, 0.095, scale=paw_s, segs=28, rings=18, material=fur)
        attach(paw, hip)
        paint_part(paw, _shade(paw_coat, 0.88), scale=paw_s, loc=paw_c)
        for k in (-1, 0, 1):
            tc = (0.150, k * 0.050, -0.240)
            ts = (1.05, 0.82, 0.74)
            toe = sphere(col, f"Toe{name}{k + 1}", tc, 0.033, scale=ts, segs=18, rings=12, material=fur)
            attach(toe, hip)
            paint_part(toe, _shade(paw_coat, 0.88), scale=ts, loc=tc)

        lfr = Fur(random.Random(350 + len(name) * 7 + len(name)))
        lr = random.Random(352 + len(name) * 7 + sum(ord(ch) for ch in name))
        for _ in range(300):
            a = lr.uniform(0.0, 2.0 * math.pi)
            z = lr.uniform(-0.255, 0.015)
            ca, sa = math.cos(a), math.sin(a)
            p = (0.090 * ca, 0.090 * sa, z)
            c = leg_coat(p)
            sw = _clump(p, 22.0)
            d = (ca * 0.24 + (-sa) * 0.20 * sw, sa * 0.24 + ca * 0.20 * sw, -0.90 + lr.uniform(-0.10, 0.10))
            L = lr.uniform(0.035, 0.070)
            croot, ctip = strand_cols(c, lr, lift=0.30, dark=0.90)
            lfr.strand((p[0] - ca * 0.004, p[1] - sa * 0.004, p[2]), d, L + 0.006, croot, ctip,
                       r0=lr.uniform(0.0016, 0.0032), r1=0.0006,
                       bend=(-sa * 0.018 * sw, ca * 0.018 * sw, -0.016), sides=3, twist=lr.uniform(0, 6.283))
        # a few seal tufts on the paws
        for _ in range(40):
            a = lr.uniform(0.0, 2.0 * math.pi)
            z = lr.uniform(-0.275, -0.20)
            ca, sa = math.cos(a), math.sin(a)
            p = (0.06 + 0.112 * ca, 0.082 * sa, z)
            croot, ctip = strand_cols(paw_coat(p), lr, lift=0.26, dark=0.92)
            lfr.strand(p, (ca * 0.40, sa * 0.40, -0.80), lr.uniform(0.016, 0.032), croot, ctip,
                       r0=lr.uniform(0.0015, 0.0028), r1=0.0005, bend=(0.0, 0.0, -0.008),
                       sides=3, twist=lr.uniform(0, 6.283))
        lfr.emit(col, f"LegFur{name}", fur, parent=hip)

    # ---- tail: a chain of joints carrying a dark fluffy plume
    tail_joints = []
    prev = empty(col, "Tail0", (-0.40, 0, 0.02), body)
    tail_joints.append(prev)
    tb_s = (1.50, 1.0, 1.0)
    tbase = sphere(col, "TailBase", (0, 0, 0), 0.10, scale=tb_s, segs=28, rings=18, material=fur)
    attach(tbase, prev)
    paint_part(tbase, _shade(lambda p, n: tail_coat(p, 0.05), 0.80), scale=tb_s)
    for i in range(1, 6):
        nxt = empty(col, f"Tail{i}", (-0.15, 0, 0.04), prev)
        tail_joints.append(nxt)
        rr = 0.108 - 0.006 * i
        s = (1.60, 1.08, 1.08)
        radii = (rr * s[0], rr * s[1], rr * s[2])
        seg = sphere(col, f"TailSeg{i}", (0, 0, 0), rr, scale=s, segs=30, rings=20, material=fur)
        attach(seg, nxt)
        fluff(seg, 0.042, 0.07)
        kk = ((i - 1) / 4.0) ** 1.1
        paint_part(seg, _shade(lambda p, n, k=kk: tail_coat(p, k), 0.86), scale=s)
        tf = Fur(random.Random(410 + i))
        scatter_fur(
            tf, random.Random(420 + i), (0, 0, 0), radii, 420,
            lambda p, n, k=kk: tail_coat(p, k),
            keep=lambda d: d[0] < 0.86,
            length=(0.055, 0.092),
            flow=lambda p, d, n: (-0.55, 0.15 * d[1], 0.03),
            flare=0.10, jitter=0.16, radius=(0.0018, 0.0036), bend=(0.0, 0.0, -0.045),
            curl=0.034, lift=0.28, dark=0.90, target=mixc(SEAL_LIGHT, CREAM_SHADE, 0.35),
        )
        tf.emit(col, f"TailFur{i}", fur, parent=nxt)
        prev = nxt
    tip_s = (1.55, 1.05, 1.05)
    tip_c = (-0.15, 0.0, 0.04)
    tip = sphere(col, "TailTip", tip_c, 0.055, scale=tip_s, segs=24, rings=16, material=fur)
    attach(tip, tail_joints[-1])
    paint_part(tip, _shade(lambda p, n: tail_coat(p, 1.0), 0.86), scale=tip_s, loc=tip_c)
    tfr = Fur(random.Random(431))
    scatter_fur(
        tfr, random.Random(432), tip_c, (0.055 * tip_s[0], 0.055 * tip_s[1], 0.055 * tip_s[2]), 150,
        lambda p, n: tail_coat(p, 1.0),
        keep=lambda d: d[0] < 0.8,
        length=(0.050, 0.085),
        flow=lambda p, d, n: (-0.55, 0.12 * d[1], 0.0),
        flare=0.10, jitter=0.16, radius=(0.0018, 0.0034), bend=(0.0, 0.0, -0.040),
        curl=0.032, lift=0.26, dark=0.90, target=SEAL_LIGHT,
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
