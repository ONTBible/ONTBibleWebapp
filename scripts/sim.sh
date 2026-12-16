#!/usr/bin/env bash

# Ouvre une page du site dans le simulateur iOS et en capture l'écran.
#
#     ./scripts/sim.sh /fr                      → /tmp/ont-sim/fr.png
#     ./scripts/sim.sh /fr/l-auteur auteur.png
#     SIM="Web iPadOS" ./scripts/sim.sh /fr     → la même page en large
#
# ## Deux appareils, parce qu'il y a deux mises en page
#
# **« Web »** est un iPhone : c'est le format responsif, sous `lg`.
# **« Web iPadOS »** est un iPad, et c'est le plus proche d'un bureau qu'on
# ait — au-delà de 1024 px, donc là où la barre latérale remplace les onglets
# et où le site compose sur deux colonnes.
#
# L'auteur a créé le second le 2 octobre 2026, et il manquait : toutes les
# mesures de cet outil s'étaient faites sur un écran de téléphone, donc **sous
# `lg`**, en concluant chaque fois sur le site entier. ==Un banc qui ne peut pas
# prendre la taille du cas mesuré ne mesure que l'autre.==
#
# ## Pourquoi cet outil compte
#
# `scripts/apercu.py` rend les pages avec QuickLook, ce qui suffit à juger une
# composition — mais **pas le responsive** : QuickLook rend à une fenêtre fixe
# puis réduit l'image, donc les requêtes média voient toujours un grand écran.
# Toutes les vérifications « mobile » faites avec lui étaient sans valeur, et
# une bande qui réapparaissait sur téléphone est passée à travers.
#
# Le simulateur, lui, est un vrai Safari sur un vrai iPhone : ce qu'il montre
# est ce que voit un lecteur. C'est la seule vérification qui vaille pour tout
# ce qui dépend de la largeur.
#
# Le serveur de développement doit tourner (`cargo leptos watch`). Le
# simulateur partage le réseau de l'hôte, donc `127.0.0.1:3000` lui répond.

set -euo pipefail

CHEMIN="${1:-/fr}"
SORTIE="${2:-/tmp/ont-sim/$(echo "${CHEMIN#/}" | tr '/' '-' | sed 's/^$/accueil/').png}"
# Un autre serveur que celui de développement se vise par `SERVEUR=…` : pour
# comparer deux constructions côte à côte sans toucher au port 3000.
SERVEUR="${SERVEUR:-http://127.0.0.1:3000}"

# On prend le simulateur que `SIM` nomme — « Web » par défaut. **Et seulement
# celui-là.**
#
# ## Le repli silencieux visait l'app, et sa capture avait l'air bonne
#
# Ce bloc écrivait `choisi = nomme or appareils` : faute de simulateur nommé
# « Web », il retombait sur **le premier démarré, quel qu'il soit**. Or son
# propre commentaire, trois lignes plus haut, disait pourquoi c'est interdit —
# les autres portent l'app ONT, et y ouvrir Safari les sort de leur état.
#
# Mesuré le 28 novembre 2026, et c'était vivant : un seul simulateur démarré,
# « ONT Pro Max ». `./scripts/sim.sh /fr` sortait donc Safari dans l'appareil
# qui porte l'app, et rendait une capture d'une autre taille d'écran **qui a
# l'air parfaitement bonne**.
#
# `simctl openurl` et `simctl io screenshot` adressent un UDID et font
# exactement ce qu'on leur demande. ==La panne était dans l'instrument qui
# cherche, pas dans celui qui fait== — l'énoncé est de la session macOS, qui
# l'a payé sur `.optionOnScreenOnly` : son repéreur ne voyait que l'espace
# courant quand sa capture atteignait la fenêtre sans rien demander.
#
# ## Ce que le remède doit faire, et qui n'est pas « viser mieux »
#
# ==Un repli silencieux est pire qu'une absence de repli== : il choisit à notre
# place et ne le dit pas. On échoue donc en **nommant ce qui manque et ce qui
# est là** — la liste des démarrés épargne un `simctl list` à qui lit l'erreur.
#
# Et la trace imprime le **nom retenu**. Une capture ne dit pas de quel appareil
# elle vient : ==une épreuve qui regarde le produit ne peut pas voir une erreur
# de désignation==, seule la trace peut la démentir.
#
# Le JSON passe par l'environnement et non par un tube : le script Python vient
# de l'entrée standard, qui ne peut pas porter les deux.
APPAREILS_JSON=$(xcrun simctl list devices booted -j)
APPAREIL=$(SIM="${SIM:-Web}" APPAREILS_JSON="$APPAREILS_JSON" python3 - <<'FIN'
import json, os, sys

appareils = [a for liste in json.loads(os.environ["APPAREILS_JSON"])["devices"].values()
             for a in liste]
voulu = os.environ.get("SIM", "Web")
nomme = [a for a in appareils if a["name"] == voulu]

if not nomme:
    if not appareils:
        raise SystemExit(f"aucun simulateur démarré — en démarrer un nommé « {voulu} »")
    noms = ", ".join(sorted({a["name"] for a in appareils}))
    raise SystemExit(
        f"aucun simulateur démarré nommé « {voulu} ».\n"
        f"Démarrés : {noms}.\n"
        "On ne vise pas l'un d'eux au hasard : ceux qui portent l'app ONT "
        "sortent de leur état si Safari s'y ouvre."
    )

if len(nomme) > 1:
    sys.stderr.write(f"⚠ {len(nomme)} simulateurs nommés « {voulu} » — on prend le premier\n")

print(nomme[0]["udid"], nomme[0]["name"], sep="\t")
FIN
)
NOM=${APPAREIL#*	}
APPAREIL=${APPAREIL%%	*}

mkdir -p "$(dirname "$SORTIE")"

# Safari est fermé avant chaque capture. Sans ça, un menu resté ouvert d'une
# session précédente — le panneau « aA », une feuille de partage — se retrouve
# au milieu de la capture, et on croit avoir photographié la page.
xcrun simctl terminate "$APPAREIL" com.apple.mobilesafari >/dev/null 2>&1 || true
sleep 1

xcrun simctl openurl "$APPAREIL" "$SERVEUR$CHEMIN"

# On attend que la page soit posée. Six secondes parce que Safari démarre à
# froid — on vient de le fermer — et qu'il lui faut ensuite charger le WASM et
# les fontes. À trois secondes, une capture sur deux était noire.
sleep "${ATTENTE:-6}"
xcrun simctl io "$APPAREIL" screenshot "$SORTIE" >/dev/null 2>&1

# Une capture presque entièrement noire est une page qui n'a pas fini de
# charger, pas une page sombre : le site n'a aucun écran vide.
# `uv`, pas le python du système : il n'a ni numpy ni rien d'autre, et la
# vérification plantait après la capture — la capture était là, la trace finale
# ne l'était pas.
uv run -q --with pillow --with numpy python3 -I - "$SORTIE" <<'PY'
import sys
from PIL import Image
import numpy as np
a = np.asarray(Image.open(sys.argv[1]).convert("L"))
if a.mean() < 8:
    print("  ⚠ capture quasi noire — la page n'avait pas fini de charger", file=sys.stderr)
PY

# Le **nom de l'appareil** est dans la trace, et ce n'est pas décoratif : une
# capture ne dit pas d'où elle vient, donc c'est la seule ligne qui puisse
# démentir un mauvais ciblage. Voir le long commentaire de la sélection.
printf '%s → %s  (%s)\n' "$CHEMIN" "$SORTIE" "$NOM"
