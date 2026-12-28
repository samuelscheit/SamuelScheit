"""Generate the three dimensional covers from procedural geometry. All dimensions in studio units."""

import bpy, sys, os, random, json
import numpy as np
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector
from math import sin, cos, pi, radians

args = sys.argv[sys.argv.index("--") + 1 :]
out = os.path.dirname(os.path.abspath(__file__))
quality = int(args[0])
artwork = args[1:]
parts_manifest_path = os.path.join(out, "parts.json")


def _load_parts_manifest():
    if os.path.exists(parts_manifest_path):
        try:
            with open(parts_manifest_path, "r") as f:
                return json.load(f)
        except Exception:
            return {}
    return {}


def _save_parts_manifest(data):
    with open(parts_manifest_path, "w") as f:
        json.dump(data, f, indent=2, sort_keys=True)
        f.write("\n")


def project_pt(pt):
    """Project a world-space point into top-left normalized [0..1] studio frame coordinates."""
    co = world_to_camera_view(scene, scene.camera, Vector(pt))
    return [round(float(co.x), 5), round(float(1.0 - co.y), 5)]


def finish_part(name, group=None, extra=None):
    """Render `name`, crop tightly to its alpha bounds, and record its normalized box in parts.json."""
    raw_path = os.path.join(out, name + "-" + str(quality) + ".png")
    scene.render.filepath = raw_path
    bpy.ops.render.render(write_still=True)

    img = bpy.data.images.load(raw_path, check_existing=False)
    w, h = img.size[0], img.size[1]
    pixels = np.empty(w * h * 4, dtype=np.float32)
    img.pixels.foreach_get(pixels)
    rgba = pixels.reshape((h, w, 4))
    alpha = rgba[:, :, 3]
    ys, xs = np.where(alpha > 0.008)
    if len(xs) == 0:
        x0, y0, x1, y1 = 0, 0, 2, 2
    else:
        pad = 4
        # Flip Y to top-left coordinates while finding bounds, then slice in Blender bottom-up space.
        x0 = max(0, int(xs.min()) - pad)
        x1 = min(w, int(xs.max()) + 1 + pad)
        by0 = max(0, int(ys.min()) - pad)
        by1 = min(h, int(ys.max()) + 1 + pad)
        # Keep dimensions even for clean WebP encoding.
        if (x1 - x0) % 2 == 1 and x1 < w:
            x1 += 1
        elif (x1 - x0) % 2 == 1 and x0 > 0:
            x0 -= 1
        if (by1 - by0) % 2 == 1 and by1 < h:
            by1 += 1
        elif (by1 - by0) % 2 == 1 and by0 > 0:
            by0 -= 1
        y0 = h - by1
        y1 = h - by0
        cropped = np.ascontiguousarray(rgba[by0:by1, x0:x1, :])
        cw, ch = x1 - x0, by1 - by0
        out_img = bpy.data.images.new(name + "_crop", width=cw, height=ch, alpha=True)
        out_img.pixels.foreach_set(cropped.ravel())
        out_img.filepath_raw = raw_path
        out_img.file_format = "PNG"
        out_img.save()
        bpy.data.images.remove(out_img)
    bpy.data.images.remove(img)

    manifest = _load_parts_manifest()
    bucket = manifest.setdefault(group or name, {})
    bucket[name] = {
        "box": [
            round(x0 / w, 5),
            round(y0 / h, 5),
            round((x1 - x0) / w, 5),
            round((y1 - y0) / h, 5),
        ],
        "px": [x1 - x0, y1 - y0],
    }
    if extra:
        bucket.setdefault("_meta", {}).update(extra)
    _save_parts_manifest(manifest)


def rgb(color):
    c = bytes.fromhex(color.lstrip("#"))
    return tuple(
        (v / 255 / 12.92 if v / 255 <= 0.04045 else ((v / 255 + 0.055) / 1.055) ** 2.4)
        for v in c
    ) + (1,)


def init(
    scale=6.5, eye=(6, -8, 6.8), focus=(0, 0, 0), samples=14, world="BAC2F6", power=0.55
):
    global scene
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = samples if quality < 900 else 40
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 10
    scene.cycles.transmission_bounces = 8
    scene.cycles.sample_clamp_indirect = 5
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.027 if quality > 900 else 0.065
    scene.cycles.seed = 24
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.resolution_x = scene.render.resolution_y = quality
    scene.render.resolution_percentage = 100
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 10
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.view_settings.exposure = -0.25
    scene.world = bpy.data.worlds.new("Sky")
    if scene.world.node_tree is None:
        scene.world.use_nodes = True
    w = scene.world.node_tree.nodes.get("Background")
    w.inputs["Color"].default_value = rgb(world)
    w.inputs["Strength"].default_value = power
    bpy.ops.object.camera_add(location=eye)
    cam = bpy.context.object
    cam.rotation_euler = (
        (Vector(focus) - cam.location).to_track_quat("-Z", "Y").to_euler()
    )
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = scale
    scene.camera = cam


def finish(name):
    scene.render.filepath = os.path.join(out, name + "-" + str(quality) + ".png")
    bpy.ops.render.render(write_still=True)


def mat(name, color, rough=0.35, metal=0.0, trans=0.0, ior=1.5, coat=0, emit=0):
    m = bpy.data.materials.new(name)
    if m.node_tree is None:
        m.use_nodes = True
    s = m.node_tree.nodes.get("Principled BSDF")
    for key, value in [
        ("Base Color", rgb(color)),
        ("Roughness", rough),
        ("Metallic", metal),
        ("Transmission Weight", trans),
        ("IOR", ior),
        ("Coat Weight", coat),
        ("Coat Roughness", 0.12),
        ("Emission Color", rgb(color)),
        ("Emission Strength", emit),
    ]:
        s.inputs[key].default_value = value
    return m


def light(pos, col="FFFFFF", power=400, x=3, y=None, aim=(0, 0, 0), typ="AREA"):
    bpy.ops.object.light_add(type=typ, location=pos)
    ob = bpy.context.object
    ob.data.color = rgb(col)[:3]
    ob.data.energy = power
    if typ == "AREA":
        ob.data.shape = "RECTANGLE"
        ob.data.size = x
        ob.data.size_y = y or x
    ob.rotation_euler = (Vector(aim) - ob.location).to_track_quat("-Z", "Y").to_euler()
    return ob


def studio():
    light((-4, -5, 7), "FFF9FF", 650, 4.0, 5.5)
    light((4, 2, 6), "CFDBFF", 720, 2.2, 6.8)
    light((2, -5, 0.8), "86ADFF", 180, 0.5, 6)
    light((-3, 4, 1.5), "597DFF", 380, 4, 1)
    light((-6, 1, 1.2), "FEFFFF", 370, 1.4, 6)


def surface(obj, material, bevel=0, seg=4, smooth=True):
    obj.data.materials.append(material)
    if bevel > 0:
        mod = obj.modifiers.new("Edges", "BEVEL")
        mod.width = bevel
        mod.segments = seg
        mod.limit_method = "ANGLE"
        mod.angle_limit = radians(27)
        mod.harden_normals = True
    if smooth:
        for p in obj.data.polygons:
            p.use_smooth = True
        mod = obj.modifiers.new("Highlights", "WEIGHTED_NORMAL")
        mod.keep_sharp = True
    return obj


def mesh(name, verts, faces, loc=(0, 0, 0)):
    data = bpy.data.meshes.new(name)
    data.from_pydata(verts, [], faces)
    data.update()
    obj = bpy.data.objects.new(name, data)
    scene.collection.objects.link(obj)
    obj.location = loc
    return obj


def rr(w, h, r, n=13):
    pts = []
    for cx, cy, a in (
        (w / 2 - r, h / 2 - r, 0),
        (-w / 2 + r, h / 2 - r, 90),
        (-w / 2 + r, -h / 2 + r, 180),
        (w / 2 - r, -h / 2 + r, 270),
    ):
        for i in range(n):
            angle = radians(a + 90 * i / (n - 1))
            pts.append((cx + r * cos(angle), cy + r * sin(angle)))
    return pts


def plate(loc, w, h, d, r, material, b=0.02):
    xy = rr(w, h, min(w / 2 - 0.0001, h / 2 - 0.0001, r), 22)
    n = len(xy)
    verts = [(x, y, z) for z in (-d / 2, d / 2) for x, y in xy]
    faces = [tuple(range(n - 1, -1, -1)), tuple(range(n, 2 * n))]
    faces.extend((i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n))
    return surface(mesh(material.name, verts, faces, loc), material, b, 6)


def curve(pts, thickness, material, closed=False):
    data = bpy.data.curves.new("Line", "CURVE")
    data.dimensions = "3D"
    data.resolution_u = 8
    data.bevel_depth = thickness
    data.bevel_resolution = 4
    sp = data.splines.new("POLY")
    sp.points.add(len(pts) - 1)
    for p, v in zip(sp.points, pts):
        p.co = (*v, 1)
    sp.use_cyclic_u = closed
    obj = bpy.data.objects.new("Outline", data)
    scene.collection.objects.link(obj)
    obj.data.materials.append(material)
    return obj


