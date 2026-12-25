//! La navigation de la liseuse — la chrome de l'app, portée.
//!
//! ## La barre ne parle pas en capitales, et elle le disait déjà à moitié
//!
//! Les capitales espacées sont la voix **du site** — les œils-de-bœuf, les
//! titres de section, le fil d'Ariane. La barre d'onglets en était déjà
//! sortie, avec son argument : *« l'app écrit “Bible”, “Lexique”, et c'est ce
//! qu'un lecteur reconnaît d'un appareil à l'autre »*, plus le coût de lecture
//! d'une capitale espacée dans une barre qu'on lit du coin de l'œil.
//!
//! **La barre latérale, elle, était restée en capitales.** Même liste, même
//! fichier, deux casses — et ce n'était pas une décision, c'était un reste.
//! Relevé par la session macOS sur une capture, pas dans le code : les deux
//! classes vivent à quatre cents lignes l'une de l'autre.
//!
//! L'app a d'ailleurs tranché **deux fois**, et la seconde coûte : le style
//! `sidebar` de macOS compose ses en-têtes en capitales, et
//! `BarreLateraleONT.swift` pose `.textCase(nil)` **pour l'en désactiver** —
//! son commentaire dit pourquoi, *« c'était un vrai écart avec l'iPad, où
//! l'en-tête lit “Kenesset” et non “KENESSET” »*. Le web n'avait pas à lutter
//! pour l'obtenir ; il n'a pas non plus de raison d'y renoncer.
//!
//! ## Deux formes pour un même objet, et c'est l'app qui les donne
//!
//! Sur iPhone, une **barre d'onglets en bas** ; sur iPad et Mac, une **barre
//! latérale**. Ce n'est pas un choix de mise en page : c'est la même
//! distinction que `readingWidth` contre `pageWidth`, un étage plus haut.
//!
//! Le site n'avait ni l'une ni l'autre — il portait la navigation d'une
//! **édition** : cinq entrées en capitales espacées, au-dessus de tout, qui
//! disent « voici les pages de ce site ». Juste pour qui découvre l'ONT,
//! inadapté pour qui revient lire.
//!
//! ## Là où elle vaut, et là où elle ne vaut pas
//!
//! Dans la liseuse seulement. Arbitré avec la session macOS, le 21 septembre
//! 2026, et sa réserve est ce qui a fixé la règle :
//!
//! > Ma barre est **toujours là**, et c'est cette constance qui la rend
//! > invisible. Une barre qui apparaît et disparaît selon la section devient au
//! > contraire une chose qu'on **surveille** — on se demande où elle est
//! > passée, donc on la regarde au lieu de regarder le texte.
//!
//! D'où la règle qui en sort, et qui n'était pas dans la question posée :
//!
//! > **Le passage est un acte du lecteur, pas une conséquence de l'URL.**
//!
//! Le site a déjà cet acte, et c'est sa pièce la plus travaillée : le portail
//! de l'accueil est un seuil qu'on franchit. On entre dans la liseuse par la
//! porte ; la barre naît de ce franchissement, et sa venue est lisible.
//!
//! **Le lecteur qui arrive par un lien partagé n'a franchi aucune porte.** Il
//! tombe directement sur `/fr/webapp/{livre}/{unité}`, et c'est le cas d'usage
//! qui justifie toute cette route. La barre lui apparaît donc sans qu'il ait
//! rien franchi — et c'est acceptable, parce que pour lui elle n'*apparaît*
//! pas : elle est là depuis le premier pixel de sa première page.
//!
//! ## Quatre destinations, et une absence qui tient
//!
//! L'app en porte cinq — Qahal, Bible, Lexique, Chuqqot, Vous — plus
//! « Reprendre » en barre latérale.
//!
//! Ce paragraphe écartait **Qahal et Chuqqot** ensemble, comme « des
//! fonctionnalités à écrire, et non de la chrome à porter ». C'était juste
//! pour l'une et faux pour l'autre, et le partage se mesure en ouvrant
//! `dist/` plutôt qu'en raisonnant :
//!
//! - **Qahal** n'attend rien. L'app le dit elle-même — *« structure posée,
//!   sans serveur »* : le verset du jour, que le site porte déjà et par la
//!   même fonction de la date, plus l'annonce de ce qui vient. Tout ce qui
//!   suppose d'autres lecteurs y est **annoncé sans être simulé** ;
//! - **Chuqqot attend une validation, pas une rédaction.** Le pipeline émet
//!   son fichier même vide — *« un fichier absent et un fichier sans entrée
//!   ne se distinguent pas côté liseuse, et l'un des deux voudrait dire le
//!   réseau a échoué »* — et il est vide aujourd'hui. Mais **quatorze chuqqot
//!   sont écrites**, retenues dans les brouillons du vault par une règle
//!   arbitrée le 9 septembre 2026 : une unité de traduction voyage marquée
//!   « Brouillon », un **énoncé permanent** « en attente de validation » se
//!   contredit lui-même.
//!
//!   L'onglet serait donc aujourd'hui ce que ce dépôt s'interdit depuis le
//!   badge App Store — *une bannière n'a que deux états justes, et « allumée
//!   vers rien » n'en est pas un* — et il cessera de l'être **d'un coup**, le
//!   jour où l'auteur valide : les quatorze passent en `locked/`, le fichier
//!   se remplit, et le vault n'écrit pas une ligne de plus.
//!
//!   C'est la session du Vault qui l'a corrigé, et l'écart comptait : j'avais
//!   conclu « rien n'est écrit » d'un tableau vide. **Un compteur à zéro ne
//!   dit pas pourquoi il est à zéro** — rien d'écrit et tout d'écrit-mais-
//!   retenu donnent le même chiffre, et n'appellent pas la même préparation.
//!
//! La leçon est celle du §8 quinquies, prise à l'envers : on s'était
//! transmis une contrainte sans la redater.
//!
//! **« Reprendre » y est**, en barre latérale comme chez l'app — et ce
//! paragraphe disait le contraire, au motif que « le site ne suit pas encore
//! la position de lecture ». Il la suit : `api::remember_position` est
//! appelée à l'ouverture de chaque unité depuis que le compte existe, et
//! `api::my_position` la relit. C'était vrai à l'écriture du §8 nonies, et
//! c'est resté écrit après avoir cessé de l'être.
//!
//! Elle n'est pas une destination de plus : l'app le dit d'un mot — *« les
//! trois suivantes sont des lieux ; celle-ci est un signet »* —, et c'est ce
//! qui lui donne sa section à elle, au-dessus des autres.
//!
//! ## Et la barre latérale porte le corpus
//!
//! Sous les destinations : un rayon par corpus peuplé, dépliable, avec les
//! livres qui ont du texte. Ce n'est **pas** un emprunt à la barre dessinée du
//! Mac — que la session macOS déconseille de copier, et à raison, ses trois
//! contournements n'existant pas sur le web. Son propre commentaire dit que
//! l'iPad montre la même chose : *« Sur l'iPad il est toujours visible »*. Le
//! contournement était le **dessin**, pas le contenu.
//!
//! Le pli passe par `<details>`, qui est la réponse du web à
//! `Section(isExpanded:)` : il replie sans JavaScript, il est au clavier, et
//! il porte son témoin. Le Mac a dû dessiner le sien à la main parce que le
//! style `sidebar` n'en affiche aucun — mesuré chez lui, la section se
//! repliait sans que rien ne dise qu'elle le pouvait.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::interface::fallback::Collapse;

/// Une destination de la liseuse.
struct Destination {
    /// Le segment sous la racine de l'arbre — « qahal », « bible ».
    ///
    /// **Un segment et non un chemin**, depuis que le site sert deux arbres :
    /// une destination n'a pas d'adresse en propre, elle en a une par racine.
    /// Écrire `/fr/webapp/qahal` ici forcerait la barre de l'édition à mener
    /// dans l'app — une navigation qui marche, et qui ne ramène pas où l'on
    /// était.
    segment: &'static str,
    name: &'static str,
    /// Le symbole, en SVG inline — voir `symbol`.
    symbol: &'static str,
}

