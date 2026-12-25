#!/usr/bin/env python3
"""The share preview — `public/images/temple-preview.jpg`, 1200 × 630.

The temple seen from afar, as the homepage opens on it, without its buttons
(Gloire, 25 December 2026: « le temple en 3D, de loin, sans les boutons »).
It is a frame of the site itself, not a drawing: a picture drawn apart would
betray the day the temple changes.

Taking the frame (by hand, in a browser — the scene is WebGL):
  1. ontbible.com/fr in a window of 1200 × 630 at a pixel ratio of 2;
  2. six seconds for the scene to rise;
  3. scrolled to 36 % of the way to the door — the camera comes closer, and
     the house fills half the frame (Gloire: « moins large le champ »);
  4. the hero's words held where they stood, 95 px higher so « C'est un
     Temple. » clears the altar's flames; hidden: its two buttons, the
     header, the navigation, the temple's controls and the scroll bar;
  5. a capture at native resolution, 2400 × 1260.

Then this script: down to 1200 × 630, the mid-tones lifted a little — the
night that reads on a screen goes muddy in a messaging app's small frame —
and a JPEG: some 70 KB, where a PNG of the same frame weighs 870 KB and
some apps drop previews past a few hundred.

    uv run --with pillow scripts/temple-preview.py capture.png
"""
import sys
from pathlib import Path

from PIL import Image, ImageEnhance

OUT = Path(__file__).resolve().parent.parent / "public/images/temple-preview.jpg"
GAMMA = 1.18
CONTRAST = 1.12

image = Image.open(sys.argv[1]).convert("RGB").resize((1200, 630), Image.LANCZOS)
curve = [round(255 * (i / 255) ** (1 / GAMMA)) for i in range(256)]
image = ImageEnhance.Contrast(image.point(curve * 3)).enhance(CONTRAST)
image.save(OUT, "JPEG", quality=88, optimize=True, progressive=True)
print(f"  {OUT.name}  {image.width}×{image.height}  {OUT.stat().st_size // 1024} KB")
