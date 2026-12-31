use leptos::prelude::*;

use crate::api::{corpus_history, release_history, CorpusUpdateDto, HighlightDto, ReleaseDto};
use crate::domain::lang::Lang;
use crate::domain::release::{Channel, Platform};
use crate::interface::design::verse::composer;
use crate::interface::design::{Block, Header, ReleaseCard};
use crate::interface::head::Head;
use crate::interface::lang::{current_lang, t, t_with};

/// `/fr/updates` — what changed, newest first (#524, #527).
///
/// Three parts, never mixed: the app on the App Store, the public corpus, and
/// what was sent to beta testers. The app's « Nouveautés » screen links here.
#[component]
pub fn Updates() -> impl IntoView {
    let lang = current_lang();
    let column = Lang::ALL
        .iter()
        .position(|candidate| *candidate == lang)
        .and_then(|index| index.checked_sub(1));
    let history = Resource::new_blocking(move || column, release_history);
    let corpus = Resource::new_blocking(move || column, corpus_history);

    view! {
        <Head
            title=t("Les mises à jour de l'application et du texte")
            description=t("Ce qui change dans l'application et dans le texte : sur l'App Store, dans le corpus public et chez les bêta-testeurs.")
            path="/fr/updates"
        />
        <Header />
        <Block>
            <h1>{t("Mises à jour")}</h1>
            <p>{t("Ce qui change dans l'application et dans le texte : sur l'App Store, dans le corpus public et chez les bêta-testeurs.")}</p>
            <Suspense fallback=|| ()>
                {move || Suspend::new(async move {
                    let releases = history.await.unwrap_or_default();
                    let days = corpus.await.unwrap_or_default();
                    let (store, beta): (Vec<_>, Vec<_>) = releases
                        .into_iter()
                        .partition(|r| r.channel == Channel::AppStore);
                    let empty = store.is_empty() && beta.is_empty() && days.is_empty();
                    let jumps: Vec<(&str, &str)> = [
                        (!store.is_empty()).then(|| ("#app-store", t("Sur l'App Store"))),
                        (!days.is_empty()).then(|| ("#corpus", t("Le texte et le lexique"))),
                        (!beta.is_empty()).then(|| ("#beta", t("Chez les bêta-testeurs"))),
                    ]
                    .into_iter()
                    .flatten()
                    .collect();
                    view! {
                        {empty
                            .then(|| {
                                view! { <p>{t("L'historique des mises à jour arrive bientôt.")}</p> }
                            })}
                        {(jumps.len() > 1)
                            .then(|| {
                                view! {
                                    <p class="flex flex-wrap gap-x-6 gap-y-2">
                                        {jumps
                                            .into_iter()
                                            .map(|(href, label)| {
                                                view! {
                                                    <a class="underline" href=href>
                                                        {label}
                                                    </a>
                                                }
                                            })
                                            .collect_view()}
                                    </p>
                                }
                            })}
                        {part(
                            "app-store",
                            t("Sur l'App Store"),
                            t("Les versions que tout le monde peut installer."),
                            store,
                            lang,
                        )}
                        {corpus_part(days, lang)}
                        {part(
                            "beta",
                            t("Chez les bêta-testeurs"),
                            t("Les envois aux personnes qui essaient l'application avant sa sortie."),
                            beta,
                            lang,
                        )}
                    }
                })}
            </Suspense>
        </Block>
    }
}

/// One channel's versions, under its own title. Nothing at all when it is empty.
fn part(
    anchor: &'static str,
    title: &'static str,
    introduction: &'static str,
    releases: Vec<ReleaseDto>,
    lang: Lang,
) -> Option<impl IntoView> {
    (!releases.is_empty()).then(|| {
        view! {
            <div id=anchor class="mt-16">
                <h2>{title}</h2>
                <p>{introduction}</p>
                {releases.into_iter().map(|release| card(release, lang)).collect_view()}
            </div>
        }
    })
}

fn card(release: ReleaseDto, lang: Lang) -> impl IntoView {
    let devices = release.platforms.iter().map(|platform| match platform {
        Platform::Ios => t("iPhone et iPad"),
        Platform::Macos => "Mac",
    });
    let details = release
        .date
        .map(|(year, month, day)| lang.long_date(year, month, day))
        .into_iter()
        .chain(devices.map(str::to_string))
        .collect::<Vec<_>>()
        .join(" · ");

    let (status, waiting) = match (release.channel, release.released) {
        (Channel::Beta, false) => (Some(t("En test : pas encore sur l'App Store.")), true),
        (Channel::Beta, true) if release.mac_pending => (
            Some(t("Sortie depuis sur iPhone et iPad. Sur Mac, pas encore.")),
            false,
        ),
        (Channel::Beta, true) => (Some(t("Sortie depuis sur l'App Store.")), false),
        (Channel::AppStore, _) => (None, false),
    };

    let highlights = composed(release.highlights, lang);

    view! {
        <ReleaseCard
            heading=t_with("Version {0}", std::slice::from_ref(&release.version))
            details=details
            status=status
            waiting=waiting
            highlights=highlights
        />
    }
}

/// The days the public corpus changed. Nothing at all when the list is empty.
fn corpus_part(days: Vec<CorpusUpdateDto>, lang: Lang) -> Option<impl IntoView> {
    (!days.is_empty()).then(|| {
        view! {
            <div id="corpus" class="mt-16">
                <h2>{t("Le texte et le lexique")}</h2>
                <p>{t("Ce qui a changé dans le corpus public : livres parus, texte corrigé, fiches du lexique.")}</p>
                <p class="text-sm text-ink-soft">
                    {t("Avant le 13 août 2026, ces textes étaient dans le corpus, pas encore sur le site.")}
                </p>
                {days
                    .into_iter()
                    .map(|day| {
                        let (year, month, date) = day.date;
                        view! {
                            <ReleaseCard
                                heading=lang.long_date(year, month, date)
                                details=String::new()
                                status=None
                                waiting=false
                                highlights=composed(day.highlights, lang)
                            />
                        }
                    })
                    .collect_view()}
            </div>
        }
    })
}

/// French text gets its spacing.
fn composed(highlights: Vec<HighlightDto>, lang: Lang) -> Vec<(String, String)> {
    highlights
        .into_iter()
        .map(|h| {
            if lang == Lang::French {
                (composer(&h.title), composer(&h.text))
            } else {
                (h.title, h.text)
            }
        })
        .collect()
}
