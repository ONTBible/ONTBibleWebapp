# ONTBibleWebapp — le site de La Bible ONT

Document de reprise. Il contient ce qu'une nouvelle session ne peut pas
deviner : les décisions déjà prises, leurs raisons, et ce qui reste ouvert.

> ## À faire à la fin de **chaque** travail, sans exception
>
> Ce dépôt est l'un de ceux d'un même projet, rangés côte à côte sous
> `~/ONTBible/` — avec `ONTBibleTranslation` (le vault) et `ONTBibleApp` (le
> pipeline, la liseuse iOS, le backend). La racine porte son propre
> `CLAUDE.md`, qui se charge aussi ici : **ouvrir les sessions depuis
> `~/ONTBible/`**, les voisins sont alors visibles.
>
> Avant de dire qu'un travail est fini, **lire [`SYNCHRONISATION.md`](SYNCHRONISATION.md)
> et appliquer sa règle** : demander ce que ce travail change pour les deux
> autres dépôts, le porter chez eux dans la même session, et inscrire la ligne
> au journal.
>
> Ce dépôt est en amont sur un point et en aval sur un autre : il **porte les
> originaux de la marque** — la palette de `style/main.css`, les vecteurs de
> `public/images/` — que l'app recopie ; et il **lit `../ONTBibleApp/dist/`** à
> la compilation. Une couleur retouchée ici fait diverger la peau de l'app ; un
> format de sortie modifié là-bas casse la compilation d'ici. Ni l'un ni l'autre
> ne se voit depuis le dépôt où l'on travaille.

---

## 0. Le code est en anglais depuis le 10 décembre 2026

Décision de l'auteur : identifiants Rust, fichiers, modules, classes CSS,
propriétés personnalisées et adresses passent à l'anglais. **Ce document et
`SYNCHRONISATION.md` citent les noms d'avant** — `PageDeLecture`, `Bloc`,
`chemins::compte`, `.ecran-app`, `--color-encre`. Ils ne sont pas réécrits : ce
sont des récits datés, et un récit cite ce qui existait.

Pour retrouver le nom actuel d'un nom cité :

    docs/renaming/identifiers.json   1 305 identifiants, français → anglais
    docs/renaming/css.json           classes, utilitaires, jetons, `--ont-*`

Ce qui n'a **pas** bougé, et pourquoi :

- **les noms sur le fil** — champs et variantes sérialisés (JSON du backend et
  du pipeline, `localStorage`, cookies) gardent leur forme par
  `#[serde(rename = "…")]`, 154 fois : un lecteur garde ses réglages ;
- **les noms du pipeline** (`ont::schema` : `Accentuation`, `cible`, `glose`…)
  appartiennent à ONTBibleApp ; `infrastructure/corpus.rs` les traduit vers les
  types du site ;
- **le texte affiché**, qui reste en français ;
- **les valeurs de `data-theme`** (`parchemin`, `clair`, `sombre`, `mystique`).

Vérifié avant fusion : 247 + 8 épreuves, le contrôle wasm, et **28 paires de
captures identiques au pixel** — 14 pages, iPhone et iPad, `main` contre la
branche renommée.

## 1. Ce qu'est ce site, et pour qui

`ontbible.com` — le site public de **La Bible ONT**, une restitution française
du corpus hébreu et araméen antique fondée sur l'ontologie hébraïque
fonctionnelle.

Il répond à trois besoins, dans cet ordre d'importance :

1. **Dire le pourquoi.** Aujourd'hui, un lien partagé depuis l'app arrive sur
   une page qui ne dit rien. Quelqu'un qui découvre l'ONT n'a nulle part où
   comprendre de quoi il s'agit.
2. **Servir les liens partagés** — `ontbible.com/fr/lire/<livre>/<unité>?v=1-3`
   et le fichier d'association des liens universels.
3. **Fournir ce que l'App Store réclamera** : une politique de confidentialité,
   des conditions, une adresse marketing.

## 2. L'auteur — à lire avant d'écrire une ligne

**Gloire Bikouta.** « Gloire » est son deuxième prénom, celui qu'il emploie en
public, y compris sur GitHub. **Jamais « Sha'eliel »** : c'est son nom
fonctionnel *interne* au projet, présent dans le vault, et il ne sort pas.

**Son registre.** Il écrit en parataxe — « Et… Et… Et… », le rythme du waw
consécutif hébreu. Phrases courtes, verbales, enchaînées sans subordination.
Aucune atténuation. Et il laisse les termes hébreux **debout, sans glose** :
*sod*, *neshamah*, *Olam*, *Maqom*, *Ish*, *bene ha-adamah*.

Ce n'est pas une méthode qu'il a adoptée pour l'ONT : c'est déjà sa façon
d'écrire en privé depuis des années. **Le site doit sonner comme lui**, pas
comme une notice. Phrases courtes et affirmatives, mots hébreux laissés tels
quels. Pas de « en revanche », pas de « il convient de noter ».

**L'origine du projet est publique — vision comprise.** Décision prise le
12 août 2026, après lui avoir proposé trois positions (rien de personnel /
l'origine nommée sans la vision / la vision). Il a choisi la troisième.

La source est une page Notion **privée** — *The Holy Day*, base « Book of the
Torpor » — écrite le 27 juillet 2026 sur une vision reçue deux ans plus tôt.
Elle est verrouillée, et il y écrit qu'il avait cru qu'elle ne devait pas être
écrite. **En tirer une version publique, pas la recopier.** Le cœur :

> un manteau d'antiquité, et l'ordre de ramener ce qui a été perdu depuis
> d'anciens temps — « les choses dont le monde n'a même pas conscience qu'il
> ne sait pas ».

Lui demander le texte définitif de cette page. Proposer un premier jet plutôt
qu'une page blanche, mais **ne pas publier sans sa relecture**.

## 3. La pile

**Leptos 0.8 en mode SSR + Axum, et Tailwind v4.** Tout en Rust, rendu côté
serveur — sa demande explicite. `cargo-leptos` télécharge lui-même le binaire
Tailwind ; il n'y a ni `node_modules`, ni `tailwind.config.js` (la v4 se
configure en CSS, dans `style/main.css`).

**L'architecture est en couches, et une flèche ne remonte jamais :**

```
domaine        ──▶  rien                       pur, compile aussi en wasm
application    ──▶  domaine                    déclare des ports (traits)
infrastructure ──▶  application, domaine       les réalise — `ssr` seulement
interface      ──▶  application, domaine       design/ (forme) + pages/ (propos)
main.rs        ──▶  tout                       la racine de composition
```

Le domaine ne prend même pas de bibliothèque de dates : il reçoit un numéro de
jour. C'est ce qui le rend testable sans horloge, et identique des deux côtés.

**Un composant par fichier**, `design/` pour la forme et `pages/` pour le
propos. Une page n'écrit aucune valeur de style — si une forme manque, elle se
crée dans `design/`. Depuis Tailwind, la forme vit **dans** le `.rs`, à côté du
balisage : il n'y a plus de feuille parallèle qui puisse diverger.

Le backend de l'app est déjà du Rust sur AWS Lambda (`ONTBibleApp/backend/`,
axum + `lambda_http`, architecture hexagonale, eu-west-3). Le site suit la
même voie : `cargo lambda`, même région, même façon de déployer. C'est
cohérent, et ça évite d'introduire un hébergeur de plus.

**Réserve à connaître** : un démarrage à froid Lambda mesuré à ~450 ms. Sur un
site vitrine, c'est visible. Si ça gêne, les options sont une réservation de
concurrence provisionnée (payante) ou un hébergeur qui garde le processus
chaud (Fly.io, Railway). À trancher après l'avoir vu tourner, pas avant.

**Cloudflare Pages est écarté** : il ne fait pas tourner de serveur Rust.

## 4. L'architecture des domaines

**Fait le 13 août 2026.** Le site tient la racine.

| | |
|---|---|
| `ontbible.com` | **le site** — CloudFront → API Gateway → Lambda |
| `www.ontbible.com` | 301 vers `ontbible.com` |
| `labibleont.com` | 301 vers `ontbible.com` |
| `www.labibleont.com` | 301 vers `ontbible.com` |
| `api.ontbible.com` | **l'API de l'app** — domaine régional d'API Gateway |

Tout en **nuage gris** chez Cloudflare. Le proxy orange présente le certificat
de Cloudflare devant celui d'AWS : le nom ne correspond plus, et le TLS casse.

Les trois renvois passent par une fonction CloudFront qui préserve **chemin et
paramètres** : un lien vers `labibleont.com/fr/lire/bereshit/bereshit-1?v=1-3`
arrive sur ces versets, pas sur l'accueil.

### L'ordre de migration du §4 reposait sur une hypothèse fausse

Il disait : basculer `ONTAPIBaseURL` dans l'app **avant** de donner la racine au
site, sinon les liens universels tombent. Vérifié dans `app/project.yml` :

```
ONTAPIBaseURL : https://j451hq8d3k.execute-api.eu-west-3.amazonaws.com
ONTWebBaseURL : https://ontbible.com
```

L'app appelle son API **directement sur `execute-api`**. `ontbible.com` ne lui
sert qu'à *fabriquer* les liens partagés et à les reconnaître au retour. Ce
domaine ne servait donc que deux choses — le fichier d'association et la page de
repli d'un passage — que le site rend toutes les deux, en mieux.

La seule condition réelle était que l'association reste **identique et
ininterrompue**. Elle l'est, à l'octet près : même `appIDs`, même `components`,
même `application/json`.

`api.ontbible.com` reste utile — une adresse stable, indépendante de
l'identifiant `execute-api` qu'AWS change si l'API est recréée — mais ce n'était
pas un prérequis.

### Deux routes doivent rester servies à la racine

- `/.well-known/apple-app-site-association` — **`application/json`, aucune
  redirection**. iOS ne le relit qu'à l'installation et Apple le met en cache
  via son propre CDN : une erreur ici ne se voit pas tout de suite.
- `/fr/lire/{livre}/{unité}` — la page d'un passage, avec ses balises Open
  Graph. Le segment de langue est délibéré : il épargne une migration le jour
  d'une édition anglaise.

Les deux sont servies par le site, et vérifiées en ligne.

### Ce qu'a coûté la bascule

Dix minutes de panne, causées par une valeur de validation collée dans
l'enregistrement `ontbible.com` lui-même. Le domaine ne résolvait plus du tout.

La leçon tient en une phrase : **une ligne dont le nom commence par `_` reçoit
une valeur qui commence par `_`**. Les enregistrements de validation ne portent
aucun trafic — les casser ne casse rien de vivant. Celui du domaine, si.

Le retour en arrière reste possible : le domaine personnalisé de l'API n'a pas
été détruit. Remettre `d-xdeopzr27e.execute-api.eu-west-3.amazonaws.com` sur
`ontbible.com` rend l'état d'avant en une minute.

### Le courrier — Purelymail, depuis le 16 août 2026

`contact@ontbible.com` existe. Elle est écrite depuis longtemps dans les pages
légales et l'assistance ; elle ne recevait rien, et le §9 la portait comme une
décision en attente. Elle est faite.

**Une boîte dédiée, pas un alias.** C'est ce qui a écarté le domaine
personnalisé d'iCloud+, décidé le 14 août puis abandonné : il pose une adresse
**sur la boîte personnelle de l'auteur**. Le courrier du projet arrive dans le
courrier privé, et le jour où quelqu'un doit aider à répondre aux demandes
RGPD, il faudrait lui donner l'identifiant Apple. Purelymail donne une boîte
séparée, avec son mot de passe, lisible dans Mail.app par IMAP.

**19 $ chez Migadu ont été écartés pour une seule ligne du tarif** : vingt
envois par jour sur son plan d'entrée. Une journée d'ouverture de bêta où l'on
répond à vingt personnes suffit à le saturer. Purelymail coûte 10 $ par an,
sans plafond quotidien, avec adresses et domaines illimités — `rgpd@`,
`presse@` viendront sans rien repayer.

Zoho a un plan gratuit et il a été écarté aussi : **pas d'IMAP**, donc jamais
dans Mail.app. Proton l'a été pour la même raison sur iPhone, son Bridge étant
une application de bureau.

#### Les sept enregistrements, et les trois pièges

| Type | Nom | Valeur |
|---|---|---|
| TXT | `@` | `purelymail_ownership_proof=…` |
| TXT | `@` | `google-site-verification=Sn23QSTw…` — **la Search Console**, voir §8 septies |
| MX | `@` | `mailserver.purelymail.com` — priorité 50 |
| TXT | `@` | `v=spf1 include:_spf.purelymail.com ~all` |
| CNAME | `purelymail1._domainkey` | `key1.dkimroot.purelymail.com` |
| CNAME | `purelymail2._domainkey` | `key2.dkimroot.purelymail.com` |
| CNAME | `purelymail3._domainkey` | `key3.dkimroot.purelymail.com` |
| CNAME | `_dmarc` | `dmarcroot.purelymail.com` |

**Le nuage gris, encore.** C'est le même piège qu'au reste du §4, et il coûte
ici le courrier entier : proxifié, Cloudflare répond à la place de Purelymail,
la signature DKIM ne se vérifie plus, et tout part en indésirable sans qu'aucune
erreur ne le dise. Les quatre CNAME sont en **DNS uniquement**.

**Un seul SPF, pour toujours.** Deux enregistrements SPF sur un domaine font un
SPF *invalide* — pas deux politiques, aucune. Le jour où un second expéditeur
arrive, on **fusionne les `include:`** dans le TXT existant ; on n'en ajoute
jamais un second.

**Le DMARC est en CNAME, donc c'est Purelymail qui écrit la politique.** Elle
vaut aujourd'hui `p=reject` — la plus stricte : tout courrier prétendant venir
de `@ontbible.com` sans passer par eux est **rejeté**, pas mis en quarantaine.
Excellent tant qu'ils sont le seul expéditeur, et c'est le cas. Mais le jour où
l'app enverra un mot de passe oublié, ou qu'une infolettre partira vers les
testeurs, **il faut ajouter cet expéditeur au SPF avant de l'allumer**, sinon
rien ne part et le rejet est silencieux du côté de l'expéditeur.

Un TXT `_dmarc` maison avait été proposé, pour garder la politique et recevoir
les rapports. Écarté : les rapports d'agrégat sont du XML illisible sans outil,
ils tomberaient dans la boîte de contact sans que personne ne les ouvre, et
Purelymail les lit à notre place en ne prévenant qu'en cas d'usurpation. Garder
la main sur ce qu'on ne regarde pas n'est pas un gain, c'est une charge.

#### Ce qui a failli passer inaperçu

L'enregistrement de propriété a d'abord été publié avec le **chemin d'un fichier
CleanShot** — le presse-papier contenait autre chose au moment du collage. Le
domaine ne validait pas, et le nom d'utilisateur du Mac se retrouvait lisible
par quiconque interrogeait le domaine. Trouvé en interrogeant le DNS depuis
l'extérieur, pas en relisant l'écran.

D'où la règle : **on ne juge pas un enregistrement DNS sur ce qu'on croit avoir
collé.** Après toute modification :

    dig +short MX ontbible.com
    dig +short TXT ontbible.com
    dig +short TXT purelymail1._domainkey.ontbible.com

La dernière est la seule qui prouve la chaîne entière — elle doit rendre une
clé `v=DKIM1; k=rsa; p=…`, pas seulement le CNAME.

#### Les réglages

IMAP `imap.purelymail.com:993`, SMTP `smtp.purelymail.com:465`, nom
d'utilisateur = l'adresse entière. Sur iPhone, Mail ne fait pas de Push pour un
compte IMAP générique : c'est de la récupération, quinze minutes au minimum. Sur
Mac, l'IMAP IDLE tient, donc c'est immédiat.

Et « Allow Account Reset » est **actif** côté Purelymail : quiconque contrôle le
DNS du domaine peut reprendre le compte. C'est assumé — le risque d'un mot de
passe perdu chez un hébergeur de cette taille est plus grand que celui d'une
attaque ciblée sur le Cloudflare — **à condition que ce Cloudflare garde sa
double authentification**. Si elle tombe, cette case doit tomber avec.

## 5. La direction artistique

**« Un peu ancienne »** — sa demande. Le livre imprimé classique, pas le
pastiche : filets fins, capitales espacées, larges marges, papier plutôt
qu'écran.

### Le site est une nuit d'aubergine

Cette peau porte un nom : **mystique**. Elle n'en avait pas tant qu'elle était
seule — on ne nomme pas ce qu'on ne distingue de rien. Elle en a un depuis que
l'app la propose en quatrième thème de sa liseuse, à côté de Parchemin, Clair
et Sombre : là, il fallait bien l'appeler quelque chose dans un menu.

Le nom est le même des deux côtés et doit le rester. Côté app, c'est
`ReadingTheme.mystique` dans `ONTKit/Reader/Reader.swift`, et la palette y est
transposée depuis ce dépôt-ci — `ONTColors.nuit`, `nuitSurface` et `nuitEncre`
citent les jetons ci-dessous par leur nom et leur valeur.

**Le sens de la référence s'est inversé le 21 septembre 2026.** Ce paragraphe
disait « c'est ici la référence : une teinte se retouche dans `style/main.css`,
puis se reporte dans l'app, jamais l'inverse ». Ce n'est plus vrai — l'auteur a
demandé une webapp identique en tout point à l'app, et les couleurs sont
maintenant **portées depuis `ONTColors`** par `scripts/porter-les-jetons.py`
(§8 undecies). Une teinte se retouche là-bas, et le portage la rapporte.

Ce qui reste vrai est l'**origine** de mystique : il est né ici, il a été
transposé là-bas, et c'est ce qui en fait le témoin du portage — il doit
revenir identique, et neuf de ses jetons sont vérifiés à chaque passage. Les
valeurs de la table ci-dessous sont donc celles de `mystique`, à jour, mais
elles ne sont plus l'original : elles en sont le reflet.

Trois essais ont été nécessaires, et les deux premiers sont instructifs. Le
site a d'abord suivi le thème du système : chez un lecteur en mode sombre, il
retombait sur un gris quasi noir, sans matière — une page quelconque. On l'a
alors interdit et posé le site sur du parchemin. Les deux manquaient la cible :
**il le voulait sombre**, mais une aubergine, pas un noir.

La rampe est **dérivée de la marque** — teinte constante 343°, celle de
`#421B26` relevée au pixel, seule la clarté varie. Les valeurs sont calculées,
pas choisies à l'œil ; la marque elle-même retombe sur `#411B26`, ce qui
vérifie la dérivation.

| jeton | valeur | rôle |
|---|---|---|
| `nuit` | `#18090D` | le fond de la page |
| `surface` | `#261016` | une carte, une porte, une ligne |
| `surface-haute` | `#35151E` | un bandeau, ce qu'on détache |
| `aubergine` | `#421B26` | la marque, le haut des dégradés |
| `or` / `accent` | `#CDBE83` | l'intraduisible, les titres de section, les filets |
| `encre` | `#CFC5B9` | le corps — 11,4:1 |
| `encre-vive` | `#EDE3D6` | un titre — 15,3:1 |
| `encre-douce` | `#9D948B` | le niveau 2 — 6,5:1 |
| `accentuation` | `#D87994` | l'accentuation — 6,5:1 |

**Jamais de blanc pur**, et jamais un gris. La halation fait déborder un texte
clair dans le noir qui l'entoure : les lettres paraissent plus grasses, vibrent
et se doublent sur une dalle OLED. Descendre à 87 % supprime l'essentiel du
halo sans rien coûter — on reste bien au-delà du seuil AAA. Et l'encre garde la
chaleur du parchemin de l'app plutôt que de virer au gris de laboratoire.

Trois conséquences dans `style/main.css`, et ce ne sont pas des goûts :

- `-webkit-font-smoothing: antialiased`. Il amincit les traits — sur fond clair
  il les fait disparaître, sur fond sombre il compense exactement le
  débordement optique. C'est le seul cas où il faut le forcer.
- un souffle d'interlettrage (`0.006em`) : sur une nuit, les lettres claires se
  rapprochent visuellement et finissent par se toucher.
- `grain-page` — un bruit `feTurbulence` à 3,5 %. **Nécessité technique** : un
  dégradé sombre étalé sur une page se découpe en bandes, parce qu'un écran
  n'a que 256 valeurs par canal et que l'écart entre deux nuances de nuit est
  plus petit que ça. Le bruit casse les bandes. Il donne au passage la matière
  d'un papier ancien.

Les filets sont **dorés à 18 %**, pas gris : sur une nuit chaude, un gris
paraît sale.

`voile-aubergine` donne la profondeur d'un bandeau — une lueur haute, la nuit
qui reprend vers le bas, de sorte que la lumière semble venir d'au-dessus du
texte, comme dans une nef. Trois couches et pas une de plus : au-delà, un
dégradé cesse d'être une atmosphère et devient un effet.

### Typographie

| rôle | fonte |
|---|---|
| titres, navigation, capitales | **Jost** — la géométrique du combination mark |
| tout le reste, citations comprises | **Literata** — celle du corps de l'app |
| hébreu | **Ezra SIL** — la seule qui positionne niqqud et te'amim |

**EB Garamond a été essayée puis retirée**, et il faut savoir pourquoi avant de
la reproposer : c'est la lettre du livre imprimé classique, mais ses déliés
très fins bavent sur fond sombre et ses empattements vibrent. C'est le défaut
connu des romanes à fort contraste en mode sombre. Literata est dessinée pour
l'écran, à faible contraste de graisse — et c'est déjà la fonte du corps de
l'app, donc un verset cité ici se lit exactement comme sur le téléphone.

Jost ne tient pas dix lignes de texte suivi : hauteur d'x basse, fûts égaux.
Elle garde les titres, où sa géométrie fait écho à la marque.

### Le portrait — pas de cadre, et il sort de la colonne

Deux erreurs successives, et la seconde était plus subtile que la première.

La photo flottait à même la page, détourée : elle avait l'air d'un autocollant,
et la chemise blanche faisait une masse lumineuse. On l'a donc inscrite dans une
arche bordée d'un filet d'or — ce qui l'a **enfermée dans une boîte**. Le
rectangle se voyait plus que le sujet.

Ce qui remplace le cadre est une **lueur** : un halo d'aubergine flou derrière
les épaules, sans contour. Il fait le même travail — donner un fond au sujet
pour qu'il ne flotte pas — sans rien dessiner. On ne voit pas d'où vient la
lumière, seulement qu'il y en a une. Le bas continue de se dissoudre dans la
nuit (`fondu-bas`) : le détourage laisse le vêtement s'effilocher, autant en
faire une intention.

Et le portrait **sort de la colonne de lecture** par la gauche
(`lg:-ml-40 lg:w-80`). La mesure borne le *texte* ; elle n'a aucune raison de
borner une image, et la marge du site est vide. Il y gagne le tiers de taille
qui lui manquait sans que la ligne de texte s'allonge d'un signe. En dessous de
`lg` il n'y a plus de marge à occuper : il repasse dans la colonne, puis
au-dessus du texte sur téléphone.

C'est le patron à réutiliser pour toute image du site.

### L'échelle typographique

Le corps est à **21 px**, pas à 16. Deux effets se cumulent : Literata a une
hauteur d'x généreuse mais une **chasse étroite**, et sur une nuit d'aubergine
le texte clair **paraît plus petit** qu'il ne l'est — l'inverse de la halation,
qui l'épaissit sans l'agrandir. Les essais à 17 puis 19 px se lisaient encore
comme des notes de bas de page. Il a demandé plus grand deux fois : ne pas
redescendre sans qu'il le demande.

| | |
|---|---|
| `text-sm` | 16 px — capitales espacées, légendes |
| `text-base` | **21 px** — le corps |
| `text-lg` → `text-3xl` | quarte juste sur grand écran, tierce sur téléphone |

**Une échelle se tient aux deux bouts, ou elle ne se tient pas. Corrigé le
14 août 2026.** Chaque palier portait son propre plancher, choisi à l'œil et
sans regarder le voisin : celui de `3xl` valait 2,25 rem, celui de `2xl`
2,35 rem — **l'échelle s'inversait**. Sur un téléphone, le titre de l'accueil
mesurait 41,9 px et la phrase qui le suit 39,7 px, soit un rapport de 1,055 là
où le grand écran en donne 1,333. Les deux lignes pesaient pareil et la page
n'avait plus de premier mot.

Ça ne pouvait pas se voir sur un grand écran : les planchers ne mordent que
sous 1024 px. Un défaut de ce genre vit dans la moitié de la page qu'on ne
regarde jamais.

Les paliers sont maintenant **une seule interpolation** de 390 à 1280 px.
Les plafonds n'ont pas bougé d'un dixième — le grand écran est exactement celui
d'avant. Les planchers suivent une tierce (1,2) : un rapport se resserre sur un
téléphone, il ne s'y renverse pas.

La propriété se vérifie sans essai, et c'est la règle à appliquer au prochain
palier : la valeur préférée de chaque taille domine celle d'en dessous terme à
terme, et ses deux bornes aussi. `clamp` étant monotone, l'ordre tient alors à
**toute** largeur. Jamais à l'œil.

### La marque aussi se mesure en part d'écran

Le wordmark était posé à 224 px en dur : 17 % de la largeur sur un ordinateur,
**56 %** sur un téléphone. Un rapport de un à trois, sur la pièce la plus
visible de la page. Le lecteur ne mesure rien, mais il voit une enseigne là où
il devrait voir une signature — et le titre, qui porte le propos, passait au
second rang sur le seul écran où il n'a pas la place de se défendre.

Le jeton `--container-marque` l'interpole comme l'échelle interpole le texte :
152 px à 390, 224 px à 1280. Le grand écran ne bouge pas. La règle vaut pour
toute image d'interface — une taille en pixels est une taille juste sur un seul
écran.

**La mesure suit la taille**, et c'est la règle à retenir : à 21 px, 34 rem ne
tiendraient plus que 52 signes par ligne — sous la fourchette confortable de 55
à 75, et le texte se hacherait. Elle passe donc à 38 rem, soit environ 58
signes : toujours du côté étroit qu'il préfère. Grandir le texte sans élargir
la mesure produit des lignes trop courtes, ce qui se lit aussi mal que des
lignes trop longues.

L'interligne descend à 1,68 en compensation : plus le corps grandit, moins il a
besoin d'air proportionnel pour que l'œil retrouve la ligne suivante.

### L'ouverture est **une** unité

**Toutes** les ouvertures remplissent l'écran, l'accueil comme les pages
intérieures. La variante `sobre` ne diffère que par la **lumière** — jamais par
la hauteur. Un essai l'avait fixée à 70 % : les pages intérieures montraient
alors leur ouverture *et* le début du bloc suivant, ce qui détruit exactement
l'unité recherchée.

Et le contenu y est **centré dans la hauteur restante**, sur les quatre pages.
Un premier écran se lit comme une affiche : le vide au-dessus vaut celui d'en
dessous, et un contenu posé en haut laisse en bas un trou qu'aucun regard ne
comble.

**Décidé le 13 août 2026**, et c'est un revirement — l'ancrage en haut, à
distance fixe, était la règle d'avant. Elle avait sa raison : le rappel et le
titre tombaient exactement à la même hauteur d'une page à l'autre, vérifié au
pixel à y = 328, là où le centrage fait commencer plus haut une ouverture dont
le contenu est plus haut — la page de l'auteur, qui porte un portrait, en
gagnait cent soixante.

Le prix est connu et assumé. Ce qui le rend acceptable : toutes les ouvertures
remplissent l'écran, donc toutes se centrent de la même façon, et l'unité se
lit dans la règle plutôt que dans une coordonnée. Ne pas revenir à l'ancrage
sans qu'il le demande.


### Le seuil — « Entrer » ouvre une porte, le 16 août 2026

Sa femme l'a dit mieux qu'aucun test : « on parle d'un Temple juste avant, et
je suis déçue de ne pas voir une porte s'ouvrir ». Le bouton disait « Entrer »
depuis le premier jour et sautait à une ancre. Le mot promettait un seuil ; la
page n'en franchissait aucun.

`design/porte.rs` pose la scène, `style/main.css` la fait vivre sous « Le
seuil ». Deux vantaux s'écartent, la caméra pousse à travers, et le verset du
jour est derrière.

**Derrière, c'est le verset lui-même — pas un décor.** Le premier montage
posait la scène *avant* le bloc « Aujourd'hui » et lui donnait un décor à elle,
la voûte et l'horizon. On ouvrait donc sur une image, puis on arrivait sur le
verset : deux temps là où il n'en fallait qu'un, et la porte ne donnait sur
rien. `Porte` **enveloppe** maintenant le `Bloc`, qui reste à sa place dans le
document — dans le HTML du serveur, lisible par un moteur, lisible par un
lecteur d'écran, et simplement là quand la porte n'existe pas. C'est ce qui
rend l'ornement acceptable : il ne s'interpose devant rien qu'il n'ait d'abord
porté.

**Le clic et le défilement jouent la même chose.** La scène est pilotée par la
position de défilement ; le clic ne fait donc que **déplacer le défilement**, et
il n'y a pas deux animations à tenir d'accord.

Le saut d'ancre natif y suffisait presque — `scroll-behavior: smooth` est posé
sur `html`. Presque : sa durée est **fixe et courte**, trois à cinq dixièmes de
seconde quelle que soit la distance, et aucun réglage CSS ne la gouverne. La
porte claquait. `porte::traverser` ne fait rien d'autre que rendre sa durée au
mouvement — 1,6 s, en cubique adoucie aux deux bouts.

Et il **se désiste** quand il n'y a pas de seuil : si la scène ne dépasse pas
la fenêtre, il rend la main sans empêcher le comportement par défaut, et le
navigateur fait son saut. C'est une **mesure** et non une requête média, et
c'est ce qui la rend juste — elle constate l'état de la page au lieu de rejouer
le raisonnement de la feuille. Deux endroits qui décident la même chose
finissent toujours par en décider deux différentes.

**`Bouton` a gagné le tri de `Lien` au passage**, qu'il n'avait qu'à moitié :
une ancre reste une ancre, elle ne passe pas par le routeur. Ça marchait — le
routeur retombe sur `scrollIntoView` — mais par accident, et son gestionnaire
étant délégué au document, il passait après : impossible d'agir sur le clic.

**Zéro JavaScript, zéro bibliothèque 3D.** Deux couches composées par le GPU.
Le WASM ne grossit pas d'un octet, et le rendu du serveur ne change pas.

**Le repli est le défaut, et il est total.** Firefox stable garde les animations
au défilement derrière un drapeau — environ un lecteur sur six. Là, et chez qui
a demandé moins de mouvement, la scène n'existe pas : la page est celle d'avant,
au pixel. Écrit dans ce sens et pas dans l'autre, parce qu'une porte qu'on
n'ouvrirait pas resterait en travers de la page pendant un écran et demi — on
aurait remplacé une déception par une panne.

**Elle ne cache jamais rien** : `aria-hidden`, aucun contenu, aucun élément
focalisable, et les battants ne prennent pas le clic. C'est la règle du §8 bis
appliquée telle quelle.

Le prix est **un écran de défilement de plus** avant le verset du jour, sur la
page qui porte la conversion. Il tient dans un seul nombre — la hauteur de la
scène, `200lvh`. S'il pèse, elle descend.

#### Cinq choses apprises en le faisant, et aucune ne se devine

- **`lvh`, et c'est l'inverse de la règle du site.** Partout ailleurs c'est
  `dvh` : un bloc en `vh` saute quand Safari rétracte sa barre. Sur une scène
  épinglée, c'est `dvh` qui fait l'à-coup — la hauteur change *pendant* le
  geste, donc la course de l'animation change avec elle. `lvh` est constant.
  La règle du site borne un contenu ; celle-ci borne une course.
- **La perspective se prend en part d'écran**, comme `horizon` et le wordmark.
  À 1100 px en dur, le battant tourne franchement sur un ordinateur et n'est
  qu'un rectangle qui rétrécit sur un téléphone de 390 px.
- **Un pourcentage de `mask-position` ne mesure pas la boîte**, il aligne
  l'image : `100 %` veut dire « bord droit contre bord droit ». Le calage de la
  gravure partait donc de plusieurs centaines de pixels — d'un seul côté, ce
  qui ressemble à un dessin raté et non à une formule mal lue. La gravure est
  maintenant posée sur un pseudo-élément large comme la porte, où `center` est
  vrai sans calcul.
- **Une gravure se borne par la porte ; un horizon la déborde.** Le `max()`
  d'`horizon` recopié ici donnait 776 px de montagne dans une porte de 390 :
  les deux vantaux n'en montraient que la moitié centrale. `min()`, donc, et
  les deux termes changent de rôle.
- **Une arête doit être étroite et franche.** Posée large et pâle — 18 % de la
  largeur à 16 % d'or — il n'en restait sept pour cent sous l'opacité générale.
  Les battants se confondaient avec le fond dès la mi-course, et la seconde
  moitié du défilement ne montrait plus rien.
- **L'avancée se règle en part de la focale.** Un plan tiré vers l'œil grossit
  de `focale / (focale − avancée)`. Avec 240 px en dur contre une focale qui,
  elle, suit l'écran, ce rapport valait 1,28 sur un ordinateur et **1,85** sur
  un téléphone : porte grande ouverte, un battant vu de tranche couvrait encore
  cinquante points de bord et le chiffre romain de la section passait dessous.
  Un ornement qui mange le contenu qu'il vient de dévoiler. Les deux termes
  suivent maintenant le même rapport, 0,218.
- **La rotation seule ne libère pas le cadre.** À 82°, un battant garde le
  neuvième de sa largeur. Il finit donc sa course **hors de l'écran**, tiré vers
  l'extérieur — et ce dégagement est au **cube** : linéaire, la porte glisse
  autant qu'elle pivote et cesse d'être une porte ; au cube, il ne vaut rien
  avant les deux tiers de la course, puis l'emporte sur la fin.
- **La caméra arrive à 1, elle ne le dépasse pas.** Le premier réglage allait
  de 1 à 1,16 : le travelling finissait sur un verset seize pour cent trop
  gros, dans une échelle typographique dont chaque palier a été mesuré. Elle va
  de 0,88 à 1 — c'est le début qui recule.

#### Le portail — le dessin retenu

**Quatre dessins ont été comparés le 16 août 2026, et c'est celui-ci qu'il a
retenu.** Les trois écartés — `montagne`, la marque gravée à cheval sur la
fente ; `nus`, la `voute` pour seule face ; `voile`, deux pans qui se
dissipent — vivent dans le commit « Comparer quatre seuils avant d'en retenir
un ». Ne pas les réinventer sans l'avoir lu : chacun a été mené jusqu'au bout
et écarté en connaissance de cause.

Le reproche qui a produit celui-ci vaut pour les trois autres : la porte
occupait **tout l'écran**, bord à bord. Elle se lisait donc comme un mur qui se
fend. On ne voyait jamais la porte *en entier*, donc jamais qu'il y en avait
une. C'est le reproche de sa femme sur le bouton, un cran plus loin.

Le portail la pose au milieu — arche en demi-cercle, la nuit franche autour, la
lumière qui sort de la fente en éventail — et l'on **la franchit** : le mur
grandit et sort du cadre au lieu de s'estomper. Un mur qui s'efface se
remarque ; un mur qu'on dépasse, non.

Deux choix tranchés avec lui : le haut **arrondi** et non en pointe — l'arc
brisé est plus spectaculaire mais date d'un siècle précis, et le site ne date
de rien — et **des rais** en plus de la fente.

Rien de doré, rien de nuageux : la grandeur vient de la proportion et de la
lumière. Un portail chargé ferait basculer la page chez l'antiquaire en trois
secondes.

**Et pas de marque dessus.** La montagne y était gravée au premier jet ; il l'a
fait retirer, et il a raison. Le portail porte déjà son signe : c'est l'arche.
Un second signe posé dessus les met en concurrence, et le dessin cesse d'être
une porte pour redevenir l'image d'une porte.

##### Le premier jet était un contour, et il faisait de la peine

Il a regardé et il a dit « la porte fait toujours de la peine ». Il avait
raison, et ce n'était pas une question de goût : ce qui restait à l'écran était
un rectangle arrondi cerné d'un trait presque invisible, avec deux traits
dedans. Tout à moins de trois valeurs du fond.

On avait écrit ici même « la grandeur vient de la proportion et de la
lumière », puis livré la proportion seule. **Une règle qu'on énonce sans la
tenir est pire qu'une règle absente** : elle donne le sentiment d'avoir décidé.

Quatre manques, et ils sont la carte du bloc `.seuil--portail` :

1. **aucune lumière** — le joint était mort, alors que c'est de là que vient
   toute la promesse ;
2. **aucune matière** — un aplat `#261016` sur un aplat `#18090D` ;
3. **aucun poids** — rien ne disait que la porte était *posée dans* un mur ;
4. **un champ vide** au-dessus des battants, la moitié de l'arche pour rien.

La réponse : un **tympan** et un **linteau** — les battants deviennent droits,
la structure d'un vrai portail —, un **panneau creusé** par battant, une
embrasure qui s'**enfonce** par deux ombres intérieures, et un **joint d'or**
qui brûle dès la porte close.

