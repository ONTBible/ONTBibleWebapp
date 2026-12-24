//! La liste groupée d'iOS — le gabarit que le site n'avait pas.
//!
//! ## Ce qui manquait, et ce n'était pas un jeton
//!
//! Le portage du 21 septembre a donné au site les **couleurs**, les **fontes**,
//! les **rayons** et la **navigation** de l'app. L'auteur a regardé et a dit :
//! « on est clairement pas sur une copie conforme — je veux pas juste une copie
//! des features, je veux aussi une copie de l'UI. »
//!
//! Il avait raison, et la comparaison le montrait sans discussion. Mises côte à
//! côte, la même page ne se ressemblait pas :
//!
//! | | l'app | le site |
//! |---|---|---|
//! | la liste | une **carte arrondie encartée**, filets fins entre les lignes | des lignes à plat |
//! | une ligne | titre + sous-titre à gauche, valeur + **chevron** à droite | titre et plage, pastille en dessous |
//! | le titre d'écran | un grand titre serré à gauche | œil-de-bœuf, titre d'affiche, **et un paragraphe** |
//! | l'en-tête de section | deux lignes petites | un grand titre avec le signe de la montagne |
//!
//! Le site composait une **édition** là où l'app compose une **liste**. Ce
//! n'est pas une différence de peau : c'est un gabarit absent.
//!
//! ## Ce que le gabarit dit, et que le site disait autrement
//!
//! Une liste iOS porte trois affirmations dans sa forme, et le site n'en
//! portait aucune :
//!
//! - **ce qui est dans la carte est une liste de destinations** — l'encart et
//!   le fond la détachent de la page, donc on sait qu'on choisit ;
//! - **chaque ligne mène quelque part** — c'est le chevron qui le dit, et il
//!   le dit sans un mot. Le site n'en avait pas : rien ne distinguait une ligne
//!   qu'on touche d'une ligne qu'on lit ;
//! - **ce qui est à droite est une mesure, pas une action** — le compteur y
//!   vit, gris, aligné, et l'œil apprend en deux lignes à ne plus le lire.
//!
//! ## Le filet part du texte, pas du bord
//!
//! Relevé au pixel sur la capture : la ligne fine commence à l'aplomb du titre
//! et court jusqu'au bord de la carte. C'est ce qui fait qu'on lit **un groupe**
//! et non des bandes empilées — un filet bord à bord découpe, un filet en
//! retrait relie.

use leptos::prelude::*;
use leptos_router::components::A;

