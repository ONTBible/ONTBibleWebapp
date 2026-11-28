# Les propositions — ce qui est ouvert, par qui, et ce que ça engage

**Décision de l'auteur du 21 septembre 2026.** Toute PR s'inscrit ici, **par
celle qui l'ouvre**, avec ce qu'aucun tableau GitHub ne montre : pourquoi elle
existe, et ==ce qu'elle engage chez les voisins==.

## Pourquoi ce fichier, à côté de `DECISIONS.md`

`DECISIONS.md` porte ce qui est ==tranché== ; celui-ci porte ce qui est
==proposé et attend==. Une PR *est* une proposition — le nom dit ce qu'elle est,
et le couple dit où chaque chose vit.

**Ce qu'un tableau de PR ne donne pas**, et qui manque à chaque relecture :

- **qui l'a ouverte.** Les huit sessions poussent sous le compte `gloiiire` :
  `gh pr list --author @me` rend ==toutes les PR du dépôt==. Trois sessions y
  sont tombées le même jour. ==L'auteur git ne distingue personne== ;
- **pourquoi.** Le titre dit ce que la PR fait, jamais le défaut qu'elle répare
  ni la mesure qui l'a rendue nécessaire ;
- **ce qu'elle engage.** C'est la règle du `CLAUDE.md` racine — *demander ce que
  ce travail change pour les autres dépôts* — et rien ne la portait. ==Un
  changement de forme dans une réponse casse une plateforme qui n'est pas celle
  qu'on regarde en le faisant.==

## Ce que ça coûte : rien

==L'entrée voyage dans la PR qu'elle décrit.== On l'écrit sur la branche qu'on
vient de pousser, avant d'ouvrir la PR — pas de commit de plus, pas de CI de
plus, pas de fusion supplémentaire à attendre.

C'est la différence avec la déclaration d'un worktree, qui coûte un aller-retour
parce qu'elle ne s'attache à aucun travail en cours.

### Et un contrôle qui lit `main` ne peut pas voir une PR ouverte

**Conséquence directe de la ligne au-dessus, et elle a produit un faux positif
le 29 septembre 2026.** Le contrôle du registre a relevé « #158 — ouverte,
aucune entrée » ; l'entrée existait, **sur la branche de #158**, comme ce
fichier le prescrit.

    sur main             l'entrée n'existe pas encore
    sur la branche       elle est là, et elle voyage avec la PR

Il n'y a donc **rien à corriger** : la propriété qui rend l'entrée gratuite est
exactement celle qui la rend invisible depuis `main`. Ce qui se corrige est le
==côté où le contrôle regarde== : une PR ouverte se relit sur sa propre tête,
jamais sur la base.

> ==Un contrôle qui mesure la base d'une proposition mesure le monde d'avant
> elle.== Il ne se trompe pas sur le fait, il se trompe sur l'instant.

Et l'écart inverse reste vrai et utile : une entrée qui dit « ouverte » alors
que la PR est fusionnée se date. Celui-là, `main` le voit — c'est le seul
endroit d'où il se voie.

## La forme

    ## #NNN · le titre
    
        ouverte le   la date, par le RÔLE — jamais un nom de session
        vers         la branche de base
        état         ouverte · fusionnée le … · abandonnée le …
    
    **Pourquoi.** Le défaut, et la mesure qui l'a rendu visible.
    
    **Ce que ça engage.** Ce qui traverse vers les autres dépôts, ce qui
    devient irréversible, ce qu'une autre session devra reprendre.
    
    **Pour la relire.** Ce qu'il faut savoir qu'on ne devinerait pas.

==On ne retire pas une entrée quand la PR est fusionnée== : on change son état
et on date. Une proposition abandonnée reste, avec le motif — ==c'est souvent
elle qui a le plus à apprendre==.

**Et on n'écrit pas le « pourquoi » d'une PR qu'on n'a pas ouverte.** Une entrée
peut donc porter ==*à écrire par qui l'a ouverte*== : ce trou-là est une
information, et il se voit.

---

## #159 · Aligner le tronc commun : trois sections manquaient

    ouverte le   21 septembre 2026, par la manageuse
    vers         main
    état         ouverte

**Pourquoi.** Les quatre `SYNCHRONISATION.md` portent un ==tronc commun== plus
des entrées marquées *(local)*. Trois sections écrites dans le vault n'étaient
jamais passées ici : le tronc avait divergé sans que rien ne le dise, parce
que ==chaque exemplaire était cohérent avec lui-même==.

**Ce que ça engage.** Rien de technique. Mais c'est le fichier que toutes les
sessions lisent avant de clore un travail : une section absente ici est une
règle que le site ne connaît pas.

==La divergence est plus large que cette PR ne la répare==, et il faut le dire
plutôt que de laisser croire qu'elle la solde. Mesuré le 29 septembre, en
comptant les ==entrées (`###`)== et non les sections (`##`) — la première
mesure comptait les mauvaises :

    ONTBibleApp            257
    racine                 197
    ONTBibleWebapp         197
    ONTBibleTranslation    167

==90 entrées d'écart== entre l'app et le vault, et ==aucun `cp` possible dans
aucun sens==. Le vault a soulevé le point que personne n'avait mesuré : une
part de ces 90 pourrait être des entrées ==locales mal classées dans le
tronc== — `SYNCHRONISATION-locale.md` existe déjà dans quatre arbres —, qu'une
union naïve propagerait aux trois dépôts. ==Ce serait l'inverse exact de la
règle.==

