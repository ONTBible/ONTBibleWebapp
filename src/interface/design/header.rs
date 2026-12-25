use leptos::prelude::*;
use leptos_router::components::A;

use super::side_bar::Place;
use crate::interface::design::{image, traverse, INSIDE};

/// L'en-tête — la marque, puis la navigation.
///
/// Le wordmark est une **image et non du texte** : il porte l'hébreu מקרא הקדם
/// et un dessin de lettres qui n'est pas exactement Jost. Le recomposer en
/// texte le trahirait. Son texte de remplacement dit ce qu'il dit, pour qui ne
/// le voit pas.
///
/// La navigation est en capitales espacées. En bas de casse, elle ressemblerait
/// à une barre d'application ; ainsi, elle ressemble à un titre courant.
///
/// ## La marque se mesure en part d'écran, comme le texte
///
/// Elle était posée à 224 px en dur — 17 % de la largeur sur un ordinateur,
/// 56 % sur un téléphone. Le rapport à ce qui l'entoure n'était donc pas le
/// même d'un écran à l'autre, et sur téléphone l'en-tête pesait plus lourd que
/// le titre qui porte le propos. Le jeton `--container-marked` l'interpole
/// comme l'échelle typographique interpole le texte : le grand écran ne bouge
/// pas, le téléphone se resserre.
///
/// Le `max-w-[60vw]` qui la bornait est parti avec : une borne qui ne mord
/// jamais est une borne qu'on croit active. Le `clamp` la contient déjà.
///
/// ## Elle n'a pas de fond, et elle vit dans l'ouverture
///
/// `Hero` la contient : la marque et la navigation flottent dans le lieu au
/// lieu de le surmonter. C'est ce qui fait qu'on arrive sur une seule unité qui
/// remplit l'écran, et non sur une bande suivie d'un écran. D'où le `z-20` et
/// l'absence de fond — le dégradé de l'ouverture passe derrière.
///
/// Les capitales espacées se resserrent en dessous du seuil : à 16 px avec un
/// interlettrage de 0,16 em, les trois entrées passaient sur **trois lignes**
/// sur un téléphone, ce qui poussait tout le contenu sous la ligne de
/// flottaison.
///
/// La contrainte est donc à surveiller à chaque entrée qu'on ajoute : le seuil
/// n'est pas le nombre d'entrées, c'est la hauteur qu'elles prennent sur un
/// écran de téléphone. Elle se vérifie au simulateur (`scripts/sim.sh`), jamais
/// à l'œil sur un grand écran.
#[component]
pub fn Header(
    /// Une classe de plus sur l'élément racine — l'habillage, et rien d'autre.
    ///
    /// **Elle ne s'enveloppe pas.** Un `<div>` posé autour de ce composant tue
    /// l'hydratation : Leptos compte des marqueurs, et une enveloppe les fait
    /// tomber ailleurs. Mesuré le 30 septembre 2026, deux fois de suite et à
    /// deux endroits — `navigation_de_la_liseuse.rs:312`, puis `bloc.rs:106`.
    ///
    /// ==Un habillage se pose sur l'élément, jamais autour de lui.==
    #[prop(optional, into)]
    class: Option<&'static str>,
) -> impl IntoView {
    let path = leptos_router::hooks::use_location()
        .pathname
        .get_untracked();
    // Not in the reader, which has no temple behind it.
    // This row is only ever seen from the top of a page: never past the door.
    let place = if crate::domain::reading::is_reader(&path) {
        Place::Outside
    } else {
        Place::of(&path, false)
    };

    // One line, whatever the screen (Gloire, 25 December 2026): narrower than
    // its entries, the row scrolls under the finger, and an entry cut at the
    // edge says so. The page one is on must not be the hidden one. A phone has
    // no row at all: its menu opens over the page (`side_bar.rs`).
    let row = NodeRef::<leptos::html::Nav>::new();
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        let Some(row) = row.get() else { return };
        request_animation_frame(move || {
            if let Ok(Some(current)) = row.query_selector("[aria-current=page]") {
                let (row_box, at) = (
                    row.get_bounding_client_rect(),
                    current.get_bounding_client_rect(),
                );
                let off = at.left() + at.width() / 2.0 - row_box.left() - row_box.width() / 2.0;
                row.set_scroll_left(row.scroll_left() + off as i32);
            }
        });
    });

    view! {
        <header class=move || {
            format!(
                "{} site-header relative z-20 flex flex-col items-center gap-5 px-6 pt-8 text-center \
                 sm:gap-6 sm:pt-10",
                class.unwrap_or_default(),
            )
        }>
            // ── L'accès au compte ─────────────────────────────────────────────
            //
            // **Posé à part de la navigation, et pas dedans.** Deux raisons, et
            // la seconde est la plus forte.
            //
            // La première est mécanique : la navigation porte déjà cinq entrées
            // et tient sur deux lignes au téléphone. Une sixième la ferait
            // déborder, et le seuil n'est pas le nombre d'entrées mais la
            // hauteur qu'elles prennent.
            //
            // La seconde est de propos : **le compte n'est pas une façon de
            // lire.** Les cinq entrées sont le corpus et le discours sur le
            // corpus ; le compte est un réglage. Le mettre dans la même rangée
            // laisserait croire qu'il faut s'inscrire pour lire, ce que ce site
            // ne demandera jamais.
            //
            // Il était auparavant **au pied de page, en petit** — au dernier
            // rang de la seconde rangée, entre l'assistance et les conditions.
            // Gloire l'a dit en le voyant : « c'est tout en bas, c'est pas ergo,
            // et c'est petit, tu peux clairement ne pas savoir qu'il y en a un ».
            // Un compte qu'on ne trouve pas est un compte qui n'existe pas.
            // ## La recherche est une pastille, pas une entrée de navigation
            //
            // Elle y a d'abord été mise, en sixième. Au simulateur, la barre est
            // passée de **deux lignes à trois** sur un iPhone : le titre
            // descendait d'autant, et le premier écran cessait d'être une seule
            // chose. C'est exactement ce que le §5 annonce — « le seuil n'est
            // pas le nombre d'entrées mais la hauteur qu'elles prennent, à
            // vérifier au simulateur, jamais à l'œil sur un grand écran ».
            //
            // Et le bon endroit est ici, pas là-bas : chercher est un **geste
            // sur le texte**, comme ouvrir son compte, non une page qu'on lit.
            // Les deux se tiennent donc au même rang — mais **aux deux bouts**,
            // pas côte à côte. Posées ensemble à droite, elles recouvraient le
            // wordmark sur un iPhone : il est centré, elles sont absolues, et à
            // 390 px il n'y a pas de place pour trois choses du même côté. Aux
            // deux bouts, le wordmark a le milieu et rien ne se chevauche —
            // c'est la disposition d'une barre de navigation d'app, où le geste
            // de gauche et celui de droite encadrent le titre.
            <A
                href=crate::interface::lang::href(&crate::domain::paths::search(crate::interface::tree::current_tree()))
                attr:class="header-search absolute start-4 top-6 flex items-center gap-2 rounded-full border border-hairline px-3 py-1.5 text-[0.7rem] uppercase tracking-[0.09em] text-ink-soft no-underline lamp-hover hover:border-gold/50 hover:text-accent sm:start-6 sm:top-8 sm:text-xs"
                attr:aria-label=crate::interface::lang::t("Rechercher dans le corpus")
            >
                <svg
                    viewBox="0 0 24 24"
                    class="size-4 shrink-0"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.6"
                    aria-hidden="true"
                >
                    <circle cx="11" cy="11" r="6.5" />
                    <path d="M16 16l4 4" stroke-linecap="round" />
                </svg>
                <span class="hidden sm:inline">{crate::interface::lang::t("Chercher")}</span>
            </A>
            <A
                href=crate::interface::lang::href(&crate::domain::paths::account(crate::interface::tree::current_tree()))
                attr:class="header-account absolute end-4 top-6 flex items-center gap-2 rounded-full border border-hairline px-3 py-1.5 text-[0.7rem] uppercase tracking-[0.09em] text-ink-soft no-underline lamp-hover hover:border-gold/50 hover:text-accent sm:end-6 sm:top-8 sm:text-xs"
                attr:aria-label=crate::interface::lang::t("Votre compte")
            >
                // Une silhouette, pas un mot seul : à cette taille, l'icône se
                // reconnaît avant que le mot ne se lise. Le mot reste à côté sur
                // grand écran, où la place ne manque pas.
                <svg
                    viewBox="0 0 24 24"
                    class="size-4 shrink-0"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.6"
                    aria-hidden="true"
                >
                    <circle cx="12" cy="8" r="3.5" />
                    <path d="M5 20c0-3.6 3.1-6 7-6s7 2.4 7 6" stroke-linecap="round" />
                </svg>
                <span class="hidden sm:inline">{crate::interface::lang::t("Compte")}</span>
            </A>
            <A
                href=crate::interface::lang::href("/fr")
                attr:class="block text-accent"
                attr:aria-label=crate::interface::lang::t("La Bible ONT — accueil")
            >
                <img
                    src=image("wordmark.svg")
                    alt=crate::interface::lang::t("La Bible ONT — מקרא הקדם")
                    width="765"
                    height="307"
                    class="block h-auto w-brand"
                />
            </A>

            <nav
                node_ref=row
                aria-label=crate::interface::lang::t("Navigation principale")
                class="header-row -mx-6 flex gap-x-4 self-stretch overflow-x-auto whitespace-nowrap px-6 text-[0.8rem] uppercase tracking-[0.09em] sm:gap-x-6 sm:text-sm sm:tracking-caps"
            >
                <NavLinks class=LINK place=Signal::stored(place) />
            </nav>
        </header>
    }
}

