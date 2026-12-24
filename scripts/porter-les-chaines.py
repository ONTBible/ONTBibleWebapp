#!/usr/bin/env python3
"""Écrit `src/interface/catalogue.rs` : les chaînes de l'interface, en sept langues.

Deux sources, et une seule autorité par clé :

- le catalogue de l'app (`../ONTBibleApp/app/Resources/Localizable.xcstrings`),
  dont la session iOS est l'autrice. Une clé que l'app porte se **recopie** :
  on ne retape jamais sa traduction ;
- `i18n/interface.json`, pour les chaînes que le site est seul à avoir.

La clé est la phrase française, comme dans l'app : le code garde son texte
lisible, et une chaîne absente du catalogue s'affiche en français au lieu de
disparaître.

Le générateur ne garde que les clés que le site **cite** — `t("…")` dans
`src/`. Sans ce tri, les 449 clés de l'app entreraient dans le WASM, qui
part sur le fil à chaque première visite.

Ce n'est pas une étape de CI : la sortie est commitée et se régénère à la
main, comme `porter-les-jetons.py`. Une épreuve Rust vérifie que chaque
`t("…")` du site a son entrée.

    ./scripts/porter-les-chaines.py
"""

import json
import pathlib
import re
import sys

RACINE = pathlib.Path(__file__).resolve().parent.parent
APP = RACINE.parent / "ONTBibleApp" / "app" / "Resources" / "Localizable.xcstrings"
SITE = RACINE / "i18n" / "interface.json"
SORTIE = RACINE / "src" / "interface" / "catalogue.rs"

# L'ordre de `Lang::ALL`, français retiré : c'est l'index du tableau.
LANGUES = ["en", "es", "de", "he", "ja", "zh-Hans"]

CITATION = re.compile(r'\bt(?:_key|_parts|_with)?\(\s*"((?:[^"\\]|\\.)*)"\s*[,)]')


def citees() -> set[str]:
    cles = set()
    for fichier in (RACINE / "src").rglob("*.rs"):
        if fichier == SORTIE:
            continue
        # Une continuation de ligne Rust (`\\` puis le retour et l'indentation)
        # ne fait pas partie de la chaîne.
        texte = re.sub(r"\\\n\s*", "", fichier.read_text())
        for m in CITATION.finditer(texte):
            if m.group(1) == "…":
                continue
            cles.add(m.group(1).replace("\\n", "\n").replace('\\"', '"').replace("\\\\", "\\"))
    return cles


def de_l_app() -> dict[str, dict[str, str]]:
    brut = json.loads(APP.read_text())["strings"]
    sortie = {}
    for cle, valeur in brut.items():
        loc = valeur.get("localizations", {})
        traductions = {}
        for langue in LANGUES:
            unite = loc.get(langue, {}).get("stringUnit", {})
            if unite.get("value"):
                traductions[langue] = unite["value"]
        if len(traductions) == len(LANGUES):
            sortie[cle] = traductions
    return sortie


def du_site() -> dict[str, dict[str, str]]:
    if not SITE.exists():
        return {}
    return json.loads(SITE.read_text())


def forme(texte: str) -> str:
    """La clé sans sa composition : le site pose des espaces fines insécables
    devant `; ! ? :` (§8 bis), le catalogue de l'app des espaces ordinaires.
    Les deux désignent la même phrase."""
    return texte.replace("\u202f", " ").replace("\u00a0", " ").replace("’", "'")


def rust(texte: str) -> str:
    return json.dumps(texte, ensure_ascii=False)


def main() -> int:
    app = {forme(c): v for c, v in de_l_app().items()}
    site = {forme(c): v for c, v in du_site().items()}
    cles = citees()
    fautes = []
    for cle in sorted(set(app) & set(site)):
        fautes.append(f"« {cle} » est dans l'app : le site ne la redéfinit pas")
    for cle, traductions in site.items():
        manque = [l for l in LANGUES if not traductions.get(l)]
        if manque:
            fautes.append(f"« {cle} » : manque {', '.join(manque)}")
    absentes = sorted(c for c in cles if forme(c) not in app and forme(c) not in site)
    for cle in absentes:
        fautes.append(f"« {cle} » est citée par le site et n'a aucune traduction")
    if fautes:
        print("\n".join(fautes), file=sys.stderr)
        return 1

    entrees = sorted((c, app.get(forme(c)) or site[forme(c)], forme(c) in app) for c in cles)
    lignes = [
        "// Écrit par `scripts/porter-les-chaines.py` — ne pas modifier à la main.",
        "//",
        "// Une entrée par phrase française citée par `t(\"…\")`, triée pour la",
        "// recherche dichotomique. Ordre des colonnes : en, es, de, he, ja, zh-Hans.",
        "",
        "pub(crate) static ENTRIES: &[(&str, [&str; 6])] = &[",
    ]
    for cle, traductions, vient_de_l_app in entrees:
        origine = "app" if vient_de_l_app else "site"
        lignes.append(f"    // {origine}")
        lignes.append(f"    ({rust(cle)}, [")
        for langue in LANGUES:
            lignes.append(f"        {rust(traductions[langue])},")
        lignes.append("    ]),")
    lignes.append("];")
    SORTIE.write_text("\n".join(lignes) + "\n")
    print(f"{len(entrees)} entrées — {sum(1 for e in entrees if e[2])} de l'app, "
          f"{sum(1 for e in entrees if not e[2])} du site")
    return 0


if __name__ == "__main__":
    sys.exit(main())
