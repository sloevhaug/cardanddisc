"""Cartridge sprites from the supplied models (models/snes_cart.glb, models/nes_cart.glb).

The shelf and the insert animations show a flat, front-on, near-orthographic face of the cartridge, so the
app's own label can be pasted over it. The label baked into each model's texture is painted out first and
replaced by a blank label surface; a probe render with the label in pure magenta gives its rectangle in
sprite pixels, so no corner is placed by eye.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy
import numpy as np
from mathutils import Vector

from common import *

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
MODELS = os.path.join(ROOT, "models")

BLANK = (0.80, 0.79, 0.75)
CARTS = {
    "snes": {"file": "snes_cart.glb", "width": 156.0, "sprite_w": 360},
    "nes": {"file": "nes_cart.glb", "height": 133.4, "sprite_h": 333},
}


def _pixels(img):
    a = np.empty(len(img.pixels), np.float32)
    img.pixels.foreach_get(a)
    return a.reshape(img.size[1], img.size[0], 4)


def _put(img, a):
    img.pixels.foreach_set(a.reshape(-1))
    img.update()


def _base_image(mat):
    for n in mat.node_tree.nodes:
        if n.type == "BSDF_PRINCIPLED":
            return n.inputs["Base Color"].links[0].from_node.image
    raise RuntimeError("no base colour texture")


def paint_snes(img):
    """Keep the PAL black surround, clear the white panel to a blank label, drop the logos and the
    'PAL VERSION' text. Returns the panel's texel mask (rows from the bottom, as Blender stores them)."""
    a = _pixels(img)
    h, w = a.shape[:2]
    lum = a[..., :3].mean(axis=2)
    top = a[h // 2 :, : w // 2]
    tl = top[..., :3].mean(axis=2)
    black = tl < 0.12
    ys, xs = np.nonzero(black)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    region = np.zeros((h, w), bool)
    region[h // 2 + y0 : h // 2 + y1, x0:x1] = True
    bright = (lum > 0.55) & region
    cols = np.nonzero(bright.sum(axis=0) > (y1 - y0) * 0.5)[0]
    px0, px1 = cols.min(), cols.max() + 1
    rows = np.nonzero(bright[:, px0:px1].sum(axis=1) > (px1 - px0) * 0.5)[0]
    py0, py1 = rows.min(), rows.max() + 1
    panel = np.zeros((h, w), bool)
    panel[py0:py1, px0:px1] = True
    ink = region & ~panel & (lum > 0.18)
    a[ink, :3] = 0.0
    a[panel, :3] = BLANK
    _put(img, a)
    return panel


def paint_nes(img):
    """The label island and its strip on the top edge both go blank; the rest of the texture is grey."""
    a = _pixels(img)
    h, w = a.shape[:2]
    grey = np.median(a[::16, ::16, :3].reshape(-1, 3), axis=0)
    off = np.abs(a[..., :3] - grey).max(axis=2) > 0.12
    n = 16
    cells = off[: h // n * n, : w // n * n].reshape(h // n, n, w // n, n).mean(axis=(1, 3)) > 0.05
    seen = np.zeros_like(cells)
    mask = np.zeros((h, w), bool)
    for sy, sx in zip(*np.nonzero(cells)):
        if seen[sy, sx]:
            continue
        stack, blob = [(sy, sx)], []
        seen[sy, sx] = True
        while stack:
            y, x = stack.pop()
            blob.append((y, x))
            for dy in (-2, -1, 0, 1, 2):
                for dx in (-2, -1, 0, 1, 2):
                    yy, xx = y + dy, x + dx
                    if 0 <= yy < cells.shape[0] and 0 <= xx < cells.shape[1] and cells[yy, xx] and not seen[yy, xx]:
                        seen[yy, xx] = True
                        stack.append((yy, xx))
        if len(blob) > 40:
            ys, xs = zip(*blob)
            y0, y1, x0, x1 = min(ys) * n, (max(ys) + 1) * n, min(xs) * n, (max(xs) + 1) * n
            mask[y0:y1, x0:x1] = True
    a[mask, :3] = BLANK
    _put(img, a)
    return mask


def flatten(obj, mask, base):
    """The other maps carry the label's relief and gloss too: replace them under the label with their
    typical value so nothing of the old art shows through."""
    for n in obj.data.materials[0].node_tree.nodes:
        if n.type != "TEX_IMAGE" or n.image is base:
            continue
        a = _pixels(n.image)
        a[mask] = np.median(a[::16, ::16].reshape(-1, 4), axis=0)
        _put(n.image, a)


def load(kind):
    """Import the model as one mesh with its transforms baked."""
    spec = CARTS[kind]
    bpy.ops.import_scene.gltf(filepath=os.path.join(MODELS, spec["file"]))
    obj = next(o for o in bpy.data.objects if o.type == "MESH")
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.parent_clear(type="CLEAR_KEEP_TRANSFORM")
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    for o in list(bpy.data.objects):
        if o is not obj:
            bpy.data.objects.remove(o, do_unlink=True)
    return obj


def stand(obj, kind):
    """Scale to millimetres (1 unit = 1 cm in the scene), centre on x, put the lower edge on z = 0 and the
    front face on y = 0 facing -Y. The SNES model has its label on +Y, so it is turned half a turn."""
    spec = CARTS[kind]
    me = obj.data
    co = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3).astype(np.float64)
    if kind == "snes":
        co[:, :2] *= -1
    ext = co.max(axis=0) - co.min(axis=0)
    s = mm(spec["width"]) / ext[0] if "width" in spec else mm(spec["height"]) / ext[2]
    co = (co - [(co[:, 0].max() + co[:, 0].min()) / 2, co[:, 1].min(), co[:, 2].min()]) * s
    me.vertices.foreach_set("co", co.astype(np.float32).reshape(-1))
    me.update()
    return (co.max(axis=0) - co.min(axis=0)) * 10.0


def plastic_of(obj):
    nt = obj.data.materials[0].node_tree
    bsdf = nt.nodes["Principled BSDF"]
    bsdf.inputs["Roughness"].default_value = 0.5
    bsdf.inputs["Metallic"].default_value = 0.0
    bsdf.inputs["Specular IOR Level"].default_value = 0.35


def probe_material(obj, mask, size):
    """Emission of the label texels alone, in pure magenta, so a render shows exactly where the label is."""
    img = bpy.data.images.new("probe", size[0], size[1])
    a = np.zeros((size[1], size[0], 4), np.float32)
    a[..., 3] = 1.0
    a[mask, 0] = 1.0
    a[mask, 2] = 1.0
    img.pixels.foreach_set(a.reshape(-1))
    mat = bpy.data.materials.new("probe")
    mat.use_nodes = True
    nt = mat.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = img
    tex.interpolation = "Closest"
    em = nt.nodes.new("ShaderNodeEmission")
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    nt.links.new(tex.outputs["Color"], em.inputs["Color"])
    nt.links.new(em.outputs[0], out.inputs["Surface"])
    return mat


def shoot(ext, ppmm, size, samples, denoise):
    s = bpy.context.scene
    w, h = size
    cam = bpy.data.objects.get("cam")
    if cam is None:
        bpy.ops.object.camera_add(location=(0, -mm(1500), mm(ext[2] / 2)), rotation=(math.pi / 2, 0, 0))
        cam = bpy.context.object
        cam.name = "cam"
        cam.data.type = "ORTHO"
        cam.data.ortho_scale = mm(w / ppmm)
        cam.data.clip_end = 1000.0
        s.camera = cam
    s.render.resolution_x, s.render.resolution_y = w * SUPER, h * SUPER
    s.render.resolution_percentage = 100
    s.cycles.samples = samples
    s.cycles.use_denoising = denoise
    s.render.filepath = "/tmp/_cart_render.png"
    bpy.ops.render.render(write_still=True)
    from PIL import Image

    im = np.asarray(Image.open(s.render.filepath).convert("RGBA"), dtype=np.float32) / 255.0
    a = im[..., 3:4]
    pre = np.concatenate([im[..., :3] * a, a], axis=2)
    pre = pre.reshape(h, SUPER, w, SUPER, 4).mean(axis=(1, 3))
    rgb = np.where(pre[..., 3:4] > 1e-4, pre[..., :3] / np.maximum(pre[..., 3:4], 1e-4), 0.0)
    return np.concatenate([np.clip(rgb, 0, 1), pre[..., 3:4]], axis=2)


def top_view(ext, ppmm, samples):
    """The upper edge face, looked at from straight above: back of the cartridge at the top of the picture."""
    s = bpy.context.scene
    cam = bpy.data.objects["cam"]
    cam.location = (0, mm(ext[1] / 2), mm(ext[2] + 400))
    cam.rotation_euler = (0, 0, 0)
    cam.data.ortho_scale = mm(ext[0])
    size = (round(ext[0] * ppmm), round(ext[1] * ppmm))
    s.render.resolution_x, s.render.resolution_y = size[0] * SUPER, size[1] * SUPER
    s.cycles.samples = samples
    s.render.filepath = "/tmp/_cart_render.png"
    bpy.ops.render.render(write_still=True)
    from PIL import Image

    im = np.asarray(Image.open(s.render.filepath).convert("RGBA"), dtype=np.float32) / 255.0
    a = im[..., 3:4]
    pre = np.concatenate([im[..., :3] * a, a], axis=2)
    pre = pre.reshape(size[1], SUPER, size[0], SUPER, 4).mean(axis=(1, 3))
    rgb = np.where(pre[..., 3:4] > 1e-4, pre[..., :3] / np.maximum(pre[..., 3:4], 1e-4), 0.0)
    return np.concatenate([np.clip(rgb, 0, 1), pre[..., 3:4]], axis=2)


def sprite(kind, samples):
    """The cartridge's front face as straight-alpha RGBA, its size, and the label rectangle in sprite pixels."""
    reset()
    obj = load(kind)
    ext = stand(obj, kind)
    spec = CARTS[kind]
    ppmm = spec["sprite_w"] / ext[0] if "sprite_w" in spec else spec["sprite_h"] / ext[2]
    size = (round(ext[0] * ppmm), round(ext[2] * ppmm))
    img = _base_image(obj.data.materials[0])
    mask = {"snes": paint_snes, "nes": paint_nes}[kind](img)
    flatten(obj, mask, img)
    plastic_of(obj)
    studio()
    setup_render(samples)
    s = bpy.context.scene
    s.view_settings.exposure = 0.0
    face = shoot(ext, ppmm, size, samples, True)
    keep = obj.data.materials[0]
    obj.data.materials[0] = probe_material(obj, mask, img.size)
    s.view_settings.view_transform = "Standard"
    probe = shoot(ext, ppmm, size, 8, False)
    from PIL import Image

    Image.fromarray((np.clip(probe, 0, 1) * 255).astype(np.uint8), "RGBA").save("/tmp/claude-0/s/159955328510/scratchpad/w/probe.png")
    Image.fromarray((np.clip(face, 0, 1) * 255).astype(np.uint8), "RGBA").save("/tmp/claude-0/s/159955328510/scratchpad/w/face.png")
    r, g, b, a = (probe[..., i] for i in range(4))
    hit = (r > 0.5) & (b > 0.5) & (g < 0.4) & (a > 0.5)
    ys, xs = np.nonzero(hit)
    rect = (int(xs.min()), int(ys.min()), int(xs.max()) + 1 - int(xs.min()), int(ys.max()) + 1 - int(ys.min()))
    top = None
    if kind == "snes":
        obj.data.materials[0] = keep
        top = top_view(ext, ppmm, samples)
    return face, rect, ext, top


def studio():
    def area(name, loc, energy, size, colour=(1, 1, 1)):
        bpy.ops.object.light_add(type="AREA", location=[mm(v) for v in loc])
        L = bpy.context.object
        L.name = name
        L.data.energy = energy
        L.data.size = mm(size)
        L.data.color = colour
        L.rotation_euler = (Vector((0, 0, mm(50))) - L.location).to_track_quat("-Z", "Y").to_euler()

    area("key", (-380, -520, 520), 60000, 520, (1.0, 0.97, 0.92))
    area("fill", (520, -420, 120), 9000, 700, (0.92, 0.96, 1.0))
    area("top", (0, -120, 700), 14000, 600)
    w = bpy.data.worlds.new("w")
    bpy.context.scene.world = w
    w.use_nodes = True
    bg = w.node_tree.nodes["Background"]
    bg.inputs["Color"].default_value = (0.72, 0.73, 0.75, 1)
    bg.inputs["Strength"].default_value = 0.8


if __name__ == "__main__":
    import sys

    kind = sys.argv[1]
    face, rect, ext, _ = sprite(kind, 24)
    from PIL import Image

    Image.fromarray((face * 255 + 0.5).astype(np.uint8), "RGBA").save(f"/tmp/claude-0/s/159955328510/scratchpad/w/cart_{kind}.png")
    print(kind, face.shape, rect, ext)
