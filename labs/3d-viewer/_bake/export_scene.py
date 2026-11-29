# Runs inside Blender (bake_scene.blend) after the bakes in _bake/maps are done.
# 1) turns the HDR lighting bakes into 8-bit textures (+ per-map strength)
# 2) builds glTF-friendly materials and exports public/scene/radio_scene.glb
# 3) captures a 360° HDR probe for reflections -> public/scene/environment.hdr
# 4) writes the camera presets -> src/sceneData.json
import bpy, json, math, os, shutil
from pathlib import Path
import numpy as np
from mathutils import Matrix, Vector

_REPO_ROOT = Path(__file__).resolve().parents[3]
ROOT = str(_REPO_ROOT / "labs" / "3d-viewer") + "/"
MAPS = ROOT + "_bake/maps/"
MODEL_DIR = str(_REPO_ROOT / "labs" / "3d-model") + "/"
sc = bpy.context.scene

BAKED = {
    # group:           (has rough map, has normal map, constant roughness, specular IOR level)
    "Room_TableTop": (True,  False, None, 0.5),
    "Room_Table":    (True,  False, None, 0.5),
    "Room_Walls":    (False, False, 0.92, 0.5),
    "Room_Window":   (False, False, 0.35, 0.5),
    "Room_Floor":    (False, False, 0.55, 0.5),
    "Radio_Housing": (True,  True,  None, 0.5),
    "Radio_Screen":  (True,  True,  None, 0.06),
}


def load(path, data):
    im = bpy.data.images.load(path, check_existing=False)
    if data:
        im.colorspace_settings.is_data = True
    return im


def lit_to_8bit(name):
    """HDR lighting -> sRGB 8-bit image scaled so its 99.9th percentile maps to 1."""
    src = load(MAPS + f"{name}_lit.exr", data=False)
    w, h = src.size
    a = np.empty(w * h * 4, dtype=np.float32)
    src.pixels.foreach_get(a)
    a = a.reshape(-1, 4)[:, :3]
    nz = a.max(1)
    nz = nz[nz > 0]
    peak = float(np.percentile(nz, 99.9)) if nz.size else 1.0
    # Above ~16 (×√2 exposure) AgX is already pure white, so don't spend 8-bit range on it.
    peak = min(peak, 16.0)
    k = 1.0 / max(peak, 1e-6)
    lin = np.clip(a * k, 0, 1)
    srgb = np.where(lin <= 0.0031308, lin * 12.92, 1.055 * np.power(lin, 1 / 2.4) - 0.055)
    out = bpy.data.images.new(f"{name}_light", w, h, alpha=False, float_buffer=False)
    out.colorspace_settings.name = "sRGB"
    rgba = np.concatenate([srgb, np.ones((srgb.shape[0], 1), np.float32)], 1).astype(np.float32).ravel()
    out.pixels.foreach_set(rgba)
    out.pack()
    bpy.data.images.remove(src)
    return out, 1.0 / k


def export_material(name, light, strength, rough, normal, rough_const, spec):
    m = bpy.data.materials.new("EX_" + name)
    m.use_nodes = True
    nt = m.node_tree
    b = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    b.inputs["Base Color"].default_value = (0, 0, 0, 1)
    b.inputs["Specular IOR Level"].default_value = spec
    t = nt.nodes.new("ShaderNodeTexImage"); t.image = light; t.location = (-500, 0)
    nt.links.new(t.outputs["Color"], b.inputs["Emission Color"])
    b.inputs["Emission Strength"].default_value = strength
    if rough is not None:
        r = nt.nodes.new("ShaderNodeTexImage"); r.image = rough; r.location = (-500, 300)
        nt.links.new(r.outputs["Color"], b.inputs["Roughness"])
    else:
        b.inputs["Roughness"].default_value = rough_const
    if normal is not None:
        n = nt.nodes.new("ShaderNodeTexImage"); n.image = normal; n.location = (-800, -300)
        nm = nt.nodes.new("ShaderNodeNormalMap"); nm.location = (-500, -300)
        nt.links.new(n.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs["Normal"], b.inputs["Normal"])
    return m


def build_materials():
    strengths = {}
    for name, (has_r, has_n, r_const, spec) in BAKED.items():
        light, strength = lit_to_8bit(name)
        rough = load(MAPS + f"{name}_rough.png", True) if has_r else None
        normal = load(MAPS + f"{name}_normal.png", True) if has_n else None
        if rough: rough.pack()
        if normal: normal.pack()
        mat = export_material(name, light, strength, rough, normal, r_const, spec)
        o = bpy.data.objects[name]
        o.data.materials.clear(); o.data.materials.append(mat)
        strengths[name] = round(strength, 4)
    return strengths


