"""Generate the three dimensional covers from procedural geometry. All dimensions in studio units."""

import bpy, sys, os, random
from mathutils import Vector
from math import sin, cos, pi, radians

args = sys.argv[sys.argv.index("--") + 1 :]
out = os.path.dirname(os.path.abspath(__file__))
quality = int(args[0])
artwork = args[1:]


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
import json


def brand(id, w, loc, material, d=0.09, b=0.014):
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

    for path in json.load(open(os.path.join(out, id + ".json"))):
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
