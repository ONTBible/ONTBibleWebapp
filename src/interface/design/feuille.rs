//! Une présentation qui **recouvre** sans changer d'adresse.
//!
//! ## Le geste que l'app ne transforme jamais en navigation
//!
//! Relevé par la session iOS le 10 décembre 2026, et c'est une règle, pas une
//! préférence :
//!
//! | geste | ce que l'app fait |
//! |---|---|
//! | toucher un intraduisible | sa fiche s'ouvre **par-dessus** la lecture |
//! | toucher « Vous » | une feuille pleine |
//! | toucher une référence | le verset, sélectionné, et le retour ramène exactement |
//!
//! > ==Un geste qui navigue et un geste qui recouvre ne demandent pas la même
//! > chose au lecteur : le premier lui fait quitter sa lecture, le second la
//! > lui garde sous les yeux.==
//!
//! Un chapitre fait jusqu'à quarante-six versets. Toucher un mot d'or au
//! milieu et revenir sur une page qui a perdu sa hauteur de défilement, c'est
//! payer la curiosité d'une relecture.
//!
//! ## Le retour la referme, et c'est du vrai historique
//!
//! Ouvrir pousse une entrée d'historique **sur la même adresse**. Le bouton
//! « précédent », le balayage de Safari et le geste à deux doigts du trackpad
//! referment donc la feuille au lieu de quitter la page — sans qu'on ait rien
//! à écrire pour chacun.
//!
//! ==C'est la seule façon d'obtenir le balayage de retour sur le web : on ne
//! l'implémente pas, on lui donne quelque chose à défaire.==
//!
//! Et l'adresse ne bouge pas : un lien copié pendant qu'une fiche est ouverte
//! désigne le passage, pas la fiche. C'est ce que l'app fait aussi — sa feuille
//! n'a pas d'adresse.
//!
//! ## Elle reste montée
//!
//! Un `<Show>` arracherait l'élément du document, et rien ne peut transiter
//! sur ce qui n'existe plus. C'est la règle du §8 bis, écrite pour le panneau
//! « aA » : *une feuille qui monte doucement et disparaît d'un coup se remarque
//! davantage qu'une feuille jamais animée.*
//!
//! Le prix est qu'il faut la rendre **inerte** quand elle est fermée. `inert`
//! est un attribut booléen : il se rend **absent**, jamais « faux », sinon la
//! feuille est inerte tout autant.

use leptos::prelude::*;

/// Une feuille modale, montée en permanence.
#[component]
pub fn Feuille(
    /// Ouverte ou fermée. La feuille ne décide pas — elle est pilotée.
    ouverte: RwSignal<bool>,
    /// Ce qu'un lecteur d'écran annonce en y entrant.
    #[prop(into)]
    titre: String,
    children: Children,
) -> impl IntoView {
    // **Le retour referme.** On pousse une entrée sur la même adresse à
    // l'ouverture, et `popstate` la referme — donc le bouton « précédent », le
    // balayage de Safari et le geste du trackpad marchent tous les trois sans
    // qu'on les connaisse.
    //
    // Le drapeau évite la boucle : fermer par le bouton appelle `history.back`,
    // qui déclenche `popstate`, qui refermerait une seconde fois.
    #[cfg(feature = "hydrate")]
    {
        let ferme_par_le_retour = StoredValue::new(false);

        Effect::new(move |precedent: Option<bool>| {
            let maintenant = ouverte.get();
            // Au premier rendu il n'y a pas d'état précédent : on n'a rien à
            // pousser, et pousser quand même ajouterait une entrée fantôme.
            if precedent == Some(false) && maintenant {
                if let Some(histoire) = web_sys::window().and_then(|f| f.history().ok()) {
                    let _ = histoire.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", None);
                }
            }
            if precedent == Some(true) && !maintenant && !ferme_par_le_retour.get_value() {
                if let Some(histoire) = web_sys::window().and_then(|f| f.history().ok()) {
                    let _ = histoire.back();
                }
            }
            ferme_par_le_retour.set_value(false);
            maintenant
        });

        let au_retour = leptos::wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
            if ouverte.get_untracked() {
                ferme_par_le_retour.set_value(true);
                ouverte.set(false);
            }
        });
        if let Some(fenetre) = web_sys::window() {
            let _ = fenetre.add_event_listener_with_callback(
                "popstate",
                leptos::wasm_bindgen::JsCast::unchecked_ref(au_retour.as_ref()),
            );
        }
        au_retour.forget();
    }

    view! {
        <div
            class="monter fixed inset-0 z-50 flex items-end justify-center bg-nuit/70 px-4 \
                   pb-[calc(1rem+env(safe-area-inset-bottom))] backdrop-blur-sm \
                   transition-opacity duration-200 motion-reduce:transition-none sm:items-center"
            class=("pointer-events-none", move || !ouverte.get())
            class=("opacity-0", move || !ouverte.get())
            // **`inert` rendu absent, jamais « faux ».** C'est un attribut
            // booléen : `inert="false"` rend la feuille inerte tout autant.
            // Sans lui, ses boutons restent dans l'ordre de tabulation et dans
            // l'arbre d'accessibilité — invisibles et atteignables.
            // Et **sans `attr:`**, qui est la syntaxe des composants : sur un
            // élément natif, Leptos écrirait un attribut littéralement nommé
            // `attr:inert`. C'est le défaut du §8 duodecies — sauf qu'ici il
            // ne compile pas, et ce fichier n'avait jamais été compilé.
            inert=move || (!ouverte.get()).then_some("")
            // Toucher le voile referme : c'est le geste qu'on essaie avant de
            // chercher une croix.
            on:click=move |_| ouverte.set(false)
        >
            <div
                role="dialog"
                aria-modal="true"
                aria-label=titre
                class="verre max-h-[85dvh] w-full max-w-[min(34rem,calc(100vw-2rem))] \
                       overflow-y-auto rounded-feuille border border-filet p-5"
                // Le clic à l'intérieur ne doit pas remonter jusqu'au voile,
                // sinon toucher le texte de la fiche la referme.
                on:click=|evenement| evenement.stop_propagation()
            >
                {children()}
            </div>
        </div>
    }
}
