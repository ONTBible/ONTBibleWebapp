use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::api::entry;
use crate::domain::corpus::LexiconEntry;
use crate::domain::lexicon::SourceLanguage;
use crate::interface::design::verse::composer;
use crate::interface::design::{
    localize_headings, origin_label, provide_preferences, Blocks, Occurrences, OriginalScript,
    ReadingPage,
};
use crate::interface::head::Head;
use crate::interface::lang::t_with;

/// `/fr/lexique/{lemme}` — la fiche d'un intraduisible.
///
/// ## C'est la page que l'or promet
///
/// Tout le site repose sur une distinction : **l'or promet une fiche et la
/// tient**, le bordeaux marque sans rien promettre. Chaque mot d'or du corpus,
/// de l'accueil, des essais, mène ici. Tant que cette page n'existait pas, l'or
/// mentait — et il mentait sur la page d'accueil, sur le premier verset que
/// voit un visiteur.
///
/// La fiche porte donc **et** la définition **et** les occurrences. Une
/// définition seule demanderait qu'on la croie sur parole ; les occurrences
/// donnent le corpus, qui est ce qui prouve.
#[component]
pub fn Entry() -> impl IntoView {
    let params = use_params_map();
    let lemma = move || params.read().get("lemme").unwrap_or_default();

    let entry = Resource::new_blocking(lemma, |lemma| async move { entry(lemma).await });

    // **Les réglages sont installés ici aussi**, bien que cette page n'offre
    // pas de panneau pour les changer.
    //
    // Ce qu'elle compose lit les réglages retenus — un lecteur qui a éteint les
    // gloses les veut éteintes ici aussi. Sans ce contexte, tout ce qui lit les
    // préférences reçoit un signal *constant* : la page s'affiche, le texte est
    // juste, et le réglage n'a jamais d'effet. La panne ressemble alors
    // exactement à un fonctionnement.
    let _preferences = provide_preferences();

    view! {
        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                match entry.await {
                    Ok(Some(f)) => {
                        let count = f.occurrences.len();
                        let e = f.entry;

                        // La description porte le rendu, l'hébreu, et le nombre
                        // d'occurrences — dans cet ordre.
                        //
                        // Le rendu d'abord parce que c'est la décision de
                        // traduction, donc la chose la plus dense qu'on puisse
                        // mettre en une ligne. L'hébreu ensuite parce qu'on
                        // cherche aussi בָּרָא, et qu'une fiche qui ne le porte pas
                        // dans sa description ne répond pas à cette recherche.
                        //
                        // Le compte enfin, et il n'est pas décoratif : il dit
                        // que la page tient sa promesse. « bara — orchestrer »
                        // seul fait cinquante-deux signes, un tiers de ce qu'un
                        // moteur affiche — et sous soixante-dix signes il ne la
                        // montre plus du tout, il lui préfère un extrait pris
                        // dans la page, qui commence par une définition sans
                        // son mot.
                        let quoted_hebrew = if e.hebrew.is_empty() {
                            String::new()
                        } else {
                            format!(" ({})", e.hebrew)
                        };
                        // Un rendu qui répète le lemme n'est pas un rendu.
                        //
                        // C'est le cas des intraduisibles **purs** — *nefesh*
                        // reste *nefesh*, *shem* reste *shem* —, et c'est le
                        // cœur du projet : ces mots-là sont précisément ceux
                        // qu'on a refusé de traduire. Les afficher comme
                        // « Nefesh : Nefesh » donnait un titre qui a l'air
                        // cassé, là où c'est la promesse même de la fiche.
                        //
                        // La comparaison est insensible à la casse : le vault
                        // capitalise le titre d'une fiche, pas toujours son
                        // rendu.
                        let distinct_rendering = !e.rendering.is_empty()
                            && !e.rendering.eq_ignore_ascii_case(&e.title);
                        let cited_rendering = if distinct_rendering {
                            format!(" — {}", e.rendering)
                        } else {
                            String::new()
                        };
                        let cited_occurrences = match count {
                            0 => String::new(),
                            1 => ", et l'unique verset où il paraît".to_string(),
                            n => format!(", et les {n} versets où il paraît"),
                        };
                        let elsewhere = elsewhere_head(&e);
                        let description = if let Some((_, description)) = &elsewhere {
                            description.clone()
                        } else if distinct_rendering {
                            format!(
                                "{}{quoted_hebrew}{cited_rendering}. Un {} de La Bible ONT : ce qu'il porte{cited_occurrences}.",
                                e.title,
                                if e.marked { "intraduisible hébreu" } else { "mot hébreu" },
                            )
                        } else if !e.marked && !e.is_name {
                            format!(
                                "{}{quoted_hebrew} — un mot hébreu que La Bible ONT traduit dans le corps du texte : ce qu'il porte{cited_occurrences}.",
                                e.title,
                            )
                        } else {
                            format!(
                                "{}{quoted_hebrew} — {} que La Bible ONT laisse debout : ce qu'il porte, pourquoi il ne se traduit pas{cited_occurrences}.",
                                e.title,
                                if e.is_name {
                                    {crate::interface::lang::t("le nom propre hébreu")}
                                } else {
                                    {crate::interface::lang::t("l'intraduisible hébreu")}
                                },
                            )
                        };
                        let script = e.clone();
                        let origin = origin_label(&e);
                        let rendering = e.rendering.clone();
                        let forms = e.forms.clone();
                        let title = composer(&e.title);
                        let fixed = e.fixed;

                        view! {
                            // Le titre porte le rendu **et** le mot « hébreu ».
                            //
                            // « bara » seul ne répond qu'à qui l'écrit déjà
                            // correctement. On cherche « bara hébreu », « bara
                            // signification », « bara traduction » — et la fiche
                            // répond à ces trois questions sans qu'aucune ne
                            // figurât dans son titre.
                            <Head
                                title=if let Some((title, _)) = elsewhere {
                                    title
                                } else if distinct_rendering {
                                    format!("{} (hébreu) : {}", e.title, e.rendering)
                                } else {
                                    // Un Shem n'est pas un intraduisible, et
                                    // le §8 octies tient à la distinction :
                                    // « l'or promet une fiche et la tient ; le
                                    // bordeaux marque sans rien promettre ».
                                    // Les nommer pareil dans un titre — celui
                                    // que Google affiche — brouillerait ce que
                                    // la couleur sépare.
                                    format!(
                                        "{}, {}",
                                        e.title,
                                        if e.is_name {
                                            {crate::interface::lang::t("nom propre hébreu")}
                                        } else if !e.marked {
                                            {crate::interface::lang::t("mot hébreu")}
                                        } else {
                                            {crate::interface::lang::t("l'intraduisible hébreu")}
                                        }
                                    )
                                }
                                description=description
                                path=crate::domain::paths::entry(crate::interface::tree::current_tree(), &e.lemma)
                            />

                            <ReadingPage
                                corpus=true
                                fil=vec![(crate::domain::paths::lexicon(crate::interface::tree::current_tree()), "Lexique".to_string())]
                                // L'or promet un intraduisible : le rappel le
                                // nomme. Un nom ou un mot traduit n'en a pas —
                                // la phrase sous le titre dit ce qu'il est, et
                                // dans quelle langue (`origin_label`).
                                kicker=if e.marked {
                                    crate::interface::lang::t("Intraduisible")
                                } else {
                                    ""
                                }
                                title=title
                                hebrew_title=true
                                lede=Some(Box::new(move || {
                                    view! {
                                        {origin
                                            .map(|origin| {
                                                view! { <p class="mb-4 text-sm text-ink-soft">{origin}</p> }
                                            })}
                                        <OriginalScript entry=script />
                                        {(!rendering.is_empty())
                                            .then(|| {
                                                view! {
                                                    <p class="text-lg italic text-accent text-pretty">
                                                        {composer(&rendering)}
                                                    </p>
                                                }
                                            })}
                                        {fixed
                                            .then(|| {
                                                view! {
                                                    <p class="mt-2 text-sm text-ink-soft">
                                                        {crate::interface::lang::t("Vocabulaire fixé — traduit dans le corps du texte")}
                                                    </p>
                                                }
                                            })}
                                        // Les formes attestées, quand elles
                                        // diffèrent du lemme : c'est ce qui permet
                                        // de reconnaître le mot dans le texte, où
                                        // il paraît fléchi.
                                        {(forms.len() > 1)
                                            .then(|| {
                                                view! {
                                                    <p class="mt-4 text-sm text-ink-soft">
                                                        {crate::interface::lang::t("Formes")} " : " {forms.join(", ")}
                                                    </p>
                                                }
                                            })}
                                    }
                                        .into_any()
                                }))
                            >
                                // `entry-definition` : sur téléphone, un tableau de
                                // fiche se lit rangée par rangée (voir la feuille).
                                <div class="entry-definition">
                                    <Blocks blocks=localize_headings(e.definition) all_levels=true />
                                </div>
                                {(!f.occurrences.is_empty())
                                    .then(|| view! { <Occurrences occurrences=f.occurrences /> })}
                            </ReadingPage>
                        }
                            .into_any()
                    }
                    Ok(None) => view! { <Absent /> }.into_any(),
                    Err(_) => {
                        view! {
                            <crate::interface::design::UnreadablePage fil=vec![
                                (
                                    crate::domain::paths::lexicon(
                                        crate::interface::tree::current_tree(),
                                    ),
                                    crate::interface::lang::t("Lexique").to_string(),
                                ),
                            ] />
                        }
                            .into_any()
                    }
                }
            })}
        </Suspense>
    }
}

