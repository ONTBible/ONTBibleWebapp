use leptos::prelude::*;
use leptos_router::components::A;

/// Le pied de page.
///
/// Il porte la marque, l'entrée du corpus, les deux pages que l'App Store
/// réclamera, le code, et la mention de droit d'auteur.
///
/// L'entrée du corpus y est **depuis la liseuse** : tant que le site avait cinq
/// pages, un plan en pied aurait été une redite de l'en-tête. Avec un corpus,
/// quelqu'un qui arrive au bas d'une page longue doit pouvoir y entrer sans
/// remonter.
///
/// L'année vient de la compilation (`build.rs`) : le pied est rendu par le
/// serveur **et** par le navigateur, donc il ne peut pas lire l'horloge, qui
/// n'existe que d'un côté.
#[component]
pub fn Footer(
    /// Une classe de plus sur l'élément racine — l'habillage, et rien d'autre.
    ///
    /// **Elle ne s'enveloppe pas.** Un `<div>` posé autour de ce composant tue
    /// l'hydratation : Leptos compte des marqueurs, et une enveloppe les fait
    /// tomber ailleurs. Mesuré le 30 septembre 2026, deux fois de suite et à
    /// deux endroits — `navigation_de_la_liseuse.rs:312`, puis `bloc.rs:106`.
    ///
    /// ==Un habillage se pose sur l'élément, jamais autour de lui.==
    #[prop(optional, into)]
    class: Option<&'static str>,
) -> impl IntoView {
    // **Sous la webapp, il n'y a pas de pied du tout.**
    //
    // Il y était depuis octobre, et l'argument tenait : c'était la seule
    // sortie vers l'accueil, « Le pourquoi » et les pages légales. L'auteur a
    // tranché le 10 décembre 2026, et sa demande ne laisse pas de place :
    // *« je veux vraiment une webapp clone de l'app iPadOS »*, et *« je ne
    // veux plus de footer dans /fr/webapp »*.
    //
    // ==Une app n'a pas de pied de page. En garder un, c'était avouer que la
    // webapp est une partie d'un site — ce qu'elle est, et ce qu'elle ne doit
    // plus montrer.==
    //
    // **La sortie n'est pas supprimée, elle est déplacée** : « Vous » porte
    // désormais « Le site », là où l'app range tout ce qui parle d'elle-même.
    // Retirer le pied sans cela aurait refait l'impasse d'octobre — on n'aurait
    // plus pu quitter la webapp autrement qu'en tapant une adresse.
    let under_app = crate::interface::tree::under_tree(crate::domain::reading::Tree::Webapp);

    view! {
        <Show when=move || !under_app.get()>
        <footer class=move || {
            format!(
                // The sound and transition buttons float over the bottom of a
                // phone: the last lines need room above them.
                "{} {} border-t border-hairline px-6 pt-12 pb-[calc(7rem+env(safe-area-inset-bottom))] text-sm text-ink-soft lg:pb-12",
                class.unwrap_or_default(),
                "site-footer",
            )
        }>
            <div class="mx-auto flex max-w-large flex-col items-center gap-8">
                // **La marque mène à l'accueil. Corrigé le 2 octobre 2026**,
                // et l'auteur l'a dit ainsi : *« un manquement que j'ai
                // remarqué depuis le début du site mais j'ai oublié de te le
                // signaler »*.
                //
                // Elle était un `<div>` inerte. C'est la convention la plus
                // ancienne du web — la marque d'un pied ou d'un en-tête ramène
                // chez soi —, et un lecteur l'essaie **avant** de chercher un
                // lien nommé. Qu'elle ne réponde pas ne se lit pas comme une
                // absence : ça se lit comme une page qui ne marche pas.
                //
                // ==Un signe dont l'usage est acquis n'a pas besoin d'être
                // annoncé, mais il a besoin de répondre.== C'est la règle du
                // §5 sur les liens de prose, prise par l'autre bout : là, le
                // trait manquait à un lien ; ici, le lien manque à un signe
                // qu'on prend pour un lien.
                //
                // Le logomark et le nom sont **dans la même ancre** : ce sont
                // deux moitiés du même objet, et deux liens côte à côte vers la
                // même adresse donnent deux arrêts au clavier pour un seul
                // geste.
                //
                // `aria-label` plutôt que le texte seul : il porte « La Bible
                // ONT » en capitales espacées, qu'un lecteur d'écran épelle
                // lettre par lettre, et il ne dit pas où l'on va.
                <A
                    href=crate::interface::lang::href("/fr")
                    attr:aria-label=crate::interface::lang::t("La Bible ONT — l'accueil")
                    attr:class="flex items-center gap-3 no-underline transition-opacity hover:opacity-80"
                >
                    <span class="mountain-sign w-8 text-accent" aria-hidden="true"></span>
                    <span aria-hidden="true" class="uppercase tracking-caps">
                        {crate::interface::lang::t("La Bible ONT")}
                    </span>
                </A>

                // Deux colonnes titrées, et non des rangées qui se coupent où
                // la largeur le décide : sur un téléphone « L'app » restait
                // seule sur sa ligne (31 décembre 2026). Le corpus et ce qui
                // le fait vivre à gauche, le reste du site à droite — le
                // compte n'est pas une façon de lire, et rien ne doit laisser
                // croire qu'il faut s'inscrire.
                <div class="grid w-full max-w-md grid-cols-2 gap-x-6">
                    <nav
                        aria-label=crate::interface::lang::t("Le corpus et l'application")
                        class="flex flex-col items-start"
                    >
                        <p class=HEADING>{crate::interface::lang::t("Le corpus")}</p>
                        <a href=crate::interface::lang::href(&crate::domain::paths::bible(crate::interface::tree::current_tree())) class=ENTRY>{crate::interface::lang::t("Lire")}</a>
                        <a href=crate::interface::lang::href(&crate::domain::paths::lexicon(crate::interface::tree::current_tree())) class=ENTRY>{crate::interface::lang::t("Lexique")}</a>
                        <a href=crate::interface::lang::href(&crate::domain::paths::search(crate::interface::tree::current_tree())) class=ENTRY>{crate::interface::lang::t("Rechercher")}</a>
                        <a href=crate::interface::lang::href("/fr/app") class=ENTRY>{crate::interface::lang::t("L'app")}</a>
                        <a href=crate::interface::lang::href("/fr/updates") class=ENTRY>{crate::interface::lang::t("Mises à jour")}</a>
                    </nav>

                    <nav
                        aria-label=crate::interface::lang::t("Mentions et code source")
                        class="flex flex-col items-start"
                    >
                        <p class=HEADING>{crate::interface::lang::t("Le site")}</p>
                        <a href=crate::interface::lang::href(&crate::domain::paths::account(crate::interface::tree::current_tree())) class=ENTRY>{crate::interface::lang::t("Votre compte")}</a>
                        <a href=crate::interface::lang::href("/fr/accessibility") class=ENTRY>{crate::interface::lang::t("Accessibilité")}</a>
                        <a href=crate::interface::lang::href("/fr/support") class=ENTRY>{crate::interface::lang::t("Assistance")}</a>
                        <a href=crate::interface::lang::href("/fr/privacy") class=ENTRY>{crate::interface::lang::t("Confidentialité")}</a>
                        <a href=crate::interface::lang::href("/fr/terms") class=ENTRY>{crate::interface::lang::t("Conditions")}</a>
                        <a href="https://github.com/ONTBible" rel="noopener" class=ENTRY>
                            "GitHub"
                        </a>
                    </nav>
                </div>

                // The seven languages, each named in itself — the reader who
                // lands on a page in the wrong one has to recognise their own
                // (24 December 2026, at Gloire's request).
                <nav
                    aria-label=crate::interface::lang::t("Langue")
                    class="flex w-full max-w-md flex-wrap justify-center gap-x-5 gap-y-3 border-t border-hairline pt-8"
                >
                    {crate::domain::lang::Lang::ALL
                        .into_iter()
                        .map(|lang| {
                            let location = leptos_router::hooks::use_location();
                            let chosen = lang == crate::interface::lang::current_lang();
                            let target = move || {
                                let mut target = crate::domain::lang::localize(
                                    &location.pathname.get(),
                                    lang,
                                );
                                let query = location.search.get();
                                if !query.is_empty() {
                                    target.push('?');
                                    target.push_str(query.trim_start_matches('?'));
                                }
                                target
                            };
                            view! {
                                <a
                                    href=target
                                    rel="external"
                                    hreflang=lang.tag()
                                    lang=lang.tag()
                                    dir=lang.direction().attribute()
                                    aria-current=chosen.then_some("page")
                                    class=if chosen { "text-ink no-underline" } else { LINK }
                                >
                                    {lang.endonym()}
                                </a>
                            }
                        })
                        .collect_view()}
                </nav>

                <div class="flex flex-col items-center gap-2 text-center text-xs">
                    <p>"© " {env!("ANNEE_DE_COMPILATION")} " Gloire Bikouta"</p>
                    <p>
                        {crate::interface::lang::t("Le corpus et le code sont ")}
                        <a
                            href="https://github.com/ONTBible/ONTBibleTranslation"
                            rel="noopener"
                            class="underline"
                        >
                            {crate::interface::lang::t("publics")}
                        </a>
                        {crate::interface::lang::t(". La traduction est en cours.")}
                    </p>
                </div>
            </div>
        </footer>
        </Show>
    }
}

const HEADING: &str = "mb-2 uppercase tracking-caps text-accent";

/// A link of a column: its own line, tall enough for a thumb.
const ENTRY: &str = "py-2 text-ink no-underline hover:underline hover:underline-offset-4";

const LINK: &str = "no-underline transition-colors hover:text-ink hover:underline \
                    hover:underline-offset-4";