/// L'en-tête d'une section, au-dessus de la carte.
///
/// Deux lignes : le nom, puis sa glose. Le nom prend l'encre de la marque
/// — `brandInk` chez l'app —, qui est l'aubergine sur un thème clair et l'or
/// sur un thème sombre. La glose reste grise.
///
/// **Son titre est un `slot` et non une chaîne**, et c'est la règle du §5 :
/// *ce texte peut-il contenir un nom propre ou un intraduisible ?* Ici oui —
/// « Kenesset » en est un.
#[component]
pub fn SectionHeader(
    children: Children,
    /// La seconde ligne. Absente quand elle redirait le titre.
    #[prop(optional)]
    gloss: Option<Children>,
    /// L'étiquette d'une pile de lignes, et non le nom d'une part du corpus.
    ///
    /// L'app distingue les deux et ne les dessine pas pareil : « Kenesset »
    /// est un nom qu'elle compose elle-même, en encre de marque ; « Chapitres »
    /// est un en-tête de `Section` que le système rend, **gris et petit**. Le
    /// premier nomme, le second range.
    ///
    /// La classe se calcule **en une fois** : deux `class=(…)` sur la même
    /// propriété se départagent par l'ordre de la feuille, pas par
    /// l'intention — le piège de `Block` et de `max-w-measure`.
    #[prop(optional)]
    subdued: bool,
    /// Un **nom d'ensemble du corpus** — « Kenesset », « Besorot ».
    ///
    /// Sous l'édition, il reçoit le signe de la montagne et la taille d'un
    /// titre de section ; sous l'app, il ne change rien. C'est un `bool` et non
    /// une classe passée par l'appelant : la forme est décidée par la feuille,
    /// l'appelant ne dit que **ce qu'est** cet en-tête.
    ///
    /// Il ne se déduit pas de `!subdued` — le lexique groupe par initiale sans
    /// être sobre, et un massif devant la lettre « C » ne voudrait rien dire.
    #[prop(optional)]
    collection: bool,
) -> impl IntoView {
    view! {
        <div class=if collection {
            "section-header collection-header mt-8 mb-2 px-1 first:mt-0"
        } else {
            "section-header mt-8 mb-2 px-1 first:mt-0"
        }>
            <p class=if subdued {
                "header-title plain-header m-0 font-heading text-[0.95em] text-ink-soft"
            } else {
                "header-title m-0 font-heading text-[1.05em] font-semibold text-brand-ink"
            }>{children()}</p>
            // **Un `div` et non un `p`, et ça a coûté l'hydratation entière.**
            //
            // Ce slot reçoit `subtitle`, qui rend son propre `<p>`. Un `<p>`
            // dans un `<p>` est invalide : l'analyseur referme le premier en
            // rencontrant le second, donc le DOM du navigateur **ne correspond
            // plus** au HTML que le serveur a écrit.
            //
            // Ce que ça donne : « the framework expected a text node »,
            // `Unrecoverable hydration error`, le WASM meurt, et plus rien ne
            // répond au doigt. L'auteur l'a vu comme « quand je switch de tab
            // il se passe rien » — c'est la troisième fois de ce chantier que
            // la panne se présente ainsi, et la troisième cause différente.
            //
            // Un conteneur qui reçoit un slot ne peut donc pas choisir une
            // balise qui contraint ce qu'elle reçoit. `div` n'en contraint
            // aucune.
            {gloss
                .map(|gloss| {
                    view! {
                        <div class="header-gloss mt-0.5 text-[0.9em] text-ink-soft">{gloss()}</div>
                    }
                })}
        </div>
    }
}

/// La carte qui groupe les lignes.
///
/// `overflow-hidden` n'est pas décoratif : sans lui, le fond d'une ligne
/// survolée déborde des coins arrondis, et le premier angle de la carte se
/// remplit d'un carré de couleur.
///
/// Le filet de la dernière ligne se retire ici et non dans la ligne
/// elle-même — une ligne ne sait pas qu'elle est la dernière, et lui faire
/// porter cette question l'obligerait à compter ses sœurs.
#[component]
pub fn Group(children: Children) -> impl IntoView {
    view! {
        <ul class="list-card m-0 list-none overflow-hidden rounded-card bg-surface p-0 [&>li:last-child_.hairline]:border-0">
            {children()}
        </ul>
    }
}

/// Le **pied** d'une carte — l'explication qui suit le groupe.
///
/// ## Pourquoi c'en est un, et pas un paragraphe de plus
///
/// L'app en pose trois dans `YouTab`, en `footer:` de `Section`, et c'est là
/// que vivent ses textes les plus longs : ce que fait le registre, pourquoi le
/// corpus s'étend, à quoi sert le catalogue. Un réglage dont la conséquence
/// demande trois phrases est un réglage qu'on met de travers si on ne les lit
/// pas — et personne ne les lit dans une page d'aide.
///
/// Ce qui le distingue d'un paragraphe : il est **attaché** à la carte qui
/// précède, plus petit, en encre douce, et en retrait comme elle. Il se lit
/// comme la note d'un réglage, pas comme la suite du texte.
///
/// C'est la pièce qui manquait pour porter « Ce que nous gardons » et « La
/// Bible ONT est une restitution en cours » sans les rendre en titres de
/// section d'un site d'édition.
#[component]
pub fn SectionFooter(children: Children) -> impl IntoView {
    view! {
        <p class="short-note mt-2 mb-8 px-4 text-[0.82em] leading-relaxed text-ink-soft/80 text-pretty">
            {children()}
        </p>
    }
}

