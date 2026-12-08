use leptos::prelude::*;

use crate::interface::design::{Lien, PageLegale};
use crate::interface::pages::confidentialite::CONTACT;
use crate::interface::tete::Tete;

/// `/fr/accessibilite` — ce qui est mesuré, et ce qui ne l'est pas.
///
/// ## Pourquoi elle existe
///
/// Apple a ouvert le 5 octobre 2026 les **Accessibility Nutrition Labels** sur la
/// fiche App Store : neuf cases par famille d'appareils, et un champ facultatif
/// **Accessibility URL** — un lien vers une page à nous, affichée publiquement.
///
/// Les cases sont un contrat **binaire**, et la barre d'Apple n'est pas « l'app
/// en a un peu » : *« users must be able to complete all of the app's primary
/// tasks with that feature »*. L'URL est l'endroit où l'on dit les nuances que
/// neuf cases ne peuvent pas porter.
///
/// ## Elle sert quelqu'un en particulier
///
/// L'auteur a un **kératocône bilatéral sévère** : il voit à moins d'un dixième
/// d'une vue normale, avec ses lunettes. Les décisions de ce site — le mode
/// sombre, le corps à 21 px, le plancher de contraste à 6,4:1 au lieu des 4,5
/// qu'exige AA — ne sont pas des égards, ce sont les conditions pour qu'il lise
/// sa propre traduction.
///
/// ## Et elle doit se tenir à sa propre exigence
///
/// Une page d'accessibilité qui sur-promet est réfutée par elle-même. Donc :
/// les deux écarts mesurés du site y sont écrits, l'or sur fond clair et la
/// glose, avec leurs chiffres et la raison pour laquelle ils n'ont pas été
/// corrigés d'office.
///
/// ## Les huit attributs du Mac — mesurés, pas relayés
///
/// La page affirme que la déclaration Mac porte **huit** attributs là où
/// l'iPhone et l'iPad en portent neuf. C'est une affirmation **sur Apple**, sur
/// une page que sa fiche affiche : elle se tient par une mesure ou ne se tient
/// pas.
///
/// Une session voisine l'a d'abord donnée de mémoire, et elle a été **refusée**
/// à ce titre. Elle est revenue avec sa trace, et celle-ci a été relue à la
/// source plutôt que crue :
///
/// ```text
/// run 48161628672 · fiche.yml · device · 2026-12-08T21:07Z · success
///   déclaration IPHONE (PUBLISHED)   déjà conforme
///   déclaration MAC (PUBLISHED)
///     « largertext » n'a pas d'équivalent parmi 8 attributs rendus
/// ```
///
/// Et ce que « 8 » compte a été vérifié dans le script, pas supposé —
/// `.github/scripts/accessibilite.py` de `ONTBibleApp` :
///
/// ```python
/// decls = c.get(f"apps/{app}/accessibilityDeclarations")["data"]   # l. 83
/// drapeaux = {k: v for k, v in attributs.items()
///             if isinstance(v, bool)}                              # l. 104
/// ```
///
/// Donc huit **champs booléens rendus par le serveur d'Apple**, et non huit
/// cases vues sur un écran. ==Un fait qu'on publie sur un tiers se lit à sa
/// source, ou ne se publie pas.==
///
/// Et la nuance à ne pas perdre, qui vient de la session macOS : le drapeau
/// absent est **Dynamic Type**, le réglage *système* d'iOS. L'application a
/// néanmoins son propre réglage d'échelle d'interface sur Mac. Les deux ne sont
/// pas la même chose, et les confondre ferait passer une absence d'Apple pour
/// un manque de l'app.
///
/// ==On ne déclare que ce qui est mesuré, et l'on écrit ce qui ne l'est pas.==
///
/// La matière vient de `ONTBibleApp`, `.github/scripts/ACCESSIBILITE.md`, et
/// les trois rapports WCAG qu'elle donne ont été **recalculés ici** avant d'être
/// publiés — pas recopiés.
#[component]
pub fn Accessibilite() -> impl IntoView {
    view! {
        <Tete
            titre="Accessibilité"
            description="Ce que l'application et le site tiennent, ce qui est en cours, \
                         et les deux écarts mesurés — avec leurs chiffres."
            chemin="/fr/accessibilite"
        />

        <PageLegale titre="Accessibilité" mise_a_jour="8 décembre 2026">
            <p>
                "Cette page dit ce qui est "<strong>"mesuré"</strong>", ce qui est en "
                "cours, et ce qui ne tient pas encore. Elle ne promet rien qu'on n'ait "
                "vérifié — une page d'accessibilité qui exagère trompe exactement les "
                "gens qui en dépendent."
            </p>
            <p>
                "Si quelque chose vous bloque, écrivez à "
                <Lien href=format!("mailto:{CONTACT}")>{CONTACT}</Lien>
                ". Dites ce que vous utilisiez et ce qui n'a pas marché. Un blocage "
                "d'accessibilité passe avant le reste."
            </p>

            <h2>"Pourquoi ce projet y tient"</h2>
            <p>
                "L'auteur a un "<strong>"kératocône bilatéral sévère"</strong>" : il voit "
                "à moins d'un dixième d'une vue normale, "<em>"avec"</em>" ses lunettes. "
                "Le mode sombre, le corps du texte à 21 px, le plancher de contraste "
                "à 6,4:1 — là où la norme WCAG demande 4,5 — ne sont pas des égards. "
                "Ce sont les conditions pour qu'il lise sa propre traduction."
            </p>
            <p>
                "C'est aussi pourquoi les écarts sont écrits ici plutôt que tus : il est "
                "le premier à les rencontrer."
            </p>

            <h2>"L'application — ce qui est déclaré"</h2>
            <p>
                "Trois des neuf catégories de l'étiquette d'Apple sont déclarées, et "
                "chacune repose sur un relevé dans le code, pas sur une impression."
            </p>

            <h3>"Thème sombre"</h3>
            <p>
                "Aucune couleur n'est écrite en blanc ou noir en dur, et rien dans la "
                "configuration ne force le thème clair : l'application suit le système. "
                "La liseuse propose en plus quatre peaux — parchemin, clair, sombre, "
                "mystique."
            </p>

            <h3>"Texte agrandi"</h3>
            <p>
                "Les espacements se mettent à l'échelle avec le curseur du système, pas "
                "seulement les lettres : vingt-et-un emplacements du code lient leur "
                "mesure au corps du texte. Sans ça, un texte agrandi se tasse dans une "
                "boîte restée petite."
            </p>
            <p>
                "L'amplitude réelle est un "<strong>"facteur 9,6"</strong>" : le curseur "
                "de l'application va de 11 à 28 points, et le réglage du système le "
                "multiplie encore. Au maximum, un verset s'affiche à 87 points."
            </p>
            <p>
                "Sur Mac, le réglage système de taille de texte d'iOS n'existe pas — "
                "c'est le curseur de l'application qui s'en charge, et il fonctionne des "
                "deux côtés. L'application y ajoute son propre réglage d'échelle "
                "d'interface, au clavier."
            </p>
            <p>
                "C'est pourquoi la fiche Mac porte "<strong>"une case de moins"</strong>
                "\u{a0}: le serveur d'Apple rend huit attributs pour le Mac et neuf pour "
                "l'iPhone et l'iPad. La case du texte agrandi n'y existe pas. "
                <strong>"Ce n'est pas un manque de l'application"</strong>", et ce n'est "
                "pas nous qui le disons\u{a0}: c'est ce que répond son interface de "
                "publication."
            </p>

            <h3>"Contraste suffisant"</h3>
            <p>
                "Rapports calculés sur la palette réelle, et "<strong>"recalculés pour "
                "cette page"</strong>" avant d'y être écrits :"
            </p>
            <ul>
                <li>"texte or sur le fond profond — "<strong>"10,42:1"</strong>", niveau AAA"</li>
                <li>"texte or sur le bordeaux de la marque — "<strong>"7,97:1"</strong>", niveau AAA"</li>
                <li>"or sombre sur le fond profond — "<strong>"5,72:1"</strong>", niveau AA"</li>
            </ul>
            <p>
                "WCAG demande 4,5:1 pour du texte courant. Les trois passent."
            </p>

            <h2>"L'application — ce qui est en cours"</h2>
            <p>
                "Ces catégories ne sont "<strong>"pas"</strong>" déclarées, et c'est "
                "volontaire : la barre d'Apple est que "<em>"toutes"</em>" les tâches "
                "principales passent avec la fonctionnalité. Les nôtres sont lire un "
                "verset, chercher, ouvrir la fiche d'un mot, surligner."
            </p>

            <h3>"VoiceOver"</h3>
            <p>
                "Quarante-et-une étiquettes d'accessibilité sont posées, sur neuf "
                "fichiers. C'est insuffisant pour affirmer que les quatre tâches se font "
                "sans voir l'écran. Ce qui reste : étendre les étiquettes, puis tester "
                "l'application VoiceOver allumé, et publier le résultat ici."
            </p>

            <h3>"Mouvement réduit"</h3>
            <p>
                "Le mécanisme existe et il est "<strong>"obligatoire"</strong>" : une "
                "animation doit déclarer si elle s'efface quand le système demande moins "
                "de mouvement, sinon le code ne compile pas. Une règle qu'il faut se "
                "rappeler à chaque appel n'est pas une règle, c'est un pari répété."
            </p>
            <p>
                "Douze animations restent à y passer. La catégorie reste non déclarée "
                "jusque-là : une animation oubliée rendrait la déclaration fausse."
            </p>

            <h3>"Distinguer sans la couleur"</h3>
            <p>
                "Les cinq couleurs de surlignage ont désormais chacune une "
                <strong>"forme"</strong>" — rond, carré, triangle, losange, hexagone — "
                "dans le sélecteur et dans la liste des surlignages. Une information "
                "portée par la seule couleur n'est pas portée pour tout le monde."
            </p>
            <p>
                "Mais le voile posé sur le verset lui-même reste une teinte seule : cinq "
                "surlignages dans un même chapitre ne se séparent pas encore à la "
                "lecture. La catégorie n'est donc pas déclarée."
            </p>

            <h3>"Contrôle vocal"</h3>
            <p>"Non mesuré. Il faudrait un test réel pour le dire."</p>

            <h2>"L'application — sans objet"</h2>
            <p>
                <strong>"Sous-titres"</strong>" et "<strong>"audiodescription"</strong>
                " : l'application ne porte ni vidéo ni audio. Ces deux cases restent "
                "vides parce qu'elles ne s'appliquent pas, et non parce qu'il manque "
                "quelque chose."
            </p>

            <h2>"Ce site"</h2>
            <p>
                "Le site est rendu par le serveur : le texte entier arrive dans la page, "
                "sans JavaScript. Un lecteur d'écran, un navigateur en mode texte ou une "
                "connexion qui coupe trouvent le corpus."
            </p>
            <ul>
                <li>
                    "le "<strong>"corps à 21 px"</strong>" et non 16, parce que la fonte "
                    "a une chasse étroite et que du texte clair sur un fond sombre paraît "
                    "plus petit qu'il ne l'est"
                </li>
                <li>
                    "toute la feuille de style en unités relatives : le zoom et la taille "
                    "de police du navigateur commandent réellement"
                </li>
                <li>
                    "un "<strong>"curseur de taille"</strong>" pour le corpus, et pour le "
                    "corpus seulement — agrandir le texte ne doit pas faire enfler les "
                    "boutons autour"
                </li>
                <li>"un réglage d'interligne, et un pour couper ou non les mots"</li>
                <li>
                    <strong>"sept fontes de lecture"</strong>" : une fonte n'est pas un "
                    "goût quand on lit mal — l'œil qui bute sur une romane à fort "
                    "contraste ne bute pas sur une linéale"
                </li>
                <li>
                    "les animations s'effacent quand le système demande moins de "
                    "mouvement"
                </li>
                <li>
                    "aucun blanc pur : sur une dalle OLED, un texte blanc sur du noir "
                    "déborde et les lettres se dédoublent"
                </li>
            </ul>

            <h2>"Les deux écarts du site, et leurs chiffres"</h2>
            <p>
                "Le site se donne un plancher de "<strong>"6,4:1"</strong>", au-dessus "
                "des 4,5 d'AA. Sa peau par défaut le tient partout. Les trois autres "
                "viennent de l'application, et deux lignes ne le tiennent pas."
            </p>

            <h3>"L'or sur les peaux claires — 3,12:1"</h3>
            <p>
                "Sur parchemin, l'or des titres de section donne 3,12:1. C'est sous AA, "
                "et il porte du texte courant : ce n'est pas une dette d'ornement."
            </p>
            <p>
                "Trois versions réelles ont été mises sous l'œil de l'auteur — 3,11, puis "
                "4,50 qui passe AA, puis 6,40 qui tient le plancher, à teinte et "
                "saturation constantes. "<strong>"Il a gardé la première"</strong>", en "
                "demandant qu'elle soit notée. C'est son œil qui tranche, puisque c'est "
                "lui qui lit."
            </p>
            <p>
                "Si cette valeur vous gêne, les deux peaux sombres tiennent 9,83 et "
                "10,42 — et le dire ici sert à ce que vous sachiez quoi choisir."
            </p>

            <h3>"La glose — 4,62:1"</h3>
            <p>
                "Le second niveau du texte, celui qui explique un mot, passe AA à 4,62 "
                "et rate le plancher du site. C'est le texte qu'on lit "
                <strong>"quand on ne comprend pas"</strong>", donc celui qui mérite le "
                "plus de marge. Il reste dû."
            </p>
            <p>
                "Une règle en est sortie, et elle vaut au-delà du chiffre : "
                <strong>"distinguer deux niveaux de texte par l'inclinaison est le pire "
                "choix possible"</strong>". Un italique se lit à la pente de ses "
                "jambages — exactement ce qu'un halo efface. Ce qui tient est la "
                "couleur, la taille, l'air autour."
            </p>

            <h2>"Si quelque chose vous bloque"</h2>
            <p>
                "Écrivez à "<Lien href=format!("mailto:{CONTACT}")>{CONTACT}</Lien>". "
                "Aucun délai n'est promis — le projet est porté par une personne — mais "
                "tout ce qui arrive est lu, et un blocage d'accessibilité passe devant "
                "le reste."
            </p>
            <p>
                "Les autres pages utiles : l'"
                <Lien href="/fr/assistance">"assistance"</Lien>" pour signaler une faute "
                "dans le texte, et la "
                <Lien href="/fr/confidentialite">"politique de confidentialité"</Lien>
                " pour ce que l'application fait de vos données."
            </p>
        </PageLegale>
    }
}