impl Destination {
    /// L'adresse de cette destination dans un arbre donné.
    ///
    /// Read by the browser (the remembered tab) and by the route guard test;
    /// the server build alone never calls it.
    #[cfg_attr(not(any(feature = "hydrate", test)), allow(dead_code))]
    fn path(&self, tree: crate::domain::reading::Tree) -> String {
        format!("{}/{}", tree.root(), self.segment)
    }
}

/// Les destinations que le site peut tenir aujourd'hui.
///
/// Dans l'ordre de l'app : ce qui se lit à gauche, ce qui vous appartient à
/// droite. Le compte n'y figure pas — il est **épinglé en bas**, hors du
/// défilement, et `Account` le rend à part.
const DESTINATIONS: [Destination; 4] = [
    // **Le Qahal ouvre**, comme chez l'app. L'ordre n'est pas alphabétique et
    // n'est pas une préférence : la Kenesset est le rassemblement des textes,
    // le Qahal celui des lecteurs, et c'est par le second qu'on arrive.
    Destination {
        segment: "qahal",
        name: crate::interface::lang::t_key("Qahal"),
        symbol: "qahal",
    },
    Destination {
        segment: "bible",
        name: crate::interface::lang::t_key("Bible"),
        symbol: "livre",
    },
    Destination {
        segment: "lexicon",
        name: crate::interface::lang::t_key("Lexique"),
        symbol: "lexique",
    },
    // **Chuqqot est là, et son écran dit qu'il attend.**
    //
    // Ce dépôt l'écartait au motif qu'« une bannière n'a que deux états
    // justes, et allumée vers rien n'en est pas un ». L'argument tombe sur un
    // fait qu'il fallait aller chercher : **l'app a l'onglet et montre un
    // écran d'attente**. Ce n'est donc pas une branche qu'aucun état du site
    // ne rend — c'est l'état d'aujourd'hui, visible et éprouvable.
    Destination {
        segment: "chuqqot",
        name: crate::interface::lang::t_key("Ḥuqqot"),
        symbol: "strates",
    },
];

// **La recherche n'est pas une destination, et c'est l'app qui le dit.**
//
// Elle était le cinquième onglet ici, dans le créneau que Chuqqot laissait
// libre. `BibleTab` la pose ailleurs :
//
//     ToolbarItem(placement: ONTPlacement.principale) {
//         Button("Rechercher", systemImage: "magnifyingglass") { … }
//     }
//
// En haut à droite, **et sur la Bible seulement** — pas au Lexique, qui a son
// propre rail de lettres et ses segments.
//
// L'arbitrage avait été pris dans l'autre sens ici, sur l'argument de la
// session iOS : sa barre de navigation est une contrainte de plateforme
// (cinq onglets, Chuqqot prend le cinquième), donc le site, qui n'a pas la
// contrainte, pouvait garder son onglet. **L'auteur a tranché autrement** le
// 29 septembre 2026 : « je veux la même tabbar ». Une contrainte qui produit
// le bon dessin reste le bon dessin.

/// Un symbole, à la taille d'une ligne.
#[component]
fn Icon(
    #[prop(into)] name: String,
    /// Le plein plutôt que le contour.
    ///
    /// ## Toutes les destinations le portent, actives ou non
    ///
    /// C'était le premier réflexe de le réserver à l'onglet courant — un
    /// contour qui se remplit dit l'état sans couleur, ce qu'un lecteur
    /// daltonien peut lire. Mis côte à côte avec l'app, c'est faux : **elle
    /// emploie `.fill` sur les cinq**, et ne distingue l'actif que par sa
    /// capsule et son encre de marque.
    ///
    /// Ça se tient, et le site le tenait déjà sans le savoir : *« ici c'est le
    /// fond qui tient le rôle du semi-gras »*. La capsule n'est pas une
    /// couleur, c'est une forme — elle reste lisible sans distinguer les
    /// teintes.
    ///
    /// Le prop reste, et il sert : le livre d'un rayon est en **contour**,
    /// parce qu'il n'est pas une destination de la barre mais une entrée de
    /// liste, et cinq livres pleins feraient une colonne de taches.
    ///
    /// Le site ne pouvait rien de tout ça tant qu'il dessinait ses symboles à
    /// la main : un contour et son plein sont deux dessins, pas un réglage.
    #[prop(optional, into)]
    filled: Signal<bool>,
) -> impl IntoView {
    view! {
        // **Un aplat sur une grille de 256**, et non un trait sur 24. C'est la
        // façon dont les SF Symbols sont faits, et Phosphor les suit : un
        // symbole est une silhouette, pas un fil de fer. Les tracés dessinés à
        // la main ici étaient des traits de 1,6 — plus maigres que ceux de
        // l'app, et chacun avec sa propre épaisseur.
        <svg
            aria-hidden="true"
            viewBox="0 0 256 256"
            fill="currentColor"
            class="sign size-[1.6em] shrink-0"
        >
            <path d=move || crate::interface::design::symbols::trace(&name, filled.get()) />
        </svg>
    }
}

/// Le portrait du bas de barre — photo, initiales, ou silhouette.
///
/// ## Trois états, et l'app n'en a que deux sur iPhone
///
/// Relevé par la session iOS le 10 décembre 2026 : en barre latérale, l'app
/// fait **photo → initiales → silhouette** ; en barre d'onglets, seulement
/// **photo → silhouette**.
///
/// Ce n'est pas un oubli, c'est une contrainte de plateforme : *une barre
/// d'onglets veut une `Image`, pas une vue*, et des initiales demandent un
/// texte sur un cercle. Lui en donner ne produit pas une erreur — ça produit
/// un onglet **sans icône du tout**.
///
/// ==Le web n'a pas cette contrainte, donc les trois états valent partout.
/// On est alors en avance sur l'app, pas conforme à elle== — et c'est dit
/// plutôt que découvert.
///
/// ## La géométrie vient de l'app, le `cover` est la seule chose qui compte
///
/// `PortraitDOnglet` rend à **26 pt**, en cercle, avec `max` des deux
/// rapports d'échelle — c'est-à-dire `object-fit: cover`. Avec `contain`, une
/// photo non carrée laisserait des bords vides dans le rond.
///
/// La taille est en `em` et non en pixels : elle suit la taille du texte,
/// comme tout le reste chez l'app. *Une icône qui ne grandit pas avec son
/// texte casse à l'endroit où l'on en a le plus besoin.*
#[component]
fn SidebarAccount() -> impl IntoView {
    let profile = Resource::new(|| (), |_| async { crate::api::my_profile().await });

    view! {
        <Suspense fallback=|| {
            view! {
                <Icon name="compte" filled=true />
                <span class="truncate">{crate::interface::lang::t("Compte")}</span>
            }
        }>
            {move || {
                let loaded = profile.get().and_then(Result::ok).flatten();
                let Some(p) = loaded else {
                    // Sans compte, la silhouette — c'est l'état par défaut de
                    // l'app aussi, et il ne promet rien.
                    return view! {
                        <Icon name="compte" filled=true />
                        <span class="truncate">{crate::interface::lang::t("Compte")}</span>
                    }
                        .into_any();
                };
                let name = p.bar_name();
                // The same `Avatar` as the identity card in the account sheet:
                // one place decides photo, initials or glyph.
                view! {
                    <crate::interface::design::Avatar profile=p size="size-[1.6em]" />
                    <span class="truncate">{name}</span>
                }
                    .into_any()
            }}
        </Suspense>
    }
}