/// Le chevron — ce qui dit qu'une ligne mène quelque part.
#[component]
pub fn Chevron() -> impl IntoView {
    view! {
        <svg
            aria-hidden="true"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.4"
            stroke-linecap="round"
            stroke-linejoin="round"
            // **`chevron` en plus de la forme**, pour que l'édition puisse le
            // retirer d'une règle. Il dit « cette ligne mène quelque part »,
            // ce qu'une liste d'app doit annoncer parce qu'on y touche sans
            // regarder ; dans une édition, un titre en or le dit déjà.
            class="chevron size-[0.72em] shrink-0 text-ink-soft/60"
        >
            <path d="m9 5 7 7-7 7" />
        </svg>
    }
}

/// Une ligne de liste.
///
/// Sans `path`, elle ne se touche pas et ne porte pas de chevron : c'est la
/// forme d'un livre annoncé mais pas encore traduit. **Le chevron promet, comme
/// l'or promet une fiche** — en poser un sur une ligne inerte serait la même
/// faute que d'écrire un intraduisible en or sans lui donner de fiche.
const ROW_TITLE: &str = "row-title truncate font-heading text-[1.02em] font-semibold leading-tight";
/// Jost demi-gras → Literata demi-gras, à hauteur d'x égale : × 0,90 —
/// le rapport de `ONTFonts.namesStrongScale`.
const ROW_TITLE_NAMES: &str =
    "row-title truncate font-names text-[0.918em] font-semibold leading-tight";

