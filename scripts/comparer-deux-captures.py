#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow", "numpy"]
# ///
"""Capturer un simulateur, et comparer deux captures au pixel.

**Pour un changement qui ne doit rien changer à l'écran** — un renommage de
classes, de fonctions, une réorganisation de la feuille. Écrit le 10 décembre
2026 pour le renommage du site en anglais : 34 000 lignes, des sélecteurs
composés, et des règles en double sur un même sélecteur où c'est **l'ordre**
qui tranche. Un renommage qui en fusionnerait deux, ou en déplacerait une,
changerait le rendu sans que rien ne compile autrement.

    capturer <simulateur> <adresse> <sortie.png>
        ouvre l'adresse, attend que l'image cesse de changer, enregistre

    comparer <avant.png> <après.png> [--threshold N] [--depuis Y]
        rend 0 si les deux images sont identiques à N près par canal,
        1 sinon — avec les zones qui diffèrent et une image des écarts.
        --depuis ignore les lignes au-dessus de Y : la barre d'état et celle
        de Safari. Sur l'iPad « Web iPadOS » en paysage, 262.

## Pourquoi ignorer le haut — trouvé en éprouvant ce script

La barre d'état porte **l'heure**. Deux captures prises à une minute d'écart
diffèrent toujours là, et les onglets de Safari aussi quand on en ouvre un.
Le premier essai, une page comparée avant et après un changement de police,
a relevé six zones : quatre dans la chrome du système, deux dans la page. Un
renommage comparé sans cette borne ne serait jamais « identique ».

## Pourquoi attendre la stabilité, et non un délai

Un délai fixe capture parfois une page à moitié peinte : les fontes arrivent,
le WASM s'hydrate, une animation d'entrée finit. Deux captures de la même page
prises à des moments différents de ce chargement **diffèrent** — et l'on
cherche un défaut dans le renommage alors qu'il est dans l'horloge. On capture
donc jusqu'à obtenir deux images identiques d'affilée. C'est le protocole de
la session iOS pour ses mesures de fond, repris tel quel.

## Pourquoi un seuil

Le grain de `grain-page` est un bruit calculé : il ne bouge pas d'un rendu à
l'autre, donc le seuil peut rester bas. Mais l'anticrénelage d'un texte peut
varier d'un niveau sur un pixel selon l'ordre de composition des couches. Un
seuil de 2 absorbe ça sans masquer un changement de couleur, qui se compte en
dizaines.
"""

from __future__ import annotations

import hashlib
import subprocess
import sys
import time
from pathlib import Path


def capturer(simulateur: str, adresse: str, sortie: Path, essais: int = 30) -> int:
    subprocess.run(
        ["xcrun", "simctl", "openurl", simulateur, adresse],
        check=True,
        capture_output=True,
    )
    precedente = None
    for _ in range(essais):
        time.sleep(2)
        subprocess.run(
            ["xcrun", "simctl", "io", simulateur, "screenshot", str(sortie)],
            check=True,
            capture_output=True,
        )
        empreinte = hashlib.md5(sortie.read_bytes()).hexdigest()
        if empreinte == precedente:
            print(f"{sortie} — stable")
            return 0
        precedente = empreinte
    # Ne pas rendre une capture instable comme si elle était bonne : on la
    # garde, mais on le dit, et le code de sortie le dit aussi.
    print(f"{sortie} — JAMAIS STABLE après {essais} essais", file=sys.stderr)
    return 2


def comparer(avant: Path, apres: Path, seuil: int, depuis: int = 0) -> int:
    from PIL import Image
    import numpy as np

    a = np.array(Image.open(avant).convert("RGB")).astype(int)
    b = np.array(Image.open(apres).convert("RGB")).astype(int)
    if a.shape != b.shape:
        # Deux tailles différentes ne se comparent pas : c'est presque toujours
        # deux simulateurs, ou une rotation. Le dire plutôt que de recadrer.
        print(f"tailles différentes : {a.shape[1]}×{a.shape[0]} contre {b.shape[1]}×{b.shape[0]}")
        return 1

    ecart = np.abs(a - b).max(axis=2)
    ecart[:depuis] = 0
    differents = ecart > seuil
    if depuis:
        print(f"lignes 0→{depuis} ignorées (barre d'état et chrome)")
    n = int(differents.sum())
    print(f"écart maximal : {int(ecart.max())} / 255 par canal")
    print(f"pixels au-delà de {seuil} : {n} sur {differents.size}")
    if n == 0:
        print("identiques ✓")
        return 0

    # Les zones, par bandes : on regroupe les lignes qui diffèrent en blocs
    # continus, et on donne la boîte de chacun. Une liste de pixels ne se lit
    # pas ; trois rectangles, si.
    lignes = np.where(differents.any(axis=1))[0]
    blocs, debut = [], lignes[0]
    for p, q in zip(lignes, lignes[1:]):
        if q - p > 4:
            blocs.append((debut, p))
            debut = q
    blocs.append((debut, lignes[-1]))
    for y0, y1 in blocs[:12]:
        colonnes = np.where(differents[y0 : y1 + 1].any(axis=0))[0]
        print(f"  zone  y {y0}→{y1}   x {colonnes.min()}→{colonnes.max()}")
    if len(blocs) > 12:
        print(f"  … et {len(blocs) - 12} autres")

    # L'image des écarts : l'après en gris, les pixels qui diffèrent en rouge.
    gris = b.mean(axis=2, keepdims=True).repeat(3, axis=2) * 0.35
    gris[differents] = [255, 40, 40]
    sortie = apres.with_name(apres.stem + "-ecarts.png")
    Image.fromarray(gris.astype("uint8")).save(sortie)
    print(f"écarts dessinés dans {sortie}")
    return 1


def main() -> int:
    args = sys.argv[1:]
    if len(args) == 4 and args[0] == "capturer":
        return capturer(args[1], args[2], Path(args[3]))
    if len(args) >= 3 and args[0] == "comparer":
        seuil, depuis = 2, 0
        if "--threshold" in args:
            seuil = int(args[args.index("--threshold") + 1])
        if "--depuis" in args:
            depuis = int(args[args.index("--depuis") + 1])
        return comparer(Path(args[1]), Path(args[2]), seuil, depuis)
    print(__doc__.split("## ")[0].strip(), file=sys.stderr)
    return 64


if __name__ == "__main__":
    sys.exit(main())
