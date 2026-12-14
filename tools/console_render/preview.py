import importlib
import sys
import time

sys.path.insert(0, __file__.rsplit("/", 1)[0])

import bpy

from common import *


def shot(mod, path, samples=24, region=None, **kw):
    reset()
    m = importlib.import_module(mod)
    objs = m.build(**kw)
    lights()
    camera(m.TARGET, m.PX_PER_MM, m.ANCHOR_PX, m.ANCHOR_WORLD)
    setup_render(samples)
    s = bpy.context.scene
    if region:
        s.render.use_border = True
        s.render.use_crop_to_border = False
        s.render.border_min_x, s.render.border_max_x = region[0], region[1]
        s.render.border_min_y, s.render.border_max_y = region[2], region[3]
    s.render.filepath = path
    t = time.time()
    bpy.ops.render.render(write_still=True)
    print(mod, "rendered in", round(time.time() - t, 1), "s", path)
    return objs


if __name__ == "__main__":
    mod, out = sys.argv[-3], sys.argv[-2]
    lid = float(sys.argv[-1])
    shot(mod, out, lid_deg=lid)
