"""PS1 jewel case sprites, built in Blender from the proportions of models/psx_case.glb.

The supplied model is two static poses of a case (open and shut) with a game's cover, disc and inlay baked
into its textures and a console wordmark down the spine, so it cannot be posed or relabelled. Its proportions
are used (a 142 x 125 mm case, a 120 mm square insert, a disc of 120 mm on a hub in the tray); the case is
rebuilt here with a plain ridged black spine, a blank insert and clear plastic, and rendered as

- `case`: the closed case seen straight on, the app's shelf face (the insert is the label rectangle) plus the
  clear plastic's highlights as its gloss;
- `tray`: the open tray with the disc taken away, in perspective;
- `back`: the inside of the cover, seen from behind, which the app swings open on its hinge.

The app projects the cover with the camera matrix written next to the tray sprite, so the hinge moves the
way the model would.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy
import numpy as np
from mathutils import Vector

import common
from common import *
from layers import timed

W, H = 142.0, 125.0
SPINE = 14.0
INSERT = 120.0
INSERT_X = 16.0
INSERT_Z = (H - INSERT) / 2.0
DISC_X = 78.0
DISC_Z = H / 2.0
DISC_Y = 6.4
DISC_R = 60.0
LID_T = 2.4
HINGE_Y = 2.0
FRONT_Y = 3.4
BACK_Y = 10.8
FLOOR_Y = 9.9
SHELF_PX = (379, 333)
PPMM = SHELF_PX[0] / W
CAMERA_ANCHOR_PX = (300.0, 420.0)
PAPER = "#d4d1c5"
BLACK = "#121214"


def glass():
    """Clear plastic: mostly see-through, mirror-like where a surface turns away from the camera, so
    the bevels light up as edge highlights and a flat face keeps only a trace of reflection."""
    m = bpy.data.materials.new("glass")
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    clear = nt.nodes.new("ShaderNodeBsdfTransparent")
    gloss = nt.nodes.new("ShaderNodeBsdfGlossy")
    gloss.inputs["Roughness"].default_value = 0.06
    mix = nt.nodes.new("ShaderNodeMixShader")
    lw = nt.nodes.new("ShaderNodeLayerWeight")
    lw.inputs["Blend"].default_value = 0.35
    ramp = nt.nodes.new("ShaderNodeMapRange")
    ramp.inputs["From Min"].default_value = 0.04
    ramp.inputs["From Max"].default_value = 0.3
    ramp.inputs["To Min"].default_value = 0.0
    ramp.inputs["To Max"].default_value = 0.92
    ramp.clamp = True
    nt.links.new(lw.outputs["Facing"], ramp.inputs["Value"])
    nt.links.new(ramp.outputs["Result"], mix.inputs["Fac"])
    nt.links.new(clear.outputs[0], mix.inputs[1])
    nt.links.new(gloss.outputs[0], mix.inputs[2])
    nt.links.new(mix.outputs[0], out.inputs["Surface"])
    return m


def panel(name, loc, size, rot, strength):
    bpy.ops.mesh.primitive_plane_add(size=1.0)
    o = bpy.context.object
    o.name = name
    o.scale = (mm(size[0]), mm(size[1]), 1.0)
    o.location = [mm(v) for v in loc]
    o.rotation_euler = [math.radians(a) for a in rot]
    o.data.materials.append(emissive(name, "#ffffff", strength))
    o.visible_camera = False
    o.visible_diffuse = False
    o.visible_transmission = False
    o.visible_volume_scatter = False
    return o


def lifted(mat):
    bsdf = mat.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Emission Color"].default_value = srgb(PAPER)
    bsdf.inputs["Emission Strength"].default_value = 0.4
    return mat


def build():
    """Everything the three renders pick from; returns the parts by group."""
    black = plastic("case_black", BLACK, rough=0.42, bump=0.02, spec=0.22)
    paper = lifted(plastic("case_paper", PAPER, rough=0.75, bump=0.0, spec=0.2))
    clear = glass()
    out = {}
    ym = (FRONT_Y + BACK_Y) / 2.0
    tray = box("tray", (W, BACK_Y - FRONT_Y, H), (W / 2, ym, H / 2), r=3.0, mat=black)
    cavity = box("cavity", (W - SPINE - 4.0, FLOOR_Y - 1.0, H - 8.0), (SPINE + (W - SPINE) / 2, (FLOOR_Y + 1.0) / 2 - 0.5, H / 2), r=2.0)
    sub(tray, cavity)
    parts = [tray]
    for k in range(int((H - 10) / 3.4)):
        z = 8.0 + 3.4 * k
        parts.append(box(f"rib{k}", (SPINE - 3.0, 0.9, 1.3), (SPINE / 2, FRONT_Y - 0.2, z), r=0.4, mat=black))
    parts.append(cyl("hub", 7.6, FLOOR_Y - DISC_Y - 0.6, (DISC_X, (FLOOR_Y + DISC_Y + 0.6) / 2, DISC_Z), mat=black, rot=(90, 0, 0), bevel=0.5))
    for k in range(10):
        a = math.tau * k / 10
        parts.append(box(f"tooth{k}", (1.6, 1.4, 2.2), (DISC_X + 8.6 * math.cos(a), DISC_Y + 1.0, DISC_Z + 8.6 * math.sin(a)), r=0.3, mat=black, rot=(0, -math.degrees(a), 0)))
    ring = cyl("ring", 63.0, 1.6, (DISC_X, FLOOR_Y - 0.8, DISC_Z), mat=black, rot=(90, 0, 0))
    sub(ring, cyl("ring_in", 61.4, 3.0, (DISC_X, FLOOR_Y - 0.8, DISC_Z), rot=(90, 0, 0)))
    parts.append(ring)
    out["tray"] = parts
    out["insert"] = [box("insert", (INSERT, 0.3, INSERT), (INSERT_X + INSERT / 2, LID_T + 0.4, INSERT_Z + INSERT / 2), mat=paper)]
    lid = box("lid", (W, LID_T, H), (W / 2, LID_T / 2, H / 2), r=1.1, seg=3, mat=clear)
    lip = box("lip", (W - 4.0, 1.2, H - 4.0), (W / 2, -0.3, H / 2), r=0.5, seg=2, mat=clear)
    sub(lip, box("lip_in", (W - 6.2, 3.0, H - 6.2), (W / 2, -0.3, H / 2)))
    hinge = box("hinge_line", (1.1, 1.1, H - 12.0), (SPINE + 0.5, -0.1, H / 2), r=0.4, seg=2, mat=clear)
    out["lid"] = [lid, lip, hinge]
    out["panels"] = [
        panel("pt", (W / 2, -250, H + 260), (900, 900), (0, 0, 0), 14.0),
        panel("pl", (-300, -250, H / 2), (900, 900), (0, 90, 0), 12.0),
        panel("pr", (W + 300, -250, H / 2), (900, 900), (0, -90, 0), 12.0),
        panel("pb", (W / 2, -250, -260), (900, 900), (180, 0, 0), 9.0),
    ]
    return out


def studio(front=True):
    sign = 1.0 if front else -1.0

    def area(name, loc, energy, size, colour=(1, 1, 1)):
        loc = (loc[0], loc[1] * sign, loc[2])
        bpy.ops.object.light_add(type="AREA", location=[mm(v) for v in loc])
        L = bpy.context.object
        L.name = name
        L.data.energy = energy
        L.data.size = mm(size)
        L.data.color = colour
        L.rotation_euler = (Vector((mm(W / 2), 0, mm(H / 2))) - L.location).to_track_quat("-Z", "Y").to_euler()

    area("key", (-420, -1300, 1000), 190000, 700, (1.0, 0.97, 0.92))
    area("fill", (700, -1100, 200), 40000, 900, (0.92, 0.96, 1.0))
    w = bpy.data.worlds.new("w")
    bpy.context.scene.world = w
    w.use_nodes = True
    bg = w.node_tree.nodes["Background"]
    bg.inputs["Color"].default_value = (0.6, 0.6, 0.62, 1)
    bg.inputs["Strength"].default_value = 0.8


def ortho(front):
    """Straight-on orthographic camera over the whole case, from the front or from behind."""
    bpy.ops.object.camera_add()
    cam = bpy.context.object
    cam.name = "cam"
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = mm(W)
    cam.data.clip_end = 1000.0
    y = -1500 if front else 1500
    cam.location = (mm(W / 2), mm(y), mm(H / 2))
    cam.rotation_euler = (math.pi / 2, 0, 0 if front else math.pi)
    bpy.context.scene.camera = cam
    return cam


def perspective():
    common.ELEVATION_DEG = 0.0
    cam = common.camera((W / 2, 0.0, H / 2), PPMM, CAMERA_ANCHOR_PX, (0.0, 0.0, 0.0))
    return cam


def hide(objs, how):
    for o in objs:
        o.hide_render = how == "hidden"
        if o.type == "MESH" and how != "hidden":
            o.hide_render = False


def shoot(size, samples, denoise=True):
    s = bpy.context.scene
    w, h = size
    s.render.resolution_x, s.render.resolution_y = w * SUPER, h * SUPER
    s.render.resolution_percentage = 100
    s.render.use_border = False
    s.cycles.samples = samples
    s.cycles.use_denoising = denoise
    s.render.filepath = "/tmp/_case_render.png"
    bpy.ops.render.render(write_still=True)
    from PIL import Image

    im = np.asarray(Image.open(s.render.filepath).convert("RGBA"), dtype=np.float32) / 255.0
    a = im[..., 3:4]
    pre = np.concatenate([im[..., :3] * a, a], axis=2)
    pre = pre.reshape(h, SUPER, w, SUPER, 4).mean(axis=(1, 3))
    rgb = np.where(pre[..., 3:4] > 1e-4, pre[..., :3] / np.maximum(pre[..., 3:4], 1e-4), 0.0)
    return np.concatenate([np.clip(rgb, 0, 1), pre[..., 3:4]], axis=2)


def lit(lights, on):
    for o in lights:
        o.hide_render = not on


def over(top, bottom):
    ta, ba = top[..., 3:4], bottom[..., 3:4]
    oa = ta + ba * (1 - ta)
    rgb = np.where(oa > 1e-5, (top[..., :3] * ta + bottom[..., :3] * ba * (1 - ta)) / np.maximum(oa, 1e-5), 0.0)
    return np.concatenate([rgb, oa], axis=2)


def render(samples):
    """-> dict(case, gloss, label, tray, tray_at, back, camera). Sprites are straight-alpha float RGBA."""
    reset()
    parts = build()
    studio(True)
    front_lights = [o for o in bpy.data.objects if o.type == "LIGHT"]
    studio(False)
    back_lights = [o for o in bpy.data.objects if o.type == "LIGHT" and o not in front_lights]
    lit(back_lights, False)
    setup_render(samples)
    s = bpy.context.scene
    s.view_settings.exposure = 0.0
    s.render.film_transparent = True
    tray, insert, lid, panels = parts["tray"], parts["insert"], parts["lid"], parts["panels"]
    res = {}

    cam = ortho(True)
    hide(lid, "hidden")
    with timed("case paint"):
        res["case"] = shoot(SHELF_PX, samples)
    hide(tray + insert, "hidden")
    hide(lid, "normal")
    with timed("case glass"):
        res["gloss"] = shoot(SHELF_PX, samples)
    hide(lid, "hidden")
    hide(tray, "hidden")
    hide(insert, "normal")
    insert[0].data.materials[0] = emissive("probe", "#ff00ff", 1.0)
    s.view_settings.view_transform = "Standard"
    probe = shoot(SHELF_PX, 4, False)
    hit = (probe[..., 0] > 0.5) & (probe[..., 2] > 0.5) & (probe[..., 1] < 0.4) & (probe[..., 3] > 0.5)
    ys, xs = np.nonzero(hit)
    res["label"] = (int(xs.min()), int(ys.min()), int(xs.max()) + 1 - int(xs.min()), int(ys.max()) + 1 - int(ys.min()))
    insert[0].data.materials[0] = lifted(plastic("case_paper", PAPER, rough=0.75, bump=0.0, spec=0.2))

    cam = ortho(False)
    s.camera = cam
    lit(front_lights, False)
    lit(back_lights, True)
    hide(tray, "hidden")
    hide(insert, "normal")
    hide(lid, "hidden")
    with timed("back paper"):
        paper = shoot(SHELF_PX, samples)
    hide(insert, "hidden")
    hide(lid, "normal")
    with timed("back glass"):
        glass_back = shoot(SHELF_PX, samples)
    res["back"] = over(glass_back, paper)

    cam = perspective()
    s.camera = cam
    lit(front_lights, True)
    lit(back_lights, False)
    hide(tray, "normal")
    hide(insert, "hidden")
    hide(lid, "hidden")
    with timed("tray"):
        full = shoot(CANVAS, samples)
    ys, xs = np.nonzero(full[..., 3] > 0.003)
    box_ = (int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1)
    res["tray"] = full[box_[1] : box_[3], box_[0] : box_[2]]
    res["tray_at"] = (box_[0], box_[1])
    res["camera"] = projection_matrix(cam)
    res["origin"] = common.project(cam, (0.0, 0.0, H))
    res["disc"] = (DISC_X, DISC_Y, DISC_Z)
    return res


if __name__ == "__main__":
    from PIL import Image

    r = render(int(sys.argv[1]) if len(sys.argv) > 1 else 16)
    D = "/tmp/claude-0/s/159955328510/scratchpad/w/"
    for k in ("case", "gloss", "back", "tray"):
        Image.fromarray((np.clip(r[k], 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA").save(D + f"case_{k}.png")
    print(r["label"], r["tray_at"], r["tray"].shape)