/// The title and the description of an entry the text does not write in Hebrew.
///
/// `None` for a Hebrew one: its own sentences, above, speak of what the
/// translation leaves standing, which is not said of a Greek word.
fn elsewhere_head(entry: &LexiconEntry) -> Option<(String, String)> {
    // Nothing to announce: the title says what it is, and no language is named.
    if entry.languages.is_empty() {
        let said = [entry.title.clone()];
        return Some((
            entry.title.clone(),
            t_with("{0} dans le lexique de La Bible ONT.", &said),
        ));
    }
    if entry.languages.first() == Some(&SourceLanguage::Hebrew) {
        return None;
    }
    let form = if entry.hebrew.is_empty() {
        entry.greek.first().map_or("", |greek| &greek.form)
    } else {
        &entry.hebrew
    };
    let named = if form.is_empty() {
        entry.title.clone()
    } else {
        format!("{} ({form})", entry.title)
    };
    let origin = origin_label(entry)?;
    let said = [named.clone(), origin.to_owned()];
    let description = if entry.is_name {
        t_with("{0}. {1} dans le lexique de La Bible ONT : qui le porte, ce que ce nom dit de lui, et où le texte l'écrit.", &said)
    } else {
        t_with("{0}. {1} dans le lexique de La Bible ONT : ce qu'il porte, les formes où il paraît, et ce qu'il devient en français.", &said)
    };
    Some((format!("{named} — {origin}"), description))
}

