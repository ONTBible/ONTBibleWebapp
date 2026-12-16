use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::api::book;
use crate::interface::design::{provide_preferences, ReadingPage, UnitList};
use crate::interface::head::Head;

/// `/fr/webapp/{livre}` — les unités d'un livre.
///
/// L'étage qui manquait entre le sommaire et le texte. Sans lui, la liseuse
/// n'aurait que deux états : le plan des soixante-dix livres, et un chapitre
/// isolé — et rien pour passer de l'un à l'autre autrement qu'en devinant une
/// adresse.
#[component]
pub fn Book() -> impl IntoView {
    let params = use_params_map();
    let id = move || params.read().get("livre").unwrap_or_default();

    let found_book = Resource::new_blocking(id, |id| async move { book(id).await });

    // **Les réglages sont installés ici aussi**, bien que cette page n'offre
    // pas de panneau pour les changer.
    //
    // Ce qu'elle compose lit les réglages retenus — un lecteur qui a éteint les
    // gloses les veut éteintes ici aussi. Sans ce contexte, tout ce qui lit les
    // préférences reçoit un signal *constant* : la page s'affiche, le texte est
    // juste, et le réglage n'a jamais d'effet. La panne ressemble alors
    // exactement à un fonctionnement.
    let _preferences = provide_preferences();

    let edition = crate::interface::tree::under_edition();
    let register = crate::interface::design::register();

    view! {
        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                match found_book.await {
                    Ok(Some(book)) => {
                        let description = format!(
                            "{} — {}. {} unités traduites, {} versets, dans La Bible ONT.",
                            book.title,
                            book.french,
                            book.units.len(),
                            book.verses,
                        );
                        let hebrew = book.hebrew.clone();
                        // **Le second nom, et il manquait.**
                        //
                        // Le commentaire du chapeau, deux écrans plus bas,
                        // promet « le second nom sous le titre, petit, avec le
                        // nom hébreu ». Il n'y était pas : la valeur était
                        // relevée, puis jamais posée — un `unused_variable` que
                        // rien d'autre ne signalait, la page s'affichant très
                        // bien sans.
                        //
                        // Même garde que la balise de titre : un livre dont le
                        // nom ONT contient déjà son nom français — ou qui n'en
                        // a pas — ne le redit pas.
                        let french = (!book.french.is_empty()
                            && !book.title.contains(&book.french))
                            .then(|| book.french.clone());
                        // **Sous l'app, le titre et le nom de dessous suivent le
                        // registre** — `.ontTitreDEcran(Registre.title(…))` et
                        // `Registre.subtitle(…)` dans `BibleTab`. Le français
                        // reçu allumé met « Genèse » en titre et *Bereshit*
                        // dessous ; éteint, *Bereshit* et sa glose.
                        let heading = Signal::derive({
                            let (ont, short, french) =
                                (book.title.clone(), book.short.clone(), book.french.clone());
                            move || register.get().book_title(&ont, short.as_deref(), &french)
                        });
                        let second_name = {
                            let (ont, short, french, gloss) = (
                                book.title.clone(),
                                book.short.clone(),
                                book.french.clone(),
                                book.gloss.clone(),
                            );
                            move || {
                                register.get().book_subtitle(
                                    &ont,
                                    short.as_deref(),
                                    &french,
                                    gloss.as_deref(),
                                )
                            }
                        };
                        // Le français en titre met le nom ONT dessous : de
                        // l'hébreu, donc le jeton (ONTBibleApp#705).
                        let second_is_hebrew = Signal::derive({
                            let french = book.french.clone();
                            move || register.get().french_is_title(&french)
                        });
                        let units = book.units.len();
                        let verses = book.verses;
                        view! {
                            // Le renvoi reçu entre au titre, comme sur un
                            // passage : le sommaire d'un livre est la page
                            // qu'on atteint en cherchant « Genèse », et
                            // « Bereshit » seul ne répond à personne qui ne
                            // connaît pas déjà le projet.
                            <Head
                                title=if book.french.is_empty()
                                    || book.title.contains(&book.french)
                                {
                                    book.title.clone()
                                } else {
                                    format!("{} ({})", book.title, book.french)
                                }
                                description=description
                                path=crate::domain::paths::book(crate::interface::tree::current_tree(), &book.id)
                            />

                            <ReadingPage
                                list=true
                                fil=vec![crate::interface::tree::bible_breadcrumb()]
                                // **Le second nom change de place selon le
                                // registre, et une seule fois.**
                                //
                                // Sous l'app il est *sous* le titre, petit, avec
                                // le nom hébreu — c'est ce que fait le chapeau,
                                // et l'app n'a pas de rappel. Sous l'édition il
                                // remonte en capitales espacées au-dessus du
                                // titre, comme `main` : « GENÈSE », puis
                                // « Bereshit ».
                                //
                                // Il n'est donc jamais écrit deux fois — le
                                // chapeau le tait quand le rappel le porte.
                                //
                                // Le fil d'Ariane reste des deux côtés : il tient
                                // la place du « ‹ » de l'app, qui est une pile
                                // native que le web n'a pas.
                                kicker=if edition {
                                    french.clone().unwrap_or_default()
                                } else {
                                    String::new()
                                }
                                title=heading
                                hebrew_title=Signal::derive({
                                    let french = book.french.clone();
                                    move || !register.get().french_is_title(&french)
                                })
                                // **Le chapeau tient sur une ligne**, comme
                                // chez l'app. Il portait le nom hébreu en corps
                                // 2xl sur sa propre ligne, puis le compte sur
                                // une seconde : trois lignes de titre avant la
                                // première entrée de la liste.
                                //
                                // L'app met le second nom sous le titre, petit,
                                // et rien d'autre. Le compte d'unités et de
                                // versets reste — c'est une mesure du chantier,
                                // et elle n'existe pas chez elle — mais il
                                // rejoint la même ligne que l'hébreu.
                                lede=Some(Box::new(move || {
                                    view! {
                                        <p class="m-0 flex flex-wrap items-baseline gap-x-3 gap-y-1">
                                            {(!edition)
                                                .then_some({
                                                    move || {
                                                        second_name()
                                                            .map(|name| {
                                                                view! {
                                                                    <span
                                                                        class="italic text-ink-soft"
                                                                        class=("hebrew-latin", second_is_hebrew.get())
                                                                    >
                                                                        {name}
                                                                    </span>
                                                                }
                                                            })
                                                    }
                                                })}
                                            <span
                                                dir="rtl"
                                                lang="he"
                                                class="font-hebrew text-[1.05em] text-ink-soft"
                                            >
                                                {hebrew}
                                            </span>
                                            <span class="tabular-figures text-sm text-ink-soft">
                                                {units} " unités · " {verses} " versets"
                                            </span>
                                        </p>
                                    }
                                        .into_any()
                                }))
                            >
                                <UnitList book=book.id units=book.units />
                            </ReadingPage>
                        }
                            .into_any()
                    }
                    // Un livre du plan qui n'a pas encore de texte, ou un
                    // identifiant inventé. Les deux méritent la même réponse :
                    // le sommaire ne mène jamais ici, donc on y arrive par une
                    // adresse tapée ou un lien ancien.
                    _ => view! { <Absent /> }.into_any(),
                }
            })}
        </Suspense>
    }
}

