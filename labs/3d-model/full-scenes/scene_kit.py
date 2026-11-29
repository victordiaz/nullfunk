import bpy, bmesh, math, os
from pathlib import Path
from mathutils import Matrix, Vector

ROOT = str(Path(__file__).resolve().parents[3])
TEX_DIR = f"{ROOT}/labs/3d-model/textures"
BAKED_DIR = f"{ROOT}/labs/3d-model/full-scenes/textures"
VAR_DIR = f"{ROOT}/labs/3d-model/variations"
CHAR_DIR = f"{ROOT}/labs/3d-model/characters"
OUT_BLEND_DIR = f"{ROOT}/labs/3d-model/full-scenes"
OUT_RENDER_DIR = f"{ROOT}/labs/inspiration/full-scenes/renders"

from contextlib import nullcontext

def get_view3d_override():
    wins = bpy.context.window_manager.windows
    if not wins:
        return nullcontext()
    win = wins[0]
    area = next((a for a in win.screen.areas if a.type == "VIEW_3D"), win.screen.areas[0])
    return bpy.context.temp_override(window=win, area=area)

def init_cycles_scene(res_x=1440, res_y=900, samples=96, hdri_strength=0.35, hdri_rot_z=0.0, exposure=0.0):
    bpy.ops.wm.read_homefile(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = samples
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.02
    scene.cycles.use_denoising = True
    try:
        prefs = bpy.context.preferences.addons["cycles"].preferences
        prefs.compute_device_type = "METAL"
        prefs.get_devices()
        for dev in prefs.devices:
            dev.use = True
        scene.cycles.device = "GPU"
    except Exception:
        scene.cycles.device = "CPU"

    scene.render.resolution_x = res_x
    scene.render.resolution_y = res_y
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"

    # AgX cinematic tone mapping
    for vt in ("AgX", "Filmic", "Standard"):
        try:
            scene.view_settings.view_transform = vt
            break
        except Exception:
            pass
    for look in ("AgX - Medium High Contrast", "AgX - Base Contrast", "None"):
        try:
            scene.view_settings.look = look
            break
        except Exception:
            pass
    scene.view_settings.exposure = exposure

    # Real Poly Haven HDRI world
    world = bpy.data.worlds.new("StudioHDRI")
    scene.world = world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputWorld")
    bg = nt.nodes.new("ShaderNodeBackground")
    bg.inputs[1].default_value = hdri_strength
    nt.links.new(bg.outputs[0], out.inputs[0])

    hdri_path = f"{TEX_DIR}/lebombo_2k.hdr"
    if os.path.exists(hdri_path):
        tc = nt.nodes.new("ShaderNodeTexCoord")
        mp = nt.nodes.new("ShaderNodeMapping")
        mp.inputs["Rotation"].default_value = (0.0, 0.0, math.radians(hdri_rot_z))
        env = nt.nodes.new("ShaderNodeTexEnvironment")
        env.image = bpy.data.images.load(hdri_path, check_existing=True)
        nt.links.new(tc.outputs["Generated"], mp.inputs[0])
        nt.links.new(mp.outputs[0], env.inputs[0])
        nt.links.new(env.outputs[0], bg.inputs[0])
    else:
        bg.inputs[0].default_value = (0.08, 0.085, 0.095, 1.0)
    return scene

def make_pbr_mat(name, color=(0.5, 0.5, 0.5), metallic=0.0, roughness=0.45, coat=0.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = (*color, 1.0)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if coat > 0 and "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat
    return m

def make_concrete_mat(name="ConcreteGallery", tint=(0.66, 0.65, 0.63), scale=2.5, roughness_boost=0.12):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    tc = nt.nodes.new("ShaderNodeTexCoord")
    mp = nt.nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (scale, scale, scale)
    nt.links.new(tc.outputs["Object"], mp.inputs[0])

    diff_p = f"{TEX_DIR}/white_plaster_02_diff_2k.jpg"
    rough_p = f"{TEX_DIR}/white_plaster_02_rough_2k.jpg"
    nor_p = f"{TEX_DIR}/white_plaster_02_nor_gl_2k.jpg"

    if os.path.exists(diff_p):
        t_diff = nt.nodes.new("ShaderNodeTexImage")
        t_diff.image = bpy.data.images.load(diff_p, check_existing=True)
        t_diff.projection = "BOX"
        t_diff.projection_blend = 0.25
        nt.links.new(mp.outputs[0], t_diff.inputs[0])

        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs[0].default_value = 1.0
        mix.inputs[7].default_value = (*tint, 1.0)
        nt.links.new(t_diff.outputs[0], mix.inputs[6])
        nt.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
    else:
        bsdf.inputs["Base Color"].default_value = (*tint, 1.0)

    if os.path.exists(rough_p):
        t_r = nt.nodes.new("ShaderNodeTexImage")
        t_r.image = bpy.data.images.load(rough_p, check_existing=True)
        t_r.image.colorspace_settings.name = "Non-Color"
        t_r.projection = "BOX"
        nt.links.new(mp.outputs[0], t_r.inputs[0])
        add = nt.nodes.new("ShaderNodeMath")
        add.operation = "ADD"
        add.use_clamp = True
        add.inputs[1].default_value = roughness_boost
        nt.links.new(t_r.outputs[0], add.inputs[0])
        nt.links.new(add.outputs[0], bsdf.inputs["Roughness"])

    if os.path.exists(nor_p):
        t_n = nt.nodes.new("ShaderNodeTexImage")
        t_n.image = bpy.data.images.load(nor_p, check_existing=True)
        t_n.image.colorspace_settings.name = "Non-Color"
        t_n.projection = "BOX"
        nt.links.new(mp.outputs[0], t_n.inputs[0])
        nm = nt.nodes.new("ShaderNodeNormalMap")
        nm.inputs["Strength"].default_value = 0.45
        nt.links.new(t_n.outputs[0], nm.inputs["Color"])
        nt.links.new(nm.outputs[0], bsdf.inputs["Normal"])
    return m

def make_decal_mat(name, png_path, emission_strength=1.2, use_emission=True):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(png_path, check_existing=True)
    tex.extension = "CLIP"
    transp = nt.nodes.new("ShaderNodeBsdfTransparent")
    mix = nt.nodes.new("ShaderNodeMixShader")
    if use_emission:
        em = nt.nodes.new("ShaderNodeEmission")
        em.inputs["Strength"].default_value = emission_strength
        nt.links.new(tex.outputs["Color"], em.inputs["Color"])
        nt.links.new(em.outputs[0], mix.inputs[2])
    else:
        bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
        bsdf.inputs["Roughness"].default_value = 0.72
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
        nt.links.new(bsdf.outputs[0], mix.inputs[2])
    nt.links.new(tex.outputs["Alpha"], mix.inputs["Fac"])
    nt.links.new(transp.outputs[0], mix.inputs[1])
    nt.links.new(mix.outputs[0], out.inputs[0])
    return m

def make_box(scene, name, size, loc, mat, bevel_w=0.0, bevel_seg=3):
    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Diagonal((size[0], size[1], size[2], 1.0)))
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.location = loc
    obj.data.materials.append(mat)
    scene.collection.objects.link(obj)
    if bevel_w > 0:
        mod = obj.modifiers.new("Bevel", "BEVEL")
        mod.width = bevel_w
        mod.segments = bevel_seg
    return obj

def make_plane(scene, name, w, h, loc, rot_deg, mat):
    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    v0 = bm.verts.new((-w/2, -h/2, 0))
    v1 = bm.verts.new(( w/2, -h/2, 0))
    v2 = bm.verts.new(( w/2,  h/2, 0))
    v3 = bm.verts.new((-w/2,  h/2, 0))
    f = bm.faces.new((v0, v1, v2, v3))
    uv_layer = bm.loops.layers.uv.new("UVMap")
    uvs = [(0, 0), (1, 0), (1, 1), (0, 1)]
    for loop, uv in zip(f.loops, uvs):
        loop[uv_layer].uv = uv
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.location = loc
    obj.rotation_euler = tuple(math.radians(a) for a in rot_deg)
    obj.data.materials.append(mat)
    scene.collection.objects.link(obj)
    return obj

def make_cyclorama(scene, name, width, depth, height, radius, mat):
    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    segs = 20
    profile = [(-depth * 0.55, 0.0)]
    y_curve_start = depth * 0.45 - radius
    profile.append((y_curve_start, 0.0))
    for i in range(1, segs + 1):
        a = -math.pi / 2 + (i / segs) * (math.pi / 2)
        profile.append((y_curve_start + math.cos(a) * radius, radius + math.sin(a) * radius))
    profile.append((depth * 0.45, height))

    rings = []
    for y, z in profile:
        v_l = bm.verts.new((-width / 2, y, z))
        v_r = bm.verts.new(( width / 2, y, z))
        rings.append((v_l, v_r))
    for i in range(len(rings) - 1):
        bm.faces.new((rings[i][0], rings[i][1], rings[i+1][1], rings[i+1][0]))
    bm.to_mesh(mesh)
    bm.free()
    for p in mesh.polygons:
        p.use_smooth = True
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    scene.collection.objects.link(obj)
    return obj

def import_device_with_ui(scene, glb_name, ui_png_name, loc=(0, 0, 0), rot_deg=(0, 0, 0), scale=1.0, screen_axis="Z", em_strength=1.65):
    before = set(scene.objects)
    with get_view3d_override():
        bpy.ops.import_scene.gltf(filepath=f"{VAR_DIR}/{glb_name}")
    added = [o for o in scene.objects if o not in before]
    roots = [o for o in added if o.parent is None]
    holder = bpy.data.objects.new(f"Device_{glb_name}", None)
    scene.collection.objects.link(holder)
    for r in roots:
        r.parent = holder
    holder.location = loc
    holder.rotation_euler = tuple(math.radians(a) for a in rot_deg)
    holder.scale = (scale, scale, scale)

    # Apply crisp baked UI texture to the Screen mesh with clean planar UVs
    ui_path = f"{BAKED_DIR}/{ui_png_name}"
    for o in added:
        if o.type == "MESH" and "Screen" in o.name and "Bezel" not in o.name:
            bm = bmesh.new()
            bm.from_mesh(o.data)
            uv_layer = bm.loops.layers.uv.verify()
            xs = [v.co.x for v in bm.verts]
            ys = [v.co.y for v in bm.verts]
            zs = [v.co.z for v in bm.verts]
            min_x, max_x = min(xs), max(xs)
            min_y, max_y = min(ys), max(ys)
            min_z, max_z = min(zs), max(zs)
            dx = max(1e-6, max_x - min_x)
            dy = max(1e-6, max_y - min_y)
            dz = max(1e-6, max_z - min_z)
            for f in bm.faces:
                for loop in f.loops:
                    v = loop.vert.co
                    if screen_axis == "Y":
                        u = (v.x - min_x) / dx
                        vv = (v.z - min_z) / dz
                    else:
                        u = (v.x - min_x) / dx
                        vv = (v.y - min_y) / dy
                    loop[uv_layer].uv = (u, vv)
            bm.to_mesh(o.data)
            bm.free()

            mat = bpy.data.materials.new(f"BakedUI_{ui_png_name}")
            mat.use_nodes = True
            nt = mat.node_tree
            bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
            tex = nt.nodes.new("ShaderNodeTexImage")
            tex.image = bpy.data.images.load(ui_path, check_existing=True)
            bsdf.inputs["Base Color"].default_value = (0.015, 0.015, 0.018, 1.0)
            bsdf.inputs["Roughness"].default_value = 0.08
            if "Coat Weight" in bsdf.inputs:
                bsdf.inputs["Coat Weight"].default_value = 0.6
            if "Emission Color" in bsdf.inputs:
                nt.links.new(tex.outputs["Color"], bsdf.inputs["Emission Color"])
                bsdf.inputs["Emission Strength"].default_value = em_strength
            o.data.materials.clear()
            o.data.materials.append(mat)
    return holder

def import_character(scene, name, glb_rel_path, target_loc=(0, 0, 0), rot_z_deg=0.0):
    before = set(scene.objects)
    with get_view3d_override():
        bpy.ops.import_scene.gltf(filepath=f"{CHAR_DIR}/{glb_rel_path}")
    added = [o for o in scene.objects if o not in before]
    # Remove helper Icosphere bone shapes
    to_remove = [o for o in added if o.type == "MESH" and "Icosphere" in o.name]
    for r in to_remove:
        bpy.data.objects.remove(r, do_unlink=True)
        added.remove(r)

    bpy.context.view_layer.update()
    meshes = [o for o in added if o.type == "MESH"]
    pts = [m.matrix_world @ Vector(v) for m in meshes for v in m.bound_box]
    min_x = min(p.x for p in pts); max_x = max(p.x for p in pts)
    min_y = min(p.y for p in pts); max_y = max(p.y for p in pts)
    min_z = min(p.z for p in pts)
    cx = (min_x + max_x) / 2.0
    cy = (min_y + max_y) / 2.0

    # Create clean pivot at feet center (cx, cy, min_z)
    pivot = bpy.data.objects.new(f"Char_{name}", None)
    pivot.location = (cx, cy, min_z)
    scene.collection.objects.link(pivot)
    bpy.context.view_layer.update()

    roots = [o for o in added if o.parent is None]
    for r in roots:
        mw = r.matrix_world.copy()
        r.parent = pivot
        r.matrix_world = mw

    pivot.location = target_loc
    pivot.rotation_euler = (0.0, 0.0, math.radians(rot_z_deg))

    # Refine character material roughness slightly so they don't look plastic under studio lights
    for m in meshes:
        for mat in m.data.materials:
            if mat and mat.use_nodes:
                for n in mat.node_tree.nodes:
                    if n.type == "BSDF_PRINCIPLED":
                        if not n.inputs["Roughness"].is_linked:
                            n.inputs["Roughness"].default_value = max(0.58, n.inputs["Roughness"].default_value)
    return pivot

def add_area_light(scene, name, loc, target_loc, energy, size, size_y=None, color=(1, 1, 1)):
    ld = bpy.data.lights.new(name, type="AREA")
    ld.energy = energy
    ld.shape = "RECTANGLE" if size_y else "SQUARE"
    ld.size = size
    if size_y:
        ld.size_y = size_y
    ld.color = color
    lo = bpy.data.objects.new(name, ld)
    lo.location = loc
    scene.collection.objects.link(lo)
    direction = Vector(target_loc) - Vector(loc)
    lo.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    return lo

def add_camera(scene, name, loc, target_loc, lens=55, fstop=2.8, use_dof=True):
    cd = bpy.data.cameras.new(name)
    cd.lens = lens
    cam = bpy.data.objects.new(name, cd)
    cam.location = loc
    scene.collection.objects.link(cam)
    tgt = bpy.data.objects.new(f"{name}_Target", None)
    tgt.location = target_loc
    scene.collection.objects.link(tgt)
    tr = cam.constraints.new("TRACK_TO")
    tr.target = tgt
    tr.track_axis = "TRACK_NEGATIVE_Z"
    tr.up_axis = "UP_Y"
    if use_dof:
        cd.dof.use_dof = True
        cd.dof.focus_object = tgt
        cd.dof.aperture_fstop = fstop
    return cam