def edging(z, w, h, r, thick, material):
    return curve([(x, y, z) for x, y in rr(w, h, r, 22)], thick, material, True)


def cube(loc, dim, material, b=0.02):
    bpy.ops.mesh.primitive_cube_add(size=1, location=loc)
    ob = bpy.context.object
    ob.dimensions = dim
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    return surface(ob, material, b, 5)


def cylinder(loc, r, d, material, b=0.01, n=96):
    bpy.ops.mesh.primitive_cylinder_add(vertices=n, radius=r, depth=d, location=loc)
    return surface(bpy.context.object, material, b, 5)


def nvmark(z, top, base, scale=1):
    for num in range(1, 4):
        gap = 0.225 * scale
        w = 2.85 * scale
        ww = (w - (num - 1) * gap) / num
        for i in range(num):
            plate(
                ((i - 0.5 * (num - 1)) * (ww + gap), (2 - num) * 0.94 * scale, z),
                ww,
                0.685 * scale,
                0.18 * scale,
                0.20 * scale,
                top if num == 1 else base,
                0.062 * scale,
            )


def native():
    init(6.46, eye=(5.3, -8.9, 7.8), focus=(0, 0, 0.03), world="A2BAFF", power=0.43)
    studio()
    electric = mat("Electric cobalt", "153EFF", 0.18, 0.38, 0, 1.45, 0.58, 0.12)
    dark = mat("Indigo", "111352", 0.22, 0.68, 0, 1.55, 0.4)
    deep = mat("Ultramarine", "2736CE", 0.16, 0.56, 0, 1.51, 0.65)
    sky = mat("Periwinkle", "738DFF", 0.16, 0.5, 0, 1.55, 0.55)
    frost = mat("Frost", "DAEDFF", 0.19, 0.12, 0, 1.47, 0.38)
    glass = mat("Glass", "A8CAFF", 0.11, 0.13, 0.82, 1.46, 0.65)
    glass2 = mat("Blue glass", "4A70FF", 0.1, 0.18, 0.59, 1.5, 0.65)
    rim = mat("Ceramic", "F3F4FF", 0.22, 0.25, 0, 1.5, 0.43)
    lightbar = mat("Lightbar", "BDDAFF", 0.15, 0.18, 0, 1.3, 0.7, 0.48)
    plate((0, 0, -1.02), 4.1, 4.1, 0.34, 0.81, dark, 0.145)
    edging(-1.07, 4.096, 4.096, 0.805, 0.014, sky)
    plate((0, 0, -0.856), 3.97, 3.97, 0.048, 0.73, deep, 0.021)
    edging(-0.826, 3.86, 3.86, 0.68, 0.012, electric)
    plate((0, 0, -0.10), 4.095, 4.095, 0.24, 0.805, glass, 0.095)
    edging(-0.113, 4.095, 4.095, 0.805, 0.012, lightbar)
    edging(0.022, 3.87, 3.87, 0.69, 0.012, frost)
    plate((0, 0, 0.77), 4.08, 4.08, 0.32, 0.80, glass2, 0.129)
    plate((0, 0, 0.87), 3.975, 3.975, 0.12, 0.74, electric, 0.055)
    edging(0.888, 3.99, 3.99, 0.75, 0.012, sky)
    nvmark(1.007, lightbar, rim, 0.945)
    light((2.3, -3, -1.7), "4D63FF", 340, 3, 0.8)
    light((-2, 2, 4.2), "FFE5FD", 180, 1.2, 5.4)


def tenorm():
    init(6.7, eye=(5, -9, 4.6), focus=(0, 0, 0.07), world="FFE5D7", power=0.56)
    light((-4.8, -5.2, 6.4), "FFF7E9", 640, 3, 5)
    light((1.5, 3.6, 4), "FFE6C9", 780, 3.9, 2)
    light((4, -2, 2), "FFC2A5", 170, 2.7, 4)
    light((-3, 2, -1), "FF9D8F", 260, 2, 4)
    stone = mat("Vermilion enamel", "FE450F", 0.32, 0.08, 0, 1.47, 0.13)
    stone2 = mat("Paprika", "CB280C", 0.36, 0.1, 0, 1.49, 0.14)
    stone3 = mat("Terracotta", "FF5D22", 0.31, 0.1, 0, 1.45, 0.20)
    # Fluted tapered shaft, modeled as a continuous curved surface.
    flutes = 24
    n = flutes * 16
    vs = []
    fs = []
    for i, (z, r) in enumerate(
        [(-2.95, 1.37), (-2.4, 1.366), (-1.31, 1.339), (1.00, 1.22), (1.22, 1.20)]
    ):
        for j in range(n):
            a = 2 * pi * j / n
            u = j % 16 / 16
            v = (
                0
                if u < 0.1 or u > 0.9
                else (0.5 - 0.5 * cos(2 * pi * (u - 0.1) / 0.8)) ** 0.595
            )
            rr0 = r - 0.115 * v
            vs.append((rr0 * cos(a), rr0 * sin(a), z))
            if i >= 1:
                fs.append(
                    (
                        (i - 1) * n + j,
                        (i - 1) * n + (j + 1) % n,
                        i * n + (j + 1) % n,
                        i * n + j,
                    )
                )
    ob = mesh("Fluted column", vs, fs)
    ob.data.materials.append(stone)
    for f in ob.data.polygons:
        f.use_smooth = True
    for z, r, h, b, m in [
        (0.98, 1.26, 0.12, 0.047, stone),
        (1.105, 1.31, 0.14, 0.064, stone3),
        (1.228, 1.245, 0.10, 0.045, stone2),
        (1.34, 1.37, 0.155, 0.06, stone),
        (1.535, 1.514, 0.29, 0.12, stone3),
        (1.735, 1.62, 0.14, 0.054, stone2),
    ]:
        cylinder((0, 0, z), r, h, m, b)
    plate((0, 0, 1.92), 3.22, 3.22, 0.26, 0.115, stone, 0.065)
    plate((0, 0, 2.10), 3.45, 3.45, 0.18, 0.106, stone3, 0.054)
    # Raised section sign set in the capital.
    bpy.ops.object.text_add(location=(0, -0.03, 2.196))
    t = bpy.context.object
    t.data.body = "§"
    t.data.align_x = "CENTER"
    t.data.align_y = "CENTER"
    t.data.size = 2.91
    t.data.font = bpy.data.fonts.load(
        "/System/Library/Fonts/Supplemental/Georgia Bold.ttf"
    )
    t.data.extrude = 0.044
    t.data.bevel_depth = 0.022
    t.data.bevel_resolution = 4
    t.data.materials.append(stone3)
    v = Vector((0.12, 0.15, -0.08))
    parent = bpy.data.objects.new("lean", None)
    scene.collection.objects.link(parent)
    for item in list(scene.objects):
        if item.type in {"MESH", "FONT"}:
            item.parent = parent
    parent.rotation_euler = (radians(-4), radians(10), radians(-8))
    parent.location = v


if "native" in artwork:
    native()
    finish("native")
if "tenorm" in artwork:
    tenorm()
    finish("tenorm")


def _nvmark_specs(scale=0.945):
    """World-space `(x, y, w, h, is_top_row)` tuples for NativeView's 1-2-3 porcelain grid."""
    specs = []
    for num in range(1, 4):
        gap = 0.225 * scale
        w = 2.85 * scale
        ww = (w - (num - 1) * gap) / num
        hh = 0.685 * scale
        y = (2 - num) * 0.94 * scale
        for i in range(num):
            x = (i - 0.5 * (num - 1)) * (ww + gap)
            specs.append((x, y, ww, hh, num == 1))
    return specs