/// The entries of the navigation, in their order: the header's row and the bar
/// at the side (`side_bar.rs`) are the same links, and each flies from its
/// place in one to its place in the other.
#[component]
pub(super) fn NavLinks(
    class: &'static str,
    /// « Entrer », between « Lire » and « Le pourquoi »: into the temple from
    /// any page of the showcase (Gloire, 25 December 2026). On the homepage it
    /// is the hero's own button, so it stays out of the menu before the door,
    /// and is the current entry past it. Elsewhere the address leads there and
    /// the temple walks in (`door_gl.rs`, `hold_inside`). A plain anchor: the
    /// router's `A` would call it the current page all over the homepage.
    place: Signal<Place>,
) -> impl IntoView {
    let enter = view! {
        <a
            href=format!("{}#{INSIDE}", crate::interface::lang::href("/fr"))
            on:click=traverse(INSIDE)
            class=class
            data-away=move || (place.get() == Place::Outside).then_some("")
            aria-current=move || (place.get() == Place::Inside).then_some("page")
        >
            {crate::interface::lang::t("Entrer")}
        </a>
    };
    view! {
        // « Lire » en tête : c'est le corpus, le reste est le discours
        // sur le corpus. The lexicon left this menu on 23 December 2026
        // (Gloire): it is reached from inside the reader, where the
        // webapp's own tab bar carries it.
        <A href=crate::interface::lang::href(&crate::domain::paths::bible(crate::interface::tree::current_tree())) attr:class=class>{crate::interface::lang::t("Lire")}</A>
        {enter}
        <A href=crate::interface::lang::href("/fr/why") attr:class=class>{crate::interface::lang::t("Le pourquoi")}</A>
        <A href=crate::interface::lang::href("/fr/what-ont-is-not") attr:class=class>{crate::interface::lang::t("Ce que l'ONT n'est pas")}</A>
        <A href=crate::interface::lang::href("/fr/app") attr:class=class>{crate::interface::lang::t("L'app")}</A>
        // « L'auteur » revient quand sa page aura été relue — voir `app.rs`.
    }
}

/// La forme d'un lien de navigation.
///
/// Écrite une fois et partagée, plutôt que recopiée sur chaque lien : trois
/// copies finiraient par diverger d'un pixel, et personne ne saurait laquelle
/// fait foi. `aria-current` marque la page en cours — c'est le routeur qui la
/// pose, donc elle reste juste sans qu'on y pense.
// The underline is always there, in a transparent ink: a line that appears
// cannot fade, a colour can (`lamp-text`).
const LINK: &str = "lamp-text py-2 text-ink-soft underline decoration-transparent \
                    underline-offset-4 hover:text-ink hover:decoration-current \
                    aria-[current=page]:text-ink aria-[current=page]:decoration-current";
