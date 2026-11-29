"""Export the NF-01 scene for labs/3d-viewer (no bake: real-time PBR materials).

Run inside Blender with nf01_scene.blend open:
    exec(open("/…/labs/3d-model/nf01/export_viewer.py").read())

What it does
  1. Swaps every material for a glTF-friendly twin (plain Principled + image textures),
     exports the device + floor to labs/3d-viewer/public/scene/nf01_scene.glb, then
     restores the Cycles materials (wear group, light linking, … stay untouched).
  2. Writes labs/3d-viewer/src/sceneData.json: camera shots converted to three.js
     space (blender x, y, z -> three x, z, -y), device placement and size.
  3. Optionally renders a Cycles reference image per shot into public/reference/.
"""
import bpy, json, math, os
from mathutils import Vector

ROOT = os.path.abspath(os.path.join(os.path.dirname(bpy.data.filepath), "..", ".."))
TEX = os.path.join(os.path.dirname(bpy.data.filepath), "textures")
VIEWER = os.path.join(ROOT, "3d-viewer")
GLB = os.path.join(VIEWER, "public", "scene", "nf01_scene.glb")
SCENE_JSON = os.path.join(VIEWER, "src", "sceneData.json")
RENDER_REFS = globals().get("RENDER_REFS", True)


def srgb(h):
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c) + (1.0,)


def img(name, cs="Non-Color"):
    i = bpy.data.images.load(os.path.join(TEX, name), check_existing=True)
    i.colorspace_settings.name = cs
    return i


def pmat(name, color=(0.8, 0.8, 0.8, 1), metal=0.0, rough=0.5, **extra):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    b = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(b.outputs[0], out.inputs[0])
    b.inputs["Base Color"].default_value = color
    b.inputs["Metallic"].default_value = metal
    b.inputs["Roughness"].default_value = rough
    for k, v in extra.items():
        b.inputs[k].default_value = v
    return m, nt, b


