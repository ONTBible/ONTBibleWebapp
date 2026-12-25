# ontbible.com — le site de La Bible ONT

Le site public de **La Bible ONT**, une restitution française du corpus hébreu
et araméen antique fondée sur l'ontologie hébraïque fonctionnelle.

| | |
|---|---|
| en ligne | [ontbible.com](https://ontbible.com) — `www` et `labibleont.com` y renvoient en 301 |
| la pile | Leptos 0.8 en SSR, Axum, Tailwind 4 — **un seul binaire Rust** servi en Lambda |
| l'organisation | [github.com/ONTBible](https://github.com/ONTBible) — la chaîne entière, en schémas |

Il fait quatre choses, dans cet ordre :

1. **Dire le pourquoi** — l'ontologie fonctionnelle, les trois niveaux du
   texte, ce que l'ONT n'est pas.
2. **Donner le corpus à lire** — une liseuse complète, sous deux habillages.
3. **Servir ce que les liseuses réclament** — `/corpus/`, les liens
   universels, la page d'un passage partagé.
4. **Fournir ce que les stores exigent** — confidentialité, conditions,
   assistance, accessibilité.

---

## Lancer

```bash
cargo leptos watch                         # http://127.0.0.1:3000
cargo test --features ssr                  # les épreuves
cargo check --lib --features hydrate --target wasm32-unknown-unknown
./scripts/verifier-composition.py --tout   # la composition, page par page
```

**Le site compile contre ses voisins**, par chemin relatif : il faut
`../ONTBibleApp/` et `../ONTBibleTranslation/` à côté. Un worktree reste donc
sous `~/ONTBible/`.

**La version de Tailwind se fixe par l'environnement** :
`LEPTOS_TAILWIND_VERSION=v4.3.5`. `cargo-leptos` ignore cette clé dans un
`.env`.

---

## Du vault au binaire

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagrams/build-dark.svg">
  <img src="docs/diagrams/build-light.svg" alt="Le vault, ONTBibleTranslation sur la branche lambda-corpus, est lu à chaque déploiement par le pipeline Rust d'ONTBibleApp, sur la branche webapp. Le pipeline écrit dist/ : les livres, le lexique, le verset du jour et renames.json. À la compilation, build.rs sépare les noms et le texte : les noms des livres, des unités et des fiches entrent dans le programme, le texte part sur S3 en morceaux nommés par leur empreinte, que le programme lit à la demande. En parallèle, corpus-publie.py --forme compare la forme du corpus au contrat, et ne le publie sur ontbible.com/corpus/ que s'il est conforme ; les liseuses et Pinkha le lisent là.">
</picture>

| | |
|---|---|
| **le vault** | lu sur `lambda-corpus` |
| **le pipeline** | lu sur `webapp`, un palier de l'app réservé au site : `device → webapp → dev` |
| **le corpus** | **jamais copié** dans ce dépôt. Les noms sont dans le programme ; le texte est découpé en morceaux, un par unité et par fiche, et lu sur S3 à la demande |

Un morceau porte l'empreinte de son contenu pour nom, et le programme porte ces
noms : il lit toujours le texte avec lequel il a été compilé, même pendant un
déploiement ou après un retour en arrière. Ce qui a été lu une fois reste en
mémoire. Un texte qui ne vient pas répond **503**, jamais « introuvable ».
En local et en CI, les morceaux se lisent dans `target/shelves/`.

Les DTO tolèrent un type de nœud inconnu. Ce qui rend cette tolérance sûre est
une épreuve qui parcourt tout le corpus et échoue si un type y échappe : la
bascule se voit à `cargo test`, jamais en production.

---

## Les couches

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagrams/layers-dark.svg">
  <img src="docs/diagrams/layers-light.svg" alt="main.rs, la racine de composition, dépend de l'interface et de l'infrastructure. L'interface, faite de design/ pour la forme et de pages/ pour le propos, dépend de l'application et du domaine. L'infrastructure — le corpus, le backend, l'horloge, côté serveur seulement — réalise les ports de l'application et dépend du domaine. L'application déclare les ports, des traits, et dépend du domaine. Le domaine est pur, compile aussi en wasm, et ne connaît ni horloge ni réseau. Aucune flèche ne remonte.">
</picture>

**Une flèche ne remonte jamais.** Le domaine ne prend même pas de
bibliothèque de dates : il reçoit un numéro de jour. C'est ce qui le rend
testable sans horloge, et identique des deux côtés du réseau.

**Un composant par fichier.** Une page n'écrit aucune valeur de style : si une
forme manque, elle se crée dans `design/`.

---

## Les adresses

**En anglais depuis le 10 décembre 2026** — une adresse est du code. Le
préfixe porte la langue de l'interface.

| adresse | ce qu'elle sert |
|---|---|
| `/fr` | l'accueil, et le verset du jour |
| `/fr/why` · `/fr/what-ont-is-not` · `/fr/app` | le propos |
| `/fr/privacy` · `/fr/terms` · `/fr/support` · `/fr/accessibility` | ce que les stores exigent |
| `/fr/{arbre}/bible/{livre}/{unité}?v=1-3` | un passage |
| `/fr/{arbre}/lexicon/{lemme}` | une fiche — définition **et** occurrences |
| `/fr/{arbre}/search` · `/fr/{arbre}/account` | la recherche, le compte |
| `/corpus/` | le corpus publié — voir plus bas |
| `/sitemap.xml` · `/llms.txt` · `/manifest.webmanifest` | les robots, les modèles, Android |

### Deux arbres, un seul rendu

| `{arbre}` | l'habillage |
|---|---|
| `reader` | **l'édition** — l'en-tête du site, le fil d'Ariane. C'est l'adresse **canonique** |
| `webapp` | **l'application** — cinq onglets, barre latérale, comme l'app iPadOS |

Le lecteur choisit dans « Vous » ; le serveur aligne l'adresse sur son choix
par un **307**, temporaire puisque la cible dépend du lecteur. Les deux arbres
rendent **le même HTML** sous deux feuilles de style.

### Rien de ce qui a été partagé ne tombe

Chaque ancienne adresse mène à la nouvelle en **un seul 308** — un 308 et non
un 301, pour que les `POST` de `/api/` gardent leur méthode.

| ancienne forme | d'où elle vient |
|---|---|
| `/fr/lire/{livre}/{unité}?v=…` | les liens partagés depuis l'app, depuis août |
| `/fr/liseuse/…` · `/fr/lexique/…` · `/fr/le-pourquoi` | les adresses françaises d'avant |
| `/fr/{arbre}/lexicon/chesed` → `ḥesed` | la **réforme de la graphie** — voir plus bas |

Restent en français, parce qu'elles sont déclarées chez les fournisseurs :
`/fr/compte/{aller,retour,partir}` et `/fr/compte/passkey`.

---

## Le compte

**Un seul compte pour l'app et le site** : c'est le même backend
(ONTBibleApp, Lambda Rust à Paris) qui délivre les deux sessions. Un
surlignage posé sur iPhone se retrouve ici.

| | |
|---|---|
| connexion | Apple, Google, GitHub — et les **passkeys** |
| la session | un cookie `HttpOnly` : le jeton **n'entre jamais dans une page** |
| OAuth | PKCE en `S256`, base64url sans remplissage |
| passkey | `POST /fr/compte/passkey`, gardé contre le CSRF : origine `https://ontbible.com` et corps JSON exigés |

**La lecture ne demande aucun compte.** Les surlignages d'un lecteur de la
Bible disent ses convictions — article 9 du RGPD. « Reprendre » vit donc sur
l'appareil, et le compte ne fait que la **transporter**.

---

## Le déploiement

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagrams/deploy-dark.svg">
  <img src="docs/diagrams/deploy-light.svg" alt="Le lecteur arrive sur CloudFront, ontbible.com. Les fichiers viennent d'un seau S3 : /pkg/* et /corpus/*, dont le nom porte l'empreinte, en cache un an et immutables ; /corpus/manifeste.json, au nom fixe, cinq minutes ; /images/* et /fontes/*, un jour, avec ?v= calculé sur le contenu ; /sources/*, les langues sources, cinq minutes ; et /shelves/*, le texte du site, privé, que la Lambda lit un chapitre à la fois. Tout le reste passe par API Gateway vers une Lambda arm64 à eu-west-3, qui rend le HTML, jamais mis en cache. La Lambda appelle le backend de l'app — comptes, passkeys, synchronisation — avec un cookie HttpOnly : le jeton ne touche jamais la page.">
</picture>

**Le HTML n'est jamais en cache** : l'accueil porte le verset du jour, qui
change à minuit.

**Deux constructions, et ce n'est pas un choix.** Le linker d'Apple bute sur
la longueur des symboles de Leptos. Le front se construit donc avec
`cargo leptos build --frontend-only`, et le serveur avec `cargo lambda`, qui
croise-compile pour Linux ARM avec zig. Le paquet porte le binaire **et**
`hash.txt`, sans lequel la page perd son WASM sans rien dire.

**Aucune clé nulle part** : la CI emprunte son rôle AWS par OIDC, épinglé à
`refs/heads/main`. Elle ne touche jamais à Terraform.

### La CI

| workflow | quand | ce qu'il garde |
|---|---|---|
| `eprouver.yml` | chaque PR vers `main` | `cargo fmt`, les épreuves, la forme de `/corpus/`, le front, le serveur — puis il interroge les routes et passe la composition sur **toutes** les pages |
| `deployer.yml` | chaque fusion, et chaque fusion du vault | rejoue le pipeline, déploie, publie `/corpus/`, **vérifie que le site répond**, ouvre une issue s'il tombe |
| `veiller.yml` | toutes les six heures | le site compile-t-il encore contre le pipeline de `webapp` ? Sinon, une issue |
| `journal.yml` | quand le journal du vault change | tient la copie de `SYNCHRONISATION.md` à jour |
| `publier-une-version.yml` | quand la version change | une Release GitHub |

---

## `/corpus/` est un format public

Les liseuses le lisent, et **Pinkha** aussi — le premier client hors des trois
dépôts. L'ONT s'engage à ne pas le casser.

| | |
|---|---|
| le manifeste | `manifeste.json` : `schema` (le fil), `contrat` (recopié du pipeline), `genere`, `fichiers`, `livres` |
| un livre | `livres/<id>.<empreinte>.json` — l'empreinte dans le nom autorise un cache d'un an |
| la garde | `scripts/corpus-publie.py --forme`, contre `scripts/forme-du-corpus.json` |

**La garde refuse** un champ ajouté sous un `schema` et un `contrat`
immobiles. Quand un numéro monte, on relève la forme dans le même lot
(`--relever-la-forme`) et l'on prévient Pinkha. Un champ annoncé d'avance — le
`usfm` des renvois, le nom court `short` d'un livre — se déclare avant
d'arriver.

---

## La réforme de la graphie

Le vault a changé la translittération de 148 entrées du lexique — `chesed`
devient `ḥesed`, `davar` devient `daḇar`. **Les identifiants sont des
adresses** : chaque ancienne fiche doit mener à la nouvelle.

| | |
|---|---|
| la table | `renames.json`, écrite par le vault, recopiée par `build.rs` |
| les redirections | `lexicon_redirects` compose la table, la forme sans demi-anneaux, puis la déduction d'avant |
| la règle | une redirection ne capture **jamais** une entrée vivante |
| la garde | `rename_problems` signale une cible absente, une source vivante, une source en double |

---

## Lire comme sur l'app

**La webapp reproduit l'app iPadOS.** Ses réglages sont ceux de l'app, sous
les mêmes noms, retenus dans `localStorage` sous `ont.lecture` :

| | |
|---|---|
| les niveaux | gloses, translittération et hébreu — **retirés** du texte, jamais masqués |
| la disposition | versets séparés, ou à la suite — en suivant les paragraphes du vault quand il les porte |
| le registre | le nom reçu en français, sa langue, les noms courts ou complets des livres, la numérotation Alef ou 1 |
| la lecture | quatre thèmes, sept fontes, la taille du corps, l'interligne, la césure |

**Les couleurs viennent de l'app** : `scripts/porter-les-jetons.py` interroge
`ONTDesignSystem` et écrit `style/jetons.css`. Le thème `mystique`, né ici,
revient identique — c'est le témoin du portage.

**La composition française est faite au rendu** : une fine insécable devant
`; ! ? »`, une pleine devant `:`. `verifier-composition.py` le vérifie sur les
pages **servies**, seul endroit qui voie les littéraux coupés en deux.

---

## Voir avant de dire que c'est fait

| | |
|---|---|
| `./scripts/dev-sync-empreintes.sh` | **d'abord** — sinon la page sert les fichiers du dernier redémarrage |
| `./scripts/apercu.py` | une page sur grand écran, par QuickLook |
| `SIM=<nom> ./scripts/sim.sh /fr/…` | une page dans un simulateur iOS **à soi**, capturée |
| `scripts/banc-erreurs.html` · `banc-pointeur.html` | le WASM vit-il ? le clic atteint-il sa cible ? |

Une échelle typographique qui s'inversait sous 1024 px a compilé, passé les
épreuves, et ne s'est vue qu'au simulateur.

---

## Le journal des décisions

**`CLAUDE.md`** dit *pourquoi* le site est ainsi, et ce qu'il en a coûté de le
découvrir. À lire avant de défaire quelque chose qui a l'air arbitraire.

**`SYNCHRONISATION.md`**, identique dans les trois dépôts, dit ce qui traverse
de l'un à l'autre.

## Les dépôts voisins

| | |
|---|---|
| [`ONTBibleTranslation`](https://github.com/ONTBible/ONTBibleTranslation) | le vault — la traduction, **la source de tout** |
| [`ONTBibleApp`](https://github.com/ONTBible/ONTBibleApp) | le pipeline, les liseuses, le backend |

Les trois portent le même ruleset : `main` protégée, passage par pull request,
**signatures exigées**, la CI au vert avant fusion.

Les schémas de cette page sont écrits en [D2](https://d2lang.com) dans
`docs/diagrams/`, et rendus en sombre et en clair par `render.py` — le style
commun de [ONTBible/.github](https://github.com/ONTBible/.github).

---

Traduction et direction : **Gloire Bikouta**.
