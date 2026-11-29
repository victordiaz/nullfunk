import sys, os, math, bpy
sys.path.insert(0, "/Users/biquillo/Development/techno-oligarchs/labs/3d-model/full-scenes")
from scene_kit import *

def render_cam(scene, cam, out_name):
    scene.camera = cam
    scene.render.filepath = f"{OUT_RENDER_DIR}/{out_name}"
    bpy.ops.render.render(write_still=True)

def build_scene_01():
    scene = init_cycles_scene(res_x=1280, res_y=800, samples=64, hdri_strength=0.18, hdri_rot_z=35, exposure=-0.25)
    mat_wall = make_concrete_mat("ConcreteWall", tint=(0.48, 0.47, 0.45), scale=1.4, roughness_boost=0.22)
    mat_floor = make_concrete_mat("ConcreteFloor", tint=(0.34, 0.34, 0.33), scale=1.8, roughness_boost=0.06)
    mat_plinth = make_concrete_mat("ConcretePlinth", tint=(0.44, 0.43, 0.41), scale=3.2, roughness_boost=0.10)

    make_box(scene, "GalleryFloor", (14.0, 12.0, 0.1), (0, 0, -0.05), mat_floor)
    make_box(scene, "GalleryWallBack", (14.0, 0.25, 6.0), (0, 2.3, 3.0), mat_wall)
    make_box(scene, "GalleryWallLeft", (0.25, 12.0, 6.0), (-4.2, 0, 3.0), mat_wall)

    plinth_h = 0.88
    make_box(scene, "Plinth", (0.94, 0.70, plinth_h), (0, 0.12, plinth_h / 2), mat_plinth, bevel_w=0.008, bevel_seg=3)

    mat_proj = make_decal_mat("WallProjection", f"{BAKED_DIR}/proj_concrete_wall.png", emission_strength=2.8, use_emission=True)
    make_plane(scene, "WallLightProjection", 3.1, 1.16, (0.0, 2.16, 1.98), (90, 0, 0), mat_proj)

    import_device_with_ui(
        scene, "dev01_brushed_monolith.glb", "ui04_outline_selector.png",
        loc=(0.0, 0.10, plinth_h), rot_deg=(0, 0, -14), scale=1.35, screen_axis="Z", em_strength=2.0
    )

    # Victor (left, angled inward +24 deg) & Imanol (right, angled inward -24 deg)
    import_character(scene, "Victor", "victor/victor_explain.glb", target_loc=(-0.98, 0.55, 0.0), rot_z_deg=24)
    import_character(scene, "Imanol", "imanol/imanol_explain.glb", target_loc=(0.98, 0.50, 0.0), rot_z_deg=-24)

    # Dramatic museum raking shaft + sculpted rim lights
    add_area_light(scene, "KeySkylight", (-2.6, -1.8, 3.4), (0.0, 0.25, 0.95), energy=340, size=1.8, size_y=1.1, color=(1.0, 0.95, 0.88))
    add_area_light(scene, "WarmRaking", (-3.5, -0.3, 1.9), (0.1, 0.25, 0.95), energy=240, size=0.6, size_y=1.6, color=(1.0, 0.84, 0.65))
    add_area_light(scene, "CoolRimBack", (2.2, 1.6, 2.9), (0.0, 0.35, 1.25), energy=210, size=2.2, size_y=0.6, color=(0.76, 0.88, 1.0))

    cam_wide = add_camera(scene, "Cam_WideDuo", (0.0, -3.55, 1.32), (0.0, 0.45, 1.22), lens=38, fstop=4.0, use_dof=True)
    cam_hero = add_camera(scene, "Cam_HeroCloseup", (0.36, -0.52, 1.30), (-0.01, 0.10, 0.93), lens=72, fstop=2.2, use_dof=True)

    scene.camera = cam_wide
    bpy.ops.wm.save_as_mainfile(filepath=f"{OUT_BLEND_DIR}/scene_01_monolith_concrete_duo.blend")
    render_cam(scene, cam_wide, "s01_wide_duo.png")
    render_cam(scene, cam_hero, "s01_hero_closeup.png")
    print("DONE SCENE 01")

