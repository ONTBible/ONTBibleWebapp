use leptos::prelude::*;

/// Three doors into the reader, one per row — Lire, Comprendre, Garder.
///
/// The showcase's answer to « what is it for? », in the shape Notion and
/// YouVersion give it (Gloire, 23 December 2026): a few cards, a word each,
/// two or three short sentences.
///
/// Rows, not three columns: side by side, each card was ~305 px wide and its
/// text wrapped every 22 characters. Gloire found them too narrow and pointed
/// at the comparison cards below. A row is as wide as the ONT card, so the text
/// gets a real line length.
#[component]
pub fn FeatureCards(children: Children) -> impl IntoView {
    view! {
        <ul class="m-0 grid list-none gap-5 p-0">{children()}</ul>
    }
}

/// One card: a word in gold, and what the reader does with it.
///
/// From `md`, the word sits in a fixed column on the left. Its baseline
/// lines up with the text's first line, so the three words form a column
/// of their own.
#[component]
pub fn FeatureCard(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <li class="grid items-baseline gap-x-8 gap-y-3 rounded-card border border-hairline bg-surface px-7 py-7 md:grid-cols-[9rem_minmax(0,1fr)]">
            <p class="m-0 font-heading text-xl text-accent">{title}</p>
            <div class="leading-relaxed text-ink">{children()}</div>
        </li>
    }
}
