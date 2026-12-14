#!/usr/bin/env python3
"""Write the SVG sources for the SNES, NES and PSX consoles at the bottom of the screen.

    python3 tools/console_bands.py
    cargo run -p slot-ui --example raster_consoles

Every file exists twice, `_dark` and `_light`, the way the Game Boy bands do: the footer is
printed white on the dark theme and black on the light one, so the dark console is the same
plastic with the lights down. Coordinates are screen pixels: a band is 720x58 and sits at the
bottom of the screen, a tall piece is the same console drawn taller so it can rise out of it.
"""
import os

OUT = os.path.join(os.path.dirname(__file__), "..", "crates", "slot-ui", "assets")
W = 720


def mix(a, b, k):
    return tuple(round(x + (y - x) * k) for x, y in zip(a, b))


def rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i : i + 2], 16) for i in (0, 2, 4))


def hexs(c):
    return "#%02x%02x%02x" % tuple(max(0, min(255, v)) for v in map(round, c))


class Theme:
    def __init__(self, name):
        self.name = name
        self.dark = name == "dark"

    def c(self, light, dark=None):
        if not self.dark:
            return light
        if dark:
            return dark
        r, g, b = rgb(light)
        return hexs((r * 0.50 + 2, g * 0.50 + 2, b * 0.52 + 4))


def svg(w, h, body, view=None, defs=""):
    vb = view or f"0 0 {w} {h}"
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{vb}">'
        f"<defs>{defs}</defs>{body}</svg>\n"
    )


def lin(id, stops, x1=0, y1=0, x2=0, y2=1):
    s = "".join(f'<stop offset="{o}" stop-color="{c}"/>' for o, c in stops)
    return f'<linearGradient id="{id}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">{s}</linearGradient>'


def rad(id, stops, cx=0.5, cy=0.5, r=0.5):
    s = "".join(
        f'<stop offset="{o}" stop-color="{c}" stop-opacity="{a}"/>' for o, c, a in stops
    )
    return f'<radialGradient id="{id}" cx="{cx}" cy="{cy}" r="{r}">{s}</radialGradient>'


def rect(x, y, w, h, fill, rx=0, extra=""):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{fill}" {extra}/>'


def ell(cx, cy, rx, ry, fill, extra=""):
    return f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="{fill}" {extra}/>'


def line(x1, y1, x2, y2, stroke, w=1, extra=""):
    return f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{stroke}" stroke-width="{w}" {extra}/>'


# ---------------------------------------------------------------- SNES

SNES_WIN = (222, 498)


def snes_window(top, bottom, r=10):
    x0, x1 = SNES_WIN
    return (
        f"M{x0} {top} L{x0} {bottom - r} Q{x0} {bottom} {x0 + r} {bottom} "
        f"L{x1 - r} {bottom} Q{x1} {bottom} {x1} {bottom - r} L{x1} {top} Z"
    )


def snes_body(t):
    g = lin(
        "sb",
        [(0, t.c("#ecebe6")), (0.06, t.c("#d6d4cf")), (0.55, t.c("#c4c2bd")), (1, t.c("#a9a7a2"))],
    )
    return g, rect(0, 0, W, 58, "url(#sb)")


def snes_decor(t):
    purple, hi, lo = t.c("#7a7396", "#4d4868"), t.c("#a29cbd", "#6a6488"), t.c("#4c4666", "#2f2b44")
    groove, light = t.c("#8d8b87"), t.c("#eeede9")
    out = [line(0, 46, W, 46, groove, 1.5), line(0, 47.5, W, 47.5, light, 1, 'opacity="0.55"')]
    # power slider on the left of the bay, eject lever on the right
    for x in (172, 506):
        out.append(rect(x, 17, 42, 22, lo, 4))
        out.append(rect(x + 1.5, 18.5, 39, 19, t.c("#2e2b3c", "#17151f"), 3))
    out.append(rect(184, 15, 14, 26, purple, 3))
    out.append(rect(184, 15, 14, 3, hi, 1.5))
    out.append(line(188, 22, 188, 36, lo, 1))
    out.append(line(194, 22, 194, 36, lo, 1))
    out.append(rect(520, 15, 14, 26, purple, 3))
    out.append(rect(520, 15, 14, 3, hi, 1.5))
    out.append(line(524, 22, 524, 36, lo, 1))
    out.append(line(530, 22, 530, 36, lo, 1))
    return "".join(out)


FLAP_Y = 7