/// La navigation de la liseuse, dans ses deux formes.
///
/// Une seule déclaration rend les deux : la même liste, deux habillages, choisis
/// par une requête média. Deux composants auraient deux listes à tenir
/// d'accord — et c'est la forme de défaut que ce dépôt a payée le plus souvent.
#[component]
pub fn ReaderNavigation() -> impl IntoView {
    // **Un seul état pour les deux formes**, comme `TabView(.sidebarAdaptable)`
    // chez l'app : ce n'est pas une barre qui disparaît et une autre qui
    // paraît, c'est la même navigation, pliée.
    //
    // Il part du **défaut** des deux côtés — le serveur ne voit pas le
    // stockage, et prétendre le contraire ferait un désaccord d'hydratation.
    // C'est le patron du dialogue d'ouverture et du bouton « aA ».
    let fallback = RwSignal::new(Collapse::Expanded);
    provide_context(CollapseState(fallback));

    // **Le compte s'ouvre en feuille, fourni ici et pas plus bas.** La rangée
    // « Compte » de la barre et la feuille sont deux **frères** dans cette
    // vue ; un contexte ne descend qu'aux enfants de celui qui le fournit.
    // Fourni par la feuille, la rangée ne le trouverait pas — et elle
    // retomberait en silence sur la navigation, ce qui marche, mais n'est pas
    // la feuille. ==Un contexte fourni par un frère est un contexte absent,
    // et son absence se lit comme un comportement normal.==
    crate::interface::pages::provide_account();

    Effect::new(move |_| fallback.set(crate::interface::fallback::read()));

    // L'attribut va sur la **racine**, pas sur la barre : c'est le gabarit de
    // page et le pied qui lisent le creux, et ils ne sont pas nos descendants.
    //
    // ==Un état que trois composants doivent voir ne se passe pas de l'un à
    // l'autre : il se pose là où les trois regardent déjà.== La feuille y lit
    // `--bar-laterale`, et personne n'a besoin de connaître `Collapse`.
    Effect::new(move |_| {
        let state = fallback.get();
        #[cfg(feature = "hydrate")]
        {
            if let Some(root) = web_sys::window()
                .and_then(|f| f.document())
                .and_then(|d| d.document_element())
            {
                match state.attribute() {
                    Some(value) => {
                        let _ = root.set_attribute("data-barre", value);
                    }
                    None => {
                        let _ = root.remove_attribute("data-barre");
                    }
                }
            }
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = state;
    });

    // Et l'attribut se retire en quittant la liseuse — même règle que la peau
    // et la fonte : le laisser traîner décalerait les pages de l'édition d'une
    // colonne qui n'existe pas chez elles.
    on_cleanup(|| {
        #[cfg(feature = "hydrate")]
        if let Some(root) = web_sys::window()
            .and_then(|f| f.document())
            .and_then(|d| d.document_element())
        {
            let _ = root.remove_attribute("data-barre");
        }
    });

    view! {
        <Show when=move || fallback.get() == Collapse::Expanded>
            <Sidebar />
        </Show>
        <Show when=move || fallback.get() == Collapse::Collapsed>
            <TabCapsule />
        </Show>
        <TabBar />
        // La feuille du compte — la *form sheet* de l'iPad. Elle se place en
        // `fixed`, donc sa place ici ne décide de rien ; et son corps n'est
        // monté qu'à la première ouverture, pour que le serveur ne paie pas
        // un aller-retour au backend sur chaque page pour un compte que
        // personne n'a ouvert.
        <crate::interface::pages::AccountSheet />
    }
}

/// **Le bord de la barre, qu'on tire pour la redimensionner** — comme sur
/// iPadOS, demandé par Gloire le 10 décembre 2026.
///
/// ## Un séparateur, au sens d'ARIA
///
/// `role="separator"` focalisable, avec sa valeur et ses bornes : c'est le
/// patron du *window splitter*. Un lecteur d'écran l'annonce « séparateur,
/// 280 », et les flèches le déplacent de 16 px — `Début` et `Fin` le mènent aux
/// bornes. ==Un geste qui n'existe qu'à la souris n'existe pas pour tout le
/// monde.==
///
/// ## La largeur se pose sans passer par un signal
///
/// Le style en ligne s'écrit **dans le gestionnaire**, au moment du geste.
/// Le passer par un `Effect` ferait courir sa première exécution avec la
/// valeur du serveur — 280 — avant que le stockage ne soit lu : un éclair à
/// la largeur par défaut, à chaque chargement. Le signal ne sert qu'à ARIA.
///
/// Et il part du défaut des deux côtés, corrigé après l'hydratation : le
/// serveur ne voit pas le stockage, et une valeur différente dans le HTML
/// tuerait l'hydratation. C'est le patron du repli, deux cents lignes plus haut.
#[component]
fn SidebarHandle() -> impl IntoView {
    use crate::interface::fallback::{
        clamp, read_width, write_width, DEFAULT_WIDTH, MAX_WIDTH, MIN_WIDTH,
    };

    let width = RwSignal::new(DEFAULT_WIDTH);
    Effect::new(move |_| {
        if let Some(saved) = read_width() {
            width.set(saved);
        }
    });
    let en_cours = StoredValue::new(false);

    let apply = move |px: u32| {
        width.set(px);
        #[cfg(feature = "hydrate")]
        {
            use leptos::wasm_bindgen::JsCast;
            if let Some(root) = web_sys::window()
                .and_then(|f| f.document())
                .and_then(|d| d.document_element())
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let _ = root
                    .style()
                    .set_property("--sidebar-open", &format!("{px}px"));
            }
        }
    };

    // Pendant le geste, tout le document prend le curseur et cesse de
    // sélectionner : le pointeur sort vite d'une poignée de 12 px, et sans ça
    // il traînerait une sélection de texte sur toute la page.
    let mark_gesture = move |active: bool| {
        #[cfg(feature = "hydrate")]
        if let Some(root) = web_sys::window()
            .and_then(|f| f.document())
            .and_then(|d| d.document_element())
        {
            let classes = root.class_list();
            let _ = if active {
                classes.add_1("redimensionne")
            } else {
                classes.remove_1("redimensionne")
            };
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = active;
    };

    view! {
        <div
            role="separator"
            aria-orientation="vertical"
            aria-label=crate::interface::lang::t("Largeur de la barre latérale")
            aria-valuemin=MIN_WIDTH
            aria-valuemax=MAX_WIDTH
            aria-valuenow=move || width.get()
            tabindex="0"
            // 12 px de prise, à cheval sur le bord : un trait d'un pixel ne
            // s'attrape pas, ni au doigt ni à la souris.
            class="absolute inset-y-0 -end-1.5 z-10 w-3 cursor-col-resize touch-none \
                   focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
            on:pointerdown=move |event: leptos::ev::PointerEvent| {
                if event.button() != 0 {
                    return;
                }
                event.prevent_default();
                en_cours.set_value(true);
                mark_gesture(true);
                #[cfg(feature = "hydrate")]
                {
                    use leptos::wasm_bindgen::JsCast;
                    // La capture garde le geste même quand le pointeur quitte
                    // la poignée — ce qu'il fait au premier millimètre.
                    if let Some(target) = event
                        .current_target()
                        .and_then(|c| c.dyn_into::<web_sys::Element>().ok())
                    {
                        let _ = target.set_pointer_capture(event.pointer_id());
                    }
                }
            }
            on:pointermove=move |event: leptos::ev::PointerEvent| {
                if en_cours.get_value() {
                    // La barre part du bord gauche de la fenêtre : la position
                    // du pointeur *est* la largeur.
                    apply(clamp(f64::from(event.client_x())));
                }
            }
            on:pointerup=move |_| {
                if en_cours.get_value() {
                    en_cours.set_value(false);
                    mark_gesture(false);
                    write_width(width.get_untracked());
                }
            }
            on:pointercancel=move |_| {
                if en_cours.get_value() {
                    en_cours.set_value(false);
                    mark_gesture(false);
                    write_width(width.get_untracked());
                }
            }
            on:keydown=move |event: leptos::ev::KeyboardEvent| {
                let current_width = f64::from(width.get_untracked());
                let target = match event.key().as_str() {
                    "ArrowLeft" => clamp(current_width - 16.0),
                    "ArrowRight" => clamp(current_width + 16.0),
                    "Home" => MIN_WIDTH,
                    "End" => MAX_WIDTH,
                    _ => return,
                };
                // `Début` et `Fin` feraient défiler la page.
                event.prevent_default();
                apply(target);
                write_width(target);
            }
        ></div>
    }
}

/// L'état du repli, partagé entre la barre et sa capsule.
///
/// Un contexte plutôt qu'un prop : les deux formes et le bouton sont des
/// descendants de `ReaderNavigation`, donc de la même portée réactive.
/// ==Un signal traverse mal une frontière de composant quand les deux n'ont
/// pas la même durée de vie== — ici ils l'ont, et c'est ce qui rend le
/// contexte sûr là où un prop l'avait été moins pour le chemin.
#[derive(Clone, Copy)]
struct CollapseState(RwSignal<Collapse>);

/// Le bouton qui plie et déplie, à la place que l'app lui donne.
#[component]
fn CollapseButton() -> impl IntoView {
    let CollapseState(fallback) = use_context::<CollapseState>()?;

    Some(view! {
        <button
            type="button"
            class="pressed hover-lift flex size-9 items-center justify-center rounded-full \
                   text-ink-soft hover:text-ink"
            // Le libellé dit **ce que le geste fera**, pas l'état courant :
            // « Replier » quand elle est ouverte. Un lecteur d'écran annonce
            // alors une action, pas un constat.
            aria-label=move || match fallback.get() {
                Collapse::Expanded => "Replier la navigation",
                Collapse::Collapsed => "Déplier la navigation",
            }
            aria-expanded=move || (fallback.get() == Collapse::Expanded).to_string()
            on:click=move |_| {
                let next = fallback.get().toggled();
                fallback.set(next);
                crate::interface::fallback::write(next);
            }
        >
            <Icon name="barre" filled=false />
        </button>
    })
}

/// Vrai quand ce chemin est dans cette destination.
///
/// Le préfixe suivi d'une barre, ou le chemin exact — la même règle que
/// `is_reader`, et pour la même raison : `/fr/webappnt-ils` commencerait
/// par `/fr/webapp`.
fn is_on_page(path: &str, destination: &str) -> bool {
    let path = path.trim_end_matches('/');
    path == destination || path.starts_with(&format!("{destination}/"))
}

/// La barre latérale — au-delà de `lg`.
///
/// **264 px, la largeur idéale du Mac** (`RacineMac.largeurDeBarreParDefaut`).
/// Elle est en `rem` et non en pixels : sur le web, la taille de police par
/// défaut du lecteur joue le rôle du facteur d'interface, et une barre figée
/// tronquerait « Toledot Adam ve-Chavah » au cran suivant — le défaut que le
/// Mac a payé et corrigé.
#[component]
fn Sidebar() -> impl IntoView {
    // **Le chemin se lit ici, il ne se reçoit pas.**
    //
    // Il arrivait en prop, depuis `ReadingPage`. Avec `#[prop(into)]`, la
    // conversion crée un signal **possédé par la portée de l'appelant** — donc
    // par la page. À la navigation, la page est détruite, et les closures
    // d'attribut de la barre le relisent : panic, WASM mort, plus un onglet ne
    // répond.
    //
    // C'est ce que l'auteur a vu — « au bout d'un moment la nav de la tabbar se
    // fige » —, et « au bout d'un moment » voulait dire *à la quatrième
    // navigation*. Le banc l'a nommé en une ligne : *« you tried to access a
    // reactive value … but it has already been disposed »*, défini à
    // `into_reactive_value.rs:17`.
    //
    // `use_location()` rend le mémo du **routeur**, qui vit aussi longtemps que
    // l'application. Rien n'est créé, donc rien ne peut être détruit.
    //
    // > Un signal traverse mal une frontière de composant quand les deux n'ont
    // > pas la même durée de vie. La barre survit aux pages ; son chemin doit
    // > venir de ce qui survit aussi.
    let path = leptos_router::hooks::use_location().pathname;
    // Chaque navigation dépose la place courante sous son onglet.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| remember_place(&path.get()));
    // **Deux ressources et non une.** Le plan est le même pour tout le monde
    // et se met en cache au bord ; la position appartient au lecteur et ne
    // doit jamais y entrer. Les fondre rendrait le plan incachable pour gagner
    // un aller-retour.
    //
    // Ni l'une ni l'autre n'est `blocking` : la barre n'est pas ce qu'on vient
    // chercher, et retarder le premier octet du texte pour peindre une
    // navigation inverserait les priorités.
    let plan = Resource::new(|| (), |_| async { crate::api::table_of_contents().await });
    let position = Resource::new(|| (), |_| async { crate::api::my_position().await });
    // Créé ici, à la portée de la barre, et non dans la boucle des rayons : la
    // barre survit aux pages, et ce qu'elle lit doit leur survivre aussi.
    let register = crate::interface::design::register();

    view! {
        <nav
            aria-label=crate::interface::lang::t("La liseuse")
            // `chrome-d-app` : voir « Les interactions d'une app » dans la
            // feuille. Les barres sont hors du conteneur `ecran-app`, donc la
            // règle ne les atteindrait pas — et un glissement sur les onglets
            // sélectionnerait « Qahal Bible Lexique ».
            class="app-chrome glass glass--bar fixed inset-y-0 start-0 z-40 hidden \
                   w-[var(--sidebar)] flex-col border-e border-hairline px-3 py-5 lg:flex"
        >
            <SidebarHandle />
            // **Pas de marque en tête — l'app n'en porte aucune.**
            //
            // Elle y était depuis septembre, et l'argument tenait : c'est la
            // porte vers l'édition, et la convention la plus ancienne du web.
            // L'auteur a tranché autrement le 10 décembre 2026, devant les
            // deux barres côte à côte : « en plus regarde en haut pas de logo
            // donc aligne-toi ».
            //
            // ==Ce que la marque faisait ici est fait ailleurs depuis
            // octobre== : le pied du site est rendu sous la webapp, et sa
            // marque mène à l'accueil. Une sortie qui existe deux fois n'est
            // pas deux sorties — c'est une qui se répète, et celle du haut
            // coûtait 36 % de la largeur de la barre.
            //
            // À sa place, ce que l'app met : **le bouton de repli**, en haut à
            // droite de la barre.
            <div class="mb-4 flex justify-end px-1">
                <CollapseButton />
            </div>

            // **Le signet, avant les lieux.** Il se tait sans compte et sans
            // rien de lu — il n'y a alors rien à reprendre, et le dire serait
            // un reproche.
            <Suspense fallback=|| ()>
                {move || Suspend::new(async move {
                    match position.await {
                        Ok(Some(p)) => {
                            let place = format!("{}:{}", p.chapter_title, p.verse);
                            view! {
                                <A
                                    href=crate::interface::lang::href(&crate::domain::paths::unit_path_with_verses(
                                        crate::interface::tree::current_tree(),
                                        &p.book_id,
                                        &p.chapter_id,
                                        &p.verse.to_string(),
                                    ))
                                    attr:class="pressed--row hover-lift flex items-center gap-2.5 rounded-full px-3 py-2 system-font text-[1.0625rem] label-ink [&>svg]:text-accent no-underline"
                                >
                                    <Icon name="signet" filled=true />
                                    // **Ni renvoi à droite, ni écart dessous** — la
                                    // ligne de l'app ne porte que son libellé, et
                                    // elle tombe au même pas que les autres. Le
                                    // passage reste dans le titre de la ligne,
                                    // pour qui le survole ou l'entend lire.
                                    <span class="flex-1 truncate" title=place>{crate::interface::lang::t("Reprendre")}</span>
                                </A>
                            }
                                .into_any()
                        }
                        _ => ().into_any(),
                    }
                })}
            </Suspense>

            <ul class="m-0 flex list-none flex-col gap-0.5 p-0">
                {DESTINATIONS
                    .iter()
                    .map(|destination| {
                        // **Recomposé à chaque rendu, et sans signal.** Le
                        // segment est fixe, l'arbre ne l'est pas : une bascule
                        // d'habillage change la racine sous les mêmes onglets.
                        // La closure relit `path`, qui vient du routeur et
                        // vit aussi longtemps que l'application.
                        let segment = destination.segment;
                        let here = move || {
                            let tree = path.with(|c| {
                                crate::domain::reading::Tree::from_path(c)
                                    .unwrap_or(crate::domain::reading::Tree::CANONICAL)
                            });
                            format!("{}/{segment}", tree.root())
                        };
                        // **Pas de `Signal::derive` ici**, et ça a coûté la
                        // navigation entière.
                        //
                        // Il en portait un, créé **dans la boucle de rendu** :
                        // il appartenait donc à la portée réactive du moment.
                        // À la navigation, cette portée est détruite — et les
                        // closures d'attribut, elles, sont réévaluées. Elles
                        // lisaient alors un signal disposé :
                        //
                        //     panicked at reactive_graph/traits.rs:394
                        //     you tried to access a reactive value … but it
                        //     has already been disposed
                        //     RuntimeError: Unreachable code should not be
                        //     executed
                        //
                        // Le WASM meurt, et **plus aucun onglet ne répond**.
                        // C'est ce que l'auteur a vu — « au bout d'un moment
                        // la nav de la tabbar se fige » — et « au bout d'un
                        // moment » veut dire *à la quatrième navigation*.
                        //
                        // `path` vient du routeur et vit aussi longtemps que
                        // l'application : le relire directement dans chaque
                        // closure ne crée rien qui puisse être détruit. Un
                        // signal intermédiaire n'économisait qu'un appel de
                        // fonction sur une comparaison de chaînes.
                        let active = move || is_on_page(&path.get(), &here());
                        view! {
                            <li>
                                // **La capsule choisie est en accent, pas en
                                // aubergine.** L'aubergine est la marque, qui
                                // ne suit aucun thème par construction : sur
                                // une nuit la capsule se lisait, sur du
                                // parchemin elle disparaissait sous son libellé
                                // doré. C'est le défaut du massif de l'accueil,
                                // un étage plus bas.
                                //
                                // **La classe se calcule en une fois**, et non
                                // par une suite de `class=(…)` : passés à un
                                // composant plutôt qu'à une balise, ces
                                // conditionnels ne s'appliquent pas — ils ne
                                // produisent aucune erreur, seulement une
                                // capsule qui ne se peint jamais.
                                <A
                                    // **La place retenue, pas la racine.**
                                    // Un onglet qu'on retrouve doit rendre ce
                                    // qu'on y avait laissé — c'est ce que fait
                                    // une `NavigationStack` par onglet, et
                                    // c'est la moitié qu'un navigateur laisse
                                    // reproduire.
                                    //
                                    // Lue à chaque rendu, donc à chaque
                                    // navigation : une valeur figée au montage
                                    // renverrait à la place d'il y a trois
                                    // écrans.
                                    href=move || crate::interface::lang::href(&remembered_place(&here()))
                                    attr:aria-current=move || active().then_some("page")
                                    attr:class=move || {
                                        // `presse--line` et non `presse` :
                                        // une ligne pleine largeur qui cède de
                                        // trois pour cent est une embardée.
                                        // C'est `ONTPresse(echelle: 0.985)`,
                                        // que l'app nomme `.ontLigne`.
                                        let base = "pressed--row hover-lift flex items-center \
                                                    gap-2.5 rounded-full px-3 py-2 system-font \
                                                    text-[1.0625rem] no-underline";
                                        // **L'aplat de marque, pas l'accent
                                        // voilé.** Relevé dans le Swift le
                                        // 10 décembre 2026, après que l'auteur
                                        // a mis les deux barres côte à côte sur
                                        // iPad : `brandInk` en fond, `onBrand`
                                        // en texte. Le site peignait un voile
                                        // d'accent à 15 % cerclé d'un filet —
                                        // une pastille, là où l'app pose une
                                        // capsule pleine.
                                        //
                                        // ==Un état qui se dit par un voile se
                                        // lit comme un survol ; un état qui se
                                        // dit par un aplat se lit comme un
                                        // choix.==
                                        //
                                        // Et l'icône **n'est dorée que sur les
                                        // lignes qu'on n'a pas choisies.** Sur
                                        // iPad, `.sidebarAdaptable` peint le
                                        // symbole avec la teinte de l'app et le
                                        // libellé en encre ; une fois la ligne
                                        // choisie, les deux prennent l'encre de
                                        // l'aplat. Le Mac, lui, les met à la
                                        // même couleur dans les deux cas — deux
                                        // plateformes, deux règles, et c'est
                                        // l'iPad qu'on compare ici.
                                        if active() {
                                            format!(
                                                "{base} bar-selection label-ink \
                                                 [&>svg]:text-accent"
                                            )
                                        } else {
                                            format!(
                                                "{base} label-ink [&>svg]:text-accent"
                                            )
                                        }
                                    }
                                >
                                    <Icon name=destination.symbol filled=true />
                                    {crate::interface::lang::t(destination.name)}
                                </A>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>

            // **Le corpus, en rayons dépliables.** Il défile, lui — et c'est
            // tout l'enjeu du compte épinglé juste en dessous : sur soixante-
            // dix livres, une dernière section mettrait « Vous » hors de vue.
            //
            // `min-h-0` sur la boîte qui défile : dans une colonne flex, un
            // enfant ne descend pas sous la taille de son contenu sans ça, et
            // la barre déborderait au lieu de défiler.
            <div class="-me-1 mt-5 min-h-0 flex-1 overflow-y-auto pe-1">
                <Suspense fallback=|| ()>
                    {move || Suspend::new(async move {
                        let Ok(collections) = plan.await else {
                            return ().into_any();
                        };
                        collections
                            .into_iter()
                            .filter_map(|collection| {
                                // **Seulement les corpus qui ont un livre à
                                // proposer**, mot pour mot la règle de l'app :
                                // un en-tête « Berit Hadashah » suivi de rien
                                // annoncerait un rayon vide.
                                let books: Vec<_> = collection
                                    .sections
                                    .iter()
                                    .flat_map(|s| s.books.iter())
                                    .filter(|l| l.written)
                                    .map(|l| (l.id.clone(), (l.title.clone(), l.short.clone()), l.french.clone()))
                                    .collect();
                                if books.is_empty() {
                                    return None;
                                }
                                Some(
                                    view! {
                                        <details open class="sidebar-shelf mb-2 group">
                                            // L'en-tête est **nettement plus
                                            // petit que ses lignes**, et c'est
                                            // une correction que l'app a payée :
                                            // au corps de ses lignes, il cessait
                                            // d'être un en-tête — « Kenesset » se
                                            // lisait comme un livre de plus.
                                            <summary class="hover-lift flex cursor-pointer list-none items-center gap-2 rounded-full px-3 py-1.5 system-font text-[1.0625rem] label-ink-header marker:content-['']">
                                                // Le registre vaut ici comme
                                                // dans le sommaire — la barre
                                                // de l'iPad et du Mac le suit
                                                // depuis #488.
                                                <span class="flex-1 truncate">
                                                    {
                                                        let (ont, french) = (collection.title, collection.french);
                                                        move || register.get().title(&ont, &french)
                                                    }
                                                </span>
                                                // Le témoin est **toujours
                                                // visible**, comme sur l'iPad —
                                                // le Mac ne l'a que parce qu'il
                                                // l'a dessiné.
                                                <svg
                                                    aria-hidden="true"
                                                    viewBox="0 0 12 12"
                                                    class="shelf-chevron size-2.5 shrink-0 group-open:rotate-0 -rotate-90"
                                                    fill="none"
                                                    stroke="currentColor"
                                                    stroke-width="2.2"
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                >
                                                    <path d="M2.5 4.5 6 8l3.5-3.5" />
                                                </svg>
                                            </summary>
                                            <ul class="m-0 mt-0.5 flex list-none flex-col p-0">
                                                {books
                                                    .into_iter()
                                                    .enumerate()
                                                    .map(|(rank, (id, ont, french))| {
                                                        // Le nom ONT est de
                                                        // l'hébreu : le jeton
                                                        // (ONTBibleApp#705).
                                                        let ont_is_title_hebrew = Signal::derive({
                                                            let french = french.clone();
                                                            move || !register.get().french_is_title(&french)
                                                        });
                                                        view! {
                                                            // Le rang règle le
                                                            // décalage de la
                                                            // cascade
                                                            // (`.rayon-de-barre`).
                                                            <li style:--rank=rank.to_string()>
                                                                // **L'icône tient
                                                                // l'aplomb**, et ce
                                                                // n'est pas qu'un
                                                                // ornement porté de
                                                                // l'app.
                                                                //
                                                                // Sans elle, le titre
                                                                // d'un livre commence
                                                                // là où commence
                                                                // l'**icône** des
                                                                // destinations, donc
                                                                // à gauche de leurs
                                                                // libellés : un
                                                                // sous-niveau
                                                                // paraissait moins
                                                                // en retrait que son
                                                                // rayon. Relevé en
                                                                // regardant les bords
                                                                // l'un sous l'autre
                                                                // sur une capture —
                                                                // rien dans le code
                                                                // ne le dit, et la
                                                                // session macOS avait
                                                                // prévenu que c'est
                                                                // le seul contrôle
                                                                // qui l'attrape.
                                                                <A
                                                                    href=crate::interface::lang::href(&crate::domain::paths::book(
                                                                        crate::interface::tree::current_tree(),
                                                                        &id,
                                                                    ))
                                                                    attr:class="pressed--row hover-lift flex items-center gap-2.5 rounded-full py-1.5 px-3 system-font text-[1.0625rem] label-ink [&>svg]:text-accent no-underline"
                                                                >
                                                                    <Icon name="feuillets" />
                                                                    <span
                                                                        class="truncate"
                                                                        class=("hebrew-latin", move || ont_is_title_hebrew.get())
                                                                    >
                                                                        {move || {
                                                                            let (title, short) = &ont;
                                                                            register
                                                                                .get()
                                                                                .book_title(title, short.as_deref(), &french)
                                                                        }}
                                                                    </span>
                                                                </A>
                                                            </li>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </ul>
                                        </details>
                                    }
                                    .into_any(),
                                )
                            })
                            .collect_view()
                            .into_any()
                    })}
                </Suspense>
            </div>

            // **Le compte va en bas, épinglé, hors du défilement.**
            //
            // C'est la place qu'Apple Music lui donne, et la session macOS a
            // donné la raison : *le compte n'est pas une destination parmi les
            // livres, c'est qui regarde.* Sur un corpus complet, une dernière
            // section le mettrait à soixante-dix livres de là.
            // `mt-auto` a disparu : le corpus au-dessus prend désormais la
            // place restante, donc il n'y a plus rien à pousser vers le bas.
            // Le laisser ferait deux prétendants à l'espace libre.
            <div class="border-t border-hairline/60 pt-4 mt-4">
                <A
                    href=crate::interface::lang::href(&crate::domain::paths::account(
                        crate::interface::tree::current_tree(),
                    ))
                    attr:class="pressed--row hover-lift flex items-center gap-2.5 rounded-full px-3 py-2 system-font text-[1.0625rem] text-ink [&>svg]:text-accent no-underline"
                    // **Sur iPad, la ligne du compte ouvre une feuille, pas
                    // un onglet** — `RootView`, `LigneDuCompte` en
                    // `tabViewSidebarBottomBar`. Cette barre n'existe qu'à
                    // `lg` et au-delà ; l'onglet du bas, en dessous, navigue.
                    //
                    // Le `href` reste : un clic du milieu, ⌘-clic ou un
                    // navigateur sans JavaScript ouvrent la page du compte,
                    // qui est aussi l'adresse du retour OAuth.
                    on:click=move |event: leptos::ev::MouseEvent| {
                        if event.button() != 0
                            || event.meta_key()
                            || event.ctrl_key()
                            || event.shift_key()
                            || event.alt_key()
                        {
                            return;
                        }
                        if crate::interface::pages::open_account() {
                            event.prevent_default();
                        }
                    }
                >
                    <SidebarAccount />
                </A>
            </div>
        </nav>
    }
}

/// **Où l'on en était dans chaque onglet.**
///
/// ## Ce qu'un navigateur n'a pas
///
/// iOS donne une `NavigationStack` **par onglet** : on descend Bible → Bereshit
/// → chapitre, on passe au Lexique, on revient à la Bible — et l'on est encore
/// dans le chapitre. Un navigateur n'a qu'**une** pile, partagée, et un onglet
/// y ramène toujours à sa racine.
///
/// On ne peut pas lui rendre de vraies piles, et il ne faut pas essayer :
/// rejouer une pile par-dessus celle du navigateur ferait deux histoires, dont
/// le bouton « précédent » ne saurait plus laquelle dérouler.
///
/// ## Ce qui se reproduit, et c'est la moitié qui compte
///
/// **Revenir où l'on était.** L'onglet mène au dernier chemin visité sous lui,
/// pas à sa racine — c'est le comportement qu'on remarque, et son absence est
/// ce que l'auteur a senti en demandant « des stacks par tab ».
///
/// Ce qu'on ne reproduit pas, et il faut le dire : le « précédent » du
/// navigateur reste **chronologique**, il ne remonte pas la pile de l'onglet
/// courant. Sur iOS ce geste est un chevron dans la barre ; ici c'est le fil
/// d'Ariane et la pastille de renvoi, qui remontent bien l'arborescence.
///
/// ## `sessionStorage` et non `localStorage`
///
/// Une position dans un onglet vaut pour **une session de lecture**. Retrouver
/// au réveil le chapitre où l'on était il y a trois jours serait du « Reprendre »
/// — qui existe, qui est explicite, et qui passe par le compte.
#[cfg(feature = "hydrate")]
fn remember_place(path: &str) {
    // **L'arbre vient du chemin retenu**, pas du contexte : cette fonction est
    // appelée depuis un effet, hors de tout rendu, et la clé doit désigner
    // l'onglet de l'arbre où l'on était — pas celui où l'on sera.
    let Some(tree) = crate::domain::reading::Tree::from_path(path) else {
        return;
    };
    let Some(root) = DESTINATIONS
        .iter()
        .map(|d| d.path(tree))
        .find(|root| is_on_page(path, root))
    else {
        return;
    };
    if let Some(storage) = web_sys::window().and_then(|f| f.session_storage().ok().flatten()) {
        let _ = storage.set_item(&format!("ont.onglet.{root}"), path);
    }
}

/// Le dernier chemin visité sous cet onglet, ou sa racine.
#[cfg(feature = "hydrate")]
fn remembered_place(root: &str) -> String {
    web_sys::window()
        .and_then(|f| f.session_storage().ok().flatten())
        .and_then(|m| m.get_item(&format!("ont.onglet.{root}")).ok().flatten())
        .filter(|path| path.starts_with(root))
        .unwrap_or_else(|| root.to_string())
}

/// Côté serveur, un onglet mène à sa racine : il n'y a pas de session.
#[cfg(not(feature = "hydrate"))]
fn remembered_place(root: &str) -> String {
    root.to_string()
}

/// La forme repliée : une capsule d'onglets, en haut.
///
/// ## Ce n'est pas la barre du bas remontée
///
/// Celle du bas existe parce qu'il n'y a pas de place pour une colonne sous
/// `lg`. Celle-ci existe parce qu'un lecteur a **choisi** de rendre sa place
/// au texte. Les deux portent les mêmes destinations et se ressemblent, et
/// c'est tout ce qu'elles partagent : l'une est une contrainte d'écran,
/// l'autre une décision.
///
/// ==Deux formes qui se ressemblent pour deux raisons différentes ne se
/// factorisent pas : le jour où l'une bouge, on ne saurait plus laquelle des
/// deux raisons a bougé avec elle.==
///
/// Elle ne paraît qu'au-delà de `lg` — en dessous, la barre du bas tient déjà
/// ce rôle, et deux capsules d'onglets à l'écran seraient deux fois la même
/// proposition.
#[component]
fn TabCapsule() -> impl IntoView {
    let path = leptos_router::hooks::use_location().pathname;

    view! {
        <nav
            class="app-chrome glass glass--capsule rise fixed inset-x-0 top-3 z-40 mx-auto hidden \
                   w-fit max-w-[calc(100vw-2rem)] items-center gap-1 rounded-full \
                   border border-hairline/50 p-1 lg:flex"
            aria-label=crate::interface::lang::t("Navigation de la liseuse")
        >
            // Le bouton d'abord, à la place que l'app lui donne quand elle est
            // repliée : en tête de la capsule, pas au bout.
            <CollapseButton />

            {DESTINATIONS
                .iter()
                .map(|destination| {
                    let segment = destination.segment;
                    // Même règle que la barre : le segment est fixe, l'arbre
                    // ne l'est pas, et rien de réactif ne se crée dans une
                    // boucle de rendu.
                    let here = move || {
                        let tree = path.with(|c| {
                            crate::domain::reading::Tree::from_path(c)
                                .unwrap_or(crate::domain::reading::Tree::CANONICAL)
                        });
                        format!("{}/{segment}", tree.root())
                    };
                    let active = move || path.with(|c| is_on_page(c, &here()));
                    view! {
                        <A
                            href=move || crate::interface::lang::href(&remembered_place(&here()))
                            attr:aria-current=move || active().then_some("page")
                            attr:class=move || {
                                let base = "pressed hover-lift flex items-center gap-2 rounded-full \
                                            px-3 py-1.5 font-heading text-sm no-underline";
                                if active() {
                                    format!(
                                        "{base} tab-pill text-ink-strong \
                                         [&>svg]:text-accent"
                                    )
                                } else {
                                    format!(
                                        "{base} text-ink [&>svg]:text-accent hover:text-ink"
                                    )
                                }
                            }
                        >
                            <Icon name=destination.symbol filled=true />
                            {crate::interface::lang::t(destination.name)}
                        </A>
                    }
                })
                .collect_view()}
        </nav>
    }
}

/// La barre d'onglets — en dessous de `lg`.
///
/// ## Une capsule qui flotte, pas une bande collée
///
/// Le premier jet était une bande pleine largeur, bord à bord, comme les
/// barres d'onglets d'avant. Relevé sur la capture de l'app : c'est une
/// **capsule**, encartée de chaque côté, posée au-dessus du contenu, avec un
/// filet très fin et une ombre basse.
///
/// La différence n'est pas cosmétique. Une bande bord à bord **ferme** la page :
/// elle dit que le contenu s'arrête là. Une capsule flotte **sur** le contenu,
/// qui continue de courir dessous — ce qui est vrai, puisqu'on défile encore.
///
/// ## L'onglet choisi porte sa propre capsule
///
/// Et c'est ce qui manquait le plus : la couleur seule ne suffit pas à dire
/// « vous êtes ici » sur cinq entrées de même poids. L'app pose un fond
/// arrondi sous l'onglet actif, et met son symbole **et** son libellé dans
/// l'encre de la marque.
///
/// C'est la règle de l'accentuation, une pièce plus loin : *semi-gras **et**
/// coloré — la couleur seule ne suffit pas, un lecteur daltonien ne verrait
/// rien.* Ici c'est le fond qui tient le rôle du semi-gras.
///
/// ## `env(safe-area-inset-bottom)` n'est pas une politesse
///
/// Sans lui, la capsule se pose sur la barre d'accueil d'un iPhone, où le
/// geste de retour prend le toucher en premier.
#[component]
fn TabBar() -> impl IntoView {
    // **Le chemin se lit ici, il ne se reçoit pas.**
    //
    // Il arrivait en prop, depuis `ReadingPage`. Avec `#[prop(into)]`, la
    // conversion crée un signal **possédé par la portée de l'appelant** — donc
    // par la page. À la navigation, la page est détruite, et les closures
    // d'attribut de la barre le relisent : panic, WASM mort, plus un onglet ne
    // répond.
    //
    // C'est ce que l'auteur a vu — « au bout d'un moment la nav de la tabbar se
    // fige » —, et « au bout d'un moment » voulait dire *à la quatrième
    // navigation*. Le banc l'a nommé en une ligne : *« you tried to access a
    // reactive value … but it has already been disposed »*, défini à
    // `into_reactive_value.rs:17`.
    //
    // `use_location()` rend le mémo du **routeur**, qui vit aussi longtemps que
    // l'application. Rien n'est créé, donc rien ne peut être détruit.
    //
    // > Un signal traverse mal une frontière de composant quand les deux n'ont
    // > pas la même durée de vie. La barre survit aux pages ; son chemin doit
    // > venir de ce qui survit aussi.
    let path = leptos_router::hooks::use_location().pathname;
    // **Under `lg` the account is a view, not a dialog** (`sheet.rs`), so its
    // tab is the one chosen while it is open. The router cannot say so: the
    // sheet writes its address over the page it was opened from, and the bar
    // kept « Bible » lit on « Compte » (Gloire, 25 December 2026).
    let account = use_context::<crate::interface::pages::AccountOpen>().map(|open| open.0);
    // Chaque navigation dépose la place courante sous son onglet.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| remember_place(&path.get()));
    view! {
        <nav
            aria-label=crate::interface::lang::t("La liseuse")
            class="app-chrome tab-bar pointer-events-none fixed inset-x-0 bottom-0 z-40 flex justify-center px-4 pb-3 lg:hidden"
            style="padding-bottom: calc(0.75rem + env(safe-area-inset-bottom))"
        >
            <ul class="glass glass--capsule pointer-events-auto m-0 flex w-full max-w-md list-none items-stretch justify-around gap-1 rounded-full border border-hairline/50 p-1">
                {DESTINATIONS
                    .iter()
                    .chain(std::iter::once(&ACCOUNT))
                    .map(|destination| {
                        // **Recomposé à chaque rendu, et sans signal.** Le
                        // segment est fixe, l'arbre ne l'est pas : une bascule
                        // d'habillage change la racine sous les mêmes onglets.
                        // La closure relit `path`, qui vient du routeur et
                        // vit aussi longtemps que l'application.
                        let segment = destination.segment;
                        let here = move || {
                            let tree = path.with(|c| {
                                crate::domain::reading::Tree::from_path(c)
                                    .unwrap_or(crate::domain::reading::Tree::CANONICAL)
                            });
                            format!("{}/{segment}", tree.root())
                        };
                        // Même raison qu'en barre latérale, quatre cents lignes
                        // plus haut : rien de réactif ne se crée dans une
                        // boucle de rendu, sans quoi la navigation le détruit
                        // et les attributs le relisent.
                        let beneath = move || is_on_page(&path.get(), &here());
                        // **L'onglet du compte ouvre la feuille**, comme la ligne de
                        // la barre latérale — demandé par Gloire le 10 décembre
                        // 2026 : il n'y a plus de page du compte à servir. Les
                        // autres onglets naviguent toujours. Le `href` reste, pour
                        // un appui long, un nouvel onglet, ou l'absence de
                        // JavaScript — l'adresse ouvre alors la feuille d'elle-même.
                        let is_account = destination.segment == ACCOUNT.segment;
                        let active = move || match account {
                            Some(open) if is_account => open.get(),
                            Some(open) => !open.get() && beneath(),
                            None => beneath(),
                        };
                        view! {
                            <li class="flex-1">
                                <A
                                    on:click=move |event: leptos::ev::MouseEvent| {
                                        if event.button() != 0
                                            || event.meta_key()
                                            || event.ctrl_key()
                                            || event.shift_key()
                                            || event.alt_key()
                                        {
                                            return;
                                        }
                                        if is_account {
                                            if crate::interface::pages::open_account() {
                                                event.prevent_default();
                                            }
                                            return;
                                        }
                                        // The tab the account was opened from: its
                                        // page is still there, underneath. Closing
                                        // gives it back where it was; the router
                                        // would see no change of address.
                                        if let Some(open) = account {
                                            if open.get_untracked() && untrack(beneath) {
                                                event.prevent_default();
                                                open.set(false);
                                            }
                                        }
                                    }
                                    // **La place retenue, pas la racine.**
                                    // Un onglet qu'on retrouve doit rendre ce
                                    // qu'on y avait laissé — c'est ce que fait
                                    // une `NavigationStack` par onglet, et
                                    // c'est la moitié qu'un navigateur laisse
                                    // reproduire.
                                    //
                                    // Lue à chaque rendu, donc à chaque
                                    // navigation : une valeur figée au montage
                                    // renverrait à la place d'il y a trois
                                    // écrans.
                                    href=move || crate::interface::lang::href(&remembered_place(&here()))
                                    attr:aria-current=move || active().then_some("page")
                                    // Le libellé est **sous** le symbole et en
                                    // très petit, comme chez l'app : un symbole
                                    // seul se devine mal, un libellé seul prend
                                    // toute la place.
                                    attr:class=move || {
                                        // **En casse normale, pas en capitales
                                        // espacées.** Les capitales sont la
                                        // voix du site — les œils-de-bœuf, les
                                        // titres de section. L'app écrit
                                        // « Bible », « Lexique », et c'est ce
                                        // qu'un lecteur reconnaît d'un
                                        // appareil à l'autre.
                                        //
                                        // Et à cette taille elles coûtent : une
                                        // capitale espacée se lit moins vite
                                        // qu'un bas de casse, et cette barre se
                                        // lit du coin de l'œil.
                                        // `onglet` porte la bascule — voir la
                                        // feuille. Pas de `transition-colors`
                                        // de Tailwind : il poserait sa propre
                                        // durée et sa propre courbe par-dessus
                                        // celles du ressort.
                                        let base = "tab flex flex-col items-center gap-1 \
                                                    rounded-full px-1 py-1.5 font-heading \
                                                    text-[11.5px] leading-none no-underline";
                                        if active() {
                                            format!("{base} bg-ink/10 text-brand-ink")
                                        } else {
                                            format!("{base} text-ink-soft")
                                        }
                                    }
                                >
                                    <Icon name=destination.symbol filled=true />
                                    {crate::interface::lang::t(destination.name)}
                                </A>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </nav>
    }
}

/// Le compte, qui est une destination de la barre d'onglets et un épinglé de la
/// barre latérale.
///
/// Déclaré à part parce que sa **place** diffère selon la forme — et c'est
/// justement ce que la barre latérale dit de lui.
const ACCOUNT: Destination = Destination {
    segment: "account",
    name: "Compte",
    symbol: "compte",
};

/// L'ouverture — la montagne qu'un trait de lumière révèle.
///
/// ## Elle est rendue par le serveur, et retirée avant d'être peinte
///
/// Le réflexe est de la monter côté navigateur, après avoir vérifié qu'on ne
/// l'a pas déjà vue. Ça ne peut pas marcher : la page s'afficherait d'abord,
/// puis l'ouverture la recouvrirait — une ouverture qui arrive après ce qu'elle
/// ouvre.
///
/// Elle est donc **toujours** dans le HTML du serveur, et le script de
/// l'en-tête la retire immédiatement quand la session l'a déjà vue. Même
/// mécanique que la peau, et pour la même raison : ce qui doit être vrai avant
/// la première peinture ne peut pas attendre l'hydratation.
///
/// ## Une fois par session, pas une fois par visite
///
/// `sessionStorage` et non `localStorage` : l'ouverture dit qu'on entre. Elle a
/// sa place quand on ouvre un onglet, pas quand on revient de la page d'à côté
/// — et elle doit revenir le lendemain, faute de quoi elle n'existerait que
/// pour les lecteurs qui vident leur cache.
///
/// ## Elle ne retarde rien
///
/// Elle est `fixed` par-dessus : la page est rendue, lisible et indexable
/// dessous pendant qu'elle joue. Un moteur de recherche ne la voit pas, et un
/// lecteur qui la traverse trouve la page déjà là.
#[component]
pub fn Opening() -> impl IntoView {
    view! {
        <div class="opening" aria-label=crate::interface::lang::t("La Bible ONT") role="img">
            <div class="opening-brand">
                // La montagne dans la pénombre — elle est là depuis le premier
                // instant, elle ne s'allume pas. C'est ce qui fait qu'on lit un
                // objet révélé plutôt qu'une forme qui apparaît.
                <div class="opening-dark"></div>
                <div class="opening-rise"></div>
                // La partie éclairée : une bande qui traverse, masquée par la
                // même montagne. Sa lueur est son propre `drop-shadow`, donc la
                // lumière quitte la silhouette sans jamais la dupliquer.
                <div class="opening-light">
                    <div class="opening-band"></div>
                </div>
            </div>
        </div>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::{is_on_page, ACCOUNT, DESTINATIONS};

    /// Chaque destination mène à une route qui existe, **dans les deux arbres**.
    ///
    /// Sans ça, une barre de navigation mène à un 404 — et une barre est la
    /// pièce qu'on touche sans regarder.
    ///
    /// Le relevé porte sur les deux racines depuis que le site en sert deux :
    /// une destination déclarée d'un seul côté paraîtrait juste tant qu'on reste
    /// dans son arbre, et casserait à la bascule — c'est-à-dire au moment où
    /// personne ne regarde la barre.
    #[test]
    fn every_destination_has_its_route() {
        use crate::domain::reading::Tree;

        let app = include_str!("../app.rs");
        // The edition was retired on 23 December 2026: only the webapp serves.
        for tree in [Tree::Webapp] {
            for destination in DESTINATIONS.iter().chain(std::iter::once(&ACCOUNT)) {
                let path = destination.path(tree);
                let expected = path
                    .trim_start_matches('/')
                    .split('/')
                    // The language prefix is `LangSegment` since 24 December
                    // 2026: one route answers for the seven languages.
                    .map(|s| match s {
                        "fr" => "LangSegment".to_string(),
                        s => format!("StaticSegment(\"{s}\")"),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                assert!(
                    app.contains(&expected),
                    "la navigation mène à {path} — aucune route ne le déclare ({expected})"
                );
            }
        }
    }

    /// Les destinations portent un **segment**, jamais un chemin.
    ///
    /// C'est ce qui leur permet d'exister dans les deux arbres. Un `/` dans un
    /// segment voudrait dire qu'on a recopié un chemin, et la barre de
    /// l'édition mènerait alors dans l'app.
    #[test]
    fn destination_is_a_segment() {
        for destination in DESTINATIONS.iter().chain(std::iter::once(&ACCOUNT)) {
            assert!(
                !destination.segment.contains('/'),
                "« {} » est un chemin, pas un segment",
                destination.segment
            );
        }
    }

    #[test]
    fn prefix_does_not_overflow() {
        assert!(is_on_page("/fr/webapp/bereshit", "/fr/webapp"));
        assert!(is_on_page("/fr/webapp", "/fr/webapp"));
        assert!(!is_on_page("/fr/webappnt-ils", "/fr/webapp"));
        assert!(!is_on_page("/fr/lexicon", "/fr/webapp"));
    }
}
