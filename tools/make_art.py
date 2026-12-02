#!/usr/bin/env python3
"""Prepares the artist's character sheet for FluffOS Tuner (needs Pillow).

    python3 tools/make_art.py sheet.png
        Cuts a horizontal sheet of 4 figures (transparent background) into
        assets/mascot/{wave,angry,shy,sit}.png — same canvas size, same scale,
        bottom-aligned, so poses can cross-fade without jumping.

    python3 tools/make_art.py --icon assets/mascot/shy.png [--box x,y,size]
        Builds the app icon (assets/app.ico + assets/logo-256.png) from the head
        of a pose: a square crop (auto, or --box in pose pixels) on a dark
        black-purple tile.

Options: --names a,b,c,d  (pose file names, default wave,angry,shy,sit)
"""

from __future__ import annotations

import os
import sys

from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "assets")


def split_columns(alpha: Image.Image, count: int) -> list[int]:
    """Finds `count - 1` vertical cut lines in the emptiest columns between figures."""
    w, h = alpha.size
    px = alpha.load()
    cols = [sum(1 for y in range(0, h, 2) if px[x, y] > 200) for x in range(w)]
    cuts = []
    for i in range(1, count):
        center = w * i // count
        lo, hi = center - w // (count * 3), center + w // (count * 3)
        cuts.append(min(range(lo, hi), key=lambda x: (cols[x], abs(x - center))))
    return cuts


def cut_sheet(path: str, names: list[str]) -> None:
    im = Image.open(path).convert("RGBA")
    w, h = im.size
    alpha = im.getchannel("A")
    edges = [0, *split_columns(alpha, len(names)), w]
    solid = alpha.point(lambda v: 255 if v > 8 else 0)
    boxes = []
    for i in range(len(names)):
        bb = solid.crop((edges[i], 0, edges[i + 1], h)).getbbox()
        boxes.append((bb[0] + edges[i], bb[1], bb[2] + edges[i], bb[3]))
    top = min(b[1] for b in boxes)
    bottom = max(b[3] for b in boxes)
    width = max(b[2] - b[0] for b in boxes)
    pad = 16
    out_dir = os.path.join(ASSETS, "mascot")
    os.makedirs(out_dir, exist_ok=True)
    for (x0, _, x1, _), name in zip(boxes, names):
        canvas = Image.new("RGBA", (width + 2 * pad, bottom - top + 2 * pad), (0, 0, 0, 0))
        canvas.paste(im.crop((x0, top, x1, bottom)), (pad + (width - (x1 - x0)) // 2, pad))
        target = os.path.join(out_dir, f"{name}.png")
        canvas.save(target, optimize=True)
        print("wrote", target, canvas.size)


def head_crop(pose: Image.Image) -> Image.Image:
    """Square crop around the head: from the ear tips down to the chin."""
    solid = pose.getchannel("A").point(lambda v: 255 if v > 8 else 0)
    w, h = pose.size
    top = solid.getbbox()[1]
    # the head is the widest part of the top half (ears + headphones)
    best_w, best = 0, (0, w)
    for y in range(top, top + h // 2):
        bb = solid.crop((0, y, w, y + 1)).getbbox()
        if bb and bb[2] - bb[0] > best_w:
            best_w, best = bb[2] - bb[0], (bb[0], bb[2])
    side = int(best_w * 1.02)
    cx = (best[0] + best[1]) // 2
    left = max(0, cx - side // 2)
    return pose.crop((left, max(0, top - side // 40), left + side, max(0, top - side // 40) + side))


def build_icon(pose_path: str, box: tuple[int, int, int] | None = None) -> None:
    pose = Image.open(pose_path).convert("RGBA")
    if box:
        x, y, side = box
        head = pose.crop((x, y, x + side, y + side))
    else:
        head = head_crop(pose)
    size = 512
    tile = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    # vertical black-purple gradient tile with rounded corners
    grad = Image.new("RGBA", (size, size))
    draw = ImageDraw.Draw(grad)
    top_c, bot_c = (92, 72, 140), (40, 30, 64)
    for y in range(size):
        t = y / (size - 1)
        draw.line([(0, y), (size, y)], fill=tuple(int(a + (b - a) * t) for a, b in zip(top_c, bot_c)) + (255,))
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle([8, 8, size - 9, size - 9], radius=112, fill=255)
    tile.paste(grad, (0, 0), mask)
    ImageDraw.Draw(tile).rounded_rectangle(
        [8, 8, size - 9, size - 9], radius=112, outline=(122, 98, 170, 255), width=3
    )
    # soft lavender backlight so the black fur separates from the tile
    light = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    ImageDraw.Draw(light).ellipse([96, 120, size - 96, size - 40], fill=(200, 170, 255, 60))
    light = light.filter(ImageFilter.GaussianBlur(60))
    tile = Image.alpha_composite(tile, Image.composite(light, Image.new("RGBA", light.size), mask))
    head = head.resize((int(size * 0.86), int(size * 0.86)), Image.LANCZOS)
    layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    layer.paste(head, ((size - head.width) // 2, size - head.height - 18), head)
    # keep the head inside the rounded tile
    tile = Image.alpha_composite(tile, Image.composite(layer, Image.new("RGBA", layer.size), mask))
    tile.resize((256, 256), Image.LANCZOS).save(os.path.join(ASSETS, "logo-256.png"), optimize=True)
    tile.save(
        os.path.join(ASSETS, "app.ico"),
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print("wrote assets/app.ico and assets/logo-256.png from", pose_path)


def main() -> None:
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return
    if args[0] == "--icon":
        box = None
        if "--box" in args:
            x, y, side = (int(v) for v in args[args.index("--box") + 1].split(","))
            box = (x, y, side)
        build_icon(args[1], box)
        return
    names = ["wave", "angry", "shy", "sit"]
    if "--names" in args:
        names = args[args.index("--names") + 1].split(",")
    cut_sheet(args[0], names)


if __name__ == "__main__":
    main()