def snes_flap_pair(t):
    a, b = t.c("#4a4a52", "#2c2c32"), t.c("#26262b", "#141418")
    g = lin("fl", [(0, a), (1, b)])
    hi = t.c("#6d6d76", "#3b3b43")
    body = ""
    for x in (0, 139):
        body += rect(x, 0, 137, 14, "url(#fl)", 3) + rect(x + 2, 0.5, 133, 2.5, hi, 1.2)
    return g, body


def snes_back(t, flaps=True):
    g, body = snes_body(t)
    x0, x1 = SNES_WIN
    deep = lin("sd", [(0, t.c("#050507", "#020203")), (1, t.c("#1b1b21", "#0d0d11"))])
    wall = rect(x0 + 14, 3, x1 - x0 - 28, 5, t.c("#26262d", "#15151a"), 2)
    fg, fl = snes_flap_pair(t)
    shut = f'<g transform="translate({x0} {FLAP_Y})">{fl}</g>' if flaps else ""
    return svg(
        W,
        58,
        body
        + f'<path d="{snes_window(-2, 26)}" fill="url(#sd)"/>'
        + wall
        + shut
        + snes_decor(t),
        defs=g + deep + fg,
    )


def snes_front_body(t):
    g, body = snes_body(t)
    x0, x1 = SNES_WIN
    edge_hi, edge_lo = t.c("#f4f3ef"), t.c("#85837f")
    hole = snes_window(-4, 24)
    shape = f'<path d="M0 0H{W}V58H0Z {hole}" fill="url(#sb)" fill-rule="evenodd"/>'
    bevel = (
        f'<path d="{snes_window(-3, 22.5)}" fill="none" stroke="{edge_lo}" stroke-width="2"/>'
        f'<path d="{snes_window(-3, 25)}" fill="none" stroke="{edge_hi}" stroke-width="1.2" opacity="0.8"/>'
    )
    return g, shape + bevel + snes_decor(t)


def snes_front(t):
    g, body = snes_front_body(t)
    return svg(W, 58, body, defs=g)


def snes_plugged(t):
    g, body = snes_front_body(t)
    x0, x1 = SNES_WIN
    cart = t.c("#a8a6a1", "#55544f")
    deep = lin("sd", [(0, t.c("#050507", "#020203")), (1, t.c("#1b1b21", "#0d0d11"))])
    top = (
        f'<path d="{snes_window(-2, 22.5)}" fill="url(#sd)"/>'
        + rect(240, 0, 240, 22, cart)
        + rect(240, 0, 240, 3, t.c("#d3d1cc", "#7e7d78"))
        + "".join(line(250 + i * 10, 7, 250 + i * 10, 19, t.c("#8c8a85", "#3f3e3b"), 2) for i in range(23))
    )
    fg, _ = snes_flap_pair(t)
    y = FLAP_Y
    stubs = "".join(
        f'<polygon points="{p}" fill="url(#fl)"/>'
        for p in (
            f"{x0},{y} 240,{y + 2.3} 240,{y + 16.3} {x0},{y + 14}",
            f"{x1},{y} 480,{y + 2.3} 480,{y + 16.3} {x1},{y + 14}",
        )
    )
    return svg(W, 58, top + stubs + body, defs=g + deep + fg)


def snes_flaps(t):
    g, body = snes_flap_pair(t)
    return svg(276, 14, body, defs=g)


# ---------------------------------------------------------------- NES

NES_H = 154
NES_OPEN = (200, 22, 320, 112)


