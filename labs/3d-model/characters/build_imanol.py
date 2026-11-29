"""Build the rigged "Imanol" character for the NF-01 3D viewer: the procedural attempt.

SUPERSEDED: the viewer now uses a Meshy AI model of Imanol (better likeness, real texture,
10k triangles) made with tools/meshy3d.py and rig_meshy_character.py; see the 3D viewer README,
"Making a presenter". This script is kept as a record of the procedural approach and now
writes only to labs/3d-model/characters/imanol/.

Procedural body fitted to the Quaternius mannequin skeleton (labs/3d-viewer/public/models/
mannequin.glb), so it shares its 53 bones and all 46 animation clips and is a drop-in
replacement for the hologram figure. Proportions come from the Nano Banana reference sheet
(labs/3d-viewer/references/generated/imanol/).

Output:
  - labs/3d-model/characters/imanol/imanol_procedural.glb   one skinned mesh, 7 material slots
    (IM_Skin, IM_Hair, IM_Beard, IM_Eyes, IM_Sweater, IM_Jeans, IM_Shoes), vertex colour
    COLOR_0 = albedo (use it from a single custom shader), UVs, 46 animation clips
  - labs/3d-model/characters/imanol.blend

Run headless (from the repo root):
  /Applications/Blender.app/Contents/MacOS/Blender -b -P labs/3d-model/characters/build_imanol.py
"""
import math
import os
from collections import Counter

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
MANNEQUIN = os.path.join(REPO, "labs/3d-viewer/public/models/mannequin.glb")
OUT_GLB = os.path.join(REPO, "labs/3d-model/characters/imanol/imanol_procedural.glb")  # superseded by the Meshy model
OUT_BLEND = os.path.join(REPO, "labs/3d-model/characters/imanol.blend")

VOXEL = 0.003          # remesh resolution (m)
TARGET_FACES = 26000   # QuadriFlow quads (~52k triangles)
N = 64                 # ring resolution of lofted parts (low values leave facet streaks)

COLORS = {  # sRGB hex, sampled from the reference sheet
    "Skin": "D6A48A", "Hair": "3E2C22", "Beard": "6A5747", "Eyes": "2A2F33",
    "Sweater": "D9967E", "Jeans": "23262B", "Shoes": "5C3B27",
}


# ── helpers ──────────────────────────────────────────────────────────────────
def ss(e0, e1, x):
    t = max(0.0, min(1.0, (x - e0) / (e1 - e0)))
    return t * t * (3 - 2 * t)


def gauss(x, z, x0, z0, sx, sz):
    return math.exp(-((x - x0) ** 2 / sx ** 2 + (z - z0) ** 2 / sz ** 2))


def srgb_to_linear(h):
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]


def add_rings(bm, rings):
    for r0, r1 in zip(rings, rings[1:]):
        for i in range(N):
            bm.faces.new((r0[i], r0[(i + 1) % N], r1[(i + 1) % N], r1[i]))
    bm.faces.new(rings[0][::-1])
    bm.faces.new(rings[-1])


def loft_z(bm, secs):
    """secs: (z, half_width, front(-y), back(+y), cx, cy) elliptical rings along Z."""
    rings = []
    for z, a, f, b, cx, cy in secs:
        ring = []
        for i in range(N):
            th = 2 * math.pi * i / N
            ca, sa = math.cos(th), math.sin(th)
            ring.append(bm.verts.new((cx + a * ca, cy + (b if sa >= 0 else f) * sa, z)))
        rings.append(ring)
    add_rings(bm, rings)


def loft_x(bm, secs):
    """secs: (x, ry, rz, cy, cz) elliptical rings along X (arms, hands)."""
    rings = []
    for x, ry, rz, cy, cz in secs:
        rings.append([bm.verts.new((x, cy + ry * math.cos(2 * math.pi * i / N),
                                    cz + rz * math.sin(2 * math.pi * i / N))) for i in range(N)])
    add_rings(bm, rings)


