//! La bande qui demande où lire — ici, ou dans l'application.
//!
//! Le modèle est celui de Notion, demandé par l'auteur le 9 décembre 2026 : la
//! page se charge **toujours**, puis elle propose. Le raisonnement qui l'impose
//! vit dans [`crate::interface::ouverture`] ; ce fichier-ci n'en porte que la
//! forme.
//!
//! ## Une bande, pas une fenêtre modale
//!
//! Un lecteur qui l'ignore doit pouvoir lire. Une modale demanderait une
//! réponse avant le texte, c'est-à-dire exactement ce qu'on vient de retirer au
//! système : ==remplacer un enlèvement par un barrage ne rend pas le choix au
//! lecteur, ça change qui le lui prend==.
//!
//! ## Elle n'est pas dans le HTML du serveur
//!
//! Le choix vit dans `localStorage`, que le serveur ne voit pas. Rendre la
//! bande côté serveur la montrerait une fraction de seconde à qui a déjà
//! répondu. Elle monte donc après l'hydratation, avec le mouvement de
//! `se-poser` — c'est le patron du bouton « aA », et sans ce mouvement une
//! apparition tardive se lit comme un défaut de chargement.
//!
//! ## Et elle ne sera pas toujours vue
//!
//! Relevé par la session Android : son filtre d'intention ne change que par
//! une version du Play Store, donc une partie du parc continuera longtemps
//! d'intercepter `/fr/lire/…` sans jamais afficher cette bande. **Ce n'est pas
//! un défaut, c'est l'ancien comportement qui survit** — mais rien ici ne doit
//! supposer d'avoir été vu.

use leptos::prelude::*;

use crate::interface::ouverture::{adresse_dans_l_app, lire, retenir, Ouverture};

/// Propose l'application, une fois, sur n'importe quel appareil.
///
/// ## Pourquoi plus de restriction au tactile
///
/// Le premier jet la bornait à `pointer: coarse` — « ouvrir dans l'app, c'est
/// un téléphone ». **C'était faux ici : il existe une app macOS**, et Gloire
/// l'a constaté en cherchant la bande sur son Mac.
///
/// ==Une restriction tirée de l'usage général d'un motif se trompe dès que le
/// projet qui l'emploie n'est pas le cas général.== Notion l'affiche sur
/// bureau pour exactement cette raison.
///
/// ## Elle lit la vue, elle ne la reçoit pas
///
/// Montée par `PageDeLecture`, elle est donc sur **toutes** les pages du
/// lecteur et nulle part ailleurs — par construction, sans table de chemins à
/// tenir d'accord.
///
/// Le chemin ne sert qu'à **choisir la destination**, jamais à décider de
/// l'affichage : un passage ouvre ce passage, le reste ouvre l'app là où elle
/// en était. C'est la nuance que le §8 undecies avait payée — décider une
/// visibilité sur l'URL s'est fait prendre en défaut, dériver une destination
/// ne le peut pas.
#[component]
pub fn OuvrirDansLApp() -> impl IntoView {
    // `None` des deux côtés au premier rendu : le serveur ne connaît pas le
    // stockage, et prétendre le contraire ferait un désaccord d'hydratation.
    let choix = RwSignal::new(None::<Ouverture>);
    Effect::new(move |_| choix.set(Some(lire())));

    let a_montrer = move || matches!(choix.get(), Some(Ouverture::Demande));

    let repondre = move |reponse: Ouverture| {
        retenir(reponse);
        choix.set(Some(reponse));
    };

    // Un passage est `/fr/<arbre>/bible/<livre>/<unité>` : cinq segments, le
    // troisième valant « bible ». Toute autre page du lecteur ouvre l'app sans
    // destination — elle revient là où elle en était, ce qu'on demande d'un
    // bouton « ouvrir dans l'application » sur un écran qui n'est pas du texte.
    let emplacement = leptos_router::hooks::use_location();
    let adresse = move || {
        let chemin = emplacement.pathname.get();
        let segments: Vec<String> = chemin
            .split('/')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        match segments.as_slice() {
            [_, _, bible, livre, unite] if bible == "bible" => adresse_dans_l_app(livre, unite, ""),
            _ => "ont://".to_string(),
        }
    };

    view! {
        <Show when=a_montrer>
            {move || {
                let adresse = adresse();
                view! {
                    <div
                        class="se-poser fixed inset-x-0 bottom-0 z-40 \
                               border-t border-filet bg-surface-haute/95 \
                               px-5 pb-[calc(1rem+env(safe-area-inset-bottom))] pt-4 \
                               backdrop-blur-sm"
                        role="region"
                        aria-label="Où lire ce passage"
                    >
                        <p class="mb-3 text-base text-encre">
                            "Ce passage peut s'ouvrir dans l'application."
                        </p>
                        <div class="flex flex-col gap-2">
                            <a
                                href=adresse
                                class="flex min-h-12 items-center justify-center rounded-full \
                                       bg-marque-encre px-5 text-base font-medium \
                                       text-sur-marque-accent"
                                on:click=move |_| repondre(Ouverture::App)
                            >
                                "Ouvrir dans l'application"
                            </a>
                            <button
                                type="button"
                                class="flex min-h-12 items-center justify-center rounded-full \
                                       border border-filet px-5 text-base text-encre"
                                on:click=move |_| repondre(Ouverture::Site)
                            >
                                "Continuer ici"
                            </button>
                        </div>
                        <p class="mt-3 text-sm text-encre-douce">
                            "On ne vous le redemandera pas sur cet appareil."
                        </p>
                    </div>
                }
            }}
        </Show>
    }
}
