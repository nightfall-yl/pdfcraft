#!/usr/bin/env python3
"""Draw PdfCraft's app icon from the square master artwork.

The master is a full-bleed red square. The platforms want a rounded tile with a transparent
backing, so this script draws one instead of resizing the source: it crops the artwork to a
square, scales it with Lanczos, applies an anti-aliased superellipse mask (close to Apple's
continuous-corner squircle) and centres the tile on a 1024 px canvas with the transparent
margin macOS uses.

Needs Pillow: python3 -m pip install Pillow

    packaging/draw_icon.py assets/app-icon/pdfcraft-master.png icon.png
"""
from __future__ import annotations

import argparse
import math

from PIL import Image, ImageDraw

CANVAS = 1024
# Apple's 1024 px icon grid: an 824 px body with 100 px of transparent margin on each side.
BODY = 824
# Superellipse exponent. 6 matches Adobe Acrobat~Apple-style squircle; 5 is more rounded;
# a circle is 2 and a square approaches infinity.
CORNER_EXPONENT = 6.0
# Draw the mask at 4x and downsample it, so the curved edge is smooth at every output size.
SUPERSAMPLE = 4


def superellipse_mask(size: int, exponent: float) -> Image.Image:
    large = size * SUPERSAMPLE
    radius = large / 2
    mask = Image.new("L", (large, large), 0)
    points = []
    for step in range(720):
        angle = 2 * math.pi * step / 720
        cos, sin = math.cos(angle), math.sin(angle)
        x = radius + radius * math.copysign(abs(cos) ** (2 / exponent), cos)
        y = radius + radius * math.copysign(abs(sin) ** (2 / exponent), sin)
        points.append((x, y))
    ImageDraw.Draw(mask).polygon(points, fill=255)
    return mask.resize((size, size), Image.LANCZOS)


def draw(source: str, output: str) -> None:
    artwork = Image.open(source).convert("RGB")
    side = min(artwork.size)
    left = (artwork.width - side) // 2
    top = (artwork.height - side) // 2
    artwork = artwork.crop((left, top, left + side, top + side))

    tile = artwork.resize((BODY, BODY), Image.LANCZOS).convert("RGBA")
    tile.putalpha(superellipse_mask(BODY, CORNER_EXPONENT))

    canvas = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))
    offset = (CANVAS - BODY) // 2
    canvas.alpha_composite(tile, (offset, offset))
    canvas.save(output, "PNG")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", help="square master artwork (JPEG or PNG)")
    parser.add_argument("output", help="1024 px PNG to write")
    args = parser.parse_args()
    draw(args.source, args.output)


if __name__ == "__main__":
    main()
