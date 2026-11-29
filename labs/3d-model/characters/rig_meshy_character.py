"""Rig a Meshy-generated character to the NF-01 hologram skeleton.

Takes a textured T-pose GLB from tools/meshy3d.py, fits the Quaternius mannequin skeleton
(labs/3d-viewer/public/models/mannequin.glb) to it and skins it, so the character plays all
46 mannequin clips and drops into the viewer's hologram (Hologram → figure).

Steps: normalise the mesh (front -Y, feet on the floor, 1.83 m tall) -> move the rig's arm
chains onto the mesh's arm line and stretch them to its fingertips -> bone-heat weights on a
watertight voxel proxy (Meshy meshes are not always manifold) -> transfer to the real mesh ->
4 influences per vertex -> export GLB (keeps Meshy's base-colour texture) + .blend.

Run headless (from the repo root):
  /Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup \\
      -P labs/3d-model/characters/rig_meshy_character.py -- victor
Input:  labs/3d-model/characters/<name>/<name>_meshy.glb
Output: labs/3d-viewer/public/models/<name>.glb, labs/3d-model/characters/<name>/<name>.blend
"""
import math
import os
import sys

import bpy
from mathutils import Matrix, Vector

NAME = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else "victor"
REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
MANNEQUIN = os.path.join(REPO, "labs/3d-viewer/public/models/mannequin.glb")
SRC = os.path.join(REPO, f"labs/3d-model/characters/{NAME}/{NAME}_meshy.glb")
OUT_GLB = os.path.join(REPO, f"labs/3d-viewer/public/models/{NAME}.glb")
OUT_BLEND = os.path.join(REPO, f"labs/3d-model/characters/{NAME}/{NAME}.blend")
OUT_TPOSE = os.path.join(REPO, f"labs/3d-model/characters/{NAME}/{NAME}_tpose.glb")
HEIGHT = 1.83  # mannequin height; keeps root-motion clips consistent
# per-character body slimming (1.0 = as generated): width/depth factor for torso, belly,
# hips and thighs; height, head, hands and the arm line are untouched
SLIM = {"victor": 0.86}.get(NAME, 1.0)
# triangle budget: the figure is an ~18 cm hologram, a few hundred pixels tall
TARGET_TRIS = 10000


def ss(e0, e1, x):
    t = max(0.0, min(1.0, (x - e0) / (e1 - e0)))
    return t * t * (3 - 2 * t)


def slim_body(me, k):
    """Pull torso/legs toward their centre lines; belly front gets a little extra."""
    if k >= 1.0:
        return
    torso = [v.co for v in me.vertices if 0.95 < v.co.z < 1.3 and abs(v.co.x) < 0.25]
    cy = sum(p.y for p in torso) / len(torso)
    for v in me.vertices:
        p = v.co
        ax = abs(p.x)
        # vertical envelope: full between hips and chest, fading out at shins and shoulders
        w = ss(0.25, 0.6, p.z) * (1 - ss(1.36, 1.5, p.z))
        # keep the arms (T-pose, out at the sides) as they are
        if p.z > 1.25:
            w *= 1 - ss(0.2, 0.3, ax)
        if w <= 0:
            continue
        kk = 1 - (1 - k) * w
        legs = 1 - ss(0.78, 0.92, p.z)          # below the crotch: each leg on its own axis
        cx = math.copysign(0.09, p.x) * legs
        p.x = cx + (p.x - cx) * kk
        belly = ss(0.85, 1.0, p.z) * (1 - ss(1.25, 1.38, p.z)) if p.y < cy else 0.0
        p.y = cy + (p.y - cy) * kk * (1 - 0.06 * belly * w)
    me.update()


def apply_modifiers(obj):
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(obj.evaluated_get(dg))
    old = obj.data
    obj.modifiers.clear()
    obj.data = me
    bpy.data.meshes.remove(old)


