use leptos::prelude::*;

/// One version, or one day of the corpus, in the update history.
///
/// The channel is said in words, never by colour alone: the reader this site is
/// made for must not have to tell two shades apart to know whether a version is
/// out.
#[component]
pub fn ReleaseCard(
    /// « Version 1.1.0 », or a date.
    #[prop(into)]
    heading: String,
    /// The date and the devices; empty, the line is left out.
    #[prop(into)]
    details: String,
    /// What the version's standing says, if anything.
    status: Option<&'static str>,
    /// A version still in testing: its status is framed and reads first.
    waiting: bool,
    /// Title, text, and whether they are still in French.
    highlights: Vec<(String, String, bool)>,
) -> impl IntoView {
    view! {
        <article class="mt-10 border-t border-hairline/50 pt-6">
            <h3 class="mb-1">{heading}</h3>
            {(!details.is_empty())
                .then(|| view! { <p class="mb-4 text-sm text-ink-soft">{details}</p> })}
            {status
                .map(|status| {
                    view! {
                        <p class=if waiting {
                            "mb-4 inline-block rounded-md border border-accent px-3 py-1 text-sm font-semibold text-accent"
                        } else {
                            "mb-4 text-sm text-ink-soft"
                        }>{status}</p>
                    }
                })}
            <ul class="list-none ps-0">
                {highlights
                    .into_iter()
                    .map(|(title, text, french)| {
                        view! {
                            <li class="mb-5" lang=french.then_some("fr") dir=french.then_some("ltr")>
                                <span class="block font-semibold text-ink-strong">{title}</span>
                                <span class="block">{text}</span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </article>
    }
}