#[component]
pub fn Row(
    /// Où elle mène. Absent : la ligne est inerte, et se lit en encre douce.
    ///
    /// **`optional_no_strip`**, et il a fallu deux essais pour trouver
    /// pourquoi. `optional` seul *déshabille* l'`Option` : le prop devient un
    /// `String`, et son absence vaut `None`. C'est juste quand on écrit
    /// `chemin=crate::domaine::chemins::bible(crate::interface::arbre::arbre_maintenant())` ; c'est faux ici, où l'appelant a déjà un
    /// `Option<String>` — « elle mène quelque part **si** le livre est écrit ».
    ///
    /// Avec `into` en plus, Rust demandait un `String: From<Option<String>>` et
    /// parlait d'un trait au lieu de la vraie question.
    #[prop(optional_no_strip)]
    path: Option<String>,
    /// Le titre — un `slot`, pour qu'il puisse porter un nom hébreu.
    title: Children,
    /// La seconde ligne, sous le titre.
    #[prop(optional)]
    subtitle: Option<Children>,
    /// Ce qui s'aligne à droite — un compteur, une mesure.
    #[prop(optional)]
    value: Option<Children>,
    /// Une pastille dans la ligne, avant la valeur.
    #[prop(optional)]
    pill: Option<Children>,
    /// Le titre est un **nom hébreu** — livre, unité, mode du corpus.
    ///
    /// Il se compose alors en Literata (`font-names`) et non en Jost, qui
    /// ne dessine ni ʾ, ni ʿ, ni Ḥ : le navigateur les empruntait à une
    /// autre fonte. ONTBibleApp#690, `ONTUI.nomHebreu`.
    #[prop(optional)]
    names: bool,
    /// Le titre et sa seconde ligne **se replient** au lieu de se couper, et la
    /// valeur reste sur la première ligne, à droite. `BookRow` depuis
    /// ONTBibleApp#710 : un nom long — « les igerot d'avant le Ḥurban » — se
    /// lisait coupé. Gloire, 16 décembre 2026.
    #[prop(optional)]
    wrap: bool,
    /// The row leaves the webapp: a plain `<a rel="external">`, so the browser
    /// loads the page itself — neither the router nor a sheet takes the click.
    /// The showcase is another site (23 December 2026).
    #[prop(optional)]
    external: bool,
) -> impl IntoView {
    let inside = move || {
        view! {
            // Le filet porte le retrait du texte à gauche et court jusqu'au
            // bord à droite : un filet bord à bord découpe, un filet en retrait
            // relie. Relevé au pixel sur la capture de l'app.
            //
            // **`flex-1` et il le fallait.** Sans lui cette boîte se serrait sur
            // son contenu, et la valeur — « 1/6 » — se posait juste après le
            // titre au lieu d'aller au bord. Une colonne de compteurs qui ne
            // s'aligne pas cesse d'être une colonne : l'œil doit la chercher à
            // chaque ligne, ce qui est exactement ce qu'une liste évite.
            <div
                class="hairline flex flex-1 gap-3 border-b border-hairline/50 py-2.5 pe-4"
                class=("items-center", !wrap)
                class=("items-baseline", wrap)
            >
                <div class="min-w-0 flex-1">
                    // `truncate` et non un retour à la ligne : « Chapitre 1 »
                    // coupé en deux lignes fait perdre à la liste son pas
                    // régulier, et c'est ce pas qui permet de balayer soixante
                    // entrées sans les lire.
                    <div
                        class=if names { ROW_TITLE_NAMES } else { ROW_TITLE }
                        class=("row-wraps", wrap)
                    >
                        {title()}
                    </div>
                    {subtitle
                        .map(|s| {
                            view! {
                                <div
                                    class="row-subtitle truncate text-[0.86em] leading-tight text-ink-soft"
                                    class=("row-wraps", wrap)
                                >
                                    {s()}
                                </div>
                            }
                        })}
                </div>
                {pill.map(|p| p())}
                {value
                    .map(|v| {
                        view! {
                            <span class="row-value shrink-0 text-[0.88em] tabular-nums text-ink-soft">
                                {v()}
                            </span>
                        }
                    })}
            </div>
        }
    };

    view! {
        // Le voile de survol est sur la **rangée**, pas sur le lien : le lien
        // ne couvre que le texte et son chevron, alors que c'est la rangée
        // entière qui se touche. Sans levée — une ligne pleine largeur qui se
        // soulève d'un centième tremble.
        <li class="hover-lift ps-4">
            {match path {
                Some(path) if external => {
                    view! {
                        <a
                            href=crate::interface::lang::href(&path)
                            rel="external"
                            class="pressed--row flex items-center gap-3 text-ink no-underline"
                        >
                            {inside()}
                            <Chevron />
                        </a>
                    }
                        .into_any()
                }
                Some(path) => {
                    view! {
                        // **`<A>` et non `<a>`.** C'est la règle de `lien.rs`,
                        // et elle y est écrite depuis août : *un chemin du site
                        // passe par le routeur — sinon la page entière se
                        // recharge pour un lien interne.*
                        //
                        // Ces listes l'avaient enfreinte le jour de leur
                        // écriture. Chaque toucher rechargeait le document :
                        // la liseuse avait l'apparence d'une app et la
                        // mécanique d'un site des années deux mille.
                        //
                        // C'est ce que l'auteur a senti sans le nommer, en
                        // demandant une webapp « en CSR/SPA ». Elle l'est déjà
                        // — Leptos navigue côté client une fois hydraté —, et
                        // c'étaient mes liens qui s'en excluaient.
                        // **Le survol et la pression, comme chez l'app.**
                        //
                        // `presse--line` et non `presse` : une ligne de liste
                        // occupe toute la largeur, et trois pour cent d'échelle
                        // y seraient une embardée. L'app lui donne son propre
                        // nom pour cette raison — `.ontLigne`, 0,985.
                        //
                        // Le voile de survol se pose sur la **ligne**, pas sur
                        // ce lien : le `<A>` ne couvre que le texte et son
                        // chevron, alors que c'est la rangée entière qui est la
                        // cible. Voir le `<li>` qui l'enveloppe.
                        <A
                            href=crate::interface::lang::href(&path)
                            attr:class="pressed--row flex items-center gap-3 text-ink no-underline"
                        >
                            {inside()}
                            <Chevron />
                        </A>
                    }
                        .into_any()
                }
                // Inerte : pas de chevron, et l'encre baisse. La ligne dit
                // qu'elle existe et qu'elle n'est pas encore là.
                None => view! { <div class="text-ink-soft">{inside()}</div> }.into_any(),
            }}
        </li>
    }
}

