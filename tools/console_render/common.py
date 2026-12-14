"""Shared Blender helpers: units, materials, lights, camera, primitives.

One Blender unit is one centimetre; model dimensions are written in millimetres and passed
through `mm`. World axes: +X to the player's right, +Y away from the player (the console's
front face is at y = 0), +Z up.
"""
import math

import bpy
from mathutils import Euler, Vector

ELEVATION_DEG = 30.0
LENS_MM = 110.0
SENSOR_MM = 36.0
CANVAS = (720, 480)
SUPER = 2


def mm(v):
    return v / 10.0


def reset():
    _MATS.clear()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for coll in list(bpy.data.collections):
        bpy.data.collections.remove(coll)


def srgb(h):
    h = h.lstrip("#")
    c = [int(h[i : i + 2], 16) / 255.0 for i in (0, 2, 4)]
    return [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c] + [1.0]


_MATS = {}


def plastic(name, colour, rough=0.42, bump=0.05, spec=0.45, coat=0.0):
    key = (name, colour, rough)
    if key in _MATS:
        return _MATS[key]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = srgb(colour)
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Specular IOR Level"].default_value = spec
    if coat:
        bsdf.inputs["Coat Weight"].default_value = coat
        bsdf.inputs["Coat Roughness"].default_value = 0.15
    if bump:
        tex = nt.nodes.new("ShaderNodeTexNoise")
        tex.inputs["Scale"].default_value = 900.0
        tex.inputs["Detail"].default_value = 3.0
        b = nt.nodes.new("ShaderNodeBump")
        b.inputs["Strength"].default_value = bump
        b.inputs["Distance"].default_value = 0.02
        nt.links.new(tex.outputs["Fac"], b.inputs["Height"])
        nt.links.new(b.outputs["Normal"], bsdf.inputs["Normal"])
    _MATS[key] = m
    return m


def holdout(name="holdout"):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    h = nt.nodes.new("ShaderNodeHoldout")
    nt.links.new(h.outputs[0], out.inputs["Surface"])
    return m


