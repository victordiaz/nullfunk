"""Bake all Cycles procedural + wear PBR textures & AO for NF-01 and export to apps/web.

Run inside Blender with nf01_scene.blend open:
    exec(open("/.../labs/3d-model/nf01/bake_and_export.py").read())

Bakes 3 high-res PBR sets (BaseColor, Metallic, Roughness, Normal, AO):
  1. Radio_Body      (2048x2048) — brushed gunmetal + NF01_Wear + engrave
  2. NF01_Hardware   (2048x2048) — base, bezel, knobs, collars, screws, jack, keys
  3. Room_Floor      (4096x4096 BaseColor, 2048x2048 Roughness/Normal/AO) — glyphs + concrete + contact AO

Uses Emission-pass baking for BaseColor/Metallic/Roughness so Metallic=1.0 surfaces
bake with 100% accuracy (avoiding Cycles' black-metal diffuse bake limitation).
Restores all original Cycles materials cleanly after export.
"""
import os
import time
import bpy

SCRIPT_DIR = os.path.dirname(bpy.data.filepath)
REPO_ROOT = os.path.abspath(os.path.join(SCRIPT_DIR, "..", "..", ".."))
BAKED_DIR = os.path.join(SCRIPT_DIR, "baked")
WEB_GLB = os.path.join(REPO_ROOT, "apps", "web", "public", "scene", "nf01_scene.glb")
VIEWER_GLB = os.path.join(REPO_ROOT, "labs", "3d-viewer", "public", "scene", "nf01_scene.glb")

os.makedirs(BAKED_DIR, exist_ok=True)

BODY_OBJS = ["Radio_Body"]
HARDWARE_OBJS = [
    "Radio_Base",
    "Radio_ScreenBezel",
    "Knob0",
    "Knob1",
    "Knob0_Collar",
    "Knob1_Collar",
    "Screw_1",
    "Screw_2",
    "Screw_3",
    "Screw_4",
    "Screw_1_Well",
    "Screw_2_Well",
    "Screw_3_Well",
    "Screw_4_Well",
    "Jack_Nut",
    "Jack_Bushing",
    "Jack_Insulator",
    "Jack_Socket",
    "Key_1",
    "Key_2",
    "Key_3",
    "Key_4",
    "Key_5",
    "Key_6",
]
FLOOR_OBJS = ["Room_Floor"]


def fix_image_paths():
    """Remap any hardcoded author paths (e.g. /Users/.../techno-oligarchs/...) to REPO_ROOT and reload."""
    fixed = 0
    missing = []
    marker = "/techno-oligarchs/"
    for img in bpy.data.images:
        fp = img.filepath
        if not fp:
            continue
        abs_fp = bpy.path.abspath(fp)
        if os.path.isfile(abs_fp):
            continue
        if marker in fp:
            rel = fp.split(marker, 1)[1]
            candidate = os.path.join(REPO_ROOT, rel)
            if os.path.isfile(candidate):
                img.filepath = bpy.path.relpath(candidate)
                img.reload()
                fixed += 1
                continue
        missing.append((img.name, fp))
    print(f"[bake] Remapped {fixed} image paths to {REPO_ROOT} (remaining missing: {len(missing)})")
    if missing:
        print("[bake] Still missing:", missing)
    return fixed, missing


def enable_gpu():
    scn = bpy.context.scene
    scn.render.engine = "CYCLES"
    prefs = bpy.context.preferences.addons["cycles"].preferences
    for backend in ("OPTIX", "CUDA"):
        try:
            prefs.compute_device_type = backend
            prefs.get_devices()
            gpu_found = False
            for d in prefs.devices:
                if d.type == backend:
                    d.use = True
                    gpu_found = True
                else:
                    d.use = False
            if gpu_found:
                scn.cycles.device = "GPU"
                print(f"[bake] Using Cycles GPU ({backend})")
                return backend
        except Exception:
            continue
    scn.cycles.device = "CPU"
    print("[bake] Falling back to Cycles CPU")
    return "CPU"


