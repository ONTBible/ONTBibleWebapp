use leptos::prelude::*;

/// Three doors into the reader, side by side — Lire, Comprendre, Garder.
///
/// The showcase's answer to « what is it for? », in the shape Notion and
/// YouVersion give it (Gloire, 23 December 2026): a few cards, a word each,
/// two or three short sentences. One column on a phone, three from `md`.
#[component]
pub fn FeatureCards(children: Children) -> impl IntoView {
    view! {
        <ul class="m-0 grid list-none gap-5 p-0 md:grid-cols-3">{children()}</ul>
    }
}

/// One card: a word in gold, and what the reader does with it.
#[component]
pub fn FeatureCard(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <li class="rounded-card border border-hairline bg-surface p-6">
            <p class="mb-3 font-heading text-xl text-accent">{title}</p>
            <div class="text-[0.92em] leading-relaxed text-ink">{children()}</div>
        </li>
    }
}