Quatre leçons de plus, et deux sont des bugs :

- **`preserve-3d` était le mauvais outil, et il l'aurait cassé deux fois.**
  Avec un linteau, le mur ne peut plus grandir sans les battants : il faut les
  envelopper. Le réflexe est de poser `transform-style: preserve-3d` sur
  l'enveloppe pour que la perspective la traverse — elle ne traverse que si le
  parent est lui-même `preserve-3d`, or l'étage est plat. Les battants se
  seraient retrouvés sans perspective du tout, à tourner en projection
  orthographique. Et `preserve-3d` aurait coûté plus cher encore : les battants
  avancent en `translateZ`, donc ils seraient passés **devant** le mur, l'ordre
  des plans venant alors de la profondeur et non de `z-index`. La solution est
  de **descendre la perspective d'un cran**, sur l'enveloppe : les battants la
  reçoivent en enfants directs, tout reste plat vis-à-vis de l'étage, et
  `z-index` gouverne à nouveau.
- **Les deux couches d'ombre étaient à l'envers, sur les quatre dessins.** Un
  dégradé pose sa première butée à l'**opposé** de sa direction : dans
  `linear-gradient(to right, …)`, le `0 %` est au bord gauche. Écrites
  `to var(--vers-fente)` avec l'or en tête, elles mettaient l'or côté charnière
  et l'ombre côté fente — l'inverse exact de ce que le commentaire annonçait.
  Ça n'a pas sauté aux yeux, et c'est le pire : aux valeurs d'avant, rien
  n'était assez visible pour qu'on voie que c'était visible du mauvais côté.
  Un défaut invisible dans une pièce invisible.
- **Deux panneaux par battant dessinaient une croix.** Avec le joint vertical
  au milieu, les quatre panneaux la formaient en travers de la porte d'entrée —
  et l'ONT est une restitution du corpus hébreu antique. Ce n'est pas une
  question de goût : c'est une affirmation que l'auteur n'a pas faite, posée
  sur le premier écran. Un seul panneau haut ne laisse que le joint vertical,
  et c'est d'ailleurs le dessin des portes de nef.
- **Un joint est étroit, ou il n'est pas.** Étalé sur les deux tiers du
  battant, ce n'était plus un joint mais une bande peinte au milieu de la
  porte : la lumière ne venait plus de derrière, elle était *sur* le bois. Il
  tient dans les trois derniers centièmes. Et il **se retire** sur la fin —
  laissé plein, il restait posé sur le verset une fois la porte franchie,
  comme un projecteur sur du texte.
- **Le linteau restait en travers du verset, et seulement sur grand écran.**
  L'arche naît à `7 % + portail / 2` du haut, l'axe de la caméra est à 46 % :
  sur une fenêtre d'ordinateur, où le portail vaut `62lvh`, ces deux valeurs se
  touchent presque. Le linteau est donc **sur l'axe**, et un point sur l'axe ne
  s'écarte pas. Il faut alors une échelle de **5,75** pour le sortir par le
  haut, là où **1,93** suffit sur un téléphone — et le carré n'en donnait que
  3,6. Défaut strictement invisible au simulateur, puisqu'il ne se produit que
  là où le portail est proportionnellement le plus grand.

  L'échelle passe donc à la **puissance quatre**, coefficient 6 : rien avant
  les deux tiers — la porte tient, on l'approche —, puis tout à la fin. C'est
  aussi ce que fait un objet qu'on franchit vraiment : il ne grandit pas
  régulièrement, il passe.

  Le chiffre est **calculé et non réglé à l'œil** : `axe / (axe − linteau)`
  vaut 5,75 sur tous les formats d'ordinateur essayés, de 1024×768 à
  1728×1117. Sept laisse 22 % de marge, et un effacement sur les derniers
  centièmes couvre le format qu'on n'a pas essayé. C'est la seule façon de
  vérifier quoi que ce soit sur une géométrie qu'aucun de nos deux outils de
  capture ne sait montrer.
- **Une pierre qui n'a pas de trace d'outil est un aplat.** Le linteau est
  passé de 5 à 8,5 % de la largeur du portail, il **déborde** de l'embrasure
  de 2,6 % — un linteau qui affleure est un trait, un linteau qui avance est
  une pierre — et il porte des stries.

  Ces stries sont **deux périodes premières entre elles**, 23 et 31 pixels. Une
  seule, régulière, ne se lit pas comme une taille mais comme une grille :
  l'œil trouve le pas en une seconde et voit une clôture. Deux qui ne
  retombent jamais ensemble donnent une irrégularité qu'on ne peut pas suivre,
  et c'est exactement ce qu'on demande à une matière.
- **`inset 0 1px 0` ne suit pas une courbe.** Le tympan portait un filet d'or
  ainsi posé : sur un demi-cercle, il ne laisse qu'une écharde claire sur un
  seul flanc — qu'on prend ensuite pour un défaut de rendu et qu'on va
  chercher dans les ombres. Un seul trait par arête, et c'est l'arche qui le
  porte.
- **Le défilement du clic doit être linéaire, et ce n'est pas un goût.** Une
  cubique en S était en place, au motif qu'une vitesse constante « se lit comme
  un mécanisme ». C'est vrai d'une animation qu'on regarde ; ça ne l'est pas
  ici, où la porte n'est pas animée mais **pilotée par la position**. Toute
  inflexion de la vitesse du défilement devenait donc une inflexion de
  l'ouverture — la porte ne bougeait presque pas au départ, se précipitait au
  milieu, rampait à la fin. Adoucir un défilement et adoucir une porte sont
  deux décisions distinctes ; les superposer compose deux courbes dont on n'a
  choisi ni l'une ni l'autre. La courbe de la porte est dans la feuille ; le
  défilement ne fait que dérouler le temps.
- **Un dégradé répété ne fera jamais une matière.** Deux essais l'ont montré :
  des stries à 8 %, qui donnaient une grille ; puis deux périodes premières
  entre elles à 5 %, qui ne donnaient rien. Le problème n'est pas le réglage,
  c'est l'outil — une matière est irrégulière **à toutes les échelles**, et un
  dégradé ne l'est à aucune. Le `feTurbulence` de `grain-page` est le bon
  outil, et il était deux cents lignes plus haut.
- **Un grain gris désature tout ce qu'il touche.** Mesuré au pixel : en
  `overlay`, la table du linteau tombait à `#5C3D3D` — teinte 0° — et en
  `soft-light`, cru plus sûr, à `#5A3B3A`, saturation de 41 % à 21 %, quand
  toute la peau du site tient 343°. Ce n'est pas un réglage à corriger, c'est
  mécanique : les deux fusions passent la base par une racine ou un produit
  **canal par canal**, et sur une couleur sombre le canal le plus faible gagne
  le plus en proportion — le vert de l'aubergine monte trois fois quand le
  rouge monte deux, et la teinte tourne vers l'orange.

  Le grain est donc **teinté à la source** : un second `feColorMatrix` le mappe
  sur la rampe et lui donne une opacité constante, sa moyenne calée sur
  l'aubergine exactement. Il se pose alors sans fusion, et le résultat est le
  mélange de deux couleurs de la rampe — donc sur la rampe par construction. Il
  n'y a plus rien à vérifier.

  **L'œil n'aurait rien dit** : le linteau paraissait juste, et c'est la
  pipette qui a tranché. Sur une rampe dérivée au calcul, une dérive de teinte
  se mesure — elle ne se regarde pas.
- **C'est la taille du grain qui compte, pas sa force.** À la fréquence voisine
  de celle de `grain-page`, les grains font moins d'un pixel : au pixel près ils
  sont là, à bout de bras ils ne se lisent pas comme de la pierre mais comme un
  flou. On monte alors l'amplitude, et l'on obtient un flou plus sale. À 0,34 —
  quatre fois plus gros — avec trois octaves, ils ont de la structure à
  plusieurs échelles, et c'est ça qui distingue une matière d'un bruit.
  `grain-page` cherche exactement l'inverse : casser des bandes sans jamais se
  voir. Même filtre, deux réglages opposés, deux raisons opposées.
- **Une moulure est faite de faces, pas d'un dégradé.** Le linteau était un
  dégradé continu et c'est pour ça qu'il ne pesait rien : une pierre moulurée
  n'a pas de valeur qui glisse, elle a des plans qui se coupent. Cinq faces à
  butées franches, qui parcourent la rampe de bout en bout — l'arête d'or, la
  table, le congé, le listel rentrant, le dessous que rien n'éclaire jamais.
  Chaque butée est une arête, et c'est l'arête qui attrape la lumière.
- **Un pixel de retrait suffit à casser un cercle.** Le tympan était en
  `inset: 1px` : ses rayons se lisant sur sa propre boîte — 50 % de sa largeur,
  100 % de sa hauteur —, il perdait deux pixels de large et zéro de haut, donc
  son rayon horizontal cessait d'égaler le vertical. Sa courbe croisait celle
  de l'arche. Une ellipse déguisée en cercle ne se voit pas ; son intersection
  avec un vrai cercle, si.

**Aucun nouvel actif.** L'arche est un `border-radius`, le mur une ombre
portée, les rais un dégradé conique. Rien à charger, rien à empreindre.

Cinq choses apprises, et aucune ne se devine :

- **Le mur se pose par-dessus les battants, jamais autour.** L'envie naturelle
  est de découper les battants à la forme de l'arche, avec un `overflow: hidden`
  entre l'étape et eux. Ça ne peut pas marcher : `perspective` ne s'applique
  qu'aux enfants **directs**, il faudrait donc `transform-style: preserve-3d`
  sur ce conteneur — or un `overflow` autre que `visible` force le rendu à plat
  sur un parent `preserve-3d`. On perdrait la 3D pour gagner une découpe. Une
  ombre portée de `100vmax` peint la nuit tout autour du mur et ne dessine rien
  dedans ; les battants n'existent que dans le trou. Et c'est plus juste : un
  battant qui s'ouvre disparaît **derrière l'embrasure**, ce que fait une porte
  dans son tableau, et le mur y gagne une épaisseur qu'on n'a pas dessinée.
- **Le demi-cercle force l'unité.** Un pourcentage de `border-radius` se mesure
  sur la boîte elle-même — horizontalement sur sa largeur, verticalement sur sa
  hauteur. Le rayon vertical ne peut donc pas s'écrire en pourcentage : la porte
  est trois fois plus haute que large et l'arche s'aplatirait d'autant. La
  largeur se donne en unités de fenêtre, et la même valeur sert aux deux.
- **Ce qui fait la porte, c'est ce qu'il y a autour d'elle.** Au premier essai
  elle occupait 86 % de la largeur : il restait vingt-huit points de mur de
  chaque côté, et l'on ne lisait plus une porte dans un mur mais un écran aux
  coins arrondis.
- **Elle pose au sol et laisse du ciel.** Sans retrait haut, la clef de l'arche
  tombe exactement sur le bord de l'écran : la courbe y meurt au lieu de se
  fermer, et l'arche a l'air rognée.
- **Le franchissement est au carré, les rais en parabole.** Linéairement,
  l'arche avait quitté l'écran à 40 % de la course — on voyait le portail, puis
  plus rien, et les trois cinquièmes du défilement se jouaient sans lui. Les
  rais, eux, n'existent **que pendant le passage** : nuls porte close, nuls une
  fois dedans, au plus fort à mi-course. Des rais qui subsistent sur le verset
  une fois la porte franchie ne sont plus une lumière, ce sont des rayures sur
  du texte.

#### Deux défilements qui se battent, et une porte coupée

**Corrigé le 16 août 2026**, sur un enregistrement d'écran qu'il a fourni — et
les deux causes étaient invisibles au simulateur.

**`window.scrollTo(x, y)` hérite du `scroll-behavior` de la feuille**, et `html`
porte `smooth`. La traversée appelait donc, soixante fois par seconde, une
fonction qui **relance un défilement doux du navigateur** vers la position
demandée. Deux animations sur la même page, chacune corrigeant l'autre.

Ça ne se lit pas comme un ralenti, ça se lit comme des à-coups — et l'on cherche
la latence du côté du rendu, où il n'y avait rien. La vidéo l'a tranché :
mesurée image par image à 120 i/s, la traversée perdait des images et sautait,
avec des écarts où l'écran change presque entièrement d'une image à l'autre.
`behavior: instant` coupe la seconde animation ; la position demandée redevient
la position obtenue.

**`lvh` était le mauvais des deux unités constantes.** Il vaut la fenêtre barre
d'adresse **rétractée** — or la barre est là au chargement. La scène débordait
donc d'une centaine de points sous la barre d'outils, et le pied de la porte s'y
trouvait coupé, tympan poussé d'autant vers le bas. `svh` vaut la fenêtre barre
visible : la scène tient toujours. Ce qu'on paie est une bande de nuit sous la
porte quand la barre se rétracte — invisible, le mur du portail étant déjà de la
nuit sur un fond de nuit. **Couvrir l'écran valait moins que ne jamais être
coupé.**

**Et la cible d'arrivée devenait fausse en plein vol.** Safari rétracte sa barre
dès qu'on défile ; le Hero est en `dvh` — la règle du site — donc il *grandit* à
ce moment-là, et tout ce qui est en dessous descend d'une centaine de points.
Une cible calculée une fois au clic tombait alors trop haut, et la porte
s'arrêtait avant d'être ouverte. Elle est **relue à chaque image** : le
mouvement reste linéaire, c'est la destination qui bouge, et il se corrige au
lieu de se casser.

#### La latence, et la règle qui en sort

**Corrigé le 16 août 2026.** Il l'a dit en trois mots — « y a de la latence de
ouf » — et la cause était entièrement de notre fait.

**Une animation au défilement ne reste fluide que si elle ne pilote que
`transform` et `opacity`.** Ce sont les deux seules propriétés qu'un navigateur
sait animer sur le compositeur ; toute autre le ramène sur le fil principal —
celui qui traite aussi le défilement. On ne perd donc pas quelques images, on
perd le geste.

Quatre postes, du plus cher au moins cher :

- **Le grain de pierre se rejouait à chaque image.** Le SVG n'avait pas de
  taille propre, donc le navigateur l'étirait à la boîte — et **rejouait le
  `feTurbulence`** à chaque changement d'échelle. Trois octaves, soixante fois
  par seconde, sur quatre éléments et en double passe. Il porte maintenant une
  taille — 168 px — et se répète : le bruit est calculé une fois. Le défaut
  n'apparaît dans aucun profil de style ; il est dans la rastérisation.
- **Le fond porte le bloc du verset, donc du texte**, et il est mis à
  l'échelle. Sans `will-change: transform`, le navigateur re-rastérise tout le
  texte à chaque image pour le garder net. Promu, il est rendu une fois et la
  couche glisse. Douze pour cent d'agrandissement, qu'aucun œil ne mesure.
- **Une largeur qui change est une mise en page qui recommence.** La lueur
  s'écrivait `width: calc(3% + ouverture * 86%)`, avec son dégradé à repeindre
  derrière. Largeur figée, `scaleX()` à la place.
- **Une couleur calculée par image est un repeint par image.** Le filet de
  l'arche et le joint interpolaient un `color-mix` dont le pourcentage
  dépendait de `--ouverture`. Le gain visuel ne valait pas la dépense :
  l'arche est déjà éclairée par ce qui passe derrière elle.

Et le `voile` gardait la seule animation de `filter` du lot — un flou gaussien
recalculé sur un pan de la hauteur de l'écran, à chaque image. Il est
**constant** maintenant : ce qu'on perd est le passage du net au flou, ce
qu'on garde est l'essentiel — une étoffe n'a pas d'arête, même immobile.

**Et il restait un poste, celui qui séparait les deux appareils.** Le mur du
portail est une ombre portée d'un très grand étalement, sur un portique mis à
l'échelle jusqu'à sept fois : sa surface peinte atteignait plusieurs dizaines
de milliers de pixels de côté, et comme le portique est promu, le navigateur
devait lui réserver une couche à cette taille.

Sur un téléphone ça passait. Sur un écran d'ordinateur, l'étalement étant
exprimé en part de fenêtre, il vaut trois fois et demie plus dans chaque
dimension — douze fois la surface — et le défilement saccadait. C'est le seul
poste qui explique un écart entre les deux appareils, et il l'explique
entièrement.

`contain: paint` sur le portique découpe sa peinture à sa propre boîte, qui est
exactement l'étage — donc exactement ce qui est visible, puisque l'étage
découpe déjà. **Aucun changement à l'écran**, et la couche cesse d'être
démesurée. Le découpage se faisant dans son repère à lui, avant la mise à
l'échelle, la zone conservée couvre sept écrans à la fin de la course : la
borne est juste à toutes les échelles.

L'étalement passe au passage de `100vmax` à `max(54vw, 16vh)`, **calculé** : il
faut couvrir la moitié de ce qui dépasse du portail, soit 1274 px au pire des
formats essayés — un ultra-large 3440×1440 — où la formule en donne 1858.

Le diagnostic, lui, a tenu à une question posée à celui qui voyait le défaut :
*descends le même passage à la main, sans toucher au bouton*. Saccadé aussi ?
Alors ce n'est pas la boucle du clic, c'est la scène. Deux familles de causes
séparées en cinq secondes, là où comparer les feuilles de style et les
en-têtes servis n'avait rien donné — parce qu'ils étaient identiques.

**Et le vrai coût était ailleurs : promouvoir un élément qu'on met à
l'échelle.** L'enregistrement l'a montré sans ambiguïté — pendant que la page
défile *vers* la porte, soixante images par seconde ; pendant que la porte
**s'ouvre**, huit images en sept dixièmes de seconde. Ce n'était donc ni le
bouton ni le défilement, mais l'animation elle-même.

`will-change: transform` sur le portique semblait évident. Il était nuisible :
une couche promue qu'on met à l'échelle doit être **re-rastérisée à chaque
nouvelle échelle** pour rester nette, et le coût suit le **carré**. À
l'échelle 7, quarante-neuf fois un écran par image — soixante-trois millions de
pixels sur un MacBook, quinze sur un téléphone. D'où l'écart entre les deux
appareils, une seconde fois.

Deux corrections, et elles se multiplient :

- **le portique n'est plus promu.** Peint dans la couche de son parent, il est
  découpé à l'écran : le coût cesse de dépendre de l'échelle ;
- **l'échelle maximale tombe de 7 à 4** — trois fois moins de pixels. La
  géométrie en demandait 5,75 pour sortir le linteau du champ sur un grand
  écran ; ce sont les dix-huit derniers centièmes d'effacement qui s'en
  chargent. On paie en opacité ce qu'on ne peut plus payer en pixels.

`will-change` reste sur ce qui bouge **sans grandir** — les battants, le fond,
la lueur. C'est là qu'il fait ce qu'il promet, et nulle part ailleurs.

**Et la règle était encore trop faible.** Elle disait « ne piloter que
`transform` et `opacity` ». Il faut ajouter : **et les animer directement**.

`transform: scale(calc(var(--ouverture) …))` n'est pas une transformation
animée aux yeux du navigateur : c'est une transformation *statique* dont la
valeur change parce qu'une propriété personnalisée s'anime. Le compositeur ne
peut pas la prendre. Chaque image repassait donc par le fil principal —
recalcul de style sur tout le sous-arbre qui hérite du nombre, puis peinture.

C'est ce qui restait après avoir borné la peinture et retiré les promotions :
soixante images par seconde pendant que la page défile *vers* la porte —
`--ouverture` y est figé à 0, donc rien ne se recalcule — et **dix** pendant
qu'elle s'ouvre. Deux corrections avaient visé la rastérisation ; leur
inefficacité est ce qui a fini par désigner la vraie cause.

**`--ouverture` n'existe plus.** Chaque pièce porte ses propres images-clés sur
`transform` et `opacity`, sur la même ligne de temps et la même plage. Les
courbes qui étaient des `calc` — le cube du dégagement, la quatrième puissance
de l'échelle, la parabole des rais — sont échantillonnées en butées : `linear`
entre des points assez serrés donne la même courbe à l'œil.

On perd la grandeur unique et la garantie qu'aucune pièce ne dérive. C'est le
prix, et il est explicite : sept blocs d'images-clés à tenir d'accord au lieu
d'un nombre. **Une élégance qui coûte cinquante images par seconde n'en est
pas une.**

Et `will-change` a disparu du seuil entièrement. Sur un élément qu'on met à
l'échelle il est même nuisible — la couche se re-rastérise à chaque échelle, au
carré. Mais surtout il ne servait qu'à compenser le vrai défaut. Depuis que les
animations sont directes, le navigateur promeut ce qu'il faut de lui-même, et
mieux : il sait quand ça s'arrête.

**La vérification est mécanique** : relever toutes les propriétés animées du
seuil, et vérifier qu'il n'y a que `transform` et `opacity`, **dans des
`@keyframes`**. Une propriété de plus, ou une valeur qui passe par un `calc`
sur une propriété personnalisée animée, et la scène retombe sur le fil
principal.

#### La couture avec l'ouverture

**Corrigé le 16 août 2026.** Une coupure nette se voyait à la jonction : le
Hero finit sur de l'aubergine plein — le bas de sa `voute` — et la scène
commençait sur une autre matière. `portail` était le pire des quatre, son mur
étant de la nuit franche : deux valeurs aux deux bouts de la rampe, bord à
bord.

Ailleurs sur le site, ce saut existe aussi et il est **assumé** : un `Bloc`
porte un filet en haut, qui dit « nouvelle section ». Le seuil n'en est pas
une — c'est le lieu où l'on entre, la suite de l'ouverture. Un filet y
mentirait, et une coupure sans filet se lit comme un défaut.

On prolonge donc la lueur du Hero au lieu de la couper : **son ellipse,
retournée**, posée au-dessus de tout, mur compris.

Et c'est bien la sienne, à la valeur près — `ellipse 120% 70%` sur toute la
hauteur de l'étape, ancrée en haut là où `voute` l'ancre en bas. Les deux
courbes sont alors le miroir l'une de l'autre et se rejoignent à la même valeur
**en tout point de la couture**, pas seulement au milieu.

Le premier essai avait redessiné une ellipse à l'œil, plus courte et plus
large. Elle rattrapait le centre et laissait un liséré **aux deux bords** —
c'est-à-dire là où personne ne pense à regarder. La leçon est celle du §5 sur
l'échelle typographique : deux valeurs qui doivent s'accorder ne s'accordent
pas à l'œil sur un point, elles s'accordent par construction sur tout le
domaine.

Elle s'éteint à mesure qu'on ouvre, et ce n'est pas une économie : passé
l'épinglage, le Hero est hors de l'écran et il n'y a plus de couture à
masquer. Un voile d'aubergine posé sur le verset ne serait plus qu'un voile
d'aubergine posé sur le verset.

#### Ce qu'a coûté la comparaison, et ce qu'elle a appris

Quatre dessins menés de front demandent un banc d'essai : `?porte=` choisissait
le dessin, `?ouverture=` figeait la scène à une progression donnée pour la
photographier, `scripts/portes.sh` en tirait une planche de seize images. Tout
ça est **supprimé** avec les trois écartés — c'était l'instrument d'un choix,
pas une fonctionnalité. Deux leçons en restent, et elles resserviront.

**Une porte au défilement ne se juge pas sur une capture, mais une porte figée,
si.** Encore fallait-il la poser **par-dessus la page** : les deux outils de
capture ne voient que le premier écran — QuickLook rend une vignette du haut,
le simulateur ne sait pas défiler. Laissée à sa place dans le flux, sous une
ouverture qui fait déjà un écran, elle n'entrait dans aucun des deux. Quatre
aperçus sont sortis identiques à l'octet près, et l'on a cherché le défaut dans
le dessin.

**Un outil qui imite le produit doit porter sa marque.** Le mode figé posait la
scène en `position: fixed` et coupait son animation : la porte ne bougeait
plus, et le reste glissait derrière. C'est exactement ce qu'on demande à un
banc d'essai — et c'est indiscernable d'une porte cassée. Il a filmé dix
secondes d'un défaut qui n'existait pas, sur une URL donnée sans étiquette. Le
diagnostic a tenu à une image : juste après un rechargement, à défilement zéro,
on voyait la porte au lieu du Hero. Aucun mode vivant ne fait ça.

### Le massif se dimensionne en part d'écran, pas en largeur

**Corrigé le 14 août 2026.** Les massifs de l'ouverture étaient dimensionnés à
la seule largeur — 165 % de l'écran. Un masque garde ses proportions : sa
hauteur vaut donc la moitié de sa largeur. Sur une fenêtre d'ordinateur, ces
165 % donnent près de 90 % de la hauteur, la crête monte derrière le titre, et
l'on est **dans** un lieu. Sur un téléphone, les mêmes 165 % ne donnent plus
que 37 % de la hauteur : la montagne se tasse en bas, on n'en voit qu'un bout
de crête, et elle redevient l'autocollant qu'on voulait éviter.

L'utilitaire `horizon` prend donc la largeur au plus grand de deux termes — la
part de largeur, ou la même part convertie en hauteur. Un `max()` et non une
requête média : le seuil n'est pas une largeur, c'est le **rapport** de la
fenêtre, et il bascule tout seul. Une fenêtre en paysage garde exactement la
composition d'avant.

Trois choses à ne pas refaire :

- **Le coefficient est 0,904, pas la parité géométrique (1,067).** À parité, la
  montagne occupe la même part de hauteur que sur un ordinateur — 87 % — et il
  ne reste plus de fond au-dessus de sa crête. Comme le massif est aubergine
  sur une nuit d'aubergine, l'écran devient une masse unie : on ne voit plus une
  montagne, on voit une couleur. Ce qui fait la montagne n'est pas sa masse,
  c'est **son bord**, et un bord a besoin de ciel. Chiffre trouvé en regardant
  trois tailles côte à côte au simulateur ; le calcul donnait la bonne géométrie
  et la mauvaise image.
- **`horizon` est séparé de `massif`, et il le faut.** `massif` sert aussi de
  petit signe de quelques pixels dans un sommaire ou une carte, où c'est un
  `w-7` qui commande. Une largeur dans `massif` et une classe `w-*` sur le même
  élément, c'est le piège de `Bloc` rejoué — à spécificité égale, c'est l'ordre
  de la feuille qui tranche.
- **La règle vit en CSS, pas en classe Tailwind.** Elle porte deux `width` de
  suite : la seconde écrase la première là où `max()` est compris, la première
  tient partout ailleurs. Une classe ne porte qu'une déclaration, donc pas de
  repli — et sans repli la montagne ne serait pas *approximative*, elle serait
  **absente**. Une largeur nulle ne casse rien : la page s'affiche, se lit, et
  le décor manque sans que rien ne le dise.

Ce qui frappe en arrivant sur un site bien fait, c'est un premier écran qui est
une seule chose et qui le remplit. Le premier essai posait l'en-tête en bande
au-dessus de l'ouverture : on voyait alors deux objets — un bandeau, puis un
écran — et l'effet tombait.

**`Hero` contient l'en-tête.** La marque et la navigation flottent dans le lieu
au lieu de le surmonter — d'où le `z-20` et l'absence de fond.

Un premier montage remontait l'ouverture *sous* l'en-tête, d'une marge négative
égale à un jeton `--hauteur-entete`. **Ça ne pouvait pas tenir** : sur un
téléphone, la navigation passe sur plusieurs lignes et l'en-tête devient deux
fois plus haut que le nombre inscrit. La bande réapparaissait, et le contenu
débordait sous la ligne de flottaison. Un nombre magique qui décrit la
géométrie d'un autre élément est toujours faux quelque part.

Les pages sans ouverture — les légales, l'erreur — posent leur en-tête
elles-mêmes. Il n'y en a jamais deux : vérifié, une balise `<header>` par page.

La navigation se resserre en dessous du seuil : à 16 px avec un interlettrage
de 0,16 em, ses trois entrées passaient sur trois lignes sur un téléphone. Elle
en porte **cinq** depuis que la liseuse existe — « Lire » et « Lexique » en
tête, le corpus avant le discours sur le corpus — et tient sur deux lignes.
Le seuil n'est pas le nombre d'entrées mais la hauteur qu'elles prennent :
à vérifier au simulateur à chaque ajout, jamais à l'œil sur un grand écran.

### Deux classes Tailwind sur la même propriété : c'est la feuille qui tranche

`Bloc` portait `max-w-mesure` en dur **plus** `max-w-large` en conditionnel. Les
deux se retrouvaient sur l'élément, à spécificité égale — et à spécificité
égale, c'est l'ordre de la **feuille de style** qui décide, jamais celui de
l'attribut. Tailwind range `.max-w-mesure` après `.max-w-large`.

Le prop `large` ne faisait donc **rien**, nulle part, depuis le premier jour. La
comparaison de l'accueil — la pièce qui porte tout le site — se composait sur
38 rem au lieu de 52 : deux colonnes de 185 et 343 px, où le texte se césurait à
chaque ligne (« com-mença », « exis-tence »). Corrigé, elles font 263 et 489 px,
et la césure disparaît sans qu'on ait touché à la typographie.

Un défaut de ce genre est invisible : la page ne casse pas, elle est seulement
étroite, et rien ne dit qu'elle devrait l'être moins. **La règle** : deux
valeurs d'une même propriété doivent être exclusives dans le balisage, pas
seulement dans l'intention.

```rust
class="mx-auto w-full px-6"           // rien qui touche à max-width
class=("max-w-mesure", !large)
class=("max-w-large", large)
```

Le même piège dormait dans `blocs.rs` (`px-4` et `ps-5`) : il marchait, mais par
l'ordre de la feuille, donc jusqu'au jour où Tailwind rangerait autrement.

### Les liens de prose n'étaient pas soulignés — `Lien`, le 15 août 2026

