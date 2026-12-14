"""Render helpers: object modes, passes, supersampled premultiplied downscale."""
import os
import time

import bpy
import numpy as np
from PIL import Image

from common import *


class Scene:
    """A built scene whose objects can be flipped between normal, holdout and hidden."""

    def __init__(self):
        self.mats = {}

    def remember(self, objs):
        for o in objs:
            if o.name not in self.mats and o.type == "MESH":
                self.mats[o.name] = list(o.data.materials)

    def mode(self, objs, how):
        hold = self._hold()
        for o in objs:
            if o.type != "MESH":
                continue
            self.remember([o])
            o.hide_render = how == "hidden"
            o.visible_camera = how != "ghost"
            mats = self.mats[o.name]
            o.data.materials.clear()
            for m in mats if how != "holdout" else [hold] * max(1, len(mats)):
                o.data.materials.append(m)

    def _hold(self):
        if "holdout" not in bpy.data.materials:
            holdout("holdout")
        return bpy.data.materials["holdout"]


def region_to_border(region):
    x0, y0, x1, y1 = region
    s = bpy.context.scene
    s.render.use_border = True
    s.render.use_crop_to_border = True
    s.render.border_min_x = x0 / CANVAS[0]
    s.render.border_max_x = x1 / CANVAS[0]
    s.render.border_min_y = 1.0 - y1 / CANVAS[1]
    s.render.border_max_y = 1.0 - y0 / CANVAS[1]


def render_rgba(region, samples, denoise=True):
    """Render `region` (x0, y0, x1, y1 in canvas pixels) and return a float32 premultiplied
    RGBA array at canvas resolution (supersampled render, box filtered)."""
    s = bpy.context.scene
    s.cycles.samples = samples
    s.cycles.use_denoising = denoise
    region_to_border(region)
    path = "/tmp/_console_render.png"
    s.render.filepath = path
    bpy.ops.render.render(write_still=True)
    im = np.asarray(Image.open(path).convert("RGBA"), dtype=np.float32) / 255.0
    a = im[..., 3:4]
    pre = np.concatenate([im[..., :3] * a, a], axis=2)
    h, w = pre.shape[:2]
    pre = pre[: h // SUPER * SUPER, : w // SUPER * SUPER]
    pre = pre.reshape(h // SUPER, SUPER, w // SUPER, SUPER, 4).mean(axis=(1, 3))
    return pre


def unpremultiply(pre):
    a = pre[..., 3:4]
    rgb = np.where(a > 1e-4, pre[..., :3] / np.maximum(a, 1e-4), 0.0)
    return np.concatenate([np.clip(rgb, 0, 1), a], axis=2)


def to_u8(straight):
    return np.clip(straight * 255.0 + 0.5, 0, 255).astype(np.uint8)


def bbox(alpha, pad=0, thresh=0.003):
    ys, xs = np.nonzero(alpha > thresh)
    if len(xs) == 0:
        return None
    return (
        max(int(xs.min()) - pad, 0),
        max(int(ys.min()) - pad, 0),
        int(xs.max()) + 1 + pad,
        int(ys.max()) + 1 + pad,
    )


def timed(label):
    class T:
        def __enter__(self):
            self.t = time.time()

        def __exit__(self, *a):
            print(f"  {label}: {time.time() - self.t:.1f}s", flush=True)

    return T()
