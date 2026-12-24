use leptos::prelude::*;

use crate::api::UnitDto;
use crate::interface::design::Term;
use crate::interface::design::{Badge, Group, Row, SectionHeader};

/// Les unités d'un livre.
///
/// ## Pourquoi « unité » et pas « chapitre »
///
/// Les unités de l'ONT ne coïncident pas avec les chapitres reçus : la
/// septième de Bereshit couvre les chapitres 7 et 8, la huitième couvre
/// 9:1-17. C'est une conséquence de la traduction, pas un choix d'affichage —
/// le découpage suit le mouvement du texte hébreu, pas la numérotation
/// médiévale.
///
/// D'où le **renvoi classique** à droite de chaque ligne. Sans lui, quelqu'un
/// qui cherche « Genèse 9 » ne saurait pas dans laquelle des deux entrer, et
/// conclurait que le corpus est incomplet.
///
/// ## Le nom du livre ne se répète pas
///
/// Le titre d'une unité est « Bereshit 7 ». Le poser vingt fois de suite dans
/// la page de *Bereshit* n'apprend rien et noie le seul chiffre utile. La
/// liste compose donc son libellé à partir du rang.
///
/// Et elle le nomme selon le registre choisi — **`Chapter 7`** en français
/// reçu, **`Parashah 7`** en glose ONT. La paire est instructive à elle
/// seule : « chapitre » est la division de Stephen Langton, XIIIᵉ siècle,
/// que le §2.3 écarte comme « administrative médiévale — souvent
/// arbitraire » ; la *parashah* est la division native de l'hébreu, attestée
/// à Qumrân, et elle marque qu'un propos se clôt, non qu'un compteur avance.
///
/// Le renvoi classique reste à côté, et c'est lui qui dit la vérité quand le
/// mot français ment : « Chapitre 7 · 7-8 ».
#[component]
pub fn UnitList(book: String, units: Vec<UnitDto>) -> impl IntoView {
    view! {
        // **Le gabarit de l'app, depuis le 29 septembre 2026.** Les unités
        // vivaient à plat, avec la mention « brouillon » en pastille dorée
        // bordée sur sa propre ligne — elle y pesait autant que le titre, alors
        // qu'elle dit une réserve. Chez l'app, elle est petite, grise, et
        // **dans** la ligne.
        // **L'en-tête du groupe**, que l'app pose au-dessus de sa carte —
        // `Section(french ? "Chapitres" : "Parashiot")` dans `BibleTab`.
        //
        // Il est **sobre** et non en encre de marque : chez elle c'est un
        // en-tête de `Section` que le système compose, gris et petit, là où
        // « Kenesset » est un nom de corpus qu'elle dessine elle-même. Les
        // deux ne disent pas la même chose — l'un nomme une part du corpus,
        // l'autre étiquette une pile de lignes.
        {
            let header = units_name();
            view! { <SectionHeader subdued=true>{move || header.get()}</SectionHeader> }
        }
        <Group>
            {units
                .into_iter()
                .map(|unit| {
                    let reference = unit.reference.clone();
                    let verses = unit.verses;
                    let draft = unit.draft;
                    let name = label(&unit);
                    view! {
                        <Row
                            names=true
                            path=Some(crate::domain::paths::unit(crate::interface::tree::current_tree(), &book, &unit.id))
                            title=Box::new(move || name.into_any())
                            subtitle=Box::new(move || {
                                reference
                                    .map(|reference| {
                                        view! {
                                            <span class="tabular-figures">{reference}</span>
                                        }
                                    })
                                    .into_any()
                            })
                            // **La pastille de l'app, pas celle du site.**
                            // `DraftNotice` est dorée et bordée : elle
                            // pesait autant que le titre de la ligne, alors
                            // qu'elle dit une réserve. Chez l'app elle est
                            // petite et grise, et elle s'efface derrière ce
                            // qu'elle qualifie.
                            pill=Box::new(move || {
                                draft
                                    .then(|| view! { <Badge>{crate::interface::lang::t("brouillon")}</Badge> })
                                    .into_any()
                            })
                            value=Box::new(move || {
                                view! { <span class="tabular-figures">{verses} " v."</span> }
                                    .into_any()
                            })
                        />
                    }
                })
                .collect_view()}
        </Group>
    }
}

