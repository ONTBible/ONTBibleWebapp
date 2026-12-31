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
use crate::interface::design::{origin_label, OriginalScript};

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

/// Le clic qui ouvre la fiche **par-dessus** la lecture, quand quelqu'un
/// écoute — et qui laisse le lien naviguer sinon.
///
/// ## Trois gestes qu'il ne faut surtout pas prendre
///
/// `preventDefault` est appelé **en dernier**, et seulement si la feuille a
/// bien pris la demande. Avant cela, on rend la main à chaque fois que le
/// lecteur a demandé autre chose qu'un clic simple :
///
/// * un **clic du milieu** ou un bouton secondaire — `button != 0` ;
/// * ⌘, Ctrl, Maj ou Alt enfoncés — « ouvrir dans un nouvel onglet », « dans
///   une nouvelle fenêtre », « télécharger la cible ».
///
/// ==Un gestionnaire qui annule le défaut avant de savoir s'il peut faire le
/// travail casse les gestes qu'il ne connaît pas.== Et il les casse en
/// silence : le lecteur voit un lien qui ne fait rien, pas une
/// fonctionnalité manquante.
pub fn open_over(lemma: String) -> impl Fn(leptos::ev::MouseEvent) + 'static {
    move |event| {
        if event.button() != 0
            || event.meta_key()
            || event.ctrl_key()
            || event.shift_key()
            || event.alt_key()
        {
            return;
        }
        if open_entry(&lemma) {
            event.prevent_default();
        }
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
                    // The colour the reader has just touched, kept.
                    let tint = if e.is_name && !e.divine {
                        "text-shem"
                    } else {
                        "text-accent"
                    };
                    let lemma = e.lemma.clone();
                    let path = crate::domain::paths::entry(
                        crate::interface::tree::current_tree(),
                        &lemma,
                    );
                    view! {
                        <OriginalScript entry=e.clone() />
                        <p>
                            <span class=format!("hebrew-latin text-lg {tint}")>{crate::interface::design::verse::composer(&e.title)}</span>
                        </p>
                        {origin_label(&e)
                            .map(|origin| view! { <p class="text-sm text-ink-soft">{origin}</p> })}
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
                            <crate::interface::design::Blocks blocks=crate::interface::design::localize_headings(e.definition.clone()) all_levels=true />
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
