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
//! La page porte un `<Tete>` — titre, canonique, Open Graph. Une feuille qui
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

use crate::interface::design::feuille::Feuille;

/// Le lemme dont la fiche est ouverte, s'il y en a une.
///
/// Un contexte plutôt qu'un prop : un intraduisible est rendu au fond de
/// `rendre_un`, une fonction simple appelée récursivement sur l'arbre d'un
/// verset. Lui passer un signal demanderait de le traverser à chaque nœud —
/// et ==un prop qu'on traverse partout est un contexte qui n'ose pas dire son
/// nom.==
#[derive(Clone, Copy)]
pub struct TermeOuvert(pub RwSignal<Option<String>>);

/// Ouvrir la fiche d'un lemme, si quelqu'un écoute.
///
/// Rend `false` quand personne n'a fourni le contexte — la page de lecture le
/// fournit, les autres non. L'appelant sait alors qu'il doit laisser le lien
/// naviguer, ce qui est le bon comportement partout ailleurs.
pub fn ouvrir_la_fiche(lemme: &str) -> bool {
    match use_context::<TermeOuvert>() {
        Some(TermeOuvert(ouvert)) => {
            ouvert.set(Some(lemme.to_string()));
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
/// versets ne voient pas — et `ouvrir_la_fiche` rendrait `false` sans se
/// plaindre, laissant le lien naviguer.
///
/// ==Un contexte fourni par un frère est un contexte absent, et son absence
/// se lit comme un comportement normal.== C'est la pire forme : le site
/// marcherait exactement comme avant, et l'on chercherait la panne dans la
/// feuille.
///
/// La page fournit donc, et la feuille lit — l'ordre de `fournir_preferences`,
/// pour la même raison.
pub fn fournir_le_terme_ouvert() {
    provide_context(TermeOuvert(RwSignal::new(None::<String>)));
}

/// La feuille elle-même, montée **où l'on veut** dans la page : elle se place
/// en `fixed`, donc sa place dans le document ne décide de rien.
#[component]
pub fn FeuilleDuTerme() -> impl IntoView {
    // Sans contexte, rien à rendre — et c'est le bon comportement : la page
    // n'a pas appelé `fournir_le_terme_ouvert`, donc aucun terme ne peut
    // s'ouvrir, donc la feuille serait un voile qui ne sert à rien.
    let Some(TermeOuvert(ouvert)) = use_context::<TermeOuvert>() else {
        return ().into_any();
    };

    // `Feuille` est pilotée par un booléen ; la fermer doit oublier le lemme,
    // sinon rouvrir le même mot ne changerait rien et la ressource ne se
    // relancerait pas.
    let visible = RwSignal::new(false);
    Effect::new(move |_| visible.set(ouvert.get().is_some()));
    Effect::new(move |precedent: Option<bool>| {
        let maintenant = visible.get();
        if precedent == Some(true) && !maintenant {
            ouvert.set(None);
        }
        maintenant
    });

    let entree = Resource::new(
        move || ouvert.get(),
        |lemme| async move {
            match lemme {
                Some(l) => crate::api::fiche(l).await.ok().flatten(),
                None => None,
            }
        },
    );

    view! {
        <Feuille ouverte=visible titre="Fiche d'un terme">
            <Suspense fallback=|| {
                view! { <crate::interface::design::attente::Attente lignes=3 /> }
            }>
                {move || Suspend::new(async move {
                    let Some(f) = entree.await else {
                        return ().into_any();
                    };
                    let e = f.entree;
                    let lemme = e.lemme.clone();
                    let chemin = crate::domaine::chemins::fiche(
                        crate::interface::arbre::arbre_maintenant(),
                        &lemme,
                    );
                    view! {
                        <p class="flex items-baseline gap-3">
                            <span class="font-titre text-lg text-accent">{e.titre.clone()}</span>
                            <span
                                aria-hidden="true"
                                dir="rtl"
                                lang="he"
                                class="font-hebreu text-encre-douce"
                            >
                                {e.hebreu.clone()}
                            </span>
                        </p>
                        <p class="mt-2 text-encre">
                            {crate::interface::design::verset::composer(&e.rendu)}
                        </p>
                        <div class="mt-4 text-sm text-encre-douce">
                            <crate::interface::design::Blocs blocs=e.definition.clone() />
                        </div>
                        // **La page entière reste à un geste.** Une feuille
                        // répond court ; elle ne doit pas faire croire qu'elle
                        // dit tout. Les occurrences, les formes et la note de
                        // balisage sont là-bas.
                        <p class="mt-5 text-sm">
                            <crate::interface::design::Lien href=chemin>
                                "La fiche entière"
                            </crate::interface::design::Lien>
                        </p>
                    }
                        .into_any()
                })}
            </Suspense>
        </Feuille>
    }
    .into_any()
}