def ensure_bake_uvs(obj_names, repack_atlas=False):
    """Ensure BakeUV is active (bake target) and UVMap is active_render (shader source)."""
    objs = [bpy.data.objects[n] for n in obj_names if n in bpy.data.objects]
    for o in objs:
        me = o.data
        if "BakeUV" not in me.uv_layers:
            me.uv_layers.new(name="BakeUV")
        if "UVMap" in me.uv_layers:
            me.uv_layers["UVMap"].active_render = True
        me.uv_layers.active = me.uv_layers["BakeUV"]

    if repack_atlas and objs:
        # Pack all hardware objects together into one non-overlapping 0..1 BakeUV atlas
        bpy.ops.object.mode_set(mode="OBJECT")
        bpy.ops.object.select_all(action="DESELECT")
        for o in objs:
            o.select_set(True)
        bpy.context.view_layer.objects.active = objs[0]
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.select_all(action="SELECT")
        bpy.ops.uv.pack_islands(margin=0.008, rotate=True, scale=True)
        bpy.ops.object.mode_set(mode="OBJECT")
        # Re-assert UVMap as active_render and BakeUV as active
        for o in objs:
            me = o.data
            if "UVMap" in me.uv_layers:
                me.uv_layers["UVMap"].active_render = True
            me.uv_layers.active = me.uv_layers["BakeUV"]
    return objs


def make_image(name, size, is_data=False):
    old = bpy.data.images.get(name)
    if old:
        bpy.data.images.remove(old)
    img = bpy.data.images.new(name, width=size, height=size, alpha=False, float_buffer=False)
    img.colorspace_settings.name = "Non-Color" if is_data else "sRGB"
    return img


def get_unique_materials(objs):
    mats = []
    seen = set()
    for o in objs:
        for slot in o.material_slots:
            m = slot.material
            if m and m.use_nodes and m.name not in seen:
                seen.add(m.name)
                mats.append(m)
    return mats


