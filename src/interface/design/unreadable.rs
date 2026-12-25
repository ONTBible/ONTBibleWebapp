//! The text is there, and could not be read this time.
//!
//! The text of a unit or of a lexicon entry is fetched when a page asks for it
//! (`infrastructure::shelves`), so it can fail to come — which « ce passage n'est
//! pas encore là » would turn into a lie, and a search engine into a page to
//! forget. The answer is 503: *not now*, where 404 says *never*.

use leptos::prelude::*;

use crate::interface::lang::t;

/// The sentence alone, where the page around it still stands.
#[component]
pub fn Unreadable() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::SERVICE_UNAVAILABLE);
    }

    view! {
        <p class="text-ink-soft text-pretty">
            {t("Quelque chose s'est mal passé de notre côté. Réessayez.")}
        </p>
    }
}

/// The whole page, when the text was all it had to show.
#[component]
pub fn UnreadablePage(
    /// Where the reader was going — the breadcrumb of the page that failed.
    fil: Vec<(String, String)>,
) -> impl IntoView {
    view! {
        <crate::interface::head::Head
            title=t("Le texte ne répond pas")
            description=t("Quelque chose s'est mal passé de notre côté. Réessayez.")
            path=crate::domain::paths::bible(crate::interface::tree::current_tree())
            no_index=true
        />
        <super::ReadingPage fil title=t("Le texte ne répond pas")>
            <Unreadable />
        </super::ReadingPage>
    }
}
