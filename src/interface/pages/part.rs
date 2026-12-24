use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::api::table_of_contents;
use crate::domain::corpus::{Collection, Section};
use crate::interface::design::{provide_preferences, PartTableOfContents, ReadingPage};
use crate::interface::head::Head;

/// `/fr/webapp/partie/{id}` — les livres d'une section.
///
/// ## L'étage que le site n'avait pas
///
/// L'app navigue en **quatre temps** : la Bible, une section, un livre, une
/// unité. Le site en avait trois — il posait les soixante-dix livres d'un coup
/// sur la première page, groupés par intertitres.
///
/// La différence n'est pas de mise en page, c'est de **nature** : l'app
/// présente les sections comme des destinations, avec leur avancement en
/// regard — « Torah 1/6 », « Nevi'im 0/20 ». On choisit un rayon, puis un
/// livre. Le site demandait de balayer soixante-dix entrées pour trouver les
/// six qui ont du texte.
///
/// L'auteur a demandé « un rendu UI comme si c'était un fork ». Cet étage en
/// faisait partie, et il ne se voyait pas dans une comparaison de couleurs :
/// il fallait mettre les deux écrans côte à côte.
///
/// ## Pourquoi `part` et pas `section`
///
/// Le segment doit être un mot qu'aucun livre ne porte, et il en portera
/// soixante-dix. Les identifiants de livres sont des translittérations de
/// l'hébreu — `bereshit`, `sefar-gibbaraya` —, donc un mot français est sûr.
/// « Section » est le terme technique du domaine ; « partie » est celui qu'un
/// lecteur emploierait, et c'est lui qui va dans une adresse partagée.
#[component]
pub fn Part() -> impl IntoView {
    let _preferences = provide_preferences();
    let params = use_params_map();
    let plan = Resource::new_blocking(|| (), |_| async { table_of_contents().await });

    view! {
        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                let requested = params.get().get("partie").unwrap_or_default();
                let Ok(collections) = plan.await else {
                    // Le sommaire est analysé au démarrage : s'il manque, c'est
                    // le contexte qui n'a pas été fourni, pas le corpus qui
                    // serait absent.
                    return ().into_any();
                };
                match find(&collections, &requested) {
                    Some((collection, section)) => view! { <PartView collection section /> }.into_any(),
                    // Une partie inventée, ou un identifiant d'avant un
                    // remaniement du plan. Les deux méritent la même réponse :
                    // on y arrive par une adresse tapée ou un lien ancien,
                    // jamais par le sommaire.
                    None => view! { <NotFound /> }.into_any(),
                }
            })}
        </Suspense>
    }
}

/// La section demandée, et l'ensemble d'où elle vient.
///
/// L'ensemble suit parce que le titre de la page en a besoin : « Torah » seul
/// ne dit pas de quel testament il s'agit, et les deux ensembles portent des
/// sections de même nom — *Nevi'im* et *Ketouvim* existent des deux côtés.
fn find(collections: &[Collection], id: &str) -> Option<(Collection, Section)> {
    collections.iter().find_map(|collection| {
        collection
            .sections
            .iter()
            .find(|section| section.id == id)
            .map(|section| (collection.clone(), section.clone()))
    })
}

#[component]
fn PartView(collection: Collection, section: Section) -> impl IntoView {
    // **Fournis ici aussi, et la garde a eu raison d'insister.**
    //
    // `Part` les fournit déjà, et ce composant est son enfant : au moment de
    // l'exécution, le contexte est là. La garde raisonne pourtant par
    // composant — « celui-ci compose un lecteur de réglages et ne les fournit
    // pas » — et c'est la bonne règle.
    //
    // Un enfant qui s'appuie sur le contexte de son parent est juste tant que
    // ce parent l'enveloppe. Le jour où `PartView` est rendue ailleurs, le réglage
    // meurt en silence : la page s'affiche, rend `200`, et aucune bascule
    // n'agit. `provide_preferences` est idempotente — le coût de ne pas
    // dépendre de la forme de l'arbre est nul.
    let _preferences = provide_preferences();
    let title = section.title.clone();
    let french = section.french.clone();
    let gloss = section.gloss.clone();
    let collection_name = collection.title.clone();
    // Le titre et la ligne de dessous suivent le registre, comme la rangée de
    // cette partie au sommaire : la même section ne s'appelle pas « La Loi »
    // d'un côté et « Torah » de l'autre. La balise de titre, elle, garde le nom
    // ONT — elle sert le référencement, qui ne connaît pas les réglages.
    let register = crate::interface::design::register();
    let heading = Signal::derive({
        let (ont, french) = (title.clone(), french.clone());
        move || register.get().title(&ont, &french)
    });
    let second_name = {
        let (ont, french, gloss) = (title.clone(), french.clone(), gloss.clone());
        move || register.get().subtitle(&ont, &french, gloss.as_deref())
    };
    // Le français en titre met le nom ONT dessous : de l'hébreu, donc le jeton
    // (ONTBibleApp#705).
    let second_is_hebrew = Signal::derive({
        let french = french.clone();
        move || register.get().french_is_title(&french)
    });
    let written = section.books.iter().filter(|l| l.written).count();
    let total = section.books.len();

    view! {
        <Head
            title=format!("{title} — {collection_name}")
            description=format!(
                "{french} — les {total} livres de cette partie du corpus de La Bible ONT, et l'état de leur restitution.",
            )
            path=crate::domain::paths::part(crate::interface::tree::current_tree(), &section.id)
        />

        <ReadingPage
            list=true
            fil=vec![crate::interface::tree::bible_breadcrumb()]
            title=heading
            hebrew_title=Signal::derive({
                let french = french.clone();
                move || !register.get().french_is_title(&french)
            })
            lede=Some(Box::new(move || {
                view! {
                    <p class="m-0 flex flex-wrap items-baseline gap-x-3 gap-y-1">
                        {move || {
                            second_name()
                                .map(|name| {
                                    view! {
                                        <span
                                            class="text-[0.95em] text-ink-soft"
                                            class=("hebrew-latin", second_is_hebrew.get())
                                        >
                                            {name}
                                        </span>
                                    }
                                })
                        }}
                        <span class="tabular-figures text-sm text-ink-soft">
                            {written} " sur " {total} " traduits"
                        </span>
                    </p>
                }
                    .into_any()
            }))
        >
            <PartTableOfContents section />
        </ReadingPage>
    }
}

/// Une partie qui n'existe pas.
///
/// Elle ne dit pas « erreur » : le plan du corpus se remanie, et un lien
/// partagé d'il y a six mois peut nommer une partie qui a changé de nom.
#[component]
fn NotFound() -> impl IntoView {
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
            title=crate::interface::lang::t("Partie introuvable")
            description=crate::interface::lang::t("Cette partie du corpus n'existe pas.")
            path=crate::domain::paths::bible(crate::interface::tree::current_tree())
            no_index=true
        />

        <ReadingPage
            list=true
            fil=vec![crate::interface::tree::bible_breadcrumb()]
            title=crate::interface::lang::t("Cette partie n'existe pas")
        >
            <p class="text-ink-soft text-pretty">
                {crate::interface::lang::t("Le plan du corpus se remanie : une adresse d'hier peut nommer une partie qui a changé de nom. Le sommaire dit celles d'aujourd'hui.")}
            </p>
        </ReadingPage>
    }
}
