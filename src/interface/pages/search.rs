//! `/fr/rechercher` — chercher dans le corpus.

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use crate::domain::search::{Scope, MINIMUM};
use crate::interface::design::{Link, ReadingPage};
use crate::interface::head::Head;

/// La page de recherche.
///
/// ## La requête vit dans l'adresse, et c'est délibéré
///
/// Contrairement au filtre de couleur des surlignages — un regard qu'on porte
/// sur sa propre liste —, une recherche **se partage** : « regarde ce que donne
/// *ruach* ». Elle se met donc en signet, se recharge, et revient par le bouton
/// « précédent » du navigateur, qui est le geste naturel après avoir ouvert un
/// résultat.
///
/// Elle est aussi rendue par le serveur : le premier écran de résultats est
/// dans le HTML, donc lisible sans JavaScript et par un moteur.
#[component]
pub fn Search() -> impl IntoView {
    let query = use_query_map();

    let q = move || query.read().get("q").unwrap_or_default();
    let place = move || Scope::from_key(&query.read().get("ou").unwrap_or_default());

    let findings = Resource::new_blocking(
        move || (q(), place().key().to_string()),
        |(q, place)| async move {
            if q.trim().chars().count() < MINIMUM {
                return Ok(Vec::new());
            }
            crate::api::search(q, place).await
        },
    );

    view! {
        <Head
            title=crate::interface::lang::t("Rechercher dans le corpus hébreu")
            description=crate::interface::lang::t("Chercher un mot dans La Bible ONT — dans le texte, dans les gloses, ou en hébreu. Les résultats mènent au verset.")
            path=crate::domain::paths::search(crate::interface::tree::current_tree())
        />
        // ## C'est un écran de la webapp, et ce paragraphe disait le contraire
        //
        // Elle portait un `Hero` — une ouverture plein écran, avec le massif et
        // la marque — et le §8 undecies s'en servait pour l'exclure du thème :
        // *« la recherche n'en est pas, bien qu'elle rende du corpus : elle
        // porte une ouverture, avec le même massif, et un bouton “Chercher” en
        // or qui disparaît sur du clair. »*
        //
        // L'argument était juste et il est devenu faux le jour où la recherche
        // a cessé d'être une page du site pour devenir **un bouton de la barre
        // de la Bible** (§8 undecies, 29 septembre 2026). On y arrive
        // maintenant depuis l'intérieur de la liseuse : garder l'ouverture
        // ferait exactement ce que « Vous » faisait encore ce matin — sortir de
        // la webapp d'un toucher, sans barre, sans thème, sans retour visible.
        //
        // La règle du §8 undecies n'a pas bougé pour autant, et c'est elle qui
        // tranche : **les pages de la liseuse sont exactement celles qui
        // emploient `ReadingPage`.** La recherche en est une désormais, donc
        // elle l'emploie — et le thème la suit par construction, sans table de
        // chemins à tenir d'accord.
        //
        // Ce que l'ancien montage avait raison de vouloir : que le champ soit
        // **immédiatement là**. Il l'est — premier objet sous le titre, sans
        // un écran de défilement devant lui.
        <ReadingPage list=true corpus=true hebrew_corpus=true title=crate::interface::lang::t("Rechercher")>
            // Un vrai formulaire, en `GET`. Sans JavaScript il marche quand
            // même : le navigateur compose l'adresse, le serveur rend la page.
            // C'est le même chemin que celui d'un lien partagé.
            <form method="get" action=crate::domain::paths::search(crate::interface::tree::current_tree()) role="search" class="mb-8">
                <label class="block">
                    <span class="sr-only">{crate::interface::lang::t("Le mot à chercher")}</span>
                    <input
                        type="search"
                        name="q"
                        value=q
                        autocomplete="off"
                        // **Pas de capitale automatique.** C'est le seul des
                        // accidents de `ONTPlateformes.swift` que la session
                        // macOS jugeait transposable, et c'est exactement ici
                        // qu'il vaut : un clavier mobile capitalise le premier
                        // mot, et l'on cherche `ruach`, pas `Ruach`.
                        autocapitalize="none"
                        spellcheck="false"
                        placeholder="ruaḥ, tohu, ברא…"
                        class="glass w-full rounded-full px-5 py-3 text-base text-ink placeholder:text-ink-soft/60 focus:outline focus:outline-2 focus:outline-accent"
                    />
                </label>

                // Les portées passent par les **segments de l'app**, comme le
                // lexique : quatre choix exclusifs sur une rangée, et la
                // capsule dit lequel tient. C'étaient des pastilles cerclées,
                // qui se lisaient comme quatre boutons indépendants.
                // **Une seule rangée**, segments à gauche et bouton à droite.
                // `flex-wrap` les laissait passer à la ligne, et un segmenté
                // qui se replie cesse d'en être un — on y lit alors trois
                // boutons empilés, dont rien ne dit qu'ils s'excluent.
                <div class="mt-3 flex items-center gap-3">
                    // **Largeur au contenu**, et non trois parts égales : à parts
                    // égales, le plus long — « Partout » — décide pour les
                    // trois et se tronque quand même, ce qui donne « Part… »
                    // sur l'option qui est le **défaut**. Un segmenté dont
                    // l'option courante est illisible ne dit plus où l'on est.
                    <div class="flex shrink-0 rounded-full border border-hairline/60 bg-surface/60 p-1">
                        {Scope::all()
                            .into_iter()
                            .map(|p| {
                                view! {
                                    <label class="cursor-pointer">
                                        <input
                                            type="radio"
                                            name="ou"
                                            value=p.key()
                                            checked=move || place() == p
                                            class="peer sr-only"
                                        />
                                        <span class="segment block rounded-full px-3.5 py-1.5 text-center text-sm text-ink-soft peer-checked:bg-ink/10 peer-checked:text-brand-ink peer-focus-visible:outline peer-focus-visible:outline-2 peer-focus-visible:outline-accent">
                                            {p.label()}
                                        </span>
                                    </label>
                                }
                            })
                            .collect_view()}
                    </div>
                    <button
                        type="submit"
                        class="pressed glass shrink-0 rounded-full px-5 py-1.5 font-heading text-sm text-accent"
                    >
                        {crate::interface::lang::t("Chercher")}
                    </button>
                </div>
            </form>

            <Suspense fallback=|| {
                view! { <p class="text-ink-soft">"…"</p> }
            }>
                {move || Suspend::new(async move {
                    let word = q();
                    if word.trim().chars().count() < MINIMUM {
                        return view! {
                            <p class="text-ink-soft">
                                {crate::interface::lang::t("Deux lettres au moins. Une seule ramènerait la moitié du corpus.")}
                            </p>
                        }
                            .into_any();
                    }
                    let Ok(list) = findings.await else {
                        return view! { <crate::interface::design::Unreadable /> }.into_any();
                    };
                    if list.is_empty() {
                        return view! {
                            <p class="text-ink-soft">
                                {crate::interface::lang::t_with(
                                    "Rien pour « {0} ». Le corpus compte {1} livres sur {2} : ce mot est peut-être dans un livre qui n'est pas encore traduit.",
                                    &[
                                        word.clone(),
                                        crate::interface::lang::count(env!("CORPUS_LIVRES_ECRITS").parse().unwrap_or(0), false),
                                        crate::interface::lang::count(env!("CORPUS_LIVRES").parse().unwrap_or(0), false),
                                    ],
                                )}
                            </p>
                        }
                            .into_any();
                    }
                    let count = list.len();
                    view! {
                        <p class="tabular-figures mb-8 text-sm text-ink-soft">
                            {count} " résultat" {(count > 1).then_some("s")}
                        </p>
                        <ul class="m-0 list-none p-0">
                            {list
                                .into_iter()
                                .map(|t| view! { <SearchHitRow t /> })
                                .collect_view()}
                        </ul>
                    }
                        .into_any()
                })}
            </Suspense>
        </ReadingPage>
    }
}

