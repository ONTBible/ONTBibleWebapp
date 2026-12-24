use leptos::prelude::*;

use crate::interface::design::{Block, Header};

/// Le gabarit des pages légales.
///
/// Confidentialité et conditions ont la même forme et n'ont pas à la reposer
/// chacune : un titre, une date de mise à jour, puis du texte suivi. La date
/// est en évidence parce que c'est elle qui donne sa valeur au document — une
/// politique sans date ne dit pas ce qui s'applique.
///
/// Les styles du texte suivi sont posés ici, sur les descendants : une page
/// légale est écrite en balises ordinaires — `h2`, `p`, `ul` — et il serait
/// absurde d'exiger un composant pour chaque paragraphe d'un texte juridique.
#[component]
pub fn LegalPage(
    #[prop(into)] title: String,
    /// La date de dernière mise à jour, écrite en toutes lettres.
    #[prop(into)]
    last_updated: String,
    children: Children,
) -> impl IntoView {
    view! {
        <Header />
        <Block>
            <a
                href=crate::interface::lang::href("/fr")
                class="text-sm uppercase tracking-caps text-ink-soft no-underline hover:text-ink"
            >
                "← Retour"
            </a>

            <h1 class="mt-6">{title}</h1>
            <p class="mb-12 text-sm italic text-ink-soft">
                "Dernière mise à jour : " {last_updated}
            </p>

            <div class="[&_a]:text-accent [&_li]:mb-2 [&_ul]:mb-6 [&_ul]:list-disc [&_ul]:ps-6">
                {children()}
            </div>
        </Block>
    }
}
