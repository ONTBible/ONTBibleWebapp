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
        <ul class="m-0 grid list-none grid-cols-[minmax(0,1fr)] gap-5 p-0 md:grid-cols-[max-content_minmax(0,1fr)]">{children()}</ul>
    }
}

/// One card: a word in gold, and what the reader does with it.
///
/// From `md`, the word sits in a column on the left. Its baseline lines up
/// with the text's first line.
///
/// The column is shared by the three cards through `subgrid`, and sized by
/// the widest word (`max-content`). A fixed 9rem was too narrow for
/// « Comprendre », which ran into its text (23 December 2026).
#[component]
pub fn FeatureCard(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <li class="grid items-baseline gap-x-8 gap-y-3 rounded-card border border-hairline bg-surface px-7 py-7 md:col-span-2 md:grid-cols-subgrid">
            <p class="m-0 font-heading text-xl text-accent">{crate::interface::lang::t(title)}</p>
            <div class="leading-relaxed text-ink">{children()}</div>
        </li>
    }
}
