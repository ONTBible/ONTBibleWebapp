//! La fiche d'un intraduisible, **par-dessus la lecture**.
//!
//! ## Le geste que l'app ne transforme jamais en navigation
//!
//! Toucher un mot d'or ouvre sa fiche *au-dessus* du chapitre. Le site, lui,
//! changeait d'adresse — et un chapitre fait jusqu'à quarante-six versets.
//!
//! > ==Payer sa curiosité d'une relecture, c'est apprendre à ne plus toucher
//! > les mots d'or.== La promesse de l'or cesse alors d'être tenue, non parce
//! > qu'elle mène nulle part, mais parce qu'elle coûte.
//!
//! ## Une feuille, et non la page de la fiche
//!
//! L'app ne réutilise pas sa page non plus : elle a un `TermSheet` distinct,
//! petit, bâti en `callout` et `caption`. La raison tient en deux points, et
//! le second est celui qui décide.
//!
//! La page porte un `<Head>` — titre, canonique, Open Graph. Une feuille qui
//! le rendrait **changerait le titre de l'onglet** sans que l'adresse bouge :
//! un lien copié à ce moment-là désignerait le passage sous un nom de fiche.
//!
//! Et une feuille n'est pas une page en plus petit : elle répond à *« ce mot,
//! c'est quoi ? »*, pas à *« montre-moi tout ce qu'on sait de ce mot »*. Les
//! occurrences, les formes attestées et la note de balisage restent sur la
//! page, où l'on va quand la réponse courte ne suffit pas.
//!
//! ## Le lien reste un lien
//!
//! Le `href` ne disparaît pas. Le clic est **intercepté**, pas remplacé :
//!
//! * sans JavaScript, le lien navigue — c'est le rendu honnête ;
//! * un clic du milieu, un ⌘-clic, « ouvrir dans un nouvel onglet » font ce
//!   qu'ils ont toujours fait ;
//! * un lecteur d'écran y voit toujours un lien vers une fiche.
//!
//! ==Intercepter un lien le garde ; le remplacer par un bouton le supprime
//! pour tous ceux dont le geste n'est pas un clic gauche.==

use leptos::prelude::*;

use crate::interface::design::sheet::Sheet;

/// Le lemme dont la fiche est ouverte, s'il y en a une.
///
/// Un contexte plutôt qu'un prop : un intraduisible est rendu au fond de
/// `render_one`, une fonction simple appelée récursivement sur l'arbre d'un
/// verset. Lui passer un signal demanderait de le traverser à chaque nœud —
/// et ==un prop qu'on traverse partout est un contexte qui n'ose pas dire son
/// nom.==
#[derive(Clone, Copy)]
pub struct OpenTerm(pub RwSignal<Option<String>>);

/// Ouvrir la fiche d'un lemme, si quelqu'un écoute.
///
/// Rend `false` quand personne n'a fourni le contexte — la page de lecture le
/// fournit, les autres non. L'appelant sait alors qu'il doit laisser le lien
/// naviguer, ce qui est le bon comportement partout ailleurs.
pub fn open_entry(lemma: &str) -> bool {
    match use_context::<OpenTerm>() {
        Some(OpenTerm(open)) => {
            open.set(Some(lemma.to_string()));
            true
        }
        None => false,
    }
}

/// À appeler dans le corps de la page, **avant** tout ce qui rend du corpus.
///
/// ## Pourquoi ce n'est pas la feuille qui fournit
///
/// `provide_context` ne descend qu'aux **enfants** de celui qui l'appelle. Une
/// feuille montée en frère des versets fournirait donc un contexte que les
/// versets ne voient pas — et `open_entry` rendrait `false` sans se
/// plaindre, laissant le lien naviguer.
///
/// ==Un contexte fourni par un frère est un contexte absent, et son absence
/// se lit comme un comportement normal.== C'est la pire forme : le site
/// marcherait exactement comme avant, et l'on chercherait la panne dans la
/// feuille.
///
/// La page fournit donc, et la feuille lit — l'ordre de `provide_preferences`,
/// pour la même raison.
pub fn provide_open_term() {
    provide_context(OpenTerm(RwSignal::new(None::<String>)));
}

/// La feuille elle-même, montée **où l'on veut** dans la page : elle se place
/// en `fixed`, donc sa place dans le document ne décide de rien.
#[component]
pub fn TermSheet() -> impl IntoView {
    // Sans contexte, rien à rendre — et c'est le bon comportement : la page
    // n'a pas appelé `provide_open_term`, donc aucun terme ne peut
    // s'ouvrir, donc la feuille serait un voile qui ne sert à rien.
    let Some(OpenTerm(open)) = use_context::<OpenTerm>() else {
        return ().into_any();
    };

    // `Sheet` est pilotée par un booléen ; la fermer doit oublier le lemme,
    // sinon rouvrir le même mot ne changerait rien et la ressource ne se
    // relancerait pas.
    let visible = RwSignal::new(false);
    Effect::new(move |_| visible.set(open.get().is_some()));
    Effect::new(move |previous: Option<bool>| {
        let now = visible.get();
        if previous == Some(true) && !now {
            open.set(None);
        }
        now
    });

    let entry = Resource::new(
        move || open.get(),
        |lemma| async move {
            match lemma {
                Some(l) => crate::api::entry(l).await,
                None => Ok(None),
            }
        },
    );

    view! {
        <Sheet open=visible title=crate::interface::lang::t("Fiche d'un terme")>
            <Suspense fallback=|| {
                view! { <crate::interface::design::waiting::Loading rows=3 /> }
            }>
                {move || Suspend::new(async move {
                    let f = match entry.await {
                        Ok(Some(f)) => f,
                        Ok(None) => return ().into_any(),
                        Err(_) => {
                            return view! { <crate::interface::design::Unreadable /> }.into_any();
                        }
                    };
                    let e = f.entry;
                    let lemma = e.lemma.clone();
                    let path = crate::domain::paths::entry(
                        crate::interface::tree::current_tree(),
                        &lemma,
                    );
                    view! {
                        <p class="flex items-baseline gap-3">
                            <span class="hebrew-latin text-lg text-accent">{e.title.clone()}</span>
                            <span
                                aria-hidden="true"
                                dir="rtl"
                                lang="he"
                                class="font-hebrew hebrew-interface text-ink-soft"
                            >
                                {e.hebrew.clone()}
                            </span>
                        </p>
                        <p class="mt-2 text-ink">
                            {crate::interface::design::verse::composer(&e.rendering)}
                        </p>
                        {e.fixed
                            .then(|| {
                                view! {
                                    <p class="mt-1 text-sm text-ink-soft">
                                        {crate::interface::lang::t("Vocabulaire fixé — traduit dans le corps du texte")}
                                    </p>
                                }
                            })}
                        <div class="hebrew-interface mt-4 text-sm text-ink-soft">
                            <crate::interface::design::Blocks blocks=e.definition.clone() all_levels=true />
                        </div>
                        // **La page entière reste à un geste.** Une feuille
                        // répond court ; elle ne doit pas faire croire qu'elle
                        // dit tout. Les occurrences, les formes et la note de
                        // balisage sont là-bas.
                        <p class="mt-5 text-sm">
                            <crate::interface::design::Link href=crate::interface::lang::href(&path)>
                                {crate::interface::lang::t("La fiche entière")}
                            </crate::interface::design::Link>
                        </p>
                    }
                        .into_any()
                })}
            </Suspense>
        </Sheet>
    }
    .into_any()
}