def _native_layer(which):
    init(6.46, eye=(5.3, -8.9, 7.8), focus=(0, 0, 0.03), world="A2BAFF", power=0.43)
    scene.cycles.film_transparent_glass = True
    studio()
    electric = mat("Electric cobalt", "153EFF", 0.18, 0.38, 0, 1.45, 0.58, 0.12)
    dark = mat("Indigo", "111352", 0.22, 0.68, 0, 1.55, 0.4)
    deep = mat("Ultramarine", "2736CE", 0.16, 0.56, 0, 1.51, 0.65)
    socket_deep = mat("Sapphire socket", "16269E", 0.24, 0.48, 0, 1.50, 0.45)
    sky = mat("Periwinkle", "738DFF", 0.16, 0.5, 0, 1.55, 0.55)
    frost = mat("Frost", "DAEDFF", 0.19, 0.12, 0, 1.47, 0.38)
    glass = mat("Glass", "A8CAFF", 0.11, 0.13, 0.72, 1.46, 0.65)
    glass2 = mat("Blue glass", "4A70FF", 0.1, 0.18, 0.42, 1.5, 0.65)
    rim = mat("Ceramic", "F3F4FF", 0.22, 0.25, 0, 1.5, 0.43)
    lightbar = mat("Lightbar", "BDDAFF", 0.15, 0.18, 0, 1.3, 0.7, 0.48)

    scale = 0.945
    specs = _nvmark_specs(scale)

    if which == "bottom":
        plate((0, 0, -1.02), 4.1, 4.1, 0.34, 0.81, dark, 0.145)
        edging(-1.07, 4.096, 4.096, 0.805, 0.014, sky)
        plate((0, 0, -0.856), 3.97, 3.97, 0.048, 0.73, deep, 0.021)
        edging(-0.826, 3.86, 3.86, 0.68, 0.012, electric)
    elif which == "mid":
        plate((0, 0, -0.10), 4.095, 4.095, 0.24, 0.805, glass, 0.095)
        edging(-0.113, 4.095, 4.095, 0.805, 0.012, lightbar)
        edging(0.022, 3.87, 3.87, 0.69, 0.012, frost)
    elif which == "top-deck" or which.startswith("blk-"):
        deck_objs = [
            plate((0, 0, 0.77), 4.08, 4.08, 0.32, 0.80, glass2, 0.129),
            plate((0, 0, 0.87), 3.975, 3.975, 0.12, 0.74, electric, 0.055),
            edging(0.888, 3.99, 3.99, 0.75, 0.012, sky),
        ]
        socket_objs = []
        blk_objs = []
        for x, y, ww, hh, is_top in specs:
            socket_objs.append(
                plate((x, y, 0.931), ww + 0.04, hh + 0.04, 0.010, 0.21 * scale, socket_deep, 0.004)
            )
            blk_objs.append(
                plate(
                    (x, y, 1.007),
                    ww,
                    hh,
                    0.18 * scale,
                    0.20 * scale,
                    lightbar if is_top else rim,
                    0.062 * scale,
                )
            )
        if which == "top-deck":
            # Keep ceramic glossy reflections around socket rims without pitch-black occlusion inside.
            for ob in blk_objs:
                ob.visible_camera = False
                ob.visible_shadow = False
                ob.visible_diffuse = False
        else:
            target_idx = int(which.split("-")[1])
            for ob in deck_objs + socket_objs:
                ob.visible_camera = False
            for idx, ob in enumerate(blk_objs):
                ob.visible_camera = idx == target_idx

    light((2.3, -3, -1.7), "4D63FF", 340, 3, 0.8)
    light((-2, 2, 4.2), "FFE5FD", 180, 1.2, 5.4)
    p0 = project_pt((0, 0, 0))
    px = project_pt((1, 0, 0))
    py = project_pt((0, 1, 0))
    pz = project_pt((0, 0, 1))
    return {
        "center": p0,
        "top_origin": project_pt((0, 0, 1.007)),
        "deck_origin": project_pt((0, 0, 0.93)),
        "mid_origin": project_pt((0, 0, -0.10)),
        "bot_origin": project_pt((0, 0, -0.856)),
        "x_unit": [round(px[0] - p0[0], 5), round(px[1] - p0[1], 5)],
        "y_unit": [round(py[0] - p0[0], 5), round(py[1] - p0[1], 5)],
        "z_unit": [round(pz[0] - p0[0], 5), round(pz[1] - p0[1], 5)],
        "blocks": [
            {
                "world": [round(x, 5), round(y, 5), round(ww, 5), round(hh, 5)],
                "top_uv": project_pt((x, y, 1.007)),
                "bot_uv": project_pt((x, y, -0.856)),
            }
            for x, y, ww, hh, _ in specs
        ],
    }


for part in ("bottom", "mid", "top-deck", "blk-0", "blk-1", "blk-2", "blk-3", "blk-4", "blk-5"):
    key = f"nv-{part}"
    if key in artwork:
        meta = _native_layer(part)
        finish_part(key, group="nativeview", extra=meta)


def _tenorm_radius(z):
    stops = [(-2.95, 1.37), (-2.4, 1.366), (-1.31, 1.339), (1.00, 1.22), (1.22, 1.20)]
    if z <= stops[0][0]:
        return stops[0][1]
    for (z0, r0), (z1, r1) in zip(stops, stops[1:]):
        if z <= z1:
            t = (z - z0) / (z1 - z0)
            return r0 + (r1 - r0) * t
    return stops[-1][1]


def _fluted_drum(
    name,
    z_lo,
    z_hi,
    material,
    carved_mat,
    mortise_mat,
    bronze_mat,
    inlay_mat,
    inscription=None,
    capital_socket=False,
):
    """Build a solid tapered fluted Greek dry-masonry drum with carved anathyrosis top bed,
    central bronze empolion dowel pin, and recessed BGB statute inlay (100% hidden below z_hi)."""
    flutes = 24
    n = flutes * 16
    chamfer = 0.008
    inset = 0.005
    r_top = _tenorm_radius(z_hi) - inset
    r_anath = r_top * 0.78
    r_bed = r_top * 0.72
    z_bed = z_hi - 0.058

    z_rings = [
        (z_lo, _tenorm_radius(z_lo) - inset, 0.96),
        (z_lo + chamfer, _tenorm_radius(z_lo + chamfer), 1.0),
        (z_lo + (z_hi - z_lo) * 0.5, _tenorm_radius((z_lo + z_hi) * 0.5), 1.0),
        (z_hi - chamfer, _tenorm_radius(z_hi - chamfer), 1.0),
        (z_hi, r_top, 0.96),
    ]
    vs = []
    fs = []
    mat_indices = []  # 0 = glazed vermilion exterior, 1 = raw matte carved stone bed

    for i, (z, r, flute_scale) in enumerate(z_rings):
        for j in range(n):
            a = 2 * pi * j / n
            u = j % 16 / 16
            v = (
                0
                if u < 0.1 or u > 0.9
                else (0.5 - 0.5 * cos(2 * pi * (u - 0.1) / 0.8)) ** 0.595
            )
            rr0 = r - 0.115 * v * flute_scale
            vs.append((rr0 * cos(a), rr0 * sin(a), z))
            if i >= 1:
                fs.append(
                    (
                        (i - 1) * n + j,
                        (i - 1) * n + (j + 1) % n,
                        i * n + (j + 1) % n,
                        i * n + j,
                    )
                )
                mat_indices.append(0)

    # Ring 5: smooth inner edge of raised anathyrosis contact band at z_hi
    anath_ring = len(vs)
    for j in range(n):
        a = 2 * pi * j / n
        vs.append((r_anath * cos(a), r_anath * sin(a), z_hi))

    # Ring 6: chamfered inner shoulder descending into the recessed raw-stone bed
    bed_ring = len(vs)
    for j in range(n):
        a = 2 * pi * j / n
        vs.append((r_bed * cos(a), r_bed * sin(a), z_bed))

    # Ring 7: subtle architectural chisel-dressed lathe step on the stone bed
    lathe_ring = len(vs)
    r_lathe = r_top * 0.58
    for j in range(n):
        a = 2 * pi * j / n
        vs.append((r_lathe * cos(a), r_lathe * sin(a), z_bed - 0.008))

    top_ring = (len(z_rings) - 1) * n
    for j in range(n):
        jn = (j + 1) % n
        # Raised outer anathyrosis band (glazed vermilion stone)
        fs.append((top_ring + j, top_ring + jn, anath_ring + jn, anath_ring + j))
        mat_indices.append(0)
        # Beveled step down to raw carved bed
        fs.append((anath_ring + j, anath_ring + jn, bed_ring + jn, bed_ring + j))
        mat_indices.append(1)
        # Outer flat raw carved bed
        fs.append((bed_ring + j, bed_ring + jn, lathe_ring + jn, lathe_ring + j))
        mat_indices.append(1)

    # Close bottom face and center of top recessed bed
    bot_hub = len(vs)
    vs.append((0.0, 0.0, z_lo))
    top_hub = len(vs)
    vs.append((0.0, 0.0, z_bed - 0.008))
    for j in range(n):
        jn = (j + 1) % n
        fs.append((bot_hub, jn, j))
        mat_indices.append(0)
        fs.append((top_hub, lathe_ring + j, lathe_ring + jn))
        mat_indices.append(1)

    ob = mesh(name, vs, fs)
    ob.data.materials.append(material)
    ob.data.materials.append(carved_mat)
    for f, mi in zip(ob.data.polygons, mat_indices):
        f.material_index = mi
        # Smooth the fluted walls; keep flat anathyrosis & carved stone faces crisp.
        f.use_smooth = mi == 0 and abs(f.normal.z) < 0.85

    # Central Greek empolion: dark square mortise + antique bronze block + alignment polos pin.
    # Strictly below z_hi - 0.008 so 100% invisible when stacked flush at rest!
    z_floor = z_bed - 0.008
    emp_w = 0.42 if capital_socket else 0.34
    mortise = cube((0.0, 0.0, z_floor + 0.004), (emp_w + 0.06, emp_w + 0.06, 0.012), mortise_mat, 0.004)
    mortise.rotation_euler = (0.0, 0.0, radians(24))
    emp = plate((0.0, 0.0, z_floor + 0.014), emp_w, emp_w, 0.022, 0.036, bronze_mat, 0.008)
    emp.rotation_euler = (0.0, 0.0, radians(24))
    if capital_socket:
        # Turned bronze capital seating ring (clear of the square plate corners) + center boss
        edging(z_floor + 0.024, 0.72, 0.72, 0.355, 0.016, bronze_mat)
        cylinder((0.0, 0.0, z_floor + 0.030), 0.112, 0.036, bronze_mat, 0.012, 64)
    else:
        cylinder((0.0, 0.0, z_floor + 0.032), 0.088, 0.044, bronze_mat, 0.014, 64)

    # Incised / bronze-inlaid BGB statute reference on the camera-facing front crescent of the bed.
    if inscription:
        # Dark recessed shadow glyph slightly wider underneath + warm bronze inlay cleanly on top.
        # Local (+0.26, -0.56) sits centered on the camera-facing front crescent of the stone bed;
        # +26° Z-rotation aligns text horizontally across the viewer's screen.
        for dy_z, size, extrude, bev, m in [
            (z_floor + 0.006, 0.345, 0.006, 0.008, mortise_mat),
            (z_floor + 0.014, 0.340, 0.009, 0.004, inlay_mat),
        ]:
            bpy.ops.object.text_add(location=(0.26, -0.56, dy_z))
            t = bpy.context.object
            t.data.body = inscription
            t.data.align_x = "CENTER"
            t.data.align_y = "CENTER"
            t.data.space_character = 1.04
            t.data.size = size
            t.data.font = bpy.data.fonts.load(
                "/System/Library/Fonts/Supplemental/Georgia Bold.ttf"
            )
            t.data.extrude = extrude
            t.data.bevel_depth = bev
            t.data.bevel_resolution = 3
            t.data.materials.append(m)
            t.rotation_euler = (0.0, 0.0, radians(26))

    return ob


