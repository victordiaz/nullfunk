"""Render the NF-01 poster image from labs/3d-model/nf01/nf01_scene.blend (headless).

    blender -b labs/3d-model/nf01/nf01_scene.blend --python labs/poster/render_poster.py -- \
        --out labs/poster/poster_render.png --scale 100 --samples 256

The .blend is not modified: the screen texture, camera and lights are changed in memory only.
"""
import math
import os
import sys

import bpy
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
args = dict(zip(argv[::2], argv[1::2]))
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.abspath(args.get("--out", os.path.join(HERE, "poster_render.png")))
SCALE = int(args.get("--scale", "100"))
SAMPLES = int(args.get("--samples", "256"))
SCREEN = os.path.join(HERE, "screen-mono-deck-2048.png")

sc = bpy.context.scene

# ── live screen: the app's Mono Deck mode ─────────────────────────────────────
mat = bpy.data.materials["M_LiveScreen"]
for n in mat.node_tree.nodes:
    if n.type == "TEX_IMAGE":
        n.image = bpy.data.images.load(SCREEN, check_existing=True)

# ── device bounds (world space) ───────────────────────────────────────────────
dev = [o for o in sc.objects if o.type == "MESH" and not o.name.startswith(("Room_",))]
pts = [o.matrix_world @ Vector(c) for o in dev for c in o.bound_box]
lo = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
hi = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
centre = (lo + hi) / 2
print("DEVICE", tuple(round(v, 3) for v in lo), tuple(round(v, 3) for v in hi))

# ── poster camera: low three-quarter from the front-right, portrait 2:3 ───────
cam_data = bpy.data.cameras.new("Cam_Poster")
cam_data.lens = float(args.get("--lens", "58"))
cam_data.sensor_width = 36
cam_data.shift_y = float(args.get("--shift", "0.17"))  # device sits low, sky for the title
cam_data.dof.use_dof = True
cam_data.dof.aperture_fstop = float(args.get("--fstop", "4.0"))
cam = bpy.data.objects.new("Cam_Poster", cam_data)
sc.collection.objects.link(cam)
az = math.radians(float(args.get("--az", "-38")))   # around the device, 0 = straight on
el = math.radians(float(args.get("--el", "17")))    # height above the table
dist = float(args.get("--dist", "0.95"))
target = centre + Vector((float(args.get("--tx", "0")), float(args.get("--tyy", "0")), float(args.get("--ty", "-0.004"))))
cam.location = target + Vector((math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el))) * dist
up = "Y" if el < math.radians(80) else "Y"
q = (target - cam.location).to_track_quat("-Z", up)
from mathutils import Quaternion
roll = math.radians(float(args.get("--roll", "0")))
q = q @ Quaternion((0, 0, 1), roll)
cam.rotation_euler = q.to_euler()
cam_data.dof.focus_distance = (target - cam.location).length - 0.04
sc.camera = cam

# ── light: darker, more dramatic; keep the rim, cut the fills ────────────────
for name, k in (("Light_FillLeft", 0.3), ("Light_SideCardFront", 0.45), ("Light_SideCardLeft", 0.7),
                ("Light_TopSoftbox", 0.85), ("Light_RimBack", 1.9)):
    if name in bpy.data.objects:
        bpy.data.objects[name].data.energy *= k
if sc.world and sc.world.use_nodes:
    for n in sc.world.node_tree.nodes:
        if n.type == "BACKGROUND":
            n.inputs["Strength"].default_value *= 0.55

sc.view_settings.exposure = float(args.get("--exposure", "-0.45"))

# paper version: floor only catches the shadow, background transparent
if args.get("--catcher") == "1":
    floor = bpy.data.objects.get("Room_Floor")
    if floor:
        floor.is_shadow_catcher = True
    sc.render.film_transparent = True

# ── render ────────────────────────────────────────────────────────────────────
r = sc.render
r.resolution_x, r.resolution_y, r.resolution_percentage = 1600, 2400, SCALE
r.image_settings.file_format = "PNG"
r.image_settings.color_depth = "16"
r.filepath = OUT
sc.cycles.samples = SAMPLES
sc.cycles.use_denoising = True
try:
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = "METAL"
    prefs.get_devices()
    for d in prefs.devices:
        d.use = True
    sc.cycles.device = "GPU"
except Exception as e:  # noqa: BLE001
    print("GPU unavailable, CPU render:", e)
bpy.ops.render.render(write_still=True)
print("WROTE", OUT)
