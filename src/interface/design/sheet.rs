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
pub fn Sheet(
    /// Ouverte ou fermée. La feuille ne décide pas — elle est pilotée.
    open: RwSignal<bool>,
    /// Ce qu'un lecteur d'écran annonce en y entrant — et, en `full`, le
    /// titre qu'on voit.
    #[prop(into)]
    title: String,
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
    full: bool,
    /// **L'adresse que la feuille porte tant qu'elle est ouverte** —
    /// `/fr/webapp/account` pour le compte. Sans elle, la feuille pousse la
    /// même adresse, et l'on ne peut ni la partager ni la recharger ouverte.
    ///
    /// Posée par `history.pushState` et **pas** par le routeur : le routeur
    /// rendrait la page de cette adresse, et l'on perdrait celle qu'on lisait
    /// — ouvrir le compte depuis le Lexique ramènerait à la Bible.
    #[prop(optional, into)]
    url: Option<String>,
    /// **Où aller en refermant une feuille ouverte d'emblée**, parce qu'on est
    /// arrivé directement sur son adresse. Il n'y a alors aucune entrée
    /// d'historique à retirer : un `history.back()` sortirait du site, vers la
    /// page d'où le lecteur venait. On remplace donc l'adresse par celle-ci.
    #[prop(optional, into)]
    return_path: Option<String>,
    /// **What to do when the address moves inside the sheet** — Back or
    /// Forward between its own addresses, or a link to one of them.
    ///
    /// Given, the sheet owns every address under `url`: a link to one of them
    /// no longer closes it, it pushes; and the router never hears of those
    /// entries (`interface::sheet_history`). The callback receives the path,
    /// and the host decides what it shows.
    #[prop(optional)]
    on_location: Option<Callback<String>>,
    /// **Called once the sheet's entries are out of the history**, however it was
    /// closed. Until then the address bar shows an entry about to be taken
    /// away: writing it there would be writing it in the sand.
    #[prop(optional)]
    on_closed: Option<Callback<()>>,
    /// **A screen laid over the whole card** — one pushed on the sheet's stack.
    ///
    /// A sibling of the scrolling body, not a child: it has its own bar and its
    /// own scroll, and the root keeps its scroll position beneath it, as in a
    /// `NavigationStack`.
    #[prop(optional, into)]
    overlay: Option<ViewFn>,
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
    let _ = (&url, &return_path, &on_closed);
    // **Une référence au nœud, pas une requête dans le document.** Avec deux
    // feuilles dans la page — le compte et le terme —, `querySelector` rendait
    // la première du document, qui n'était pas forcément la sienne.
    let dialog = NodeRef::<leptos::html::Div>::new();

    // **Le retour referme.** On pousse une entrée à l'ouverture, et `popstate`
    // la referme — donc le bouton « précédent », le balayage de Safari et le
    // geste du trackpad marchent tous les trois sans qu'on les connaisse.
    //
    // Le drapeau évite la boucle : fermer par le bouton recule dans
    // l'historique, ce qui déclenche `popstate`, qui refermerait une seconde
    // fois.
    //
    // **Each entry carries its marker** (`sheet_history`): how many of the
    // sheet's entries lead up to it, and whether a page lies beneath. Closing
    // reads it instead of remembering it — a reload keeps the history and loses
    // the memory, and a sheet with a stack has more than one entry to unwind.
    #[cfg(feature = "hydrate")]
    {
        use crate::interface::sheet_history;

        let closed_by_back_navigation = StoredValue::new(false);
        // Our own `history.go` is on its way.
        let unwinding = StoredValue::new(false);
        // Opened by Back or Forward into one of its addresses: the entry is
        // already there, and pushing another would double it.
        let opened_by_history = StoredValue::new(false);
        let navigate = leptos_router::hooks::use_navigate();
        let navigate_on_close = navigate.clone();

        // **The sheet's own addresses**, for as long as it is mounted.
        if let (Some(root), Some(on_location)) = (url.clone(), on_location) {
            // Arrived straight on one of them: the entry is the reader's, not
            // ours — marked so, closing will replace it rather than go back
            // past it, which would leave the site.
            if open.get_untracked() && sheet_history::marker().is_none() {
                sheet_history::mark(None, 1, false);
            }
            let id = sheet_history::register(
                root,
                std::rc::Rc::new(move |path: String| {
                    if open.try_get_untracked() == Some(false) {
                        opened_by_history.set_value(true);
                        open.set(true);
                    }
                    on_location.run(path);
                }),
            );
            on_cleanup(move || sheet_history::unregister(id));
        }

        let opening_url = url.clone();
        Effect::new(move |previous: Option<bool>| {
            let now = open.get();
            // Au premier rendu il n'y a pas d'état précédent : on n'a rien à
            // pousser, et pousser quand même ajouterait une entrée fantôme.
            if previous == Some(false) && now {
                if opened_by_history.get_value() {
                    opened_by_history.set_value(false);
                } else {
                    // Without an address of its own — the term sheet — the
                    // entry repeats the page's: it is there only so that Back
                    // has something to take away.
                    sheet_history::push(opening_url.as_deref(), 1, true);
                }
            }
            if previous == Some(true) && !now && !closed_by_back_navigation.get_value() {
                match sheet_history::marker() {
                    // Nos entrées, posées par-dessus une page : on les retire
                    // toutes d'un coup, et la page d'avant reprend son adresse.
                    // Un lien suivi depuis l'intérieur part au `popstate` qui
                    // suit (voir `destination`).
                    Some((depth, true)) => {
                        unwinding.set_value(true);
                        sheet_history::go(-(depth as i32));
                        // **If the `popstate` never comes, go anyway.** Some
                        // tabs do not fire it — Gloire's, on 23 December 2026:
                        // the sheet closed and the reader stayed where he was.
                        // The listener empties `destination` when it does
                        // fire, so the link is followed once, never twice.
                        if destination.get_value().is_some() {
                            let navigate = navigate_on_close.clone();
                            set_timeout(
                                move || {
                                    if let Some(path) = destination.try_get_value().flatten() {
                                        destination.set_value(None);
                                        navigate(&path, Default::default());
                                    }
                                },
                                std::time::Duration::from_millis(600),
                            );
                        }
                    }
                    _ => {
                        if let Some(path) = destination.get_value() {
                            // Ouverte d'emblée, et un lien suivi depuis
                            // l'intérieur : rien à retirer, on va simplement
                            // où il mène.
                            destination.set_value(None);
                            navigate_on_close(&path, Default::default());
                        } else if let Some(path) = return_path.as_deref() {
                            // Ouverte d'emblée et refermée : on **remplace**
                            // l'adresse de la feuille par celle de la page
                            // derrière.
                            navigate_on_close(
                                path,
                                leptos_router::NavigateOptions {
                                    replace: true,
                                    ..Default::default()
                                },
                            );
                        }
                    }
                }
            }
            closed_by_back_navigation.set_value(false);
            now
        });

        // **Removed when the sheet unmounts** — and it unmounts at every page:
        // the reader's navigation, which carries the account sheet, is mounted
        // by `ReadingPage`. Left behind, the listener of the page before would
        // read a signal that no longer exists, and reading a disposed signal
        // panics: the WebAssembly dies, and every link of the site with it.
        let on_back = window_event_listener(ev::popstate, move |_| {
            let mut closed = unwinding.try_update_value(std::mem::take) == Some(true);
            if open.try_get_untracked() == Some(true) {
                closed_by_back_navigation.set_value(true);
                open.set(false);
                closed = true;
            }
            if let (true, Some(on_closed)) = (closed, on_closed) {
                on_closed.run(());
            }
            // L'entrée de la feuille vient d'être retirée : la voie est libre
            // pour la page que le lien demandait.
            if let Some(path) = destination.try_get_value().flatten() {
                destination.set_value(None);
                navigate(&path, Default::default());
            }
        });
        on_cleanup(move || on_back.remove());
    }

    // **Échap referme.** C'est le geste attendu de tout ce qui se pose
    // par-dessus une page, et l'omettre enferme qui navigue au clavier. La
    // feuille « aA » le fait depuis août ; celle-ci ne le faisait pas.
    //
    // Removed at unmount, for the reason given above `on_back`.
    let on_escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" && open.try_get_untracked() == Some(true) {
            open.set(false);
        }
    });
    on_cleanup(move || on_escape.remove());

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
        let previous = StoredValue::new(None::<web_sys::HtmlElement>);
        Effect::new(move |before: Option<bool>| {
            let now = open.get();
            let document = web_sys::window().and_then(|f| f.document());
            // Ouverte d'un geste (`Some(false)`) **ou dès l'arrivée** (`None`) :
            // dans les deux cas le clavier doit être dedans.
            if before != Some(true) && now {
                // On retient **avant** de déplacer, sinon on retient la
                // feuille elle-même.
                previous.set_value(document.as_ref().and_then(|d| d.active_element()).and_then(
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
                    if let Some(node) = dialog.get_untracked() {
                        let _ = node.focus();
                    }
                });
            } else if before == Some(true) && !now {
                if let Some(old) = previous.get_value() {
                    let _ = old.focus();
                }
                previous.set_value(None);
            }
            now
        });
    }

    // Deux voiles, deux feuilles. Celui de l'iPad est un noir à 52 % sans flou
    // — mesuré : la barre derrière passait de #2A2128 à #141013, nette.
    //
    // **Under the iPad's width, the full sheet is a screen, not a dialog.**
    // Gloire, 23 December 2026: « ça n'a aucun sens de mettre la view profile
    // en UI de dialogue quand le device est un téléphone ». On the iPhone the
    // app has no account sheet: « Vous » is a tab, full screen in its own
    // `NavigationStack`, the tab bar still below it (`RootView.swift`, compact
    // width). So below `lg` — the width where the site shows its tab bar —
    // the scrim and the card fill the screen, under the tab bar (`z-[35]`:
    // above the sticky reading bars at 30, below the bars at 40), with no
    // rounded corners, no grabber, and no fade: switching tabs is instant.
    // `100lvh` and not `inset-0`: Safari's toolbar is translucent, and a
    // fixed box stops at the small viewport — the Bible showed through
    // beneath it. The rows pay the difference back in their padding.
    let scrim = if full {
        "full-sheet fixed inset-0 z-50 flex items-center justify-center bg-black/50 px-4 transition-opacity duration-200 motion-reduce:transition-none max-lg:bottom-auto max-lg:z-[35] max-lg:h-[100lvh] max-lg:items-stretch max-lg:bg-night max-lg:px-0 max-lg:transition-none"
    } else {
        "rise fixed inset-0 z-50 flex items-end justify-center bg-night/70 px-4 pb-[calc(1rem+env(safe-area-inset-bottom))] backdrop-blur-sm transition-opacity duration-200 motion-reduce:transition-none sm:items-center"
    };
    let object = if full {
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
        "relative flex h-[min(41rem,calc(100dvh-2rem))] w-[min(36.3125rem,calc(100vw-2rem))] flex-col overflow-hidden rounded-[1.5625rem] bg-night shadow-2xl outline-none focus:outline-none focus-visible:outline-none max-lg:h-full max-lg:w-full max-lg:rounded-none max-lg:shadow-none"
    } else {
        "glass relative max-h-[85dvh] w-full max-w-[min(34rem,calc(100vw-32px))] overflow-y-auto rounded-sheet border border-hairline p-5"
    };
    let visible_title = title.clone();
    #[cfg(feature = "hydrate")]
    let link_scope = url.clone();
    #[cfg(not(feature = "hydrate"))]
    let _ = on_location;

    view! {
        <div
            class=scrim
            class=("pointer-events-none", move || !open.get())
            class=("opacity-0", move || !open.get())
            // **`inert` rendu absent, jamais « faux ».** C'est un attribut
            // booléen : `inert="false"` rend la feuille inerte tout autant.
            // Et **sans `attr:`**, qui est la syntaxe des composants : sur un
            // élément natif, Leptos écrirait un attribut littéralement nommé
            // `attr:inert` — le défaut du §8 duodecies.
            inert=move || (!open.get()).then_some("")
            // Toucher le voile referme : c'est le geste qu'on essaie avant de
            // chercher une croix.
            on:click=move |_| open.set(false)
        >
            <div
                role="dialog"
                aria-modal="true"
                aria-label=title.clone()
                // `-1` et non `0` : la feuille se reçoit par programme, elle
                // n'entre pas dans l'ordre de tabulation.
                tabindex="-1"
                data-sheet
                node_ref=dialog
                class=object
                on:click=move |event: leptos::ev::MouseEvent| {
                    // Le clic à l'intérieur ne remonte pas jusqu'au voile —
                    // sinon toucher le texte la refermerait.
                    event.stop_propagation();
                    #[cfg(feature = "hydrate")]
                    if let Some(path) = internal_link(&event) {
                        event.prevent_default();
                        let bare = path.split(['?', '#']).next().unwrap_or(&path).to_string();
                        match (link_scope.as_deref(), on_location) {
                            // **One of its own addresses: it pushes, it does
                            // not leave** — every row of the app's « Vous »
                            // sheet pushes onto its stack.
                            (Some(root), Some(on_location))
                                if crate::interface::sheet_history::within(&bare, root) =>
                            {
                                let (depth, over) = crate::interface::sheet_history::marker()
                                    .unwrap_or((1, false));
                                crate::interface::sheet_history::push(Some(&path), depth + 1, over);
                                on_location.run(bare);
                            }
                            _ => {
                                destination.set_value(Some(path));
                                open.set(false);
                            }
                        }
                    }
                    // Le serveur ne voit pas de clic : la destination n'y sert à
                    // rien, et le dire évite un avertissement qui en cacherait
                    // un vrai.
                    #[cfg(not(feature = "hydrate"))]
                    let _ = destination;
                }
            >
                {if full {
                    // **La poignée seule.** Le titre n'est pas dans une barre :
                    // l'iPad le pose en **grand titre**, à gauche, dans le
                    // contenu — mesuré sur la feuille de l'app, ses capitales
                    // commencent à 75 pt du haut, à 16,5 pt du bord.
                    view! {
                        <span
                            aria-hidden="true"
                            class="pointer-events-none absolute start-1/2 top-[5px] z-10 h-[4px] w-[3.75rem] -translate-x-1/2 rounded-full bg-[var(--ont-label-3)] max-lg:hidden"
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
                            class="absolute end-3 top-3 grid size-9 place-items-center rounded-full text-ink-soft transition-colors hover:text-ink focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none"
                            aria-label=crate::interface::lang::t("Fermer")
                            on:click=move |_| open.set(false)
                        >
                            <svg aria-hidden="true" viewBox="0 0 256 256" fill="currentColor" class="size-[1.1rem]">
                                <path d=crate::interface::design::symbols::trace("fermer", false) />
                            </svg>
                        </button>
                    }
                        .into_any()
                }}
                // En `full`, le corps porte `ecran-app` : il vit **hors** de
                // `ReadingPage`, et sans cette classe les listes de l'onglet
                // sortiraient en Jost et en encre crème au lieu de SF Pro et du
                // libellé du système.
                <div class=if full {
                    // Below `lg` the tab bar floats over the bottom of the
                    // screen: the last row must scroll clear of it.
                    "app-screen flex-1 overflow-y-auto px-4 pb-6 max-lg:pb-[calc(var(--tab-bar)+env(safe-area-inset-bottom)+100lvh-100dvh+1.5rem)]"
                } else {
                    "pe-9"
                }>
                    // Le grand titre : `largeTitle`, Jost gras, au libellé du
                    // système — celui de l'iPad, qui fait 34 pt et dont les
                    // capitales mesurent 25.
                    {full
                        .then(|| {
                            view! {
                                <h2 class="m-0 pt-[69.5px] max-lg:pt-[calc(env(safe-area-inset-top)+3.5rem)] pb-3 font-heading text-[length:var(--ont-ui-largeTitle-size)] font-bold leading-[1.1] label-ink">
                                    {visible_title}
                                </h2>
                            }
                        })}
                    {children()}
                </div>
                {overlay.map(|overlay| overlay.run())}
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
fn internal_link(event: &leptos::ev::MouseEvent) -> Option<String> {
    use leptos::wasm_bindgen::JsCast;
    if event.button() != 0
        || event.meta_key()
        || event.ctrl_key()
        || event.shift_key()
        || event.alt_key()
    {
        return None;
    }
    let target = event.target()?.dyn_into::<web_sys::Element>().ok()?;
    let link = target.closest("a[href]").ok().flatten()?;
    if link.has_attribute("download") {
        return None;
    }
    if link.get_attribute("target").is_some_and(|t| t != "_self") {
        return None;
    }
    // **`rel="external"` : une route du serveur, pas une page.** « Se
    // déconnecter » et « Continuer avec … » commencent par `/`, mais ils
    // posent un cookie : il leur faut un chargement complet. Rejoués par le
    // routeur, ils rendraient une page au lieu d'exécuter la route — la
    // connexion se casserait sans un mot. Relevé par la session voisine en
    // écrivant le corps du compte.
    if link
        .get_attribute("rel")
        .is_some_and(|r| r.split_whitespace().any(|word| word == "external"))
    {
        return None;
    }
    let path = link.get_attribute("href")?;
    (path.starts_with('/') && !path.starts_with("//")).then_some(path)
}