/// Ce que voit quelqu'un dont le livre n'existe pas — ou pas encore.
///
/// Elle ne dit pas « erreur » : dans un corpus dont soixante-sept livres
/// restent à traduire, « ce livre n'est pas encore là » est la réponse vraie
/// dans la grande majorité des cas.
#[component]
fn Absent() -> impl IntoView {
    // **Et elle répond 404.**
    //
    // C'est la correction de `fiche.rs`, portée à ses trois sœurs le
    // 28 novembre 2026. Là-bas le commentaire dit ce que son absence a coûté :
    // dix jours à ne pas voir que 2 878 liens menaient à des fiches vides,
    // « parce qu'un relevé par code voyait `200` sur chaque fiche et concluait
    // qu'elles existaient toutes ». Il a fallu comparer les **octets**.
    //
    // Le `noindex` ci-dessous suffit au référencement. Il ne suffit pas à la
    // **mesure** : un relevé par code HTTP est le premier instrument qu'on sort
    // pour savoir ce qu'un site sert, et c'est le seul que personne ne pense à
    // vérifier.
    //
    // Mesuré en production le 28 novembre : `/fr/lire/henoch` et
    // `/fr/lire/bereshit/bereshit-99` rendaient `200`.
    //
    // ==Une page introuvable qui répond « tout va bien » est une garde
    // retournée contre celui qui mesure.==
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::NOT_FOUND);
    }

    view! {
        <Head
            title="Livre introuvable"
            description="Ce livre n'a pas encore été restitué."
            path=crate::domain::paths::bible(crate::interface::tree::current_tree())
            no_index=true
        />

        <ReadingPage
            fil=vec![crate::interface::tree::bible_breadcrumb()]
            kicker="Le corpus"
            title="Ce livre n'est pas encore là"
        >
            <p class="text-ink-soft text-pretty">
                // **Le reste à traduire se calcule**, il ne s'écrit pas.
                //
                // Il disait « soixante-sept des soixante-dix », c'est-à-dire
                // 70 − 3, quand le vault en porte cinq. Le même écart que
                // l'accueil, sur une page qu'on n'atteint qu'en cherchant un
                // livre absent — donc au moment précis où l'on compte.
                {crate::domain::numbers::in_words_capitalized(
                    env!("CORPUS_LIVRES").parse::<u32>().unwrap_or(0)
                        - env!("CORPUS_LIVRES_ECRITS").parse::<u32>().unwrap_or(0),
                )}
                " des "
                {crate::domain::numbers::in_words(
                    env!("CORPUS_LIVRES").parse().unwrap_or(0),
                )}
                " livres attendent leur restitution. Le sommaire dit lesquels se lisent \
                 aujourd'hui."
            </p>
        </ReadingPage>
    }
}
