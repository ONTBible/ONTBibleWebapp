use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::domain::lang::{localize, Lang};
use crate::interface::design::{Group, SectionFooter, SectionHeader};
use crate::interface::lang::{current_lang, t};

/// The seven languages, each a link to **this same page** in that language.
///
/// The app has no such menu: it follows the device. A website cannot — the
/// browser's language says what the reader's system speaks, not what they want
/// to read this page in, and a shared link must open in the language it names.
/// So the prefix decides, and this menu changes it.
///
/// ## A plain `<a rel="external">`, on purpose
///
/// The router would swap the page and leave the chrome — tabs, header, the
/// « aA » sheet — in the language it was drawn in: the interface reads the
/// language once per render, not as a signal. A full load redraws everything
/// in the new language. It is one load, at a moment the reader chose.
///
/// The links do not go through `lang::href`, which would bring them back to
/// the current language: here the prefix is the point.
///
/// Each name is written in its own language and tagged `lang`, so a screen
/// reader says « 日本語 » in Japanese rather than spelling it in French.
#[component]
pub fn LanguageMenu() -> impl IntoView {
    let location = use_location();
    let here = location.pathname.get_untracked();
    let query = location.search.get_untracked();
    let current = current_lang();

    view! {
        <SectionHeader subdued=true>{t("Langue")}</SectionHeader>
        <Group>
            {Lang::ALL
                .into_iter()
                .map(|lang| {
                    let mut target = localize(&here, lang);
                    if !query.is_empty() {
                        target.push('?');
                        target.push_str(query.trim_start_matches('?'));
                    }
                    let chosen = lang == current;
                    view! {
                        <li class="hover-lift ps-4">
                            <a
                                href=target
                                rel="external"
                                hreflang=lang.tag()
                                lang=lang.tag()
                                dir=lang.direction().attribute()
                                aria-current=chosen.then_some("page")
                                class="pressed--row flex items-center gap-3 text-ink no-underline"
                            >
                                <div class="hairline flex flex-1 items-center gap-3 border-b border-hairline/50 py-2.5 pe-4">
                                    <div class="row-title min-w-0 flex-1 truncate font-heading text-[1.02em] font-semibold leading-tight">
                                        {lang.endonym()}
                                    </div>
                                    {chosen
                                        .then(|| {
                                            view! {
                                                <span aria-hidden="true" class="shrink-0 text-accent">
                                                    "✓"
                                                </span>
                                            }
                                        })}
                                </div>
                            </a>
                        </li>
                    }
                })
                .collect_view()}
        </Group>
        <SectionFooter>
            {t("Le texte de la traduction reste en français : il n'existe pas encore dans une autre langue.")}
        </SectionFooter>
    }
}
