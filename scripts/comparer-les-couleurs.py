#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow"]
# ///
#
# **L'en-tête PEP 723, posé le 10 décembre 2026.** Il déclare ce dont ce
# script a besoin, et `uv run scripts/<ce fichier>` l'installe tout seul.
#
# Avant lui, il marchait — mais seulement parce que le python du `PATH` se
# trouvait porter Pillow. Sur cette machine, `/opt/homebrew/bin/python3`
# les a ; `/usr/bin/python3` ne les a pas, et le même script y meurt sur un
# `ModuleNotFoundError`.
#
# ==Un script qui marche parce qu'un paquet se trouve là n'est pas un script
# qui déclare ce qu'il lui faut.== C'est la forme du piège des deux chaînes
# Rust de cette nuit : celui qui gagne le `PATH` décide, en silence, et ça ne
# se voit que sur la machine suivante.
#
# Signalé par la session iOS, qui venait de se faire prendre par le même
# défaut sur son propre script de mesure.

"""Comparer au pixel les couleurs de l'app et celles de la webapp.

## Pourquoi un instrument plutôt qu'un œil

L'auteur a demandé, le 10 décembre 2026 : « mesure la couleur de chaque
composant de chaque élément d'interface sans exception, et ça sur chaque
page ». Un relevé à l'œil ne le fait pas — la nuit l'a montré deux fois :
une barre jugée « presque pareille » portait un rapport **inversé**, et un
texte annoncé à « ~14 px » en valait 16.

==Une couleur ne se juge pas, elle se prélève.== Et elle se prélève sur une
moyenne 3×3 : un seul pixel attrape un bord adouci, et rend une teinte que
personne n'a posée.

## Ce que l'instrument ne peut pas faire

Apparier les éléments tout seul. Les deux rendus n'ont ni la même mise en
page ni la même échelle, donc les points sont **nommés à la main**, une fois
par page, et le fichier les garde.

C'est le prix de la justesse : un appariement automatique par ressemblance
dirait « ces deux pixels se valent » alors qu'il compare un titre à une
légende.
"""

import json
import sys
from pathlib import Path

try:
    from PIL import Image
except ImportError:  # pragma: no cover - dépendance fournie par `uv run --with pillow`
    sys.exit("Pillow manque : lancez `uv run --with pillow python3 scripts/comparer-les-couleurs.py …`")


def echantillon(image: Image.Image, x: int, y: int, cote: int = 3) -> tuple[int, int, int]:
    """La moyenne d'un carré de `cote` pixels, centré sur (x, y)."""
    demi = cote // 2
    pixels = [
        image.getpixel((x + dx, y + dy))
        for dy in range(-demi, demi + 1)
        for dx in range(-demi, demi + 1)
    ]
    return tuple(sum(p[k] for p in pixels) // len(pixels) for k in range(3))


def hexa(couleur: tuple[int, int, int]) -> str:
    return "#{:02X}{:02X}{:02X}".format(*couleur)


def ecart(a: tuple[int, int, int], b: tuple[int, int, int]) -> int:
    """La plus grande différence sur un canal — brutale et lisible.

    Pas une distance perceptuelle : on cherche « est-ce la même couleur »,
    pas « se ressemblent-elles ». Un écart de 1 sur un canal se voit dans un
    dégradé et se lit comme du bruit ailleurs ; c'est à l'auteur d'arbitrer,
    et il lui faut le nombre brut.
    """
    return max(abs(x - y) for x, y in zip(a, b))


def comparer(plan: dict) -> int:
    app = Image.open(plan["app"]).convert("RGB")
    web = Image.open(plan["web"]).convert("RGB")

    print(f"\n── {plan['page']} ──")
    print(f"{'élément':<26} {'app':<9} {'webapp':<9} {'écart':>5}")
    divergents = 0

    for element in plan["elements"]:
        a = echantillon(app, *element["app"])
        w = echantillon(web, *element["web"])
        e = ecart(a, w)
        marque = "" if e <= plan.get("tolerance", 2) else "  ✗"
        if marque:
            divergents += 1
        print(f"{element['nom']:<26} {hexa(a):<9} {hexa(w):<9} {e:>5}{marque}")

    print(f"\n{divergents} écart(s) sur {len(plan['elements'])} éléments mesurés.")
    return divergents


def main() -> int:
    if len(sys.argv) < 2:
        sys.exit("usage : comparer-les-couleurs.py <plan.json> [plan.json …]")
    total = 0
    for chemin in sys.argv[1:]:
        total += comparer(json.loads(Path(chemin).read_text(encoding="utf-8")))
    return 1 if total else 0


if __name__ == "__main__":
    raise SystemExit(main())