def _tenorm_part(which):
    init(6.7, eye=(5, -9, 4.6), focus=(0, 0, 0.07), world="FFE5D7", power=0.56)
    light((-4.8, -5.2, 6.4), "FFF7E9", 640, 3, 5)
    light((1.5, 3.6, 4), "FFE6C9", 780, 3.9, 2)
    light((4, -2, 2), "FFC2A5", 170, 2.7, 4)
    light((-3, 2, -1), "FF9D8F", 260, 2, 4)
    stone = mat("Vermilion enamel", "FE450F", 0.32, 0.08, 0, 1.47, 0.13)
    stone2 = mat("Paprika", "CB280C", 0.36, 0.1, 0, 1.49, 0.14)
    stone3 = mat("Terracotta", "FF5D22", 0.31, 0.1, 0, 1.45, 0.20)
    carved = mat("Carved terracotta", "C92F0E", 0.62, 0.04, 0, 1.47, 0.03)
    mortise = mat("Recessed shadow", "7A1806", 0.72, 0.04, 0, 1.45, 0.0)
    bronze = mat("Antique bronze", "D99A4A", 0.27, 0.88, 0, 1.45, 0.18)
    inlay = mat("Bronze inlay", "F0B462", 0.30, 0.78, 0, 1.45, 0.15)
    drums = {
        "base": (-2.95, -1.97, "§ 935", False),
        "drum-1": (-1.97, -1.00, "§ 929", False),
        "drum-2": (-1.00, -0.03, "§ 932", False),
        "drum-3": (-0.03, 0.94, "§ 985", True),
    }
    if which in drums:
        z0, z1, inscription, cap_sock = drums[which]
        _fluted_drum(
            f"Tenorm_{which}",
            z0,
            z1,
            stone,
            carved,
            mortise,
            bronze,
            inlay,
            inscription=inscription,
            capital_socket=cap_sock,
        )
    elif which == "capital":
        for z, r, h, b, m in [
            (0.98, 1.26, 0.12, 0.047, stone),
            (1.105, 1.31, 0.14, 0.064, stone3),
            (1.228, 1.245, 0.10, 0.045, stone2),
            (1.34, 1.37, 0.155, 0.06, stone),
            (1.535, 1.514, 0.29, 0.12, stone3),
            (1.735, 1.62, 0.14, 0.054, stone2),
        ]:
            cylinder((0, 0, z), r, h, m, b)
        plate((0, 0, 1.92), 3.22, 3.22, 0.26, 0.115, stone, 0.065)
        plate((0, 0, 2.10), 3.45, 3.45, 0.18, 0.106, stone3, 0.054)
        bpy.ops.object.text_add(location=(0, -0.03, 2.196))
        t = bpy.context.object
        t.data.body = "§"
        t.data.align_x = "CENTER"
        t.data.align_y = "CENTER"
        t.data.size = 2.91
        t.data.font = bpy.data.fonts.load(
            "/System/Library/Fonts/Supplemental/Georgia Bold.ttf"
        )
        t.data.extrude = 0.044
        t.data.bevel_depth = 0.022
        t.data.bevel_resolution = 4
        t.data.materials.append(stone3)
    v = Vector((0.12, 0.15, -0.08))
    parent = bpy.data.objects.new("lean", None)
    scene.collection.objects.link(parent)
    for item in list(scene.objects):
        if item.type in {"MESH", "CURVE", "FONT"}:
            item.parent = parent
    parent.rotation_euler = (radians(-4), radians(10), radians(-8))
    parent.location = v
    bpy.context.view_layer.update()
    mw = parent.matrix_world
    rot3 = mw.to_3x3()
    # True joint-plane camera-tangent vector: lies strictly inside the flat z_local = const
    # stone joint AND perpendicular to the camera ray (zero depth drift, exact z-order!).
    axis_n = (rot3 @ Vector((0, 0, 1))).normalized()
    cam_fwd = (Vector((0, 0, 0.07)) - Vector((5, -9, 4.6))).normalized()
    slide_world = axis_n.cross(cam_fwd).normalized()
    if slide_world.x < 0:
        slide_world = -slide_world
    depth_world = axis_n.cross(slide_world).normalized()

    p0 = project_pt(mw @ Vector((0, 0, 0)))
    ps = project_pt((mw @ Vector((0, 0, 0))) + slide_world)
    pd = project_pt((mw @ Vector((0, 0, 0))) + depth_world)
    pz = project_pt(mw @ Vector((0, 0, 1)))
    joint_zs = [-1.97, -1.00, -0.03, 0.94]
    body_zs = [-1.485, -0.515, 0.455, 1.78]
    slide_len = ((ps[0] - p0[0]) ** 2 + (ps[1] - p0[1]) ** 2) ** 0.5
    depth_len = ((pd[0] - p0[0]) ** 2 + (pd[1] - p0[1]) ** 2) ** 0.5
    return {
        "slide_axis": [
            round((ps[0] - p0[0]) / slide_len, 5),
            round((ps[1] - p0[1]) / slide_len, 5),
        ],
        "slide_unit": round(slide_len, 5),
        "depth_unit": round(depth_len, 5),
        "up_axis": [round(pz[0] - p0[0], 5), round(pz[1] - p0[1], 5)],
        "joint_centers": [project_pt(mw @ Vector((0, 0, z))) for z in joint_zs],
        "joint_radii": [round(_tenorm_radius(z) * slide_len, 5) for z in joint_zs],
        "joint_ry": [round(_tenorm_radius(z) * depth_len, 5) for z in joint_zs],
        "body_centers": [project_pt(mw @ Vector((0, 0, z))) for z in body_zs],
    }


for part in ("base", "drum-1", "drum-2", "drum-3", "capital"):
    key = f"tenorm-{part}"
    if key in artwork:
        meta = _tenorm_part(part)
        finish_part(key, group="tenorm", extra=meta)


def brand(id, w, loc, material, d=0.09, b=0.014, path_indices=None):
    data = bpy.data.curves.new(id, "CURVE")
    data.dimensions = "2D"
    data.fill_mode = "BOTH"
    data.resolution_u = 18
    data.extrude = d / 2
    data.bevel_depth = b
    data.bevel_resolution = 5
    scale, cx, cy = {
        "myrodex": (240, 500, 500),
        "respond": (608, 304, 303),
        "spacebar": (658, 329, 256),
    }[id]

    def pt(x, y):
        return ((x - cx) * w / scale, (cy - y) * w / scale, 0)

    def flush(pts):
        if not pts:
            return
        if sum((a - b) ** 2 for a, b in zip(pts[-1][1], pts[0][1])) < 1e-8:
            pts[0][0] = pts[-1][0]
            pts = pts[:-1]
        sp = data.splines.new("BEZIER")
        sp.bezier_points.add(len(pts) - 1)
        sp.use_cyclic_u = True
        for p, (left, co, right) in zip(sp.bezier_points, pts):
            p.co = co
            p.handle_left_type = "FREE"
            p.handle_right_type = "FREE"
            p.handle_left = left
            p.handle_right = right

    all_paths = json.load(open(os.path.join(out, id + ".json")))
    paths = all_paths if path_indices is None else [all_paths[i] for i in path_indices]
    for path in paths:
        x = y = 0
        pts = []
        for cmd, *args in path:
            if cmd == "Z":
                flush(pts)
                pts = []
                continue
            if cmd == "M":
                flush(pts)
                pts = []
            if cmd == "H":
                x = args[0]
            elif cmd == "V":
                y = args[0]
            else:
                x, y = args[-2:]
            p = pt(x, y)
            if pts and pts[-1][1] == p:
                continue
            if cmd == "C":
                pts[-1][2] = pt(*args[0:2])
                pts.append([pt(*args[2:4]), p, p])
            else:
                pts.append([p, p, p])
        flush(pts)
    ob = bpy.data.objects.new(id, data)
    scene.collection.objects.link(ob)
    ob.location = loc
    ob.data.materials.append(material)
    return ob


