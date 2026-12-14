"""Render the SNES, NES and PlayStation layers and pack them into the app's assets.

    python3 tools/console_render/build.py [snes] [nes] [psx] [snes_cart] [nes_cart] [psx_case] [--quick] [--pack-only]

Renders go to tools/console_render/.cache (one .npy per layer, premultiplied canvas pixels);
packing writes assets/console_*.png and crates/slot-ui/src/console_art.rs.
"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

import cart as cart_mod
import case as case_mod
import nes as nes_mod
import psx as psx_mod
import snes as snes_mod
from common import *
from layers import *

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
CACHE = os.path.join(HERE, ".cache")
ASSETS = os.path.join(ROOT, "assets")
BAND_Y = CANVAS[1] - 58

QUICK = "--quick" in sys.argv
SAMPLES = 14 if QUICK else 56
SAMPLES_MASK = 10


def setup(mod):
    reset()
    return mod


def prime(mod, **kw):
    reset()
    objs = mod.build(**kw)
    lights()
    cam = camera(mod.TARGET, mod.PX_PER_MM, mod.ANCHOR_PX, mod.ANCHOR_WORLD)
    setup_render(SAMPLES)
    sc = Scene()
    flat = []
    for v in objs.values():
        flat.extend(v if isinstance(v, list) else [v])
    sc.remember(flat)
    return objs, cam, sc


def save_layer(console, name, rgb_pre, alpha, region, frame=None):
    """Store a straight-alpha layer cropped to its own bounding box. `rgb_pre` is the
    premultiplied complete render, `alpha` the mask coverage."""
    os.makedirs(CACHE, exist_ok=True)
    a = alpha[..., 0] if alpha.ndim == 3 else alpha
    box_ = bbox(a, 0)
    if box_ is None:
        return None
    x0, y0, x1, y1 = box_
    ca = rgb_pre[..., 3]
    rgb = np.where(ca[..., None] > 1e-4, rgb_pre[..., :3] / np.maximum(ca[..., None], 1e-4), 0.0)
    layer = np.concatenate([np.clip(rgb, 0, 1), a[..., None]], axis=2)[y0:y1, x0:x1]
    ox, oy = region[0] + x0, region[1] + y0
    tag = name if frame is None else f"{name}_{frame:02d}"
    np.save(os.path.join(CACHE, f"{console}_{tag}.npy"), layer.astype(np.float32))
    with open(os.path.join(CACHE, f"{console}_{tag}.json"), "w") as f:
        json.dump({"x": ox, "y": oy, "w": x1 - x0, "h": y1 - y0}, f)
    return ox, oy


def mask_of(sc, region, on, off):
    sc.mode(off, "holdout")
    sc.mode(on, "normal")
    m = render_rgba(region, SAMPLES_MASK, denoise=False)
    return m[..., 3]


def complete(region):
    return render_rgba(region, SAMPLES)


def save_cam(console, cam, extra):
    P = projection_matrix(cam)
    d = {"P": P.tolist(), **extra}
    os.makedirs(CACHE, exist_ok=True)
    with open(os.path.join(CACHE, f"{console}_cam.json"), "w") as f:
        json.dump(d, f)


# ----------------------------------------------------------------------------- PS1


PSX_FRAMES = 16
PSX_OPEN_DEG = 100.0
PSX_REGION = (40, 0, 680, 480)


def render_psx():
    objs, cam, sc = prime(psx_mod, lid_deg=0)
    body, lid, piv = objs["body"], objs["lid"], objs["lid_pivot"]
    region = PSX_REGION
    sc.mode(lid, "hidden")
    sc.mode(body, "normal")
    with timed("psx body"):
        comp = complete(region)
    save_layer("psx", "body", comp, comp[..., 3], region)
    top = int(np.nonzero(comp[..., 3] > 0.5)[0].min()) + region[1]
    for k in range(PSX_FRAMES):
        deg = PSX_OPEN_DEG * k / (PSX_FRAMES - 1)
        piv.rotation_euler = (-math.radians(deg), 0, 0)
        bpy.context.view_layer.update()
        sc.mode(body, "normal")
        sc.mode(lid, "normal")
        mask = mask_of(sc, region, lid, body)
        box_ = bbox(mask, 6)
        r = (region[0] + box_[0] // 2 * 2, region[1] + box_[1] // 2 * 2, region[0] + (box_[2] + 1) // 2 * 2, region[1] + (box_[3] + 1) // 2 * 2)
        sc.mode(body, "normal")
        sc.mode(lid, "normal")
        with timed(f"psx lid {k} ({deg:.0f} deg)"):
            comp = complete(r)
        mk = mask_of(sc, r, lid, body)
        save_layer("psx", "lid", comp, mk, r, k)
    save_cam(
        "psx",
        cam,
        {
            "top": top,
            "spindle": list(psx_mod.SPINDLE),
            "seat_z": psx_mod.WELL_FLOOR + 4.8,
            "frames": PSX_FRAMES,
            "open_deg": PSX_OPEN_DEG,
        },
    )


# ----------------------------------------------------------------------------- NES

NES_DOOR_FRAMES = 12
NES_DOOR_DEG = 105.0
NES_TRAY_FRAMES = 4
NES_REGION = (60, 90, 660, 480)


def render_nes():
    objs, cam, sc = prime(nes_mod, door_deg=0, tray=0.0, parts=("shell", "interior", "door"))
    shell, inter, door, piv = objs["shell"], objs["interior"], objs["door"], objs["door_pivot"]
    region = NES_REGION
    sc.mode(door, "hidden")
    sc.mode(shell + inter, "normal")
    with timed("nes body"):
        comp = complete(region)
    save_layer("nes", "body", comp, comp[..., 3], region)
    top = int(np.nonzero(comp[..., 3] > 0.5)[0].min()) + region[1]
    hole = mask_of(sc, region, inter, shell)
    sc.mode(shell + inter, "normal")
    shellmask = mask_of(sc, region, shell, inter)
    save_layer("nes", "shell", comp, shellmask, region)
    hb = bbox(hole, 8)
    hr = (region[0] + hb[0] // 2 * 2, region[1] + hb[1] // 2 * 2, region[0] + (hb[2] + 1) // 2 * 2, region[1] + (hb[3] + 1) // 2 * 2)
    for t in range(1, NES_TRAY_FRAMES):
        tray = t / (NES_TRAY_FRAMES - 1)
        reset_scene_tray(objs, tray)
        sc.mode(shell + inter, "normal")
        with timed(f"nes tray {t}"):
            c = complete(hr)
        holes = mask_of(sc, hr, inter, shell)
        save_layer("nes", "tray", c, holes, hr, t)
    reset_scene_tray(objs, 0.0)
    for k in range(NES_DOOR_FRAMES):
        deg = NES_DOOR_DEG * k / (NES_DOOR_FRAMES - 1)
        piv.rotation_euler = (-math.radians(deg), 0, 0)
        bpy.context.view_layer.update()
        sc.mode(shell + inter + door, "normal")
        mask = mask_of(sc, region, door, shell + inter)
        box_ = bbox(mask, 6)
        r = (region[0] + box_[0] // 2 * 2, region[1] + box_[1] // 2 * 2, region[0] + (box_[2] + 1) // 2 * 2, region[1] + (box_[3] + 1) // 2 * 2)
        sc.mode(shell + inter + door, "normal")
        with timed(f"nes door {k} ({deg:.0f} deg)"):
            c = complete(r)
        mk = mask_of(sc, r, door, shell + inter)
        save_layer("nes", "door", c, mk, r, k)
    save_cam(
        "nes",
        cam,
        {
            "top": top,
            "door_frames": NES_DOOR_FRAMES,
            "door_deg": NES_DOOR_DEG,
            "tray_z": nes_mod.TRAY_Z,
            "tray_drop": nes_mod.TRAY_DROP,
        },
    )


def reset_scene_tray(objs, tray):
    """Move the tray parts of the interior to `tray` (0 up .. 1 down)."""
    for o in objs["interior"]:
        if o.name.startswith("int_rail") or o.name in ("int_floor", "int_floor_lip"):
            if "z0" not in o:
                o["z0"] = o.location.z
            o.location.z = o["z0"] - mm(nes_mod.TRAY_DROP) * tray
    bpy.context.view_layer.update()


# ----------------------------------------------------------------------------- SNES

SNES_FLAP_FRAMES = 5
SNES_REGION = (100, 130, 620, 480)
SNES_CUT_Y = snes_mod.SLOT_Y - snes_mod.CART_T / 2.0


def front_copies(objs):
    """Copies of the shell cut to the part in front of the cartridge's front face."""
    out = []
    for o in objs["shell"]:
        d = o.copy()
        d.data = o.data.copy()
        bpy.context.scene.collection.objects.link(d)
        d.name = "front_" + o.name
        cutter = box("cutter", (500, SNES_CUT_Y + 200, 600), (0, (SNES_CUT_Y - 200) / 2.0, 150))
        inter_apply(d, cutter)
        out.append(d)
    return out