def build_scene_02():
    scene = init_cycles_scene(res_x=1280, res_y=800, samples=64, hdri_strength=0.22, hdri_rot_z=15, exposure=-0.15)
    mat_orange = make_pbr_mat("RamaOrangeCyc", color=(0.88, 0.13, 0.008), roughness=0.72)
    mat_riser = make_pbr_mat("MatteCharcoalRiser", color=(0.04, 0.042, 0.046), roughness=0.45)

    make_cyclorama(scene, "OrangeCyclorama", width=12.0, depth=10.0, height=5.5, radius=1.8, mat=mat_orange)

    # Low matte charcoal architectural riser in foreground
    riser_h = 0.68
    make_box(scene, "Riser", (0.76, 0.54, riser_h), (0, -0.15, riser_h / 2), mat_riser, bevel_w=0.006, bevel_seg=3)

    # Matte-black floor telemetry decal printed on orange floor
    mat_floor_decal = make_decal_mat("OrangeFloorDecal", f"{BAKED_DIR}/decal_orange_floor.png", use_emission=False)
    make_plane(scene, "FloorTelemetry", 2.6, 2.6, (0.0, -0.25, 0.003), (0, 0, 0), mat_floor_decal)

    # DEV-04 Orange Bunker with baked UI-02 TX-6 Dark OLED
    import_device_with_ui(
        scene, "dev04_orange_bunker.glb", "ui02_tx6_dark_oled.png",
        loc=(0.0, -0.15, riser_h), rot_deg=(0, 0, -16), scale=1.45, screen_axis="Y", em_strength=1.9
    )

    # Victor & Imanol flanking behind the riser in bold editorial framing
    import_character(scene, "Victor", "victor/victor_explain.glb", target_loc=(-0.95, 0.65, 0.0), rot_z_deg=20)
    import_character(scene, "Imanol", "imanol/imanol_explain.glb", target_loc=(0.95, 0.60, 0.0), rot_z_deg=-20)

    add_area_light(scene, "OverheadSoftbox", (0.0, -0.6, 3.6), (0.0, 0.1, 0.8), energy=460, size=2.4, size_y=1.6, color=(1.0, 0.98, 0.96))
    add_area_light(scene, "KeyLeft", (-2.6, -2.2, 2.1), (0.0, 0.0, 0.9), energy=260, size=1.4, color=(1.0, 0.96, 0.92))
    add_area_light(scene, "RimRight", (2.4, 1.4, 2.5), (0.0, 0.4, 1.1), energy=240, size=1.5, color=(1.0, 0.94, 0.88))

    cam_wide = add_camera(scene, "Cam_WideDuo", (0.08, -3.45, 1.28), (0.0, 0.25, 0.98), lens=40, fstop=4.0, use_dof=True)
    cam_hero = add_camera(scene, "Cam_HeroCloseup", (0.34, -0.92, 1.02), (0.0, -0.15, 0.83), lens=72, fstop=2.4, use_dof=True)

    scene.camera = cam_wide
    bpy.ops.wm.save_as_mainfile(filepath=f"{OUT_BLEND_DIR}/scene_02_bunker_orange_duo.blend")
    render_cam(scene, cam_wide, "s02_wide_duo.png")
    render_cam(scene, cam_hero, "s02_hero_closeup.png")
    print("DONE SCENE 02")