def text_glyph(
    s,
    loc,
    size,
    material,
    depth=0.001,
    font="Arial Bold",
    spacing=1.0,
    alignment="CENTER",
):
    bpy.ops.object.text_add(location=loc)
    ob = bpy.context.object
    ob.data.body = s
    ob.data.align_x = alignment
    ob.data.align_y = "CENTER"
    ob.data.space_character = spacing
    ob.data.size = size
    ob.data.font = bpy.data.fonts.load(
        "/System/Library/Fonts/Supplemental/" + font + ".ttf"
    )
    ob.data.extrude = depth
    ob.data.bevel_depth = 0.0006
    ob.data.bevel_resolution = 2
    ob.data.materials.append(material)
    return ob


def tilt(angles):
    a = bpy.data.objects.new("Group", None)
    scene.collection.objects.link(a)
    for it in list(scene.objects):
        if it.type in {"MESH", "CURVE", "FONT"}:
            it.parent = a
    a.rotation_euler = tuple(radians(deg) for deg in angles)


def badge(front=True, strap=False):
    """The Myrodex badge, on its strap for the cover or cut loose for the card that hangs it up."""
    if strap:
        init(7.5, eye=(1.1, -3.3, 10), focus=(0, 0.36, 0.12), world="AF85FE", power=0.39)
    else:
        # Seen straight from the front, so the page can turn it. 200 px per unit.
        init(5.8, eye=(0, 0.2, 10), focus=(0, 0.2, 0), world="AF85FE", power=0.39)
        scene.camera.rotation_euler = (0, 0, 0)
        scene.render.resolution_x = round(quality * 3.9 / 5.8)
    light((-5, -2, 5), "FEDFFD", 365, 1.8, 5)
    light((5, 4, 4.8), "ECE7FF", 460, 1.25, 3)
    light((2, -4.5, 2.1), "A49BFF", 205, 3.8, 0.7)
    if strap:
        light((-3, -3, -1), "BD7BFF", 300, 2.2, 3.6)
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.look = "None"
    scene.view_settings.exposure = -0.56
    key = mat("Ultraviolet", "7917E8", 0.36, 0.1, 0.0, 1.5, 0.13)
    frame = mat("Light violet", "B989FF", 0.17, 0.54, 0, 1.49, 0.62)
    trim = mat("Chrome", "E8CBFF", 0.19, 0.88, 0, 1.4, 0.42)
    white = mat("Ivory", "FFF6FE", 0.26, 0.09, 0, 1.47, 0.38, 0.07)
    dark = mat("Black ink", "18094A", 0.28, 0.22, 0, 1.38, 0.22)
    low = mat("Pattern", "8640EE", 0.26, 0.40)
    silver = mat("Latch", "DDDAFF", 0.215, 0.86)
    plate((0, -0.17, 0), 3.7, 4.89, 0.23, 0.33, frame, 0.089)
    plate((0, -0.17, 0.112), 3.64, 4.83, 0.08, 0.29, key, 0.037)
    edging(0.155, 3.44, 4.63, 0.19, 0.012, frame).location.y = -0.17
    plate((0, 1.92, 0.17), 1.01, 0.185, 0.054, 0.09, dark, 0.022)
    plate((0, 1.92, 0.20), 0.97, 0.119, 0.052, 0.059, silver, 0.018)
    if strap:
        plate((0, 5.12, 0.025), 0.72, 6.14, 0.11, 0.08, mat("Woven", "4516C2", 0.49, 0.06), 0.03)
        for i in range(19):
            x = -0.318 + i * 0.035
            curve([(x, 2.3, 0.082), (x, 8.17, 0.082)], 0.0037, low)
    plate((0, 2.43, 0.213), 0.57, 1.19, 0.086, 0.14, dark, 0.027)
    plate((0, 2.49, 0.273), 0.55, 0.91, 0.075, 0.132, trim, 0.027)
    if not front:
        # An empty field: the page writes the visitor's details into it.
        plate((0, -0.42, 0.149), 3.185, 3.6, 0.033, 0.16, white, 0.014)
        return
    for i in range(19):
        ang = pi * 0.95 * (i / 18)
        pts = [
            (
                x / 35 * 3.36 - 1.68,
                -0.58 + 0.18 * sin(ang * 1.17 + x / 35 * 5) + i * 0.083,
                0.155,
            )
            for x in range(36)
        ]
        curve(pts, 0.0046, low)
    cylinder((0, 2.455, 0.338), 0.157, 0.081, silver, 0.026)
    cylinder((0, 2.455, 0.381), 0.10, 0.017, dark, 0.006)
    text_glyph(
        "M Y R O D E X",
        (-1.48, 1.475, 0.157),
        0.178,
        white,
        0.002,
        "Arial Bold",
        1.0,
        "LEFT",
    )
    text_glyph(
        "MD / 01", (1.48, 1.475, 0.157), 0.14, white, 0.002, "Andale Mono", 1, "RIGHT"
    )
    brand("myrodex", 2.76, (0, 0.26, 0.23), white, 0.134, 0.021)
    text_glyph("ALL ACCESS", (0, -0.91, 0.158), 0.38, white, 0.002, "Arial Black", 1.11)
    plate((0, -1.804, 0.149), 3.185, 0.84, 0.033, 0.116, white, 0.014)
    random.seed(790)
    x = -1.38
    while x < 1.38:
        size = random.choice((0.012, 0.03, 0.046, 0.023, 0.02))
        cube((x, -1.751, 0.17), (size, 0.42, 0.009), dark, 0)
        x += size + random.choice((0.015, 0.026, 0.037))
    text_glyph(
        "T E A M   O P E R A T I O N S",
        (0, -2.083, 0.174),
        0.112,
        dark,
        0.0004,
        "Andale Mono",
    )
    if strap:
        tilt((9, -9, -5))


def space():
    init(7.15, (3.4, -7.7, 7.3), (0, 0, 0.2), world="A2C0F6", power=0.52)
    studio()
    ink = mat("Blue key", "1240FA", 0.26, 0.08, 0, 1.43, 0.18)
    bottom = mat("Lower shell", "092592", 0.31, 0.1)
    white = mat("White lettering", "FFFFFF", 0.33, 0.06, 0, 1.46, 0.22)
    dark = mat("Ink", "323873", 0.24, 0.15)
    shell = mat("Cream keys", "D6E4FF", 0.27, 0.1, 0, 1.42, 0.15)

    def keycap(x, y, z, w, h, m):
        plate(
            (x, y, z - 0.32),
            w + 0.08,
            h + 0.08,
            0.28,
            0.266,
            bottom if m == ink else dark,
            0.104,
        )
        ob = plate((x, y, z), w, h, 0.78, 0.26, m, 0.16)
        for v in ob.data.vertices:
            if v.co.z > 0:
                v.co.x *= 1 - 0.29 / w
                v.co.y *= 1 - 0.29 / h

    keycap(0, -0.55, 0, 5.13, 2.07, ink)
    brand("spacebar", 1.04, (0, -0.52, 0.40), white, 0.017, 0.007)
    for i in range(3):
        x = (i - 1) * 1.78
        y = 1.34
        z = i * 0.145 - 0.085
        keycap(x, y, z, 1.61, 1.45, shell)
        if i == 0:
            text_glyph("esc", (x, y, z + 0.395), 0.40, dark, 0.001, "Arial Bold")
        if i == 1:
            for j in [-1, 0, 1]:
                cylinder((x + 0.185 * j, y, z + 0.397), 0.056, 0.012, dark, 0.003)
        if i == 2:
            plate((x, y, z + 0.397), 0.52, 0.058, 0.018, 0.02, dark, 0.005)
            for j in [-1, 1]:
                o = plate(
                    (x + 0.145, y + 0.105 * j, z + 0.4),
                    0.33,
                    0.058,
                    0.018,
                    0.024,
                    dark,
                    0.006,
                )
                o.rotation_euler.z = -j * 0.72
    tilt((8, 1, 4))


def respond():
    init(6.55, (1.1, -5.7, 9), (0, 0, 0), world="FFD3A4", power=0.66)
    light((-3, 0, 6), "FFF5E1", 610, 2.3, 4.2)
    light((3, 4.1, 3), "FCF5FF", 610, 1.1, 5.2)
    light((3, -5, 2), "FFC085", 290, 3, 0.8)
    light((-3.9, -4, 1.1), "DDE1FF", 360, 0.9, 4)
    graphite = mat("Graphite", "171727", 0.22, 0.21, 0.07, 1.47, 0.62)
    face = mat("Face", "191622", 0.27, 0.21, 0, 1.45, 0.25)
    white = mat("Porcelain", "FFFFFF", 0.2, 0.09, 0, 1.46, 0.24, 0.1)
    ink = mat("Rim", "14141A", 0.22, 0.38)
    plate((0, 0, -0.16), 4.15, 4.15, 0.42, 1.02, ink, 0.18)
    plate((0, 0, 0.11), 4.11, 4.11, 0.42, 1.02, graphite, 0.17)
    plate((0, 0, 0.31), 3.92, 3.92, 0.15, 0.93, face, 0.068)
    brand("respond", 2.54, (0, 0, 0.435), white, 0.11, 0.035)
    plate(
        (1.66, 1.59, 0.48),
        1.28,
        1.04,
        0.38,
        0.46,
        mat("Notification", "FF3813", 0.21, 0.12, 0, 1.45, 0.56),
        0.125,
    )
    for x in [1.38, 1.66, 1.94]:
        cylinder((x, 1.59, 0.681), 0.085, 0.024, white, 0.011)
    tilt((14, -11, -7))


