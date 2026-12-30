#!/usr/bin/env python3
"""The screens of the home page's 3D devices (`design/device_gl.rs`).

Each device shows the app as it runs on it, from the apps' own raw captures
— the screen alone, no App Store poster — never redrawn. The sessions that
own each app produce them; none is committed in its repository, so they are
passed here as a folder:

    iphone.png   1320×2868  ONTBibleApp scripts/captures.sh, iPhone 6.9"
    ipad.png     2064×2752  the same, iPad 13"
    pixel.png    1080×2424  the Android emulator, Pixel 9 profile, demo-mode status bar
    mac.png      2880×1800  ONTBibleApp scripts/captures-mac.sh --vm, the window alone
    webapp.png   2880×1800  the webapp at 1440×900, for the PC's browser
    home.png     2880×1800  ontbible.com/fr at 1440×900, torch and scroll bar
                            hidden, for the browser window the app page shows
                            visitors whose device has no app (Android, Windows)

    uv run --with pillow python3 scripts/device-screens.py <folder>

A picture missing from the folder is skipped: each screen is retaken alone.

The iPhone's picture is `app-lecture.webp`, which the /fr/app page shows too:
refreshing one refreshes both.
"""

import pathlib
import sys

from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = ROOT.parent / "ONTBibleApp"
OUT = ROOT / "public" / "images"

NIGHT = (24, 9, 13)
BAR = (38, 30, 33)
BAR_LINE = (60, 48, 52)
INK_SOFT = (190, 180, 170)


def save(img: Image.Image, name: str, width: int) -> None:
    h = round(img.height * width / img.width)
    img.convert("RGB").resize((width, h), Image.LANCZOS).save(OUT / name, "WEBP", quality=84, method=6)
    print(f"→ public/images/{name}  {width}×{h}")


def font(size: int) -> ImageFont.ImageFont:
    for path in ("/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/Helvetica.ttc"):
        try:
            return ImageFont.truetype(path, size)
        except OSError:
            pass
    return ImageFont.load_default()


def menu_bar(d: ImageDraw.ImageDraw, w: int, h: int) -> None:
    """The Mac's menu bar: the app's menus on the left, the clock on the right,
    and the middle left for the notch, which the 3D screen draws itself."""
    d.rectangle([0, 0, w, h], fill=(20, 12, 15))
    f = font(round(h * 0.5))
    x = 28
    for i, word in enumerate(["La Bible ONT", "Fichier", "Édition", "Présentation", "Fenêtre", "Aide"]):
        d.text((x, h / 2), word, fill=(236, 228, 218) if i == 0 else INK_SOFT, font=f, anchor="lm")
        x += d.textlength(word, font=f) + 30
    d.text((w - 28, h / 2), "jeu. 24 déc.  09:41", fill=INK_SOFT, font=f, anchor="rm")


def screen(page: Image.Image, mac: bool, ratio: float, width: int = 1600) -> Image.Image:
    """A laptop's whole screen: the page in a window, with the system around it
    — the Mac's menu bar above, or a taskbar below on a PC."""
    height = round(width / ratio)
    out = Image.new("RGB", (width, height), NIGHT)
    d = ImageDraw.Draw(out)
    page = page.resize((width, round(page.height * width / page.width)), Image.LANCZOS)
    if mac:
        # The Mac app's own window (`captures-mac.sh`), under the menu bar.
        menu = 40
        d.rectangle([0, 0, width, height], fill=(40, 22, 28))
        window = page.convert("RGBA")
        out.paste(window, (0, menu), window)
        menu_bar(d, width, menu)
    else:
        top, task = 96, 48
        out.paste(page, (0, top))
        d.rectangle([0, 0, width, top], fill=BAR)
        d.rounded_rectangle([16, 8, 380, 44], radius=10, fill=(52, 42, 46))
        d.text((40, 26), "Bereshit 1 · La Bible ONT", fill=INK_SOFT, font=font(17), anchor="lm")
        d.rounded_rectangle([16, 54, width - 16, 88], radius=17, fill=(28, 20, 23))
        d.text((44, 71), "app.ontbible.com/fr/webapp/bible/bereshit/bereshit-1", fill=INK_SOFT, font=font(17), anchor="lm")
        d.line([0, top - 1, width, top - 1], fill=BAR_LINE, width=2)
        # A taskbar: a row of plain tiles and the clock — no maker's mark.
        d.rectangle([0, height - task, width, height], fill=(28, 24, 27))
        for i in range(5):
            x = width / 2 + (i - 2) * 44
            d.rounded_rectangle([x - 14, height - task / 2 - 14, x + 14, height - task / 2 + 14], radius=6,
                                fill=(205, 190, 131) if i == 2 else (78, 66, 70))
        d.text((width - 24, height - task / 2), "09:41", fill=INK_SOFT, font=font(17), anchor="rm")
    return out


def window(page: Image.Image, width: int = 1600) -> Image.Image:
    """A browser window alone, as the app page floats it: its tab and its
    address over the home page, and nothing of a system around it."""
    top = 96
    page = page.resize((width, round(page.height * width / page.width)), Image.LANCZOS)
    out = Image.new("RGB", (width, top + page.height), NIGHT)
    d = ImageDraw.Draw(out)
    out.paste(page, (0, top))
    d.rectangle([0, 0, width, top], fill=BAR)
    d.rounded_rectangle([16, 8, 380, 44], radius=10, fill=(52, 42, 46))
    d.text((40, 26), "La Bible ONT", fill=INK_SOFT, font=font(17), anchor="lm")
    d.rounded_rectangle([16, 54, width - 16, 88], radius=17, fill=(28, 20, 23))
    d.text((44, 71), "ontbible.com/fr", fill=INK_SOFT, font=font(17), anchor="lm")
    d.line([0, top - 1, width, top - 1], fill=BAR_LINE, width=2)
    return out


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    raw = pathlib.Path(sys.argv[1])

    def picture(name: str) -> Image.Image | None:
        path = raw / name
        if not path.exists():
            print(f"  {name} absent — skipped")
            return None
        return Image.open(path)

    if (img := picture("iphone.png")) is not None:
        save(img, "app-lecture.webp", 880)
    if (img := picture("ipad.png")) is not None:
        save(img, "device-ipad.webp", 1032)
    if (img := picture("pixel.png")) is not None:
        save(img, "device-pixel.webp", 720)
    # A 14-inch MacBook Pro is 3024×1964; the PC is a 16:10 laptop.
    if (img := picture("mac.png")) is not None:
        save(screen(img, True, 3024 / 1964), "device-mac.webp", 1600)
    if (img := picture("webapp.png")) is not None:
        webapp = img.convert("RGB")
        # Cut the scrollbar off the right edge.
        webapp = webapp.crop((0, 0, webapp.width - 24, webapp.height))
        save(screen(webapp, False, 16 / 10), "device-pc.webp", 1600)
    if (img := picture("home.png")) is not None:
        save(window(img.convert("RGB")), "device-browser.webp", 1600)

if __name__ == "__main__":
    main()