def build_scene_03():
    scene = init_cycles_scene(res_x=1280, res_y=800, samples=64, hdri_strength=0.14, hdri_rot_z=120, exposure=-0.10)
    mat_dark = make_pbr_mat("MatteCharcoalStudio", color=(0.028, 0.030, 0.034), roughness=0.62)
    mat_ped = make_pbr_mat("DarkPedestal", color=(0.045, 0.048, 0.052), roughness=0.42)

    make_cyclorama(scene, "DarkCyclorama", width=12.0, depth=10.0, height=5.5, radius=1.8, mat=mat_dark)

    ped_h = 0.72
    make_box(scene, "Pedestal", (1.15, 0.64, ped_h), (0, -0.10, ped_h / 2), mat_ped, bevel_w=0.006, bevel_seg=3)

    # Luminous white + orange architectural blueprint floor decal
    mat_bp = make_decal_mat("FloorBlueprint", f"{BAKED_DIR}/decal_floor_blueprint.png", emission_strength=1.45, use_emission=True)
    make_plane(scene, "FloorBlueprintPlane", 3.2, 3.2, (0.0, -0.15, 0.003), (0, 0, 0), mat_bp)

    # DEV-05 Modular Solar Field Rig with baked UI-02 TX-6 Dark OLED
    import_device_with_ui(
        scene, "dev05_modular_field_rig.glb", "ui02_tx6_dark_oled.png",
        loc=(0.0, -0.10, ped_h), rot_deg=(0, 0, 0), scale=1.45, screen_axis="Z", em_strength=2.1
    )

    # Victor & Imanol dramatically rim-lit behind the pedestal
    import_character(scene, "Victor", "victor/victor_explain.glb", target_loc=(-0.98, 0.68, 0.0), rot_z_deg=22)
    import_character(scene, "Imanol", "imanol/imanol_explain.glb", target_loc=(0.98, 0.64, 0.0), rot_z_deg=-22)

    # Dramatic top pool light + crisp cyan/warm edge rim lights
    add_area_light(scene, "TopPool", (0.0, -0.25, 2.85), (0.0, -0.10, 0.75), energy=290, size=1.3, size_y=0.9, color=(1.0, 0.98, 0.95))
    add_area_light(scene, "RimCyanL", (-2.4, 1.5, 2.3), (-0.4, 0.5, 1.2), energy=260, size=0.8, size_y=2.0, color=(0.68, 0.88, 1.0))
    add_area_light(scene, "RimWarmR", (2.4, 1.5, 2.3), (0.4, 0.5, 1.2), energy=260, size=0.8, size_y=2.0, color=(1.0, 0.80, 0.60))
    add_area_light(scene, "FrontSoft", (0.0, -2.8, 1.5), (0.0, 0.3, 1.1), energy=85, size=2.2, color=(0.95, 0.97, 1.0))

    cam_wide = add_camera(scene, "Cam_WideDuo", (0.0, -3.50, 1.34), (0.0, 0.25, 1.02), lens=38, fstop=3.5, use_dof=True)
    cam_hero = add_camera(scene, "Cam_HeroCloseup", (0.12, -0.96, 1.18), (0.0, -0.10, 0.78), lens=66, fstop=2.4, use_dof=True)

    scene.camera = cam_wide
    bpy.ops.wm.save_as_mainfile(filepath=f"{OUT_BLEND_DIR}/scene_03_modular_charcoal_duo.blend")
    render_cam(scene, cam_wide, "s03_wide_duo.png")
    render_cam(scene, cam_hero, "s03_hero_closeup.png")
    print("DONE SCENE 03")

def build_scene_04():
    scene = init_cycles_scene(res_x=1280, res_y=800, samples=64, hdri_strength=0.22, hdri_rot_z=75, exposure=-0.10)
    mat_dark = make_pbr_mat("MatteCharcoalFloor", color=(0.032, 0.035, 0.039), roughness=0.55)
    make_cyclorama(scene, "DarkCyc", width=6.0, depth=6.0, height=3.0, radius=1.0, mat=mat_dark)

    mat_bp = make_decal_mat("FloorBlueprint", f"{BAKED_DIR}/decal_floor_blueprint.png", emission_strength=1.4, use_emission=True)
    make_plane(scene, "FloorBlueprintPlane", 0.95, 0.95, (0.0, 0.0, 0.0015), (0, 0, 0), mat_bp)

    import_device_with_ui(
        scene, "dev01_brushed_monolith.glb", "ui02_tx6_paper_lcd.png",
        loc=(0.0, 0.0, 0.0), rot_deg=(0, 0, -18), scale=1.0, screen_axis="Z", em_strength=1.45
    )

    add_area_light(scene, "KeySoft", (-0.7, -0.8, 0.9), (0, 0, 0.02), energy=48, size=0.8, color=(1.0, 0.97, 0.93))
    add_area_light(scene, "RimBack", (0.6, 0.7, 0.6), (0, 0, 0.02), energy=42, size=0.7, color=(0.78, 0.90, 1.0))

    cam = add_camera(scene, "Cam_Hero", (0.26, -0.44, 0.38), (0.0, -0.02, 0.02), lens=65, fstop=2.8, use_dof=True)
    scene.camera = cam
    bpy.ops.wm.save_as_mainfile(filepath=f"{OUT_BLEND_DIR}/scene_04_monolith_charcoal_hero.blend")
    render_cam(scene, cam, "s04_monolith_blueprint.png")
    print("DONE SCENE 04")