def nes_body(t):
    ox, oy, ow, oh = NES_OPEN
    hi, body, lo = t.c("#dedbd3"), t.c("#c1beb6"), t.c("#98958d")
    black, black_hi = t.c("#202023", "#0a0a0c"), t.c("#3a3a40", "#1b1b1f")
    g = lin("nb", [(0, hi), (0.02, t.c("#d3d0c8")), (0.14, body), (1, t.c("#aeaba3"))])
    parts = [rect(0, 0, W, NES_H, "url(#nb)")]
    parts.append(rect(0, 0, W, 3, hi))
    parts.append(rect(0, 19, W, 2.5, lo))
    parts.append(rect(0, 21.5, W, 1, t.c("#e9e7e0")))
    for x0, x1 in ((0, ox - 12), (ox + ow + 12, W)):
        parts.append(rect(x0, 46, x1 - x0, 7, black))
        parts.append(rect(x0, 46, x1 - x0, 1.5, black_hi))
    # the console's front seam above the lower panel
    parts.append(line(0, NES_H - 20, W, NES_H - 20, lo, 1.5))
    parts.append(ell(556, 34, 3.2, 3.2, t.c("#c23a2c", "#6a2018")))
    parts.append(ell(556, 33.4, 1.4, 1.2, t.c("#f08a78", "#a04a3c")))
    shade = (
        '<linearGradient id="ns" x1="0" y1="0" x2="1" y2="0">'
        '<stop offset="0" stop-color="#000" stop-opacity="0.16"/>'
        '<stop offset="0.18" stop-color="#000" stop-opacity="0"/>'
        '<stop offset="0.82" stop-color="#000" stop-opacity="0"/>'
        '<stop offset="1" stop-color="#000" stop-opacity="0.16"/></linearGradient>'
    )
    parts.append(f'<defs>{shade}</defs>' + rect(0, 0, W, NES_H, "url(#ns)"))
    # panel seams down the front, a recessed lower panel with vents and a name plate
    for x in (112, 608):
        parts.append(line(x, 22, x, NES_H - 20, lo, 1.5))
        parts.append(line(x + 1.5, 22, x + 1.5, NES_H - 20, t.c("#ecebe5"), 1, 'opacity="0.7"'))
    parts.append(rect(0, NES_H - 20, W, 20, t.c("#aeaba3"), 0, 'opacity="0.55"'))
    parts.append(rect(0, NES_H - 18.5, W, 1.2, t.c("#e4e2db"), 0, 'opacity="0.8"'))
    for x0 in (30, 566):
        for i in range(6):
            parts.append(rect(x0 + i * 20, NES_H - 14, 12, 4, lo, 2))
    parts.append(rect(40, 76, 128, 26, lo, 4))
    parts.append(rect(41.5, 77.5, 125, 23, t.c("#cfccc4"), 3))
    parts.append(rect(50, 84, 70, 3, t.c("#a29f97"), 1.5))
    parts.append(rect(50, 91, 44, 3, t.c("#a29f97"), 1.5))
    parts.append(rect(552, 76, 128, 26, lo, 4))
    parts.append(rect(553.5, 77.5, 125, 23, t.c("#cfccc4"), 3))
    for i in range(5):
        parts.append(rect(566 + i * 20, 84, 12, 10, t.c("#9d9a92"), 2))
    parts.append(
        f'<filter id="gr" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" '
        f'baseFrequency="0.9" numOctaves="2" seed="3"/><feColorMatrix type="saturate" values="0"/></filter>'
        f'<rect width="{W}" height="{NES_H}" filter="url(#gr)" opacity="0.07"/>'
    )
    # frame round the opening
    parts.append(rect(ox - 9, oy - 9, ow + 18, oh + 18, lo, 9))
    parts.append(rect(ox - 6, oy - 6, ow + 12, oh + 12, t.c("#7e7b74", "#262522"), 7))
    parts.append(rect(ox - 6, oy - 6, ow + 12, 2, t.c("#bdbab2", "#4a4945"), 1))
    return g, "".join(parts)


def nes_interior(t):
    ox, oy, ow, oh = NES_OPEN
    g = lin("ni", [(0, "#030304"), (0.35, "#0b0b0e"), (1, "#1a1a1f")])
    s = rect(ox, oy, ow, oh, "url(#ni)", 4)
    s += rect(ox, oy, 10, oh, "#000000", 3, 'opacity="0.55"')
    s += rect(ox + ow - 10, oy, 10, oh, "#000000", 3, 'opacity="0.55"')
    s += rect(ox, oy, ow, 14, "#000000", 4, 'opacity="0.5"')
    s += rect(ox + 14, oy + oh - 24, ow - 28, 12, "#07070a", 2)
    s += rect(ox + 14, oy + oh - 25, ow - 28, 1.6, "#3a3a44", 0.8)
    s += rect(ox + 14, oy + oh - 12, ow - 28, 1.2, "#2a2a32", 0.6)
    for i in range(9):
        s += rect(ox + 30 + i * 32, oy + oh - 22, 14, 8, "#14141a", 1)
    return g, s


def nes_base(t, hole=False):
    g1, body = nes_body(t)
    g2, inner = nes_interior(t)
    ox, oy, ow, oh = NES_OPEN
    if not hole:
        return svg(W, NES_H, body + inner, defs=g1 + g2)
    mask = (
        f'<mask id="m" maskUnits="userSpaceOnUse" x="0" y="0" width="{W}" height="{NES_H}">'
        f'{rect(0, 0, W, NES_H, "#fff")}{rect(ox, oy, ow, oh, "#000", 4)}</mask>'
    )
    return svg(W, NES_H, f'<g mask="url(#m)">{body}</g>', defs=g1 + mask)


