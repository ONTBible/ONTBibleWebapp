#!/usr/bin/env -S uv run --with pillow python3 -I
"""The threshold's three scanned materials, packed for WebGL.

Sources — Poly Haven, CC0, no attribution required (polyhaven.com/license):

    wall    castle_brick_07     polyhaven.com/a/castle_brick_07
    wood    old_planks_02       polyhaven.com/a/old_planks_02
    floor   stone_tiles_02      polyhaven.com/a/stone_tiles_02

Each material becomes two WebP files in public/images/, so a texture costs
two requests and not three:

    temple-<name>-color.webp    the albedo, ambient occlusion baked in
    temple-<name>-relief.webp   RG the normal (OpenGL convention), B the
                                roughness

No alpha channel anywhere: a browser may premultiply an image's alpha
before WebGL sees it, which would crush the colour stored under a low
alpha. Data that is not coverage does not go in alpha.

The normal keeps only x and y: z is rebuilt in the shader, since a unit
normal pointing out of the surface is determined by the other two.

Usage:
    ./scripts/temple-textures.py <folder of the downloaded 1k JPEGs>

The folder holds `<asset>_diff.jpg`, `<asset>_nor_gl.jpg` and
`<asset>_arm.jpg` (ambient occlusion, roughness, metalness), as served at
dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/<asset>/<asset>_<map>_1k.jpg.
"""

import sys
from pathlib import Path

from PIL import Image, ImageChops

MATERIALS = {
    "wall": "castle_brick_07",
    "wood": "old_planks_02",
    "floor": "stone_tiles_02",
}

SIZE = 768
QUALITY = 78

OUT = Path(__file__).resolve().parent.parent / "public" / "images"


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    raw = Path(sys.argv[1])
    for name, asset in MATERIALS.items():
        diffuse = Image.open(raw / f"{asset}_diff.jpg").convert("RGB")
        normal = Image.open(raw / f"{asset}_nor_gl.jpg").convert("RGB")
        arm = Image.open(raw / f"{asset}_arm.jpg").convert("RGB")
        diffuse, normal, arm = (
            image.resize((SIZE, SIZE), Image.LANCZOS) for image in (diffuse, normal, arm)
        )
        occlusion, roughness, _metal = arm.split()
        nx, ny, _nz = normal.split()

        # Occlusion darkens the crevices; a floor of 0.35 keeps them from
        # going black, which on a night page would read as holes.
        shade = occlusion.point(lambda v: int(89 + v * 0.65)).convert("RGB")
        color = ImageChops.multiply(diffuse, shade)
        relief = Image.merge("RGB", (nx, ny, roughness))

        color_path = OUT / f"temple-{name}-color.webp"
        relief_path = OUT / f"temple-{name}-relief.webp"
        color.save(color_path, "WEBP", quality=QUALITY, method=6)
        relief.save(relief_path, "WEBP", quality=QUALITY, method=6)
        for path in (color_path, relief_path):
            print(f"{path.name:32} {path.stat().st_size // 1024:5} Ko")


if __name__ == "__main__":
    main()