def build_scene_05():
    scene = init_cycles_scene(res_x=1280, res_y=800, samples=64, hdri_strength=0.20, hdri_rot_z=30, exposure=-0.20)
    mat_wall = make_concrete_mat("ConcreteWall", tint=(0.50, 0.49, 0.47), scale=1.6, roughness_boost=0.20)
    mat_plinth = make_concrete_mat("ConcretePlinth", tint=(0.45, 0.44, 0.42), scale=3.5, roughness_boost=0.10)

    make_box(scene, "Floor", (8.0, 8.0, 0.1), (0, 0, -0.05), mat_plinth)
    make_box(scene, "WallBack", (8.0, 0.2, 4.0), (0, 1.1, 2.0), mat_wall)
    plinth_h = 0.65
    make_box(scene, "Plinth", (0.68, 0.52, plinth_h), (0, 0, plinth_h / 2), mat_plinth, bevel_w=0.006, bevel_seg=3)

    mat_proj = make_decal_mat("WallProj", f"{BAKED_DIR}/proj_concrete_wall.png", emission_strength=2.6, use_emission=True)
    make_plane(scene, "WallLightProjection", 1.7, 0.64, (0.0, 0.99, 1.08), (90, 0, 0), mat_proj)

    import_device_with_ui(
        scene, "dev04_orange_bunker.glb", "ui04_outline_selector.png",
        loc=(0.0, 0.0, plinth_h), rot_deg=(0, 0, -18), scale=1.0, screen_axis="Y", em_strength=2.2
    )

    add_area_light(scene, "KeyShaft", (-1.4, -1.2, 1.9), (0, 0, 0.78), energy=150, size=0.9, color=(1.0, 0.94, 0.85))
    add_area_light(scene, "RimCool", (1.2, 0.8, 1.6), (0, 0, 0.78), energy=90, size=0.8, color=(0.82, 0.92, 1.0))

    cam = add_camera(scene, "Cam_Hero", (0.28, -0.68, 0.86), (0.0, 0.0, 0.78), lens=65, fstop=2.8, use_dof=True)
    scene.camera = cam
    bpy.ops.wm.save_as_mainfile(filepath=f"{OUT_BLEND_DIR}/scene_05_bunker_concrete_hero.blend")
    render_cam(scene, cam, "s05_bunker_concrete.png")
    print("DONE SCENE 05")

def build_scene_06():
    scene = init_cycles_scene(res_x=1280, res_y=800, samples=64, hdri_strength=0.22, hdri_rot_z=50, exposure=-0.12)
    mat_orange = make_pbr_mat("RamaOrangeCyc", color=(0.88, 0.13, 0.008), roughness=0.72)
    make_cyclorama(scene, "OrangeCyc", width=6.0, depth=6.0, height=3.0, radius=1.0, mat=mat_orange)

    mat_decal = make_decal_mat("OrangeDecal", f"{BAKED_DIR}/decal_orange_floor.png", use_emission=False)
    make_plane(scene, "FloorDecal", 1.15, 1.15, (0.0, -0.02, 0.0015), (0, 0, 0), mat_decal)

    import_device_with_ui(
        scene, "dev05_modular_field_rig.glb", "ui04_outline_selector.png",
        loc=(0.0, 0.0, 0.0), rot_deg=(0, 0, 0), scale=1.0, screen_axis="Z", em_strength=2.2
    )

    add_area_light(scene, "KeySoft", (-0.8, -0.9, 1.1), (0, 0, 0.04), energy=68, size=0.9, color=(1.0, 0.98, 0.96))
    add_area_light(scene, "RimBack", (0.7, 0.8, 0.8), (0, 0, 0.04), energy=48, size=0.7, color=(1.0, 0.95, 0.90))

    cam = add_camera(scene, "Cam_Hero", (0.06, -0.66, 0.42), (0.0, -0.02, 0.04), lens=62, fstop=2.8, use_dof=True)
    scene.camera = cam
    bpy.ops.wm.save_as_mainfile(filepath=f"{OUT_BLEND_DIR}/scene_06_modular_orange_hero.blend")
    render_cam(scene, cam, "s06_modular_orange.png")
    print("DONE SCENE 06")

if __name__ == "__main__":
    args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else ["all"]
    fns = {
        "1": build_scene_01, "2": build_scene_02, "3": build_scene_03,
        "4": build_scene_04, "5": build_scene_05, "6": build_scene_06
    }
    targets = list(fns.keys()) if "all" in args else args
    for k in targets:
        if k in fns:
            fns[k]()
