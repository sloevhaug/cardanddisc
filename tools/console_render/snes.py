"""SNES (PAL-style rounded body), built from primitives: 200 x 242 x 72 mm."""
import math

import bpy

from common import *

W, D = 200.0, 242.0
H_FRONT, H_HOOD = 52.0, 72.0
HOOD_Y0 = 112.0
SLOT_Y = 204.0
SLOT_W_MM, SLOT_D_MM = 142.0, 22.0
WELL_Z = H_HOOD - 34.0
CART_W, CART_T = 133.0, 17.0

BODY = "#bdbebb"
BODY_LO = "#a7a8a6"
DARK = "#5f6063"
SLOT_BLACK = "#151517"
FLAP = "#3f4043"


def build(flap=0.0, parts=("shell", "interior", "flaps")):
    body = plastic("snes_body", BODY, rough=0.5, bump=0.05)
    lo = plastic("snes_lo", BODY_LO, rough=0.5, bump=0.05)
    dark = plastic("snes_dark", DARK, rough=0.45, bump=0.03)
    black = plastic("snes_black", SLOT_BLACK, rough=0.5, bump=0.1)
    flapm = plastic("snes_flap", FLAP, rough=0.4, bump=0.0)
    out = {}
    if "shell" in parts:
        base = box("base", (W, D, H_FRONT), (0, D / 2, H_FRONT / 2), r=12, seg=6, mat=body)
        hood = box("hood", (W - 18, D - HOOD_Y0, H_HOOD - H_FRONT + 14), (0, HOOD_Y0 + (D - HOOD_Y0) / 2, H_HOOD - (H_HOOD - H_FRONT + 14) / 2), r=11, seg=6, mat=body)
        add(base, hood)
        shade(base, body)
        slot = box("slot", (SLOT_W_MM, SLOT_D_MM, 60), (0, SLOT_Y, H_HOOD - 20), r=3, seg=3)
        sub(base, slot)
        shell = [base]
        # darker trim round the slot
        trim = box("trim", (SLOT_W_MM + 12, SLOT_D_MM + 12, 1.2), (0, SLOT_Y, H_HOOD + 0.2), r=3, mat=lo)
        sub(trim, box("trim_in", (SLOT_W_MM, SLOT_D_MM, 6), (0, SLOT_Y, H_HOOD)))
        shell.append(trim)
        # a darker band round the front
        shell.append(box("band", (W + 0.4, 4.0, 14.0), (0, 1.5, 22.0), r=1.0, mat=dark))
        for k, x in enumerate((-30, 30)):
            shell.append(box(f"portrec{k}", (36, 3.0, 17), (x, -0.4, 22.0), r=3.0, mat=black))
            shell.append(box(f"portfr{k}", (40, 1.6, 21), (x, 0.2, 22.0), r=4.0, mat=lo))
            shell[-1].location.y -= 0.0
        for k in range(4):
            shell.append(box(f"rib{k}", (W - 40, 1.6, 1.4), (0, HOOD_Y0 - 0.4, 54.0 + k * 3.4), r=0.5, mat=dark))
        # controls on the low front deck
        shell.append(box("pw_rec", (46, 18, 1.6), (-68, 52, H_FRONT + 0.1), r=3, mat=black))
        shell.append(box("pw", (14, 12, 7), (-76, 52, H_FRONT + 3.0), r=2.5, mat=dark))
        shell.append(box("reset", (30, 16, 6), (-16, 52, H_FRONT + 2.0), r=3.2, mat=dark))
        shell.append(box("eject_rec", (22, 36, 1.6), (70, 56, H_FRONT + 0.1), r=3, mat=black))
        shell.append(box("eject", (14, 22, 8), (70, 52, H_FRONT + 3.5), r=3.0, mat=dark))
        shell.append(cyl("led", 2.4, 1.4, (-12, 22.0, H_FRONT + 0.2), mat=emissive("snes_led", "#ff3b2a", 3.0)))
        for o in shell:
            o.name = "shell_" + o.name
        out["shell"] = shell
    if "interior" in parts:
        well = box("well", (SLOT_W_MM - 2, SLOT_D_MM - 2, 46), (0, SLOT_Y, H_HOOD - 24.0), mat=black)
        well.name = "int_well"
        out["interior"] = [well]
    if "flaps" in parts:
        fl = []
        half = (SLOT_D_MM - 1.0) / 2.0
        for k, side in enumerate((-1, 1)):
            hy = SLOT_Y + side * (SLOT_D_MM / 2.0 - 0.5)
            piv = pivot(f"flap_pivot{k}", (0, hy, H_HOOD - 0.8))
            f = box(f"flap{k}", (SLOT_W_MM - 2.0, half, 1.6), (0, hy - side * half / 2.0, H_HOOD - 0.8), r=0.5, mat=flapm)
            f.name = f"flap{k}"
            parent(f, piv)
            piv.rotation_euler = (side * math.radians(flap * 88.0), 0, 0)
            fl.append(f)
        out["flaps"] = fl
    return out


ANCHOR_WORLD = (0.0, 0.0, 0.0)
TARGET = (0.0, D / 2.0, 30.0)
PX_PER_MM = 1.5
ANCHOR_PX = (360.0, 470.0)