def build_gltf_materials():
    mats = {}
    # brushed gunmetal: textures pre-darkened / pre-remapped (see textures/metal_gunmetal_*.jpg)
    m, nt, b = pmat("GLTF_Gunmetal", metal=1.0)
    uv = nt.nodes.new("ShaderNodeUVMap"); uv.uv_map = "UVMap"
    col = nt.nodes.new("ShaderNodeTexImage"); col.image = img("metal_gunmetal_color.jpg", "sRGB")
    rou = nt.nodes.new("ShaderNodeTexImage"); rou.image = img("metal_gunmetal_rough.jpg")
    nor = nt.nodes.new("ShaderNodeTexImage"); nor.image = img("Metal009/Metal009_2K-JPG_NormalGL.jpg")
    for t in (col, rou, nor):
        nt.links.new(uv.outputs[0], t.inputs[0])
    nt.links.new(col.outputs[0], b.inputs["Base Color"])
    nt.links.new(rou.outputs[0], b.inputs["Roughness"])
    nm = nt.nodes.new("ShaderNodeNormalMap"); nm.inputs["Strength"].default_value = 0.35
    nt.links.new(nor.outputs[0], nm.inputs["Color"]); nt.links.new(nm.outputs[0], b.inputs["Normal"])
    mats["M_BrushedAluminium"] = m
    mats["M_Engrave"] = pmat("GLTF_Engrave", (0.06, 0.062, 0.066, 1), 1.0, 0.6)[0]
    # keys: frosted translucent plastic (the viewer adds the inner glow)
    mats.update({f"M_Key_{i}": pmat("GLTF_KeyPlastic", srgb("#c9c9c4"), 0.0, 0.42)[0] for i in range(1, 7)})
    mats["M_KeyInk"] = pmat("GLTF_KeyInk", (0.012, 0.012, 0.012, 1), 0.0, 0.45)[0]
    mats["M_Ink"] = pmat("GLTF_Ink", srgb("#e8e8e4"), 0.0, 0.45)[0]
    mats["M_BlackAnodized"] = pmat("GLTF_BlackAnodized", srgb("#141416"), 1.0, 0.32)[0]
    mats["M_Chrome"] = pmat("GLTF_Chrome", srgb("#c9cbcf"), 1.0, 0.22)[0]
    mats["M_Collar"] = pmat("GLTF_Collar", (0.03, 0.03, 0.032, 1), 1.0, 0.38)[0]
    mats["M_Screw"] = pmat("GLTF_Screw", srgb("#b9bbbe"), 1.0, 0.25)[0]
    mats["M_Base"] = pmat("GLTF_Base", srgb("#1a1b1d"), 0.6, 0.45)[0]
    mats["M_Led"] = pmat("GLTF_Led", (0.01, 0.008, 0.008, 1), 0.0, 0.15)[0]
    mats["M_ScreenBezel"] = pmat("GLTF_ScreenBezel", (0.004, 0.004, 0.004, 1), 0.0, 0.3)[0]
    # live screen + glass are replaced in the viewer; keep sane fallbacks
    m, nt, b = pmat("GLTF_LiveScreen", (0, 0, 0, 1), 0.0, 0.35)
    t = nt.nodes.new("ShaderNodeTexImage"); t.image = bpy.data.images["ScreenPlaceholder_3x2"]
    nt.links.new(t.outputs[0], b.inputs["Emission Color"]); b.inputs["Emission Strength"].default_value = 1.0
    mats["M_LiveScreen"] = m
    mats["M_DisplayGlass"] = pmat("GLTF_DisplayGlass", (0.95, 0.97, 0.98, 1), 0.0, 0.03,
                                  **{"Transmission Weight": 1.0, "IOR": 1.52})[0]
    # tiled floor with glyphs (4K web copy), same tiling as the Cycles floor
    m, nt, b = pmat("GLTF_Floor", rough=0.82)
    uv = nt.nodes.new("ShaderNodeUVMap"); uv.uv_map = "UVMap"
    mp = nt.nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (2.0, 2.0, 1.0)
    mp.inputs["Location"].default_value = (-0.16667, -0.16667, 0)
    t = nt.nodes.new("ShaderNodeTexImage"); t.image = img("floor_tiles_glyphs_4k.jpg", "sRGB")
    nt.links.new(uv.outputs[0], mp.inputs[0]); nt.links.new(mp.outputs[0], t.inputs[0])
    nt.links.new(t.outputs[0], b.inputs["Base Color"])
    mats["M_Floor"] = m
    return mats


def export_glb():
    mats = build_gltf_materials()
    objs = list(bpy.data.collections["NF01_Device"].all_objects) + [bpy.data.objects["Room_Floor"]]
    saved = []
    for o in objs:
        if o.type != "MESH":
            continue
        for i, slot in enumerate(o.material_slots):
            if slot.material and slot.material.name in mats:
                saved.append((o, i, slot.material, slot.link))
                slot.link = "OBJECT"  # object-level override: mesh materials untouched
                slot.material = mats[saved[-1][2].name]
    try:
        for o in bpy.context.view_layer.objects:
            o.select_set(False)
        for o in objs:
            o.select_set(True)
        bpy.ops.export_scene.gltf(
            filepath=GLB, export_format="GLB", use_selection=True, export_apply=True,
            export_cameras=False, export_lights=False, export_image_format="JPEG",
            export_jpeg_quality=88, export_texcoords=True, export_normals=True, export_tangents=False,
        )
    finally:
        for o, i, mat, link in saved:
            o.material_slots[i].material = None
            o.material_slots[i].link = link
    print("GLB", GLB, round(os.path.getsize(GLB) / 1e6, 1), "MB")


def three(v):
    return [round(v[0], 4), round(v[2], 4), round(-v[1], 4)]


def orbit(target, az_deg, el_deg, dist):
    az, el = math.radians(az_deg), math.radians(el_deg)
    t = Vector(target)
    return t + dist * Vector((math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)))