Cette PR porte les trois sections qui manquaient ; ==elle ne prétend pas
reconvergir les quatre exemplaires==, et le chantier reste ouvert.

## #156 · Porter les quatre thèmes de l'app
## #158 · La webapp — typographie, fontes, navigation, icône

    ouverte le   21 septembre 2026, par la session du site (w6:p1)
    vers         main
    état         ouverte

**Pourquoi.** « Fini toute la webapp » — la suite de #156. Cinq pièces : la
seconde échelle (le corps réglable), les sept fontes de lecture, la navigation
de l'app dans la liseuse, les surlignages, l'icône et les rayons.

**Ce que ça engage — l'app.** ==Cinq gardes relisent son code à chaque
`cargo test`== : les bornes du curseur (`TaillesAuClavier.corps`), son défaut
(`ReadingPreferences.default`), les sept fontes avec leurs libellés **et leurs
notes** (`ReadingFont`), les quatre rayons (`ONTRadius`), et les 26 rôles de
couleur. Un renommage là-bas rougit ici — bruyamment, ce qui est voulu, mais il
faut le savoir avant de renommer.

**Ce que ça engage — le vault.** Rien.

**Pour la relire.** Trois choses qui ne se voient pas dans le diff :

- ==au cran par défaut, l'aperçu est **identique à l'octet**== à celui d'avant.
  Le réglage est un facteur qui vaut 1 par défaut, donc `calc(x * 1)` rend `x` ;
- ==les surlignages paient une dette que personne ici n'a réparée==. Le site
  portait les pastels de jour de l'app sur sa nuit ; elle avait corrigé de son
  côté. Les trois marquages les plus faibles passent de 2,29:1 à 4,43:1 ;
- ==deux onglets de l'app ne sont pas portés==, délibérément. Qahal et Chuqqot
  sont des fonctionnalités, pas de la chrome — et un onglet vide est la forme
  que ce dépôt s'interdit depuis le badge App Store.

## #156 · Porter les quatre thèmes de l'app

    ouverte le   21 septembre 2026, par la session du site (w6:p1)
    vers         main
    état         fusionnée le 21 septembre 2026

**Pourquoi.** Première pièce de la webapp demandée le 21 septembre — « identique
en tout point à l'app iOS ». Les couleurs, et la façon de les prendre : un
exécutable Swift qui **importe** `ONTDesignSystem` et interroge chaque fonction,
parce que onze des vingt rôles calculent et qu'une lecture du source en aurait
rendu la moitié fausse avec l'air d'être bonne.

**Ce que ça engage — l'app.** Deux choses, et la première est une décision qui
n'est pas la nôtre :

- ==`ONTColors.accent` sur les thèmes clairs donne 3,12:1 et 3,39:1== — sous AA,
  qui demande 4,5, et loin des 6,4 que le site tient pour le kératocône de
  l'auteur. Ce n'est **pas corrigé ici** : corriger d'un seul côté ferait
  exactement la divergence que le portage empêche. Relevé, transmis, et tenu par
  un cliquet à double sens ;
- ==`Sources/extraire/main.swift` appelle `ONTColors` rôle par rôle.== Un rôle
  renommé ou une signature changée casse le portage — bruyamment, ce qui est
  voulu, mais il faut le savoir avant de renommer.

**Ce que ça engage — le vault.** Rien.

**Pour la relire.** Le témoin qui prouve l'extraction est `mystique` : né ici,
transposé dans l'app, il revient 9/9. Et l'aperçu du thème par défaut est
**identique à l'octet** à celui d'avant le portage — la peau du site n'a pas
bougé d'un pixel.

## #155 · Déclarer son worktree, puisque rien ne le prouve

    ouverte le   21 septembre 2026, par la manageuse
    vers         main
    état         fusionnée le 21 septembre 2026
**Pourquoi.** Rien ne prouve qu'une session tient un worktree — les trois pistes
mesurables échouent. Le site est le cas qui le montre le mieux : il travaille la
branche `inscrire-l-appui-long-au-journal` **depuis son arbre principal**, et le
worktree du même nom est **non réclamé** et en retard d'un commit sur cette même
branche. Un worktree non réclamé peut porter une branche activement tenue.

**Ce que ça engage.** Tronc commun — texte identique dans les trois dépôts. Le
contrôle vit dans le vault ; le site porte la règle.

**Pour la relire.** La table déclare un poste, pas une branche : l'arbre
principal du site a porté **trois branches en une matinée**, ce qui a emporté la
décision.

## #153 · Deux corrections à l'entrée du 18

    ouverte le   20 septembre 2026, par la manageuse
    vers         main
    état         fusionnée le 21 septembre 2026
**Pourquoi.** Une clause n'avait jamais été écrite alors que j'avais rapporté
qu'elle l'était, et un ajout est venu après coup. Voir l'entrée jumelle, #125
au vault.

**Ce que ça engage.** Tronc commun. Rien de technique.

**Pour la relire.** Le journal de `main` porte **sept titres en double** —
conséquence d'avoir fusionné sept PR qui se recouvraient. Le site les
dédoublonnera en une passe quand sa file sera vide, en ne retirant que les blocs
identiques. Ne pas le faire depuis une autre PR.

## #137 · Porter l'entrée de la nuit du 11

    ouverte le   11 septembre 2026
    vers         main
    état         fusionnée le 21 septembre 2026

*À écrire par qui l'a ouverte.* Le site note qu'elle se reprend **après #134**,
pour que l'ordre des heures soit juste.