def inter_apply(obj, cutter):
    m = obj.modifiers.new("front", "BOOLEAN")
    m.operation = "INTERSECT"
    m.object = cutter
    m.solver = "EXACT"
    apply(obj, m)
    bpy.data.objects.remove(cutter, do_unlink=True)


def render_snes():
    objs, cam, sc = prime(snes_mod, flap=0.0)
    shell, inter, flaps = objs["shell"], objs["interior"], objs["flaps"]
    region = SNES_REGION
    front = front_copies(objs)
    sc.remember(front)
    sc.mode(front, "hidden")
    sc.mode(flaps, "hidden")
    sc.mode(shell + inter, "normal")
    with timed("snes body"):
        comp = complete(region)
    save_layer("snes", "body", comp, comp[..., 3], region)
    top = int(np.nonzero(comp[..., 3] > 0.5)[0].min()) + region[1]
    sc.mode(shell + inter + flaps, "hidden")
    sc.mode(front, "normal")
    fm = render_rgba(region, SAMPLES_MASK, denoise=False)[..., 3]
    save_layer("snes", "front", comp, fm, region)
    sc.mode(front, "hidden")
    sc.mode(shell + inter + flaps, "normal")
    for k in range(SNES_FLAP_FRAMES):
        f = k / (SNES_FLAP_FRAMES - 1)
        for o in flaps:
            pivot_ = o.parent
            side = -1 if pivot_.name.endswith("0") else 1
            pivot_.rotation_euler = (side * math.radians(f * 88.0), 0, 0)
        bpy.context.view_layer.update()
        sc.mode(shell + inter + flaps, "normal")
        mask = mask_of(sc, region, flaps, shell + inter)
        box_ = bbox(mask, 6)
        r = (region[0] + box_[0] // 2 * 2, region[1] + box_[1] // 2 * 2, region[0] + (box_[2] + 1) // 2 * 2, region[1] + (box_[3] + 1) // 2 * 2)
        sc.mode(shell + inter + flaps, "normal")
        with timed(f"snes flaps {k}"):
            c = complete(r)
        mk = mask_of(sc, r, flaps, shell + inter)
        save_layer("snes", "flaps", c, mk, r, k)
    save_cam(
        "snes",
        cam,
        {
            "top": top,
            "slot_y": snes_mod.SLOT_Y,
            "deck_z": snes_mod.H_HOOD,
            "flap_frames": SNES_FLAP_FRAMES,
            "cart_w": snes_mod.CART_W,
            "cart_t": snes_mod.CART_T,
        },
    )


# ----------------------------------------------------------------------------- shelf carts


def render_cart(kind):
    """The cartridge's flat face for the shelf, with its label rectangle, from the supplied model."""
    face, rect, ext, top = cart_mod.sprite(kind, SAMPLES)
    os.makedirs(CACHE, exist_ok=True)
    np.save(os.path.join(CACHE, f"{kind}_cart.npy"), face.astype(np.float32))
    if top is not None:
        np.save(os.path.join(CACHE, f"{kind}_cart_top.npy"), top.astype(np.float32))
    with open(os.path.join(CACHE, f"{kind}_cart.json"), "w") as f:
        json.dump({"label": list(rect), "mm": [float(v) for v in ext]}, f)


def render_case():
    """The PS1 jewel case: shelf face and gloss, the open tray and the inside of the cover, and the camera
    the app projects the swinging cover with."""
    r = case_mod.render(SAMPLES)
    os.makedirs(CACHE, exist_ok=True)
    for k in ("case", "gloss", "back", "tray"):
        np.save(os.path.join(CACHE, f"psx_{k}.npy"), r[k].astype(np.float32))
    with open(os.path.join(CACHE, "psx_case.json"), "w") as f:
        json.dump(
            {
                "label": list(r["label"]),
                "tray_at": list(r["tray_at"]),
                "P": r["camera"].tolist(),
                "origin": list(r["origin"]),
                "disc": list(r["disc"]),
                "mm": [case_mod.W, case_mod.H],
                "disc_r": case_mod.DISC_R,
                "hinge_y": case_mod.HINGE_Y,
            },
            f,
        )


if __name__ == "__main__":
    want = [a for a in sys.argv[1:] if not a.startswith("--")] or ["snes", "nes", "psx", "snes_cart", "nes_cart", "psx_case"]
    if "--pack-only" not in sys.argv:
        for name in want:
            print("rendering", name, flush=True)
            if name == "psx_case":
                render_case()
            elif name.endswith("_cart"):
                render_cart(name[:-5])
            else:
                {"snes": render_snes, "nes": render_nes, "psx": render_psx}[name]()
