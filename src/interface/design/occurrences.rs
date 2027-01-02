use leptos::prelude::*;

use crate::api::SearchHitDto;
use crate::interface::design::passage_row::{one_per_verse, PassageRow};

/// Où un terme paraît dans le corpus.
///
/// C'est la moitié qui manque à une définition. Une fiche qui explique ce que
/// *neshamah* porte, sans montrer les endroits où le mot est employé, demande
/// au lecteur de la croire sur parole — alors que le corpus est là, à un clic,
/// et que c'est lui qui prouve.
///
/// L'extrait vient du pipeline, coupé par lui : il porte le mot dans sa phrase.
/// Les rangées sont celles de la recherche.
#[component]
pub fn Occurrences(occurrences: Vec<SearchHitDto>) -> impl IntoView {
    let total = occurrences.len();

    view! {
        <section class="mt-16">
            <h2 class="mb-2 flex items-center gap-4 text-ink-strong">
                <span class="massif w-7 shrink-0 text-accent"></span>
                {crate::interface::lang::t("Dans le corpus")}
            </h2>
            <p class="mb-8 text-sm text-ink-soft">
                {if total > 1 {
                    format!("{total} occurrences")
                } else {
                    format!("{total} occurrence")
                }}
            </p>

            <ul class="m-0 list-none p-0">
                {one_per_verse(occurrences)
                    .into_iter()
                    .map(|hit| view! { <PassageRow hit /> })
                    .collect_view()}
            </ul>
        </section>
    }
}