def nes_door_group(t):
    ox, oy, ow, oh = NES_OPEN
    a, b = t.c("#2a2a2e", "#0e0e10"), t.c("#0e0e10", "#050506")
    hi = t.c("#4d4d54", "#26262a")
    g = lin("nd", [(0, a), (0.5, t.c("#17171a", "#09090b")), (1, b)])
    s = rect(ox, oy, ow, oh, "url(#nd)", 5)
    s += rect(ox + 2, oy + 1, ow - 4, 4, hi, 2)
    for f in (0.34, 0.44, 0.54, 0.64):
        s += line(ox + 16, oy + oh * f, ox + ow - 16, oy + oh * f, t.c("#050506", "#000000"), 2.5)
        s += line(ox + 16, oy + oh * f + 2.5, ox + ow - 16, oy + oh * f + 2.5, hi, 1, 'opacity="0.5"')
    s += rect(ox + ow / 2 - 26, oy + oh - 20, 52, 10, t.c("#3d3d44", "#1b1b1f"), 4)
    s += rect(ox + ow / 2 - 26, oy + oh - 20, 52, 2.5, hi, 1.2)
    return g, s


def nes_door(t):
    ox, oy, ow, oh = NES_OPEN
    g, s = nes_door_group(t)
    return svg(ow, oh, s, view=f"{ox} {oy} {ow} {oh}", defs=g)


def nes_band(t):
    g1, body = nes_body(t)
    g2, inner = nes_interior(t)
    g3, door = nes_door_group(t)
    return svg(W, 58, body + inner + door, view=f"0 0 {W} 58", defs=g1 + g2 + g3)


# ---------------------------------------------------------------- PSX

PSX_R = 156
PSX_H = PSX_R + 58
PSX_C = (360, 104)
PSX_LID = (178, 90)
PSX_WELL = (172, 86)


def psx_top(t):
    top, hi, lo = t.c("#d2d1cd"), t.c("#e6e5e1"), t.c("#9f9e9a")
    g = lin("pt", [(0, t.c("#bcbbb7")), (0.7, top), (1, hi)])
    front = lin("pf", [(0, t.c("#c2c1bd")), (1, t.c("#9d9c98"))])
    parts = [
        f'<polygon points="104,6 616,6 {W},198 0,198" fill="url(#pt)" stroke="{lo}" stroke-width="1.5" stroke-linejoin="round"/>',
        f'<polyline points="104,7 616,7" stroke="{hi}" stroke-width="1.5" fill="none"/>',
        rect(0, 198, W, 16, "url(#pf)"),
        rect(0, 197, W, 2, hi),
        rect(0, 198.5, W, 1.2, lo),
    ]
    # the front face: open button and two small ones
    parts.append(rect(330, 201, 60, 11, t.c("#8e8d89", "#3b3b38"), 4))
    parts.append(rect(332, 202, 56, 8, t.c("#e1e0dc", "#7c7b78"), 3.5))
    parts.append(rect(334, 202.5, 52, 2, t.c("#f6f5f2", "#8e8d8a"), 1))
    for x in (250, 470):
        parts.append(ell(x, 206, 5.5, 4.2, t.c("#8e8d89", "#3b3b38")))
        parts.append(ell(x, 205.4, 4, 3, t.c("#d6d5d1", "#6f6e6b")))
    return g + front, "".join(parts)


def psx_well(t):
    cx, cy = PSX_C
    rx, ry = PSX_WELL
    wall = lin("pw", [(0, t.c("#3a3b40", "#17171a")), (1, t.c("#585a60", "#26272b"))])
    floor = lin("pg", [(0, t.c("#16161a", "#09090b")), (1, t.c("#2e2f35", "#131316"))])
    hub = lin("ph", [(0, t.c("#a3a4a9", "#505155")), (1, t.c("#6d6e73", "#2e2e31"))])
    s = ell(cx, cy, rx + 7, ry + 5, t.c("#8c8b87", "#34342f"))
    s += ell(cx, cy, rx + 3, ry + 2, t.c("#eceae6", "#7a7974"), 'opacity="0.9"')
    s += ell(cx, cy + 0.5, rx, ry, "url(#pw)")
    s += ell(cx, cy + 5, rx - 12, ry - 12, "url(#pg)")
    s += ell(cx, cy + 6, 38, 19, t.c("#4b4c52", "#1e1f22"))
    s += ell(cx, cy + 4, 36, 18, "url(#ph)")
    s += ell(cx, cy + 6, 14, 7, t.c("#2a2a2e", "#111113"))
    s += ell(cx, cy + 2, 13, 6.5, t.c("#d3d4d8", "#6a6b6f"))
    s += ell(cx, cy + 1, 5, 2.5, t.c("#f4f4f6", "#8b8c90"))
    return wall + floor + hub, s


