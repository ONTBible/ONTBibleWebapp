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
    /// Ce qu'un lecteur d'écran annonce en y entrant — et, en `pleine`, le
    /// titre qu'on voit.
    #[prop(into)]
    titre: String,
    /// **La feuille de l'iPad** : la *form sheet* d'UIKit, mesurée au pixel
    /// sur l'enregistrement de Gloire le 10 décembre 2026.
    ///
    /// ```text
    /// taille    581 × 656 pt, centrée à 2 px près sur les deux axes
    /// coins     ≈ 21 pt
    /// poignée   59 × 5 pt, au gris tertiaire
    /// voile     noir à 52 %, sans flou — la barre restait nette derrière
    /// fond      celui d'une page : l'onglet y est rendu tel quel
    /// ```
    ///
    /// Sans lui, la petite feuille du terme : une carte qui épouse son contenu.
    #[prop(optional)]
    pleine: bool,
    /// **L'adresse que la feuille porte tant qu'elle est ouverte** —
    /// `/fr/webapp/account` pour le compte. Sans elle, la feuille pousse la
    /// même adresse, et l'on ne peut ni la partager ni la recharger ouverte.
    ///
    /// Posée par `history.pushState` et **pas** par le routeur : le routeur
    /// rendrait la page de cette adresse, et l'on perdrait celle qu'on lisait
    /// — ouvrir le compte depuis le Lexique ramènerait à la Bible.
    #[prop(optional, into)]
    adresse: Option<String>,
    /// **Où aller en refermant une feuille ouverte d'emblée**, parce qu'on est
    /// arrivé directement sur son adresse. Il n'y a alors aucune entrée
    /// d'historique à retirer : un `history.back()` sortirait du site, vers la
    /// page d'où le lecteur venait. On remplace donc l'adresse par celle-ci.
    #[prop(optional, into)]
    retour: Option<String>,
    children: Children,
) -> impl IntoView {
    // **Un lien suivi depuis l'intérieur referme d'abord, puis navigue.**
    //
    // La feuille pousse une entrée à la même adresse en s'ouvrant. Un lien qui
    // naviguerait directement l'empilerait par-dessus :
    //
    //     [ /bible, /bible* ]  →  lien  →  [ /bible, /bible*, /profil ]
    //
    // Retour depuis `/profil` atterrirait sur `/bible*` — la même page, feuille
    // fermée — et il faudrait **deux** retours pour revenir, le premier
    // semblant ne rien faire. On referme donc par `history.back()`, qui retire
    // l'entrée de la feuille, et la navigation part au `popstate` qui suit :
    //
    //     [ /bible, /bible* ]  →  back  →  [ /bible ]  →  [ /bible, /profil ]
    //
    // ==Une entrée d'historique qu'on pose doit être retirée par celui qui l'a
    // posée, ou elle reste comme une marche fantôme.==
    let destination = StoredValue::new(None::<String>);
    // L'adresse et le retour ne servent qu'au navigateur, qui seul a un
    // historique ; le dire évite deux avertissements côté serveur.
    #[cfg(not(feature = "hydrate"))]
    let _ = (&adresse, &retour);
    // **Une référence au nœud, pas une requête dans le document.** Avec deux
    // feuilles dans la page — le compte et le terme —, `querySelector` rendait
    // la première du document, qui n'était pas forcément la sienne.
    let dialogue = NodeRef::<leptos::html::Div>::new();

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
        // **Avons-nous posé une entrée ?** Vrai quand la feuille s'est ouverte
        // d'un geste ; faux quand elle était ouverte dès l'arrivée, par son
        // adresse. C'est ce qui décide de la façon de refermer.
        let a_pousse = StoredValue::new(false);
        let naviguer = leptos_router::hooks::use_navigate();
        let naviguer_en_fermant = naviguer.clone();

        Effect::new(move |precedent: Option<bool>| {
            let maintenant = ouverte.get();
            // Au premier rendu il n'y a pas d'état précédent : on n'a rien à
            // pousser, et pousser quand même ajouterait une entrée fantôme.
            if precedent == Some(false) && maintenant {
                if let Some(histoire) = web_sys::window().and_then(|f| f.history().ok()) {
                    let _ = histoire.push_state_with_url(
                        &wasm_bindgen::JsValue::NULL,
                        "",
                        adresse.as_deref(),
                    );
                    a_pousse.set_value(true);
                }
            }
            if precedent == Some(true) && !maintenant && !ferme_par_le_retour.get_value() {
                if a_pousse.get_value() {
                    // L'entrée est la nôtre : on la retire, et la page d'avant
                    // reprend son adresse.
                    if let Some(histoire) = web_sys::window().and_then(|f| f.history().ok()) {
                        let _ = histoire.back();
                    }
                } else if let Some(chemin) = destination.get_value() {
                    // Ouverte d'emblée, et un lien suivi depuis l'intérieur :
                    // rien à retirer, on va simplement où il mène.
                    destination.set_value(None);
                    naviguer_en_fermant(&chemin, Default::default());
                } else if let Some(chemin) = retour.as_deref() {
                    // Ouverte d'emblée et refermée : on **remplace** l'adresse
                    // de la feuille par celle de la page derrière. Un retour en
                    // arrière ne la rouvrira pas — ce serait une feuille qu'on
                    // ne peut plus quitter.
                    naviguer_en_fermant(
                        chemin,
                        leptos_router::NavigateOptions {
                            replace: true,
                            ..Default::default()
                        },
                    );
                }
            }
            if !maintenant {
                a_pousse.set_value(false);
            }
            ferme_par_le_retour.set_value(false);
            maintenant
        });

        let au_retour = leptos::wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
            if ouverte.get_untracked() {
                ferme_par_le_retour.set_value(true);
                ouverte.set(false);
            }
            // L'entrée de la feuille vient d'être retirée : la voie est libre
            // pour la page que le lien demandait.
            if let Some(chemin) = destination.get_value() {
                destination.set_value(None);
                naviguer(&chemin, Default::default());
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
            // Ouverte d'un geste (`Some(false)`) **ou dès l'arrivée** (`None`) :
            // dans les deux cas le clavier doit être dedans.
            if avant != Some(true) && maintenant {
                // On retient **avant** de déplacer, sinon on retient la
                // feuille elle-même.
                precedent.set_value(document.as_ref().and_then(|d| d.active_element()).and_then(
                    |e| leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e).ok(),
                ));
                // **Différé d'une image.** À cet instant, le voile porte encore
                // `inert` — l'attribut se retire au rendu qui suit — et un
                // élément inerte **refuse le focus en silence** : `focus()` ne
                // lève rien, le focus reste sur `<body>`. Relevé par un banc
                // qui clique à la place d'une main : feuille visible, adresse
                // inchangée, Échap fonctionnel — et le focus jamais entré.
                //
                // ==Un appel qui échoue sans erreur ne s'éprouve qu'en
                // regardant son effet.==
                request_animation_frame(move || {
                    if let Some(noeud) = dialogue.get_untracked() {
                        let _ = noeud.focus();
                    }
                });
            } else if avant == Some(true) && !maintenant {
                if let Some(ancien) = precedent.get_value() {
                    let _ = ancien.focus();
                }
                precedent.set_value(None);
            }
            maintenant
        });
    }

    // Deux voiles, deux feuilles. Celui de l'iPad est un noir à 52 % sans flou
    // — mesuré : la barre derrière passait de #2A2128 à #141013, nette.
    let voile = if pleine {
        "fixed inset-0 z-50 flex items-center justify-center bg-black/50 px-4 \
         transition-opacity duration-200 motion-reduce:transition-none"
    } else {
        "monter fixed inset-0 z-50 flex items-end justify-center bg-nuit/70 px-4 \
         pb-[calc(1rem+env(safe-area-inset-bottom))] backdrop-blur-sm \
         transition-opacity duration-200 motion-reduce:transition-none sm:items-center"
    };
    let carte = if pleine {
        // **Aucun contour.** Gloire, devant les deux côte à côte : « je veux la
        // même que iPadOS, ça inclut d'enlever le border ». Ce qu'il voyait
        // n'était pas une bordure mais **l'anneau de focus** du site — or — que
        // Safari pose sur la feuille quand elle reçoit le focus. La feuille est
        // un conteneur, pas une commande : elle prend le focus pour que le
        // clavier soit dedans, pas pour le montrer.
        //
        // Coins de 25 : iOS lisse les siens (une courbe continue, pas un arc),
        // et un cercle de 25 s'y cale à un ou deux points près sur tout le
        // profil mesuré.
        "relative flex h-[min(41rem,calc(100dvh-2rem))] w-[min(36.3125rem,calc(100vw-2rem))] \
         flex-col overflow-hidden rounded-[1.5625rem] bg-nuit shadow-2xl outline-none \
         focus:outline-none focus-visible:outline-none"
    } else {
        "verre relative max-h-[85dvh] w-full max-w-[min(34rem,calc(100vw-2rem))] \
         overflow-y-auto rounded-feuille border border-filet p-5"
    };
    let titre_visible = titre.clone();

    view! {
        <div
            class=voile
            class=("pointer-events-none", move || !ouverte.get())
            class=("opacity-0", move || !ouverte.get())
            // **`inert` rendu absent, jamais « faux ».** C'est un attribut
            // booléen : `inert="false"` rend la feuille inerte tout autant.
            // Et **sans `attr:`**, qui est la syntaxe des composants : sur un
            // élément natif, Leptos écrirait un attribut littéralement nommé
            // `attr:inert` — le défaut du §8 duodecies.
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
                // n'entre pas dans l'ordre de tabulation.
                tabindex="-1"
                data-feuille
                node_ref=dialogue
                class=carte
                on:click=move |evenement: leptos::ev::MouseEvent| {
                    // Le clic à l'intérieur ne remonte pas jusqu'au voile —
                    // sinon toucher le texte la refermerait.
                    evenement.stop_propagation();
                    #[cfg(feature = "hydrate")]
                    if let Some(chemin) = lien_interne(&evenement) {
                        evenement.prevent_default();
                        destination.set_value(Some(chemin));
                        ouverte.set(false);
                    }
                    // Le serveur ne voit pas de clic : la destination n'y sert à
                    // rien, et le dire évite un avertissement qui en cacherait
                    // un vrai.
                    #[cfg(not(feature = "hydrate"))]
                    let _ = destination;
                }
            >
                {if pleine {
                    // **La poignée seule.** Le titre n'est pas dans une barre :
                    // l'iPad le pose en **grand titre**, à gauche, dans le
                    // contenu — mesuré sur la feuille de l'app, ses capitales
                    // commencent à 75 pt du haut, à 16,5 pt du bord.
                    view! {
                        <span
                            aria-hidden="true"
                            class="pointer-events-none absolute start-1/2 top-[5px] z-10 h-[4px] \
                                   w-[3.75rem] -translate-x-1/2 rounded-full bg-[var(--ont-label-3)]"
                        ></span>
                    }
                        .into_any()
                } else {
                    // **Une sortie qu'on voit.** Échap, le voile et le retour
                    // referment tous les trois — et aucun des trois ne se voit.
                    // ==Une issue qu'il faut connaître n'est pas une issue.==
                    view! {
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
                            <svg aria-hidden="true" viewBox="0 0 256 256" fill="currentColor" class="size-[1.1rem]">
                                <path d=crate::interface::design::symboles::trace("fermer", false) />
                            </svg>
                        </button>
                    }
                        .into_any()
                }}
                // En `pleine`, le corps porte `ecran-app` : il vit **hors** de
                // `PageDeLecture`, et sans cette classe les listes de l'onglet
                // sortiraient en Jost et en encre crème au lieu de SF Pro et du
                // libellé du système.
                <div class=if pleine { "ecran-app flex-1 overflow-y-auto px-4 pb-6" } else { "pe-9" }>
                    // Le grand titre : `largeTitle`, Jost gras, au libellé du
                    // système — celui de l'iPad, qui fait 34 pt et dont les
                    // capitales mesurent 25.
                    {pleine
                        .then(|| {
                            view! {
                                <h2 class="m-0 pt-[69.5px] pb-3 font-titre text-[length:var(--ont-ui-largeTitle-taille)] \
                                           font-bold leading-[1.1] encre-libelle">
                                    {titre_visible}
                                </h2>
                            }
                        })}
                    {children()}
                </div>
            </div>
        </div>
    }
}