def world_verts(obj):
    return [obj.matrix_world @ v.co for v in obj.data.vertices]


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.name = NAME.capitalize()
    view_layer = bpy.context.view_layer

    # skeleton + clips
    bpy.ops.import_scene.gltf(filepath=MANNEQUIN)
    rig = next(o for o in scene.objects if o.type == "ARMATURE")
    for o in [o for o in scene.objects if o.type == "MESH"]:
        bpy.data.objects.remove(o, do_unlink=True)
    rig.animation_data.action = None

    # character mesh: join parts, bake transforms
    before = set(scene.objects)
    actions_before = set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=SRC)
    # an already-rigged/animated Meshy download brings its own (Mixamo) clips: drop them
    for a in [a for a in bpy.data.actions if a not in actions_before]:
        bpy.data.actions.remove(a)
    parts = [o for o in scene.objects if o not in before and o.type == "MESH"]
    extras = [o for o in scene.objects if o not in before and o.type != "MESH"]
    for o in scene.objects:
        o.select_set(o in parts)
    view_layer.objects.active = parts[0]
    if len(parts) > 1:
        bpy.ops.object.join()
    body = view_layer.objects.active
    body.parent = None
    body.matrix_world = body.matrix_world.copy()
    for o in extras:
        bpy.data.objects.remove(o, do_unlink=True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    body.name = body.data.name = NAME.capitalize()
    # keep only the base-colour texture (normal/roughness maps add MBs and the hologram
    # shader doesn't use them)
    for mat in body.data.materials:
        if not mat or not mat.node_tree:
            continue
        nt = mat.node_tree
        bsdf = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if not bsdf:
            continue
        for name in ("Normal", "Metallic", "Roughness", "Emission Color", "Alpha"):
            for link in list(bsdf.inputs[name].links):
                nt.links.remove(link)
        for n in [n for n in nt.nodes if n.type in ("TEX_IMAGE", "NORMAL_MAP", "SEPARATE_COLOR")
                  and not any(l.to_node == bsdf and l.to_socket.name == "Base Color" for o in n.outputs for l in o.links)]:
            nt.nodes.remove(n)

    # glTF import splits vertices along every UV seam and brings Meshy's custom normals:
    # weld the seams (UVs live on face corners, so the texture mapping survives) and drop the
    # custom normals, otherwise decimation tears the seams into shards
    import bmesh
    bm = bmesh.new()
    bm.from_mesh(body.data)
    n_before = len(bm.verts)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    print(f"welded {n_before} -> {len(bm.verts)} verts")
    bm.to_mesh(body.data)
    bm.free()
    with bpy.context.temp_override(object=body, active_object=body):
        if body.data.has_custom_normals:
            bpy.ops.mesh.customdata_custom_splitnormals_clear()
    for p in body.data.polygons:
        p.use_smooth = True

    # orient: arms along X (widest axis), up = Z, front = -Y (nose/toes side)
    vs = world_verts(body)
    ext = [max(v[i] for v in vs) - min(v[i] for v in vs) for i in range(3)]
    print("raw extents", [round(e, 3) for e in ext])
    if ext[1] > ext[0]:   # arms along Y -> rotate 90° about Z
        body.data.transform(Matrix.Rotation(math.pi / 2, 4, "Z"))
    vs = [v.co.copy() for v in body.data.vertices]
    zmin, zmax = min(v.z for v in vs), max(v.z for v in vs)
    # feet: toes stick out to the front; compare y-extent of the lowest 5% at each side
    low = [v for v in vs if v.z < zmin + 0.05 * (zmax - zmin)]
    cy = sum(v.y for v in vs) / len(vs)
    front_neg = (cy - min(v.y for v in low)) > (max(v.y for v in low) - cy)
    if not front_neg:
        body.data.transform(Matrix.Rotation(math.pi, 4, "Z"))

    # scale to HEIGHT, feet on floor, centred over the hips
    vs = [v.co.copy() for v in body.data.vertices]
    zmin, zmax = min(v.z for v in vs), max(v.z for v in vs)
    s = HEIGHT / (zmax - zmin)
    body.data.transform(Matrix.Scale(s, 4))
    vs = [v.co.copy() for v in body.data.vertices]
    zmin = min(v.z for v in vs)
    torso = [v for v in vs if 0.9 < v.z - zmin < 1.3 and abs(v.x) < 0.25]
    cx = sum(v.x for v in torso) / len(torso)
    cyt = sum(v.y for v in torso) / len(torso)
    body.data.transform(Matrix.Translation((-cx, -cyt + 0.01, -zmin)))
    body.data.update()
    slim_body(body.data, SLIM)

    # reduce to the triangle budget (collapse keeps UVs, so Meshy's texture still fits)
    tris = sum(len(p.vertices) - 2 for p in body.data.polygons)
    if tris > TARGET_TRIS:
        dec = body.modifiers.new("Decimate", "DECIMATE")
        dec.ratio = TARGET_TRIS / tris
        dec.use_collapse_triangulate = True
        apply_modifiers(body)
        print(f"decimated {tris} -> {len(body.data.polygons)} triangles")

    # the prepared mesh on its own (T-pose, front +Z in glTF, textured): input for Meshy's
    # rigging + animation library (tools/meshy3d.py animate)
    for o in scene.objects:
        o.select_set(o is body)
    bpy.ops.export_scene.gltf(filepath=OUT_TPOSE, export_format="GLB", use_selection=True,
                              export_skins=False, export_animations=False, export_yup=True,
                              export_image_format="JPEG", export_jpeg_quality=90)
    print("wrote", OUT_TPOSE)

    # measure the arms: centre line between the shoulder and the hand, fingertip reach
    vs = [v.co.copy() for v in body.data.vertices]
    arm = {}
    for side, sign in (("L", 1), ("R", -1)):
        seg = [v for v in vs if 0.38 < sign * v.x < 0.62]
        arm_z = sorted(v.z for v in seg)[len(seg) // 2]
        seg = [v for v in seg if abs(v.z - arm_z) < 0.12]
        arm[side] = dict(z=(min(v.z for v in seg) + max(v.z for v in seg)) / 2,
                         y=(min(v.y for v in seg) + max(v.y for v in seg)) / 2,
                         tip=max(sign * v.x for v in vs if abs(v.z - arm_z) < 0.15))
    print("arms", {k: {kk: round(vv, 3) for kk, vv in d.items()} for k, d in arm.items()})

    # fit the skeleton's arm chains to the mesh (edit-mode rest pose)
    view_layer.objects.active = rig
    for o in scene.objects:
        o.select_set(o is rig)
    bpy.ops.object.mode_set(mode="EDIT")
    eb = rig.data.edit_bones
    MANNEQUIN_TIP = 0.955   # mannequin fingertip reach (x) at the rig's rest pose
    for side, sign in (("L", 1), ("R", -1)):
        a = arm[side]
        sh = eb[f"DEF-upper_arm.{side}"].head.copy()
        k = (a["tip"] - sign * sh.x) / (MANNEQUIN_TIP - sign * sh.x)
        names = [b.name for b in eb if b.name.endswith(f".{side}") and (
            b.name.startswith(("DEF-upper_arm", "DEF-forearm", "DEF-hand", "DEF-f_", "DEF-thumb")))]
        dz, dy = a["z"] - sh.z, a["y"] - sh.y
        for n in names:
            b = eb[n]
            for attr in ("head", "tail"):
                p = getattr(b, attr)
                setattr(b, attr, Vector((sh.x + (p.x - sh.x) * k, p.y + dy, p.z + dz)))
        sb = eb[f"DEF-shoulder.{side}"]
        sb.tail = eb[f"DEF-upper_arm.{side}"].head.copy()
        sb.tail.x -= sign * 0.0          # shoulder bone ends at the upper-arm head
    bpy.ops.object.mode_set(mode="OBJECT")

    # weights on a watertight proxy, transferred to the real mesh
    proxy = bpy.data.objects.new("WeightProxy", body.data.copy())
    scene.collection.objects.link(proxy)
    rem = proxy.modifiers.new("Remesh", "REMESH")
    rem.mode, rem.voxel_size, rem.adaptivity = "VOXEL", 0.008, 0
    apply_modifiers(proxy)
    proxy.data.materials.clear()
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
    # 4 strongest influences, normalised (glTF skins)
    for v in body.data.vertices:
        ws = sorted(((g.group, g.weight) for g in v.groups), key=lambda t: -t[1])
        keep = [(gi, w) for gi, w in ws[:4] if w > 0.01] or ws[:1]
        total = sum(w for _, w in keep) or 1.0
        for gi, _ in ws:
            body.vertex_groups[gi].remove([v.index])
        for gi, w in keep:
            body.vertex_groups[gi].add([v.index], w / total, "REPLACE")
    # stray bits the proxy missed would hang in mid-air when animated: drop them
    stray = [v for v in body.data.vertices if not v.groups]
    if stray:
        bm = bmesh.new()
        bm.from_mesh(body.data)
        bm.verts.ensure_lookup_table()
        bmesh.ops.delete(bm, geom=[bm.verts[v.index] for v in stray], context="VERTS")
        bm.to_mesh(body.data)
        bm.free()
        print(f"removed {len(stray)} unweighted stray verts")
    unweighted = sum(1 for v in body.data.vertices if not v.groups)
    body.parent = rig
    body.modifiers.new("Armature", "ARMATURE").object = rig
    for p in body.data.polygons:
        p.use_smooth = True
    print(f"{len(body.data.vertices)} verts, {len(body.data.polygons)} faces, unweighted {unweighted}")

    os.makedirs(os.path.dirname(OUT_BLEND), exist_ok=True)
    for a in bpy.data.actions:
        a.use_fake_user = True
    bpy.ops.wm.save_as_mainfile(filepath=OUT_BLEND, compress=True)
    for o in scene.objects:
        o.select_set(o in (body, rig))
    bpy.ops.export_scene.gltf(
        filepath=OUT_GLB, export_format="GLB", use_selection=True,
        export_skins=True, export_animations=True, export_animation_mode="ACTIONS",
        export_texcoords=True, export_normals=True, export_yup=True,
        export_image_format="WEBP", export_jpeg_quality=85,
    )
    print("wrote", OUT_GLB, os.path.getsize(OUT_GLB), "bytes")


main()
