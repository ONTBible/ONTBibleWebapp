use leptos::prelude::*;

use crate::domain::lang::{Direction, Lang};
use crate::interface::design::{Block, Header};
use crate::interface::lang::{current_lang, t};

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
    /// The date of the last update — year, month, day. Each language writes
    /// it its own way.
    updated: (u16, u8, u8),
    children: Children,
) -> impl IntoView {
    let lang = current_lang();
    let rtl = lang.direction() == Direction::Rtl;
    view! {
        <Header />
        <Block>
            <a
                href=crate::interface::lang::href("/fr")
                class="text-sm uppercase tracking-caps text-ink-soft no-underline hover:text-ink"
            >
                {if rtl { "→ " } else { "← " }}
                {t("Retour")}
            </a>

            <h1 class="mt-6">{title}</h1>
            <p class="mb-12 text-sm italic text-ink-soft">
                {t("Dernière mise à jour :")}
                " "
                {lang.long_date(updated.0, updated.1, updated.2)}
            </p>
            // A translated policy is read; the French one is what binds.
            {(lang != Lang::French)
                .then(|| {
                    view! {
                        <p class="-mt-8 mb-12 text-sm text-ink-soft">
                            {t("Cette traduction est donnée pour vous aider à lire. Seule la version française fait foi.")}
                        </p>
                    }
                })}

            <div class="[&_a]:text-accent [&_li]:mb-2 [&_ul]:mb-6 [&_ul]:list-disc [&_ul]:ps-6">
                {children()}
            </div>
        </Block>
    }
}