def make_shots():
    cam = bpy.data.objects["Cam_Hero"]
    tgt = bpy.data.objects["Cam_Hero_Target"].location
    shots = [dict(id="hero", label="Hero", pos=cam.location.copy(), target=tgt.copy(), focus=Vector((0.0, -0.02, 0.04)),
                  lens=cam.data.lens, fstop=8.0)]
    screen = Vector((-0.022, -0.022, 0.05))
    knobs = Vector((0.113, -0.006, 0.06))
    defs = [
        ("detail", "Detail", Vector((0.03, -0.02, 0.05)), -24, 48, 0.62, 85, 4.0, screen),
        ("topdown", "Top down", Vector((0.0, 0.0, 0.03)), 0, 89.4, 1.05, 70, 8.0, Vector((0, 0, 0.04))),
        ("lowangle", "Low angle", Vector((0.0, 0.0, 0.035)), 28, 11, 0.78, 60, 2.8, knobs),
        ("side", "Side", Vector((-0.15, 0.0, 0.028)), -78, 14, 0.62, 70, 4.0, Vector((-0.15, -0.012, 0.02))),
    ]
    for sid, label, t, az, el, dist, lens, fs, focus in defs:
        shots.append(dict(id=sid, label=label, pos=orbit(t, az, el, dist), target=t, focus=focus, lens=lens, fstop=fs))
    return shots


def render_reference(shot):
    scn = bpy.context.scene
    cam_data = bpy.data.cameras.new("Ref_" + shot["id"])
    cam_data.lens = shot["lens"]; cam_data.sensor_width = 36; cam_data.sensor_fit = "HORIZONTAL"
    cam_data.dof.use_dof = True; cam_data.dof.aperture_fstop = shot["fstop"]
    cam_data.clip_start = 0.02
    cam = bpy.data.objects.new("Ref_" + shot["id"], cam_data)
    scn.collection.objects.link(cam)
    cam.location = shot["pos"]
    cam.rotation_euler = (shot["target"] - shot["pos"]).to_track_quat("-Z", "Y").to_euler()
    cam_data.dof.focus_distance = (shot["focus"] - shot["pos"]).length
    old_cam, old_path, old_samples = scn.camera, scn.render.filepath, scn.cycles.samples
    scn.camera = cam
    scn.cycles.samples = 96
    scn.render.filepath = os.path.join(VIEWER, "public", "reference", f"nf01_{shot['id']}.png")
    try:
        bpy.ops.render.render(write_still=True)
    finally:
        scn.camera, scn.render.filepath, scn.cycles.samples = old_cam, old_path, old_samples
        bpy.data.objects.remove(cam)
        bpy.data.cameras.remove(cam_data)


def write_scene_json(shots):
    data = {
        "exposure": round(bpy.context.scene.view_settings.exposure, 3),
        "render": {"width": bpy.context.scene.render.resolution_x, "height": bpy.context.scene.render.resolution_y},
        "model": "scene/nf01_scene.glb",
        "environment": "scene/nf01_studio.hdr",
        "shots": [
            {"id": s["id"], "label": s["label"], "position": three(s["pos"]), "target": three(s["target"]),
             "focus": three(s["focus"]), "lens": round(s["lens"], 1), "fstop": s["fstop"],
             "reference": f"reference/nf01_{s['id']}.png"}
            for s in shots
        ],
        # device stands at the origin on the floor, front toward three.js +Z
        "radio": {"position": [0.0, 0.0, 0.0], "yawDeg": 0.0, "size": [0.30, 0.061, 0.256]},
    }
    with open(SCENE_JSON, "w") as f:
        json.dump(data, f, indent=1)
    print("wrote", SCENE_JSON)


export_glb()
shots = make_shots()
write_scene_json(shots)
if RENDER_REFS:
    for s in shots:
        render_reference(s)
bpy.ops.wm.save_mainfile()
print("done")