for name, options in {
    "myro": {"strap": True},
    "badge": {},
    "badge-back": {"front": False},
}.items():
    if name in artwork:
        badge(**options)
        finish(name)
if "space" in artwork:
    space()
    finish("space")
if "respond" in artwork:
    respond()
    finish("respond")


def _space_cat_brand(loc, material, expr="normal"):
    """Render the Spacebar cat mark with normal, blink (happy squint), or perk (wide eyes + ears) expression."""
    paths = json.load(open(os.path.join(out, "spacebar.json")))
    body_and_eyes = []
    # Path 0 in spacebar.json holds 3 closed subpaths: [silhouette, right_eye, left_eye].
    raw = paths[0]
    subpaths = []
    cur = []
    for item in raw:
        cur.append(item)
        if item[0] == "Z":
            subpaths.append(cur)
            cur = []
    silhouette = [list(cmd) for cmd in subpaths[0]]
    if expr == "perk":
        # Perk both ear peaks slightly upward (smaller Y in SVG coords).
        for idx, cmd in enumerate(silhouette):
            if cmd[0] == "L" and cmd[2] < 120:
                silhouette[idx] = [cmd[0], cmd[1], cmd[2] - 28.0]
            elif cmd[0] == "C":
                vals = list(cmd[1:])
                for j in range(1, len(vals), 2):
                    if vals[j] < 90:
                        vals[j] -= 24.0
                silhouette[idx] = ["C", *vals]

    def rect_eye(x0, y0, x1, y1, r):
        return [
            ["M", x1, y0 + r],
            ["C", x1, y0, x1, y0, x1 - r, y0],
            ["H", x0 + r],
            ["C", x0, y0, x0, y0, x0, y0 + r],
            ["V", y1 - r],
            ["C", x0, y1, x0, y1, x0 + r, y1],
            ["H", x1 - r],
            ["C", x1, y1, x1, y1, x1, y1 - r],
            ["V", y0 + r],
            ["Z"],
        ]

    if expr == "blink":
        # Happy squint / blink slits.
        eyes = rect_eye(350.0, 294.0, 506.0, 326.0, 14.0) + rect_eye(152.0, 294.0, 308.0, 326.0, 14.0)
    elif expr == "perk":
        # Alert wide eyes.
        eyes = rect_eye(344.0, 206.0, 512.0, 394.0, 42.0) + rect_eye(146.0, 206.0, 314.0, 394.0, 42.0)
    else:
        eyes = subpaths[1] + subpaths[2]

    body_and_eyes.append(silhouette + eyes)

    data = bpy.data.curves.new("spacebar_" + expr, "CURVE")
    data.dimensions = "2D"
    data.fill_mode = "BOTH"
    data.resolution_u = 18
    data.extrude = 0.017 / 2
    data.bevel_depth = 0.007
    data.bevel_resolution = 5
    scale, cx, cy, w = 658, 329, 256, 1.04

    def pt(x, y):
        return ((x - cx) * w / scale, (cy - y) * w / scale, 0)

    def flush(pts):
        if not pts:
            return
        if sum((a - b) ** 2 for a, b in zip(pts[-1][1], pts[0][1])) < 1e-8:
            pts[0][0] = pts[-1][0]
            pts = pts[:-1]
        sp = data.splines.new("BEZIER")
        sp.bezier_points.add(len(pts) - 1)
        sp.use_cyclic_u = True
        for p, (left, co, right) in zip(sp.bezier_points, pts):
            p.co = co
            p.handle_left_type = "FREE"
            p.handle_right_type = "FREE"
            p.handle_left = left
            p.handle_right = right

    for path in body_and_eyes:
        x = y = 0
        pts = []
        for cmd, *cargs in path:
            if cmd == "Z":
                flush(pts)
                pts = []
                continue
            if cmd == "M":
                flush(pts)
                pts = []
            if cmd == "H":
                x = cargs[0]
            elif cmd == "V":
                y = cargs[0]
            else:
                x, y = cargs[-2:]
            p = pt(x, y)
            if pts and pts[-1][1] == p:
                continue
            if cmd == "C":
                pts[-1][2] = pt(*cargs[0:2])
                pts.append([pt(*cargs[2:4]), p, p])
            else:
                pts.append([p, p, p])
        flush(pts)
    ob = bpy.data.objects.new("spacebar_" + expr, data)
    scene.collection.objects.link(ob)
    ob.location = loc
    ob.data.materials.append(material)
    return ob


def _mx_switch(x, y, z_pcb, stem_mat, housing_mat, clear_mat, brass_mat, led_mat):
    """Build a crisp translucent Cherry MX-style switch strictly inside the keycap's interior cavity."""
    # Lower switch housing seated on PCB
    plate((x, y, z_pcb + 0.055), 0.72, 0.72, 0.11, 0.08, housing_mat, 0.014)
    # Translucent polycarbonate upper housing (tapered pyramid cap)
    plate((x, y, z_pcb + 0.155), 0.56, 0.56, 0.10, 0.06, clear_mat, 0.016)
    # Visible helical brass spring coiled around the center column inside the clear housing
    pts = []
    for k in range(44):
        t = k / 43.0
        a = t * 4.5 * 2 * pi
        pts.append((x + 0.115 * cos(a), y + 0.115 * sin(a), z_pcb + 0.06 + t * 0.15))
    curve(pts, 0.013, brass_mat, False)
    # North-facing SMD LED window on upper rim of switch housing
    plate((x, y + 0.23, z_pcb + 0.125), 0.22, 0.08, 0.04, 0.02, led_mat, 0.008)
    # Signature '+' Cherry MX cross stem rising cleanly above upper housing (staying < z_pcb + 0.34)
    cube((x, y, z_pcb + 0.245), (0.26, 0.082, 0.14), stem_mat, 0.008)
    cube((x, y, z_pcb + 0.245), (0.082, 0.26, 0.14), stem_mat, 0.008)