/// Le chemin d'un lien **du site**, si le clic en vise un et ne demande rien
/// d'autre qu'un clic simple.
///
/// On rend la main au navigateur pour tout ce qui n'est pas une navigation
/// ordinaire : un clic du milieu, une touche de modification (nouvel onglet,
/// téléchargement), une cible `_blank`, un `download`, une adresse d'un autre
/// site, une ancre. ==Intercepter un geste qu'on ne sait pas rejouer, c'est le
/// casser en silence.==
#[cfg(feature = "hydrate")]
fn lien_interne(evenement: &leptos::ev::MouseEvent) -> Option<String> {
    use leptos::wasm_bindgen::JsCast;
    if evenement.button() != 0
        || evenement.meta_key()
        || evenement.ctrl_key()
        || evenement.shift_key()
        || evenement.alt_key()
    {
        return None;
    }
    let cible = evenement.target()?.dyn_into::<web_sys::Element>().ok()?;
    let lien = cible.closest("a[href]").ok().flatten()?;
    if lien.has_attribute("download") {
        return None;
    }
    if lien.get_attribute("target").is_some_and(|t| t != "_self") {
        return None;
    }
    // **`rel="external"` : une route du serveur, pas une page.** « Se
    // déconnecter » et « Continuer avec … » commencent par `/`, mais ils
    // posent un cookie : il leur faut un chargement complet. Rejoués par le
    // routeur, ils rendraient une page au lieu d'exécuter la route — la
    // connexion se casserait sans un mot. Relevé par la session voisine en
    // écrivant le corps du compte.
    if lien
        .get_attribute("rel")
        .is_some_and(|r| r.split_whitespace().any(|mot| mot == "external"))
    {
        return None;
    }
    let chemin = lien.get_attribute("href")?;
    (chemin.starts_with('/') && !chemin.starts_with("//")).then_some(chemin)
}