def ellipsoid(bm, c, r, rot=(0, 0, 0), seg=24):
    tmp = bmesh.new()
    bmesh.ops.create_uvsphere(tmp, u_segments=seg, v_segments=seg // 2 + 2, radius=1)
    m = Matrix.Translation(c) @ Euler([math.radians(a) for a in rot]).to_matrix().to_4x4() \
        @ Matrix.Diagonal((*r, 1))
    bmesh.ops.transform(tmp, matrix=m, verts=tmp.verts)
    merge(bm, tmp)


def torus(bm, c, major, minor, sx=1.0, sy=1.0):
    tmp = bmesh.new()
    rings = []
    for i in range(32):
        u = 2 * math.pi * i / 32
        ring = []
        for j in range(12):
            v = 2 * math.pi * j / 12
            r = major + minor * math.cos(v)
            ring.append(tmp.verts.new((c[0] + sx * r * math.cos(u), c[1] + sy * r * math.sin(u),
                                       c[2] + minor * math.sin(v))))
        rings.append(ring)
    for i in range(32):
        for j in range(12):
            a, b = rings[i], rings[(i + 1) % 32]
            tmp.faces.new((a[j], b[j], b[(j + 1) % 12], a[(j + 1) % 12]))
    merge(bm, tmp)


def merge(bm, other):
    me = bpy.data.meshes.new("_tmp")
    other.to_mesh(me)
    other.free()
    bm.from_mesh(me)
    bpy.data.meshes.remove(me)


def apply_modifiers(obj):
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(obj.evaluated_get(dg))
    old = obj.data
    obj.modifiers.clear()
    obj.data = me
    bpy.data.meshes.remove(old)


# ── head: one dense sphere shaped with smooth displacements ─────────────────
HEAD = dict(C=(0, 0.006, 1.704), R=(0.081, 0.098, 0.122), taper=0.04, backtaper=0.08,
            quiff=0.022, beard=0.007)


def hair_mask(p):
    front = ss(-0.02, -0.08, p.y)          # receding hairline: high at the front, low at the back
    zline = 1.64 + 0.10 * front
    return ss(zline - 0.006, zline + 0.012, p.z)


def beard_mask(p):
    m = ss(1.672, 1.655, p.z) * ss(1.57, 1.585, p.z) * ss(0.01, -0.03, p.y)
    return max(0.0, m * (1 - gauss(p.x, p.z, 0, 1.62, 0.02, 0.01)))   # keep lips clear


def build_head(bm):
    C, R = Vector(HEAD["C"]), Vector(HEAD["R"])
    tmp = bmesh.new()
    bmesh.ops.create_uvsphere(tmp, u_segments=128, v_segments=96, radius=1)
    for v in tmp.verts:
        d = v.co
        p = Vector((d.x * R.x, d.y * R.y, d.z * R.z)) + C
        lo = ss(1.69, 1.585, p.z)                          # jaw taper
        p.x *= 1 - HEAD["taper"] * lo
        if p.y > 0:
            p.y = C.y + (p.y - C.y) * (1 - HEAD["backtaper"] * lo)
        if p.y < -0.05:                                     # flatten the face plane
            lim = -0.093 + 0.012 * (abs(p.x) / 0.06) ** 2
            if p.y < lim:
                p.y = lim + (p.y - lim) * 0.35
        x, z = p.x, p.z
        if p.y < -0.02:                                     # facial features (push toward -Y)
            dy = 0.022 * gauss(x, z, 0, 1.652, 0.011, 0.014)            # nose tip
            dy += 0.012 * gauss(x, z, 0, 1.678, 0.008, 0.02)            # nose bridge
            for s in (1, -1):
                dy += 0.007 * gauss(x, z, s * 0.015, 1.647, 0.008, 0.007)   # nostril wings
                dy += 0.006 * gauss(x, z, s * 0.032, 1.706, 0.022, 0.008)   # brow ridge
                dy -= 0.011 * gauss(x, z, s * 0.032, 1.687, 0.015, 0.01)    # eye socket
                dy += 0.006 * gauss(x, z, s * 0.032, 1.687, 0.008, 0.006)   # eyeball
                dy += 0.005 * gauss(x, z, s * 0.05, 1.664, 0.018, 0.014)    # cheekbone
            dy += 0.006 * gauss(x, z, 0, 1.626, 0.02, 0.006)            # upper lip
            dy += 0.006 * gauss(x, z, 0, 1.613, 0.017, 0.006)           # lower lip
            dy -= 0.003 * gauss(x, z, 0, 1.6195, 0.024, 0.002)          # mouth line
            dy += 0.009 * gauss(x, z, 0, 1.597, 0.024, 0.012)           # chin
            p.y -= dy * ss(-0.02, -0.07, p.y)
        n = p - C
        n = Vector((n.x / R.x ** 2, n.y / R.y ** 2, n.z / R.z ** 2)).normalized()
        top = ss(1.74, 1.80, p.z) * ss(0.06, -0.06, p.y)
        p += n * (hair_mask(p) * (0.007 + HEAD["quiff"] * top) + beard_mask(p) * HEAD["beard"])
        v.co = p
    merge(bm, tmp)


# ── body parts (metres, rig space: +X = character's left, -Y = front, +Z = up) ─
def sym(z, a, f, b, cx=0.0, cy=0.0):
    return (z, a, f, b, cx, cy)


def build_body(bm):
    # torso: sweater over jeans hips
    loft_z(bm, [sym(0.86, 0.165, 0.115, 0.13), sym(0.92, 0.182, 0.128, 0.145),
                sym(1.00, 0.188, 0.135, 0.15), sym(1.10, 0.198, 0.14, 0.14),
                sym(1.20, 0.212, 0.135, 0.135), sym(1.30, 0.228, 0.125, 0.14),
                sym(1.38, 0.225, 0.115, 0.145), sym(1.45, 0.205, 0.09, 0.14),
                sym(1.50, 0.15, 0.07, 0.12), sym(1.535, 0.09, 0.06, 0.085),
                sym(1.55, 0.06, 0.05, 0.07)])
    # neck, reaching up inside the head so no edge shows under the jaw
    loft_z(bm, [sym(1.48, 0.06, 0.061, 0.061, 0, 0.015), sym(1.54, 0.055, 0.056, 0.056, 0, 0.012),
                sym(1.59, 0.052, 0.053, 0.053, 0, 0.012), sym(1.63, 0.05, 0.051, 0.051, 0, 0.01),
                sym(1.66, 0.04, 0.041, 0.041, 0, 0.005)])
    build_head(bm)
    for s in (1, -1):
        ellipsoid(bm, (s * 0.083, 0.008, 1.672), (0.012, 0.022, 0.032), (0, s * 15, 0))   # ears
    torus(bm, (0, 0.008, 1.535), 0.068, 0.013, 1.05, 0.95)                                # collar rib

    for s in (1, -1):
        x = 0.09 * s
        loft_z(bm, [sym(0.95, 0.1, 0.11, 0.12, x), sym(0.85, 0.095, 0.1, 0.11, x),
                    sym(0.72, 0.083, 0.09, 0.09, x), sym(0.60, 0.072, 0.08, 0.08, x, 0.005),
                    sym(0.52, 0.068, 0.075, 0.075, x, 0.01), sym(0.40, 0.066, 0.07, 0.072, x, 0.015),
                    sym(0.28, 0.058, 0.064, 0.066, x, 0.02), sym(0.16, 0.054, 0.06, 0.06, x, 0.025),
                    sym(0.09, 0.052, 0.058, 0.058, x, 0.03)])
        # boot: foot-shaped rings, toe toward -Y
        loft_z(bm, [(0.0, 0.05, 0.19, 0.07, x, -0.055), (0.03, 0.055, 0.2, 0.075, x, -0.055),
                    (0.06, 0.054, 0.19, 0.07, x, -0.05), (0.09, 0.05, 0.12, 0.065, x, -0.02),
                    (0.12, 0.054, 0.07, 0.06, x, 0.01), (0.135, 0.05, 0.06, 0.055, x, 0.02)])
        # sleeve along the arm bones (shoulder 0.19, elbow 0.466, wrist 0.739 at z 1.441)
        arm = [(0.12, 0.08, 0.085), (0.20, 0.068, 0.072), (0.30, 0.06, 0.062), (0.40, 0.055, 0.055),
               (0.47, 0.05, 0.05), (0.56, 0.049, 0.047), (0.65, 0.044, 0.042), (0.715, 0.042, 0.04),
               (0.73, 0.04, 0.038)]
        secs = [(s * t, ry, rz, 0.05, 1.441) for t, ry, rz in arm]
        loft_x(bm, secs if s > 0 else secs[::-1])
        # mitten hand, palm down, rounded fingertips
        hand = [(0.72, 0.03, 0.026), (0.75, 0.035, 0.023), (0.79, 0.045, 0.02), (0.84, 0.047, 0.017),
                (0.885, 0.046, 0.013), (0.92, 0.043, 0.011), (0.94, 0.036, 0.009), (0.952, 0.022, 0.006),
                (0.956, 0.008, 0.003)]
        secs = [(s * t, ry, rz, 0.055, 1.436) for t, ry, rz in hand]
        loft_x(bm, secs if s > 0 else secs[::-1])
        ellipsoid(bm, (s * 0.79, 0.005, 1.432), (0.035, 0.012, 0.011), (0, 0, -s * 35))       # thumb


# ── material zones ───────────────────────────────────────────────────────────
def zone(p):
    ax = abs(p.x)
    if p.z < 0.14 and ax < 0.2:
        return "Shoes"
    if ax >= 0.722 and p.z > 1.3:
        return "Skin"
    if p.z > 1.55 and ax < 0.11:
        if hair_mask(p) > 0.5:
            return "Hair"
        if beard_mask(p) > 0.45:
            return "Beard"
        if p.y < -0.07 and abs(ax - 0.032) < 0.012 and abs(p.z - 1.687) < 0.008:
            return "Eyes"
        if p.z > 1.565 or (ax < 0.068 and p.z > 1.548):
            return "Skin"
    if p.z < 0.862 and ax < 0.3:
        return "Jeans"
    return "Sweater"


def vertex_albedo(p, lin):
    ax = abs(p.x)
    if ax >= 0.70 and p.z > 1.3:                       # sleeve -> hand
        return lin["Sweater"].lerp(lin["Skin"], ss(0.715, 0.73, ax))
    if p.z > 1.5 and ax < 0.11:                        # neck / head
        c = lin["Sweater"].lerp(lin["Skin"], ss(1.548, 1.562, p.z) if ax < 0.075 else 0.0)
        c = c.lerp(lin["Beard"], ss(0.2, 0.7, beard_mask(p)))
        c = c.lerp(lin["Hair"], ss(0.3, 0.7, hair_mask(p)))
        if p.y < -0.06:
            e = max(gauss(p.x, p.z, s * 0.032, 1.687, 0.011, 0.006) for s in (1, -1))
            c = c.lerp(lin["Eyes"], ss(0.4, 0.8, e))
        return c
    c = lin["Jeans"].lerp(lin["Sweater"], ss(0.855, 0.87, p.z) if ax < 0.3 else 1.0)
    return lin["Shoes"].lerp(c, ss(0.13, 0.15, p.z)) if ax < 0.2 else c


def assign_materials(me):
    me.materials.clear()
    index = {}
    for i, (name, hexc) in enumerate(COLORS.items()):
        mat = bpy.data.materials.new("IM_" + name)
        bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        rgb = srgb_to_linear(hexc)
        bsdf.inputs["Base Color"].default_value = (*rgb, 1)
        bsdf.inputs["Roughness"].default_value = 0.2 if name == "Eyes" else 0.85
        mat.diffuse_color = (*rgb, 1)
        me.materials.append(mat)
        index[name] = i
    for poly in me.polygons:
        poly.material_index = index[zone(poly.center)]
    # COLOR_0: per-vertex albedo with soft blends (hairline, beard, eyes, hems), so a single
    # custom shader can use it without the blocky per-face zone edges
    lin = {k: Vector(srgb_to_linear(h)) for k, h in COLORS.items()}
    col = me.color_attributes.new("Col", "BYTE_COLOR", "POINT")
    for v in me.vertices:
        col.data[v.index].color = (*vertex_albedo(v.co, lin), 1)
    me.color_attributes.active_color = col
    return Counter(me.materials[p.material_index].name for p in me.polygons)


# ── main ─────────────────────────────────────────────────────────────────────
def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.name = "Imanol"

    bpy.ops.import_scene.gltf(filepath=MANNEQUIN)
    rig = next(o for o in scene.objects if o.type == "ARMATURE")
    for o in [o for o in scene.objects if o.type == "MESH"]:
        bpy.data.objects.remove(o, do_unlink=True)
    rig.animation_data.action = None

    bm = bmesh.new()
    build_body(bm)
    me = bpy.data.meshes.new("Imanol")
    bm.to_mesh(me)
    bm.free()
    body = bpy.data.objects.new("Imanol", me)
    scene.collection.objects.link(body)

    # fuse all parts into one watertight surface, soften, reduce
    rem = body.modifiers.new("Remesh", "REMESH")
    rem.mode, rem.voxel_size, rem.adaptivity = "VOXEL", VOXEL, 0
    smo = body.modifiers.new("Smooth", "SMOOTH")
    smo.factor, smo.iterations = 0.5, 5
    apply_modifiers(body)

    # weight proxy: a coarse, uniform voxel copy. Bone-heat weights computed on the decimated
    # mesh's long thin triangles are noisy (streaks when posed); on this proxy they are clean
    # and get transferred back below.
    proxy = bpy.data.objects.new("WeightProxy", body.data.copy())
    scene.collection.objects.link(proxy)
    rem = proxy.modifiers.new("Remesh", "REMESH")
    rem.mode, rem.voxel_size, rem.adaptivity = "VOXEL", 0.008, 0
    apply_modifiers(proxy)

    n0 = len(body.data.polygons)
    # even quad topology (QuadriFlow): collapse-decimation slivers shade noisily once skinned
    bpy.context.view_layer.objects.active = body
    with bpy.context.temp_override(object=body, active_object=body, selected_objects=[body],
                                   selected_editable_objects=[body]):
        res = bpy.ops.object.quadriflow_remesh(target_faces=TARGET_FACES, use_preserve_sharp=False,
                                               use_preserve_boundary=False, use_mesh_symmetry=True,
                                               smooth_normals=False, seed=0)
    if "FINISHED" not in res or len(body.data.polygons) >= n0:
        print("quadriflow failed, falling back to decimate")
        dec = body.modifiers.new("Decimate", "DECIMATE")
        dec.ratio = min(1.0, TARGET_FACES * 1.7 / n0)
        apply_modifiers(body)
    body.data.name = "Imanol"
    body.data.validate(clean_customdata=False)
    for p in body.data.polygons:
        p.use_smooth = True
    print(f"remesh {n0} faces -> {len(body.data.polygons)} faces, {len(body.data.vertices)} verts")
    print(assign_materials(body.data))

    view_layer = bpy.context.view_layer
    # UVs
    body.data.uv_layers.new(name="UVMap")
    view_layer.objects.active = body
    body.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=0.003)
    bpy.ops.object.mode_set(mode="OBJECT")

    # skin the proxy to the mannequin skeleton (bone heat), soften its weights
    for o in scene.objects:
        o.select_set(o in (proxy, rig))
    view_layer.objects.active = rig
    bpy.ops.object.parent_set(type="ARMATURE_AUTO")
    view_layer.objects.active = proxy
    with bpy.context.temp_override(object=proxy, active_object=proxy, selected_objects=[proxy],
                                   selected_editable_objects=[proxy]):
        bpy.ops.object.mode_set(mode="WEIGHT_PAINT")
        bpy.ops.object.vertex_group_smooth(group_select_mode="ALL", factor=0.5, repeat=3, expand=0.0)
        bpy.ops.object.mode_set(mode="OBJECT")

    # transfer proxy weights onto the detailed mesh, then bind it to the rig
    for vg in proxy.vertex_groups:
        body.vertex_groups.new(name=vg.name)
    dt = body.modifiers.new("WeightTransfer", "DATA_TRANSFER")
    dt.object = proxy
    dt.use_vert_data = True
    dt.data_types_verts = {"VGROUP_WEIGHTS"}
    dt.vert_mapping = "POLYINTERP_NEAREST"
    dt.layers_vgroup_select_src = "ALL"
    dt.layers_vgroup_select_dst = "NAME"
    view_layer.objects.active = body
    with bpy.context.temp_override(object=body, active_object=body):
        bpy.ops.object.modifier_apply(modifier=dt.name)
    bpy.data.objects.remove(proxy, do_unlink=True)
    if "root" in body.vertex_groups:
        body.vertex_groups.remove(body.vertex_groups["root"])
    body.parent = rig
    arm_mod = body.modifiers.new("Armature", "ARMATURE")
    arm_mod.object = rig

    # glTF skins carry 4 influences per vertex: keep the 4 strongest (>0.01), normalise
    for v in body.data.vertices:
        ws = sorted(((g.group, g.weight) for g in v.groups), key=lambda t: -t[1])
        keep = [(gi, w) for gi, w in ws[:4] if w > 0.01] or ws[:1]
        total = sum(w for _, w in keep) or 1.0
        for gi, _ in ws:
            body.vertex_groups[gi].remove([v.index])
        for gi, w in keep:
            body.vertex_groups[gi].add([v.index], w / total, "REPLACE")
    for o in scene.objects:
        o.select_set(o in (body, rig))
    unweighted = sum(1 for v in body.data.vertices if not any(g.weight > 0.01 for g in v.groups))
    print(f"vertex groups {len(body.vertex_groups)}, unweighted verts {unweighted}")

    os.makedirs(os.path.dirname(OUT_BLEND), exist_ok=True)
    for a in bpy.data.actions:
        a.use_fake_user = True
    bpy.ops.wm.save_as_mainfile(filepath=OUT_BLEND, compress=True)

    bpy.ops.export_scene.gltf(
        filepath=OUT_GLB, export_format="GLB", use_selection=True,
        export_skins=True, export_animations=True, export_animation_mode="ACTIONS",
        export_vertex_color="ACTIVE", export_texcoords=True, export_normals=True, export_yup=True,
    )
    print("wrote", OUT_GLB, os.path.getsize(OUT_GLB), "bytes")
    print("wrote", OUT_BLEND)


main()