def _space_part(which):
    init(7.15, (3.4, -7.7, 7.3), (0, 0, 0.2), world="A2C0F6", power=0.52)
    studio()
    ink = mat("Blue key", "1240FA", 0.26, 0.08, 0, 1.43, 0.18)
    bottom = mat("Lower shell", "092592", 0.31, 0.1)
    white = mat("White lettering", "FFFFFF", 0.33, 0.06, 0, 1.46, 0.22)
    dark = mat("Ink", "323873", 0.24, 0.15)
    shell = mat("Cream keys", "D6E4FF", 0.27, 0.1, 0, 1.42, 0.15)
    pcb_fr4 = mat("Matte indigo PCB", "131842", 0.44, 0.12, 0, 1.45, 0.16)
    housing = mat("Switch base", "1C2254", 0.34, 0.14)
    clear_pc = mat("Clear PC housing", "DDEAFF", 0.06, 0.04, 0.90, 1.52, 0.78)
    brass = mat("Brass spring", "F5BE4F", 0.18, 0.94, 0, 1.45, 0.28)
    chrome = mat("Chrome wire", "E8F0FF", 0.12, 0.96, 0, 1.45, 0.40)
    silk = mat("Silkscreen", "C9D8FF", 0.38, 0.08, 0, 1.45, 0.10, 0.12)
    copper = mat("Copper trace", "D99A4A", 0.26, 0.88)
    led_blue = mat("SMD LED", "78C8FF", 0.16, 0.1, 0, 1.45, 0.3, 0.65)
    led_amber_off = mat("SMD Amber", "7A5A32", 0.24, 0.25, 0, 1.45, 0.25, 0.06)
    stem_esc = mat("Stem Esc", "5C6BFF", 0.24, 0.08, 0, 1.45, 0.25)
    stem_dots = mat("Stem Dots", "2CB8FF", 0.24, 0.08, 0, 1.45, 0.25)
    stem_arrow = mat("Stem Arrow", "7E5CFF", 0.24, 0.08, 0, 1.45, 0.25)
    stem_bar = mat("Stem Bar", "1955FF", 0.22, 0.08, 0, 1.45, 0.28)
    dip_body = mat("DIP red-gold", "1E245C", 0.30, 0.25)

    def key_base(x, y, z, w, h, m):
        plate(
            (x, y, z - 0.32),
            w + 0.08,
            h + 0.08,
            0.28,
            0.266,
            bottom if m == ink else dark,
            0.104,
        )

    def key_cap(x, y, z, w, h, m):
        ob = plate((x, y, z), w, h, 0.78, 0.26, m, 0.16)
        for v in ob.data.vertices:
            if v.co.z > 0:
                v.co.x *= 1 - 0.29 / w
                v.co.y *= 1 - 0.29 / h

    top_specs = [((i - 1) * 1.78, 1.34, i * 0.145 - 0.085) for i in range(3)]
    bar_y = -0.55
    bar_z_pcb = -0.175
    dip_x, dip_y = 0.96, bar_y + 0.06

    if which == "top-pcb":
        top_stems = [stem_esc, stem_dots, stem_arrow]
        for (x, y, z), sm in zip(top_specs, top_stems):
            key_base(x, y, z, 1.61, 1.45, shell)
            z_pcb = z - 0.175
            plate((x, y, z_pcb), 1.34, 1.18, 0.03, 0.14, pcb_fr4, 0.008)
            for sx in (-0.50, 0.50):
                for sy in (-0.42, 0.42):
                    cylinder((x + sx, y + sy, z_pcb + 0.017), 0.048, 0.008, copper, 0.002, 24)
            _mx_switch(x, y, z_pcb + 0.015, sm, housing, clear_pc, brass, led_blue)
    elif which == "esc":
        x, y, z = top_specs[0]
        key_cap(x, y, z, 1.61, 1.45, shell)
        text_glyph("esc", (x, y, z + 0.395), 0.40, dark, 0.001, "Arial Bold")
    elif which == "dots":
        x, y, z = top_specs[1]
        key_cap(x, y, z, 1.61, 1.45, shell)
        for j in [-1, 0, 1]:
            cylinder((x + 0.185 * j, y, z + 0.397), 0.056, 0.012, dark, 0.003)
    elif which == "arrow":
        x, y, z = top_specs[2]
        key_cap(x, y, z, 1.61, 1.45, shell)
        plate((x, y, z + 0.397), 0.52, 0.058, 0.018, 0.02, dark, 0.005)
        for j in [-1, 1]:
            o = plate(
                (x + 0.145, y + 0.105 * j, z + 0.4),
                0.33,
                0.058,
                0.018,
                0.024,
                dark,
                0.006,
            )
            o.rotation_euler.z = -j * 0.72
    elif which == "bar-pcb":
        key_base(0, bar_y, 0, 5.13, 2.07, ink)
        plate((0, bar_y, bar_z_pcb), 4.78, 1.76, 0.032, 0.18, pcb_fr4, 0.008)
        # Routed copper PCB traces across the spacebar plate
        curve(
            [
                (-2.15, bar_y + 0.52, bar_z_pcb + 0.018),
                (-1.20, bar_y + 0.52, bar_z_pcb + 0.018),
                (-0.85, bar_y + 0.28, bar_z_pcb + 0.018),
                (-0.38, bar_y + 0.28, bar_z_pcb + 0.018),
            ],
            0.016,
            copper,
        )
        curve(
            [
                (2.15, bar_y + 0.52, bar_z_pcb + 0.018),
                (1.35, bar_y + 0.52, bar_z_pcb + 0.018),
                (1.05, bar_y + 0.22, bar_z_pcb + 0.018),
                (0.38, bar_y + 0.22, bar_z_pcb + 0.018),
            ],
            0.016,
            copper,
        )
        curve(
            [
                (-1.75, bar_y - 0.56, bar_z_pcb + 0.018),
                (-0.80, bar_y - 0.56, bar_z_pcb + 0.018),
                (-0.52, bar_y - 0.34, bar_z_pcb + 0.018),
            ],
            0.014,
            copper,
        )
        # Center MX switch on spacebar
        _mx_switch(0.0, bar_y, bar_z_pcb + 0.016, stem_bar, housing, clear_pc, brass, led_blue)
        # Dual plate-mount stabilizer housings at x = +-1.65 + polished chrome wire bar linking them
        for sx in (-1.65, 1.65):
            plate((sx, bar_y, bar_z_pcb + 0.07), 0.36, 0.56, 0.12, 0.05, housing, 0.012)
            cube((sx, bar_y, bar_z_pcb + 0.20), (0.20, 0.07, 0.12), stem_bar, 0.006)
            cube((sx, bar_y, bar_z_pcb + 0.20), (0.07, 0.20, 0.12), stem_bar, 0.006)
        curve(
            [
                (-1.65, bar_y - 0.05, bar_z_pcb + 0.09),
                (-1.65, bar_y - 0.42, bar_z_pcb + 0.085),
                (1.65, bar_y - 0.42, bar_z_pcb + 0.085),
                (1.65, bar_y - 0.05, bar_z_pcb + 0.09),
            ],
            0.036,
            chrome,
        )
        for cx_clip in (-0.88, 0.88):
            plate((cx_clip, bar_y - 0.42, bar_z_pcb + 0.09), 0.18, 0.14, 0.09, 0.03, housing, 0.008)
        # Crisp PCB silkscreen on left flat deck of spacebar PCB
        text_glyph(
            "SPACEBAR",
            (-0.98, bar_y + 0.18, bar_z_pcb + 0.019),
            0.15,
            silk,
            0.003,
            "Andale Mono",
            1.08,
        )
        text_glyph(
            "REV 38d66df",
            (-0.98, bar_y - 0.06, bar_z_pcb + 0.019),
            0.12,
            copper,
            0.003,
            "Andale Mono",
            1.08,
        )
        # Physical gold-plated SND DIP switch block on the right side of the spacebar PCB
        plate((dip_x, dip_y, bar_z_pcb + 0.065), 0.56, 0.34, 0.10, 0.04, dip_body, 0.01)
        plate((dip_x, dip_y, bar_z_pcb + 0.118), 0.44, 0.18, 0.02, 0.02, pcb_fr4, 0.004)
        # Leave recessed DIP slot empty; `spacebar.wesl` draws the live sliding ivory-gold actuator
        # nub + warm amber SMD LED spill.
        plate((dip_x + 0.36, dip_y + 0.14, bar_z_pcb + 0.042), 0.14, 0.10, 0.045, 0.018, housing, 0.008)
        plate((dip_x + 0.36, dip_y + 0.14, bar_z_pcb + 0.068), 0.09, 0.065, 0.02, 0.012, led_amber_off, 0.005)
        for px_off in (-0.16, 0.0, 0.16):
            for py_off in (-0.19, 0.19):
                cube((dip_x + px_off, dip_y + py_off, bar_z_pcb + 0.04), (0.05, 0.06, 0.04), brass, 0.004)
        text_glyph(
            "SND",
            (dip_x, dip_y + 0.30, bar_z_pcb + 0.019),
            0.115,
            silk,
            0.003,
            "Andale Mono",
            1.08,
        )
    elif which == "bar":
        key_cap(0, -0.55, 0, 5.13, 2.07, ink)
    elif which == "cat":
        _space_cat_brand((0, -0.52, 0.40), white, "normal")
    elif which == "cat-blink":
        _space_cat_brand((0, -0.52, 0.40), white, "blink")
    elif which == "cat-perk":
        _space_cat_brand((0, -0.52, 0.40), white, "perk")

    tilt((8, 1, 4))
    bpy.context.view_layer.update()
    grp = bpy.data.objects.get("Group")
    mw = grp.matrix_world
    p0 = project_pt(mw @ Vector((0, 0, 0)))
    pdown = project_pt(mw @ Vector((0, 0, -0.26)))
    p_pcb = project_pt(mw @ Vector((0, 0, bar_z_pcb + 0.02)))
    px = project_pt(mw @ Vector((1, 0, bar_z_pcb + 0.02)))
    py = project_pt(mw @ Vector((0, 1, bar_z_pcb + 0.02)))
    pz = project_pt(mw @ Vector((0, 0, bar_z_pcb + 1.02)))
    dots_pts = [
        project_pt(mw @ Vector((top_specs[1][0] + 0.185 * j, top_specs[1][1], top_specs[1][2] + 0.397)))
        for j in (-1, 0, 1)
    ]
    return {
        "origin_pcb": p_pcb,
        "x_unit": [round(px[0] - p_pcb[0], 5), round(px[1] - p_pcb[1], 5)],
        "y_unit": [round(py[0] - p_pcb[0], 5), round(py[1] - p_pcb[1], 5)],
        "z_unit": [round(pz[0] - p_pcb[0], 5), round(pz[1] - p_pcb[1], 5)],
        "dip_world": [round(dip_x, 4), round(dip_y, 4)],
        "dip_center": project_pt(mw @ Vector((dip_x, dip_y, bar_z_pcb + 0.13))),
        "led_world": [round(dip_x + 0.36, 4), round(dip_y + 0.14, 4)],
        "led_center": project_pt(mw @ Vector((dip_x + 0.36, dip_y + 0.14, bar_z_pcb + 0.075))),
        "keys_uv": [
            project_pt(mw @ Vector((top_specs[0][0], top_specs[0][1], top_specs[0][2] + 0.395))),
            project_pt(mw @ Vector((top_specs[1][0], top_specs[1][1], top_specs[1][2] + 0.397))),
            project_pt(mw @ Vector((top_specs[2][0], top_specs[2][1], top_specs[2][2] + 0.397))),
            project_pt(mw @ Vector((0.0, -0.52, 0.40))),
        ],
        "press_delta": [round(pdown[0] - p0[0], 5), round(pdown[1] - p0[1], 5)],
        "dots": dots_pts,
    }