/// Le libellé d'une unité, dans le registre choisi.
///
/// En français reçu, c'est du texte : « Chapitre 7 » ne promet rien et n'a
/// rien à expliquer.
///
/// En glose ONT, **`Parashah` est un intraduisible** — en or, et il ouvre sa
/// fiche. C'est peut-être le premier que le lecteur rencontre : il apparaît
/// au moment précis où l'on retire la béquille du français, et il vaut qu'on
/// puisse le toucher pour savoir ce qu'on vient de gagner.
///
/// Une introduction — rang zéro — garde son titre : elle n'a pas de rang à
/// afficher, et « Chapitre 0 » ne voudrait rien dire.
/// ## L'or a quitté le titre de ligne le 29 septembre 2026
///
/// « Chapitre 7 » s'écrivait en or. C'était la convention du site — l'or dit ce
/// qui se touche — et elle avait un sens tant que rien d'autre ne le disait.
///
/// Dans une liste de l'app, **le chevron le dit**, et le titre reste en encre.
/// Garder les deux fait crier une liste entière : soixante lignes d'or, où
/// l'or ne distingue plus rien puisqu'il est partout. C'est la règle du §5 sur
/// les liens — *rendre le trait à toutes les ancres soulignerait aussi les
/// intraduisibles, et un chapitre entier se retrouverait souligné mot après
/// mot* — appliquée un étage plus haut.
///
/// **`Parashah` garde le sien**, et c'est justement la différence : lui n'est
/// pas or parce qu'il se touche, il est or parce que c'est un **intraduisible**
/// et qu'il ouvre sa fiche. Une fois le titre en encre, cet or redevient
/// lisible comme ce qu'il est.
///
/// ## Et il revient sous l'édition — le 2 octobre 2026
///
/// L'argument ci-dessus a une prémisse, et elle est fausse dans l'autre arbre :
/// *le chevron le dit*. L'édition n'en a pas — elle ne dessine pas des rangées
/// qu'on touche au pouce, elle dresse une table des matières —, donc plus rien
/// ne dirait qu'une entrée mène quelque part.
///
/// La classe `name-d-unit` est le point où la feuille reprend la main. Elle ne
/// décide rien ici : elle **nomme** ce qui est en jeu, pour que la décision se
/// prenne une fois, dans l'habillage.
///
/// ==Une règle qui pose « puisque X le dit déjà » ne vaut que là où X existe.==
/// Celle-ci avait été écrite sans arbre alternatif ; elle n'était pas fausse,
/// elle était incomplète.
fn label(unit: &UnitDto) -> impl IntoView {
    let title = unit.title.clone();
    let n = unit.number;
    let register = crate::interface::design::register();
    move || {
        if n == 0 {
            return view! { <span class="unit-name text-ink-strong">{title.clone()}</span> }
                .into_any();
        }
        let register = register.get();
        if register.received_french {
            return view! { <span class="unit-name text-ink-strong">{register.unit_word(n)}</span> }
                .into_any();
        }
        // « Parashah 7 » est de l'hébreu, numéro compris : le jeton porte la
        // ligne entière, comme `ONTUI.nom(.ligne, hebreu:)` (ONTBibleApp#705).
        view! {
            <span class="unit-name hebrew-latin text-ink-strong">
                <Term lemma="parashah">{ONT_WORD}</Term>
                " " {n}
            </span>
        }
        .into_any()
    }
}