/// La fiche qui n'existe pas.
///
/// Elle devrait être introuvable : les liens d'or sont produits depuis le même
/// pipeline que le lexique, et un test vérifie que chaque occurrence pointe un
/// verset réel. Si quelqu'un arrive ici, c'est par une adresse tapée — ou parce
/// qu'un terme a été retiré du glossaire sans que le corpus le sache.
#[component]
fn Absent() -> impl IntoView {
    // ── Un 404 pour une page qui n'existe pas ────────────────────────────────
    //
    // Elle répondait **200**. Le `noindex` ci-dessous protégeait le
    // référencement — un moteur ne l'indexe pas —, mais un code de statut sert
    // aussi à **mesurer**, et celui-là mentait.
    //
    // C'est ce qui a caché dix jours que les 2 878 liens de Shem du corpus
    // menaient tous ici : un relevé par code voyait `200` sur chaque fiche et
    // concluait qu'elles existaient toutes. Il a fallu comparer les **octets**
    // pour voir que la page d'`eden` pesait exactement celle d'un lemme
    // inventé.
    //
    // Une page introuvable qui répond « tout va bien » est une garde retournée
    // contre celui qui mesure.
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::NOT_FOUND);
    }

    view! {
        <Head
            title=crate::interface::lang::t("Fiche introuvable")
            description=crate::interface::lang::t("Ce terme n'a pas de fiche dans le lexique.")
            path=crate::domain::paths::lexicon(crate::interface::tree::current_tree())
            no_index=true
        />

        <ReadingPage
                                corpus=true
            fil=vec![(crate::domain::paths::lexicon(crate::interface::tree::current_tree()), "Lexique".to_string())]
            kicker=crate::interface::lang::t("Les intraduisibles")
            title=crate::interface::lang::t("Ce terme n'a pas de fiche")
        >
            <p class="text-ink-soft text-pretty">
                {crate::interface::lang::t("Le lexique porte les termes que la restitution a choisi de laisser debout. Celui-ci n'en fait pas partie — ou pas encore.")}
            </p>
        </ReadingPage>
    }
}
