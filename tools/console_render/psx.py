"""Original PlayStation (SCPH-1002 proportions), built from primitives: 270 x 188 x 60 mm."""
import math

import bpy

from common import *

W, D, H_BODY, H_TOP = 270.0, 188.0, 42.0, 60.0
LID_C = (8.0, 104.0)
LID_R = 76.0
HINGE = (LID_C[0], LID_C[1] + LID_R - 2.0, H_BODY)
WELL_FLOOR = H_BODY - 28.0 + 7.0
SPINDLE = (LID_C[0], LID_C[1], WELL_FLOOR + 6.0)

GREY = "#b9b8b2"
GREY_DARK = "#9b9a95"
BLACK = "#1a1a1c"
WELL = "#262629"


def build(lid_deg=0.0, parts=("body", "lid")):
    grey = plastic("psx_grey", GREY, rough=0.5, bump=0.04)
    grey_d = plastic("psx_grey_d", GREY_DARK, rough=0.5, bump=0.04)
    black = plastic("psx_black", BLACK, rough=0.35, bump=0.0)
    well = plastic("psx_well", WELL, rough=0.6, bump=0.12)
    out = {}
    if "body" in parts:
        body = box("psx_body", (W, D, H_BODY), (0, D / 2, H_BODY / 2), r=6, seg=5, mat=grey)
        ring = box("seam", (W + 3, D + 3, 1.3), (0, D / 2, 15.0), mat=black)
        sub(ring, box("seam_in", (W - 1.8, D - 1.8, 4), (0, D / 2, 15.0)))
        pocket = cyl("pocket", LID_R - 4.0, 30, (LID_C[0], LID_C[1], H_BODY - 13.0), mat=well)
        sub(body, pocket)
        cradle = cyl("cradle", LID_R - 5.0, 3.0, (LID_C[0], LID_C[1], WELL_FLOOR - 1.5), mat=well)
        rim = cyl("rim", LID_R - 3.2, 2.2, (LID_C[0], LID_C[1], H_BODY - 1.1), mat=well)
        sub(rim, cyl("rim_in", LID_R - 5.2, 3, (LID_C[0], LID_C[1], H_BODY - 1.1)))
        table = cyl("table", 24.0, 5.5, (*LID_C, WELL_FLOOR + 2.0), mat=black, bevel=1.0)
        hub = cyl("hub", 7.5, 5.0, (*LID_C, WELL_FLOOR + 6.0), mat=grey_d, bevel=0.8)
        slit = box("laser", (14, 58, 3), (LID_C[0] + 2, LID_C[1] - 36, WELL_FLOOR + 0.6), mat=black)
        bar = box("rail", (4, 52, 4), (LID_C[0] + 40, LID_C[1] - 6, WELL_FLOOR + 1.0), mat=grey_d)
        part = [body, ring, cradle, rim, table, hub, slit, bar]
        part.append(box("power", (30, 22, 5), (-100, 38, H_BODY + 1.0), r=3, mat=grey))
        part.append(box("power_ring", (34, 26, 1.4), (-100, 38, H_BODY - 0.2), r=2, mat=black))
        part.append(box("reset", (22, 12, 4), (-100, 78, H_BODY + 0.6), r=2.5, mat=grey))
        part.append(box("reset_ring", (26, 16, 1.4), (-100, 78, H_BODY - 0.2), r=2, mat=black))
        part.append(cyl("led", 3.4, 1.6, (-100, 101, H_BODY + 0.3), mat=emissive("led", "#37e05a", 6.0)))
        part.append(box("open", (30, 20, 6), (111, 42, H_BODY + 1.4), r=3.5, mat=grey))
        part.append(box("open_ring", (34, 24, 1.4), (111, 42, H_BODY - 0.2), r=2, mat=black))
        for i, x in enumerate((-104, -62)):
            part.append(box(f"pad{i}", (34, 1.2, 15), (x, 0.0, 12.0), r=2.5, mat=black))
            part.append(box(f"padfr{i}", (38, 0.8, 19), (x, 0.4, 12.0), r=3, mat=grey_d))
            part.append(box(f"mc{i}", (34, 1.2, 6.5), (x, 0.0, 28.5), r=1.5, mat=black))
            part.append(box(f"mcfl{i}", (38, 0.8, 10.5), (x, 0.4, 28.5), r=2.4, mat=grey_d))
        for o in part:
            o.name = "body_" + o.name
        out["body"] = part
    if "lid" in parts:
        piv = pivot("lid_pivot", HINGE)
        lid = []
        z0 = H_BODY
        c = (LID_C[0], LID_C[1])

        def stack(name, r, z, h, mat=grey, r2=None, bevel=0.9):
            lid.append(cyl(name, r, h, (c[0], c[1], z + h / 2), mat=mat, bevel=bevel, r2=r2))

        stack("base", LID_R - 2.0, z0 - 1.0, 6.0, r2=LID_R - 3.5, bevel=1.6)
        stack("ring1", LID_R - 8.0, z0 + 4.5, 2.2, r2=LID_R - 9.0)
        stack("ring2", LID_R - 22.0, z0 + 5.5, 3.2, r2=LID_R - 23.5)
        stack("ring3", LID_R - 36.0, z0 + 7.5, 2.6, r2=LID_R - 37.0)
        stack("pad", 20.0, z0 + 9.2, 3.4, r2=18.0)
        stack("padc", 11.0, z0 + 10.9, 0.9, mat=grey_d, bevel=0.3)
        for k, r in enumerate((LID_R - 14.0, LID_R - 28.0, LID_R - 30.5, LID_R - 42.0)):
            g = cyl(f"gr{k}", r, 0.7, (c[0], c[1], z0 + 5.0 + 3.6 * k), mat=black)
            sub(g, cyl(f"gri{k}", r - 0.7, 1.5, (c[0], c[1], z0 + 5.0 + 3.6 * k)))
            lid.append(g)
        lid.append(cyl("clamp", 13.0, 5.0, (c[0], c[1], z0 - 3.5), mat=grey_d, bevel=1.0))
        lid.append(cyl("clamp_r", 7.0, 6.0, (c[0], c[1], z0 - 4.0), mat=black, bevel=0.6))
        lid.append(cyl("under", LID_R - 4.0, 0.8, (c[0], c[1], z0 - 1.2), mat=grey_d))
        for k, r in enumerate((LID_R - 12.0, LID_R - 30.0, 30.0)):
            u = cyl(f"urib{k}", r, 2.4, (c[0], c[1], z0 - 2.4), mat=grey)
            sub(u, cyl(f"uribi{k}", r - 1.6, 3.0, (c[0], c[1], z0 - 2.4)))
            lid.append(u)
        lid.append(box("tab", (46, 10, 5), (c[0], HINGE[1] + 2.0, z0 + 1.0), r=1.5, mat=grey))
        for o in lid:
            o.name = "lid_" + o.name
            parent(o, piv)
        piv.rotation_euler = (-math.radians(lid_deg), 0, 0)
        out["lid"] = lid
        out["lid_pivot"] = piv
    return out


ANCHOR_WORLD = (0.0, 0.0, 0.0)
TARGET = (0.0, D / 2.0, 22.0)
PX_PER_MM = 1.7
ANCHOR_PX = (360.0, 470.0)