def psx_base_body(t):
    g1, top = psx_top(t)
    g2, well = psx_well(t)
    return g1 + g2, top + well


def psx_base(t):
    g, body = psx_base_body(t)
    return svg(W, PSX_H, body, defs=g)


def psx_lid_group(t, under=False):
    cx, cy = PSX_C
    rx, ry = PSX_LID
    if under:
        a, b = t.c("#7d7c78", "#2e2e2c"), t.c("#a2a19d", "#44443f")
        rim, ring = t.c("#6c6b67", "#242422"), t.c("#5d5c58", "#1c1c1a")
        s = ell(cx, cy, rx, ry, rim)
        s += ell(cx, cy, rx - 5, ry - 3, "url(#lu)")
        s += ell(cx, cy, 70, 35, ring, 'opacity="0.55"')
        s += ell(cx, cy, 24, 12, t.c("#b4b3af", "#585855"))
        s += ell(cx, cy, 10, 5, t.c("#44443f", "#161615"))
        return lin("lu", [(0, a), (1, b)]), s
    g = rad(
        "lt",
        [(0, t.c("#eeede9"), 1), (0.7, t.c("#d6d5d1"), 1), (1, t.c("#bdbcb8"), 1)],
        cx=0.5,
        cy=0.32,
        r=0.75,
    )
    s = ell(cx, cy, rx, ry, t.c("#a3a29e", "#3a3a37"))
    s += ell(cx, cy - 1, rx - 3, ry - 2.5, "url(#lt)")
    s += ell(cx, cy - 1, rx - 3, ry - 2.5, "none", f'stroke="{t.c("#f6f5f2", "#86857f")}" stroke-width="1.2" opacity="0.8"')
    s += ell(cx, cy + 1, 66, 33, t.c("#bbbab6", "#4a4a47"))
    s += ell(cx, cy, 63, 31, t.c("#cfcecb", "#5f5f5b"))
    s += ell(cx, cy, 40, 20, t.c("#c2c1bd", "#52524f"))
    for i in range(-3, 4):
        x = cx + i * 24
        s += line(x, cy - 76 + abs(i) * 3, x, cy - 52 + abs(i) * 2, t.c("#a9a8a4", "#403f3c"), 2, 'stroke-linecap="round"')
    return g, s


def psx_lid(t, under=False):
    cx, cy = PSX_C
    rx, ry = PSX_LID
    g, s = psx_lid_group(t, under)
    return svg(rx * 2, ry * 2, s, view=f"{cx - rx} {cy - ry} {rx * 2} {ry * 2}", defs=g)


def psx_shadow(t):
    g = rad("sh", [(0, "#000000", 0.7), (0.6, "#000000", 0.35), (1, "#000000", 0)])
    return svg(340, 170, ell(170, 85, 170, 85, "url(#sh)"), defs=g)


def psx_band(t):
    g, body = psx_base_body(t)
    g2, lid = psx_lid_group(t)
    return svg(W, 58, body + lid, view=f"0 {PSX_R} {W} 58", defs=g + g2)


ART = {
    "snes_back": snes_back,
    "snes_back_open": lambda t: snes_back(t, flaps=False),
    "snes_front": snes_front,
    "snes_plugged": snes_plugged,
    "snes_flaps": snes_flaps,
    "nes_band": nes_band,
    "nes_base": nes_base,
    "nes_frame": lambda t: nes_base(t, hole=True),
    "nes_door": nes_door,
    "psx_band": psx_band,
    "psx_base": psx_base,
    "psx_lid": psx_lid,
    "psx_lid_under": lambda t: psx_lid(t, under=True),
    "psx_shadow": psx_shadow,
}


def main():
    for theme in ("dark", "light"):
        t = Theme(theme)
        for name, make in ART.items():
            with open(os.path.join(OUT, f"console_{name}_{theme}.svg"), "w") as f:
                f.write(make(t))
    print(len(ART) * 2, "svgs")


if __name__ == "__main__":
    main()