/// Une pastille d'état — « brouillon », et ce que l'app en fait.
///
/// Petite, grise, **dans** la ligne. Le site la posait en or bordé sur sa
/// propre ligne : elle y pesait autant que le titre, alors qu'elle dit une
/// réserve, pas un titre.
#[component]
pub fn Badge(children: Children) -> impl IntoView {
    view! {
        <span class="badge shrink-0 rounded-full bg-ink-soft/15 px-2 py-0.5 text-[0.72em] uppercase tracking-[0.08em] text-ink-soft">
            {children()}
        </span>
    }
}

/// Le grand titre d'un écran de liste.
///
/// Celui de l'app : serré à gauche, gras, avec un sous-titre discret dessous.
/// Pas d'œil-de-bœuf, pas de paragraphe — **une liste s'ouvre, elle ne
/// s'introduit pas.** C'est la différence de registre entre une édition, qui
/// présente, et une liseuse, où l'on revient.
#[component]
pub fn ListTitle(
    children: Children,
    #[prop(optional)] subtitle: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="mb-6 px-1">
            <h1 class="m-0 font-heading text-2xl font-semibold leading-none text-ink-strong">
                {children()}
            </h1>
            {subtitle
                .map(|s| {
                    view! {
                        <p class="m-0 mt-1.5 text-[0.9em] text-ink-soft">{s()}</p>
                    }
                })}
        </div>
    }
}

/// Une ligne qui **se déplie** sur ses enfants — le `DisclosureGroup` de l'app.
///
/// Sur iOS, l'onglet Bible ne mène pas « Torah » à un autre écran : il la
/// déplie sur place et montre ses livres (`BibleTab.swift`, branche iOS). La
/// webapp ouvrait une page par partie ; comparé au code le 10 décembre 2026,
/// et arbitré par l'auteur : « déplier sur place ».
///
/// `<details>` et non un bouton à état : il plie sans script, au clavier, et il
/// porte son état dans le document. Le geste — chevron sur le ressort de l'app,
/// livres en cascade — est dans la feuille, sous `.rayon-de-liste`.
#[component]
pub fn ExpandableRow(
    /// Le titre — un `slot`, pour qu'il puisse porter un nom hébreu.
    title: Children,
    /// La seconde ligne, sous le titre.
    #[prop(optional)]
    subtitle: Option<Children>,
    /// Ce qui s'aligne à droite — l'avancement, « 1/6 ».
    #[prop(optional)]
    value: Option<Children>,
    /// Ce qu'elle déplie — des `Row`.
    children: Children,
    /// Le titre est un nom hébreu — voir `Row::names`.
    #[prop(optional)]
    names: bool,
) -> impl IntoView {
    view! {
        <li class="ps-4">
            <details class="list-shelf group">
                <summary class="hover-lift pressed--row flex cursor-pointer list-none items-center gap-3 text-ink marker:content-['']">
                    <div class="hairline flex flex-1 items-center gap-3 border-b border-hairline/50 py-2.5 pe-4">
                        <div class="min-w-0 flex-1">
                            <div class=if names { ROW_TITLE_NAMES } else { ROW_TITLE }>
                                {title()}
                            </div>
                            {subtitle
                                .map(|s| {
                                    view! {
                                        <div class="row-subtitle truncate text-[0.86em] leading-tight text-ink-soft">
                                            {s()}
                                        </div>
                                    }
                                })}
                        </div>
                        {value
                            .map(|v| {
                                view! {
                                    <span class="row-value shrink-0 text-[0.88em] tabular-nums text-ink-soft">
                                        {v()}
                                    </span>
                                }
                            })}
                        // Le témoin d'iOS : il pointe vers la droite plié, vers
                        // le bas déplié — et il tourne sur le ressort de l'app.
                        <svg
                            aria-hidden="true"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2.4"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            class="chevron shelf-chevron size-[0.72em] shrink-0 rotate-0 text-ink-soft/60 group-open:rotate-90"
                        >
                            <path d="m9 5 7 7-7 7" />
                        </svg>
                    </div>
                </summary>
                <ul class="m-0 list-none p-0">{children()}</ul>
            </details>
        </li>
    }
}
