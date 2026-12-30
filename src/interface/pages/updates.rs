use leptos::prelude::*;

use crate::api::{release_history, ReleaseDto};
use crate::domain::lang::Lang;
use crate::domain::release::{Channel, Platform};
use crate::interface::design::verse::composer;
use crate::interface::design::{Block, Header, ReleaseCard};
use crate::interface::head::Head;
use crate::interface::lang::{current_lang, t, t_with};

/// `/fr/updates` — every version of the app, newest first (#524).
///
/// Two parts, never mixed: what is on the App Store, and what was sent to beta
/// testers. The app's « Nouveautés » screen links here.
#[component]
pub fn Updates() -> impl IntoView {
    let lang = current_lang();
    let column = Lang::ALL
        .iter()
        .position(|candidate| *candidate == lang)
        .and_then(|index| index.checked_sub(1));
    let history = Resource::new_blocking(move || column, release_history);

    view! {
        <Head
            title=t("Les mises à jour de l'application")
            description=t("Les nouveautés de chaque version de l'application, sur l'App Store et chez les bêta-testeurs.")
            path="/fr/updates"
        />
        <Header />
        <Block>
            <h1>{t("Mises à jour")}</h1>
            <p>{t("Les nouveautés de chaque version de l'application, sur l'App Store et chez les bêta-testeurs.")}</p>
            <Suspense fallback=|| ()>
                {move || Suspend::new(async move {
                    let releases = history.await.unwrap_or_default();
                    let (store, beta): (Vec<_>, Vec<_>) = releases
                        .into_iter()
                        .partition(|r| r.channel == Channel::AppStore);
                    let empty = store.is_empty() && beta.is_empty();
                    view! {
                        {empty
                            .then(|| {
                                view! { <p>{t("L'historique des mises à jour arrive bientôt.")}</p> }
                            })}
                        {(!store.is_empty() && !beta.is_empty())
                            .then(|| {
                                view! {
                                    <p class="flex flex-wrap gap-x-6 gap-y-2">
                                        <a class="underline" href="#app-store">
                                            {t("Sur l'App Store")}
                                        </a>
                                        <a class="underline" href="#beta">
                                            {t("Chez les bêta-testeurs")}
                                        </a>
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
    let devices = release
        .platforms
        .iter()
        .map(|platform| match platform {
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
        (Channel::Beta, true) => (Some(t("Sortie depuis sur l'App Store.")), false),
        (Channel::AppStore, _) => (None, false),
    };

    let highlights = release
        .highlights
        .into_iter()
        .map(|h| {
            if h.french {
                (composer(&h.title), composer(&h.text), lang != Lang::French)
            } else {
                (h.title, h.text, false)
            }
        })
        .collect();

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