def export_glb():
    os.makedirs(ROOT + "public/scene", exist_ok=True)
    for s in bpy.context.selected_objects: s.select_set(False)
    for o in bpy.data.collections["Export"].objects:
        if o.name != "Room_Glass":
            o.select_set(True)
    kw = dict(filepath=ROOT + "public/scene/radio_scene.glb", export_format="GLB", use_selection=True,
              export_tangents=True, export_cameras=False, export_lights=False, export_yup=True,
              export_apply=True)
    try:
        bpy.ops.export_scene.gltf(export_image_format="WEBP", export_image_quality=92, **kw)
    except TypeError:
        bpy.ops.export_scene.gltf(**kw)


RADIO_HERO = Vector((-0.06, -0.02, 0.75))


def capture_probe(path, center=(-0.06, -0.02, 0.80), res=(2048, 1024), samples=256):
    """Equirectangular HDR seen from the radio (radio itself hidden), in three.js orientation."""
    cam_data = bpy.data.cameras.new("Probe"); cam_data.type = "PANO"
    try: cam_data.panorama_type = "EQUIRECTANGULAR"
    except AttributeError: cam_data.cycles.panorama_type = "EQUIRECTANGULAR"
    cam = bpy.data.objects.new("Probe", cam_data); sc.collection.objects.link(cam)
    cam.location = center
    cam.rotation_euler = (math.radians(90), 0, math.radians(-90))  # look along +X, Z up
    radio = [o for o in bpy.data.collections["Export"].objects if o.name.startswith("Radio_")]
    for o in radio: o.visible_camera = False
    win = bpy.data.objects["WindowLight"]; win.visible_camera = True
    prev = (sc.camera, sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage,
            sc.cycles.samples, sc.render.filepath, sc.render.image_settings.file_format, sc.cycles.use_denoising)
    sc.camera = cam
    sc.render.resolution_x, sc.render.resolution_y = res; sc.render.resolution_percentage = 100
    sc.cycles.samples = samples; sc.cycles.use_denoising = True
    sc.render.image_settings.file_format = "HDR"
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    for o in radio: o.visible_camera = True
    win.visible_camera = False
    (sc.camera, sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage,
     sc.cycles.samples, sc.render.filepath, sc.render.image_settings.file_format, sc.cycles.use_denoising) = prev
    bpy.data.objects.remove(cam, do_unlink=True)


def to_three(v):
    return [round(v[0], 5), round(v[2], 5), round(-v[1], 5)]


def radio_matrix(pose):
    loc, rot = pose["loc"], pose["rot"]
    from mathutils import Euler
    return Matrix.Translation(loc) @ Euler(rot, "XYZ").to_matrix().to_4x4()


def write_presets():
    hero_pose = json.loads(bpy.data.objects["Cam_hero"]["radio_pose"])
    M_h = radio_matrix(hero_pose)
    labels = {"hero": "Hero", "detail": "Detail", "topdown": "Top down", "lowangle": "Low angle", "backlit": "Backlit"}
    shots = []
    os.makedirs(ROOT + "public/reference", exist_ok=True)
    for sid, label in labels.items():
        cam = bpy.data.objects["Cam_" + sid]
        pose = json.loads(cam["radio_pose"])
        M = M_h @ radio_matrix(pose).inverted()  # move the shot so the radio sits where it does in the hero
        reframed = not ((Vector(pose["loc"]) - Vector(hero_pose["loc"])).length < 1e-6
                        and all(abs(a - b) < 1e-6 for a, b in zip(pose["rot"], hero_pose["rot"])))
        pos = M @ cam.matrix_world.translation
        aim_obj = bpy.data.objects.get("Cam_" + sid + "_aim")
        if cam.constraints and aim_obj:
            aim = M @ aim_obj.matrix_world.translation
        else:  # unconstrained (top-down): aim 1 m along the view direction
            fwd = cam.matrix_world.to_3x3() @ Vector((0, 0, -1))
            aim = M @ (cam.matrix_world.translation + fwd * (cam.matrix_world.translation.z - 0.75))
        foc = M @ cam.data.dof.focus_object.matrix_world.translation
        ref = MODEL_DIR + f"renders/shot_{sid}.png"
        shutil.copy(ref, ROOT + f"public/reference/shot_{sid}.png")
        shots.append({
            "id": sid, "label": label, "position": to_three(pos), "target": to_three(aim), "focus": to_three(foc),
            "lens": round(cam.data.lens, 2), "fstop": round(cam.data.dof.aperture_fstop, 2),
            "reference": f"reference/shot_{sid}.png", "reframed": reframed,
        })
    data = {"exposure": sc.view_settings.exposure, "render": {"width": sc.render.resolution_x, "height": sc.render.resolution_y},
            "model": "scene/radio_scene.glb", "environment": "scene/environment.hdr", "shots": shots,
            # radio pose in three.js space (yaw about +Y equals Blender's rotation about +Z)
            "radio": {"position": to_three(Vector(hero_pose["loc"])), "yawDeg": round(math.degrees(hero_pose["rot"][2]), 3),
                      "size": [0.22, 0.043, 0.118]}}
    with open(ROOT + "src/sceneData.json", "w") as f:
        json.dump(data, f, indent=2)
    return data