/// Un résultat.
///
/// L'extrait passe par `composer` : il vient du corpus, donc il porte les
/// espaces ordinaires devant les ponctuations doubles que le français veut
/// insécables. C'est la règle du §8 bis, et elle vaut pour toute chaîne du
/// corpus posée dans une page.
#[component]
fn SearchHitRow(t: crate::api::SearchHitDto) -> impl IntoView {
    // Un renvoi sans numéro pour un titre de section : « Bereshit 1:0 »
    // désignerait un verset qui n'existe pas.
    let cross_reference = {
        let register = crate::interface::design::register();
        let (recorded, ont, short, french, verse) = (
            t.unit_title.clone(),
            t.book_title.clone(),
            t.book_short.clone(),
            t.french_book.clone(),
            t.verse,
        );
        move || {
            let unit = register
                .get()
                .unit_title(&recorded, &ont, short.as_deref(), &french);
            if verse == 0 {
                unit
            } else {
                format!("{unit} : {verse}")
            }
        }
    };
    // The ONT name is a transliteration (Literata italic); the French bridge
    // stays upright.
    let hebrew_name = {
        let register = crate::interface::design::register();
        let (recorded, ont, short, french) = (
            t.unit_title.clone(),
            t.book_title.clone(),
            t.book_short.clone(),
            t.french_book.clone(),
        );
        move || {
            register
                .get()
                .unit_title_is_ont(&recorded, &ont, short.as_deref(), &french)
        }
    };
    let path = if t.verse == 0 {
        crate::domain::paths::unit(
            crate::interface::tree::current_tree(),
            &t.book_id,
            &t.unit_id,
        )
    } else {
        crate::domain::paths::unit_path_with_verses(
            crate::interface::tree::current_tree(),
            &t.book_id,
            &t.unit_id,
            &t.verse.to_string(),
        )
    };

    view! {
        <li class="mb-6 border-s border-hairline ps-4">
            <div class="flex items-baseline justify-between gap-4">
                <Link href=path>
                    <span
                        class="tabular-figures text-sm text-ink-soft"
                        class=("hebrew-latin", hebrew_name)
                    >
                        {cross_reference}
                    </span>
                </Link>
                // La glose est dite, pas montrée autrement : sans ce mot, on ne
                // comprend pas pourquoi le texte affiché ne contient pas ce
                // qu'on a tapé.
                {t
                    .in_gloss
                    .then(|| {
                        view! {
                            <span class="shrink-0 text-sm text-ink-soft/70">{crate::interface::lang::t("dans une glose")}</span>
                        }
                    })}
            </div>
            <p class="mt-1 mb-0">
                {crate::interface::design::verse::composer(&t.excerpt)}
            </p>
        </li>
    }
}
