#!/usr/bin/env python3
"""FluffOS Tuner icon generator.

Generates the whole UI icon set (24x24, stroke based, `currentColor`) plus the
colored app logo from geometry defined in this file. Signature detail of the
set: square "LED pixels" — the dot-matrix look of a protogen visor.

Usage:
    python3 tools/gen_icons.py            # writes assets/icons/*.svg + logo
    python3 tools/gen_icons.py --raster   # also renders app.ico / PNGs / preview
                                          # (needs rsvg-convert + ImageMagick)
"""

from __future__ import annotations

import math
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ICONS = os.path.join(ROOT, "assets", "icons")

HEAD = (
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" '
    'stroke="currentColor" stroke-width="1.75" stroke-linecap="round" '
    'stroke-linejoin="round">'
)


def f(v: float) -> str:
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s == "-0" else s


def px(x: float, y: float, s: float = 2.0) -> str:
    """A filled LED pixel (rounded square) centered at x, y."""
    return (
        f'<rect x="{f(x - s / 2)}" y="{f(y - s / 2)}" width="{f(s)}" height="{f(s)}" '
        f'rx="{f(s * 0.22)}" fill="currentColor" stroke="none"/>'
    )


def path(d: str, **attrs: str) -> str:
    extra = "".join(f' {k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return f'<path d="{d}"{extra}/>'


def circle(cx: float, cy: float, r: float, filled: bool = False) -> str:
    fill = ' fill="currentColor" stroke="none"' if filled else ""
    return f'<circle cx="{f(cx)}" cy="{f(cy)}" r="{f(r)}"{fill}/>'


def rect(x: float, y: float, w: float, h: float, r: float = 0) -> str:
    return f'<rect x="{f(x)}" y="{f(y)}" width="{f(w)}" height="{f(h)}" rx="{f(r)}"/>'


# ----------------------------------------------------------------- generators


def gear(cx: float, cy: float, r_out: float, r_in: float, teeth: int) -> str:
    """A cog outline: flat-topped teeth, computed point by point."""
    pts = []
    step = 2 * math.pi / teeth
    for i in range(teeth):
        a = i * step - math.pi / 2
        # valley -> rise -> top -> fall
        for da, r in ((-0.5, r_in), (-0.22, r_out), (0.22, r_out), (0.5, r_in)):
            ang = a + da * step
            pts.append((cx + r * math.cos(ang), cy + r * math.sin(ang)))
    d = "M" + " L".join(f"{f(x)} {f(y)}" for x, y in pts) + "Z"
    return path(d)


def rays(cx: float, cy: float, r1: float, r2: float, n: int, offset: float = 0) -> str:
    parts = []
    for i in range(n):
        a = offset + i * 2 * math.pi / n
        parts.append(
            f"M{f(cx + r1 * math.cos(a))} {f(cy + r1 * math.sin(a))}"
            f"L{f(cx + r2 * math.cos(a))} {f(cy + r2 * math.sin(a))}"
        )
    return path("".join(parts))


def star4(cx: float, cy: float, r: float, pinch: float = 0.18) -> str:
    """Four-point sparkle with concave sides (quadratic curves)."""
    k = r * pinch
    d = (
        f"M{f(cx)} {f(cy - r)}"
        f"Q{f(cx + k)} {f(cy - k)} {f(cx + r)} {f(cy)}"
        f"Q{f(cx + k)} {f(cy + k)} {f(cx)} {f(cy + r)}"
        f"Q{f(cx - k)} {f(cy + k)} {f(cx - r)} {f(cy)}"
        f"Q{f(cx - k)} {f(cy - k)} {f(cx)} {f(cy - r)}Z"
    )
    return path(d)


def paw(cx: float, cy: float, s: float = 1.0) -> str:
    """Paw print: a soft main pad and four toe beans."""
    pad = (
        f"M{f(cx)} {f(cy + 0.4 * s)}"
        f"c{f(2.6 * s)} 0 {f(4.6 * s)} {f(2.1 * s)} {f(4.6 * s)} {f(4.1 * s)}"
        f"c0 {f(1.7 * s)} {f(-1.4 * s)} {f(2.4 * s)} {f(-2.6 * s)} {f(2.2 * s)}"
        f"c{f(-0.9 * s)} {f(-0.1 * s)} {f(-1.3 * s)} {f(-0.6 * s)} {f(-2 * s)} {f(-0.6 * s)}"
        f"s{f(-1.1 * s)} {f(0.5 * s)} {f(-2 * s)} {f(0.6 * s)}"
        f"c{f(-1.2 * s)} {f(0.2 * s)} {f(-2.6 * s)} {f(-0.5 * s)} {f(-2.6 * s)} {f(-2.2 * s)}"
        f"c0 {f(-2 * s)} {f(2 * s)} {f(-4.1 * s)} {f(4.6 * s)} {f(-4.1 * s)}Z"
    )
    toes = "".join(
        f'<ellipse cx="{f(cx + dx * s)}" cy="{f(cy + dy * s)}" rx="{f(1.35 * s)}" ry="{f(1.7 * s)}" '
        f'transform="rotate({rot} {f(cx + dx * s)} {f(cy + dy * s)})"/>'
        for dx, dy, rot in ((-5.6, -2.3, -25), (-2.2, -5.6, -8), (2.2, -5.6, 8), (5.6, -2.3, 25))
    )
    return path(pad) + toes


# ----------------------------------------------------------------- icon set

TRAY = "M4 14.5v3.5A2.5 2.5 0 0 0 6.5 20.5h11a2.5 2.5 0 0 0 2.5-2.5v-3.5"
SHIELD = "M12 2.8 4.6 5.6v5.6c0 4.6 3.1 8.3 7.4 9.9 4.3-1.6 7.4-5.3 7.4-9.9V5.6z"

ICON_SET: dict[str, list[str]] = {
    # --- navigation -------------------------------------------------------
    "visor": [
        path("M6.3 8.2 5 3.4l4.4 2.4M17.7 8.2 19 3.4l-4.4 2.4"),
        path("M4 13.5C4 8.8 7.6 5.6 12 5.6s8 3.2 8 7.9v.8c0 3.6-2.9 6.2-6.4 6.2h-3.2C6.9 20.5 4 17.9 4 14.3z"),
        path("M8.2 10.4h7.6a2.6 2.6 0 0 1 2.6 2.6v.2a3 3 0 0 1-3 3H8.6a3 3 0 0 1-3-3V13a2.6 2.6 0 0 1 2.6-2.6z"),
        px(9.4, 13.1, 1.7),
        px(14.6, 13.1, 1.7),
    ],
    "sparkle": [star4(10.5, 13, 8), star4(18.5, 5.5, 2.6, 0.2)],
    "bolt": [path("M13.2 2.5 5 13.2h6.3l-1 8.3 8.2-10.8h-6.3z"), px(19.8, 4.2, 1.7)],
    "gaming": [
        path("M7.2 7h9.6a4.2 4.2 0 0 1 4.2 4.2v3.4a2.9 2.9 0 0 1-5.1 1.9L14.6 15H9.4l-1.3 1.5A2.9 2.9 0 0 1 3 14.6v-3.4A4.2 4.2 0 0 1 7.2 7z"),
        path("M7.6 9.7v3.2M6 11.3h3.2"),
        px(15.6, 10.3, 1.7),
        px(17.6, 12.3, 1.7),
    ],
    "power": [path("M9 2.5v4.5M15 2.5v4.5M6 7h12v3.2a6 6 0 0 1-12 0z"), path("M12 16.2v5.3")],
    "battery": [rect(2.5, 7, 17, 10, 2.6), path("M21.5 10.6v2.8"), px(6.5, 12, 2.2), px(9.7, 12, 2.2), px(12.9, 12, 2.2)],
    "privacy": [
        path(SHIELD),
        path("M8.6 11c1 1.4 2.2 2.1 3.4 2.1s2.4-.7 3.4-2.1"),
        path("M9.6 12.7l-.8 1.1M12 13.3v1.4M14.4 12.7l.8 1.1"),
    ],
    "network": [
        path("M2.8 9.3a13.6 13.6 0 0 1 18.4 0M5.8 12.7a9.2 9.2 0 0 1 12.4 0M8.8 16a4.8 4.8 0 0 1 6.4 0"),
        px(12, 19.4, 2.2),
    ],
    "interface": [rect(3, 4, 18, 16, 3), path("M3 9h18M9 9v11"), px(6, 6.5, 1.3), px(8.3, 6.5, 1.3), path("M12.5 13h5M12.5 16h3")],
    "services": [gear(12, 12, 9.2, 6.6, 8), circle(12, 12, 2.6)],
    "apps": [rect(3.5, 3.5, 7.5, 7.5, 2), rect(13, 3.5, 7.5, 7.5, 2), rect(3.5, 13, 7.5, 7.5, 2), path("M14.6 14.6l4.3 4.3M18.9 14.6l-4.3 4.3")],
    "updates": [
        path("M19.8 10.6A8 8 0 0 0 5.6 7M4.2 13.4A8 8 0 0 0 18.4 17"),
        path("M5.2 3.2v4.2h4.2M18.8 20.8v-4.2h-4.2"),
    ],
    "danger": [path("M10.4 4.3a1.85 1.85 0 0 1 3.2 0l7.3 12.9a1.85 1.85 0 0 1-1.6 2.8H4.7a1.85 1.85 0 0 1-1.6-2.8z"), path("M12 9.3v4.4"), px(12, 16.6, 2)],
    "cleanup": [
        path("M20 3.5 13.6 9.9"),
        path("M11.2 8.6l4.2 4.2-2 6.6-8.6 1.6-1.4-1.4 1.6-8.6z"),
        path("M7.5 15.2 5.4 19.7M10.2 16.4 8.3 20.6"),
        star4(19, 15.5, 2.4, 0.2),
    ],
    "backups": [
        path("M3.6 12A8.4 8.4 0 1 0 6.1 6"),
        path("M3.2 3.4v4.4h4.4"),
        path("M12 7.6V12l3.1 2"),
    ],
    "journal": [rect(4.5, 3, 15, 18, 2.8), px(8.3, 8, 1.6), px(8.3, 12, 1.6), px(8.3, 16, 1.6), path("M11 8h5M11 12h5M11 16h3")],
    "settings": [
        path("M4 7h9M17.5 7H20M4 17h3M11.5 17H20M4 12h12.5M20 12h0"),
        circle(15.2, 7, 2.2),
        circle(9.2, 17, 2.2),
        px(19.6, 12, 1.7),
    ],
    "paw": [paw(12, 13, 1.05)],
    # --- actions & status ---------------------------------------------------
    "check": [path("M5 12.6l4.4 4.4L19 7.4")],
    "close": [path("M6.5 6.5l11 11M17.5 6.5l-11 11")],
    "alert": [circle(12, 12, 9), path("M12 7.4v5.4"), px(12, 16.2, 2)],
    "info": [circle(12, 12, 9), path("M12 11v5.4"), px(12, 7.8, 2)],
    "reboot": [path("M18.6 6.4A8.6 8.6 0 1 0 20.6 12"), path("M20.6 3.6v4.3h-4.3"), path("M12 8v4.6")],
    "admin": [path(SHIELD), path("M8.7 11.8l2.3 2.3 4.4-4.4")],
    "search": [circle(10.5, 10.5, 6.6), path("M15.4 15.4 20.5 20.5"), px(8.4, 8.4, 1.6)],
    "revert": [path("M8.6 14.4 3.9 9.7l4.7-4.7"), path("M4 9.7h10.6a5.4 5.4 0 0 1 0 10.8H10.6")],
    "reset": [path("M3.4 12a8.6 8.6 0 1 0 2.8-6.4L3.4 8.2"), path("M3.4 3.4v4.8h4.8"), px(12, 12, 2.2)],
    "chevron_down": [path("M6 9.5l6 6 6-6")],
    "chevron_right": [path("M9.5 6l6 6-6 6")],
    "globe": [circle(12, 12, 9), path("M3 12h18"), path("M12 3c2.4 2.4 3.7 5.4 3.7 9s-1.3 6.6-3.7 9c-2.4-2.4-3.7-5.4-3.7-9S9.6 5.4 12 3z")],
    "export": [path("M12 14.6V3.4M7.6 7.8 12 3.4l4.4 4.4"), path(TRAY)],
    "import": [path("M12 3.4v11.2M7.6 10.2l4.4 4.4 4.4-4.4"), path(TRAY)],
    "heart": [path("M12 20s-7.6-4.5-7.6-10.1A4.3 4.3 0 0 1 12 7.4a4.3 4.3 0 0 1 7.6 2.5C19.6 15.5 12 20 12 20z")],
    "sun": [circle(12, 12, 4.2), rays(12, 12, 7.2, 9.4, 8)],
    "moon": [path("M20 14.6A8.6 8.6 0 1 1 9.4 4a6.9 6.9 0 0 0 10.6 10.6z"), px(16.6, 5.4, 1.6), px(19.6, 8.6, 1.3)],
    "cpu": [
        rect(6, 6, 12, 12, 2.4),
        rect(9.5, 9.5, 5, 5, 1),
        path("M9 2.6V6M15 2.6V6M9 18v3.4M15 18v3.4M2.6 9H6M2.6 15H6M18 9h3.4M18 15h3.4"),
    ],
    "ram": [
        rect(2.5, 6.5, 19, 9.5, 1.8),
        path("M6 16v3M10 16v3M14 16v3M18 16v3"),
        px(6.8, 11.2, 2.6),
        px(10.6, 11.2, 2.6),
        px(14.4, 11.2, 2.6),
        px(18.2, 11.2, 1.4),
    ],
    "disk": [rect(3, 5, 18, 14, 3), path("M3 13h18M7 16.2h4.5"), px(16.6, 16.2, 1.8)],
    "gpu": [rect(2.5, 6, 19, 11, 2.2), circle(9, 11.5, 3), path("M9 8.5v6M6 11.5h6"), path("M15.6 9.6h3M15.6 13.4h3M5.2 17v2.6")],
    "clock": [circle(12, 12, 9), path("M12 7.2V12l3.4 2.1")],
    "folder": [path("M3 7.6A2.6 2.6 0 0 1 5.6 5h3.5l2.1 2.3h7.2A2.6 2.6 0 0 1 21 9.9v7.5a2.6 2.6 0 0 1-2.6 2.6H5.6A2.6 2.6 0 0 1 3 17.4z")],
    "flag": [path("M5.2 21V4"), path("M5.2 4.6c3.8-1.9 6.9 1.9 10.6 0 1.2-.6 2.2-.7 3-.6v9.6c-.8-.1-1.8 0-3 .6-3.7 1.9-6.8-1.9-10.6 0")],
    "lock": [rect(5, 10.5, 14, 10, 2.6), path("M8.2 10.5V7.6a3.8 3.8 0 0 1 7.6 0v2.9"), px(12, 15.5, 2.2)],
    "temp": [path("M9.8 13.6V5.2a2.2 2.2 0 0 1 4.4 0v8.4a4.2 4.2 0 1 1-4.4 0z"), px(12, 16.8, 2.4), path("M12 9.2v5")],
    "eye": [path("M2.8 12C5 7.9 8.2 5.9 12 5.9s7 2 9.2 6.1c-2.2 4.1-5.4 6.1-9.2 6.1S5 16.1 2.8 12z"), px(12, 12, 3.2)],
    "plus": [path("M12 5v14M5 12h14")],
    "minus": [path("M5 12h14")],
    "layers": [
        path("M12 3.4 21 8l-9 4.6L3 8z"),
        path("M3 12.2l9 4.6 9-4.6M3 16.2l9 4.6 9-4.6"),
    ],
}


def write_icons() -> list[str]:
    os.makedirs(ICONS, exist_ok=True)
    names = []
    for name, parts in ICON_SET.items():
        svg = HEAD + "".join(parts) + "</svg>\n"
        with open(os.path.join(ICONS, f"{name}.svg"), "w", encoding="utf-8") as fh:
            fh.write(svg)
        names.append(name)
    return names


# ----------------------------------------------------------------- logo


def led_pattern(cx: float, cy: float, cells: list[tuple[int, int]], cell: float, color: str) -> str:
    out = []
    for gx, gy in cells:
        x = cx + gx * cell - cell * 0.42
        y = cy + gy * cell - cell * 0.42
        out.append(
            f'<rect x="{f(x)}" y="{f(y)}" width="{f(cell * 0.84)}" height="{f(cell * 0.84)}" '
            f'rx="{f(cell * 0.2)}" fill="{color}"/>'
        )
    return "".join(out)


def logo_svg(backdrop: bool = True) -> str:
    """Byte's head: black fur, white accents, amethyst visor with ^ ^ LED eyes."""
    happy_eye = [(-2, 1), (-1, 0), (0, -1), (1, 0), (2, 1)]
    mouth = [(-2, 0), (-1, 1), (0, 0), (1, 1), (2, 0)]
    cell = 7.2
    leds = (
        led_pattern(101, 123, happy_eye, cell, "url(#led)")
        + led_pattern(155, 123, happy_eye, cell, "url(#led)")
        + led_pattern(128, 152, mouth, 5.4, "#ff6ad5")
    )
    bg = (
        '<rect x="8" y="8" width="240" height="240" rx="58" fill="url(#bg)"/>'
        '<rect x="8.5" y="8.5" width="239" height="239" rx="57.5" fill="none" stroke="#3b2a55" stroke-width="1"/>'
        '<circle cx="128" cy="132" r="96" fill="url(#halo)"/>'
        if backdrop
        else ""
    )
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
<defs>
  <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#2b1846"/><stop offset="1" stop-color="#100a1a"/>
  </linearGradient>
  <radialGradient id="halo" cx="0.5" cy="0.5" r="0.5">
    <stop offset="0" stop-color="#a855f7" stop-opacity="0.35"/><stop offset="1" stop-color="#a855f7" stop-opacity="0"/>
  </radialGradient>
  <linearGradient id="fur" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#2a2233"/><stop offset="1" stop-color="#0d0a12"/>
  </linearGradient>
  <linearGradient id="visor" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#1d1030"/><stop offset="1" stop-color="#07040c"/>
  </linearGradient>
  <linearGradient id="led" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#e9c8ff"/><stop offset="1" stop-color="#b15cff"/>
  </linearGradient>
  <linearGradient id="inner" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#c38bff"/><stop offset="1" stop-color="#7c3aed"/>
  </linearGradient>
  <filter id="glow" x="-50%" y="-50%" width="200%" height="200%">
    <feGaussianBlur stdDeviation="4.5" result="b"/>
    <feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>
  </filter>
</defs>
{bg}
<!-- ears -->
<path d="M62 112 46 34c-1-6 4-10 9-7l58 45z" fill="url(#fur)" stroke="#3b2f48" stroke-width="2" stroke-linejoin="round"/>
<path d="M194 112 210 34c1-6-4-10-9-7l-58 45z" fill="url(#fur)" stroke="#3b2f48" stroke-width="2" stroke-linejoin="round"/>
<path d="M66 92 57 44l36 30z" fill="url(#inner)" opacity="0.9"/>
<path d="M190 92 199 44l-36 30z" fill="url(#inner)" opacity="0.9"/>
<path d="M50 40l-3-11c4-4 9-3 11 0z" fill="#f3eefb"/>
<path d="M206 40l3-11c-4-4-9-3-11 0z" fill="#f3eefb"/>
<!-- head -->
<path d="M44 132c0-48 36-78 84-78s84 30 84 78v12c0 42-36 70-84 70s-84-28-84-70z" fill="url(#fur)" stroke="#3b2f48" stroke-width="2"/>
<!-- cheek fluff (white accents) -->
<path d="M46 150l-14 6 13 5-11 10 16 1-7 12 18-6" fill="#f3eefb" stroke="#f3eefb" stroke-width="2" stroke-linejoin="round"/>
<path d="M210 150l14 6-13 5 11 10-16 1 7 12-18-6" fill="#f3eefb" stroke="#f3eefb" stroke-width="2" stroke-linejoin="round"/>
<path d="M104 206c8 10 16 14 24 14s16-4 24-14l-12 3-12-8-12 8z" fill="#f3eefb"/>
<!-- visor -->
<path d="M74 100h108c12 0 20 8 20 20v20c0 22-18 38-40 38h-68c-22 0-40-16-40-38v-20c0-12 8-20 20-20z" fill="url(#visor)" stroke="#8b5cf6" stroke-width="3"/>
<path d="M82 108h40" stroke="#ffffff" stroke-opacity="0.18" stroke-width="5" stroke-linecap="round"/>
<g filter="url(#glow)">{leds}</g>
</svg>
"""


def mascot_placeholder_svg() -> str:
    """Placeholder bust of Byte with an EMPTY visor: the app draws animated LED
    expressions on top (visor rect in normalized coords is documented in
    MASCOT_POSES.md and hardcoded in mascot.rs: 0.30, 0.33, 0.40, 0.235)."""
    head = logo_svg(False)
    defs = head.split("<defs>", 1)[1].split("</defs>", 1)[0]
    body = head.split("</defs>", 1)[1].rsplit("</svg>", 1)[0]
    # drop the LED face and the visor highlight: the app animates its own
    body = body.split('<g filter="url(#glow)">', 1)[0]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
<defs>{defs}
  <linearGradient id="hoodie" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#231b2e"/><stop offset="1" stop-color="#0f0b15"/>
  </linearGradient>
</defs>
<!-- tail -->
<path d="M196 250c26-10 44-34 40-62-2-14-12-22-20-18 6 14 2 32-12 44-8 7-14 14-16 24z" fill="url(#fur)" stroke="#3b2f48" stroke-width="2"/>
<path d="M228 176c-4-6-10-8-14-6 3 4 5 9 5 14 4-2 7-5 9-8z" fill="#f3eefb"/>
<!-- body -->
<path d="M56 256c2-50 32-84 72-84s70 34 72 84z" fill="url(#hoodie)" stroke="#3b2f48" stroke-width="2"/>
<path d="M98 178l10 18 10-11 10 13 10-13 10 11 10-18c-10-5-20-7-30-7s-20 2-30 7z" fill="#f3eefb"/>
<rect x="80" y="222" width="96" height="7" rx="3.5" fill="#a855f7" opacity="0.85"/>
<rect x="80" y="222" width="96" height="7" rx="3.5" fill="#ff5fd2" opacity="0.35"/>
<g transform="translate(28 4) scale(0.78)">{body}</g>
</svg>
"""


def write_logo() -> None:
    mascot_dir = os.path.join(ROOT, "assets", "mascot")
    os.makedirs(mascot_dir, exist_ok=True)
    with open(os.path.join(mascot_dir, "placeholder.svg"), "w", encoding="utf-8") as fh:
        fh.write(mascot_placeholder_svg())
    with open(os.path.join(ICONS, "logo.svg"), "w", encoding="utf-8") as fh:
        fh.write(logo_svg(True))
    with open(os.path.join(ICONS, "logo_head.svg"), "w", encoding="utf-8") as fh:
        fh.write(logo_svg(False))


# ----------------------------------------------------------------- raster


def raster(names: list[str]) -> None:
    assets = os.path.join(ROOT, "assets")
    logo = os.path.join(ICONS, "logo.svg")
    pngs = []
    for size in (16, 24, 32, 48, 64, 128, 256):
        out = os.path.join(assets, f"logo-{size}.png")
        subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), logo, "-o", out], check=True)
        pngs.append(out)
    subprocess.run(["convert", *pngs, os.path.join(assets, "app.ico")], check=True)
    for p in pngs:
        if not p.endswith("-256.png"):
            os.remove(p)
    # preview sheet for docs
    cols = 10
    cell = 64
    rows = math.ceil(len(names) / cols)
    w, h = cols * cell, rows * (cell + 18) + 10
    items = []
    for i, n in enumerate(names):
        x = (i % cols) * cell + 20
        y = (i // cols) * (cell + 18) + 14
        with open(os.path.join(ICONS, f"{n}.svg"), encoding="utf-8") as fh:
            inner = fh.read().split(">", 1)[1].rsplit("</svg>", 1)[0]
        items.append(
            f'<g transform="translate({x},{y}) scale(1)" color="#c084fc">'
            f'<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" '
            f'stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">{inner}</svg></g>'
            f'<text x="{x + 12}" y="{y + 44}" font-family="sans-serif" font-size="9" fill="#9a8fb0" '
            f'text-anchor="middle">{n}</text>'
        )
    sheet = (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">'
        f'<rect width="100%" height="100%" fill="#120d19"/>{"".join(items)}</svg>'
    )
    docs = os.path.join(ROOT, "docs")
    os.makedirs(docs, exist_ok=True)
    sheet_svg = os.path.join(docs, "icons-preview.svg")
    with open(sheet_svg, "w", encoding="utf-8") as fh:
        fh.write(sheet)
    subprocess.run(
        ["rsvg-convert", "-z", "2", sheet_svg, "-o", os.path.join(docs, "icons-preview.png")], check=True
    )


def icon_from_art(src: str) -> None:
    """Builds assets/app.ico + logo-256.png from the artist's own PNG/SVG
    (e.g. Byte's head), replacing the provisional generated logo."""
    assets = os.path.join(ROOT, "assets")
    sizes = (16, 24, 32, 48, 64, 128, 256)
    pngs = []
    for size in sizes:
        out = os.path.join(assets, f"logo-{size}.png")
        if src.lower().endswith(".svg"):
            subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), "-a", src, "-o", out], check=True)
        else:
            subprocess.run(
                ["convert", src, "-resize", f"{size}x{size}", "-background", "none",
                 "-gravity", "center", "-extent", f"{size}x{size}", out],
                check=True,
            )
        pngs.append(out)
    subprocess.run(["convert", *pngs, os.path.join(assets, "app.ico")], check=True)
    for p in pngs:
        if not p.endswith("-256.png"):
            os.remove(p)
    print("app.ico and logo-256.png rebuilt from", src)


def main() -> None:
    if "--icon-from" in sys.argv:
        icon_from_art(sys.argv[sys.argv.index("--icon-from") + 1])
        return
    names = write_icons()
    write_logo()
    print(f"wrote {len(names)} icons + logo to {ICONS}")
    if "--raster" in sys.argv:
        raster(names)
        print("rendered app.ico, logo-256.png and docs/icons-preview.png")


if __name__ == "__main__":
    main()
