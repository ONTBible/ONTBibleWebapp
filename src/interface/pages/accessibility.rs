use leptos::prelude::*;

use crate::interface::design::{rich, LegalPage};
use crate::interface::head::Head;
use crate::interface::lang::t;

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
pub fn Accessibility() -> impl IntoView {
    view! {
        <Head
            title=t("Accessibilité")
            description=t("Ce que l'application et le site tiennent, ce qui est en cours, et les deux écarts mesurés — avec leurs chiffres.")
            path="/fr/accessibility"
        />

        <LegalPage title=t("Accessibilité") updated=(2026, 12, 8)>
            <p>{rich(t("Cette page dit ce qui est **mesuré**, ce qui est en cours, et ce qui ne tient pas encore. Elle ne promet rien qu'on n'ait vérifié — une page d'accessibilité qui exagère trompe exactement les gens qui en dépendent."))}</p>
            <p>{rich(t("Si quelque chose vous bloque, écrivez à [contact@ontbible.com](mailto:contact@ontbible.com). Dites ce que vous utilisiez et ce qui n'a pas marché. Un blocage d'accessibilité passe avant le reste."))}</p>

            <h2>{t("Pourquoi ce projet y tient")}</h2>
            <p>{rich(t("L'auteur a un **kératocône bilatéral sévère** : il voit à moins d'un dixième d'une vue normale, *avec* ses lunettes. Le mode sombre, le corps du texte à 21 px, le plancher de contraste à 6,4:1 — là où la norme WCAG demande 4,5 — ne sont pas des égards. Ce sont les conditions pour qu'il lise sa propre traduction."))}</p>
            <p>{t("C'est aussi pourquoi les écarts sont écrits ici plutôt que tus : il est le premier à les rencontrer.")}</p>

            <h2>{t("L'application — ce qui est déclaré")}</h2>
            <p>{t("Trois des neuf catégories de l'étiquette d'Apple sont déclarées, et chacune repose sur un relevé dans le code, pas sur une impression.")}</p>

            <h3>{t("Thème sombre")}</h3>
            <p>{t("Aucune couleur n'est écrite en blanc ou noir en dur, et rien dans la configuration ne force le thème clair : l'application suit le système. La liseuse propose en plus quatre peaux — parchemin, clair, sombre, mystique.")}</p>

            <h3>{t("Texte agrandi")}</h3>
            <p>{t("Les espacements se mettent à l'échelle avec le curseur du système, pas seulement les lettres : vingt-et-un emplacements du code lient leur mesure au corps du texte. Sans ça, un texte agrandi se tasse dans une boîte restée petite.")}</p>
            <p>{rich(t("L'amplitude réelle est un **facteur 9,6** : le curseur de l'application va de 11 à 28 points, et le réglage du système le multiplie encore. Au maximum, un verset s'affiche à 87 points."))}</p>
            <p>{t("Sur Mac, le réglage système de taille de texte d'iOS n'existe pas — c'est le curseur de l'application qui s'en charge, et il fonctionne des deux côtés. L'application y ajoute son propre réglage d'échelle d'interface, au clavier.")}</p>
            <p>{rich(t("C'est pourquoi la fiche Mac porte **une case de moins** : le serveur d'Apple rend huit attributs pour le Mac et neuf pour l'iPhone et l'iPad. La case du texte agrandi n'y existe pas. **Ce n'est pas un manque de l'application**, et ce n'est pas nous qui le disons : c'est ce que répond son interface de publication."))}</p>

            <h3>{t("Contraste suffisant")}</h3>
            <p>{rich(t("Rapports calculés sur la palette réelle, et **recalculés pour cette page** avant d'y être écrits :"))}</p>
            <ul>
                <li>{rich(t("texte or sur le fond profond — **10,42:1**, niveau AAA"))}</li>
                <li>{rich(t("texte or sur le bordeaux de la marque — **7,97:1**, niveau AAA"))}</li>
                <li>{rich(t("or sombre sur le fond profond — **5,72:1**, niveau AA"))}</li>
            </ul>
            <p>{t("WCAG demande 4,5:1 pour du texte courant. Les trois passent.")}</p>

            <h2>{t("L'application — ce qui est en cours")}</h2>
            <p>{rich(t("Ces catégories ne sont **pas** déclarées, et c'est volontaire : la barre d'Apple est que *toutes* les tâches principales passent avec la fonctionnalité. Les nôtres sont lire un verset, chercher, ouvrir la fiche d'un mot, surligner."))}</p>

            <h3>{t("VoiceOver")}</h3>
            <p>{t("Quarante-et-une étiquettes d'accessibilité sont posées, sur neuf fichiers. C'est insuffisant pour affirmer que les quatre tâches se font sans voir l'écran. Ce qui reste : étendre les étiquettes, puis tester l'application VoiceOver allumé, et publier le résultat ici.")}</p>

            <h3>{t("Mouvement réduit")}</h3>
            <p>{rich(t("Le mécanisme existe et il est **obligatoire** : une animation doit déclarer si elle s'efface quand le système demande moins de mouvement, sinon le code ne compile pas. Une règle qu'il faut se rappeler à chaque appel n'est pas une règle, c'est un pari répété."))}</p>
            <p>{t("Douze animations restent à y passer. La catégorie reste non déclarée jusque-là : une animation oubliée rendrait la déclaration fausse.")}</p>

            <h3>{t("Distinguer sans la couleur")}</h3>
            <p>{rich(t("Les cinq couleurs de surlignage ont désormais chacune une **forme** — rond, carré, triangle, losange, hexagone — dans le sélecteur et dans la liste des surlignages. Une information portée par la seule couleur n'est pas portée pour tout le monde."))}</p>
            <p>{t("Mais le voile posé sur le verset lui-même reste une teinte seule : cinq surlignages dans un même chapitre ne se séparent pas encore à la lecture. La catégorie n'est donc pas déclarée.")}</p>

            <h3>{t("Contrôle vocal")}</h3>
            <p>{t("Non mesuré. Il faudrait un test réel pour le dire.")}</p>

            <h2>{t("L'application — sans objet")}</h2>
            <p>{rich(t("**Sous-titres** et **audiodescription** : l'application ne porte ni vidéo ni audio. Ces deux cases restent vides parce qu'elles ne s'appliquent pas, et non parce qu'il manque quelque chose."))}</p>

            <h2>{t("Ce site")}</h2>
            <p>{t("Le site est rendu par le serveur : le texte entier arrive dans la page, sans JavaScript. Un lecteur d'écran, un navigateur en mode texte ou une connexion qui coupe trouvent le corpus.")}</p>
            <ul>
                <li>{rich(t("le **corps à 21 px** et non 16, parce que la fonte a une chasse étroite et que du texte clair sur un fond sombre paraît plus petit qu'il ne l'est"))}</li>
                <li>{t("toute la feuille de style en unités relatives : le zoom et la taille de police du navigateur commandent réellement")}</li>
                <li>{rich(t("un **curseur de taille** pour le corpus, et pour le corpus seulement — agrandir le texte ne doit pas faire enfler les boutons autour"))}</li>
                <li>{t("un réglage d'interligne, et un pour couper ou non les mots")}</li>
                <li>{rich(t("**sept fontes de lecture** : une fonte n'est pas un goût quand on lit mal — l'œil qui bute sur une romane à fort contraste ne bute pas sur une linéale"))}</li>
                <li>{t("les animations s'effacent quand le système demande moins de mouvement")}</li>
                <li>{t("aucun blanc pur : sur une dalle OLED, un texte blanc sur du noir déborde et les lettres se dédoublent")}</li>
            </ul>

            <h2>{t("Les deux écarts du site, et leurs chiffres")}</h2>
            <p>{rich(t("Le site se donne un plancher de **6,4:1**, au-dessus des 4,5 d'AA. Sa peau par défaut le tient partout. Les trois autres viennent de l'application, et deux lignes ne le tiennent pas."))}</p>

            <h3>{t("L'or sur les peaux claires — 3,12:1")}</h3>
            <p>{t("Sur parchemin, l'or des titres de section donne 3,12:1. C'est sous AA, et il porte du texte courant : ce n'est pas une dette d'ornement.")}</p>
            <p>{rich(t("Trois versions réelles ont été mises sous l'œil de l'auteur — 3,11, puis 4,50 qui passe AA, puis 6,40 qui tient le plancher, à teinte et saturation constantes. **Il a gardé la première**, en demandant qu'elle soit notée. C'est son œil qui tranche, puisque c'est lui qui lit."))}</p>
            <p>{t("Si cette valeur vous gêne, les deux peaux sombres tiennent 9,83 et 10,42 — et le dire ici sert à ce que vous sachiez quoi choisir.")}</p>

            <h3>{t("La glose — 4,62:1")}</h3>
            <p>{rich(t("Le second niveau du texte, celui qui explique un mot, passe AA à 4,62 et rate le plancher du site. C'est le texte qu'on lit **quand on ne comprend pas**, donc celui qui mérite le plus de marge. Il reste dû."))}</p>
            <p>{rich(t("Une règle en est sortie, et elle vaut au-delà du chiffre : **distinguer deux niveaux de texte par l'inclinaison est le pire choix possible**. Un italique se lit à la pente de ses jambages — exactement ce qu'un halo efface. Ce qui tient est la couleur, la taille, l'air autour."))}</p>

            <h2>{t("Si quelque chose vous bloque")}</h2>
            <p>{rich(t("Écrivez à [contact@ontbible.com](mailto:contact@ontbible.com). Aucun délai n'est promis — le projet est porté par une personne — mais tout ce qui arrive est lu, et un blocage d'accessibilité passe devant le reste."))}</p>
            <p>{rich(t("Les autres pages utiles : l'[assistance](/fr/support) pour signaler une faute dans le texte, et la [politique de confidentialité](/fr/privacy) pour ce que l'application fait de vos données."))}</p>
        </LegalPage>
    }
}
