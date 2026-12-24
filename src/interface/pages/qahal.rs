use leptos::prelude::*;

use crate::api::verse_of_the_day;
use crate::interface::design::{provide_preferences, DailyCard, ReadingPage};
use crate::interface::head::Head;

/// `/fr/qahal` — l'assemblée.
///
/// ## Le nom dit la symétrie
///
/// *Qahal* (קָהָל), l'assemblée. Le commentaire de l'app la pose d'un trait, et
/// c'est elle qui justifie l'onglet : la **Kenesset** est le rassemblement des
/// *textes*, le **Qahal** celui des *lecteurs*.
///
/// ## Ce qu'il porte, et ce qu'il refuse de porter
///
/// Le verset du jour, et l'annonce de ce qui vient. Rien d'autre, et c'est une
/// décision de l'app qu'on reprend sans la discuter : *« tout ce qui suppose
/// d'autres lecteurs est annoncé sans être simulé — un faux fil d'activité
/// donnerait une idée fausse de ce qui existe »*.
///
/// C'est la règle du badge App Store, rejouée : une bannière n'a que deux
/// états justes, et « allumée vers rien » n'en est pas un.
///
/// ## Pourquoi cet onglet peut exister ici et pas Chuqqot
///
/// Parce qu'il a quelque chose à montrer **aujourd'hui**. Le verset du jour
/// est déjà porté par le site, et la même fonction de la date que l'app : le
/// lecteur qui l'a vu sur son téléphone ce matin retrouve le même ici.
///
/// Les **chuqqot**, non : quatorze sont écrites et retenues dans les
/// brouillons du vault jusqu'à ce que l'auteur les valide — un énoncé
/// permanent ne voyage pas « en attente de validation ». Rien n'atteint donc
/// les liseuses aujourd'hui, et un onglet Chuqqot serait exactement la chose
/// qu'on refuse au paragraphe précédent.
///
/// ## La carte garde sa mesure
///
/// L'app le dit, et c'est le même piège que la double mesure : *« la colonne
/// de la page fait 850 ; y étaler la carte du verset la transformait en bande,
/// et le verset ne tenait plus que sur deux lignes traversant l'écran »*. La
/// page est donc en registre de liste, et la carte se borne elle-même.
#[component]
pub fn Qahal() -> impl IntoView {
    // La carte du verset rend du corpus, donc des niveaux.
    let _preferences = provide_preferences();

    let verse = Resource::new_blocking(|| (), |_| async { verse_of_the_day().await });

    view! {
        <Head
            title=crate::interface::lang::t("Qahal — l'assemblée des lecteurs")
            description=crate::interface::lang::t("Le verset du jour de La Bible ONT, et ce que l'assemblée des lecteurs portera.")
            path=crate::domain::paths::qahal(crate::interface::tree::current_tree())
        />

        <ReadingPage list=true title=crate::interface::lang::t("Qahal")>
            <div class="mx-auto max-w-measure">
                <Suspense fallback=|| ()>
                    {move || Suspend::new(async move {
                        match verse.await {
                            Ok(Some(v)) => view! { <DailyCard verse=v /> }.into_any(),
                            _ => ().into_any(),
                        }
                    })}
                </Suspense>

                <Upcoming />
            </div>
        </ReadingPage>
    }
}

/// Ce que le Qahal portera — annoncé, jamais simulé.
#[component]
fn Upcoming() -> impl IntoView {
    // Les trois de l'app, avec ses libellés : un lecteur qui passe du téléphone
    // au site doit retrouver les mêmes mots pour les mêmes choses.
    // Les trois de l'app, avec ses libellés **et ses symboles** : un lecteur
    // qui passe du téléphone au site doit retrouver les mêmes mots pour les
    // mêmes choses, et les mêmes signes.
    let entries = [
        (
            "retenu",
            crate::interface::lang::t_key("Ce que le Qahal a retenu"),
            crate::interface::lang::t_key("les versets les plus repris"),
        ),
        (
            "echanges",
            crate::interface::lang::t_key("Échanges"),
            crate::interface::lang::t_key("commenter un passage"),
        ),
        (
            "feuillets",
            crate::interface::lang::t_key("Parcours"),
            crate::interface::lang::t_key("lire le corpus à plusieurs"),
        ),
    ];

    view! {
        <section class="mt-8 rounded-block bg-ink/[0.04] px-5 py-5">
            // **Une carte discrète**, pas une liste nue : `QuietBlock` chez
            // l'app. Ce qui est annoncé doit se lire comme un bloc à part de
            // ce qui existe, sinon on le touche.
            <h2 class="m-0 mb-4 text-[0.78em] uppercase tracking-[0.08em] text-ink-soft">
                {crate::interface::lang::t("À venir")}
            </h2>
            <ul class="m-0 flex list-none flex-col gap-4 p-0">
                {entries
                    .into_iter()
                    .map(|(symbol, title, note)| {
                        view! {
                            <li class="flex gap-3">
                                // **Un signe par entrée**, comme l'app — et en
                                // accent : ce sont les trois seuls objets de
                                // cet écran qui n'existent pas encore, et
                                // l'or dit qu'ils sont promis.
                                //
                                // Ils étaient trois points identiques, au motif
                                // que « trois signes différents feraient croire
                                // à trois destinations ». C'était mal viser :
                                // ce qui ferait croire à une destination est le
                                // **chevron**, qu'aucune ne porte.
                                <span
                                    aria-hidden="true"
                                    class="mt-0.5 shrink-0 text-accent"
                                >
                                    <svg viewBox="0 0 256 256" fill="currentColor" class="size-5">
                                        <path d=crate::interface::design::symbols::trace(symbol, false) />
                                    </svg>
                                </span>
                                <span>
                                    <span class="block text-ink-soft">{crate::interface::lang::t(title)}</span>
                                    <span class="block text-sm text-ink-soft/70">{crate::interface::lang::t(note)}</span>
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            // **La phrase de l'app dit « hors ligne », et ce serait faux
            // ici.** Le site n'a délibérément pas de *service worker* (§8
            // quinquies) : la lecture demande le réseau. Ce qu'elle ne demande
            // pas, c'est un compte — et c'est ce qui se dit à sa place, parce
            // que c'est la même promesse.
            <p class="short-note mt-5 mb-0 text-sm text-ink-soft/70">
                {crate::interface::lang::t("Ces fonctions demandent un serveur. La lecture, elle, ne demande aucun compte.")}
            </p>
        </section>
    }
}