def emissive(name, colour, strength=3.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = srgb(colour)
    bsdf.inputs["Emission Color"].default_value = srgb(colour)
    bsdf.inputs["Emission Strength"].default_value = strength
    return m


def shade(obj, mat, smooth=True):
    obj.data.materials.clear()
    obj.data.materials.append(mat)
    if smooth:
        for p in obj.data.polygons:
            p.use_smooth = True


def _active(obj):
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj


def apply(obj, mod):
    _active(obj)
    bpy.ops.object.modifier_apply(modifier=mod.name)


def box(name, size, loc, r=0.0, seg=4, mat=None, rot=(0, 0, 0)):
    """A cuboid of `size` mm centred on `loc` mm, edges rounded by `r` mm."""
    bpy.ops.mesh.primitive_cube_add(size=1.0)
    o = bpy.context.object
    o.name = name
    o.scale = [mm(s) for s in size]
    o.location = [mm(v) for v in loc]
    o.rotation_euler = Euler([math.radians(a) for a in rot])
    _active(o)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if r > 0:
        b = o.modifiers.new("bev", "BEVEL")
        b.width = mm(r)
        b.segments = seg
        b.limit_method = "ANGLE"
        b.angle_limit = math.radians(30)
        apply(o, b)
    if mat:
        shade(o, mat)
    return o


def cyl(name, r, h, loc, verts=96, mat=None, bevel=0.0, rot=(0, 0, 0), r2=None):
    bpy.ops.mesh.primitive_cone_add(
        vertices=verts, radius1=mm(r), radius2=mm(r if r2 is None else r2), depth=mm(h)
    )
    o = bpy.context.object
    o.name = name
    o.location = [mm(v) for v in loc]
    o.rotation_euler = Euler([math.radians(a) for a in rot])
    _active(o)
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    if bevel > 0:
        b = o.modifiers.new("bev", "BEVEL")
        b.width = mm(bevel)
        b.segments = 3
        b.limit_method = "ANGLE"
        b.angle_limit = math.radians(30)
        apply(o, b)
    if mat:
        shade(o, mat)
    return o


def sub(a, b, keep=False):
    m = a.modifiers.new("cut", "BOOLEAN")
    m.operation = "DIFFERENCE"
    m.object = b
    m.solver = "EXACT"
    apply(a, m)
    if not keep:
        bpy.data.objects.remove(b, do_unlink=True)
    return a


def add(a, b):
    m = a.modifiers.new("uni", "BOOLEAN")
    m.operation = "UNION"
    m.object = b
    m.solver = "EXACT"
    apply(a, m)
    bpy.data.objects.remove(b, do_unlink=True)
    return a


def inter(a, b):
    m = a.modifiers.new("int", "BOOLEAN")
    m.operation = "INTERSECT"
    m.object = b
    m.solver = "EXACT"
    apply(a, m)
    bpy.data.objects.remove(b, do_unlink=True)
    return a


def join(name, objs):
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    j = bpy.context.object
    j.name = name
    return j


def pivot(name, loc):
    e = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(e)
    e.location = [mm(v) for v in loc]
    return e


def parent(child, par):
    mw = child.matrix_world.copy()
    child.parent = par
    child.matrix_parent_inverse = par.matrix_world.inverted()
    child.matrix_world = mw


def lights(strength=1.0):
    def area(name, loc, energy, size, colour=(1, 1, 1)):
        bpy.ops.object.light_add(type="AREA", location=[mm(v) for v in loc])
        L = bpy.context.object
        L.name = name
        L.data.energy = energy * strength
        L.data.size = mm(size)
        L.data.color = colour
        d = Vector((0, mm(110), mm(25))) - L.location
        L.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
        return L

    area("key", (-700, -420, 520), 26000, 420, (1.0, 0.97, 0.92))
    area("fill", (700, -500, 200), 2600, 800, (0.92, 0.96, 1.0))
    area("rim", (80, 520, 520), 6000, 500)
    w = bpy.context.scene.world or bpy.data.worlds.new("w")
    bpy.context.scene.world = w
    w.use_nodes = True
    nt = w.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputWorld")
    bg = nt.nodes.new("ShaderNodeBackground")
    coord = nt.nodes.new("ShaderNodeTexCoord")
    sep = nt.nodes.new("ShaderNodeSeparateXYZ")
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    nt.links.new(coord.outputs["Generated"], sep.inputs[0])
    nt.links.new(sep.outputs["Z"], ramp.inputs["Fac"])
    ramp.color_ramp.elements[0].position = 0.2
    ramp.color_ramp.elements[0].color = (0.10, 0.10, 0.11, 1)
    ramp.color_ramp.elements[1].position = 0.8
    ramp.color_ramp.elements[1].color = (0.9, 0.93, 1.0, 1)
    nt.links.new(ramp.outputs["Color"], bg.inputs["Color"])
    bg.inputs["Strength"].default_value = 0.9 * strength
    nt.links.new(bg.outputs[0], out.inputs[0])


def camera(target, px_per_mm, anchor_px, anchor_world):
    """Perspective camera at ELEVATION_DEG looking at `target` (mm). The world point
    `anchor_world` (mm) lands on pixel `anchor_px` of the CANVAS frame."""
    scene = bpy.context.scene
    el = math.radians(ELEVATION_DEG)
    # pixels per mm at the target plane = (lens / sensor) * W / dist
    dist = LENS_MM / SENSOR_MM * CANVAS[0] / px_per_mm
    t = Vector([mm(v) for v in target])
    pos = t + Vector((0, -math.cos(el), math.sin(el))) * mm(dist)
    bpy.ops.object.camera_add(location=pos)
    cam = bpy.context.object
    cam.name = "cam"
    cam.rotation_euler = (t - pos).to_track_quat("-Z", "Y").to_euler()
    cam.data.lens = LENS_MM
    cam.data.clip_start = 1.0
    cam.data.clip_end = 5000.0
    cam.data.sensor_width = SENSOR_MM
    cam.data.sensor_fit = "HORIZONTAL"
    scene.camera = cam
    scene.render.resolution_x = CANVAS[0] * SUPER
    scene.render.resolution_y = CANVAS[1] * SUPER
    scene.render.resolution_percentage = 100
    bpy.context.view_layer.update()
    # shift so the anchor lands where asked
    from bpy_extras.object_utils import world_to_camera_view

    p = world_to_camera_view(scene, cam, Vector([mm(v) for v in anchor_world]))
    want = (anchor_px[0] / CANVAS[0], 1.0 - anchor_px[1] / CANVAS[1])
    cam.data.shift_x = cam.data.shift_x - (want[0] - p.x)
    cam.data.shift_y = cam.data.shift_y - (want[1] - p.y) * CANVAS[1] / CANVAS[0]
    bpy.context.view_layer.update()
    return cam


def project(cam, pt_mm):
    from bpy_extras.object_utils import world_to_camera_view

    p = world_to_camera_view(
        bpy.context.scene, cam, Vector([mm(v) for v in pt_mm])
    )
    return [p.x * CANVAS[0], (1.0 - p.y) * CANVAS[1]]


def projection_matrix(cam):
    """3x4 matrix P with pixel = (P.X)[:2] / (P.X)[2] for X in millimetres (X, Y, Z, 1)."""
    import numpy as np

    pts = [
        (x, y, z)
        for x in (-120.0, 0.0, 130.0)
        for y in (0.0, 100.0, 200.0)
        for z in (0.0, 40.0, 150.0)
    ]
    rows = []
    for X in pts:
        u, v = project(cam, X)
        Xh = list(X) + [1.0]
        rows.append(Xh + [0.0] * 4 + [-u * c for c in Xh])
        rows.append([0.0] * 4 + Xh + [-v * c for c in Xh])
    a = np.array(rows)
    _, _, vt = np.linalg.svd(a)
    P = vt[-1].reshape(3, 4)
    P = P / P[2, 3]
    worst = 0.0
    for X in pts:
        h = P @ np.array(list(X) + [1.0])
        u, v = project(cam, X)
        worst = max(worst, abs(h[0] / h[2] - u), abs(h[1] / h[2] - v))
    assert worst < 0.02, worst
    return P


def setup_render(samples=48, engine="CYCLES"):
    s = bpy.context.scene
    s.render.engine = engine
    s.cycles.device = "CPU"
    s.cycles.samples = samples
    s.cycles.use_denoising = True
    s.cycles.denoiser = "OPENIMAGEDENOISE"
    s.cycles.max_bounces = 6
    s.cycles.diffuse_bounces = 3
    s.cycles.glossy_bounces = 3
    s.cycles.transmission_bounces = 2
    s.render.film_transparent = True
    s.render.image_settings.file_format = "PNG"
    s.render.image_settings.color_mode = "RGBA"
    s.render.image_settings.color_depth = "8"
    s.view_settings.view_transform = "Filmic" if "Filmic" in [
        i.identifier for i in s.view_settings.bl_rna.properties["view_transform"].enum_items
    ] else "Standard"
    s.view_settings.look = "None"
    s.view_settings.exposure = 0.45
    s.render.threads = 4
    s.cycles.filter_width = 1.5