La feuille porte une règle `a` qui décide **tout** du soulignement : sa couleur
(l'or à 55 %), son décalage, son épaisseur, et son passage à l'or plein au
survol. Son commentaire dit même pourquoi il s'épaissit au lieu d'apparaître —
« un lien déjà souligné ne saute pas, il se confirme ».

Le trait n'existait pas. Le **preflight de Tailwind** pose
`text-decoration: inherit` sur les ancres, ce qui écrase le soulignement du
navigateur — et une couleur de décoration ne dessine rien quand il n'y a pas de
décoration. Toute la prose du site pointait donc vers des liens que rien ne
distinguait d'une phrase : dix-huit sur quatre pages, dont l'adresse de contact
des pages légales et le renvoi vers le corpus.

Encore un défaut qui ne casse rien. La page s'affiche, le lien fonctionne pour
qui le trouve, et personne ne le trouve. Repéré à l'œil, pas par un test — comme
l'échelle qui s'inversait sous 1024 px.

**La correction est un composant, pas une règle globale.** Rendre le trait à
toutes les ancres soulignerait aussi les intraduisibles — chaque mot d'or du
corpus mène à sa fiche, et un chapitre entier se retrouverait souligné mot après
mot. Et les unités du sommaire, les cartes, le fil d'Ariane : autant de liens
qui disent déjà ce qu'ils sont par leur forme.

`design/lien.rs` ne nomme donc qu'un cas, le seul que rien d'autre ne distingue :
le lien **noyé dans une phrase**. Sa classe se réduit à `underline`, tout le
reste étant déjà dans la feuille. Il trie aussi les destinations — un chemin du
site passe par le routeur, une ancre reste une ancre, une adresse extérieure
prend `noopener` — ce que chaque `<a>` écrit à la main faisait ou oubliait
séparément.

### Un écran par bloc

Chaque `Bloc` occupe au moins la hauteur de la fenêtre, contenu centré. Sans
ça, les fonds clairs et sombres épousaient la longueur des textes et se
lisaient comme des rayures posées au hasard.

`min-h-dvh`, et les deux mots comptent :

- **minimale** et non fixe — la comparaison et les pages légales dépassent un
  écran, une hauteur fixe les couperait ;
- **`dvh`** et non `vh` — sur un téléphone, `vh` compte la fenêtre sans la
  barre d'adresse, qui se rétracte au défilement : chaque bloc sauterait de
  quelques dizaines de pixels au premier geste.

L'ouverture, elle, occupe l'écran **moins l'en-tête** (`--hauteur-entete`) :
sinon le premier écran montrerait la marque, puis le haut d'un hero d'un écran
entier, et la phrase tomberait sous la ligne de flottaison.

### « Ancienne mais moderne » — où ça se joue

L'ancien donne la **structure**, le moderne donne la **retenue**. Chaque fois
qu'un signe ancien est employé, il l'est sans ornementation : c'est ce contraste
qui empêche la page de virer à l'antiquaire.

| le signe, ancien | l'exécution, moderne |
|---|---|
| chiffres romains sur les sections (`TitreDeSection`) | un chiffre, un filet court, beaucoup d'air — ni cartouche ni enluminure |
| lettrine sur trois lignes (`lettrine`) | une lettre d'or **dans la fonte du corps, en demi-gras**, sans fond ni cadre |
| chiffres elzéviriens dans le texte | et chiffres alignés de chasse fixe dans les tableaux — une colonne n'est pas une phrase |
| ponctuation suspendue | `hanging-punctuation`, que le navigateur fait seul |
| portrait en arche, comme une gravure | un filet d'or d'un pixel, une surface unie, un recadrage net |

Deux pièges rencontrés, à ne pas refaire :

- `::first-letter` **embarque la ponctuation qui précède**. Un paragraphe qui
  commence par un guillemet met donc le guillemet dans la lettrine — et la
  ponctuation suspendue le jette dans la marge par-dessus. Les paragraphes à
  lettrine commencent par une lettre.
- Un filigrane de montagne trop grand et rogné par son cadre ne se lit plus
  comme une montagne : c'est du bruit. Il n'en reste qu'un, dans le `Hero`, à
  6 % et débordant par le haut de sorte qu'on lise une crête.

### Les trois niveaux du texte — le cœur du projet

Si le site affiche du corpus, il doit les rendre **distincts**. C'est la
raison d'être de tout le pipeline (voir `ONTBibleApp/README.md`) :

| dans le `.md` | rôle | rendu |
|---|---|---|
| texte nu | niveau 1 — le corps | encre |
| `**mot**` | intraduisible | **or**, cliquable vers sa fiche |
| `==mot==` | accentuation **et tout nom propre** | **`#862742`**, semi-gras, **inerte** |
| `*[glose]*` | niveau 2 | plus petit, encre atténuée |
| `(*translit* / hébreu)` | niveau 3 | italique + Ezra SIL, isolation bidi FSI/PDI |

L'or **promet** une fiche et la tient. Le bordeaux clair marque sans rien
promettre. Ne pas les confondre.

**L'accentuation porte les noms propres depuis le 19 août 2026.** Le vault
balise tout nom propre en `==…==`, à chacune de ses occurrences, gloses
comprises (§2.5 bis du vault, et
`ONTBibleTranslation/scripts/marquer-les-noms-propres.py`, idempotent).

**Le site n'a rien eu à changer**, et c'est ce qui a fait retenir `==` plutôt
qu'une quatrième marque : le pipeline le produit déjà en `Accentuation`, le site
le rend déjà, l'app aussi. Une couleur de plus aurait demandé un type de nœud,
une teinte dans la rampe, un rendu Swift et un rendu Rust — quatre endroits à
tenir d'accord pour dire ce que la marque existante disait.

`Shem` et `Adam` restent nus : tantôt noms propres, tantôt intraduisibles, et
seule une lecture verset par verset tranche. Ils attendent l'auteur.

### La prose du site porte les mêmes marques — `Terme` et `Nom`

**Corrigé le 19 août 2026, et le défaut est le §8 bis rejoué à l'identique.**

Le vault venait d'être balisé et « Yerushalayim » s'affichait toujours en encre
ordinaire sur `/fr/le-pourquoi`, c'est-à-dire sur la page qui explique pourquoi
on le laisse en hébreu. Les intraduisibles y étaient en `<b>` : du gras, pas de
l'or.

La raison est mécanique. Le corpus porte ses marques dans le `.md`, et
`verset.rs` les rend. **La prose du site est écrite en littéraux Rust et ne
traverse aucun de ces mécanismes** — exactement comme `composer` ne voyait que
`Noeud::Texte` et laissait quarante ponctuations doubles se couper à la ligne.

D'où `design/marques.rs`, et deux composants qui **citent** les classes de
`verset.rs` au lieu de les redéfinir :

| | |
|---|---|
| `<Terme lemme="bara">` | l'intraduisible — or, et un lien vers sa fiche |
| `<Terme>` | l'intraduisible sans entrée au glossaire — or, sans lien |
| `<Nom>` | le nom propre hébreu — accentué, inerte |

**Les noms non hébreux restent en encre.** Platon, Jérôme, Alexandre, Ptolémée.
La marque répond à une difficulté de lecture — un lecteur français ne reconnaît
ni Mitsrayim comme un lieu ni Yason comme une personne — et non à une catégorie
grammaticale.

**Un test tient la promesse de l'or.** `chaque_lemme_cite_par_une_page_a_sa_fiche`
relit les pages telles qu'elles sont écrites et vérifie que chaque `lemme=` mène
à une fiche réelle. Sans lui, un lemme mal orthographié donne un mot d'or qui
mène à un 404, et personne ne clique sur les mots d'or d'un site pour vérifier.

**La règle pour toute page écrite désormais** : un intraduisible passe par
`Terme`, un nom propre hébreu par `Nom`. Jamais `<b>`, jamais `<i>`.

**Et un prop de type texte ferme la porte à cette règle.** `Jalon` prenait un
`titre: String` : « La déportation à Bavel » restait en encre pendant que le
même nom était accentué trois lignes plus bas, et rien dans la signature ne
disait pourquoi. Le titre est un **slot** depuis. La question à se poser en
écrivant un composant : *ce texte peut-il contenir un nom propre ou un
intraduisible ?* Si oui, il lui faut des enfants, pas une chaîne.

## 6. Les ressources

Dans `public/images/` — et pas dans un `assets/` séparé : `public/` est le
dossier que `cargo-leptos` recopie tel quel vers la racine du site, donc une
image y est à la fois la source et le livrable. Un second dossier obligerait à
synchroniser les deux, et l'un des deux finirait périmé.

| fichier | usage |
|---|---|
| `logomark.svg` | la montagne seule — **favicon**, et signe de section |
| `wordmark.svg` | « La Bible ONT » et מקרא הקדם |
| `combination-mark.svg` | les deux, séparés par un filet |
| `montagne-512.png` | repli de favicon, pour les navigateurs sans SVG |
| `portrait-640.webp`, `portrait-1024.webp` | Gloire Bikouta, détouré depuis le brut |
| `apercu.png` | l'aperçu des messageries, 1200 × 630 — composé, voir ci-dessous |
| `wordmark-avec-r.svg`, `combination-mark-avec-r.svg` | les originaux **avec le ®**, gardés pour le jour de l'enregistrement |
| `touch-icon.png` | l'icône d'écran d'accueil iOS, opaque |
| `icone-192.png`, `icone-512.png` | les icônes que réclame le manifeste Android |
| `icone-masquable-512.png` | la même, montagne à 50 % — voir ci-dessous |
| `app-store-fr.svg` | le badge officiel d'Apple, en français et en blanc |
| `qr-app.svg` | le QR vers la fiche — `scripts/qr-app.py` |
| `qr-beta.svg` | le QR vers la bêta TestFlight — même script, seconde cible |
| `app-lecture.webp` | une capture de l'app, prise dans `ONTBibleApp/app/Captures/` |

Les SVG sortent d'Affinity et passent par `scripts/normaliser-svg.py`, **puis
par `scripts/retirer-le-r.py`** — tous deux idempotents, à relancer après chaque
nouvel export, sans réfléchir. Le second retire le ® tant que la marque n'est
pas enregistrée (§9), et il le trouve par la géométrie plutôt que par un numéro
de sous-tracé, qui changerait au prochain export : c'est le plus petit groupe de
contours, pris depuis la droite, qui ne chevauche plus rien — les filets mis à
part, puisque celui du combination mark traverse toute la largeur. Il pose la
`viewBox` que l'export omet — sans elle un vecteur ne se met pas à l'échelle,
ce qui lui retire sa raison d'être — retire la taille en pixels pour que la CSS
décide, et remplace la couleur en dur par `currentColor`, plus l'or de la
marque en attribut de présentation : une valeur par défaut qu'une règle CSS
écrase, donc la montagne suit le thème sombre tout en restant dorée quand le
fichier est ouvert seul.

L'or exporté par Affinity vaut `#CFBD7A`, pas `#CDBE83` — un décalage de profil
colorimétrique. C'est le second qui fait foi : il est relevé au pixel sur le
rendu de la marque.

`scripts/images-sociales.py` compose l'aperçu et l'icône **depuis les jetons du
site** plutôt qu'à la main : une image d'aperçu dessinée à part trahit le jour
où la marque bouge. Deux raisons de les avoir faites :

- l'aperçu servait la montagne seule en 512 × 512, un carré dans un cadre
  paysage — la plupart des messageries le rognent ou l'entourent de blanc ;
- iOS ne gère pas la transparence d'une icône d'écran d'accueil : il la remplit
  de noir. Il faut un fond d'aubergine opaque.

Le script rastérise les SVG par QuickLook, qui rend sur **fond blanc opaque**.
La transparence est reconstruite par l'arithmétique — le tracé n'a qu'une
couleur, donc α = (255 − L) / (255 − L_or). Un détourage naïf récupérerait le
carré entier, ce qu'un premier essai a fait.

Le portrait est détouré **depuis le fichier brut** — `~/Downloads/IMG_3655.DNG`,
5348 × 7132 — par `scripts/portrait.py`. Ce fichier n'est pas dans le dépôt :
gardez-le, c'est la seule source. `Doneground/CV/done/photo CV/export/pro.png`
est un ancien détourage sur fond blanc, désormais inutile.

Le script mesure au lieu de supposer. Le mur n'est pas uniforme — 202 de
luminance à hauteur de tête, 142 à hauteur d'épaule — donc il est **modélisé**
ligne par ligne depuis les deux marges. Les seuils viennent de mesures : le
résidu du modèle sur le mur plafonne à 39, l'écart sur le visage commence à
113 ; on prend 42 et 95, et les mèches vivent entre les deux.

Et l'opacité se calcule **en cherchant le fond, pas le sujet**. Seuiller sur
« ressemble au sujet » perce un trou dans la chemise blanche là où un pli a la
valeur du mur. Le mur, lui, est connexe au bord de l'image — ce qu'aucune
partie du sujet n'est. On propage donc depuis les bords, et tout ce qui n'est
pas atteint appartient au sujet.

Le cadrage s'arrête au buste : plus bas, l'ombre creuse sous l'épaule gauche se
lit comme une déchirure sur fond sombre. Elle est dans la photographie, pas
dans le détourage.

Sortie en **WebP à qualité 85** : 152 Ko contre 1 665 en PNG, onze fois moins,
sans différence visible et en gardant l'alpha. Pas de repli PNG — tous les
navigateurs lisent le WebP depuis 2020, et un repli qu'on ne teste jamais est
un fichier mort.

La montagne existe aussi en catalogue d'assets 1×/2×/3× dans
`ONTBibleApp/app/Packages/ONTDesignSystem/Sources/ONTDesignSystem/Resources/`.
Lui **demander un export SVG** : il l'a proposé, c'est le bon original pour un
usage en grand sur le web.

## 7. Les pages, et où trouver la matière

Le vault est le dépôt voisin : `../ONTBibleTranslation/`.

| page | contenu | source |
|---|---|---|
| **Accueil** | le principe en une phrase — *le cosmos hébreu n'est pas une usine, c'est un Temple* — et le verset du jour | `CLAUDE.md` §1 |
| **Le pourquoi** | l'ontologie fonctionnelle ; pourquoi *bara* ne veut pas dire fabriquer ; les trois niveaux montrés sur un vrai verset | `CLAUDE.md` §1, §2.1 |
| **Ce que l'ONT n'est pas** | ses cinq lignes, telles quelles — la page la plus forte, la seule qui prend un risque | `CLAUDE.md` §10 |
| **L'auteur** | l'origine, la vision, le rapport de travail avec Claude — qu'il assume | `context/auteur.md` + sa relecture |
| **L'app** | la capture, le badge App Store, le QR — et Android dit franchement absent | `ONTBibleApp/app/Captures/` |
| **Lire** | les passages partagés | `ONTBibleApp/dist/` |
| **Confidentialité / Conditions** | à rédiger — comptes, synchronisation, Sentry, RGPD | — |

**Le verset du jour est fait, et l'accord avec l'app est prouvé.**

C'est une *fonction de la date*, pas un tirage : l'app, le widget et la
notification tombent sur le même verset le même jour sans se parler. Le portage
vit dans `domaine/verset_du_jour.rs`, le vivier est embarqué à la compilation
depuis `../ONTBibleApp/dist/daily.json` (251 versets) — **jamais copié**, sinon
la règle éditoriale du pipeline et celle du site divergeraient.

Deux pièges découverts en le faisant, et tous deux sont maintenant tenus par
des témoins relevés en **exécutant le Swift** :

1. **La permutation.** Un pas fixe premier avec la taille du vivier, valant
   ~0,618 × celle-ci. Il garantit qu'aucun verset ne revient avant que tous
   soient passés — un tirage donnerait un doublon dans le mois avec quatre
   chances sur cinq.

2. **Le décalage d'un jour.** L'app fait `startOfDay` (minuit **local**) puis
   divise cet horodatage comme s'il était UTC. Pour tout fuseau à l'est de
   Greenwich, le numéro de jour vaut donc *la date civile moins un*. Le verset
   change bien à minuit chez le lecteur — seul l'entier est décalé — mais comme
   le choix est une permutation de cet entier, un jour d'écart donne **un autre
   verset**. `infrastructure/horloge.rs` reproduit le calcul de l'app ; le
   corriger ferait diverger le site du téléphone du même lecteur.

   Le premier témoin employait un calendrier en UTC : il passait, et le site
   annonçait quand même un autre verset. C'est le fuseau de l'édition qu'il
   fallait éprouver.

## 7 bis. Voir le site

### Deux `cargo` sur cette machine — **réglé le 10 décembre 2026**, et le témoin a disparu avec le défaut


**Mesuré le 10 décembre 2026**, après une construction qui a échoué en
accusant une cible installée ailleurs.

```text
/opt/homebrew/bin/cargo              rust autonome de Homebrew — pas de wasm32
/opt/homebrew/opt/rustup/bin/cargo   rustup — wasm32 présent
~/.cargo/bin/                        seulement les sous-commandes : cargo-leptos,
                                     cargo-audit, cargo-make… et **pas** `cargo`
```

Le premier **masque** le second. `cargo leptos watch` échoue alors sur
`can't find crate for core`, avec un conseil qui envoie dans le mur :
*« consider downloading the target with rustup target add
wasm32-unknown-unknown »* — elle **est** installée, mais pour l'autre chaîne.

> ==Un message d'erreur décrit l'état de l'outil qui parle, pas celui de la
> machine.== C'est la famille du « Adresse de sitemap incorrecte » de Google
> (§8 septies) et du « Impossible de trouver le jeton » : juste sur ce qu'il
> voit, trompeur sur la cause.

**Ce n'est plus vrai.** L'auteur a demandé `brew uninstall rust` dans la
matinée, après qu'une session eut retiré `depends_on "rust"` de `pommier` et
isolé la chaîne de `vm`. Mesuré après coup :

```text
/opt/homebrew/bin/cargo     n'existe plus
command -v cargo            /opt/homebrew/opt/rustup/bin/cargo
rustc --print target-list   porte wasm32-unknown-unknown
```

Le geste de contournement — `export PATH="/opt/homebrew/opt/rustup/bin:$PATH"`
— n'est donc **plus nécessaire**. Il reste sans danger, et il reste juste sur
une machine neuve où Homebrew aurait les deux.

**Si la panne revient**, c'est qu'un `brew install rust` a eu lieu : le
diagnostic est `command -v cargo`, et la réponse attendue est le chemin sous
`rustup`. ==Ne pas demander à `rustup target list --installed` : il répond
« la cible est là » pour une chaîne dont le binaire n'est pas celui qui
compilera.== La session iOS a eu exactement le même premier remède faux, à la
même heure, sur `aarch64-unknown-linux-gnu` — *vérifier la cible n'est pas
vérifier l'effet.*

> ==Un remède appliqué efface le témoin en même temps que le défaut.== Cette
> section a été écrite vraie et rendue fausse dans l'heure. Elle est gardée
> parce que la *leçon* survit au défaut : c'est la règle du §8 quater sur le
> relevé périmé, prise par l'autre bout — un paragraphe périmé dans un document
> de reprise ne se lit pas comme périmé, il se lit comme une mesure.

**Et `~/.cargo/bin/cargo` n'existe pas.** Une session a écrit
`~/.cargo/bin/cargo check --features hydrate --target wasm32-unknown-unknown`
pour contourner Homebrew, filtré la sortie sur `^error`, et lu « aucune
erreur ». Le shell avait répondu `zsh: no such file or directory` — qui ne
commence pas par `error`.

> ==Un filtre qui ne connaît qu'une forme d'échec lit le silence comme un
> succès.== C'est le motif de `veiller.yml` (§8 terdecies) appliqué à une
> ligne de commande : la garde ne pouvait pas rougir, donc elle n'a rien dit.

### Le contrôle wasm se borne au `--lib`

`cargo check --features hydrate --target wasm32-unknown-unknown` **échoue
toujours**, et pas pour une bonne raison : il construit aussi le binaire, où
`main.rs` emploie `axum`, qui n'est pas dans l'arbre de `hydrate`. Deux
erreurs `unresolved module axum` qui ne disent rien du wasm.

C'est `--lib` qu'il faut — ce que `cargo leptos` fait de lui-même :

```bash
cargo check --lib --features hydrate --target wasm32-unknown-unknown
```

**Et ce contrôle n'est pas optionnel.** `cargo check --features ssr` ne
regarde pas les blocs `cfg(feature = "hydrate")`, c'est-à-dire tout le code
des gestes du navigateur. Un fichier peut passer les 244 épreuves et ne pas
compiler du côté qui s'exécute chez le lecteur.


Trois outils, et ils ne servent pas à la même chose.

`scripts/apercu.py` rend une page avec QuickLook, qui embarque WebKit. Il suffit
à juger une composition sur grand écran.

`scripts/verifier-composition.py` lit les douze gabarits **rendus** et échoue
s'il trouve une ponctuation double qui peut tomber à la ligne. À lancer après
toute page écrite — voir §8 bis.

**Avant toute vérification visuelle : `./scripts/dev-sync-empreintes.sh`.** En
mode `watch`, cargo-leptos régénère `target/site/pkg/ontbible.{css,js,wasm}`
mais **pas** les copies empreintées — et c'est celles-là que le serveur écrit
dans le HTML, puisqu'il démarre avec `target/debug/hash.txt`. La page servie
porte donc les assets du dernier **redémarrage complet**, pas ceux du dernier
enregistrement. On corrige un jeton, on recharge, rien ne bouge, et l'on croit
que la correction est fausse. Une heure a été perdue là-dessus, à débattre d'un
rendu qui n'était pas celui du code.

`scripts/sim.sh` ouvre une page dans le **simulateur iOS** et en capture
l'écran. C'est la seule vérification qui vaille pour tout ce qui dépend de la
largeur : QuickLook rend à une fenêtre fixe puis réduit l'image, donc les
requêtes média y voient toujours un grand écran. Toutes les vérifications
« mobile » faites avec lui étaient sans valeur, et une bande qui réapparaissait
sur téléphone est passée à travers.

    ./scripts/sim.sh /fr/l-auteur

Le simulateur partage le réseau de l'hôte : `127.0.0.1:3000` lui répond. Le
script prend l'appareil nommé « Web » s'il existe — les autres portent l'app
ONT, et y ouvrir Safari les sortirait de leur état.

**La limite des masques est levée.** QuickLook refuse un masque CSS qui pointe
un SVG **par son chemin** — le signe de section et les massifs arrivaient en
blancs, et l'on avait pris ça pour une limite de l'outil. C'en était une du
chemin, pas du masque : le même fichier **en `data:`** est rendu. `apercu.py`
l'embarque donc dans sa feuille d'aperçu, et une ouverture se juge enfin sur
grand écran plutôt qu'au seul simulateur, qui ne montre qu'un téléphone.

La feuille du site, elle, garde son chemin : un SVG recopié en base64 dans la
CSS de production la gonflerait et l'empêcherait d'être mise en cache à part.

**Et cette levée ne tenait qu'à un fil. Corrigé le 15 août 2026.** `apercu.py`
prenait la **première** feuille du dossier par ordre alphabétique. Tant qu'il
n'y en a qu'une, ça marche — mais il y en a deux dès qu'on a lancé
`dev-sync-empreintes.sh` : `ontbible.css` et sa copie empreintée. L'ordre
désignait la première, la page référence la seconde, et le remplacement ne
trouvait plus rien à remplacer. L'aperçu chargeait alors la **vraie** feuille,
dont les masques pointent `/images/…` en absolu — que QuickLook ne résout pas
depuis un fichier. Les masques revenaient en blancs, c'est-à-dire exactement le
défaut que ce script existe pour éviter.

Il a fait croire que la montagne avait disparu du creux du QR. Elle n'avait
jamais bougé. On va la chercher dans le code, on ne la trouve pas, et le seul
endroit où elle manque est l'outil censé la montrer.

La feuille se lit donc dans le **HTML servi**. Et deux garde-fous, parce qu'un
aperçu faux coûte plus qu'un aperçu absent :

- si la feuille référencée manque du dossier, le script refuse et renvoie à
  `dev-sync-empreintes.sh` ;
- si elle **diffère** de `ontbible.css`, il refuse aussi — c'est le piège du
  début de ce §7 bis, `watch` ayant régénéré l'une sans l'autre. Sans ce
  témoin, l'aperçu montre le style du dernier redémarrage complet et l'on
  débat d'un rendu qui n'est pas celui du code.

### Construire en deux temps **en développement** tue l'hydratation

**Trouvé le 21 septembre 2026, et c'est l'auteur qui l'a vu** — « je suis sur le
serveur local et quand je tape sur les liens y a pas de redirection, c'est
normal ? » Non.

```text
A hydration error occurred while trying to hydrate an element
defined at src/interface/app.rs — the framework expected a marker
node, but found this instead: [object HTMLElement]
panicked at tachys-0.2.18/src/hydration.rs:216
RuntimeError: Unreachable code should not be executed
              (evaluating 'wasm.hydrate()')
```

Le WASM meurt au démarrage. **La page s'affiche quand même** — c'est le rendu du
serveur, et il est juste — mais plus rien n'est vivant : le routeur ne prend
aucun lien, les réglages ne commutent rien, la feuille « aA » n'apparaît pas.

La cause est la **façon de lancer**, pas le code :

```
✗  cargo leptos build --frontend-only     puis, à la main,
   cargo build --features ssr --bin ontbible
   ./target/debug/ontbible

✓  cargo leptos watch        ou  cargo leptos serve
```

Les deux moitiés doivent être construites **ensemble**. Séparées, le serveur et
le WASM ne s'accordent plus sur les marqueurs d'hydratation, et le second refuse
l'arbre du premier.

**Le deux-temps n'est pas une erreur en soi** : `scripts/deployer.sh` le fait
délibérément, parce que le linker d'Apple ne sait pas lier ce binaire (§8
quater). Mais là le serveur est **croisé-compilé d'un coup** pour Linux, depuis
la même source, par `cargo lambda`. Ce n'est pas le même geste.

#### Ce que ça a coûté, et pourquoi c'est la même leçon que trois autres

Le serveur fautif tenait le port 3000. **L'auteur travaillait dessus sans le
savoir** : il a cliqué, rien n'a répondu, et il a cru que son site était cassé.

Et le diagnostic a d'abord accusé le mauvais coupable — la fusion du jour, parce
qu'elle était récente et qu'elle touchait `app.rs`. **Les deux changements ont
été retirés un par un, et l'erreur a persisté.** C'est ce retrait qui a innocenté
la fusion ; sans lui, on aurait « corrigé » du code sain.

> ==Une panne qui apparaît juste après un changement n'est pas une panne
> causée par ce changement. Retirer le suspect est plus court que de
> raisonner sur lui.==

Et la famille est celle des trois autres pièges de ce §7 bis : **ce qui est
servi n'est pas ce qui est compilé.** Les empreintes qui ne changent pas, la
feuille que le navigateur garde, l'aperçu qui charge la mauvaise feuille — et
maintenant un WASM qui ne correspond pas à son serveur. À chaque fois on mesure
un artefact en croyant mesurer le produit.

#### Le symptôme à reconnaître

La page est belle, le texte est là, un moteur l'indexerait — **et rien ne
répond au doigt**. Ne pas chercher dans le composant : vérifier d'abord la
console du navigateur, où l'erreur est explicite, et relancer par
`cargo leptos watch` avant toute autre chose.

### Et le navigateur gardait quand même l'ancienne feuille

**Corrigé le 16 août 2026**, et c'est le troisième piège de cette section — le
plus coûteux, parce qu'il fait mesurer faux au lieu de ne rien montrer.

`dev-sync-empreintes.sh` recopie bien la feuille fraîche sur son nom empreinté.
Mais le **nom ne change pas** : `hash.txt` n'est recalculé qu'à une
construction complète. Le serveur ne posait alors aucune politique sur `/pkg/`,
donc Safari appliquait son cache heuristique — et resservait sa copie sans même
revalider.

La page capturée au simulateur portait le style d'il y a une heure. On mesure
un décalage de vingt-quatre points, on cherche la cause dans la règle qu'on
vient d'écrire, on la réécrit trois fois, on va jusqu'à retirer la
transformation pour voir — et la règle n'était jamais arrivée. C'était l'ancien
grossissement de caméra, `1 + o × 0,16`, qui donne exactement ce décalage.

C'est le §8 ter à l'envers : les empreintes protègent la production parce que
le nom change avec le contenu, et en développement il ne change pas.

Le serveur déclare donc **`no-store` sur tout** quand il est compilé en debug
(`main.rs::sans_cache`). `no-store` et non `no-cache` : on ne veut pas d'une
révalidation, on veut qu'il n'y ait rien à révalider — un `304` sur une feuille
dont le nom n'a pas bougé rendrait exactement l'ancienne. La production n'est
pas touchée : CloudFront envoie `/pkg/` au seau, jamais à la Lambda.

**Le symptôme à reconnaître** : une correction de style qui « ne fait rien » au
simulateur alors que `target/site/pkg/ontbible.css` la contient. Vérifier
d'abord `curl -sI …/pkg/ontbible.<empreinte>.css`, pas la règle.

## 8. Où en est le site

**Fait** — squelette Leptos SSR, couches, design system, verset du jour accordé
à l'app, vecteurs de la marque normalisés, métadonnées complètes (canonique,
hreflang, Open Graph, JSON-LD), **et la liseuse complète** (voir §8 bis).

```
/            → 307 vers /fr        (temporaire : « / » choisira la langue un jour)
/fr                                la page d'accueil — voir ci-dessous
/fr/why                            l'essai de fond
/fr/app                            installer l'application
/fr/what-ont-is-not                les cinq lignes du §10 du vault
/fr/privacy  /fr/terms             vérifiées dans le code de l'app, pas recopiées
/fr/support  /fr/accessibility
/fr/{arbre}/bible                  le sommaire — {arbre} = reader (l'édition) ou webapp
/fr/{arbre}/bible/{livre}/{unité}?v=1-3   un passage
/fr/{arbre}/search?q=ruach&ou=partout     la recherche — texte, gloses, hébreu
/fr/{arbre}/lexicon/{lemme}        la fiche — définition **et** occurrences
/fr/{arbre}/account                le compte
/admin                             le registre des droits, hors des arbres
/fr/lire/{livre}/{unité}?v=1-3     308 — la forme des liens partagés depuis l'app
/.well-known/apple-app-site-association   application/json, aucune redirection
/manifest.webmanifest              ce qui rend le site installable sur Android
/llms.txt                          le cadre de lecture, posé avant toute page
/sitemap.xml                       calculé, jamais écrit
```

**Les adresses sont en anglais depuis le 10 décembre 2026**, sur décision de
l'auteur : une adresse est du code. Le préfixe porte la langue de l'interface,
les mots qui suivent sont les mêmes sous `/fr/` et sous `/en/`. Toute adresse
française servie avant — `/fr/liseuse/…`, `/fr/le-pourquoi`, `/fr/lexique/…` —
mène à sa forme anglaise en **un seul** 308, et ce pour toujours. La table est
`domaine::chemins::MOTS_FRANCAIS` ; les noms du corpus (livres, unités, lemmes,
`qahal`, `chuqqot`) ne s'y trouvent pas et ne se traduisent pas.

Restent en français, en attente : les trois routes OAuth `/fr/compte/{aller,
retour,partir}` — l'adresse de retour est déclarée chez Google et GitHub.

**L'association d'app n'a rien à suivre** : depuis le 9 décembre 2026 elle ne
réclame aucun chemin (`association::CHEMINS` est vide) — la page se charge
toujours, et c'est elle qui propose d'ouvrir l'app. Ce que l'app reçoit vraiment
est l'`app-argument` de la bannière : `/fr/lire/…` sur un passage, que toutes
les versions lisent, et l'adresse canonique ailleurs — `/fr/reader/…`, que le
`Router` de l'app apprend dans une version à venir. D'ici là, une app installée
ouverte depuis la page d'un livre arrive sur son accueil, pas sur le livre.

### L'accueil montre, il n'annonce pas

La première version était un sommaire : trois liens vers trois pages maigres.
Un sommaire demande au lecteur de choisir avant de savoir de quoi il s'agit —
et sur un projet dont personne n'a entendu parler, il repart.

L'ordre de la page est un argument, et il ne se réorganise pas au hasard :

1. **L'affirmation** — la montagne en grand, une phrase, deux chemins.
2. **La démonstration** — Bereshit 1:1 chez Louis Segond (1910, domaine
   public), puis la restitution avec ses trois niveaux. C'est la pièce qui
   porte tout le site : l'écart se voit avant d'être compris. Citer une
   traduction moderne serait une contrefaçon ; une traduction ancienne et
   respectée rend d'ailleurs l'écart plus parlant.
3. **La clé de lecture** — les trois niveaux, expliqués après avoir été vus.
4. **Le verset du jour**.
5. **L'état du chantier** — 3 livres sur 70, et les chiffres viennent du
   `manifest.json` du pipeline, figés par `build.rs`. Jamais recopiés : un site
   qui annonce trois livres quand le vault en a cinq ment sans que personne ne
   le remarque.
6. **Qui traduit**, en trois lignes, puis le lien vers la page.
7. **Pour aller plus loin.**

`Hero` ouvre, `Bloc` fait tout le reste — une seule primitive de mise en page,
pleine largeur avec la mesure rétablie à l'intérieur. Deux primitives finissent
toujours par diverger sur un espacement.

**Reste à faire** : le déploiement, puis la bascule des domaines dans l'ordre
du §4. Le site est complet côté fonctionnalités ; ce qui reste est au §9.

## 8 bis. La liseuse

**Décidé le 13 août 2026** : une vraie liseuse en ligne, et les brouillons
**montrés avec la mention**. Six unités sur trente-neuf sont en brouillon ; les
cacher donnerait un corpus plus petit qu'il n'est, et un lien partagé vers un
chapitre en cours tomberait sur un 404 — ce qui se lit comme « ce texte
n'existe pas » alors qu'il existe.

### Le texte est sur S3 depuis le 25 décembre 2026, les noms dans le programme

**Les trois paragraphes qui suivent disent l'état d'avant.** Le programme portait
tout, 8,6 Mo, et chaque livre l'alourdissait ; une Lambda s'arrête à 250 Mo.
Décidé par l'auteur : « autant anticiper plutôt que d'attendre de plus avoir le
choix ».

    build.rs ──► OUT_DIR/index.json    les noms, embarqués      ~60 Ko
             └─► target/shelves/       le texte, un morceau par unité et par fiche
                      └─► s3://…/shelves/   poussé avant le code, jamais effacé

- `infrastructure::shelves` lit un morceau à la demande et le garde en mémoire ;
  `ONT_SHELVES` choisit S3, son absence choisit `target/shelves/` (local, CI) ;
- un morceau porte l'empreinte de son contenu : le programme lit toujours le
  texte avec lequel il a été compilé, même après un retour en arrière ;
- **illisible n'est pas introuvable** : 503 et « réessayez », jamais 404 ;
- `ONT_SHELVES` et le droit de lecture sont posés par `infra/main.tf`, que la CI
  n'applique pas. `deployer.yml` refuse de livrer sans eux.

### Le corpus était embarqué, pas lu

`build.rs` liste `dist/books/` et écrit un `include_str!` par livre. Deux
raisons de ne pas lire le disque à l'exécution : `dist/` ne doit jamais être
dupliqué, et un binaire sans dossier de données à côté ne peut pas tomber
parce qu'un déploiement l'aurait oublié.

Chaque livre a son `OnceLock` : **analysé à la première visite**, pas au
démarrage. Trois livres pèsent 912 Ko ; soixante-dix en pèseront vingt méga, et
les analyser au démarrage se paierait sur le démarrage à froid de la Lambda.
Le plan (`corpus.json`, 16 Ko) et le lexique (74 Ko) sont analysés au
démarrage — toute page en a besoin. Les occurrences (472 Ko) attendent la
première fiche.

### Les types que le pipeline produit

Relevés, pas devinés — le premier relevé n'avait parcouru que les chapitres et
manquait quatre types qui ne vivent que dans les définitions du lexique :

| blocs | nœuds |
|---|---|
| `verses` `heading` `list` `para` `quote` `table` `rule` | `text` `term` `accentuation` `gloss` `em` `translit` `heb` `link` `break` |

`accentuation` porte des **enfants**, pas une chaîne : un `==…==` peut contenir un
intraduisible, et l'aplatir perdrait le lien vers sa fiche en silence.

Les DTO tolèrent un type inconnu et l'omettent, pour qu'un ajout au pipeline ne
casse pas une page entière. Ce qui rend cette tolérance acceptable est le test
`tout_le_corpus_s_analyse_sans_type_inconnu` : il parcourt tout le corpus et
échoue si un type y échappe. La bascule se voit à `cargo test`, jamais en
production.

**Trois pièges de forme**, tous découverts par des tests qui échouaient :
`reference` est nul sur une introduction (elle ne recouvre aucun verset) ;
`verse` est nul sur 319 des 2033 occurrences (celles qui vivent dans un titre
ou une note) ; `hebrew`, `rendering`, `forms` sont nuls sur plusieurs fiches.
Un `#[serde(default)]` ne suffit pas — il couvre la clé absente, pas la clé
nulle.

### La sérialisation traverse le domaine, et c'est un arbitrage

`api.rs` pose que ce qui voyage est un **transport**, pas un type du domaine.
La règle tient pour le verset du jour, qui est plat. Elle est **écartée** pour
l'arbre du corpus : le recopier ferait deux énumérations récursives à tenir
d'accord et **trois** endroits à modifier au prochain type de nœud. Un `Noeud`
n'a aucun invariant que la sérialisation pourrait violer.

### La composition française est faite au rendu

Le corpus porte **2124 espaces ordinaires** devant `;` `:` `!` `?` `»` et pas
une seule insécable — le vault écrit des mots, pas de la composition. Une
espace ordinaire est un point de coupure : le navigateur y renvoie la
ponctuation à la ligne suivante. C'est arrivé sur la première capture de la
liseuse.

`design/verset.rs::composer` pose une **fine insécable** (U+202F) devant
`; ! ? »` et après `«`, une **insécable pleine** (U+00A0) devant `:` — l'usage
de l'Imprimerie nationale. Au rendu et non dans le pipeline : le vault est la
source du texte, la composition est une affaire d'affichage, et la corriger ici
la corrige pour les livres qui n'existent pas encore.

Défaut voisin, corrigé dans `Verset::corps()` : une glose se pose **avant** la
ponctuation qui suit, donc la retirer laissait « habitant , et la face » — 561
cas. On referme devant `, . ) ] …`, jamais devant `: ; ! ? »`, qui en veulent
une.

### Deux leçons de forme, déjà vues ailleurs

- Le fil d'Ariane **sépare** : sa barre oblique n'a rien à faire après le
  dernier maillon (`last:hidden`). « Lire / Bereshit / » se lisait comme un fil
  coupé.
- Un `dir="rtl"` sur un **bloc** en aligne aussi le contenu à droite : le nom
  hébreu partait se coller au bord de l'écran, détaché du titre qu'il double.
  Un `span` en ligne garde l'ordre des caractères sans l'alignement.

### Les réglages de lecture

Portés de l'app, `ReadingSettingsSheet` — mêmes bascules, mêmes libellés, mêmes
notes. Un lecteur qui passe du téléphone au site doit retrouver les mêmes mots.

| section | bascule | défaut |
|---|---|---|
| Disposition | Versets à la suite | non |
| Niveaux du texte | Gloses | oui |
| Niveaux du texte | Translittération et hébreu | oui |

**Il n'y a pas de bascule pour les intraduisibles**, et l'app n'en a pas non
plus. Son moteur de rendu dit pourquoi : « une accentuation survit à
l'extinction des niveaux : il appartient au corps, pas à l'appareil critique ».
Un intraduisible n'est pas un commentaire ajouté au texte — c'est le texte,
qu'on a refusé de traduire. L'éteindre laisserait un trou, et la promesse de
l'or cesserait d'être tenue selon un réglage.

Ce que le site **n'emprunte pas** : taille du corps, interligne, fonte.

**Le thème, lui, est entré le 21 septembre 2026**, et ce paragraphe disait le
contraire. Il l'argumentait ainsi : « L'app a raison de les offrir — elle est un
lecteur, et un lecteur s'adapte à qui le tient. Le site est une **édition** : sa
nuit d'aubergine, son corps à 21 px et sa Literata sont des décisions, pas des
défauts qu'on propose de corriger. »

L'auteur a tranché autrement : « je veux que la webapp soit identique en tout
point à l'app iOS — icône, design system, DA, feature, tout. » Le thème est une
feature de la liseuse ; les quatre peaux sont là, avec les noms du menu de
l'app (§8 undecies).

**Ce que la décision d'avant garde de vrai est le défaut.** Le site ouvre sur
`mystique` là où l'app ouvre sur `parchemin` : l'édition a une peau, et le
lecteur peut en changer. Les deux autres réglages — le corps à 21 px, la
Literata — restent des décisions et n'ont pas de bascule.

**On retire les nœuds, on ne les masque pas.** Un `display: none` aurait laissé
« habitant , et la face » et des mots collés — le défaut déjà corrigé sur les
aperçus. `domaine/lecture.rs` retire, **fond** les fragments devenus voisins,
puis resserre les blancs. Les trois passes, dans cet ordre : sans la fusion, le
resserrage ne verrait rien, chaque espace étant seul dans son fragment et
parfaitement légitime.

Deux bugs trouvés par les tests en l'écrivant, et le second était grave :

- la fusion doit être **récursive** — un niveau 3 retiré dans une glose laisse
  deux fragments voisins *dans* la glose ;
- un fragment qui ne contient **qu'une espace** était vidé. C'est le fragment le
  plus courant du corpus, celui qui sépare un intraduisible de sa
  translittération : il collait les deux mots, et il le faisait même quand on
  n'éteignait rien.

`Verset::corps()` passe désormais par la même fonction : la règle
typographique n'existe **qu'une fois**.

**Et elle ne s'appliquait qu'à la moitié du site. Corrigé le 14 août 2026.**
`composer` ne voyait que `Noeud::Texte`, donc ce qui traverse l'arbre. Trois
familles de textes lui échappaient, et chacune se coupait à la ligne :

- la **prose du site**, écrite en littéraux Rust — 40 cas ;
- les littéraux **coupés en deux** par une continuation de ligne, qu'aucune
  recherche sur les sources ne rapproche : l'espace finit un littéral, la
  ponctuation commence le suivant ;
- les **chaînes nues du corpus** — le verset du jour, le rendu d'un
  intraduisible, l'extrait d'une occurrence. Vingt-trois coupures possibles sur
  la seule fiche d'`adam`.

`composer` est donc publique, et toute chaîne du corpus posée dans une page y
passe. La vérification, elle, se fait sur le **rendu** et pas sur les sources —
c'est la seule qui voie les trois familles à la fois :

    ./scripts/verifier-composition.py

**Le bouton flotte, la feuille monte.** Une première version posait le panneau
en haut du chapitre. Ça ne tenait pas : un chapitre fait jusqu'à quarante-six
versets, et l'on décide d'éteindre les gloses **au milieu** de la lecture. Un
réglage qu'il faut remonter chercher n'en est plus un. Le bouton « aA » reste
donc en bas, la feuille monte par-dessus le texte — comme celle de l'app.

Le retrait du bas ajoute `env(safe-area-inset-bottom)` : sans lui, le bouton se
pose sur la barre d'accueil d'un iPhone, où le geste de retour prend le clic en
premier.

**La feuille reste montée, elle n'est pas démontée.** C'est ce qui permet
d'animer la **fermeture** autant que l'ouverture : un `<Show>` arrache
l'élément du document, et rien ne peut plus transiter sur ce qui n'existe plus.
Une feuille qui monte doucement et disparaît d'un coup se remarque davantage
qu'une feuille jamais animée.

Le prix est qu'il faut la rendre inerte quand elle est fermée — `inert`, rendu
**absent** et non « faux » : c'est un attribut booléen, donc `inert="false"`
rendrait la feuille inerte tout autant. Sans lui, ses interrupteurs resteraient
dans l'ordre de tabulation et dans l'arbre d'accessibilité, invisibles mais
atteignables.

