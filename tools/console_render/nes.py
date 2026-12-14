"""NES front loader (NES-001 proportions), built from primitives: 256 x 203 x 89 mm."""
import math

import bpy

from common import *

W, D, H = 256.0, 203.0, 89.0
DOOR_W, DOOR_H = 136.0, 46.0
DOOR_TOP = 84.0
DOOR_BOTTOM = DOOR_TOP - DOOR_H
OPEN_W, OPEN_H = 130.0, 42.0
CAV_D = 128.0
TRAY_Z = 40.0
TRAY_DROP = 10.0

LIGHT = "#cac6ba"
MID = "#aeaba2"
DARK = "#8c8a83"
BLACK = "#17171a"
CAVITY = "#2e2e32"
METAL = "#8f9094"


def build(door_deg=0.0, tray=0.0, parts=("shell", "interior", "door"), shell_cam=True):
    light = plastic("nes_light", LIGHT, rough=0.5, bump=0.05)
    mid = plastic("nes_mid", MID, rough=0.5, bump=0.05)
    dark = plastic("nes_dark", DARK, rough=0.5, bump=0.05)
    black = plastic("nes_black", BLACK, rough=0.4, bump=0.0)
    cav = plastic("nes_cav", CAVITY, rough=0.7, bump=0.15)
    metal = plastic("nes_metal", METAL, rough=0.3, bump=0.0, spec=0.8)
    out = {}
    if "shell" in parts:
        upper = box("upper", (W, D, H - 30.0), (0, D / 2, 30.0 + (H - 30.0) / 2), r=4.5, seg=5, mat=light)
        base = box("base", (W - 0.6, D - 0.6, 31.0), (0, D / 2, 15.5), r=4.5, seg=5, mat=dark)
        band = box("band", (W + 0.6, D + 0.6, 5.0), (0, D / 2, 30.5), r=1.2, mat=black)
        pocket = box("pocket", (OPEN_W, CAV_D, OPEN_H), (0, CAV_D / 2 - 0.5, DOOR_TOP - OPEN_H / 2 - 1.0))
        sub(upper, pocket)
        sub(band, box("pocket_b", (OPEN_W, CAV_D, OPEN_H), (0, CAV_D / 2 - 0.5, DOOR_TOP - OPEN_H / 2 - 1.0)))
        shell = [upper, base, band]
        # recessed panel for the door
        bezel = box("bezel", (DOOR_W + 8, 3.0, DOOR_H + 8), (0, 0.2, DOOR_TOP - DOOR_H / 2 + 1.0), r=2.0, mat=black)
        sub(bezel, box("bezel_in", (DOOR_W + 3, 6, DOOR_H + 3), (0, 0.0, DOOR_TOP - DOOR_H / 2 + 1.0)))
        sub(bezel, box("bezel_pk", (OPEN_W, 6, OPEN_H), (0, 0.0, DOOR_TOP - OPEN_H / 2 - 1.0)))
        shell.append(bezel)
        # power and reset on the left, a red lamp above them
        shell.append(box("power", (24, 6, 13), (-103, -0.5, 17.0), r=1.8, mat=mid))
        shell.append(box("reset", (24, 6, 13), (-74, -0.5, 17.0), r=1.8, mat=mid))
        shell.append(cyl("lamp", 2.6, 1.6, (-118, -0.3, 46.0), mat=emissive("nes_lamp", "#ff2d1c", 4.0), rot=(90, 0, 0)))
        shell.append(box("plate_l", (62, 1.6, 22), (-90, 0.1, 17.0), r=2.0, mat=dark))
        for k, x in enumerate((-103, -74)):
            shell.append(box(f"btn{k}", (24, 6, 13), (x, -0.8, 17.0), r=1.8, mat=mid))
        # controller ports on the right
        shell.append(box("plate_r", (74, 1.6, 22), (86, 0.1, 17.0), r=2.0, mat=black))
        for k, x in enumerate((68, 104)):
            shell.append(box(f"port{k}", (27, 2.0, 13), (x, -0.3, 17.0), r=2.0, mat=plastic("nes_port", "#08080a", 0.3, 0.0)))
            shell.append(box(f"portk{k}", (23, 2.4, 3.5), (x, -0.45, 20.0), r=0.8, mat=metal))
        # vents on the top
        for side in (-1, 1):
            for k in range(7):
                shell.append(box(f"vent{side}{k}", (44, 2.4, 0.6), (side * 86, 118.0 + k * 8.0, H - 0.2), r=0.4, mat=black))
        for o in shell:
            o.name = "shell_" + o.name
        # the whole top step down toward the front, as on the real unit
        out["shell"] = shell
    if "interior" in parts:
        cavity = box("cavity", (OPEN_W - 4, CAV_D - 6, OPEN_H - 4), (0, CAV_D / 2 + 1.5, DOOR_TOP - OPEN_H / 2 - 1.0), mat=cav)
        rails = [box("rail_l", (4, CAV_D - 14, 6), (-OPEN_W / 2 + 6, CAV_D / 2 + 3, TRAY_Z - 3.0 - tray * TRAY_DROP), mat=metal),
                 box("rail_r", (4, CAV_D - 14, 6), (OPEN_W / 2 - 6, CAV_D / 2 + 3, TRAY_Z - 3.0 - tray * TRAY_DROP), mat=metal)]
        floor = box("floor", (OPEN_W - 12, CAV_D - 18, 2.0), (0, CAV_D / 2 + 3, TRAY_Z - 1.0 - tray * TRAY_DROP), mat=plastic("nes_floor", "#55555b", 0.5, 0.1))
        edge = box("floor_lip", (OPEN_W - 8, 3.0, 5.0), (0, 8.0, TRAY_Z - 2.5 - tray * TRAY_DROP), r=0.8, mat=metal)
        conn = box("conn", (96, 4, 3.0), (0, CAV_D - 12, TRAY_Z - 8.0), mat=plastic("nes_conn", "#b09040", 0.3, 0.0, 0.8))
        part = [cavity, floor, edge, conn] + rails
        for o in part:
            o.name = "int_" + o.name
        out["interior"] = part
    if "door" in parts:
        piv = pivot("door_pivot", (0, -0.6, DOOR_TOP))
        door = box("door", (DOOR_W, 2.6, DOOR_H), (0, -0.6 + 1.3, DOOR_TOP - DOOR_H / 2), r=1.6, mat=light)
        plate = box("door_plate", (DOOR_W - 18, 0.8, 14), (0, -0.6 - 0.1, DOOR_TOP - DOOR_H + 14), r=1.2, mat=mid)
        grip = box("door_grip", (40, 1.4, 4.0), (0, -0.6 - 0.2, DOOR_TOP - DOOR_H + 3.0), r=1.0, mat=mid)
        in_ = box("door_in", (DOOR_W - 6, 0.8, DOOR_H - 6), (0, -0.6 + 2.2, DOOR_TOP - DOOR_H / 2), r=1.0, mat=dark)
        parts_ = [door, plate, grip, in_]
        for o in parts_:
            o.name = "door_" + o.name
            parent(o, piv)
        piv.rotation_euler = (-math.radians(door_deg), 0, 0)
        out["door"] = parts_
        out["door_pivot"] = piv
    return out


ANCHOR_WORLD = (0.0, 0.0, 0.0)
TARGET = (0.0, D / 2.0, 30.0)
PX_PER_MM = 1.55
ANCHOR_PX = (360.0, 470.0)
