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

use leptos::ev;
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

    // **Échap referme.** C'est le geste attendu de tout ce qui se pose
    // par-dessus une page, et l'omettre enferme qui navigue au clavier. La
    // feuille « aA » le fait depuis août ; celle-ci ne le faisait pas.
    let _ = window_event_listener(ev::keydown, move |evenement| {
        if evenement.key() == "Escape" && ouverte.get() {
            ouverte.set(false);
        }
    });

    // **Le focus entre, puis revient d'où il venait.**
    //
    // `aria-modal="true"` **déclare** aux technologies d'assistance que le
    // reste de la page n'existe plus. Sans déplacer le focus, c'est une
    // déclaration fausse : le lecteur d'écran annonce une boîte de dialogue,
    // et le curseur du clavier est resté dans le chapitre derrière.
    //
    // ==Un attribut qui décrit un état que le code ne tient pas est pire
    // qu'un attribut absent== : il demande à l'outil de faire confiance.
    //
    // Et le retour compte autant que l'aller. Un focus relâché retombe sur
    // `<body>`, donc la tabulation suivante repart du haut de la page — après
    // avoir lu une fiche au verset trente, on se retrouve sur le wordmark.
    #[cfg(feature = "hydrate")]
    {
        let precedent = StoredValue::new(None::<web_sys::HtmlElement>);
        Effect::new(move |avant: Option<bool>| {
            let maintenant = ouverte.get();
            let document = web_sys::window().and_then(|f| f.document());
            if avant == Some(false) && maintenant {
                // On retient **avant** de déplacer, sinon on retient la
                // feuille elle-même.
                precedent.set_value(document.as_ref().and_then(|d| d.active_element()).and_then(
                    |e| leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e).ok(),
                ));
                if let Some(feuille) = document
                    .as_ref()
                    .and_then(|d| d.query_selector("[data-feuille][aria-modal='true']").ok())
                    .flatten()
                    .and_then(|e| {
                        leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e).ok()
                    })
                {
                    let _ = feuille.focus();
                }
            } else if avant == Some(true) && !maintenant {
                if let Some(ancien) = precedent.get_value() {
                    let _ = ancien.focus();
                }
                precedent.set_value(None);
            }
            maintenant
        });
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
                aria-label=titre.clone()
                // `-1` et non `0` : la feuille se reçoit par programme, elle
                // n'entre pas dans l'ordre de tabulation. Sinon une tabulation
                // dans la page traverserait une feuille fermée.
                tabindex="-1"
                // Le point d'ancrage du focus — un attribut à nous, pour ne pas
                // dépendre d'une classe de mise en page qui bougera.
                data-feuille
                class="verre relative max-h-[85dvh] w-full max-w-[min(34rem,calc(100vw-2rem))] \
                       overflow-y-auto rounded-feuille border border-filet p-5"
                // Le clic à l'intérieur ne doit pas remonter jusqu'au voile,
                // sinon toucher le texte de la fiche la referme.
                on:click=|evenement| evenement.stop_propagation()
            >
                // **Une sortie qu'on voit.** Échap, le voile et le retour
                // referment tous les trois — et aucun des trois ne se voit.
                // ==Une issue qu'il faut connaître n'est pas une issue==, et
                // c'est la règle du pied : un signe dont l'usage est acquis
                // n'a pas besoin d'être annoncé, mais il a besoin d'exister.
                <button
                    type="button"
                    class="absolute end-3 top-3 grid size-9 place-items-center rounded-full \
                           text-encre-douce transition-colors hover:text-encre \
                           focus-visible:outline focus-visible:outline-2 \
                           focus-visible:outline-offset-2 focus-visible:outline-accent \
                           motion-reduce:transition-none"
                    aria-label="Fermer"
                    on:click=move |_| ouverte.set(false)
                >
                    // Le `Signe` de la barre est privé à son module, et il
                    // n'a pas à devenir public pour une croix : il porte le
                    // dimensionnement d'une ligne d'onglet, qui n'est pas
                    // celui d'un bouton de fermeture.
                    <svg aria-hidden="true" viewBox="0 0 256 256" fill="currentColor" class="size-[1.1rem]">
                        <path d=crate::interface::design::symboles::trace("fermer", false) />
                    </svg>
                </button>
                <div class="pe-9">{children()}</div>
            </div>
        </div>
    }
}