def save_and_setup_channel_emit(mats, channel_name, target_img):
    """Temporarily route Principled BSDF's `channel_name` into an Emission node for exact baking."""
    backups = []
    for m in mats:
        nt = m.node_tree
        out = next((n for n in nt.nodes if n.type == "OUTPUT_MATERIAL" and n.is_active_output), None)
        if not out:
            out = next((n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"), None)
        principled = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if not out or not principled or channel_name not in principled.inputs:
            continue

        orig_surface_from = out.inputs["Surface"].links[0].from_socket if out.inputs["Surface"].is_linked else None
        emit = nt.nodes.new("ShaderNodeEmission")
        emit.name = "__BAKE_EMIT__"
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.name = "__BAKE_TARGET__"
        tex.image = target_img

        inp = principled.inputs[channel_name]
        if inp.is_linked:
            nt.links.new(inp.links[0].from_socket, emit.inputs["Color"])
        else:
            val = inp.default_value
            if hasattr(val, "__len__"):
                emit.inputs["Color"].default_value = (val[0], val[1], val[2], 1.0)
            else:
                emit.inputs["Color"].default_value = (val, val, val, 1.0)

        for l in list(out.inputs["Surface"].links):
            nt.links.remove(l)
        nt.links.new(emit.outputs["Emission"], out.inputs["Surface"])

        for n in nt.nodes:
            n.select = False
        tex.select = True
        nt.nodes.active = tex
        backups.append((m, out, orig_surface_from, [emit, tex]))
    return backups


def setup_direct_bake_target(mats, target_img):
    """Add an active Image Texture node for NORMAL or AO bakes without modifying shader links."""
    backups = []
    for m in mats:
        nt = m.node_tree
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.name = "__BAKE_TARGET__"
        tex.image = target_img
        for n in nt.nodes:
            n.select = False
        tex.select = True
        nt.nodes.active = tex
        backups.append((m, None, None, [tex]))
    return backups


def restore_materials(backups):
    for m, out, orig_surface_from, created in backups:
        nt = m.node_tree
        if out is not None:
            for l in list(out.inputs["Surface"].links):
                nt.links.remove(l)
            if orig_surface_from is not None:
                nt.links.new(orig_surface_from, out.inputs["Surface"])
        for n in created:
            if n.name in nt.nodes:
                nt.nodes.remove(n)


def bake_pass(objs, mats, img_name, filepath, size, mode, channel=None, samples=4, is_data=False, margin=16):
    t0 = time.time()
    scn = bpy.context.scene
    img = make_image(img_name, size, is_data=is_data)
    scn.cycles.samples = samples
    scn.cycles.use_denoising = False
    scn.render.bake.margin = margin
    scn.render.bake.margin_type = "EXTEND"
    scn.render.bake.use_clear = True
    scn.render.bake.use_selected_to_active = False

    if mode == "EMIT":
        backups = save_and_setup_channel_emit(mats, channel, img)
    else:
        backups = setup_direct_bake_target(mats, img)

    try:
        bpy.ops.object.mode_set(mode="OBJECT")
        bpy.ops.object.select_all(action="DESELECT")
        for o in objs:
            o.select_set(True)
        bpy.context.view_layer.objects.active = objs[0]

        if mode == "NORMAL":
            scn.render.bake.normal_space = "TANGENT"
            scn.render.bake.normal_r = "POS_X"
            scn.render.bake.normal_g = "POS_Y"
            scn.render.bake.normal_b = "POS_Z"

        bpy.ops.object.bake(type=mode)
        img.filepath_raw = filepath
        img.file_format = "PNG"
        img.save()
        print(f"[bake] {img_name} ({size}px, {mode}/{channel or '-'}) saved in {time.time() - t0:.1f}s")
    finally:
        restore_materials(backups)
    return filepath


def ensure_gltf_output_group():
    name = "glTF Material Output"
    ng = bpy.data.node_groups.get(name)
    if ng is None:
        ng = bpy.data.node_groups.new(name, "ShaderNodeTree")
        ng.interface.new_socket(name="Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
    return ng


def load_baked_image(filepath, is_data=False):
    img = bpy.data.images.load(filepath, check_existing=True)
    img.filepath = filepath
    img.reload()
    img.colorspace_settings.name = "Non-Color" if is_data else "sRGB"
    return img


def make_baked_gltf_material(mat_name, paths, metallic_const=None, normal_strength=1.0):
    m = bpy.data.materials.get(mat_name) or bpy.data.materials.new(mat_name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    uv = nt.nodes.new("ShaderNodeUVMap")
    uv.uv_map = "BakeUV"

    # Base Color
    if "basecolor" in paths:
        t_col = nt.nodes.new("ShaderNodeTexImage")
        t_col.image = load_baked_image(paths["basecolor"], is_data=False)
        nt.links.new(uv.outputs["UV"], t_col.inputs["Vector"])
        nt.links.new(t_col.outputs["Color"], bsdf.inputs["Base Color"])

    # Metallic
    if metallic_const is not None:
        bsdf.inputs["Metallic"].default_value = metallic_const
    elif "metallic" in paths:
        t_met = nt.nodes.new("ShaderNodeTexImage")
        t_met.image = load_baked_image(paths["metallic"], is_data=True)
        nt.links.new(uv.outputs["UV"], t_met.inputs["Vector"])
        nt.links.new(t_met.outputs["Color"], bsdf.inputs["Metallic"])

    # Roughness
    if "roughness" in paths:
        t_rou = nt.nodes.new("ShaderNodeTexImage")
        t_rou.image = load_baked_image(paths["roughness"], is_data=True)
        nt.links.new(uv.outputs["UV"], t_rou.inputs["Vector"])
        nt.links.new(t_rou.outputs["Color"], bsdf.inputs["Roughness"])

    # Normal
    if "normal" in paths:
        t_nor = nt.nodes.new("ShaderNodeTexImage")
        t_nor.image = load_baked_image(paths["normal"], is_data=True)
        nt.links.new(uv.outputs["UV"], t_nor.inputs["Vector"])
        nm = nt.nodes.new("ShaderNodeNormalMap")
        nm.uv_map = "BakeUV"
        nm.inputs["Strength"].default_value = normal_strength
        nt.links.new(t_nor.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    # AO via glTF Material Output
    if "ao" in paths:
        t_ao = nt.nodes.new("ShaderNodeTexImage")
        t_ao.image = load_baked_image(paths["ao"], is_data=True)
        nt.links.new(uv.outputs["UV"], t_ao.inputs["Vector"])
        gltf_out = nt.nodes.new("ShaderNodeGroup")
        gltf_out.node_tree = ensure_gltf_output_group()
        nt.links.new(t_ao.outputs["Color"], gltf_out.inputs["Occlusion"])

    return m


def make_flat_material(name, color, metal=0.0, rough=0.45, **extra):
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
        if k in b.inputs:
            b.inputs[k].default_value = v
    return m


def srgb(h):
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c) + (1.0,)


def expand_floor_in_blender(target_size=24.0):
    """Expand Room_Floor to target_size x target_size meters and scale UVs proportionally so tile size stays identical."""
    floor = bpy.data.objects.get("Room_Floor")
    if not floor or floor.type != "MESH":
        return
    me = floor.data
    cur_x = floor.dimensions.x
    if cur_x <= 0.001 or abs(cur_x - target_size) < 0.01:
        return
    factor = target_size / cur_x
    for v in me.vertices:
        v.co.x *= factor
        v.co.y *= factor
    if "UVMap" in me.uv_layers:
        uv_data = me.uv_layers["UVMap"].data
        for d in uv_data:
            d.uv.x = 0.5 + (d.uv.x - 0.5) * factor
            d.uv.y = 0.5 + (d.uv.y - 0.5) * factor
    me.update()
    print(f"[bake] Expanded Room_Floor from {cur_x:.1f}m to {target_size:.1f}m (UV factor {factor:.2f}x)")


def make_tiled_gltf_floor():
    """Build a razor-sharp tiled glTF floor material (4K glyphs + 2K concrete roughness/normal)."""
    tex_dir = os.path.join(SCRIPT_DIR, "textures")
    m = bpy.data.materials.get("GLTF_Baked_Floor") or bpy.data.materials.new("GLTF_Baked_Floor")
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Metallic"].default_value = 0.0
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    uv = nt.nodes.new("ShaderNodeUVMap")
    uv.uv_map = "UVMap"

    # 8K tiled glyphs (darkened charcoal base + subtle crisp hairlines, same 2x2 scale & offset as Cycles M_Floor)
    mp_tiles = nt.nodes.new("ShaderNodeMapping")
    mp_tiles.inputs["Scale"].default_value = (2.0, 2.0, 1.0)
    mp_tiles.inputs["Location"].default_value = (-0.16667, -0.16667, 0.0)
    t_col = nt.nodes.new("ShaderNodeTexImage")
    dark_floor_8k = os.path.join(BAKED_DIR, "floor_tiles_glyphs_dark_8k.png")
    dark_floor_4k = os.path.join(BAKED_DIR, "floor_tiles_glyphs_dark_4k.jpg")
    floor_tex = (
        dark_floor_8k
        if os.path.isfile(dark_floor_8k)
        else dark_floor_4k
        if os.path.isfile(dark_floor_4k)
        else os.path.join(tex_dir, "floor_tiles_glyphs_4k.jpg")
    )
    t_col.image = load_baked_image(floor_tex, is_data=False)
    nt.links.new(uv.outputs["UV"], mp_tiles.inputs["Vector"])
    nt.links.new(mp_tiles.outputs["Vector"], t_col.inputs["Vector"])
    nt.links.new(t_col.outputs["Color"], bsdf.inputs["Base Color"])

    # 2K tiled concrete roughness & normal (same 5x5 scale as Cycles M_Floor)
    mp_conc = nt.nodes.new("ShaderNodeMapping")
    mp_conc.inputs["Scale"].default_value = (5.0, 5.0, 1.0)
    nt.links.new(uv.outputs["UV"], mp_conc.inputs["Vector"])

    t_rou = nt.nodes.new("ShaderNodeTexImage")
    t_rou.image = load_baked_image(os.path.join(tex_dir, "Concrete048", "Concrete048_2K-JPG_Roughness.jpg"), is_data=True)
    nt.links.new(mp_conc.outputs["Vector"], t_rou.inputs["Vector"])
    nt.links.new(t_rou.outputs["Color"], bsdf.inputs["Roughness"])

    t_nor = nt.nodes.new("ShaderNodeTexImage")
    t_nor.image = load_baked_image(os.path.join(tex_dir, "Concrete048", "Concrete048_2K-JPG_NormalGL.jpg"), is_data=True)
    nt.links.new(mp_conc.outputs["Vector"], t_nor.inputs["Vector"])
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nm.uv_map = "UVMap"
    nm.inputs["Strength"].default_value = 0.22
    nt.links.new(t_nor.outputs["Color"], nm.inputs["Color"])
    nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    return m


def run(reuse_baked=False):
    t_start = time.time()
    scn = bpy.context.scene
    old_samples = scn.cycles.samples
    old_denoise = scn.cycles.use_denoising
    old_device = scn.cycles.device

    fix_image_paths()
    expand_floor_in_blender(24.0)
    enable_gpu()

    # 1. Bake Radio_Body at crisp 4096x4096 (BaseColor, Metallic, Roughness, AO)
    # Skip tangent-space Normal bake on n-gon bevels to avoid triangulation tangent artifacts in Three.js.
    body_paths = {
        "basecolor": os.path.join(BAKED_DIR, "body_basecolor_4k.png"),
        "metallic":  os.path.join(BAKED_DIR, "body_metallic_4k.png"),
        "roughness": os.path.join(BAKED_DIR, "body_roughness_4k.png"),
        "ao":        os.path.join(BAKED_DIR, "body_ao_4k.png"),
    }

    if not reuse_baked or not all(os.path.isfile(p) for p in body_paths.values()):
        body_objs = ensure_bake_uvs(BODY_OBJS, repack_atlas=False)
        body_mats = get_unique_materials(body_objs)
        bake_pass(body_objs, body_mats, "Bake_Body_BaseColor_4K", body_paths["basecolor"], 4096, "EMIT", "Base Color", samples=4, is_data=False, margin=16)
        bake_pass(body_objs, body_mats, "Bake_Body_Metallic_4K",  body_paths["metallic"],  4096, "EMIT", "Metallic",   samples=4, is_data=True,  margin=16)
        bake_pass(body_objs, body_mats, "Bake_Body_Roughness_4K", body_paths["roughness"], 4096, "EMIT", "Roughness",  samples=4, is_data=True,  margin=16)
        bake_pass(body_objs, body_mats, "Bake_Body_AO_4K",        body_paths["ao"],        2048, "AO",   None,         samples=48, is_data=True, margin=16)

    # Restore render settings
    scn.cycles.samples = old_samples
    scn.cycles.use_denoising = old_denoise
    scn.cycles.device = old_device

    # 2. Build glTF materials:
    #    - Radio_Body: 4K baked PBR + AO
    #    - Room_Floor: 24m x 24m crisp tiled 4K glyphs + 2K concrete
    #    - Knobs, screws, bezel, base, keys: crisp procedural/clean PBR (zero low-res atlas pixelation)
    m_body = make_baked_gltf_material("GLTF_Baked_Body", body_paths)
    m_floor = make_tiled_gltf_floor()

    m_chrome = make_flat_material("GLTF_Chrome", srgb("#c9cbcf"), 1.0, 0.26)
    m_black_anodized = make_flat_material("GLTF_BlackAnodized", srgb("#151618"), 0.92, 0.30)
    m_collar = make_flat_material("GLTF_Collar", (0.03, 0.03, 0.032, 1), 1.0, 0.38)
    m_screw = make_flat_material("GLTF_Screw", srgb("#bfc2c6"), 1.0, 0.24)
    m_base = make_flat_material("GLTF_Base", srgb("#18191c"), 0.6, 0.45)
    m_bezel = make_flat_material("GLTF_ScreenBezel", (0.005, 0.005, 0.006, 1), 0.0, 0.28)
    m_key = make_flat_material("GLTF_KeyPlastic", srgb("#d2d2cd"), 0.0, 0.42)
    m_ink = make_flat_material("GLTF_Ink", srgb("#e8e8e4"), 0.0, 0.45)
    m_key_ink = make_flat_material("GLTF_KeyInk", (0.012, 0.012, 0.012, 1), 0.0, 0.45)
    m_led = make_flat_material("GLTF_Led", (0.01, 0.008, 0.008, 1), 0.0, 0.15)
    m_glass = make_flat_material(
        "GLTF_DisplayGlass",
        (0.95, 0.97, 0.98, 1),
        0.0,
        0.03,
        **{"Transmission Weight": 1.0, "IOR": 1.52},
    )
    m_screen = make_flat_material("GLTF_LiveScreen", (0, 0, 0, 1), 0.0, 0.35)
    if "ScreenPlaceholder_3x2" in bpy.data.images:
        nt = m_screen.node_tree
        b = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
        t = nt.nodes.new("ShaderNodeTexImage")
        t.image = bpy.data.images["ScreenPlaceholder_3x2"]
        nt.links.new(t.outputs[0], b.inputs["Emission Color"])
        b.inputs["Emission Strength"].default_value = 1.0

    export_objs = list(bpy.data.collections["NF01_Device"].all_objects) + [bpy.data.objects["Room_Floor"]]
    body_set = set(BODY_OBJS)
    floor_set = set(FLOOR_OBJS)
    flat_map = {
        "M_Chrome": m_chrome,
        "M_BlackAnodized": m_black_anodized,
        "M_Collar": m_collar,
        "M_Screw": m_screw,
        "M_Base": m_base,
        "M_ScreenBezel": m_bezel,
        "M_Ink": m_ink,
        "M_KeyInk": m_key_ink,
        "M_Led": m_led,
        "M_DisplayGlass": m_glass,
        "M_LiveScreen": m_screen,
        **{f"M_Key_{i}": m_key for i in range(1, 7)},
    }

    saved = []
    for o in export_objs:
        if o.type != "MESH":
            continue
        target_mat = None
        if o.name in body_set:
            target_mat = m_body
        elif o.name in floor_set:
            target_mat = m_floor

        for i, slot in enumerate(o.material_slots):
            orig = slot.material
            if orig is None:
                continue
            if target_mat is not None:
                saved.append((o, i, orig, slot.link))
                slot.link = "OBJECT"
                slot.material = target_mat
            elif orig.name in flat_map:
                saved.append((o, i, orig, slot.link))
                slot.link = "OBJECT"
                slot.material = flat_map[orig.name]

    try:
        bpy.ops.object.select_all(action="DESELECT")
        for o in export_objs:
            o.select_set(True)
        for out_path in (WEB_GLB, VIEWER_GLB):
            if not os.path.isdir(os.path.dirname(out_path)):
                continue
            bpy.ops.export_scene.gltf(
                filepath=out_path,
                export_format="GLB",
                use_selection=True,
                export_apply=True,
                export_cameras=False,
                export_lights=False,
                export_image_format="WEBP",
                export_image_quality=92,
                export_texcoords=True,
                export_normals=True,
                export_tangents=False,
            )
            print(f"[export] {out_path} -> {os.path.getsize(out_path) / 1e6:.2f} MB")
    finally:
        for o, i, orig, link in saved:
            o.material_slots[i].material = None
            o.material_slots[i].link = link

    print(f"[bake] All done in {time.time() - t_start:.1f}s")
    return {
        "elapsed_sec": round(time.time() - t_start, 1),
        "web_glb_mb": round(os.path.getsize(WEB_GLB) / 1e6, 2),
        "baked_dir": BAKED_DIR,
    }


if __name__ == "__main__":
    run()