/// Le mot qui nomme une unité, dans chacun des deux registres.
///
/// ## Ce n'est pas une préférence, c'est une exactitude
///
/// On a d'abord pris ce réglage pour un confort de lecture — le lecteur
/// choisirait le mot qu'il préfère —, et le site a failli passer en français
/// seul à ce titre. L'auteur l'a corrigé, et son argument change la nature de
/// la chose :
///
/// > quand des parashah ne couvrent pas les mêmes chapitres que dans les
/// > traductions habituelles, là c'est parashah qui est utilisé
///
/// Une unité ONT se clôt quand une fonction cosmique est accomplie, pas quand
/// un numéro de chapitre change (§2.3 du vault). *Bereshit* 7 en recouvre donc
/// deux — le sous-titre de référence l'affiche : « 7-8 ». L'appeler
/// « Chapitre 7 » n'est pas moins élégant : c'est **faux**.
///
/// Et ça compte davantage ici que dans l'app. Le site est la porte d'entrée de
/// quelqu'un qui arrive avec sa Bible ouverte à côté, et qui va comparer.
///
/// ## Ce que le corpus sait et qu'aucune liseuse n'emploie
///
/// `reference` porte « 3 » quand l'unité coïncide avec un chapitre reçu, et
/// « 7-8 » ou « 9:18-29 » quand elle n'y coïncide pas. L'information qui
/// dirait *lesquelles* méritent le mot juste est donc déjà là, et ni le site
/// ni les deux applications ne s'en servent — les trois se contentent d'un
/// réglage global.
///
/// Ce n'est pas un défaut à corriger aujourd'hui : ce serait décider d'un
/// troisième comportement quand l'auteur vient d'en arrêter un. Mais le jour où
/// la question revient — « pourquoi Chapitre 7 quand ça couvre 7 et 8 ? » —, la
/// réponse est dans les données.
///
/// Ils sont ici et nulle part ailleurs. Deux vues les emploient — le sommaire,
/// qui rend `Parashah` en or et cliquable, et [`unit_name`], qui n'en donne
/// que le texte — et chacune les écrivait pour son compte. Deux copies d'un
/// même mot finissent par diverger : c'est précisément ce qui venait de se
/// produire d'un écran à l'autre, en plus grand.
//
// Le mot reçu — « Chapitre » — vient du registre depuis ONTBibleApp#587 : c'est
// un pont, il suit la langue du pont (`Register::unit_word`).
const ONT_WORD: &str = "Parashah";

/// Les mêmes au pluriel, pour l'en-tête du groupe.
///
/// **Celui de l'ONT n'est pas régulier**, et c'est le vault qui le fixe au
/// §2.5 : le pluriel de *parashah* prend la marque hébraïque `-ot`, pas le `s`
/// français. Écrire « Parashahs » franciserait un intraduisible — exactement
/// ce que le réglage cherche à défaire. `LibelleDUnite.pluriel` dit la même
/// chose côté app, avec le même commentaire.
const ONT_PLURAL: &str = "Parashiot";

/// L'en-tête du groupe des unités — « Chapitres » ou « Parashiot ».
pub fn units_name() -> Signal<String> {
    let register = crate::interface::design::register();
    Signal::derive(move || {
        let register = register.get();
        if register.received_french {
            register.units_word()
        } else {
            ONT_PLURAL.to_string()
        }
    })
}

/// Le nom d'une unité **en texte**, dans le registre choisi.
///
/// Le pendant de [`label`] pour les endroits qui ne peuvent pas porter de
/// balise : un `<h1>`, une balise de navigation, un texte de lien.
///
/// ## Pourquoi il existe
///
/// Le calcul vivait dans le seul sommaire. La page de lecture, elle, affichait
/// `chapitre.titre` — le nom ONT brut. Un lecteur touchait donc « Chapitre 2 »
/// et arrivait sur une page intitulée « Bereshit 2 » : deux écrans, un seul
/// calcul, l'autre oublié. C'est le même défaut que la session de l'app a
/// trouvé chez elle entre son sommaire et son sélecteur de renvoi.
///
/// ## Il ne rend pas « Parashah » en or, et c'est délibéré
///
/// Dans le sommaire, `Parashah` est un lien vers sa fiche — le premier
/// intraduisible que beaucoup rencontreront. Dans un titre de page, un lien
/// n'a pas sa place : on ne quitte pas la page qu'on vient d'ouvrir par son
/// propre titre. Le lecteur qui veut la fiche la trouve dans le sommaire d'où
/// il vient, ou dans le lexique.
///
/// ## Il ne convient pas à la balise `<title>`
///
/// Celle-là doit rester le nom ONT : elle est rendue par le serveur, qui ne
/// connaît pas les préférences, et elle sert le référencement et le partage —
/// deux usages où un nom stable vaut mieux qu'un nom juste.
pub fn unit_name(title: String, number: u32) -> Signal<String> {
    let register = crate::interface::design::register();
    Signal::derive(move || {
        // Rang zéro : une introduction. Elle garde son titre — elle n'a pas de
        // rang, et « Chapitre 0 » ne voudrait rien dire.
        if number == 0 {
            return title.clone();
        }
        let register = register.get();
        if register.received_french {
            register.unit_word(number)
        } else {
            format!("{ONT_WORD} {number}")
        }
    })
}