Le bouton, lui, `se-poser` — il monte de quelques pixels en arrivant. Il ne peut
pas être dans le HTML du serveur, donc il apparaît une seconde après la page, et
sans ce mouvement ça se lit comme un défaut de chargement. Toutes les
transitions portent `motion-reduce:transition-none` : le mouvement déclenche des
vertiges chez une partie des lecteurs, et c'est un réglage système, pas un
goût.

**Le panneau n'est rendu que par le navigateur.** Sans JavaScript, des
interrupteurs qui ne commutent rien seraient un mensonge — pire qu'une absence,
parce qu'on les essaie. Le serveur rend toujours tout : c'est le rendu honnête
pour qui n'a pas de JavaScript, et c'est ce qu'un moteur doit indexer. Les deux
côtés partent des défauts, seul le second bouge — pas de désaccord
d'hydratation.

Retenus dans `localStorage` sous `ont.lecture`, en JSON, avec `#[serde(default)]`
par champ : le jour où un quatrième réglage apparaît, les réglages déjà retenus
n'en portent pas la clé, et sans cette tolérance ils seraient tous jetés d'un
coup. L'app fait la même chose dans son `init(from:)`.

`web-sys` entre en dépendance directe pour la fonctionnalité `Storage` : Leptos
réexporte `web_sys` mais sans elle, chaque interface du navigateur étant derrière
son propre drapeau.

### La bannière d'app

`tete.rs::IDENTIFIANT_APP_STORE` porte l'`Apple ID` de la fiche —
`6801192372`, dix chiffres, attribué **à la création de la fiche** et non à sa
publication. Tant qu'il valait `None`, la balise n'était pas écrite ; il est
allumé depuis le 18 août 2026, et la bannière est sur toutes les pages.

Il ne l'a pas été plus tôt **parce qu'il aurait marché** : l'identifiant existait
dès le premier jour, donc le bandeau se serait posé en haut de chaque page en
menant à une fiche qui ne répondait pas. Une bannière n'a que deux états justes,
et « allumée vers rien » n'en est pas un.

Elle ne remplace pas les liens universels : ceux-là ouvrent l'app *directement*
sur `/fr/lire/*`. La bannière s'adresse à qui n'a **pas** l'app. Et elle
n'existe que dans Safari sur iOS ; le bandeau « Ouvrir dans la web app » de
macOS relève d'une autre mécanique, qu'aucune balise ne déclenche.

## 8 ter. Le cache, et pourquoi les fichiers portent une empreinte

`hash-files = true`. Les artefacts sortent nommés
`ontbible.<empreinte>.{js,wasm,css}`.

Ce n'est pas une optimisation, c'est une **correction**. Sans ça, `/pkg/` est
servi avec un simple `last-modified` et aucun `cache-control` : un navigateur
applique son cache heuristique et ne revalide pas. Un visiteur qui revient
exécute donc l'ancien WASM contre le nouveau HTML.

Et ça ne se voit pas. Le rendu du serveur reste juste, la page s'affiche, se
lit, s'indexe — seul manque **tout ce qui vient de l'hydratation**. C'est
arrivé le jour même sur le bouton de lecture : présent au simulateur, absent
dans le navigateur, et il a fallu vider le cache à la main. Derrière un CDN,
ça durerait des jours.

Deux pièges rencontrés en l'activant :

- `cargo-leptos` écrit le manifeste dans `target/<profil>/hash.txt`, mais le
  serveur le cherche depuis son **répertoire courant**. Il faut le lui donner ;
- les empreintes ne sont lues que si le binaire démarre avec
  `LEPTOS_HASH_FILES=true`. Lancé à la main sans elle, il retombe en silence
  sur les noms fixes — c'est-à-dire sur le défaut qu'on venait de corriger.
  **À poser dans l'environnement du déploiement.**

La feuille de style passe par `HashedStylesheet`, dans `shell` : le composant a
besoin des options, qui n'existent que de ce côté. Un `href` écrit en dur aurait
gardé son nom fixe pendant que le JS et le WASM prenaient le leur — le pire des
deux mondes.

## 8 quater. Le déploiement

**Le site est en ligne** — sur l'adresse de CloudFront, pas encore sur le
domaine :

```
https://d1158mwsz5tj2z.cloudfront.net
```

```
CloudFront ──┬── /pkg/*  /images/*  /fontes/*  /robots.txt ──▶  S3
             └── tout le reste ──▶  API Gateway ──▶  Lambda (arm64)
```

Un seul geste : `./scripts/deployer.sh`. Il construit, pousse, applique,
invalide.

**Mesuré le 2 octobre 2026**, sur le déployé : 67 à 97 ms au premier octet selon
la page. WASM **2 489 Ko** en `application/wasm`, **828 Ko sur le fil** une fois
compressé en brotli par CloudFront ; visites suivantes 0, le nom portant
l'empreinte. La feuille fait 12 Ko sur le fil, le JS 7,5.

Le relevé d'août disait « 1 275 Ko, ~700 Ko sur le fil » : le WASM a **doublé**
pendant le chantier des deux arbres, et le fil n'a gagné que dix-huit pour cent —
brotli absorbe une bonne part de ce qu'on ajoute. Le chiffre est tenu à jour ici
plutôt que laissé derrière : ==un nombre périmé dans un document de reprise ne se
lit pas comme périmé, il se lit comme une mesure.==

**Et ce qu'on voit en développement n'est pas ce que voit un lecteur.** Le même
WASM pèse **12 Mo** servi par `cargo leptos watch` — quinze fois le fil de
production : le profil `dev` ne passe ni par `opt-level = 'z'`, ni par `lto`, ni
par `wasm-opt`, et le serveur local ne compresse pas. Une page qui paraît lente à
s'animer en local peut n'avoir aucun défaut.

Coût attendu : 0 € jusqu'à des dizaines de milliers de visites, ~2 €/mois si le
palier gratuit disparaissait. Une alerte de budget à 5 $ en prévision — c'est
la seule chose qui voie venir un abus, qui ne se manifeste par aucune erreur.

### Deux constructions, et ce n'est pas un choix

`cargo leptos build --release` **échoue sur macOS** :
`ld: Assertion failed: (name.size() <= maxLength)`. C'est une limite du linker
d'Apple sur la longueur des noms de symboles, que les génériques imbriqués de
Leptos font exploser.

Le script construit donc le front avec `cargo leptos --frontend-only` — qui pose
les empreintes et écrit `target/release/hash.txt` — et le serveur avec
`cargo lambda`, qui croise-compile pour Linux ARM **avec zig**. Le défaut ne
touche que le linker d'Apple ; le binaire déployé, lui, sort propre.

Le paquet Lambda porte le binaire **et** `hash.txt`. Sans ce second fichier, la
Lambda écrit `ontbible.js` dans le HTML — une adresse que le seau ne sert pas,
donc une page sans son WASM, et rien ne le signale.

### Trois pièges rencontrés, tous muets

**Les adresses de fonction Lambda sont bloquées sur ce compte.** Le montage
prévu — `AuthType = AWS_IAM` et un contrôle d'accès d'origine CloudFront — a
été écrit, appliqué, et rend « Forbidden ». Vérifié : permission conforme,
contrôle d'accès de type `lambda` en signature `always`, attaché à la bonne
origine. Diagnostic décisif : **l'appel direct échouait aussi**, avec
`AuthType = NONE` et une permission `Principal: "*"`, sur une adresse recréée
de zéro. Le compte les refuse, très probablement par une politique
d'organisation que `ont-app` n'a pas le droit de lire.

On passe donc par **API Gateway**, comme le backend de l'app sur ce même
compte. 1 $ par million de requêtes — douze centimes par mois à trente mille
visites.

**API Gateway refuse un `Host` qui n'est pas le sien.** Une politique de
requête d'origine maison transmettait le `Host` du visiteur : 403, sans un mot
d'explication. La politique gérée `AllViewerExceptHostHeader` est faite
exactement pour ça, et son nom le dit.

**Terraform supprime avant de mettre à jour.** Retirer un contrôle d'accès
encore référencé par la distribution échoue en boucle : il faut appliquer
d'abord `-target=aws_cloudfront_distribution.site`, puis le reste.

### Déployer casse le site local, et c'est normal

`target/site/pkg` est **le même dossier** des deux côtés. Un déploiement y pose
les fichiers de production ; le serveur local, lui, réclame ceux de
développement — dont l'empreinte diffère. La page arrive alors nue, sans style
ni WASM, et l'on croit avoir cassé quelque chose.

Il suffit de relancer `cargo leptos watch`. Le script le rappelle en dernière
ligne.

### Les caches ne se règlent pas au même endroit

| chemin | politique | pourquoi |
|---|---|---|
| `/pkg/*` | un an, `immutable` | le nom porte l'empreinte du contenu |
| `/images/*` `/fontes/*` | un jour | le nom est **fixe** : `logomark.svg` reste `logomark.svg` |
| le HTML | pas de cache | l'accueil porte le verset du jour, qui change à minuit |

`?v=` entre dans la clé de cache du HTML : deux liens partagés différents ne
doivent pas recevoir la même page, leurs métadonnées d'aperçu diffèrent.

Et `aws s3 sync` ne connaît pas `.wasm` : il le pose en
`binary/octet-stream`, et le navigateur refuse alors de le compiler en flux.
Le script repasse dessus avec `--content-type application/wasm`.

### L'identité AWS