for part in ("top-pcb", "esc", "dots", "arrow", "bar-pcb", "bar", "cat", "cat-blink", "cat-perk"):
    key = f"space-{part}"
    if key in artwork:
        meta = _space_part(part)
        finish_part(key, group="spacebar", extra=meta)


def _respond_part(which):
    init(6.55, (1.1, -5.7, 9), (0, 0, 0), world="FFD3A4", power=0.66)
    light((-3, 0, 6), "FFF5E1", 610, 2.3, 4.2)
    light((3, 4.1, 3), "FCF5FF", 610, 1.1, 5.2)
    light((3, -5, 2), "FFC085", 290, 3, 0.8)
    light((-3.9, -4, 1.1), "DDE1FF", 360, 0.9, 4)
    graphite = mat("Graphite", "171727", 0.22, 0.21, 0.07, 1.47, 0.62)
    face = mat("Face", "191622", 0.27, 0.21, 0, 1.45, 0.25)
    well_dark = mat("Dock obsidian", "0D0B14", 0.34, 0.28, 0, 1.45, 0.18)
    white = mat("Porcelain", "FFFFFF", 0.2, 0.09, 0, 1.46, 0.24, 0.1)
    ink = mat("Rim", "14141A", 0.22, 0.38)
    amber_gold = mat("MagSafe gold", "F5B041", 0.22, 0.88, 0, 1.45, 0.35, 0.18)
    amber_glow = mat("MagSafe ring", "FF9824", 0.20, 0.65, 0, 1.45, 0.30, 0.55)
    if which in ("body-well", "teardrop"):
        body_objs = [
            plate((0, 0, -0.16), 4.15, 4.15, 0.42, 1.02, ink, 0.18),
            plate((0, 0, 0.11), 4.11, 4.11, 0.42, 1.02, graphite, 0.17),
            plate((0, 0, 0.31), 3.92, 3.92, 0.15, 0.93, face, 0.068),
            brand("respond", 2.54, (0, 0, 0.435), white, 0.11, 0.035, path_indices=[0]),
            # Recessed obsidian + brushed-gold MagSafe dock tucked strictly under the coral pill
            plate((1.48, 1.44, 0.382), 0.84, 0.66, 0.020, 0.28, well_dark, 0.008),
            curve(
                [(1.48 + x, 1.44 + y, 0.394) for x, y in rr(0.76, 0.58, 0.24, 20)],
                0.017,
                amber_glow,
                True,
            ),
            cylinder((1.29, 1.44, 0.395), 0.054, 0.012, amber_gold, 0.004, 64),
            cylinder((1.48, 1.44, 0.395), 0.054, 0.012, amber_gold, 0.004, 64),
            cylinder((1.67, 1.44, 0.395), 0.054, 0.012, amber_gold, 0.004, 64),
            # Milled obsidian socket where the porcelain teardrop seats & liquefies from
            brand("respond", 2.54, (0, 0, 0.387), well_dark, 0.014, 0.006, path_indices=[1]),
        ]
        if which == "teardrop":
            for ob in body_objs:
                ob.visible_camera = False
            brand("respond", 2.54, (0, 0, 0.435), white, 0.11, 0.035, path_indices=[1])
    elif which == "badge":
        plate(
            (1.66, 1.59, 0.48),
            1.28,
            1.04,
            0.38,
            0.46,
            mat("Notification", "FF3813", 0.21, 0.12, 0, 1.45, 0.56),
            0.125,
        )
        for x in [1.38, 1.66, 1.94]:
            cylinder((x, 1.59, 0.681), 0.085, 0.024, white, 0.011)
    tilt((14, -11, -7))
    bpy.context.view_layer.update()
    grp = bpy.data.objects.get("Group")
    mw = grp.matrix_world
    p0 = project_pt(mw @ Vector((0, 0, 0.435)))
    px = project_pt(mw @ Vector((1, 0, 0.435)))
    py = project_pt(mw @ Vector((0, 1, 0.435)))
    pz = project_pt(mw @ Vector((0, 0, 1.435)))
    return {
        "icon_center": project_pt(mw @ Vector((0, 0, 0.31))),
        "badge_center": project_pt(mw @ Vector((1.66, 1.59, 0.48))),
        "dock_center": project_pt(mw @ Vector((1.48, 1.44, 0.394))),
        "teardrop_center": project_pt(mw @ Vector((0.74645, -0.74395, 0.435))),
        "origin0": p0,
        "x_unit": [round(px[0] - p0[0], 5), round(px[1] - p0[1], 5)],
        "y_unit": [round(py[0] - p0[0], 5), round(py[1] - p0[1], 5)],
        "z_unit": [round(pz[0] - p0[0], 5), round(pz[1] - p0[1], 5)],
    }


for part in ("body-well", "teardrop", "badge"):
    key = f"respond-{part}"
    if key in artwork:
        meta = _respond_part(part)
        finish_part(key, group="respond", extra=meta)


def pi_scene():
    init(7.5, (3.7, -8.2, 9.3), focus=(0, 0, 0.2), world="7C73BD", power=0.57)
    light((-5, -3, 8), "F0F5FF", 450, 3, 7)
    light((2, 5, 4), "FFC997", 570, 1.5, 6)
    light((6, -3, 3), "AEABFF", 330, 1.5, 5)
    dark = mat("Integrated circuit", "1B1224", 0.42, 0.19, 0, 1.47, 0.07)
    top = mat("Ceramic", "262339", 0.34, 0.16)
    metal = mat("Die", "C9BFCD", 0.21, 0.84)
    violet = mat("Violet edge", "8172FD", 0.24, 0.6, 0.0, 1.5, 0.4)
    gold = mat("Golden edge", "FFC077", 0.17, 0.71)
    emissive = mat("Phosphor", "FFAC38", 0.23, 0.25, 0, 1.5, 0.12, 0.43)
    plate((0, 0, 0.0), 4.15, 4.15, 0.42, 0.265, dark, 0.11)
    plate((0, 0, 0.246), 3.62, 3.62, 0.135, 0.245, violet, 0.065)
    plate((0, 0, 0.38), 3.47, 3.47, 0.245, 0.21, top, 0.09)
    edging(0.49, 3.245, 3.245, 0.2, 0.018, metal)
    for i in range(13):
        for j in [-1, 1]:
            x = (i - 6) * 0.292
            plate((x, j * 2.28, -0.038), 0.15, 0.685, 0.115, 0.045, gold, 0.04)
            plate((x, j * 2.43, -0.14), 0.15, 0.25, 0.24, 0.046, gold, 0.038)
            plate((j * 2.28, x, -0.038), 0.685, 0.15, 0.115, 0.045, metal, 0.04)
            plate((j * 2.43, x, -0.14), 0.25, 0.15, 0.24, 0.046, metal, 0.038)
    text_glyph("π", (0, 0.17, 0.51), 3.42, emissive, 0.022, "Georgia Bold")
    text_glyph(
        "P I   /   H A R N E S S", (0, -1.23, 0.509), 0.177, gold, 0.0005, "Andale Mono"
    )
    cylinder((-1.37, 1.34, 0.505), 0.072, 0.013, emissive, 0.003)
    tilt((7, -5, 2))


if "pi" in artwork:
    pi_scene()
    finish("pi")


def birthday():
    init(6.7, (2.3, -4.5, 10), focus=(0, 0, 0.03), world="FFE5E1", power=0.57)
    light((-5, -3, 7), "FFEDDC", 550, 4, 5)
    light((4, 4, 4), "FFD9DC", 345, 3, 4)
    light((2, -4, -1), "FFB899", 200, 3, 0.6)
    white = mat("Pages", "FFFBED", 0.44, 0.0)
    red = mat("Spine", "F72C11", 0.33, 0.16, 0, 1.51, 0.22)
    ink = mat("Number", "191831", 0.4, 0.08)
    rings = mat("Binding", "FFEBDD", 0.23, 0.86)
    plate((0, -0.04, -0.2), 4.4, 4.35, 0.27, 0.39, red, 0.095)
    for i in range(7):
        plate(
            (0, -0.04 + i * 0.008, -0.015 + i * 0.061),
            4.19,
            4.19,
            0.058,
            0.33,
            white,
            0.019,
        )
    plate((0, 1.48, 0.382), 4.26, 1.14, 0.20, 0.27, red, 0.083)
    for x in [-1.22, 1.22]:
        cylinder((x, 1.66, 0.47), 0.176, 0.04, ink, 0.014)
        bpy.ops.mesh.primitive_torus_add(
            major_radius=0.384,
            minor_radius=0.10,
            major_segments=64,
            minor_segments=20,
            location=(x, 2.025, 0.4),
            rotation=(0, pi / 2, 0),
        )
        surface(bpy.context.object, rings)
    text_glyph("23", (0, -0.50, 0.379), 2.82, ink, 0.018, "Arial Black", 0.93)
    tilt((11, 2, -1))


if "birthday" in artwork:
    birthday()
    finish("birthday")
