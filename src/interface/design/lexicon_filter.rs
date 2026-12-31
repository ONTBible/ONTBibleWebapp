//! What the lexicon shows: a pill that says the choice, a sheet to change it.
//!
//! ## Folded, like the app's (`ONTSegments` with a second group)
//!
//! Six kinds and four languages do not fit on a row. A row that scrolls cuts a
//! word at the edge and hides the rest without a sign. Folded, the filter shows
//! the whole choice — « Verbes · Grec » — and the sheet gives each one a line.
//!
//! The sheet stays open after a choice, so that a reader composes both.

use leptos::prelude::*;

use crate::domain::lexicon::{LanguageChoice, LexiconQuery, Scope, SourceLanguage, Start};
use crate::interface::design::sheet::Sheet;
use crate::interface::design::{Group, SectionHeader};
use crate::interface::lang::t;

fn scope_label(scope: Scope) -> &'static str {
    match scope {
        Scope::All => t("Tout"),
        Scope::Untranslatable => t("Intraduisibles"),
        Scope::Fixed => t("Vocabulaire fixé"),
        Scope::Shemot => t("Shemot"),
        Scope::Verbs => t("Verbes"),
        Scope::Words => t("Mots"),
    }
}

fn language_label(choice: LanguageChoice) -> &'static str {
    match choice {
        LanguageChoice::Any => t("Toutes"),
        LanguageChoice::Only(SourceLanguage::Hebrew) => t("Hébreu"),
        LanguageChoice::Only(SourceLanguage::Aramaic) => t("Araméen"),
        LanguageChoice::Only(SourceLanguage::Greek) => t("Grec"),
        LanguageChoice::Only(SourceLanguage::Slavonic) => t("Slavon"),
    }
}

/// Both choices in one line; « Toutes » is the absence of one, and unsaid.
fn chosen_label(query: &LexiconQuery) -> String {
    match query.language {
        LanguageChoice::Any => scope_label(query.scope).to_string(),
        language => format!(
            "{} · {}",
            scope_label(query.scope),
            language_label(language)
        ),
    }
}

#[component]
pub fn LexiconFilter(
    query: RwSignal<LexiconQuery>,
    /// Once the sheet has left the history: the address may be written again.
    #[prop(into)]
    on_closed: Callback<()>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let choose_scope = move |scope| {
        query.update(|query| {
            query.scope = scope;
            query.start = Start::default();
        });
    };
    let choose_language = move |language| {
        query.update(|query| {
            query.language = language;
            query.start = Start::default();
        });
    };

    view! {
        <button
            type="button"
            aria-haspopup="dialog"
            class="pressed mb-6 flex max-w-full items-center gap-2 rounded-[1.375rem] bg-brand-ink px-4 py-2 text-start font-heading text-[length:var(--ont-ui-subheadline-size)] font-semibold leading-tight text-on-brand focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            on:click=move |_| open.set(true)
        >
            <span class="sr-only">{t("Filtre")} " : "</span>
            <span>{move || query.with(chosen_label)}</span>
            <svg
                aria-hidden="true"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2.6"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="size-[1em] shrink-0"
            >
                <path d="m8 9 4-4 4 4M8 15l4 4 4-4" />
            </svg>
        </button>

        <Sheet open title=t("Filtre") on_closed>
            <p class="m-0 mb-4 pe-6 font-heading text-lg font-semibold text-ink-strong">
                {t("Filtre")}
            </p>
            // The sheet keeps its right edge clear for the cross: only the title
            // needs that.
            <div class="-me-9">
            <Group>
                {Scope::ALL
                    .into_iter()
                    .map(|scope| {
                        view! {
                            <Choice
                                label=scope_label(scope)
                                chosen=Signal::derive(move || query.with(|q| q.scope == scope))
                                on_choose=move |_| choose_scope(scope)
                            />
                        }
                    })
                    .collect_view()}
            </Group>
            <SectionHeader subdued=true>{t("Langue")}</SectionHeader>
            <Group>
                {LanguageChoice::ALL
                    .into_iter()
                    .map(|language| {
                        view! {
                            <Choice
                                label=language_label(language)
                                chosen=Signal::derive(move || {
                                    query.with(|q| q.language == language)
                                })
                                on_choose=move |_| choose_language(language)
                            />
                        }
                    })
                    .collect_view()}
            </Group>
            </div>
        </Sheet>
    }
}

/// One choice on its own line, ticked when it holds.
#[component]
fn Choice(
    label: &'static str,
    chosen: Signal<bool>,
    #[prop(into)] on_choose: Callback<()>,
) -> impl IntoView {
    view! {
        <li class="hover-lift ps-4">
            <button
                type="button"
                aria-pressed=move || chosen.get().to_string()
                class="pressed--row flex w-full items-center text-start text-ink focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                on:click=move |_| on_choose.run(())
            >
                <span class="hairline flex flex-1 items-center justify-between gap-3 border-b border-hairline/50 py-2.5 pe-4">
                    <span
                        class="min-w-0 hyphens-auto leading-snug"
                        class=("font-semibold", move || chosen.get())
                    >
                        {label}
                    </span>
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2.8"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        class="size-[1.05em] shrink-0 text-brand-ink"
                        class=("invisible", move || !chosen.get())
                    >
                        <path d="m5 12.5 4.5 4.5L19 7.5" />
                    </svg>
                </span>
            </button>
        </li>
    }
}