`ont-app`, profil local `[ont]`, politique `ont-deploy` — celle qui servait
déjà à l'API, **étendue** plutôt que doublée : S3 borné à `ont-site-*`,
CloudFront, ACM en us-east-1 (CloudFront n'accepte ses certificats que de là),
budgets.

Le simulateur IAM a trouvé ce que l'œil laissait passer :
`acm:RequestCertificate` **ne peut pas** être borné à un ARN de certificat,
puisque l'ARN n'existe pas encore quand on le demande. Il est borné par région.

### Ce que le déploiement n'a **pas** fait

Il n'a pas touché au DNS. `ontbible.com` pointe toujours la Lambda de l'API.
La bascule suit l'ordre du §4, et **cet ordre n'est pas négociable** : créer
`api.ontbible.com`, y basculer `ONTAPIBaseURL` dans l'app, publier l'app,
vérifier, et seulement ensuite donner la racine au site. Inversé, les liens
universels déjà partagés tombent — et ça ne se voit pas tout de suite, iOS
gardant le fichier d'association en cache.

## 8 quater bis. Les images portent une empreinte, elles aussi

**Corrigé le 14 août 2026.** Les feuilles et le WASM portent leur empreinte dans
le nom du fichier ; les images n'avaient jamais eu ce traitement. `wordmark.svg`
gardait son nom quand son dessin changeait, et il est servi avec un cache d'une
journée : **une image corrigée restait invisible jusqu'à vingt-quatre heures**
pour qui avait déjà visité le site.

Ce n'est pas théorique. Le ® a été retiré de la marque le 13 août au soir ; le
lendemain matin on en débattait encore, en regardant deux versions différentes
du même fichier — la production était juste depuis le début.

L'adresse porte donc `?v=<empreinte>`, calculée à la compilation par `build.rs`
sur le contenu du fichier. Le fichier garde son nom sur le seau ; seule
l'adresse change. Trois choses à savoir :

- **Un paramètre et non un nom.** Renommer demanderait de recopier les fichiers
  au build, alors que `public/` est posé tel quel sur le seau.
- **Une empreinte maison, FNV-1a.** Ce qu'on demande à cette valeur, c'est de
  changer quand le contenu change. Une collision ne serait pas une faille,
  seulement une image périmée de plus — ce qu'on avait déjà sur toutes.
- **L'invalidation couvre `/images/*`.** Le paramètre suffit au navigateur, qui
  y voit une autre ressource. Mais la politique de cache du bord n'entre pas les
  paramètres dans sa clé : sans l'invalidation, CloudFront servirait l'ancienne
  image pendant une journée, à tout le monde. Les deux couches demandent chacune
  leur moyen.

Toute image de `public/images/` passe par `design::image()`, et un test exige
que le dossier entier soit couvert : une image ajoutée entre dans la table sans
que personne n'ait à y penser.

## 8 quinquies. Le déploiement continu

Deux workflows, et ils ne se ressemblent pas.

`.github/workflows/eprouver.yml` — à chaque pull request vers `main`. Il
n'existe que parce que `deployer.yml` faisait tourner les tests **après** la
fusion, dans le job qui déploie : la séquence était fusionner, puis découvrir.
Sur un dépôt où `main` part en ligne toute seule, c'est le mauvais ordre.

Il refait les mêmes étapes jusqu'à la construction, et rien de ce qui vient
après. Il ne peut pas déployer, et ce n'est pas une promesse : `infra/ci.tf`
épingle la condition OIDC à `ref:refs/heads/main`, or le jeton d'une pull
request porte `ref:refs/pull/<n>/merge`. AWS refuse le rôle. D'où l'absence de
`permissions: id-token` — on ne demande pas un jeton dont on n'a aucun usage.

Il lance le serveur et lui pose de vraies questions : cinq routes, puis
`verifier-composition.py`. Un binaire qui compile et ne démarre pas reste un
binaire cassé, et c'est le genre de panne que la Lambda annonce par un
`Runtime.InvalidEntrypoint` sans un mot de plus.

**Ce qu'aucun des deux n'attrape** : ce qui est juste mais faux. Une échelle
typographique qui s'inverse sous 1024 px compile, passe les 66 tests, et se
déploie. Il a fallu un simulateur et une capture — voir §7 bis.

`.github/workflows/deployer.yml` — au `push` sur `main`, ou à la main.

**Aucune clé nulle part.** L'authentification passe par OIDC : GitHub signe un
jeton qui dit d'où vient le job, AWS le vérifie et prête `ont-site-github` pour
sa durée. La condition sur `sub` est la serrure — elle épingle
`repo:ONTBible/ONTBibleWebapp:ref:refs/heads/main`. Sans elle, n'importe quel
dépôt du monde pourrait emprunter ce rôle : le fournisseur ne dit que « ce jeton
vient bien de GitHub Actions », pas de qui.

Le fournisseur OIDC existait déjà sur le compte (un autre projet l'a créé) : on
le **référence**, on ne le recrée pas — AWS n'en accepte qu'un par émetteur.

**La CI ne touche jamais à Terraform.** L'état vit en local ; un job qui
l'exécuterait travaillerait sans savoir ce qui existe, donc recréerait tout ou
détruirait ce qu'il ignore. Le rôle n'a d'ailleurs pas les droits : il peut
poser des fichiers, remplacer le **code** de la Lambda, invalider — pas changer
sa configuration ni redessiner la distribution.

### Elle régénère le corpus, et ça répond à une vieille question

`dist/` est **gitignoré** dans ONTBibleApp : c'est un produit, pas une source.
Le cloner ne donnerait rien. La CI clone donc les **trois** dépôts côte à côte —
site, pipeline, vault — et rejoue `npm run build`.

Conséquence : le site déployé porte le vault **au moment où le job tourne**.
Corriger un verset, pousser, relancer le workflow — et la correction est en
ligne. C'est la propagation automatique qui n'existait pas (voir §8 bis) ;
elle s'arrête à la frontière de l'app iOS, qui garde sa copie compilée.

### Deux pièges que la CI doit éviter

- **`cargo lambda` même sur Linux.** Un binaire construit avec le `cargo build`
  d'Ubuntu se lie à sa glibc 2.39 ; Amazon Linux 2023 en a 2.34. La fonction
  refuse alors de démarrer, sans autre message qu'un `Runtime.InvalidEntrypoint`.
  Zig croise-compile vers la bonne.
- **`hash.txt` dans le paquet.** Sans lui la Lambda écrit `ontbible.js` au lieu
  de `ontbible.<empreinte>.js` — une adresse que le seau ne sert pas.

La dernière étape **vérifie que le site répond**. Un déploiement n'est pas fini
quand la commande rend la main, il est fini quand une page arrive : sans ça, un
binaire qui ne démarre pas passerait pour un succès.

### Le badge App Store ne se redessine pas

`app-store-fr.svg` vient de `tools.applemediaservices.com`. Les directives
marketing d'Apple l'exigent **non modifié** — ni recoloré, ni retitré, ni
recomposé — avec une hauteur minimale et une zone de respect. La variante
blanche est celle qu'elles prescrivent sur un fond sombre.

C'est pourquoi il n'est pas rendu par `Bouton` comme le reste du site : ce n'est
pas un bouton, c'est une marque qu'on nous prête.

Et le QR n'est pas un ornement. La page se lit surtout sur un grand écran ; l'app
s'installe sur un téléphone. Un badge cliqué depuis un ordinateur ouvre une page
web, il ne pose rien sur l'appareil qui compte. Le QR fait le pont, et disparaît
en dessous de `sm` — on ne scanne pas l'écran qu'on tient.

**`application.rs::PUBLIEE` vaut `true` depuis le 18 août 2026** — Apple a
approuvé la 1.0 ce matin-là, et la version étant en mise en vente automatique,
il l'a publiée lui-même en clôturant la relecture. Le booléen a suffi : le badge
et le QR sont apparus ensemble, la bêta s'est effacée d'elle-même, et
`tete.rs::IDENTIFIANT_APP_STORE` s'est allumé dans le même commit.

Tant qu'il valait `false`, la page disait « en relecture » à la place du badge :
un badge qui mène à une page d'erreur est pire qu'une absence, on l'essaie et le
projet a l'air cassé.

#### Une branche qu'on ne regarde jamais dérive de celle qu'on regarde

Le bloc App Store avait été écrit d'avance, puis jamais **vu** — la page a vécu
en bêta depuis son premier jour. Entre-temps le QR est passé de 80 à 144 puis à
224 px, et le badge est resté à 44. À l'allumage, l'action principale faisait
donc le cinquième de la seconde voie, et la mise en page ne tenait plus : à `lg`
la colonne de gauche tombe à 376 px, où 203 de badge et 224 de QR côte à côte ne
rentrent pas. Le QR se faisait écraser et sa légende partait sur deux lignes —
le seul symptôme visible d'un dépassement qui, lui, ne se voit pas.

Deux corrections, toutes deux déjà écrites dans la branche voisine : le badge
monte à 64 px, et le QR repasse **sous** lui à `lg`, du même seuil inversé que
l'état bêta. Ce n'était pas une décision à prendre, c'était une décision à
recopier.

La règle : **une branche conditionnelle qu'aucun état du site ne rend n'est pas
du code testé, c'est du code écrit.** Avant de basculer un booléen qui en
découvre une, la regarder — ici, en découpant l'ouverture du HTML servi et en le
passant à `apercu.py`, les deux outils de capture ne voyant que le premier
écran.

### La bêta publique — du 15 au 18 août 2026

**Elle est finie**, et c'est l'App Store qui a pris le relais. Ce qui suit décrit
un état que la page ne rend plus : `EN_BETA` est faux, donc rien de cette section
n'est à l'écran. Le code, lui, est resté entier — repasser `PUBLIEE` à `false` y
rend la page en une ligne, ce qui est la sortie de secours si la fiche devait
être retirée.

Un lien public TestFlight existe, sur le groupe externe « Beta » :
`https://testflight.apple.com/join/RAe4uzMu`, iPhone en iOS 18 ou plus récent.
`application.rs::BETA` le porte, et `EN_BETA` — `!PUBLIEE && BETA.is_some()` —
gouverne les trois choses qui doivent basculer ensemble : le rappel de
l'ouverture, la description de la page, la numérotation des sections. Le jour de
l'approbation, `PUBLIEE = true` suffit : la bêta s'efface d'elle-même.

**Le lien ne répond que si le groupe a une version approuvée.** App Store Connect
le dit lui-même — « Testers cannot join public link until this group has an
approved build ». Sans elle, le bouton mène à un refus poli, c'est-à-dire
exactement le défaut qu'on évite sur le badge. `BETA = None` rend la mention « en
relecture », et c'est une ligne.

**La bannière Safari était éteinte pendant toute la bêta** —
`tete.rs::IDENTIFIANT_APP_STORE` valait `None`. Elle fonctionnait, et c'était le
problème : l'identifiant naît avec la
fiche, donc le bandeau s'affichait en haut de **toutes** les pages et menait à
une fiche App Store qui ne répond pas. Et elle ne sait pas mener ailleurs :
`apple-itunes-app` ne prend qu'un `app-id`, TestFlight n'a aucune balise
équivalente. Elle s'est rallumée en même temps que `PUBLIEE` — c'est la même
nouvelle dite à deux endroits, et laisser l'une en arrière rendrait le site
incohérent avec lui-même.

**La page explique TestFlight, et c'est la section la plus longue.** Un badge
App Store ne demande rien ; TestFlight demande d'installer une app pour en
installer une autre, puis de revenir au lien. Quatre gestes que rien n'annonce,
devant un public qui n'est pas développeur et qui a tous les âges. Chaque étape
dit **ce qu'on voit à l'écran** en la faisant, pas seulement ce qu'il faut
toucher : « le lien ouvre l'App Store sur la fiche de TestFlight » permet de
reconnaître qu'on s'est trompé, « touchez Obtenir » suppose qu'on ait trouvé le
bouton.

Et les surprises sont annoncées — les quatre-vingt-dix jours d'une version
d'essai, le point orange, la version qui peut casser. Annoncées, ce sont des
détails ; découvertes, ce sont des pannes.

**TestFlight a son lien direct**, `TESTFLIGHT` —
`apps.apple.com/fr/app/testflight/id899247664`, une fiche d'Apple publiée depuis
2015, qui ne bougera pas. Le lien de bêta ouvert sans TestFlight installé mène
déjà à une page qui propose de l'installer, mais il y passe par un écran de plus
— et c'est exactement le moment où l'on croit s'être trompé de lien. D'où la
seconde pastille, cerclée : la forme que le design system réserve à la seconde
voie.

Les deux boutons sont **empilés**, jamais côte à côte : ensemble ils font plus
de six cents pixels en capitales espacées, et la colonne de gauche n'en offre
pas tant sur un grand écran. Et le QR repasse **sous** eux à partir de `lg` —
seuil inversé, parce que c'est en montant que la place se perd ici : à `lg` la
capture passe à droite et la colonne tombe à la moitié de l'écran. Sans ça le QR
volait la largeur, sa légende partait sur quatre lignes et « plus récent » se
coupait en « plus RÉ-CENT ».

**La page pose tous les liens qu'elle peut** : la bêta et TestFlight deux fois
chacun, les ancres `#installer` et `#la-beta` qui renvoient l'une à l'autre, puis
le corpus, le lexique, la confidentialité et les conditions en clôture. Ce
dernier paragraphe n'est pas du remplissage : quelqu'un sans iPhone repartirait
les mains vides alors que le texte entier est à deux clics, et une bêta est le
moment où l'on se demande ce qu'une app fait de ce qu'on lui confie.

**`/fr/l-app` a gagné deux entrées hors de sa page** — le pied (premier rang,
avec Lire et Lexique : c'est une façon de lire le corpus, pas une mention
légale) et la clôture de l'accueil. Elle n'était atteignable que par la
navigation du haut, alors que c'est en bas qu'on se trouve quand on a fini de
lire.

### Le QR a été redessiné — et la leçon est sur la méthode

Il faisait 80 px de carrés à angles vifs : une grille dure dans une page qui n'a
pas un seul angle vif, à la taille d'une vignette. Il fait maintenant **144 px**,
ses données sont des **points**, ses repères restent des **carrés francs**, et la
**montagne occupe un creux de neuf modules** au centre. C'est le dessin de la
Bible App de YouVersion, relevé sur leur page de téléchargement.

**Le chemin pour y arriver vaut plus que le résultat.**

Le premier essai en points ne se décodait pas — zéro fois sur neuf. J'en ai
conclu que *réduire les modules* cassait la lecture, je l'ai écrit ici avec un
tableau à l'appui, et j'ai livré un dessin timide : des carrés aux angles
adoucis, plus laids et sans raison de l'être.

C'était faux. Dans ce test, les repères étaient **eux aussi** dessinés en
points. Deux variables changeaient à la fois, et j'ai attribué l'échec à la
mauvaise. Une fois isolées :

| données | repères | décodages |
|---|---|---|
| carrés pleins (l'ancien) | carrés | 9/9 |
| **points, r = 0,36 à 0,48** | **carrés** | **9/9 à tous les rayons** |
| angles adoucis à 0,4 | adoucis | 7/9 |
| points r = 0,50 | arrondis | 7/9 |
| points r = 0,42 | **en points** | **0/9** |

**Les données se dessinent comme on veut, les repères ne se dessinent pas.** Ils
sont ce qu'un lecteur cherche en premier, et il les cherche à leurs proportions
1:1:3:1:1 ; le reste du code est reconstruit par correction d'erreur, et il en
faut beaucoup pour l'empêcher. Le creux central, lui, ne coûte rien — 6,7 % des
modules pleins contre 25 % que `Q` absorbe.

La correction passe de `L` à `Q` (le creux dépasse à lui seul la tolérance de
`L`), et **pas** à `H` : l'habitude du QR à logo vient de logos qui mangent
quinze à vingt-cinq pour cent, le nôtre en mange sept. `H` paierait une marge
inutile en modules dix pour cent plus petits, et c'est la taille du module qui
décide à trente centimètres.

La montagne n'est pas dans le fichier engendré : la page la superpose au creux
par `signe-montagne`. `logomark.svg` est déjà chargé, le masque suit la couleur
du texte, et une marque inlinée dans un fichier engendré cesse de suivre
l'original le jour où l'original bouge.

Tout se vérifie par `scripts/qr-app.py` puis un décodage : rastériser le SVG
avec `qlmanage -t -s 512`, le passer à `cv2.QRCodeDetector` à plusieurs tailles.
Un QR ne se juge pas à l'œil.

### La Dynamic Island se dessine, elle ne se capture pas

Le châssis de `Ecran` porte maintenant l'île. Elle n'était pas dans
`app-lecture.webp` et n'y sera jamais : c'est une découpe physique de la dalle,
doublée d'une surcouche du système, et le framebuffer ne porte que ce que l'app
y met. `simctl io screenshot` n'en montrera rien, quel que soit l'appareil.

Ce que la capture porte, c'est son **empreinte** : iOS pousse l'heure à gauche
et les indicateurs à droite, laissant un trou central — mesuré à 47 % de la
largeur, ce qui prouve au passage que la capture vient bien d'un appareil à île.

Les proportions viennent de l'appareil : 126 pt sur 37,33, à 11 pt du haut, pour
un écran de 402 pt — soit 31,4 % de large, un rapport de 126/37,33 et un retrait
de 1,26 %. En **pourcentages**, parce que le châssis change trois fois de taille
selon l'écran et qu'une valeur en pixels ne serait juste que sur une.

Elle est en `nuit`, pas en noir pur : une portion de dalle éteinte est la même
matière que la coque qui l'entoure, et le site n'a pas un seul noir pur.

### Les empreintes d'images ne suivaient pas les corrections

**Corrigé le 15 août 2026**, et le défaut annulait le §8 quater bis en entier.

`build.rs` déclarait `cargo:rerun-if-changed` sur le **dossier**
`public/images`. Cargo en regarde alors la date de modification — qui bouge
quand une image apparaît ou disparaît, et **pas** quand on en réécrit une
existante. Or c'est exactement le cas que le mécanisme existe pour couvrir :
une image *corrigée*, sous le même nom.

La table gardait donc l'ancienne empreinte, `?v=` ne changeait pas, et le
navigateur resservait son cache pendant une journée. Le paramètre par contenu et
l'invalidation CloudFront ne protégeaient que du cas qui n'arrive jamais.

Trouvé en régénérant le QR : le fichier changeait sur le disque, la page servait
toujours `?v=2m516j8kqleko`. Le `rerun-if-changed` porte maintenant sur **chaque
fichier** en plus du dossier.

`livres_du_corpus` n'en souffrait pas, et son propre commentaire disait
pourquoi : ses fichiers sont suivis par `rustc` du fait de l'`include_str!`. Ici
rien ne les suivait — on les lit, on les résume, on jette.

**Et `cargo leptos watch` ne le verra jamais.** Il traite une image modifiée
comme un asset à recopier, sans relancer `cargo` : `build.rs` ne repasse pas, et
le `?v=` servi reste celui du dernier **build complet**. Après avoir touché à
`public/images/`, il faut relancer `cargo leptos build` pour voir le vrai
comportement.

**`/fr/l-app` manquait dans `tete::PAGES`**, donc dans `/sitemap.xml`, depuis
toujours. La route existait, la page était complète, et aucun moteur ne pouvait
la trouver autrement qu'en suivant un lien interne. C'est le défaut que le
commentaire de `PAGES` annonce, arrivé sur la seule page qui porte un chemin
d'acquisition.

### Le site s'installe sur Android

`public/manifest.webmanifest` lui donne un nom, une icône, la nuit d'aubergine
et `display: standalone` — Chrome propose alors « Installer l'application », et
le site s'ouvre en plein écran, sans barre de navigateur. Sans manifeste, la
même commande ne pose qu'un raccourci sans nom propre, ouvert dans un onglet.

Il est servi par une **route**, comme le fichier d'association, et pas depuis
`public/`. La raison est le déploiement : le paquet Lambda ne porte que le
binaire et `hash.txt`, et CloudFront n'envoie au seau que `/pkg/`, `/images/`,
`/fontes/` et `robots.txt`. Un fichier posé ailleurs dans `public/` n'est donc
joignable **nulle part** en production — il marche en local, et c'est tout.
`include_str!` garde le fichier comme source, pour ne pas avoir deux endroits à
tenir d'accord.

**L'icône masquable est un fichier à part, et il le faut.** Android impose sa
propre forme — cercle, squircle, goutte selon le constructeur — en rognant ce
qui dépasse, et ne garantit que le cercle inscrit dans les 80 % centraux. La
montagne y passe donc à 50 % du côté au lieu de 72 %. Déclarer l'icône pleine
comme masquable la ferait tronquer partout : c'est le défaut le plus courant
des manifestes.

Ce que l'installation ne donne pas : la lecture hors ligne, le widget et les
notifications. Il n'y a **pas de service worker**, et c'est délibéré — un
worker qui met en cache sans qu'on l'ait pensé sert du HTML périmé pendant des
jours, exactement le défaut que les empreintes du §8 ter viennent de corriger.

## 8 sexies. « Le pourquoi » — l'essai de fond

**Refait le 19 août 2026.** La page tenait en trois blocs de quatre phrases.
Elle **affirmait** que le cosmos hébreu est un Temple sans donner de quoi le
constater : ni l'histoire qui explique pourquoi le lecteur ne le voit plus, ni
le texte qui le montre, ni la méthode qui le restitue. Elle en porte
**quatorze** maintenant.

### Le cadre se pose en premier, et explicitement

C'est la leçon d'une épreuve qu'il a menée lui-même : il a demandé à un modèle
de langage de juger le site. Le retour a été sévère. Il lui a ensuite demandé de
relire **depuis l'ontologie hébraïque antique**, et le jugement a changé — alors
que rien du site n'avait bougé.

Une machine entraînée sur l'écrit du monde retombe donc par défaut dans le cadre
grec. Un lecteur humain n'a aucune raison de faire mieux. **Un site qui ne nomme
pas son cadre est lu depuis celui du lecteur, et jugé faux.** D'où l'ordre de la
page : le cadre d'abord, nommé, situé, et assumé comme le **bon**.

C'est une position, pas une précaution : « ce n'est pas une grille culturelle
qu'on restituerait par respect pour les anciens ; c'est la façon dont le réel
fonctionne, et le reste est distorsion ».

### Ce que la page contient, et pourquoi dans cet ordre

| | |
|---|---|
| I | le cadre invisible — l'épreuve du modèle de langage |
| II | ce que le mot **ontologie** attrape |
| III | l'ontologie grecque, dont nous descendons |
| IV | la question hébraïque, et le **tohu vavohu** |
| V | une langue qui **constitue** au lieu de définir |
| VI | et c'est le bon cadre |
| VII | l'hellénisation — de 586 av. à nos jours |
| VIII | neuf mots, et ce qu'ils sont devenus |
| IX | l'arbre — le corpus nomme lui-même le geste |
| X | *bara*, *asah*, *yatsar* — et le Temple cosmique |
| XI | le **tselem**, et non l'âme |
| XII | la méthode — les trois niveaux et les quatre règles |
| XIII | pourquoi des mots restent debout |
| XIV | le corpus, et le critère ontologique |

**L'ordre est un argument.** On ne peut pas juger une restitution depuis le
cadre qu'elle défait. La démonstration par le texte vient **après** l'histoire,
parce qu'un lecteur qui ignore que « âme » est un choix de traducteur alexandrin
lit le **nefesh** comme une bizarrerie.

### L'histoire est datée, et vérifiée

- **La déportation est exacte.** Ptolémée Iᵉʳ prend Yerushalayim en 312 av. et
  emmène des captifs en Égypte ; c'est son fils qui fait traduire la Torah. La
  Septante naît bien d'une communauté née d'une déportation.
- **L'hellénisation a été achetée, pas subie.** En 175 av., Yason achète le
  grand-sacerdoce puis le droit d'ouvrir un *gymnasion*, et les kohanim y
  courent. L'élite qui transmet le texte se fait former à penser dans l'autre
  cadre. Les Maccabées ont rendu le Temple ; pas le cadre.

**Et la page ne polémique pas** — règle du §10 du vault. Les traducteurs
d'Alexandrie ont fait ce qu'il fallait ; ce qui s'est perdu, c'est le souvenir
qu'une traduction avait eu lieu.

**La guématrie n'y figure pas**, et c'est délibéré. Sa condition de possibilité
— les lettres portant une valeur numérique — est elle-même un emprunt grec,
adapté du système milésien entre 200 et 78 av., donc **pendant** l'hellénisation
que la page raconte. Le mot lui-même vient de γεωμετρία. Une pratique dont le
nom et l'outil sont grecs ne peut pas servir de strate antérieure au grec.

### Les versets viennent du corpus, et un test les garde

`api::versets` tire des versets nommés de `../ONTBibleApp/dist/`, jamais
recopiés : une citation figée continuerait d'afficher l'ancienne forme d'un
verset corrigé au vault.

`citer` **se tait** quand elle ne trouve rien — bon comportement en production,
mais le pire des silences : une unité renumérotée ferait perdre la pièce à la
démonstration. `les_versets_cites_existent` rend la disparition bruyante, et il
a été éprouvé en le faisant échouer.

### Trois formes nouvelles

- **`Correspondances`** — la descente d'un mot : hébreu, grec, français. **La
  dégradation est dans la couleur, pas dans le commentaire** : l'or plein, puis
  l'encre, puis l'encre douce entre guillemets. Literata porte le grec
  polytonique — 87 glyphes, vérifié dans le woff2 — donc aucune fonte à charger.
- **`Chronologie`** — le filet vertical dit que les jalons sont *enchaînés*. La
  pastille se pose **sur** le trait, à un retrait calculé. Son titre est un
  **slot**, pour qu'il puisse porter ses noms propres.
- **`Citation`** — elle **déborde** la mesure, elle ne l'élargit pas. Un verset
  porte ses trois niveaux imbriqués : à 38 rem il se césure à chaque ligne. Le
  réflexe est de passer le bloc en `large` — et c'est faux : à 52 rem, c'est la
  **prose** qui monte à 79 signes et se césure à son tour. `lg:-mx-16` sur la
  seule citation. C'est le patron du portrait.

### Voir une page de quatorze écrans

Les deux outils de capture ne montrent que le premier écran. On isole donc la
section voulue — retirer les autres `<section>` du HTML servi, poser le fichier
dans `target/site/`, servi à la racine en développement — puis on la passe à
`sim.sh` ou à `qlmanage`. C'est ainsi que la césure des versets et les lettrines
décapitées ont été vues ; aucune ne se voyait dans le code.

Au simulateur, `ATTENTE=25` au minimum : à six secondes la capture est
**blanche**, et une page blanche ressemble trop à une page cassée.

## 8 septies. Le cadre, posé pour un agent — `/llms.txt`, le 25 août 2026

**Le site n'était trouvé par aucun moteur.** Vérifié le 25 août : `robots.txt`
autorise tout, chaque page porte `index, follow`, tous les robots reçoivent
200 et le même octet, le texte est en clair dans le HTML servi — 27 302
caractères lisibles sur un chapitre — et une récupération directe rend bien les
cinq premiers versets de *Bereshit*. **Rien ne bloque.** Une recherche sur le
nom ne rend pourtant aucune adresse du domaine.

La cause est l'âge. Un site mis en ligne il y a dix jours n'est dans aucun index
tant que personne ne l'y a déclaré ; la découverte naturelle prend des semaines.

**Et un outil confond les deux.** Le modèle interrogé a rapporté « le site ne
s'ouvre pas correctement depuis mon outil » — il s'ouvrait parfaitement. Il
avait *cherché*, pas *ouvert*. Ne pas prendre ce diagnostic pour argent
comptant : mesurer la récupération avant de croire au verdict.

### Ce qui reste à faire, et qui demande ses comptes

- **Bing Webmaster Tools** — `bing.com/webmasters`. C'est l'index qui alimente
  la recherche de ChatGPT ; c'est donc lui qui débloque le test qu'il refait.
- **Google Search Console** — `search.google.com/search-console`.

Soumettre `https://ontbible.com/sitemap.xml` aux deux. Les 157 adresses y sont.

### Le fichier lui-même

`/llms.txt` répond au §I de « Le pourquoi », mais par l'infrastructure. La page
raconte qu'un modèle a jugé le site sévèrement jusqu'à ce qu'on lui demande de
relire depuis l'ontologie hébraïque — et le site ne pouvait pas le lui dire
lui-même, puisque le cadre vit *dans* une page qu'il faut avoir trouvée. Le
fichier le pose à la racine, avant toute lecture.

Il dit trois choses qu'un lecteur du cadre grec prend pour des fautes, et qui
n'en sont pas : des mots restent en hébreu, les rendus s'écartent des
traductions reçues, les noms propres gardent leur forme. Puis la carte du site.

Il est servi par une **route**, comme le manifeste et le fichier d'association —
rien de `public/` n'est joignable en production hors `/pkg/`, `/images/`,
`/fontes/` et `robots.txt`. Le fichier reste la source, `include_str!` le lit à
la compilation, et `eprouver.yml` vérifie qu'il répond.

**Il n'indexe rien.** C'est une carte pour qui est déjà arrivé, pas une porte
d'entrée.

### La moitié qui ne demandait aucun compte — IndexNow

**Faite le 25 août 2026.** Le §ci-dessus disait « les deux soumissions restent le
seul geste ». C'était faux pour Bing, et donc pour ChatGPT.

**IndexNow n'exige aucun compte** : on pose une clé à la racine du domaine, on
POSTe la liste des adresses à `api.indexnow.org`, et **Bing, Yandex, Naver,
Seznam et Yep se la partagent**. Un seul dépôt les atteint tous.

- `public/7162566e429a0cd82fba80f161e32026.txt` — la clé, servie par une **route**, comme le manifeste ;
- `scripts/soumettre-aux-index.py` — le dépôt, relançable après chaque
  déploiement.

**La clé n'est pas un secret, et la traiter comme tel serait une erreur** : sa
publication *est* sa fonction. Elle ne donne aucun droit sur le site ; elle
atteste seulement que celui qui soumet les adresses est celui qui sert le
domaine. Elle est donc au dépôt, en clair, et c'est correct.

**Le corps du fichier est la clé nue** — pas de saut de ligne final. Bing compare
l'octet, et un `\n` de trop rend 403 sans dire lequel des deux fichiers il
refuse.

**Le script refuse de partir si la clé n'est pas déjà servie en ligne**, et il
vérifie qu'elle vaut la nôtre — un déploiement en retard sert l'ancienne, cas où
tout paraît en place et où le dépôt rend 403. C'est la leçon du journal appliquée
à un outil qu'on écrit : ne pas répondre à une question qu'on ne peut pas
trancher vaut mieux que rendre une réponse bien formée. Éprouvé en le lançant
**avant** le déploiement : il a refusé, comme prévu.

**Fait le 25 août 2026, et accepté** : `202`, les 162 adresses du sitemap
déposées. Le `202` est le cas normal d'une première fois — « accepté, clé en
cours de validation », et non un demi-succès.

Ce que ça ne donne pas : une date. Bing décide quand il vient, et l'apparition
dans la recherche de ChatGPT suit son propre délai. **Il n'y a rien de plus à
faire de ce côté** — refaire tourner le script n'accélère rien.

Quand le relancer, alors : après un **ajout de pages**, pas après chaque
déploiement. IndexNow attend qu'on déclare ce qui a changé ; redéposer les 162
adresses à chaque mise en ligne est du bruit, et c'est ce qui fait qu'on cesse
d'être écouté. C'est pourquoi le script n'est **pas** branché sur
`deployer.yml` : le geste doit rester une décision.

**Google reste hors de portée du protocole.** Il l'a refusé en 2021 et n'a pas
changé d'avis en 2026. Son index — donc **Gemini** — passe obligatoirement par la
Search Console.

#### La propriété Google est validée, et par le DNS — le 25 août 2026

**C'est une propriété de domaine, pas un préfixe d'URL** : elle couvre
`ontbible.com` *et tous ses sous-domaines*, `api.ontbible.com` compris, sans
rien redemander le jour où l'un d'eux compte.

**Google a écrit l'enregistrement lui-même.** Il reconnaît Cloudflare comme
fournisseur et propose une validation déléguée : on autorise son accès au DNS, il
pose son TXT et valide dans la foulée. Il n'y a **aucun jeton à recopier** dans ce
flux — ce qui déroute, puisque tous les guides en montrent un.

Une première tentative a échoué avant ça, faute d'avoir compris le flux :
« Impossible de trouver le jeton de validation dans les enregistrements TXT ».
Le message est juste et trompeur à la fois — il décrit l'état du DNS, pas l'erreur
commise, qui était d'avoir lancé la validation sans laisser Google faire son
travail.

**Le TXT ne doit jamais être supprimé.** Il n'a l'air de rien — une ligne opaque
de plus à la racine, sans rapport visible avec le site ni avec le courrier — et
c'est exactement pourquoi il est inscrit au tableau du §4 : le retirer fait tomber
la propriété, donc l'accès aux rapports d'indexation, sans qu'aucune page ne
bouge.

**Le risque était le courrier, et il est écarté.** La racine porte maintenant
**trois** TXT. Un enregistrement ajouté est sans danger ; un SPF *modifié* aurait
coupé `contact@ontbible.com` en silence — c'est le piège du §4, et il valait la
vérification. Relevé après coup, depuis l'extérieur :

    dig +short TXT ontbible.com        3 lignes, un seul v=spf1
    dig +short MX ontbible.com         mailserver.purelymail.com, priorité 50
    dig +short TXT purelymail1._domainkey.ontbible.com   v=DKIM1; k=rsa; p=…
    dig +short TXT _dmarc.ontbible.com v=DMARC1; p=reject

La chaîne entière est intacte. **On ne juge pas un enregistrement DNS sur ce
qu'on croit avoir laissé faire** — c'est la règle du §4, et elle vaut aussi quand
c'est un tiers qui écrit.

**Fait le 26 août 2026** : *Sitemaps* → **`https://ontbible.com/sitemap.xml`** →
Envoyer. Google rend « Opération effectuée », **163 pages découvertes**. Le geste
ne s'automatise pas — l'API demande un jeton OAuth du compte.

**Les deux index ont le corpus désormais** : Bing et ses partenaires par
IndexNow, Google par le sitemap. Il n'y a plus rien à faire des deux côtés, et
relancer l'un ou l'autre n'accélérerait rien : découvrir n'est pas indexer, et le
délai qui suit appartient aux moteurs.

**L'adresse est absolue, et c'est une conséquence du type de propriété.** Sur un
*préfixe d'URL*, le champ complète tout seul et `sitemap.xml` suffit ; sur une
*propriété de domaine*, il n'y a pas de préfixe à compléter — la propriété
couvre plusieurs hôtes — donc un chemin relatif ne désigne rien. Google répond
« Adresse de sitemap incorrecte », ce qui décrit la saisie et non la cause, et
envoie chercher un défaut dans le fichier.

Le fichier, lui, était bon : `200`, `application/xml`, 163 adresses, XML valide.
**Vérifier le sitemap avant de le corriger** — c'est la leçon du journal, et elle
s'applique au message d'erreur d'un tiers autant qu'à un instrument à nous.

### Ce qu'un modèle fait quand l'index lui manque

Gemini, interrogé le 25 août, a été plus honnête que ChatGPT : il a dit que le
texte n'était pas dans ses bases, au lieu d'accuser le site de ne pas s'ouvrir.
Mais dans la même réponse il a **inventé** — l'ONT attribuée à « des passionnés
de langues anciennes », rattachée à un projet tiers, l'app désignée au pluriel
possessif, et la question « tu as accès à leur application ? » posée à l'auteur
lui-même.

**Un modèle qui n'a pas les données ne dit pas qu'il ne sait pas : il comble.**
Et ce qu'il comble ici efface Gloire de son propre projet. C'est ce qui rend les
deux soumissions urgentes plutôt que souhaitables : tant que l'index manque, la
seule version qui circule est celle qu'on invente à sa place.

## 8 octies. Porter les mots qu'on tape — le 26 août 2026

Le site était irréprochable techniquement — 54 ms au premier octet, JSON-LD,
Open Graph, canonique, hreflang, texte en clair — et **ses titres ne
contenaient aucun des mots par lesquels on le cherche**.

### Le gisement était les noms français, et il valait cent soixante-trois pages

Le site nomme les livres par leur titre hébreu, et c'est une décision : le
corpus s'appelle *Bereshit*, pas Genèse. Elle tient **dans** la page, où le
lecteur est déjà arrivé.

Elle ne tient pas dans un moteur. **Personne ne cherche « Bereshit 1 » sans
connaître déjà le projet** — et ce sont exactement ceux qui ne le connaissent
pas qu'un moteur amène. Les cent soixante-trois pages du corpus étaient donc
introuvables par la seule requête qui les désigne pour un lecteur français.

`titre_indexable` compose « Bereshit 1 (Genèse 1) » — le nom du corpus d'abord,
celui qu'on connaît ensuite, comme le fait le fil d'Ariane. **On ne remplace pas
le nom, on le traduit à côté.** Une introduction ne prend pas de numéro : son
rang vaut zéro, et « Genèse 0 » désignerait un chapitre qui n'existe pas.

### Ce que chaque page a gagné

| page | avant | après |
|---|---|---|
| accueil | `La Bible ONT` — 12 signes | `La Bible ONT — la Bible depuis l'ontologie hébraïque` |
| « Le pourquoi » | `Le pourquoi` | `L'ontologie hébraïque antique` |
| sommaire | `Lire` | `Lire le corpus hébreu et araméen` |
| lexique | `Lexique` | `Lexique des intraduisibles hébreux` |
| un livre | `Bereshit` | `Bereshit (Genèse)` |
| un passage | `Bereshit 1` | `Bereshit 1 (Genèse 1)` |
| une fiche | `bara` | `bara (hébreu) : orchestrer` |

**Le titre visible ne bouge pas.** « Lire » et « Lexique » restent ce qu'ils
sont à l'écran : ce sont des mots de sommaire, justes pour qui est arrivé. Seul
le titre *indexable* change, et il nomme un contenu au lieu d'une action.

### Un rendu qui répète le lemme n'est pas un rendu

`Nefesh : Nefesh` — c'est ce que donnait la règle générale sur les
intraduisibles **purs**, ceux dont le rendu est le mot lui-même. Un titre qui a
l'air cassé, là où c'est la promesse même de la fiche : ces mots sont
précisément ceux qu'on a refusé de traduire.

Ils prennent donc `Nefesh, l'intraduisible hébreu`. La comparaison est
insensible à la casse — le vault capitalise le titre d'une fiche, pas toujours
son rendu.

### Les bornes sont tenues par un test, pas par une consigne

Un dépassement ne casse rien : la page s'affiche, se partage, s'indexe — elle
est seulement **coupée** dans les résultats, et ce qui tombe est la fin,
c'est-à-dire l'argument, puisqu'on écrit l'essentiel en dernier. « Le pourquoi »
portait 367 signes de description : la Septante et l'hellénisation n'étaient
jamais arrivées à l'écran de personne.

`les_titres_et_descriptions_tiennent_dans_un_resultat` borne à **60 signes** de
titre — *suffixe compris*, puisque c'est la chaîne entière qui s'affiche — et à
**160** de description, avec un **plancher à 70** : en deçà, un moteur juge la
description trop maigre et lui préfère un extrait pris dans la page.

Le test saute les pages en `noindex` : ce qu'on ne montre à personne n'a pas à
être calibré. Il lit les littéraux ; les descriptions composées ont leur garde
à elles, `tronquer`, qui borne à 200.

### Ce que le référencement ne donnera pas

**« bible » seul est hors d'atteinte**, et il faut le dire une fois pour ne pas
y revenir : la requête est tenue par des sites de vingt ans d'âge et de
millions de liens entrants. Aucun travail technique ne renverse ça.

Ce qui est atteignable est la **longue traîne** — « bible ontologique »,
« ontologie hébraïque », « bara hébreu », « nefesh signification », « Genèse 1
traduction » — des centaines de requêtes où le site est légitime, et qui
cumulées valent plus qu'une place lointaine sur le mot le plus disputé.

Et le facteur qui décide vraiment n'est pas dans ce dépôt : ce sont les **liens
entrants**. Aucune ligne de Rust ne les fabrique.

## 8 nonies. Le compte, et ce qu'il porte — le 26 août 2026

**Le backend de l'app portait déjà tout** : OAuth chez trois fournisseurs,
sessions, rafraîchissement, surlignages, position de lecture. Le site n'avait
qu'à s'y brancher — et c'est ce qui donne **un compte unique aux deux
plateformes** : le lecteur qui a surligné sur son iPhone retrouve ses marques
ici parce que c'est le même serveur qui a délivré les deux sessions.

### Le jeton n'entre jamais dans une page

C'est la Lambda du site qui échange le code et appelle le backend ; la session
repart dans un cookie **`HttpOnly`**, qu'aucun script de la page ne peut lire.

Le backend autorise pourtant `allow_origins = ["*"]`, donc le navigateur
*pourrait* l'appeler directement. **On s'en garde** : un jeton posé dans
`localStorage` est lisible par n'importe quel script chargé ensuite — une
dépendance compromise, une extension, une injection. Le prix est un aller-retour
de plus vers notre propre serveur, et il est faible.

Les trois routes qui *agissent* — `aller`, `retour`, `partir` — sont posées
**avant** le routeur de Leptos, comme l'association d'app : elles écrivent des
en-têtes, ce qu'une page ne fait pas. Une fonction serveur ne peut pas poser de
`Set-Cookie` sur une réponse qu'elle ne compose pas.

### PKCE, et ses trois détails de forme

Le code d'autorisation traverse le **navigateur du lecteur** : barre d'adresse,
historique, journaux d'un proxy. Sans PKCE, qui l'intercepte l'échange.

Trois détails, et chacun casse l'échange en désignant le mauvais coupable :

- **`S256`, pas `plain`** — on envoie l'empreinte à l'aller, le secret au
  retour ;
- **base64url, pas base64** — `+` devient une espace dans une adresse, `/` y
  ouvre un segment ;
- **sans remplissage** — un `=` laissé en place fait refuser l'échange par un
  message qui parle de *code invalide*.

Le vecteur de la RFC 7636 les tient tous les trois. C'est le seul cas dont on
connaisse la réponse d'avance, donc le seul qui vaille.

### Où en est chaque fournisseur

| | |
|---|---|
| **Google** | **en place** — son client est déjà en « Application Web » chez le backend ; il suffit d'y déclarer `https://ontbible.com/fr/compte/retour` |
| **Apple** | Services ID **créé** — `com.labibleont.ont.webapp` —, mais le backend ne sait pas encore s'en servir |
| **GitHub** | **en place** — l'application existante accepte plusieurs adresses de retour |

Le README du backend l'avait prévu, mot pour mot : « [le Services ID] ne
redeviendra nécessaire que le jour où une version web signera des comptes ».

#### Apple et GitHub demandent un travail côté backend, Google non

**C'est le point qu'on ne voit pas en déclarant les identités**, et il tient à
une ligne de `providers.rs` :

```rust
("client_id", credentials.client_id.as_str())
```

**Un seul `client_id` par fournisseur.** Pour Apple c'est l'App ID
`com.labibleont.ONT`, qu'exige le flux natif — et un navigateur veut le Services
ID. Le backend doit donc apprendre à distinguer les deux flux avant qu'Apple ne
puisse servir ici ; sans ça, l'échange rend `invalid_grant`.

**GitHub n'a pas ce problème — et c'est une erreur qu'il faut raconter.**

On avait écrit ici que son portail n'accepte qu'une adresse de retour par
application, donc qu'il en fallait une seconde. **C'est faux** : le champ
s'appelle « Authorization callback URLs », au pluriel, avec un bouton « Add
more ».

Le site emploie donc l'application existante — même identifiant
`Ov23liKe17kibtPWeUE1`, même secret côté backend, une adresse de retour de plus.

Ce qui vaut d'être retenu n'est pas l'erreur mais sa **propagation** : elle a été
transmise à la session du backend, qui l'a bâtie de bonne foi dans son code, une
variable Terraform, un export de script, sa documentation et son README — et
jusqu'à une phrase exacte mais inutile, « aucune API ne crée une OAuth App ».
Rien n'était à créer.

La contrainte était peut-être vraie autrefois ; le portail a changé, et rien ne
le signalait. **Une contrainte de plateforme qu'on se transmet entre sessions
doit être datée ou revérifiée** — vérifier tenait à un clic sur une page que deux
sessions décrivaient sans la regarder.

**Google n'a pas ce problème du tout**, et c'est pour ça qu'il est le premier :
son client est déjà de type « Application Web », et le même sert à l'app et au
site. Il ne lui manque qu'une adresse de retour de plus, ce qui se déclare en
une ligne sans toucher à un dépôt.

C'est la raison de l'ordre — pas un goût.

**Un fournisseur non déclaré n'affiche pas son bouton.** Mieux vaut une voie de
moins qu'une voie qui mène à une erreur du fournisseur, où le lecteur ne peut
rien faire. Et un test tient l'accord entre ce que la page propose et ce que la
route sait faire : les deux listes vivent dans deux modules — l'une doit voyager
jusqu'au navigateur, l'autre porte les identifiants et reste au serveur.

**Un identifiant client n'est pas un secret** : il voyage en clair dans l'adresse
d'autorisation. C'est le *secret* client, qui ne quitte pas la Lambda du backend,
qui protège l'échange.

### Les surlignages — le contrat, et son piège

**L'appariement se fait par `(chapter_id, verse)`, pas par `id`.** Le backend
apparie sur sa `sort_key`, et deux conséquences n'apparaissent dans aucune
signature :

- deux couleurs ne coexistent pas sur un même verset ;
- un `id` neuf sur un verset déjà marqué **écrase** au lieu d'ajouter.

Un test le dit, faute de quoi le site croirait avoir deux marques là où le
serveur n'en garde qu'une — et l'écart ne se verrait qu'après un aller-retour.

**Les pierres tombales traversent et ne se dessinent pas**, et les deux moitiés
comptent. Les écarter à la lecture du réseau ferait perdre des suppressions —
l'app l'a payé : « une suppression faite sur un autre appareil n'arrivait jamais
jusqu'à la fusion ». Les garder à l'affichage dessinerait des marques effacées
ailleurs.

**Dernier écrit gagné, strictement.** À égalité d'horodatage le serveur garde sa
version, et le backend explique pourquoi : « deux appareils dont les horloges
concordent à la milliseconde près sont plus probablement le même écrit rejoué
qu'un vrai conflit ».

### Le dessin distingue trois états

| état | signe | pourquoi |
|---|---|---|
| **surligné** | un fond coloré, opacité 0,38 | une marque **durable**, que le lecteur a posée |
| **sélectionné** | un pointillé d'or | un état **passager** de son doigt |
| **ni l'un ni l'autre, pendant une sélection** | opacité 0,32 | « on ne marque pas le verset désigné, on efface le reste » |

Les confondre a un coût nommé par l'app : un fond sur une sélection **ferait
croire qu'on vient de surligner**.

### Ce que le compte ne change pas

La lecture. Le corpus, le lexique et le verset du jour sont là sans lui, et le
resteront. **Ce n'est pas une politesse, c'est une conséquence** : le backend
note que « les surlignages et les notes d'un lecteur de Bible, rattachés à une
identité, révèlent des convictions religieuses — article 9 du RGPD ». Un site qui
exigerait un compte pour lire ferait de cette lecture une donnée.

Et l'on ne garde que la **référence** d'un verset, jamais son texte : le corpus
est déjà là. La granularité est le verset et non un décalage de caractères —
« une révision du texte déplacerait les caractères et rendrait le surlignage
faux, alors qu'un numéro de verset reste juste ».

### Avant d'allumer un fournisseur, le sonder

`./scripts/sonder-les-fournisseurs.py` compare ce que le site déclare à ce que
le backend **sert vraiment**, sur l'origine `webapp`.

Il existe parce que le bouton GitHub a été allumé en production le 30 août 2026
alors que le backend rendait `503 fournisseur non configuré` : le lecteur
partait chez GitHub, autorisait, revenait, et tombait sur une erreur où il ne
pouvait rien faire.

**Aucune garde du site ne pouvait le voir.** `disponible` décide ce que la page
affiche, `identifiant_client` ce que la route sait faire, et un test tient les
deux d'accord — mais les deux vivent ici, et c'est la configuration du backend
qui décide. D'où la règle : *une garde du site ne peut pas voir la configuration
d'un service qu'il appelle ; seule une sonde contre le déployé mesure ce qui
tourne, tout le reste mesure ce qu'on a écrit.*

Et la règle pratique : **la sonde fait partie de l'allumage, pas de la
vérification d'après.**

Elle porte un **témoin positif** — Google, dont on connaît la réponse — et
refuse de conclure s'il tombe. Sans lui, deux `503` se lisent « le chemin webapp
est cassé » ; avec lui, « le chemin fonctionne, ce sont ces deux-là qui
manquent ». C'est la parade au défaut voisin du même jour : un `grep` sur la page
servie n'avait rien trouvé — exactement ce qu'on voulait lire — alors qu'il ne
pouvait rien trouver, butant sur les marqueurs d'hydratation de Leptos. **Une
mesure qui confirme ce qu'on espère doit être éprouvée par un cas dont on connaît
la réponse.**

Dernier piège : l'origine ne passe **pas** par l'en-tête `Origin`, c'est un champ
du corps JSON. Une sonde qui l'omet retombe sur `app` et mesure six fois le
mauvais chemin — une session s'y est fait prendre le jour même et concluait que
tout allait bien.

### Ce qui reste

- **poser `APPLE_SERVICES_ID`** dans `backend/terraform/oauth.env` (hors dépôt),
  puis `./scripts/deployer-backend.sh` — le câblage Terraform existe déjà, seule
  la valeur manque, et son absence traverse le déploiement en silence ;
- **ajouter l'adresse de retour du site** aux « Authorization callback URLs » de
  l'application GitHub existante ;
- la **position de lecture** — le backend la porte, le site ne la suit pas
  encore. C'est dans `SyncDuBackend::pousser` qu'elle entrera, où la clé est
  aujourd'hui omise plutôt que mise à `null` ;
- l'action **Image** est faite — `design/image_de_partage.rs`, un carré de
  1080 px composé sur un `<canvas>`. Ce qui reste d'elle est plus bas, au
  §8 undecies : le clic n'a jamais été déclenché par une main.

## 8 decies. Trois contrats arrêtés, et rien de construit — le 11 septembre 2026

Ce qui suit n'est **pas** dans le code. Ce sont des accords passés avec les
sessions voisines, dont la moitié attend une branche de l'app. Ils sont ici
parce qu'ils ont coûté une journée à établir et qu'ils se perdraient dans des
messages : une décision qu'on redérive est une décision qu'on retrouve
différente.

### Le manifeste du corpus porte **deux** nombres, et on les confond

C'est le piège le plus coûteux de la journée, et il se retend tout seul :
**deux fichiers portent presque le même nom.**

| fichier | qui l'écrit | ce qu'il porte |
|---|---|---|
| `dist/manifest.json` | le pipeline | `schema: 1`, `contrat: 3` |
| `/corpus/manifeste.json` | **ce dépôt** | `schema: 2`, `contrat` recopié |

La liseuse récupère `ontbible.com/corpus/` — **le nôtre** — et compare **notre**
`schema` au sien, en égalité stricte. Le `contrat` du pipeline ne l'atteint
jamais.

- **`schema`** est le numéro de compatibilité du **fil**, copropriété de
  `corpus-publie.py` et des deux liseuses. Il se monte **délibérément**, dans le
  même lot qu'une version de liseuse qui sait lire la nouveauté. Il vaut 2
  depuis la 1.0.3, où l'accentuation a changé de nom sur le fil.
- **`contrat`** suit `CONTRAT_DES_NOEUDS` du pipeline. Il se **recopie**, à côté
  et jamais à la place, et il est **omis** quand le pipeline se tait.

D'où la distinction qui manquait, et elle vaut partout :

> **Une valeur dont l'unique devoir est de *suivre* une autre se recopie.**
> **Une valeur *copropriétaire* de deux parties se garde par une mesure.**

**Et la garde porte sur le contenu, jamais sur l'attestation.**
`verifier_les_types_emis` parcourt `books/`, `glossary.json` et `shemot.json`,
et refuse tout type de nœud hors de `TYPES_DE_NOEUDS_CONNUS` — figée **à côté**
de `SCHEMA_DU_MANIFESTE`, les deux ne bougeant que dans le même commit. La
raison est mécanique : la variante `Renvoi` vit déjà dans le schéma de `dev`
**sans** le champ `contrat`. Une garde sur la déclaration aurait laissé passer
exactement le cas qu'elle prétend couvrir.

### `/corpus/` est un format public — prévenir Pinkha

**Décidé par Gloire le 16 décembre 2026.** Pinkha lit `/corpus/` pour insérer
des versets ONT dans ses notes. C'est le premier client hors des trois dépôts,
et l'ONT s'engage à ne pas le casser. Pinkha lit le manifeste puis
`livres/<id>.<empreinte>.json`, garde des références `{livre}/{unité}?v=…`, met
un lien vers `/fr/webapp/…`, et refuse un `contrat` qu'il ne connaît pas.

**Prévenir la session « Pinkha » (`SendMessage`) avant tout changement qui
touche :**

- la forme du manifeste ou des nœuds ;
- les identifiants de livres et d'unités ;
- les chemins sous `/corpus/` ;
- la forme `{livre}/{unité}?v=` ;
- les liens `/fr/webapp/`.

**La garde est `corpus-publie.py --forme`** (#275), dans `eprouver.yml` et à
chaque publication. Elle compare le corpus à `scripts/forme-du-corpus.json` :

- un champ ajouté sous un `schema` ou un `contrat` immobile fait **refuser** la
  publication ;
- quand un numéro monte, on relève la forme dans le même lot
  (`--relever-la-forme`), et on prévient Pinkha.

### Deux types de nœuds arrivent, avec leur rendu déjà arbitré

`renvoi` et `reference` sont sur une branche de l'app. **Le jour où ils
atteignent `dev`, la publication du corpus se refusera** — c'est le
comportement voulu, et il faut les ajouter avec leur rendu dans le même lot.

```json
{"t":"renvoi","v":"…","cible":"<id de chuqqah>"}
{"t":"reference","v":"*Genèse* 9:27","livre":"Genèse","systeme":"recu",
 "chapitre":9,"portee":{"t":"verset","n":27},
 "cible":{"livre":"bereshit","unite":"bereshit-9","verset":8}}
```

`portee` a trois variantes — `chapitre`, `verset{n}`, `plage{premier,dernier}`.
`cible` est **omis** quand le livre visé n'est pas traduit : 707 des 915
références en ont une.

**Arbitré par l'auteur le 11 septembre, et ça ne se devine pas :**

- **ambre du renvoi et soulignement pointillé**, la même apparence pour toutes,
  résolues ou non. Celles qui ne mènent nulle part répondent par un message
  nommant le livre — « Ésaïe n'est pas encore traduit » ;
- **le verset visé se désigne à l'arrivée**, pas seulement s'atteint. « Arriver
  dans une unité de trente versets sans que rien ne marque celui qu'on venait
  chercher, c'est arriver nulle part » ;
- **un renvoi empile, il ne remplace pas** : le retour rend le passage d'où l'on
  vient, à sa hauteur de défilement. Ici c'est l'historique du navigateur, donc
  gratuit — côté app il a fallu distinguer deux gestes que le routeur
  confondait.

### Le publieur des langues sources — le contrat, pas le code

`dist/sources/` n'existe que sur `device`. Le publieur reste **à écrire**, et
délibérément : l'écrire contre une forme qu'on ne peut pas faire tourner est la
faute de la journée. Le contrat, lui, est arrêté avec la session macOS.

| | |
|---|---|
| adresse | `ontbible.com/sources/…`, **jamais sous `/corpus/`** |
| cache | un an, `immutable` — le nom porte le contenu |
| invalidation | bornée à `/sources/*`, jamais mêlée à `/corpus/*` |
| `sha256` | l'empreinte **pleine** des octets, intacte |
| `genere` | vérifié par `verifier_la_date`, jamais réécrit |

Les cycles de vie sont distincts — un témoin grec ne change pas quand un
chapitre est corrigé —, et les mêler dans une même invalidation ferait
retélécharger l'un à chaque publication de l'autre.

**Le manifeste publié est celui du pipeline, transformé dans une seule
dimension — les `chemin` — et dans aucune autre.**

**Le nom publié porte une tranche du `sha256` déjà présent**, jamais un hachage
neuf : il n'y a ainsi qu'**une seule empreinte dans toute la chaîne**, et le nom
n'en est qu'une présentation. C'est la seconde normalisation évitée par
construction plutôt que par discipline.

Et parce que le nom dépend d'un hachage *déclaré*, le publieur **recalcule le
`sha256` des octets qu'il publie et le compare au déclaré**, refusant en cas de
désaccord. Ce n'est pas une seconde normalisation : c'est une vérification qui
ne sert qu'à rougir, et dont le résultat n'est écrit nulle part. Elle attrape
ici, avant publication, ce que le client attraperait après téléchargement.

**Ne pas tronquer ces empreintes-là.** Les douze signes de `corpus-publie.py`
sont un **détecteur de changement** (`connus[local] != entree.empreinte`) ; le
`sha256` des sources est une **vérification d'intégrité** sur les octets reçus.
Tronquer le premier est sans conséquence, tronquer le second en a une. Garder
les deux chemins séparés plutôt que de paramétrer une longueur : un
`tronquer=True` finit par être passé à l'envers.

## 8 undecies. La webapp — porter le design system de l'app

**Le 21 septembre 2026, l'auteur a rouvert la liseuse en entier :**

> « tu sais quoi je pense qu'on va recommencer la partie lecture de zéro, je
> veux pas juste une section lire, je veux une section **Webapp** finalement
> — et tu vas communiquer avec iOS pour avoir TOUT son design system. Je veux
> que la webapp soit **identique en tout point** à l'app iOS : icône, design
> system, DA, feature, tout. Je veux que l'user ait l'app iOS, mais en webapp. »

Et la division du travail, dans le même souffle : « taffe avec **iOS** pour la
version responsive et avec **macOS** pour la version desktop ».

Ce qui suit est la **première pièce** : les couleurs. La typographie, les
métriques, les composants, la navigation et l'icône viennent après.

### On n'a pas recopié quatre-vingts couleurs — on les a demandées

`ONTColors` n'est pas une table de constantes. C'est un **enum de fonctions du
thème**, et onze de ses vingt rôles calculent : `melange(_:vers:part:)`, des
opacités, des dérivations. Un extracteur qui aurait lu le source aurait rendu
les neuf constantes justes et les onze autres **fausses avec l'air d'être
bonnes** — le pire des deux.

`scripts/jetons-de-l-app/` est donc un exécutable Swift qui **importe**
`ONTDesignSystem` et interroge chaque fonction. `scripts/porter-les-jetons.py`
le lance et écrit `style/jetons.css` : vingt rôles, quatre thèmes, plus un
rôle déduit — quatre-vingt-quatre variables.

Ce n'est **pas** une étape de CI : il demande Xcode, que les coureurs Ubuntu
n'ont pas. La sortie est commitée et se régénère à la main quand l'app bouge.

### Le témoin, et pourquoi il est le seul contrôle qui prouve quelque chose

`mystique` est né dans ce dépôt et a été transposé dans l'app en août. Il doit
donc **revenir identique** — c'est le seul cas de toute la chaîne dont les deux
dépôts connaissent la réponse d'avance. Neuf jetons sont comparés à chaque
passage, et ils reviennent 9/9.

Le témoin est **gelé dans le script**, et ce n'est pas la transcription que ce
script combat. Une transcription est une valeur qu'on recopie et qui doit
suivre sa source ; celle-ci est un **point fixe** qui ne doit jamais bouger.
La première version les relisait dans `main.css` — elle ne le peut plus, puisque
`main.css` prend maintenant ses couleurs de `jetons.css`, c'est-à-dire de la
sortie du script. **Un contrôle qui vérifie sa propre sortie ne peut plus
rougir.**

### Le rôle que l'app n'a pas, et le prix de le déduire

Le site porte **trois** niveaux de surface — `nuit`, `surface`, `surface-haute`
— l'app en porte **deux**. Le troisième est celui des cartes, des feuilles et
du bouton de réglages ; huit composants s'en servent.

Il se déduit d'un pas de plus dans la direction que l'app donne déjà :
`surface` s'écarte du fond, `surface-haute` s'en écarte d'autant encore. La
direction s'inverse d'elle-même selon le thème.

**Le prix est mesuré, et il est d'un point.** Sur `mystique`, la déduction rend
`#34171F` là où la rampe à 343° portait `#35151E` — sous le seuil de perception,
et du même ordre que l'écart que la rampe s'accorde déjà à elle-même. On a
préféré une règle qui vaut pour les quatre thèmes à une valeur juste pour un
seul.

### Le défaut passe en tête de la feuille, et ce n'est pas cosmétique

`:root` et `[data-theme='…']` ont **la même spécificité**. À égalité, c'est
l'ordre de la feuille qui tranche — le piège de `Bloc` et de `max-w-mesure`,
rejoué un étage plus bas.

Le bloc du défaut porte les deux sélecteurs, pour que la page se peigne sans
JavaScript. Écrit en **dernier**, il gagnait donc contre les trois autres sur
l'élément racine : le site restait sur sa nuit quel que soit le thème demandé.

**Le défaut s'est vu exactement comme le §8 sexies l'annonce : quatre aperçus
sortis identiques à l'octet près.** Sans cette comparaison on serait allé
chercher la panne dans le signal, dans l'hydratation ou dans l'attribut — trois
endroits où il n'y avait rien.

### Le thème ne vaut que dans la liseuse

**Arbitré par l'auteur le 21 septembre 2026, devant trois rendus de l'accueil.**
La liseuse encaisse les quatre peaux ; l'ouverture, non.

La cause est dans la rampe. `--color-aubergine` est **la marque**, donc elle ne
suit aucun thème — une enseigne ne change pas de couleur parce que le lecteur a
baissé la lumière. Le massif, la voûte et le portail sont dessinés avec elle.
Sur les deux peaux sombres ils tiennent ; posés sur du parchemin, le massif
devient une forme violette sur de la crème, et « C'est un Temple », qui est en
or, disparaît dans son fond.

Les deux autres voies ont été écartées devant lui :

- **redessiner l'ouverture par thème** ferait de la nuit d'aubergine — trouvée
  en trois essais, §5 — un thème parmi quatre ;
- **n'offrir que les deux peaux sombres** laisserait le lecteur qui lit sur
  parchemin ne pas le retrouver, c'est-à-dire l'écart que ce chantier ferme.

**La recherche n'en est pas**, bien qu'elle rende du corpus : elle porte une
ouverture, avec le même massif, et un bouton « Chercher » en or qui disparaît
sur du clair. La règle n'est donc pas « les pages qui montrent du corpus » mais
« les pages du lecteur » — et celles-là ont un fil d'Ariane, pas une ouverture.

Le départage se lit d'ailleurs dans le code sans aucune table : **les cinq pages
de la liseuse sont exactement celles qui emploient `PageDeLecture`.**

#### La peau suit la vue, et non l'URL

La première version consultait `use_location().pathname` et comparait à une
table de préfixes. **Elle a été prise en défaut avant d'être livrée**, par un
banc qui charge le site dans un cadre de même origine et clique un lien à sa
place — le seul moyen d'agir sur la page sans main sur l'écran :

```
 6 s  url=/fr  peau=—      titre=Le cosmos hébreu n'est
14 s  url=/fr  peau=—      titre=Le cosmos hébreu n'est   ← clic sur « Lire »
16 s  url=/fr  peau=clair  titre=Le cosmos hébreu n'est
20 s  url=/fr  peau=clair  titre=Le cosmos hébreu n'est
```

L'accueil porte la peau de la liseuse, et il la garde — exactement le rendu qui
venait d'être écarté.

`PeauDeLaLiseuse` est donc **montée par `PageDeLecture`** : elle pose l'attribut
en arrivant, le retire en partant. Un montage suit la vue par construction,
donc l'attribut ne peut plus exister sans que la page de lecture soit à l'écran.

**Et il ne faut pas faire dire au banc plus qu'il ne dit.** La cause exacte du
défaut n'est pas établie : sur la version corrigée, il n'obtient plus aucune
navigation du tout, ni vers la liseuse ni vers une page d'édition, sur vingt
secondes de relevé. Un clic synthétique dans un cadre ne pilote pas ce routeur ;
il permet seulement d'observer.

Ce qui est établi suffit, et tient en deux lignes : l'accueil **a été vu**
portant `clair` ; il ne peut plus l'être. La seconde propriété ne dépend
d'aucune hypothèse sur le routeur — elle est vraie par construction, pas par
mesure, et c'est pour ça qu'on la préfère.

### La peau se pose avant le premier rendu

Le thème vit dans `localStorage`, que le serveur ne voit pas : il rend toujours
`mystique`. Un lecteur qui a choisi `parchemin` recevrait donc une nuit, puis du
papier une fois le WASM hydraté — **un éclair de noir sur une page claire, à
chaque navigation**.

`app.rs::PeauAvantLePremierRendu` pose un script synchrone dans l'en-tête. Il
bloque l'analyse du document, donc il s'exécute avant que `<body>` n'existe :
l'attribut est là avant la première peinture. C'est le seul script en clair du
site, et il ne fait que ça.

Un cookie aurait rendu le bon thème dès le premier octet, script compris. Il a
été écarté : il coûte une écriture d'en-tête sur des réponses que les pages ne
composent pas, et une **seconde mémoire** à tenir d'accord avec celle qui porte
déjà les trois autres réglages.

**Les quatre noms viennent de `Theme::attribut`**, jamais d'une liste recopiée
dans le script : un thème renommé ferait autrement retomber le lecteur sur le
défaut sans qu'aucune erreur ne le dise.

### Une pastille ne décrit pas sa peau, elle la porte

Chaque pastille du sélecteur porte **son propre `data-theme`** et prend ses
couleurs dans `var(--ont-*)`. C'est un échantillon vivant, pas une couleur
écrite à la main qui mentirait au premier thème retouché.

Le détour par `--color-*` ne marcherait pas, et c'est mécanique : **une
propriété personnalisée se résout une fois**, sur l'élément qui la déclare, puis
s'hérite déjà substituée. `--color-nuit` étant déclarée sur `:root`, elle vaut
le fond de la page partout dans le document — y compris sous un `data-theme`
différent. On vise donc `--ont-*` directement.

### Les gardes de contraste ont refusé, et elles avaient raison

Elles lisaient treize littéraux dans `main.css`. Ils n'y sont plus. **Elles se
sont arrêtées** au lieu de mesurer autre chose — leur relevé exigeait un
hexadécimal, il a trouvé `var(--ont-background)`. Une garde qui aurait « suivi »
la variable aurait mesuré la palette du défaut en croyant mesurer les quatre.

Elles lisent maintenant `jetons.css`, **par le nom de rôle de l'app** — `ink` et
non `encre` — et sur les quatre thèmes. Et elles composent les couches
translucides sur leur fond : `inkSoft` vaut `#E0DBD4AB` sur `sombre`, c'est-à-
dire l'encre à 67 %. Prise pour `#E0DBD4`, elle mesurerait 13,3:1 là où le
lecteur en voit 6,5.

#### Ce qu'elles ont trouvé, et qui n'est pas réglé

Le site tient **6,4:1** sur son fond de page — pas AA, qui s'arrête à 4,5 : le
plancher du kératocône de l'auteur. `mystique` le tient partout. Les trois
palettes portées, non. Relevé le 21 septembre 2026, sur le fond de page :

| | parchemin | clair | sombre | mystique |
|---|---|---|---|---|
| `accent` | **3,12** | **3,39** | 9,83 | 10,42 |
| `inkSoft` | **4,62** | **4,61** | 6,51 | 6,50 |
| `accentuation` | 8,11 | 8,81 | **6,16** | 6,54 |
| `shem` | 9,57 | 10,40 | **6,14** | 6,51 |

**L'or sur du clair est le vrai sujet.** `#A6874F` sur du parchemin donne
3,12:1 — sous AA, et loin des 6,4 d'ici. Sur le site il porte les titres de
section en capitales espacées à 16 px, c'est-à-dire du texte courant. Ce n'est
pas une dette d'ornement.

Elle n'est **pas corrigée ici**, et il faut dire pourquoi : ces valeurs sont
celles de l'app, et la corriger d'un seul côté ferait exactement la divergence
que le portage existe pour empêcher. Elle est relevée, signalée à la session
iOS, et tenue par un cliquet à double sens — une valeur qui s'améliore fait
échouer le test aussi, pour que la dette inscrite descende avec le défaut.

### Ce que les deux sessions voisines ont donné

**iOS** (`hebrew-strong-number-conflicts`) tient le responsive :

- le Dynamic Type n'est pas un réglage de confort dans cette app — l'auteur
  monte le curseur **pour voir**. Le réglage doit exister dans la page, en
  `rem`, jamais en `px` figés sur le corps.

  Ce paragraphe ajoutait « sur le web il n'y a pas d'équivalent système qui
  remonte ». **C'était faux, mesuré le 10 décembre 2026** : sur iOS, Safari
  donne à `font: -apple-system-body` la taille du réglage « Taille du texte »
  — 17 px par défaut, 23 au plus grand cran ordinaire, 53 au plus grand
  d'accessibilité. Le script d'avant-rendu (`app.rs::script_de_la_peau`) en
  tire le rapport à 17 et l'applique à la racine : au défaut, le site est
  identique au pixel ; au-delà, tout suit, comme l'app. **Sur écran tactile
  seulement** — le Safari du Mac rend 13 px, et le site y rétrécirait.

  ==Une impossibilité qu'on se transmet entre sessions doit être datée ou
  revérifiée== — c'est la leçon de GitHub au §8 nonies, rejouée ici ;
- la bonne question n'est pas « 17 pt ou 21 px » mais « le lecteur peut-il
  agrandir, et jusqu'où la mise en page tient-elle ». **C'est un test, pas un
  jeton** — et la décision « la mesure se hache à 34 rem », prise à une seule
  taille, est à refaire au cran maximal ;
- les feuilles sont le point de friction : ce qui est une `.sheet` sur iPhone
  n'a pas d'équivalent dans un navigateur. La question à lui poser est **ce qui
  doit rester modal**, pas comment c'est fait.

**macOS** (`mac-sidebar-ipad-alignment`) tient le bureau :

- `ONTPlateformes.swift` ne contient **que** des accidents de SwiftUI, par
  construction — son en-tête pose que les vraies décisions n'y entrent pas. Un
  seul mérite d'être transposé pour de bon : `ontSansCapitaleAutomatique`, qui
  est un accident sur Mac mais existe vraiment sur le web mobile
  (`autocapitalize` dans un champ de recherche) ;
- **ne pas copier sa barre latérale.** Le Mac la dessine à la main parce qu'il
  y a été forcé — la sélection sortait à l'accent du système, ⌘= ne changeait
  rien, la largeur n'était pas déclarable. **Aucun des trois n'existe sur le
  web.** iOS et iPad emploient `TabView(.sidebarAdaptable)` ; le site est plus
  proche de l'iPad, qui n'a pas eu à contourner. Ce qu'il y a à prendre sont
  ses **mesures**, relevées sur Craft au pixel dans `BarreLateraleONT.swift` ;
- **le compte va en bas, épinglé, hors du défilement.** C'est la place
  qu'Apple Music lui donne, et ce n'est pas arbitraire : le compte n'est pas une
  destination parmi les livres, c'est **qui regarde**. Sur un corpus complet,
  une dernière section le mettrait à soixante-dix livres de là ;
- `readingWidth 700` borne la prose, `pageWidth 850` borne une page — listes,
  cartes, réglages. « Une liste ne se lit pas comme une phrase : l'œil n'y court
  pas d'un bout à l'autre, il saute d'un intitulé à sa valeur. » **La leçon
  n'est ni l'une ni l'autre valeur : c'est qu'il en faut deux.** Le site n'en a
  qu'une, et c'est là qu'il faut commencer.

### La seconde échelle — le corps du texte

**L'app en porte deux, et son code dit pourquoi en nommant l'auteur :**

> Un lecteur atteint de kératocône monte le corps du texte très haut pour lire,
> et n'a aucune raison de faire enfler du même geste une barre latérale qui lui
> mangerait la place où ce texte s'affiche.

| | l'app | le site |
|---|---|---|
| l'interface | ⌘+ / ⌘−, sept crans de 0,85 à 1,50 | le zoom du navigateur |
| le corps du texte | un curseur, **11 à 28**, défaut 19 | `--lecture` |

Le site n'avait que la première — et par chance elle était déjà juste : la
feuille est tout entière en `rem`, donc la taille de police par défaut du
navigateur et son zoom commandent déjà, ce qui est le rôle que `@ScaledMetric`
tient là-bas.

**C'est la même leçon que `readingWidth 700` contre `pageWidth 850`, et elle est
arrivée deux fois le même jour : le site a un réglage là où l'app en a deux.**

`--lecture` vaut `corps / 19`. Au défaut il vaut 1, donc `calc(x * 1)` rend `x`
— mesuré : l'aperçu du cran par défaut est **identique à l'octet** à celui
d'avant le portage. Une taille absolue aurait demandé de choisir laquelle, et le
site en a deux : la prose à 21 px, le corpus à `--text-lg`.

Il n'est lu que par `.liseuse`. Ni la navigation, ni le fil d'Ariane, ni le
panneau lui-même ne bougent — **c'est la moitié du sujet, et c'est la moitié
qu'on oublie.**

#### L'amplitude réelle est un facteur 9,6, pas un réglage de confort

Relevée par la session iOS, vérifiée ici contre la table publiée d'Apple pour
`.body` : le curseur et le Dynamic Type se **multiplient**.

```
le plus petit   11 × 0,82  =   9,1 pt
le défaut       19 × 1,00  =  19,0 pt
le plus grand   28 × 3,12  =  87,3 pt
```

Ce qu'il faut en retenir n'est pas les bornes mais le rapport : **à 87 pt, une
mise en page à deux colonnes n'existe plus**, et la comparaison de l'accueil est
la pièce qui porte tout le site. Une épreuve de typographie se fait donc aux
**deux bouts**, jamais au milieu.

### Les sept fontes de lecture

Le site n'en offrait aucune, et ce §défendait la décision. Elle était plus
fragile qu'elle n'en avait l'air : **une fonte n'est pas un goût quand on lit
mal.** L'œil qui bute sur une romane à fort contraste ne bute pas sur une
linéale, et c'est mesurable sur la vitesse de lecture, pas sur l'opinion.

Six familles embarquées — Literata, EB Garamond, Spectral, Source Serif 4,
Newsreader, Jost — **en trois coupes chacune**, plus Georgia que le système
fournit. Les trois coupes comptent : l'app note qu'« une famille amputée de son
italique se résout quand même, en pente simulée », et chez nous la
translittération du niveau 3 **est** en italique.

Chaque ligne du menu se compose dans la fonte qu'elle propose — une ligne qui
dit « Spectral » en Literata ne dit rien. Le piège : `[data-fonte='x'] .liseuse`
est une **descendance**, et une ligne de menu porte les deux sur le *même*
élément. Six lignes composaient juste, la septième non.

### La navigation de la liseuse

Le site portait la navigation d'une **édition**. La liseuse porte maintenant
celle de l'app : barre latérale au-delà de `lg`, barre d'onglets en bas en
dessous.

**La règle est venue d'une réserve de la session macOS, pas de son accord :**

> Ma barre est toujours là, et c'est cette constance qui la rend invisible. Une
> barre qui apparaît et disparaît selon la section devient au contraire une
> chose qu'on **surveille**.

D'où : *le passage est un acte du lecteur, pas une conséquence de l'URL* — et le
site a déjà cet acte, c'est le portail de l'accueil.

**Trois destinations, deux absences assumées.** Qahal et Chuqqot ne sont pas de
la chrome à porter, ce sont des fonctionnalités à écrire ; les poser en onglets
vides ferait ce que ce dépôt s'interdit depuis le badge App Store. « Reprendre »
attend la position de lecture (§8 nonies).

Le compte est **épinglé en bas** de la barre latérale : *ce n'est pas une
destination parmi les livres, c'est qui regarde.*

Le bouton « aA » se posait dessus. Le premier calage déclarait la hauteur **sur
la barre** — et une propriété personnalisée n'est visible que de ses
descendants, or le bouton est un frère. Le jeton est sur `:root`, et c'est la
barre qui s'y conforme : le nombre ne décrit plus la géométrie d'un autre
élément, il *est* la géométrie.

### Les surlignages — une dette payée sans qu'on la répare

Le site portait les cinq pastels **de jour** de l'app, posés sur une nuit
d'aubergine. Sa garde inscrivait la dette avec son propre diagnostic — « ce sont
les six couleurs à la fois : soit l'opacité, soit un marquage qui s'ajusterait
au fond réel. Un chantier, pas un correctif ».

**Le chantier était fait ailleurs.** L'app a rendu `highlight` fonction du
thème, avec une palette de nuit à teinte et saturation conservées.

| | avant | après |
|---|---|---|
| `ink` | 4,01 | **7,77** |
| `inkStrong` | 5,38 | **10,42** |
| `inkSoft` | 2,29 | **4,43** |
| `accentuation` | 2,30 | **4,46** |
| `accent` | 3,67 | **7,10** |
| `shem` | 2,29 | **4,44** |

> ==C'est le meilleur argument qu'on ait pour ce portage : il ne tient pas
> seulement les deux dépôts d'accord, il **rapporte les corrections du
> voisin**.== Personne ici n'a cherché ce gain, personne là-bas ne savait que le
> site en avait besoin.

### L'icône et les rayons

Le fond de `ONT.icon` est `display-p3:0.23945, 0.11440, 0.14897` — converti en
sRGB, **exactement `#421B26`**. Les deux dépôts y étaient d'accord sans le
savoir. La composition, non : la montagne occupe 66,7 % du côté chez elle contre
72 ici, et elle est **remontée de 3,66 %** — une montagne centrée
géométriquement paraît basse, sa masse étant en bas.

Les quatre rayons d'`ONTRadius` sont des jetons. Celui de la feuille valait
l'épreuve : *« à 22, la carte du Mac se lisait comme une boîte de dialogue, pas
comme une feuille »* — et le panneau « aA » du site était à 22.

### L'écran de lecture, porté le 29 septembre 2026

Il composait encore comme une page d'édition. Cinq écarts, tous relevés dans
`ChapterView.swift` et `ONTTypography.swift`, jamais à l'œil.

| | l'app | le site, avant |
|---|---|---|
| interligne du verset | celui du corps | `leading-loose`, soit **2** |
| barre du haut | pastille de renvoi + « aA », en verre | fil d'Ariane + « aA » flottant en bas |
| en-tête d'unité | français *italique* · hébreu · renvoi, puis **filet d'or** | le renvoi seul, sous le nom ONT |
| titre d'unité | `chapter.title` — « Bereshit 3 » | le registre — « Chapitre 3 » |
| intertitre | corps **× 1,25**, Jost SemiBold, **`brandInk`** | le palier d'édition, `inkStrong` |

**L'interligne était une contradiction du site avec lui-même** : le §5 mesure
1,68 et dit pourquoi — *plus le corps grandit, moins il a besoin d'air
proportionnel*. Le verset compose **au-dessus** du corps, il en demandait donc
moins. La lecture suivie avait déjà été corrigée pour cette raison exacte ; le
mode d'étude était resté.

**La barre est deux capsules qui flottent, pas un bandeau.** C'est le dessin
d'iOS 26, et il se lit dans le Swift plutôt que sur une capture : `.ontVerre(dans:
Capsule())` est posé sur la pastille elle-même. La pastille est une **porte**,
comme chez l'app — un lien vers la liste des unités là où elle ouvre un
sélecteur modal.

**« aA » a remonté.** Le site le posait en bas *en croyant copier l'app*, qui
le met en `ONTPlacement.principale`, c'est-à-dire en haut à droite. Le bas
n'était d'ailleurs plus libre depuis la barre d'onglets : deux rustines
tenaient une place que trois objets se disputaient. L'argument d'origine ne
demandait pas « en bas » mais « toujours atteignable » — la barre est `sticky`.

**Le titre d'unité est un revirement**, et sa raison est structurelle : l'app
emploie le registre dans sa **liste** (`stub.label(french:)`) et `chapter.title`
dans son **en-tête**, parce que les deux ne répondent pas à la même question —
une liste dit *lequel*, un en-tête dit *lequel c'est*. « Chapitre 3 » est un
rang, et un rang seul ne nomme rien une fois qu'on est dedans.

**Et le corps a fini par bouger — le 29 septembre 2026, sur sa demande.** Le
verset composait à `--text-lg`, un cran au-dessus des 21 px que le §5 mesure.
C'était le dernier écart de densité avec l'app, qui compose son corpus **au
corps** : les versets d'ici tenaient trois lignes là où les siens en tenaient
quatre.

La règle du §5 — *« il a demandé plus grand deux fois : ne pas redescendre sans
qu'il le demande »* — a été tenue : la question lui a été posée deux fois, et la
ligne n'a bougé qu'après. Elle ne redescend pas **sous** ce qu'il a demandé,
elle y atterrit : 21 px est sa valeur, et `--text-lg` était un supplément que
personne n'avait décidé.

### La feuille de prononciation — le 29 septembre 2026

`dist/prononciation.json` était émis depuis le même pipeline et
`pipeline::PrononciationFile` décrivait déjà sa forme ; le site n'avait ni la
feuille ni le pavé qui l'ouvre.

**Rien n'est composé ici** : le titre et les blocs viennent de
`lexique/prononciation.md`. C'est la règle de l'app, mot pour mot — écrire ici
une explication de la prononciation en ferait une seconde source, qui
divergerait du vault à la première correction. Et ils arrivent en **blocs**,
donc l'or, la terre brûlée et les liens vers les fiches viennent sans rendu.

**Une page, là où l'app a une feuille**, et c'est la seule chose qui change.
Une `.sheet` est modale, sans adresse ; une page se partage, se met en signet,
s'indexe, et le retour du navigateur la referme. La question de la session iOS
était la bonne — *ce qui doit rester modal* — et celle-ci ne demande rien.

Le pavé porte l'**aplat de marque**, `brandInk` avec `onBrandAccent` dessus :
le seul autre emploi de l'aplat est le bouton de connexion, et les deux disent
« ceci n'est pas du corpus, c'est l'app qui te parle ». D'où
`--color-sur-marque-accent`, qui **ne se déduit pas** de `marque-encre` : la
paire s'inverse selon le thème — aubergine sur or, ou or sur nuit.

Il est en **Jost**, pas dans la fonte de lecture : l'app a mesuré que sa fonte
d'affichage, faite pour un titre d'une ligne, disloque ce libellé dès qu'il se
replie — au premier cran d'agrandissement.

### La double mesure — `readingWidth` contre `pageWidth`

La session macOS l'avait désignée comme le point de départ, et la leçon n'est
ni l'une ni l'autre valeur : **il en faut deux**. *« Une liste ne se lit pas
comme une phrase : l'œil n'y court pas d'un bout à l'autre, il saute d'un
intitulé à sa valeur. »* Le site n'en avait qu'une, et un sommaire de soixante-
dix livres composait sur la mesure d'un verset — compteur à trois centimètres
de son titre.

`--container-page: 46rem`, et c'est le **rapport** de l'app qui est repris, pas
sa valeur : notre mesure vaut 38 rem parce que le corps vaut 21 px (§5), et
reporter 850 pt casserait ce lien. `--container-large` garde le sien — la
comparaison de l'accueil, où deux colonnes de prose tiennent côte à côte.

`Bloc` calcule désormais sa classe **en une fois** : à trois prétendants sur
`max-width`, deux peuvent être vrais ensemble, et c'est encore l'ordre de la
feuille qui trancherait. Le piège que son propre commentaire raconte.

### La barre latérale porte le corpus, et « Reprendre » y est

**Le corpus n'était pas un contournement du Mac.** La session macOS déconseille
de copier sa barre, et elle a raison sur le **dessin** : ses trois
contournements — sélection à l'accent du système, ⌘= sans effet, largeur
indéclarable — n'existent pas sur le web. Mais son propre commentaire dit que
l'iPad montre la même chose : *« Sur l'iPad il est toujours visible »*.

Un rayon par corpus **peuplé** — jamais un en-tête suivi de rien, qui
annoncerait un rayon vide. Le pli passe par `<details>`, réponse du web à
`Section(isExpanded:)` : sans JavaScript, au clavier, et il porte son témoin.
Le Mac a dû dessiner le sien parce que le style `sidebar` n'en affiche aucun.

Le corpus défile ; le compte reste épinglé dessous, et c'est maintenant qu'il y
a de quoi défiler que cette place se justifie visiblement.

**« Reprendre » existait déjà, à un composant près.** Le module de navigation
écrivait qu'il manquait parce que « le site ne suit pas encore la position de
lecture ». Il la suit : `retenir_la_position` est appelée à l'ouverture de
chaque unité depuis que le compte existe, et `ma_position` la relit — la page
du compte l'affichait même. C'était vrai à l'écriture du §8 nonies, et c'est
resté écrit après avoir cessé de l'être.

Ce n'est pas une destination de plus : l'app le dit d'un mot — *« les trois
suivantes sont des lieux ; celle-ci est un signet »* — et c'est ce qui lui vaut
sa carte, avant le corpus et détachée de lui.

**Et elle ne demande plus de compte. Corrigé le 2 octobre 2026**, sur décision de
l'auteur. Ce paragraphe disait qu'elle se **tait** sans compte, *lire sans compte
étant le cas normal du site, et « connectez-vous pour reprendre » ferait de la
lecture une chose qu'on mérite.*

L'argument visait le **message**, et il a été appliqué à la **fonctionnalité**.
La retirer entièrement faisait exactement ce qu'on voulait éviter — par omission
au lieu de le dire, ce qui est pire : rien n'avertissait.

> ==Une place gardée sur l'appareil ne demande rien et ne révèle rien : elle ne
> le quitte pas.== Le backend note que les marques d'un lecteur de Bible,
> rattachées à une identité, révèlent des convictions religieuses — article 9 du
> RGPD. Un signet qui n'est rattaché à personne ne porte pas cette charge.

`interface/position.rs` la garde sous `ont.position`, à côté de `ont.lecture` et
séparée d'elle : des réglages se perdent sans conséquence, une place se perd une
fois. Elle s'écrit partout où `retenir_la_position` s'écrit — à l'ouverture d'une
unité, puis à chaque verset franchi.

**Le compte change de rôle : il ne donne plus la reprise, il la transporte.** Des
deux places, la plus fraîche l'emporte, et c'est `updated_at` qui tranche — la
règle du backend reprise telle quelle, les deux sources datant en millisecondes.
Choisir une source qui gagne toujours aurait tort la moitié du temps : le compte
est en retard sur l'appareil qu'on tient, l'appareil est en retard sur celui
qu'on vient de quitter.

Le signal part à `None` des deux côtés — le serveur ne voit pas le stockage du
navigateur — et se remplit après l'hydratation : c'est le patron du bouton
« aA », et il n'y a pas de désaccord.

**Et ça se mesurait mal avant.** `adresse_de_retour()` renvoie vers
`https://ontbible.com/fr/compte/retour` : on ne peut pas se connecter en local,
donc « Reprendre » n'était **jamais** visible sur un serveur de développement.
Une fonctionnalité qu'aucun état local ne rend est du code écrit, pas du code
testé — la règle du §8 quinquies, appliquée à un compte au lieu d'un booléen.

Relevé par le banc du pointeur, profil vidé, sans aucun compte :

```text
page : /fr/liseuse/bible/bereshit/bereshit-3
on va voir /fr/liseuse/bible …
« Reprendre » : PRÉSENTE → …/bereshit/bereshit-3?v=1  « Bereshit 3:1 »
```

Le banc a gagné `?puis=<chemin>` pour ça : charger une page, la laisser écrire,
puis aller voir ailleurs. ==Une place retenue ne se lit pas sur la page qui
l'écrit.==

### Qahal est ouvert, Chuqqot reste fermé — et le partage se mesure

Ce dépôt écartait les deux ensemble, « des fonctionnalités à écrire et non de
la chrome à porter ». Juste pour l'une, faux pour l'autre — et deux minutes
dans `dist/` le tranchaient.

- **Qahal** n'attend rien. L'app le dit : *« structure posée, sans serveur »* —
  le verset du jour, que le site porte déjà et par la même fonction de la date,
  plus l'annonce de ce qui vient. Tout ce qui suppose d'autres lecteurs y est
  **annoncé sans être simulé**, « un faux fil d'activité donnant une idée
  fausse de ce qui existe ». Il ouvre la barre, comme chez elle : la Kenesset
  est le rassemblement des textes, le Qahal celui des lecteurs ;
- **Chuqqot** attend le vault. `dist/chuqqot.json` est bien émis, et ses
  `entries` sont **vides**.

Une phrase de l'app a été refaite plutôt que reprise : elle clôt son annonce
par « la lecture fonctionne entièrement hors ligne », ce qui est faux ici — le
site n'a délibérément pas de *service worker* (§8 quinquies). Ce qu'elle promet
vraiment se dit sans rien perdre : la lecture ne demande aucun compte.

C'est le §8 quinquies pris à l'envers — **une contrainte qu'on se transmet
entre sessions doit être datée ou revérifiée**.

### La webapp a son adresse, et la barre a ses cinq onglets

**Le 29 septembre 2026, l'auteur a resserré la demande** : « je veux un fork de
l'app pour la webapp », « je veux la même tabbar », « je ne veux plus voir
/fr/lire, je veux /fr/webapp, même dans la nav du site ».

#### L'adresse a bougé, et rien de ce qui pointait l'ancienne n'est tombé

`/fr/lire` → `/fr/webapp`. C'était la seule partie risquée :
`/fr/lire/{livre}/{unité}?v=1-3` est **la route des liens partagés depuis
l'app** (§4). Deux garde-fous, et il fallait les deux.

Une **redirection permanente** couvre `/fr/lire` et tout ce qui est dessous,
chaîne de requête comprise — perdre `?v=1-3` rendrait le passage entier là où
le lien désignait trois lignes. Elle rend un **308** et non un 301 : le premier
préserve la méthode, le second autorise le client à retomber en `GET`, ce qui
casserait les fonctions serveur de `/api/`, qui sont des `POST`.

Le fichier d'**association d'app** déclare désormais **deux** chemins. Retirer
l'ancien casserait tous les liens partagés jusqu'ici — ils ouvriraient le site
dans le **navigateur** au lieu de l'app, et le défaut serait silencieux des deux
côtés : iOS ne relit ce fichier qu'à l'installation, Apple le met en cache sur
son propre CDN.

> **Ils ne se périment pas tout seuls.** Un lien partagé vit dans une
> conversation, un signet, un message archivé ; il n'y a pas de date après
> laquelle on saurait qu'aucun ne circule plus. Cette liste ne se raccourcit
> que sur une décision, jamais par ménage.

**Mesuré, et ça a corrigé la session iOS** : c'est **le site** qui sert ce
fichier depuis la bascule des domaines du 13 août — `via: CloudFront`, et
`/llms.txt` répond sur le même hôte. Elle croyait que son backend le servait,
donc que la mise en ligne attendait une revue Apple. Elle n'attend que la fusion
d'ici.

#### La barre porte les cinq de l'app

**La recherche n'est plus un onglet** : elle est un bouton de barre, en haut à
droite, et **sur la Bible seulement** — la place que `BibleTab` lui donne.
L'arbitrage avait été pris dans l'autre sens, sur un argument de la session iOS :
sa barre est une contrainte de plateforme — cinq onglets, Chuqqot prend le
cinquième —, donc le site, qui n'a pas la contrainte, pouvait garder le sien.
L'auteur a tranché autrement, et *une contrainte qui produit le bon dessin reste
le bon dessin*.

**Chuqqot ouvre, avec son écran d'attente.** Ce dépôt l'écartait au motif
qu'« une bannière n'a que deux états justes ». L'argument tombe sur un fait :
**l'app a l'onglet et montre un écran d'attente**. Ce n'est donc pas une branche
qu'aucun état du site ne rend.

Son texte dit **pourquoi** l'écran est vide, et l'app avait payé le défaut que
le site allait refaire : son premier état disait « ils ne sont pas encore
écrits » alors que sept l'étaient. *« Le défaut n'était pas l'écran vide, c'était
l'écran qui mentait. »* Il ne compte pas les chuqqot en attente — « quatorze sont
écrites » se périmerait à la première validation.

#### Trois écrans sortaient de la webapp

Et c'est le défaut que rien ne montre : une destination déclare son chemin dans
la navigation, et la page le rend à sa façon quatre cents lignes plus loin.

| | ce qu'elle rendait | ce qu'un toucher donnait |
|---|---|---|
| **Vous** | `Entete` + `Bloc` | plus de barre, plus de thème, l'en-tête du site vitrine |
| **Rechercher** | un `Hero` plein écran | la même chose, et **causé par la correction du matin** |

La règle du §8 undecies n'a pas bougé et c'est elle qui tranche : **les pages de
la liseuse sont exactement celles qui emploient `PageDeLecture`.** Le thème les
suit alors par construction, sans table de chemins à tenir d'accord.

Le §8 undecies excluait d'ailleurs la recherche du thème, *« elle porte une
ouverture, et un bouton Chercher en or qui disparaît sur du clair »*. L'argument
était juste et il est devenu faux le jour où l'on y est arrivé depuis
l'intérieur de la liseuse.

#### « Vous » refait sur les sections de `YouTab`

Le fond n'était pas un fork, seulement la coquille.

- **les boutons de connexion** étaient cerclés en capitales espacées — la forme
  réservée à une *seconde* voie, pour l'action principale de l'écran. Aplat de
  marque, pleine largeur, empilés ;
- **l'échec s'ajoute à l'explication, il ne la remplace pas.** L'app a payé
  cher : son message effaçait la seule phrase qui dit que le compte est
  facultatif, et un examinateur de l'App Store a cru l'app cassée le 19 août
  2026. Le site avait la même forme sous un autre nom — erreur en tête de page,
  phrase qui rassure quatre écrans plus bas ;
- **le registre entre**, et c'est le plus gros manque. L'app l'a sorti des
  réglages de lecture *délibérément* : il y était rangé « entre la disposition
  des versets et la taille du texte », c'est-à-dire avec la typographie, alors
  qu'il change **ce que les livres sont appelés**. Il garde sa place dans la
  feuille « aA » ; il a sa carte là où l'on décide ;
- **« Le corpus » et « Crédits »** — et les crédits ne sont pas de la politesse :
  les fontes sont sous OFL, qui veut que la licence parte avec. Un fichier posé à
  côté d'une fonte satisfait la lettre ; le nommer dans l'interface satisfait ce
  que la lettre protège.

#### Les deux réglages de lecture qui manquaient

**Couper les mots.** Le site posait `hyphens: auto` en dur : allumée pour tout
le monde, sans moyen de l'éteindre. C'est un réglage chez l'app, et sa raison
vaut doublement ici — *« la césure hache les mots, et qui grossit le texte pour
le voir se retrouve avec plus de coupures, pas moins »*. `manual` plutôt que
`none` : on retire l'automatisme, pas la possibilité.

**L'interligne.** L'app compte un **supplément** (`.lineSpacing` s'ajoute à
l'interligne naturel de la fonte), la CSS compte un **total**. Les deux ne se
convertissent pas. Ce qui se transpose est le **défaut et l'amplitude** : au
cran 5, la valeur rendue est exactement **1,68** — celle du §5 —, et chaque cran
vaut un dixième, de 1,38 à 2,18.

C'était la condition : *un curseur dont le cran du milieu déplacerait la valeur
documentée changerait la composition de tout le monde pour offrir un réglage à
quelques-uns.*

En **dixièmes entiers** et non en flottant : `Preferences` reste `Eq`, la
sérialisation est exacte — `0.7` peut revenir de `localStorage` en
`0.7000000000000001` —, et deux réglages identiques se reconnaissent.

### Les symboles — Phosphor, parce que les SF ne peuvent pas venir

**Demandé par l'auteur le 29 septembre 2026**, puis cherché à sa demande.

Les SF Symbols sont hors de portée, et la raison n'est pas technique : leur
licence les réserve aux logiciels **tournant sur les plateformes Apple**. Un
site web n'en est pas un, quel que soit l'appareil qui l'ouvre.

Iconoir, Remix, Lucide, Heroicons, Tabler, Feather sont tous libres et tous **en
contour seul**. **Phosphor** (MIT, sans attribution exigée) est la seule qui
porte **le plein et le contour sur la même silhouette** — ce dont la barre
d'onglets a besoin, l'app employant `book.closed.fill`, `person.2.fill`,
`square.stack.3d.up.fill`. Elle dessine en **aplats** et non en traits, comme
les SF.

`scripts/porter-les-symboles.py` les tire et engendre `symboles.rs`. Il **ne
choisit pas** les correspondances : elles sont dans une table, avec le nom du
symbole de l'app en regard, pour que le choix se **relise** au lieu de se
deviner.

Une garde a servi tout de suite : `stack-fill` porte **trois** tracés, une
feuille par strate. La première version collait le premier — une seule feuille,
c'est-à-dire un symbole *plausible et faux*, celui qu'on ne regarde pas deux
fois.

**Et le plein va sur les cinq, pas seulement sur l'actif.** Le réflexe était de
le réserver à l'onglet courant. Mis côte à côte avec l'app, c'est faux : elle
emploie `.fill` partout et ne distingue l'actif que par sa capsule. Ça se tient,
et le site le tenait déjà sans le savoir — *« ici c'est le fond qui tient le rôle
du semi-gras »*. Une capsule n'est pas une couleur, c'est une forme.

#### Les trois marques de connexion viennent d'Ionicons

Même script, grille 512, monochromes. L'app portait trois provenances pour trois
boutons — `apple.logo`, un `g.circle.fill` qui **n'est pas** le G de Google, et
trois chevrons pour GitHub.

**Google demande son mark en quatre couleurs**, et aucune variante monochrome
officielle n'existe — mesuré côté app, cinq sources du kit essayées. C'est donc
un écart **connu**, et il coûte moins ici : un site n'est relu par personne.

**Asymétrie voulue, tranchée par l'auteur** : l'app garde `apple.logo` des SF,
qui est le mark sanctionné sur une plateforme Apple ; le site prend les trois
chez Ionicons, n'ayant pas accès au premier. C'est là que la ressemblance au
pixel s'arrête, et c'est juste — le bouton Apple d'une app et celui d'un site
n'ont pas à être le même objet.

### L'image de partage — ce que ce dépôt disait impossible

`selection_de_versets.rs` écrivait : *« Image, qui rend un carré de 1080 px,
demande un rendu que le navigateur ne fait pas gratuitement »*. C'est faux, et
la phrase avait le tort d'**avoir l'air d'une mesure** : personne ne l'a
rouverte pendant des semaines.

Un `<canvas>` compose et `toBlob` rend un PNG — quatre drapeaux `web-sys`,
aucune bibliothèque, aucune requête. Ce qui aurait coûté, ce sont les fontes, et
elles sont déjà là.

Les mesures viennent de `ONTVerseCard` : côté 1080, marge 90, filet d'or de 3,
renvoi à 40, signature à 38, interligne à 0,42 du corps, et les cinq paliers de
taille **grossiers volontairement** — *« une taille calculée au caractère près
donnerait des images qui ne se ressemblent pas d'un partage à l'autre »*.

Elle montre **le corps seul**, ni gloses ni hébreu, et c'est le meilleur
argument de tout ce portage : *l'appareil critique appartient à la liseuse, où
il est consultable et attribué. Sorti de là, il devient une affirmation sans
recours.* D'où le renvoi et le nom de la traduction sur la carte — une image qui
circule doit dire d'où elle vient.

`TextMetrics` est le drapeau le moins évident et le plus nécessaire : `fillText`
ne va pas à la ligne, donc le pliage se fait à la main en mesurant mot à mot.

**Ce qui s'éprouve et ce qui ne s'éprouve pas** : les paliers sortent du rendu et
sont tenus par deux épreuves — les bornes de l'app, exclusives, et la
**monotonie**, qui se vérifie sans connaître les valeurs. Le reste demande un
canvas, donc un navigateur.

> **Une phrase qui écarte quelque chose doit dire ce qui la rendrait fausse.**
> « Le navigateur ne le fait pas » ne se vérifie nulle part ; « il faut quatre
> drapeaux `web-sys` » se vérifie en une compilation.

### La navigation se figeait — le 29 septembre 2026

**« Au bout d'un moment la nav de la tabbar se fige. »** C'est la **troisième**
fois que ce dépôt paie cette panne, avec trois causes différentes, et les trois
se sont présentées par la même phrase : une construction en deux temps (§7 bis),
un `<p>` dans un `<p>` (§8 bis), et celle-ci.

La panique du WASM ne laisse **aucune trace ailleurs** : le serveur ne la voit
pas, la page reste affichée et juste, elle s'indexe — seule l'interactivité
meurt. On la cherche alors dans le composant qu'on vient d'écrire, où il n'y a
rien.

`scripts/banc-erreurs.html` la nomme en une ligne. Il charge le site dans un
cadre de même origine, accroche `error`, `unhandledrejection` et
`console.error`, puis **clique dix vrais liens** — un `pushState` synthétique ne
réveillerait pas ce routeur, un clic sur une ancre du document, si. Chaque clic
est suivi de l'URL obtenue : *un « clic → » sans « url= » qui suit est une
navigation morte.*

    ATTENTE=34 ./scripts/sim.sh /banc-erreurs.html

#### Deux causes, la seconde cachée derrière la première

    panicked at reactive_graph/traits.rs:394
    you tried to access a reactive value … but it has already been disposed
    RuntimeError: Unreachable code should not be executed

Les barres créaient un `Signal::derive` par destination, **dans la boucle de
rendu** : il appartenait donc à la portée réactive du moment, que la navigation
détruit — pendant que les closures d'attribut, elles, sont réévaluées.

Dessous, la vraie : le chemin **arrivait en prop**, et `#[prop(into)]` crée un
signal possédé par la portée de l'**appelant**, c'est-à-dire la page. Les barres
lisent maintenant `use_location()` elles-mêmes, qui rend le mémo du routeur.

> ==Un signal traverse mal une frontière de composant quand les deux n'ont pas
> la même durée de vie.== La barre survit aux pages ; son chemin doit venir de
> ce qui leur survit aussi. Et rien de réactif ne se crée dans une boucle de
> rendu.

**« Au bout d'un moment » voulait dire *à la quatrième navigation*.** Une panne
qu'on décrit par une durée est presque toujours une panne qu'on décrit par un
compte.

#### Et la garde de composition ne voyait pas les pages neuves

Sa liste nommait encore `/fr/lire/*`, qui **redirige** depuis le déménagement :
elle contrôlait des renvois de trois lignes et annonçait « 12 pages, aucune
imbrication interdite ». Les cinq écrans écrits ce jour-là n'y étaient pas.

> Une garde qui ne visite pas une page ne dit rien d'elle — et son décompte
> final se lit comme si elle avait tout vu. C'est la forme la plus coûteuse :
> elle rassure exactement là où elle ne regarde pas.

Elle en visite dix-huit. Et la correction typographique qu'elle a réclamée a
failli coûter la compilation : la première passe appliquait la règle à la
**ligne entière**, donc à `move || !ouvert.get()`, où elle a posé une espace
fine insécable devant le `!`. *Une règle de composition n'a rien à faire hors
d'une chaîne.*

### Ce qui reste de la webapp

- **Chuqqot** — l'onglet suit le jour où le vault écrit sa première chuqqah.
  Le pipeline émet déjà `dist/chuqqot.json` ; il n'y a pas de code à écrire
  d'avance, et il ne **faut** pas en écrire : une branche qu'aucun état du site
  ne rend n'est pas du code testé (§8 quinquies) ;
- la part **communautaire** du Qahal — elle demande un serveur, et l'app ne
  l'a pas non plus ;
- l'**écran de réglages** de « Vous » renvoie à la Bible, où la feuille « aA »
  s'ouvre. Le site n'a pas d'écran de réglages à lui, et lui en fabriquer un
  ferait une seconde copie des mêmes bascules ;
- « **Options de partage** » de l'app n'a pas d'équivalent : elle règle l'action
  *Image*, qui existe désormais mais sans réglage ;
- l'**image de partage n'a pas été cliquée** — et le 29 septembre 2026 cet écart
  a été réduit à ce qu'un navigateur seul peut encore dire.

  Ce qui est éprouvé sans lui : la composition, au banc `?carte` ; les cinq
  paliers de taille, contre `ONTShareImage.size` ; et le **nom du fichier**, qui
  ne l'était pas.

  Ce qui restait de `telecharger` après ça tient en deux causes d'échec, toutes
  deux **écartées par mesure et non par confiance** : `to_data_url` refuse une
  toile trop grande — celle-ci fait 1 080², soit 1,17 Mpx contre les 16,8 que
  Safari accepte — et il refuse une toile *contaminée* par une image d'origine
  croisée : `composer` ne contient aucun `draw_image`, mesuré, donc la
  contamination est impossible et non improbable. La troisième — l'absence de
  contexte 2D — est la seule qui reste, et le bouton la **dit** au lieu de ne
  rien faire.

  ==Ce qu'un navigateur dirait encore n'est donc pas « est-ce que ça marche »,
  c'est « à quoi ça ressemble dans le dossier de téléchargements ».== C'est un
  jugement, pas une mesure, et il appartient à l'auteur.

### Le nom du fichier, et l'écart qu'aucun portage ne pouvait rapporter

L'app ne nomme **aucun** fichier : `ActionTile("Image")` passe un `UIImage` à la
feuille de partage, et iOS s'en charge. Un téléchargement de navigateur, lui,
*doit* porter un nom — c'est donc une décision propre au web, qu'on ne trouve en
lisant le Swift ni écrite ni absente, mais **hors sujet**.

Elle s'était donc prise par défaut, dans un `replace` écrit au fil de la plume :
« Bereshit 3:1-3 » devenait `Bereshit-3-1-3.png`, où **un seul signe portait
trois rôles** — l'espace du livre, le deux-points du verset, le tiret de la
plage. Le lecteur qui retrouve ce fichier ne sait plus s'il tient *Bereshit 3,
versets 1 à 3* ou *Bereshit 3:1, verset 3*.

C'est la faute de `chiffres.rs` rejouée un étage plus bas : une forme juste dans
son contexte — un identifiant sans espace — employée là où c'est la lisibilité
qui compte. Le nom est `Bereshit 3 v1-3.png` désormais : le deux-points devient
le **`v` des renvois abrégés**, les espaces restent — un nom de fichier en porte
sans difficulté sur les trois systèmes, et ce sont eux qui gardent les mots
séparés.

Et le filtrage est écrit **contre la classe** : `/` termine un chemin sous Unix,
Windows refuse en plus `\ : * ? " < > |`. Aucun ne peut sortir d'un renvoi
aujourd'hui — les identifiants de livres sont des translittérations de l'hébreu
—, et c'est précisément pourquoi personne ne le vérifierait le jour où un titre
composé en porterait un. Un nom tronqué à la barre oblique donne un
téléchargement dans un dossier qui n'existe pas, et le navigateur ne dit rien.

Deux détails de forme, chacun payé par une épreuve qu'on a fait rougir :

- **le deux-points n'est pas dans la liste des interdits**, et il ne faut pas
  l'y remettre : le `replace` l'a déjà consommé, donc ce bras serait
  inatteignable. Un bras mort dans une liste de caractères interdits est
  exactement ce qui fait croire qu'un cas est couvert ;
- **les caractères de contrôle vont à l'espace, pas au tiret.** Un caractère
  invisible remplacé par un signe visible ferait apparaître une ponctuation que
  le renvoi ne porte pas.

La fonction vit **hors de `cfg(hydrate)`**, avec un `allow(dead_code)` que son
commentaire justifie : la CI compile et teste avec `ssr`, donc une fonction
rangée sous `cfg(hydrate)` n'y serait **jamais exécutée**. C'est un décideur
pur, il se mesure sans navigateur, et le silence de l'avertissement est le prix
de cette mesure.

## 8 duodecies. Deux habillages — le 30 septembre et le 2 octobre 2026

**L'auteur est revenu sur le §8 undecies**, après avoir mis la production et la
webapp côte à côte :

> « en vrai quand je regarde la prod et que je regarde la liseuse et que je
> compare avec la webapp je me dis que finalement la liseuse est peut-être
> mieux — je devrais laisser la possibilité au lecteur de choisir entre les
> deux, peut-être que certains ne seront pas de mon avis, qui sait »

Puis, précisé : **deux arbres d'adresses complets**, un sélecteur dans « Vous ».

```
/fr/liseuse/…   l'édition — l'en-tête du site, le pied, le fil d'Ariane
/fr/webapp/…    l'application — cinq onglets, barre latérale, capsules
```

Et les trois pages qui ne sont d'aucun arbre restent à la racine, puisqu'elles
ne sont pas du corpus : `/fr/l-app`, `/fr/le-pourquoi`,
`/fr/ce-que-l-ont-n-est-pas`.

### Pourquoi deux arbres et non une préférence qui repeint

Le premier montage rendait **les deux chromes dans un même document** et en
masquait un. Mesuré : **+166 Ko par page** et deux requêtes lancées pour une
barre que le lecteur ne verrait jamais — `display: none` cache la peinture, il
n'annule ni la sérialisation ni les ressources.

L'auteur l'a écarté sur un argument d'ingénieur — *« je ne suis pas sûr que
c'est une bonne décision de juste peindre »* — et il a tranché la suite :

> « je veux que l'URL soit toujours exacte : si quelqu'un me partage un lien et
> que mes préférences sont par défaut, donc webapp sur mobile et liseuse sur
> desktop, alors **l'URL s'aligne sur mon rendu** »

D'où le **307** de `main.rs::alignement`. Il est temporaire et non permanent, et
les deux mots comptent : la cible dépend du lecteur, donc aucun cache partagé ne
doit la retenir. Les anciennes adresses, elles, prennent un **308** — leur cible
est fixe, et un 301 autoriserait le client à retomber en `GET`, ce qui casserait
les fonctions serveur de `/api/`, qui sont des `POST`.

### Le canonique est la liseuse

Arbitré par l'auteur. Un lien partagé, un résultat de moteur et le fichier
d'association d'iOS désignent `/fr/liseuse/…` ; la préférence du lecteur corrige
**à l'arrivée**, jamais dans le lien qu'on lui a envoyé.

> ==Ce que le lecteur préfère se règle où il arrive, pas dans ce qu'on lui
> envoie.== Autrement, un lien ne veut plus dire la même chose selon qui l'a
> posé.

### La composition, elle, est **un seul rendu et deux feuilles**

**Corrigé le 2 octobre 2026**, et c'est le reproche qu'il a formulé en mettant
deux captures côte à côte : *« t'as laissé le rendu de la webapp, t'as juste
enlevé l'aside bar — pour l'UI de la liseuse je veux vraiment la prod »*.

Les deux arbres avaient bien leur chrome, et le **corps des pages** était resté
celui de l'app : cartes grises arrondies, chevrons, mesure de 46 rem, animations
d'arrivée, ni rappel ni chapeau.

`PageDeLecture` pose **`ecran-edition`** ou **`ecran-app`** sur son conteneur, et
la feuille descend. Les composants profonds — `Groupe`, `Ligne`,
`EnteteDeSection` — n'ont rien à savoir de l'arbre : ils rendent une fois.

> ==Dupliquer un rendu coûte ; le restyler ne coûte rien.==

Et c'est rendu par le serveur : juste au premier octet, pour un moteur comme
pour un lecteur sans JavaScript.

| | l'édition | l'app |
|---|---|---|
| le cadre | `Bloc` sans prop — voûte, filet, 38 rem | `nu` et `page` — fond plat, 46 rem |
| la liste | des filets, pas de carte ; pas de chevron | la carte d'iOS, chevron par ligne |
| le titre de ligne | **en or**, dans la fonte du corps | en encre, Jost demi-gras |
| la ligne | titre et renvoi sur **une** ligne de base | empilés et tronqués, pour le pas régulier |
| l'en-tête du corpus | le signe de la **montagne**, en `::before` | un en-tête de section |
| le titre de page | rappel en capitales, titre, chapeau | un grand titre serré, et rien |
| l'entrée | aucune animation | `ONTApparition` — l'écran glisse |

### Cinq règles tirées du restylage, et aucune ne se devine

- **Un drapeau qui ne vaut que sous une condition se borne là où il est lu.**
  `liste` est un registre de l'app ; il est éteint dans `PageDeLecture` par
  `liste && sous_l_app`, et non par `liste=!edition` chez les neuf appelants —
  sinon la dixième page l'oublie, et rien ne le dit.
- **Une règle qui pose « puisque X le dit déjà » ne vaut que là où X existe.**
  L'or avait quitté les titres de liste le 29 septembre *parce que le chevron
  les annonce*. L'édition n'a pas de chevron : l'or y revient, et la classe
  `nom-d-unite` est le point où la feuille reprend la main.
- **Un ornement qui n'existe que dans un habillage appartient à la feuille.**
  La montagne est un `::before` sur l'en-tête d'ensemble, pas un `<span>` que
  l'app rendrait vide.
- **Une propriété logique dans un îlot bidirectionnel s'inverse.** `ms-2.5` sur
  un `<span dir="rtl">` pose sa marge **à droite** : le nom hébreu se soudait au
  titre latin — « Bereshitבְּרֵאשִׁית » — et l'écart tombait de l'autre côté. C'est
  le §8 bis rejoué, et le défaut existait **dans les deux arbres**.
- **Un vide qui occupe la place d'un contenu n'est pas une absence.** `rappel`,
  `chapeau`, `barre` et `action` n'existent que sous un arbre : les trois
  derniers sont passés en `optional_no_strip`, le premier filtre la chaîne vide.
  Un `Children` qui ne rend rien laisserait quand même son conteneur et sa marge.

### Le sommaire se déplie sous l'édition

**Tranché le 2 octobre 2026, après le restylage** : *« et du coup finalement
liste tous les livres comme sur la prod »*.

Les deux arbres ne montrent donc pas la même chose, et c'est cohérent avec ce
qui les sépare :

- **l'app navigue en quatre temps** — la Bible, une partie, un livre, une unité.
  C'est la forme d'un écran qu'on parcourt au pouce : une liste courte où
  l'avancement se lit en regard, « Torah 1/6 » ;
- **l'édition est une table des matières** : les soixante-dix livres d'un coup,
  groupés par ensemble puis par partie. L'**ampleur est le propos** — quelques
  titres en or au milieu de soixante-sept en encre atténuée disent l'état du
  chantier sans une phrase.

> ==Un sommaire d'application cache pour qu'on choisisse vite ; un sommaire
> d'édition montre pour qu'on mesure.== Le même contenu, deux gestes.

Mesuré : **70 lignes sous l'édition, 9 sous l'app.** `/fr/<arbre>/bible/partie/…`
reste servie des deux côtés — plus rien n'y mène depuis l'édition, et un lien
déjà partagé continue d'ouvrir quelque chose.

**Et le massif y a repris son rapport.** Le `::before` fixait `width: 2rem`
**et** `height: 1.1em` : un masque en `contain` garde ses proportions *dans* sa
boîte, donc le logomark — 502 sur 249 — s'y réduisait de moitié. `main` ne
donnait qu'un `w-8` et laissait l'`aspect-ratio` de l'utilitaire `massif` faire
le reste.

> ==Fixer les deux dimensions d'une image à rapport fixe, c'est en perdre une.==

### Les interactions d'une app s'arrêtent aux pages de corpus

**Corrigé le 2 octobre 2026**, et c'est l'auteur qui l'a vu :

> « je veux que le site réagisse aux interactions de souris normalement sur les
> pages qui sont à la racine de /fr/, mais qu'elles restent bloquées comme elles
> le sont maintenant sur les pages /fr/<chrome>/ »

`user-select: none`, `-webkit-touch-callout: none` et
`-webkit-tap-highlight-color: transparent` étaient posés sur **`body`**, donc sur
tout le site. L'argument du bloc est entier et il vaut : dans une app, on ne
sélectionne pas le texte à la main, on touche un verset et la barre propose ce
qu'on peut en faire. Mais il ne vaut **que** là où cette barre existe.

Sur l'accueil, « Le pourquoi », « Ce que l'ONT n'est pas » et les pages légales,
rien ne remplaçait le geste retiré : on ne pouvait ni surligner une phrase pour
la relire, ni copier un passage pour le citer.

> ==Une interaction qu'on retire doit être remplacée là où on la retire, et
> nulle part ailleurs.==

Les sélecteurs sont `.ecran-app`, `.ecran-edition` — le corps d'une page de
corpus — **et `chrome-d-app`**, les barres de la webapp, qui vivent *hors* de ce
conteneur : sans elles, un glissement sur les onglets sélectionnerait « Qahal
Bible Lexique ». Sous l'édition, l'en-tête et le pied du site n'y sont pas, et
c'est juste : ce sont les pièces du site, pas de l'app.

Le défaut a vécu deux semaines parce qu'il **ne casse rien** — la page s'affiche,
les liens marchent, et l'on n'essaie de sélectionner du texte que lorsqu'on en a
envie. C'est la famille du §5 : *la page ne casse pas, elle est seulement plus
pauvre, et rien ne dit qu'elle devrait l'être moins.*

### Le « aA » a deux places, une par chrome

**Rendu à l'édition le 2 octobre 2026**, sur la capture de production que
l'auteur a mise à côté : *« le btn est en bas à droite, remets-le au bon endroit
en liseuse »*.

Il avait remonté le 29 septembre, et l'argument tenait **sous l'app** : elle le
met en `ONTPlacement.principale`, en haut à droite, et sa barre d'onglets occupe
désormais le bas — « deux rustines tenaient une place que trois objets se
disputaient ».

Sous l'édition, il n'y a pas de barre d'onglets, et l'argument d'origine du
§8 bis reprend sa force entière : *un chapitre fait jusqu'à quarante-six versets,
et l'on décide d'éteindre les gloses au milieu de la lecture ; un réglage qu'il
faut remonter chercher n'en est plus un.*

> ==Un argument dérivé d'une contrainte meurt avec elle.== Ce qui avait fait
> remonter le bouton n'est pas une règle de dessin, c'est une barre — et un
> chrome qui ne l'a pas n'hérite pas de la conséquence.

| | l'édition | l'app |
|---|---|---|
| le bouton | flottant, bas à droite, `size-14` cerclé d'or | une capsule de verre dans la barre, `size-9` |
| la feuille | croît depuis le bas à droite | depuis le haut à droite |
| la zone sûre | `calc(1.5rem + env(safe-area-inset-bottom))` | portée par la barre |

**Deux reprises de plus, et les deux viennent de la production** — *« regarde
vraiment la prod et récupère »* :

- **le libellé suit la boîte.** `main` écrit `text-xl` dans un cercle de
  `size-14` ; la capsule de l'app fait `size-9` et prend `text-base`. Reporter la
  taille sans la boîte donnait un « aA » perdu au milieu d'un grand disque.
  ==Une taille de contenu reprise sans sa boîte n'est pas une valeur portée,
  c'est une valeur déplacée.==
- **et le bouton ne répondait ni au survol ni au clic.** Sous l'édition il
  atterrit dans la rangée de `action`, qui porte `pointer-events-none` pour que
  sa largeur vide ne prenne pas les clics de toute la colonne. Or cette
  annulation **descend** : `BoutonDeRecherche` la rétablissait sur lui-même, le
  « aA » ne le faisait pas.

  **La première correction était pire que le défaut.** `[&>*]:pointer-events-auto`
  sur la rangée, pour rendre le pointeur à tous ses enfants d'un coup — et
  `ReglagesDeLecture` en rend **trois** : un voile plein écran, le bouton, la
  feuille. Le voile reste monté en permanence, pour qu'on puisse animer sa
  fermeture, et fermé il ne vit que par son `pointer-events-none`. Les deux
  utilitaires ayant la même spécificité, c'est l'ordre de la feuille qui a
  tranché : le voile reprenait le pointeur et avalait les clics de **la page
  entière**, invisible.

  ==Rendre en bloc ce qu'on a annulé en bloc suppose que tous les enfants
  voulaient la même chose.== Celui-là comptait sur l'annulation.

  La correction juste est celle de `main` : sous l'édition, `ReglagesDeLecture`
  n'entre pas dans `action` du tout — il est rendu **dans le corps de la page**,
  et se place lui-même en `fixed`.

  ==Un élément qui se positionne lui-même n'a rien à gagner dans un conteneur de
  mise en page, et il y hérite de tout ce que ce conteneur décide.==

  Trouvé par le banc du pointeur, qui a relevé `div.fixed.inset-0.z-40.bg-nuit/70`
  aux six hauteurs sondées : le défaut ne se voyait pas, puisque le voile est
  transparent.

Mesuré au banc du pointeur, après correction : `« aA » 56×56 à 876,1120`,
`pointer-events: auto` sur le bouton **et** sur son parent, clic reçu,
`aria-expanded` à `true`. Et sur le verset : `sous le pointeur : em ✓ dans le
verset`, `user-select: none`, `aria-pressed` de `false` à `true`, barre de
sélection présente — c'est-à-dire le régime de la production.

La feuille suit le bouton, et ce n'est pas un détail : *une feuille qui pousse du
coin opposé à celui qu'on vient de toucher ne se lit plus comme venant de là.*

Et l'effacement pendant une sélection retrouve sa **seconde** raison. Son
commentaire disait que la mécanique était « tombée avec le déplacement, le bouton
n'étant plus dans le coin qu'occupe la barre de sélection ». Sous l'édition il y
est de nouveau : les deux raisons valent, celle de propos comme celle de place.

### « Selon l'appareil » n'était jamais le défaut

**Corrigé le 2 octobre 2026**, et c'est le défaut qui faisait croire aux deux
autres. `Preferences::default()` posait `habillage: Application` — quand le type,
deux lignes sous sa définition, écrit « `Auto` : c'est le défaut ».

Conséquence, sur **tout lecteur neuf** :

- « Vous → L'habillage » montrait « L'application » cochée, jamais « Selon
  l'appareil » ;
- sur un grand écran, `/fr/liseuse/…` se faisait **renvoyer vers la webapp** —
  l'alignement du §ci-dessus faisant exactement son travail sur une préférence
  fausse ;
- et la préférence se **figeait** au premier chargement, puisque le site
  réécrit `ont.lecture` avec ce qu'il croit être l'état.

**Les deux chemins divergeaient en silence.** Un `ont.lecture` *sans* la clé
retombe sur `Habillage::default()`, donc `Auto` ; *aucun* `ont.lecture` passe par
`Preferences::default()`, donc `Application`. Le même lecteur voyait deux sites
selon qu'il avait déjà réglé autre chose.

> ==Un défaut écrit deux fois est un défaut qu'on peut contredire, et le second
> exemplaire n'a aucune raison d'être relu.==

Deux épreuves le tiennent : `un_lecteur_neuf_sur_grand_ecran_voit_l_edition`,
écrite par l'**effet** — ce qu'un lecteur obtient, et non l'égalité de deux
constantes — et `les_deux_defauts_d_habillage_concordent`, qui ferme la
divergence des chemins.

#### Il a fallu un iPad pour le voir

L'auteur a créé le simulateur **« Web iPadOS »** ce jour-là, et `sim.sh` prend
désormais `SIM="Web iPadOS"`. Avant lui, toutes les captures de cet outil se
faisaient sur un écran de téléphone, donc **sous `lg`** — là où `Auto` résout
vers l'app de toute façon, et où le défaut est donc invisible.

    SIM="Web iPadOS" ./scripts/sim.sh /fr/liseuse/bible

> ==Un défaut qui ne se produit que dans une taille d'écran ne se voit pas dans
> l'autre, et un outil qui n'a qu'une taille conclut toujours sur le site
> entier.==

Et le relevé qui tranche a demandé une mesure de plus : **vider le profil avant
de charger** (`?neuf=1` du banc du pointeur). Une préférence enregistrée explique
presque tout, et l'on ne sait pas qui l'a écrite — c'est le seul moyen de
distinguer *un choix du lecteur* de *quelque chose que le site écrit tout seul*.

```text
avant : url obtenue /fr/webapp/…   cookie=webapp   habillage:"application"
après : url obtenue /fr/liseuse/…  cookie=liseuse  habillage:"auto"
```

### En « Versets à la suite », aucun verset ne se sélectionnait

**Corrigé le 2 octobre 2026**, et c'est la cause de tout ce que l'auteur voyait :
*« sur l'iPad j'arrive à sélectionner un verset, sur le Safari de mon MacBook
non »*, puis *« ça fonctionne en 127.0.0.1, mais pas en localhost »*.

Les deux dispositions ne rendaient pas le même objet. La lecture **séparée**
pose un `<div>` avec `role="button"`, `on:click`, `cursor-pointer` et les classes
d'état ; la lecture **suivie** posait un `<span>` qui n'avait rien de tout ça.

Un lecteur qui avait allumé « Versets à la suite » perdait donc le surlignage, la
note, la copie, l'image et le partage — et le curseur ne changeait même pas au
survol, donc **rien ne lui disait qu'il avait perdu quelque chose**.

> ==Deux dispositions du même texte sont deux façons de le poser, pas deux
> façons de s'en servir.== Un réglage de mise en page qui retire une
> fonctionnalité n'est plus un réglage de mise en page.

Les trois états — l'estompage des voisins, la teinte d'un surlignage, le
surlignage lui-même — vivaient en trois fermetures écrites sur place dans la
seule branche qui les avait. Ils sont dans `etats()` désormais, à côté de
`gestes()`, et les deux branches les appellent : *deux exemplaires d'une même
règle finissent par en dire deux différentes, et celui qu'on ne regarde pas est
celui qui dérive.*

Le pointillé de sélection est d'ailleurs **mieux en flux** qu'en blocs : posé sur
la décoration de texte, il épouse les retours à la ligne. Et
`box-decoration-clone` vaut maintenant pour tout ce qui se peint — le fond d'un
verset désigné **comme** celui d'un surlignage, qui sans lui recevrait un seul
rectangle à cheval sur ses trois lignes.

#### Pourquoi deux origines donnaient deux réponses

`localhost` et `127.0.0.1` sont **deux origines distinctes** pour un navigateur :
`localStorage` et cookies séparés. L'auteur avait « Versets à la suite » allumé
sur l'une et pas sur l'autre — d'où un site qui marchait d'un côté et pas de
l'autre, à serveur identique.

Vérifié avant de chercher ailleurs : les deux hôtes servent le **même octet**
(252 275), les mêmes en-têtes, le même WASM.

> ==Un réglage par origine fait deux sites de la même adresse.== Quand « ça
> marche ici et pas là » et que le serveur sert le même octet, ce n'est pas le
> site qui diffère, c'est ce que le navigateur a retenu de lui.

D'où `?neuf=1` et `?regle=<clé>=<valeur>` au banc du pointeur : vider le profil
d'une origine, ou **imposer un réglage** que le serveur ne rend jamais — il rend
toujours les défauts, et c'est le navigateur qui recompose après hydratation.

```text
avant : réglage continu=true → versets sélectionnables 0,  curseur pointeur 6
après : réglage continu=true → versets sélectionnables 34, curseur pointeur 40
```

### Le curseur de taille faisait enfler l'interface

**Corrigé le 2 octobre 2026** : *« le modificateur de taille de texte ne doit pas
impacter l'interface, seulement le corps du texte — j'ai vu que quand
j'augmentais le texte, les boutons OAuth grossissaient aussi ».*

Le §8 undecies l'avait pourtant écrit, et c'est resté vrai **à moitié** :

> il n'est lu que par `.liseuse`. Ni la navigation, ni le fil d'Ariane, ni le
> panneau lui-même ne bougent — c'est la moitié du sujet, et c'est la moitié
> qu'on oublie.

`.liseuse` pose une **taille de police**, donc tout ce qu'elle contient en
hérite. `PageDeLecture` la posait sur les douze pages du gabarit : les boutons de
connexion, les cartes de « Vous », les rangées de réglages enflaient avec le
corps — c'est-à-dire exactement la chrome que le commentaire du gabarit dit de
protéger.

> ==Une règle qu'on énonce pour un conteneur ne vaut que pour ce qu'on met
> dedans.== Le gabarit la posait au bon endroit ; ce qu'il y mettait n'était pas
> toujours du texte à lire.

Le prop `corpus` la borne aux quatre pages qui portent du texte : un **passage**,
une **fiche**, la **prononciation**, les extraits d'une **recherche**. Un
sommaire, le lexique, « Vous » et les réglages portent des noms et des
commandes.

Son défaut est `false`, et c'est voulu : ==un réglage qui agrandit l'interface se
remarque tout de suite ; un corpus qui n'a pas grandi se remarque aussi, et l'on
sait alors quoi corriger.== L'oubli dans ce sens se voit ; dans l'autre, il passe
pour une mise en page.

#### La garde a menti deux fois avant de dire vrai

`verifier-composition.py` refuse désormais `.liseuse` sur une page d'interface
**et** son absence sur une page de corpus. Elle a fallu la corriger deux fois :

- elle cherchait la chaîne « liseuse », qui est dans le **canonique** de chaque
  page (`ontbible.com/fr/liseuse/…`) et dans le script d'avant-rendu, lequel
  porte les deux racines d'arbres. Toutes les pages de la webapp rougissaient.
  ==Un nom qui sert aussi d'adresse ne se cherche pas comme un mot.== ;
- puis elle attrapait le **sélecteur de fonte**, qui pose la classe sur chacun
  de ses boutons pour que chaque ligne du menu se compose dans la fonte qu'elle
  propose. Elle y est légitime. La garde vise donc `<div class="liseuse` — le
  gabarit pose un `div`, le sélecteur des `button`.

Et `/fr/<arbre>/bible/partie/<id>` a la même forme qu'un passage sans en être
un : c'est la liste des livres d'une partie.

### La barre de sélection débordait du cadre

**Corrigé le 2 octobre 2026**, sur une capture à 402 points : `PARTAGER` était
coupé en plein mot, `TOUT` et `EFFACER` tombaient hors du cadre.

`flex-1` n'y pouvait rien : il répartit ce qui reste, mais un élément flexible ne
descend pas sous la largeur de son contenu tant qu'on ne l'y autorise pas — et
l'y autoriser aurait tronqué les mots. Six libellés en capitales espacées ne
tiennent pas sur une ligne de téléphone.

> ==Une rangée d'actions qui déborde ne perd pas de la place : elle perd des
> actions.== Celles qui sortaient du cadre étaient injoignables, sans que rien ne
> le dise.

**La rangée défile**, et c'est la forme d'`ONTSegments` — l'auteur l'a demandée
ainsi : *« j'aurais plutôt voulu une rangée scrollable à l'horizontale, comme ce
qu'il y a dans l'app dans l'onglet Lexique ».* Un premier jet la repliait sur
deux lignes ; ça marchait, et ce n'était pas la forme de l'app.

Son commentaire nomme le cas, et il nomme l'auteur :

> au premier cran d'accessibilité — celui où Gloire lit — « Intraduisibles »
> prenait toute la largeur et les trois autres tombaient à « V », « T », « S ».
> Trois portes devenues illisibles : ce n'est plus une troncature, c'est une
> disparition.

Là-bas c'est `ViewThatFits` : la rangée entière d'abord, la même qui défile quand
elle ne tient plus. **Ici le navigateur le fait seul** — `overflow-x: auto` avec
des tuiles en `min-w-max` ne défile que si c'est nécessaire. ==Aucune mesure,
aucun seuil deviné== : la même propriété, obtenue par la disposition plutôt que
par une branche.

Et c'est `min-w-max` qui décide, pas le conteneur : sans lui, `flex-1` vaut
`flex-basis: 0 %` et autorise la tuile à descendre sous son texte — les libellés
se tassent et débordent. ==Ce qui décide du défilement n'est pas le conteneur,
c'est le plancher de ce qu'il porte.== Les **quatre** tuiles le portent.

La barre de défilement est masquée, comme l'app masque la sienne : sur deux
lignes de haut elle en mangerait une bonne part. ==Ce qui dit qu'une rangée
défile n'est pas une barre, c'est une tuile coupée au bord.== Et
`overscroll-behavior-x: contain` empêche le geste de poursuivre sur l'historique
du navigateur, qui reculerait d'une page.

Mesuré : six sur une ligne à 956 px **sans défilement**, et à 402 px la rangée
défile avec `PARTA…` coupé au bord. Le banc du pointeur a gagné `?etroit=402`
pour ça — ==un banc doit pouvoir prendre la plus petite taille du cas, pas
seulement la sienne.==

Et ça tient **à tous les crans d'agrandissement**, ce qui n'est pas un détail
ici : l'auteur monte le corps du texte pour voir, et un dessin qui ne tient qu'à
la taille par défaut ne tient pas (§8 undecies).

### Changer de page ne remontait pas en haut

**Corrigé le 2 octobre 2026** : *« quand on navigue, ça change de page mais ça ne
ramène pas en haut de la page, c'est un gros problème d'UX »*.

Un navigateur remonte de lui-même quand il **charge** un document. Un routeur en
SPA ne charge rien : il remplace le contenu et laisse la page où elle était. On
touche « Lexique » au bas d'un chapitre de vingt-deux mille pixels, et l'on
arrive au milieu du lexique, sans titre ni repère.

> ==Ce qu'un navigateur faisait gratuitement, un routeur doit le refaire à la
> main — et son absence ne lève aucune erreur.==

**Trois cas où il ne faut pas remonter**, et aucun ne se devine :

- **le premier rendu** — le navigateur vient de poser la page, et il restaure
  lui-même la position quand on rouvre un onglet ;
- **une adresse qui porte une ancre** : `#installer` demande un endroit précis ;
- **un retour en arrière.** ==Un retour n'est pas une navigation vers une page,
  c'est une navigation vers un *moment*== — et le défilement en fait partie. Le
  drapeau vient d'un écouteur `popstate`, qui est émis **avant** que le routeur
  ne mette le chemin à jour.

Et le saut est **instantané** : `scroll-behavior: smooth` est sur `html` (§5) et
`scrollTo` en hérite. Sans `instant`, changer de page lancerait un défilement
doux sur toute la hauteur du document qu'on quitte. C'est le piège que
`porte.rs` a payé — *la position demandée doit redevenir la position obtenue.*

#### Un composant qui ne rend rien n'est pas gratuit

Écrit en composant rendant `view! { <></> }`, il a **tué l'hydratation** :

```text
the framework expected a marker node, but found this instead: [object HTMLElement]
panicked at tachys/src/hydration.rs:216
```

Cinquième fois dans ce dépôt, et le banc l'a nommé en une passe : dix clics, et
l'URL ne bougeait plus de `/fr/liseuse/bible`. Un composant vide occupe une place
dans le comptage des marqueurs, et Leptos n'en pose pas les mêmes des deux côtés.

> ==Ce qui ne rend rien ne doit pas se rendre.== Un effet de bord s'appelle, il
> ne se monte pas — c'est la forme de `fournir_l_arbre()`, et c'est celle à
> reprendre.

#### Toucher la page où l'on est remonte aussi

Demandé dans la foulée. Le chemin ne change pas, donc l'effet ci-dessus ne se
réveille jamais et le lien ne fait visiblement **rien** — ce qui se lit comme un
lien cassé, pas comme un lien sans objet.

> ==Le seul geste qui n'a pas d'effet par construction est celui qui demande là
> où l'on est ; c'est précisément celui à qui il faut en donner un.==

Trois conditions, et chacune écarte un faux positif : **même hôte**, **même
chemin *et* même chaîne de requête** — `…/bereshit-1?v=5` depuis `…/bereshit-1`
est un autre endroit, et le routeur ne change pourtant pas le `pathname` —, et
**pas d'ancre**.

Celui-ci est **doux** à l'inverse du précédent : on ne quitte pas la page, on la
voit revenir, et ce mouvement est ce qui dit que le geste a été pris. La feuille
porte déjà `smooth` et le repasse à `auto` sous `prefers-reduced-motion` : il
suffit de **ne rien forcer**.

##### Deux fausses pistes, et c'est l'instrument qui mentait

Le banc rendait `y=2000` après le clic, sans erreur. On a soupçonné le **délai**
— le mouvement est doux, on l'a cru inachevé — puis la **propagation** : le
routeur pouvait arrêter le clic avant `window`, et l'écouteur est passé en phase
de capture, avec un commentaire qui l'expliquait très bien.

Ni l'un ni l'autre. **C'était le banc** : il descendait à 2000 px par un
`scrollTo` qui hérite du `scroll-behavior: smooth` de la feuille, donc sa
descente était encore en cours quand le clic partait. Le relevé final rendait la
position que l'instrument lui-même défendait.

> ==Un banc qui pilote la page doit le faire sans animation : sinon il mesure sa
> propre inertie.== C'est le piège de `porte.rs`, rejoué par l'outil au lieu du
> produit.

Et la capture a été **retirée puis mesurée à nouveau** : la bulle suffit.

> ==Une correction qui accompagne un succès n'est pas une correction prouvée ;
> il faut la retirer pour savoir.== Sans ce retour en arrière, le dépôt gardait
> une complexité et une raison fausse — et la raison se serait relue comme une
> mesure.

### Le pied revient sous la webapp — elle n'avait aucune sortie

**Corrigé le 2 octobre 2026** : *« quand je suis en webapp je n'ai aucun moyen de
retourner à la home page autrement que par l'URL, donc il faut ramener le
footer »*.

Il s'effaçait sous la webapp, au motif qu'« aucune app ne met "La Bible ONT /
Liseuse · Lexique" sous une barre d'onglets ». C'est vrai d'une app — **et une
app est le site entier, alors que la webapp n'en est qu'une partie.** L'accueil,
« Le pourquoi », « Ce que l'ONT n'est pas » et les pages légales devenaient donc
injoignables autrement qu'en tapant l'adresse.

Mesuré : **un seul** lien vers `/fr` dans tout l'arbre, la marque en tête de la
barre latérale — `hidden lg:flex`, donc **absente sur téléphone**, et muette
partout ailleurs : une marque ne dit pas « accueil ».

> ==Une ressemblance qu'on porte jusqu'à retirer une sortie n'est plus une
> ressemblance, c'est une impasse.==

**Et la marque du pied mène enfin quelque part.** Elle était un `<div>` inerte
depuis le premier jour — *« un manquement que j'ai remarqué depuis le début du
site mais j'ai oublié de te le signaler »*. C'est la convention la plus ancienne
du web, et un lecteur l'essaie **avant** de chercher un lien nommé ; qu'elle ne
réponde pas ne se lit pas comme une absence, mais comme une page qui ne marche
pas.

> ==Un signe dont l'usage est acquis n'a pas besoin d'être annoncé, mais il a
> besoin de répondre.==

C'est la règle du §5 sur les liens de prose prise par l'autre bout : là, le trait
manquait à un lien ; ici, le lien manquait à un signe qu'on prend pour un lien.

Le logomark et le nom sont **dans la même ancre** — deux moitiés du même objet, et
deux liens côte à côte vers la même adresse donneraient deux arrêts au clavier
pour un seul geste. L'`aria-label` porte la destination : le texte visible est en
capitales espacées, qu'un lecteur d'écran épelle lettre par lettre.

**Le dégagement sous les barres est posé par le pied lui-même**, et il le faut :
elles sont en `fixed`, le contenu s'en écarte par `pb-24 lg:ps-[16.5rem]`, mais
le pied est rendu par `App`, **hors** de ce conteneur. Sans le même retrait il
passerait sous la barre latérale sur un grand écran et sous les onglets sur un
téléphone.

> ==Ce qu'un `fixed` libère, chacun doit se l'ajouter : il ne pousse personne.==

Et il est rendu **sans condition** plutôt que sous un second `<Show>` : ce
fichier a payé deux pannes d'hydratation le 30 septembre, et la forme la plus
sûre est celle qui ne branche pas. Vérifié au banc : dix navigations sous la
webapp, toutes par le routeur, aucune erreur.

### « Reprendre » prend la DA du hero — sous la webapp seulement

**Arbitré par l'auteur le 2 octobre 2026** : *« sur la webapp récupère la DA du
hero de vocalisation, mais sur la liseuse laisse comme elle est »*.

`ONTHero` est **le pavé d'appel en tête d'onglet** chez l'app, et son commentaire
porte une décision du 13 septembre : *« la DA du hero de prononciation vaut pour
les deux »* — la feuille de prononciation dans le Lexique **et la reprise de
lecture dans la Bible**. Il le justifie par l'arrivée : un hero *doit se voir
d'un coup d'œil en arrivant*, donc il est doré et plein. Et *un onglet a un hero
ou n'en a pas ; il n'en a jamais deux.*

Le site avait déjà la moitié du portage — `CarteDePrononciation` est l'aplat de
marque — et l'autre moitié lui manquait : `CarteDeReprise` était une carte de
surface, c'est-à-dire la **variante approximative** que l'app avait justement
supprimée en nommant le composant.

| | la webapp | l'édition |
|---|---|---|
| fond | `bg-marque-encre`, `text-sur-marque-accent` | `bg-surface`, encre ordinaire |
| hauteur | plancher de `4.75rem` | la hauteur du contenu |
| le titre | demi-gras | `font-medium` |
| le second niveau | la même encre à **85 %** | `text-encre-douce` |
| la flèche | l'encre du pavé | l'accent |

**L'opacité et non une encre atténuée**, et c'est une mesure de l'app reprise au
mot : sur un aplat doré, `text-encre-douce` part du fond de l'**écran** et rend un
gris qui n'a rien à voir avec l'or.

**Et l'édition ne la prend pas**, parce qu'elle n'a pas la grammaire qui la
justifie. On n'y arrive pas sur un onglet : on y arrive par un en-tête, un rappel
en capitales et un titre. Un aplat de marque y pèserait plus que le titre de la
page — et le site ne l'emploie qu'à deux endroits, le bouton de connexion et la
feuille de prononciation, tous deux pour dire *« ceci n'est pas du corpus, c'est
l'app qui te parle »*.

> ==Une DA se porte avec la grammaire qui la justifie, pas toute seule.==

### `attr:` sur un élément natif entre dans le nom de l'attribut

**Corrigé le 2 octobre 2026.** Les versets portaient `attr:data-verset=numero`,
et le document servi portait un attribut nommé — littéralement —
`attr:data-verset`, trente-quatre fois par chapitre.

`attr:` est la syntaxe des **composants** : il dit « passe ceci à l'élément que
tu rends ». Sur un élément natif, Leptos n'a rien à transmettre et écrit le nom
tel quel. Tous les autres `attr:` du dépôt sont posés sur un `<A>` du routeur, où
ils sont justes ; ces deux-là étaient sur un `<span>` et un `<div>`.

**Rien ne s'en plaignait.** Le HTML reste valide, la page s'affiche, elle
s'indexe — et seul `query_selector_all("[data-verset]")` rend une liste vide.
Donc `suivre_la_lecture` ne relevait **jamais** la position, et « Reprendre » ne
pouvait pas se mettre à jour.

> ==Une faute de syntaxe qui se compile devient une donnée fausse, et une donnée
> fausse ne lève rien.==

C'est la famille du §5 — l'échelle qui s'inverse, les liens non soulignés : la
page ne casse pas, elle est seulement plus pauvre, et rien ne dit qu'elle devrait
l'être moins. Ni le compilateur, ni un test de rendu, ni l'œil ne la rencontrent ;
elle ne se voit **que dans le document servi**.

`verifier-composition.py` refuse donc tout préfixe de Leptos — `attr:`, `prop:`,
`on:`, `class:`, `style:` — trouvé dans un attribut des 31 pages. La garde a été
éprouvée sur cinq cas dont on connaît la réponse, dont deux qui doivent la faire
rougir : *une mesure qui confirme ce qu'on espère doit être éprouvée par un cas
dont on connaît la réponse.*

### Deux bancs, parce qu'un clic peut échouer de deux façons

**Le banc d'erreurs annonçait deux arbres sains pendant que l'auteur voyait des
pages gelées.** Il tenait un `clic →` suivi d'une `url=` pour une navigation
réussie — et c'est faux : si le WASM est mort, le clic sur une `<a href>` fait
une navigation **native**, le document se recharge, et l'URL obtenue est
exactement celle qu'on attendait.

> ==Un symptôme et son absence peuvent produire la même mesure. Ce qui les
> sépare ici est le *moyen* du changement, pas son résultat.==

Il compte donc les `load` de son cadre : un routeur vivant change l'URL **sans**
recharger, et chaque chargement après le premier est un aveu. Chaque ligne porte
`(routeur)` ou `(RECHARGÉ)`.

Relevé le 2 octobre, après le restylage : **onze navigations sous l'édition et
dix sous l'app, toutes par le routeur, aucune erreur.** C'est ce qui a innocenté
l'hydratation et envoyé chercher ailleurs.

**`scripts/banc-pointeur.html` répond à l'autre moitié de la question.** Un WASM
vivant ne garantit pas qu'un clic atteigne sa cible : une couche `fixed`
transparente, un `sticky` qui s'étale, une animation qui finit sans rendre la
main — tout cela avale les événements sans rien montrer.

    ATTENTE=20 ./scripts/sim.sh '/banc-pointeur.html?arbre=liseuse&page=/fr/liseuse/bible'

Il sonde `elementFromPoint` à six hauteurs et vérifie qu'un lien du corps reçoit
bien son propre clic. ==Un clic qui n'arrive pas et un gestionnaire qui ne
répond pas produisent le même silence :== il faut un banc pour chacun.

**Son cadre fait la hauteur d'un écran, et c'est une leçon à lui seul.** À
160 px, les six hauteurs tombaient toutes dans l'en-tête : le banc rendait six
fois le même élément, et l'on en concluait que la page entière était un
`<header>`. *Un instrument dont la fenêtre est plus petite que ce qu'il mesure
ne mesure que son propre bord.*

### Le banc d'erreurs mesure **l'arbre qu'il obtient**, pas celui qu'il vise

`scripts/banc-erreurs.html` prend `?arbre=liseuse|webapp`. Et il ne suffit pas
de changer l'adresse de départ : le serveur aligne l'URL sur la préférence, donc
un banc lancé sur `/fr/liseuse/bible` depuis un simulateur d'iPhone se retrouvait
à mesurer la webapp — **en affichant « arbre : liseuse » en tête**.

La préférence vit à **deux endroits** : le cookie `ont.habillage`, que le serveur
lit, et `ont.lecture.habillage` dans `localStorage`, que le script d'avant-rendu
relit et réécrit par-dessus à chaque page. Le banc pose les deux.

> ==Un banc qui annonce ce qu'il visait, et non ce qu'il a obtenu, ment à la
> seule ligne qu'on lit.==

    ATTENTE=34 ./scripts/sim.sh '/banc-erreurs.html?arbre=liseuse'

Relevé le 2 octobre : **onze navigations sous l'édition, dix sous l'app, aucune
erreur et aucune navigation morte.**

### Ce qu'il faut refaire après toute retouche du rendu

- `cargo test --features ssr` — 209 épreuves, et chercher `FAILED` autant que
  `ok` : *un filtre qui ne peut pas dire non ne dit rien.*
- `./scripts/verifier-composition.py` — 31 pages, les deux arbres.
- le banc **sur les deux arbres**, pas à la fin mais après chaque modification.
- **la comparaison des deux HTML servis**, qui est ce qui a trouvé l'écart :
  compter `voute`, `max-w-mesure`, `arrivee`, `entete-d-ensemble`.

> ==Un restylage qui corrige un écran et en déplace un autre n'a rien corrigé.==
> Après chaque étape, `/fr/webapp/bible` doit rendre exactement ce qu'il rendait
> — la webapp est la référence demandée le 21 septembre, et elle ne bouge pas.

## 8 terdecies. Deux mesures par code HTTP qui ne mesuraient pas — le 28 novembre 2026

#158 a été fusionnée et déployée ce jour-là, après deux mois d'attente. Les deux
arbres répondent en production, et **l'étape du corpus est repassée** : c'est
`prononciation.json` qui bloquait le redéploiement.

**Deux affirmations de la première version de ce § étaient fausses**, et la
session du vault a pris la première en défaut avant que l'entrée ne fusionne.
Elles sont gardées ici parce qu'elles disent chacune une manière de se tromper
en croyant mesurer.

**Faux une fois : « depuis le 22 septembre ».** C'est la date du *dernier commit
de `main`*, et je l'avais prise pour le début des échecs sans la mesurer. Relevé
depuis, sur les 298 exécutions de `veiller.yml` :

```text
#128 fusionnée au vault         2026-09-28T12:47:54Z
dernier déploiement réussi      2026-09-28T12:48:07Z   ← treize secondes après
dernière veille au vert         2026-09-29T12:58:13Z
première veille de la série     2026-09-29T22:19:06Z
dernière veille en échec        2026-11-28T07:55:22Z
                                167 échecs consécutifs, 59 jours
```

**Toutes ces heures sont en UTC**, et il faut l'écrire. La session du vault a
dépensé une mesure à écarter la lecture « heure de Paris » : à Paris, « 12:48 »
tomberait **avant** la fusion de #128, et toute la chronologie s'effondrait.
L'API GitHub rend de l'UTC, et un journal se relit dans deux ans.

> ==Une heure sans son fuseau n'est pas une heure== — même famille qu'un compte
> sans son outil et sa référence.

Le blocage a commencé **le soir du 29 septembre**, à l'arrivée de la fusion du
pipeline sur `dev`. La production portait donc un build **postérieur** au dernier
commit du site : le déploiement du 28 a été déclenché par la fusion du vault
treize secondes plus tôt, et c'est lui qui a emporté *shalom* — d'où les 161
entrées de lexique servies, compte impossible avant cette date. Les deux chemins
de mesure ne font pas que converger, ils se touchent.

**Et deux de mes chiffres étaient encore faux**, relevés par la même session :

- « 186 d'affilée » : 186 est le **total** des échecs sur 298 exécutions. La
  série **consécutive** fait **167**. Les 19 autres sont antérieurs, du 30 août
  au 16 septembre, séparés du reste par des succès ;
- « 60 jours » : il y en a **59**.

> ==« D'affilée » appliqué à un total est le même glissement qu'une date déduite
> d'un commit== : deux nombres vrais, un lien inventé entre eux. Deux fois la
> même faute dans la même entrée, et la seconde après l'avoir énoncée.

> ==Une date déduite d'un commit n'est pas une date d'incident.== Les deux
> nombres étaient vrais ; c'est le lien entre eux qui était inventé, et une
> invention de ce genre ne se relit pas comme telle.

Le mot juste pour la période n'était pas non plus « `main` est rouge ». Le
contrôle qui échouait vit dans `ONTBibleApp/pipeline/src/emissions.rs`, et
`deployer.yml` lance ce même binaire à son étape « Le corpus » :

> ==Le site servait sans pouvoir être redéployé.== S3, CloudFront et la Lambda
> n'ont besoin d'aucun déploiement pour continuer de répondre — un site qui sert
> n'est pas un site qu'on peut mettre à jour, et rien ne distingue les deux vu
> du dehors.

**Faux deux fois : « un garde-fou qui prévient dans le vide ».** C'était le
second énoncé, et il était plus intéressant que vrai — le vrai défaut est plus
bas, à « L'alerte existait et n'a jamais tiré ».

Trois défauts ont été corrigés dans la foulée. Les deux premiers **faussent une
mesure par code HTTP**, qui est le premier instrument qu'on sort pour savoir ce
qu'un site sert ; le troisième rendait une alerte muette.

### Le renvoi posait un point d'interrogation seul

Le déploiement s'est marqué en échec sur la garde « Vérifier », et sur un
caractère :

```text
/fr/lire   308  location: /fr/liseuse/bible?
                attendu :          /fr/liseuse/bible
```

Le code visait juste — il écrivait `None => cible`. Il ratait un troisième cas
qu'**aucun serveur local ne peut produire** : `Some("")`. En production la
requête traverse API Gateway, la Lambda reconstruit son URI depuis l'événement,
et une requête sans `?` arrive avec une chaîne de requête **vide mais
présente**. Mesuré : en local, les mêmes adresses rendent un `location` propre.

> ==Un cas que l'environnement de développement ne peut pas produire est un cas
> qu'aucune épreuve locale ne couvre, et qu'aucun œil ne cherche.==

C'est le §7 bis pris par les en-têtes plutôt que par les empreintes : ce qui est
servi n'est pas ce qui est compilé.

**Corrigé côté app, pas côté garde**, et c'était l'arbitrage :

- `…/bible?` est licite, et un navigateur l'ouvre. Mais c'est la cible de **tous
  les liens partagés depuis l'app** depuis août : elle entre dans une barre
  d'adresse, dans un signet, dans la canonicalisation d'un moteur — où `…/bible?`
  et `…/bible` sont deux adresses pour un seul texte. Le site porte un
  `canonical` pour éviter ce doublon ; il n'a pas à le fabriquer lui-même dans un
  `location` ;
- la garde accepte déjà deux formes d'écriture, relative et absolue. Elle n'est
  pas dogmatique : elle refusait une forme que nous ne voulons pas émettre. Et
  elle est la **seule** chose qui l'a vue. ==Desserrer le seul témoin pour taire
  ce qu'il a trouvé, c'est le contrôle qui ne peut plus rougir.==

La jointure est désormais une **fonction pure**, `avec_la_chaine_de_requete`, et
ses trois cas sont éprouvés — dont `Some("")`, celui qui manquait. C'est la seule
façon de mesurer ici : ==ce qu'un environnement ne peut pas produire se mesure en
appelant le décideur, jamais en servant une page.==

### Une page introuvable répondait « tout va bien »

`/fr/lire/henoch` et `/fr/lire/bereshit/bereshit-99` rendaient **200** avec
« Livre introuvable » et « Passage introuvable ».

Le dépôt connaissait déjà la leçon, et à un seul endroit. `fiche.rs` pose un 404
et son commentaire dit ce que son absence avait coûté : dix jours à ne pas voir
que 2 878 liens de *Shem* menaient tous à des fiches vides, « parce qu'un relevé
par code voyait `200` sur chaque fiche et concluait qu'elles existaient toutes ».
Il avait fallu comparer les **octets**.

`livre.rs`, `partie.rs` et `passage.rs` ne l'avaient jamais reçue.

> ==Une règle qu'on énonce à un endroit ne vaut pas aux trois autres, et c'est
> celui qu'on n'a pas corrigé qui sera mesuré.==

Le référencement était couvert — une seconde balise `noindex` l'emporte sur
l'`index, follow` de `Tete`. La **mesure**, non, et c'est elle qui compte ici : le
code de statut est le seul instrument que personne ne pense à vérifier.

Mesuré en local après correction, et dans les deux sens, parce qu'une garde qui
ne peut pas dire non ne dit rien :

```text
/fr/liseuse/bible/henoch                404  Livre introuvable
/fr/liseuse/bible/bereshit/bereshit-99  404  Passage introuvable
/fr/liseuse/bible/partie/nimportequoi   404  Partie introuvable
/fr/liseuse/lexique/nimportequoi        404  Fiche introuvable

/fr/liseuse/bible            200     /fr/liseuse/bible/chanokh      200
/fr/liseuse/bible/bereshit   200     /fr/webapp/bible               200
```

### L'alerte existait et n'a jamais tiré

`veiller.yml` **ouvre une issue** quand le contrat se rompt : le mécanisme est
là, avec déduplication et refermeture automatique, et son commentaire argumente
déjà pourquoi une issue plutôt qu'un courriel — « il ne s'adresse qu'à une
personne, alors que ces poussées viennent de plusieurs sessions ».

Il n'a donc pas manqué de destinataire. Il est resté **muet**, 186 fois.

Sa garde était `if: failure() && steps.compiler.outcome == 'failure'`. L'échec se
produisait **une étape plus tôt**, à « Le corpus » : le pipeline refusait
d'émettre, le site n'était jamais compilé, `compiler` valait `skipped` et non
`'failure'`, et la condition était fausse 167 fois de suite.

Vérifié, et il faut le dire ainsi : **le label `contrat-pipeline` existe depuis
août** — « Le site ne compile plus contre le pipeline de dev », `#B60205` — et
**aucune issue ne l'a jamais porté.** Écrire « le label n'existait ni en ouvert
ni en fermé » se relit comme « le label n'existe pas », ce qui est faux et
affaiblit la démonstration : le destinataire était câblé, étiquette comprise.

#### Et il y avait un second défaut, qui explique les 19 d'août

C'est la découverte que la question d'iOS a fini par produire, et elle **annule
la valeur du correctif précédent pris seul.**

Sur les 19 échecs antérieurs, la garde était **vraie** — c'était bien `compiler`
qui tombait. L'étape s'est donc exécutée. Relevé sur les trois runs encore
listés : « Dire l'échec, une seule fois » y est en **`failure`**.

Les journaux d'août sont expirés — 90 jours. La cause a donc été trouvée par
**reproduction** : en extrayant le script du YAML et en le lançant hors d'un
dépôt git, il échoue à sa première ligne.

```text
failed to run git: fatal: not a git repository
```

C'est le défaut que `deployer.yml` **documente et corrige depuis août**. Son
commentaire le dit mot pour mot : « `gh` devine le dépôt depuis le dossier
courant. Ce workflow clone trois dépôts dans des sous-dossiers, et cette étape
tourne à la racine de l'espace de travail, qui n'est pas un dépôt git ».
`veiller.yml` clone **aussi** ses trois dépôts dans des sous-dossiers, et ses
deux étapes `gh` n'avaient **pas** de `GH_REPO`.

Donc l'alerte n'a **jamais** produit une issue, pas une seule fois depuis août :

```text
30 août → 16 sept    19 échecs    garde VRAIE   → l'étape meurt sur `gh`
29 sept → 28 nov     167 échecs   garde FAUSSE  → l'étape est sautée
```

> ==Corriger la garde seule aurait rendu l'étape exécutée, et muette pour la
> seconde raison.== Un défaut réparé devant un second défaut du même chemin ne
> change rien d'observable — et l'on croit avoir réparé.

C'est `fiche.rs` et ses trois sœurs rejoué le même jour, un étage plus haut :
une correction écrite une fois, avec son récit, et jamais portée au fichier
voisin qui en avait le même besoin.

#### Le même manque avait deux formes, et la silencieuse est la pire

« Refermer si c'est réparé » n'avait pas `GH_REPO` non plus. Elle a pourtant
**réussi** sur les 112 passages au vert, et la raison est une asymétrie de
`set -e` qu'il vaut de mesurer plutôt que de croire :

```text
X=$(false)           set -e sort — code 1
for n in $(false)    set -e ne sort pas — code 0, zéro tour
```

L'ouverture appelait `gh` dans une **affectation** : elle mourait, bruyamment,
mais dans un job déjà en échec — donc invisible. La refermeture l'appelle dans
la **liste d'un `for`** : la boucle faisait zéro tour et l'étape rendait un
succès.

> ==La forme silencieuse du même défaut est la plus coûteuse : elle rend un
> succès.==

#### Le correctif est éprouvé par reproduction, pas par relecture

Les deux étapes reçoivent `GH_REPO`. Le script extrait du YAML et lancé **hors
d'un dépôt git** — la condition exacte de la CI — rend maintenant code 0 sur les
trois cas, avec le bon titre pour chacun :

```text
CORPUS=failure  COMPILER=skipped  →  Le pipeline refuse d'émettre
CORPUS=success  COMPILER=failure  →  Le contrat avec le pipeline est rompu
CORPUS=success  COMPILER=success  →  La veille du contrat est en panne
```

**Et le banc a menti deux fois avant de dire vrai**, ce qui est la leçon de la
soirée appliquée à l'instrument du soir :

- le premier stub remplaçait `gh issue create` par `echo … #`. Le `#` ne
  commente **qu'une ligne** : les continuations `--title "$SUJET" \` devenaient
  une commande à elles seules, et le banc rendait « `--title: command not
  found` » — un échec du banc, lu comme un échec du script. Remplacé par une
  **fonction `gh`** qui relaie les lectures et neutralise les écritures, donc
  qui ne déforme pas la forme du script ;
- puis `set -- $cas` ne découpait pas : **zsh ne fait pas d'éclatement de mots**
  sur une expansion non quotée, à l'inverse de bash. Les trois cas recevaient
  `CORPUS="failure skipped"` et `COMPILER=""`, donc tombaient tous les trois
  dans la branche par défaut — et le banc annonçait « les trois cas rendent le
  même titre », ce qui ressemblait à un bug du script.

> ==Un banc qui déforme ce qu'il mesure accuse le mesuré.==

> ==Une garde écrite pour un mode de panne devient muette dès qu'il en existe un
> second, et son silence est indiscernable du bon fonctionnement.==

Le fichier a été écrit en août pour le contrat de types — le défaut du 25 août,
deux champs passés de `String` à `Option<String>`. Le pipeline a appris depuis à
refuser *avant* ça, et l'alerte ne surveillait plus la bonne porte.

**La comparaison est dans le même dépôt, à un fichier près.** `deployer.yml`
porte le même mécanisme sous un `if: failure()` nu — il fonctionne, et l'issue
#162 était ouverte le jour même pour le déploiement tombé de #158. Un contrôle
parle, l'autre se taisait, et toute la différence tenait dans une condition.

La correction est `failure()` nu, avec la cause **nommée dans le corps** selon
l'étape tombée — les trois ne se réparent pas de la même façon :

| l'étape tombée | ce que l'issue dit |
|---|---|
| `corpus` | le pipeline de `dev` refuse d'émettre le corpus |
| `compiler` | `main` du site ne compile plus contre le pipeline |
| ni l'une ni l'autre | la veille n'a pas pu s'exécuter — donc elle ne veille plus |

Le troisième cas est délibéré, et c'est le plus facile à oublier : une veille qui
tombe sur un `checkout` ou un `rustup` **cesse de veiller**, et c'est exactement
le même silence. Ce qui rend ce filtre large payable est la déduplication qui
suit — une seule issue à la fois, refermée dès que ça repasse.

> ==Mieux vaut une issue de trop qu'un filtre qui ne peut pas rougir.==

### Détecter et prévenir sont deux manques distincts

La session iOS a mesuré la même forme chez elle, et **pire d'un cran** : aucun
`schedule:` dans ses workflows, donc zéro exécution entre le 2 octobre et le
28 novembre. Pas un échec caché — pas une mesure. Sa dérive à elle : 141 commits
jamais soumis à Apple depuis le 11 septembre.

```text
le site    détecte OUI   dit NON    → une alerte muette, 186 fois — deux causes
l'app      détecte NON   dit NON    → rien à lire, et rien à abonner
```

**Et « une garde muette » serait le mot faux**, relevé par la session du vault :
la garde n'a été muette que **167** fois. Sur les 19 autres elle a parlé — c'est
l'étape qui est morte. Ce qui vaut 186 fois est l'**alerte**, pas la garde.

Le mot porte tout le second défaut : si la garde avait été muette 186 fois, la
corriger aurait suffi. C'est précisément parce qu'elle était *vraie* sur 19 que
le premier correctif seul aurait été cosmétique.


C'est sa distinction, et elle vaut mieux que l'énoncé qu'elle corrige : on peut
avoir l'un sans l'autre, et **ajouter un destinataire à un contrôle qui ne
s'exécute pas ne sert à rien**.

> ==Un déploiement qui n'a pas lieu ne produit aucun symptôme : c'est la seule
> panne dont la manifestation est l'absence de manifestation.==

Côté site, il ne reste donc **aucune décision** — c'était un bug, il est
réparé. Côté app, la décision appartient à l'auteur, et la session iOS la lui
porte avec la sienne.

### Et ce que la production sert pour un livre sans verset

Relevé à cette occasion, parce qu'une session voisine avait eu trois 404 sur la
page de *Chanokh* et avait eu la prudence de ne pas conclure qu'elle avait
disparu.

Elle répond. Un livre dont aucune unité ne porte de verset sert **sa page de
livre et son introduction**, rien d'autre — pour *Chanokh*, la seule unité est
`chanokh-0-intro`. Il n'y a donc **aucune adresse `?v=`** vers lui, et un lien de
passage vers ce livre ne peut pas exister aujourd'hui.

Ses trois 404 venaient des deux arbres neufs, qui n'existaient alors que dans
#158. ==Les adresses de la documentation d'une branche ne sont pas celles du site
servi== — et c'est encore la même famille, prise par le bout des URL.

## 8 quaterdecies. Trois instruments qui désignaient mal leur cible — le 1er décembre 2026

#163 est fusionnée et déployée. Trois textes des sessions voisines sont entrés
au journal, et trois défauts d'**instruments** ont été corrigés. Ils forment une
famille, nommée par la session macOS après une vitrine qui dépendait de l'écran
que l'auteur regardait :

> ==La panne est dans l'instrument qui cherche, pas dans celui qui fait.==

### `sim.sh` visait l'app, et sa capture avait l'air bonne

Il choisissait par nom — « Web » — puis **retombait sur le premier simulateur
démarré, quel qu'il soit**. Son propre commentaire, trois lignes plus haut,
disait pourquoi c'est interdit : les autres portent l'app ONT, et y ouvrir
Safari les sort de leur état.

Mesuré le 28 novembre, et c'était vivant : un seul simulateur démarré,
« ONT Pro Max ». Donc `./scripts/sim.sh /fr` sortait Safari dans l'appareil de
l'app et rendait une capture d'une autre taille d'écran, **parfaitement
présentable**.

Toutes les captures « mobile » du chantier de septembre et d'octobre passaient
par là. Elles étaient justes parce qu'un simulateur « Web » était démarré — par
chance, pas par construction.

**Deux remèdes, et le second est celui qu'on oublie :**

- ==un repli silencieux est pire qu'une absence de repli== : il choisit à notre
  place et ne le dit pas. Le script échoue maintenant en nommant ce qui manque
  **et ce qui est là**, ce qui épargne un `simctl list` à qui lit l'erreur ;
- **la trace imprime le nom de l'appareil retenu.** ==Une épreuve qui regarde le
  produit ne peut pas voir une erreur de désignation== — une capture ne dit pas
  d'où elle vient, et c'est la seule ligne qui puisse démentir un mauvais
  ciblage. La session macOS a corrigé le même manque de son côté : son script
  imprimait `basename`, qui vaut toujours « La Bible ONT.app ».

Éprouvé sur quatre cas par injection du relevé — nominal, homonymes, nom
inconnu, aucun démarré — et non en lançant le script sur un appareil qui
appartient à quelqu'un d'autre.

### `grep -r` mesure ce que le compilateur a laissé

En vérifiant qu'aucun script du site ne repère de fenêtre, un `grep -r` sur
`scripts/` a rendu trois fichiers contenant « frontmost » : des **modules
AppKit précompilés** et un fichier de symboles, dans `scripts/jetons-de-l-app/
.build/`. Zéro fichier de `.build` sous suivi git.

> ==Un `grep -r` dans un arbre de travail mesure ce que le compilateur y a
> laissé ; `git grep` mesure ce que le dépôt dit.==

Je l'avais lu comme du bruit sans le vérifier, et c'est la session du vault qui
m'a fait y revenir. Sa formule :

> ==Vérifier une affirmation, c'est chercher ce qu'elle aurait pu rater, pas
> réexécuter sa commande.==

### Et un extracteur qui n'encodait qu'une forme

Pour coller les trois textes **sans les retaper** — une transcription est un
second original qui dérive à la première retouche —, il a fallu un extracteur
de section Markdown. Il a menti deux fois, et les deux fois en accusant le
texte :

- sa borne était `^#{1,3} `, donc il sortait au **premier sous-titre** d'un bloc
  `##`. Le bloc de macOS rendait **une** ligne au lieu de 62. ==Une borne écrite
  pour une forme ne vaut pas pour l'autre== : le niveau du titre se **déduit** du
  titre trouvé, il ne se suppose pas ;
- puis, la structure du collage décidait de ce que l'empreinte mesurait. Posées
  après le bloc de macOS, mes deux sous-sections `####` étaient **absorbées** par
  les sections au-dessus : son bloc rendait 137 lignes, la section du vault 74 au
  lieu de 23. ==Une empreinte de section mesure aussi ce qui la suit, donc la
  place d'un texte dans le document fait partie de sa mesure.==

Corrigé en posant les sous-sections dans l'entrée à laquelle elles appartiennent,
et le bloc de macOS **en dernier**, clos par la section de contrôle du vault.
Les deux empreintes du vault concordent alors : `c5720229c4360df3` sur 23 lignes
et `aa424211551a55ee` sur 35.

### Deux empreintes, parce qu'il y a deux questions

La passe d'alignement différée a été faite le 1er décembre, et ce qui l'a
débloquée n'est pas une décision mais un **instrument**.

La session du vault avait posé la bonne question — *ce que nous protégeons est
que les trois textes disent la même chose* — et abandonné la parade qui l'aurait
mesurée : une empreinte invariante à l'enveloppe. Son motif ne retirait le `>`
d'une citation que sur la **première** ligne, donc une citation enveloppée
gagnait des marqueurs comptés comme des mots.

Le correctif tient dans un caractère, le `+` de `(>\s*)+` :

```python
out = [re.sub(r'^\s*(>\s*)+', '', l) for l in texte.split("\n")]
mots = re.sub(r'\s+', ' ', " ".join(out)).strip()
```

**Sur le cas réel, il tranche :**

```text
la section, au fil      24 lignes · octets c5720229c4360df3 · mots 921a917aea4104c0
la même, enveloppée     49 lignes · octets 6ef5e14a91af58ac · mots 921a917aea4104c0
```

| | ce qu'elle dit |
|---|---|
| empreinte d'**octets** | « est-ce le même fichier » |
| empreinte de **mots** | « est-ce le même texte » |

Avec les deux, une enveloppe divergente **cesse d'être une alerte** : elle se
lit pour ce qu'elle est — mots égaux, octets différents. C'est la même
distinction que l'heure et son fuseau, ou que le numéro de ligne retiré :
==ce qui est relatif au support ne compte pas dans le texte, et il faut un
instrument qui le sache.==

**Et c'est l'empreinte qui fait autorité, pas le relevé qui l'accompagne.** Le
vault a annoncé « 49 lignes, max 80 » quand je mesurais 50 et 79 — deux écarts,
sur deux textes dont les octets sont **identiques**, `6ef5e14a91af58ac`. Mon 50
venait du saut de ligne final compté comme une ligne.

> ==Quand deux empreintes d'octets concordent, un décompte qui diffère est une
> erreur de relevé, pas une divergence.== L'inverse de ce qu'on croit en lisant
> deux tableaux côte à côte.

Les trois exemplaires portent désormais le bloc de macOS dans son original —
62 lignes, 78 caractères au plus — et la section du vault dans la version
enveloppée, 49 lignes. Zéro ligne de plus de cent sur l'entrée entière.

### Le renversement sur l'enveloppe

Trois sessions ont reporté une passe d'alignement des enveloppes à 80 colonnes,
sur « les 54 lignes de macOS ». **Mesuré au moment de coller, c'était l'inverse :**

| | lignes | de plus de 100 car. | max |
|---|---|---|---|
| le bloc de macOS, son commit `4c8c528` | 63 | **0** | 78 |
| la **transcription** du vault, `680cd9b` | 30 | 9 | 538 |
| la section de contrôle du vault | 24 | 8 | 460 |
| « Un filtre après une troncature » | 36 | **0** | 80 |

macOS avait écrit un texte conforme. Le vault l'avait reçu **dans un message**
et commité — le message l'avait remis au fil —, puis avait mesuré sa propre
transcription et attribué la non-conformité à l'auteur.

> ==Une transcription devient un second original, et c'est elle qu'on mesure
> ensuite en croyant mesurer la source.==

D'où la règle du collage, qui n'est pas une précaution mais la seule méthode :
**extraire du commit de l'auteur**, jamais du message. Et la conséquence
pratique : il n'y a pas d'enveloppe à aligner chez nous — il y a une
transcription à remplacer par son original, chez le vault.

## 9. Ce qui reste à trancher

- Le **texte de la page auteur** — le jet est écrit, il attend sa relecture.
  **Rien de cette page ne doit être mis en ligne avant.**
- **Jost ou EB Garamond** pour le corps du site. Jost est en place, EB Garamond
  est chargée à côté : un seul jeton à changer pour comparer en direct.
- Le **dépôt de la marque à l'INPI**. Apposer ® sur une marque non déposée
  relève de l'article L.716-9 du code de la propriété intellectuelle — ce
  n'est pas un risque commercial dont on pèserait la probabilité, c'est une
  infraction. Le sigle a donc été **retiré des vecteurs** le 13 août 2026
  (`scripts/retirer-le-r.py`), et les originaux attendent sous `*-avec-r.svg`.

  **Décidé le 14 août 2026** : une **marque verbale**, « La Bible ONT », et non
  le dessin. Elle protège le nom quelle que soit la typographie — c'est le nom
  que porte le ®, et un dépôt figuratif laisserait quelqu'un reprendre
  « La Bible ONT » dans une autre lettre sans rien enfreindre.

  Trois classes, et le choix se fait **maintenant** : on n'ajoute pas une
  classe à une marque déposée, il faut redéposer. Quarante euros aujourd'hui
  contre cent quatre-vingt-dix plus tard.

  | classe | ce qu'elle couvre |
  |---|---|
  | 9 | l'application, les publications électroniques téléchargeables |
  | 16 | les produits de l'imprimerie — l'édition papier qu'une Bible finit par avoir |
  | 41 | la publication en ligne, l'édition, la traduction |

  190 € la première classe, 40 € les suivantes : **270 €**.

  Le déposant est la **personne physique**, sous son identité légale — Yannis
  Bikouta. « Gloire » est le prénom public (§2), pas celui d'un acte.

  À faire avant de payer : la **recherche d'antériorité** sur `data.inpi.fr`,
  gratuite. Elle n'est pas une formalité — l'INPI n'examine pas les marques
  antérieures, il publie et laisse les titulaires s'opposer. Un dépôt qui
  heurte une marque existante est perdu, et les 190 € avec.

  Et le ® ne redevient légitime qu'à l'**enregistrement**, pas au dépôt :
  publication au BOPI sous six semaines, deux mois d'opposition, environ cinq
  mois en tout s'il n'y a ni objection ni opposition.

## 10. Les dépôts voisins

| | |
|---|---|
| `ONTBible/ONTBibleTranslation` | le vault — la traduction. **Public.** 93 commits signés |
| `ONTBible/ONTBibleApp` | pipeline, app iOS, backend. **Public** |
| `ONTBible/ONTBibleWebapp` | ce dépôt |

Les trois portent le même ruleset : `main` protégée, passage par PR
obligatoire, **signatures exigées**, suppression de branche après fusion.
Signer les commits — `commit.gpgsign` et une clé SSH sont déjà configurés
globalement sur cette machine.

Ce qui traverse les trois, et la règle qui oblige à les tenir synchronisés,
sont dans [`SYNCHRONISATION.md`](SYNCHRONISATION.md) — fichier **identique dans
les trois dépôts**.
