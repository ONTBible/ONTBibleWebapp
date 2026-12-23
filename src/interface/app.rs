use leptos::prelude::*;
use leptos_meta::{provide_meta_context, HashedStylesheet, MetaTags};
use leptos_router::{
    components::{Route, Router, Routes},
    ParamSegment, SsrMode, StaticSegment,
};

use crate::interface::design::{image, Button, Footer, Hero};
use crate::interface::head::{Head, ORIGIN};
use crate::interface::pages::{
    Accessibility, Account, Administration, Application, Book, Chuqqot, Entry, Highlights, Home,
    Lexicon, Negations, Part, Passage, Privacy, Profile, Pronunciation, Qahal, Read, Search,
    Settings, Support, Terms, Why,
};
use crate::interface::tree::under_tree;

/// L'enveloppe HTML rendue par le serveur.
///
/// `lang="fr"` n'est pas décoratif : il décide de la césure, des guillemets et
/// de la voix qu'emploiera un lecteur d'écran.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="fr">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />
                // La barre du navigateur sur mobile prend le fond de la page —
                // sinon le chrome coupe la nuit en deux.
                <meta name="theme-color" content="#18090D" />
                <meta name="apple-mobile-web-app-title" content="La Bible ONT" />

                // Deux favicons, et l'ordre compte : un navigateur qui comprend
                // le SVG prend le vecteur, net à toute densité ; les autres
                // retombent sur le PNG.
                <link rel="icon" href=image("logomark.svg") type="image/svg+xml" />
                <link rel="icon" href=image("montagne-512.png") sizes="512x512" />
                // L'icône d'écran d'accueil est **opaque** : iOS ne gère pas la
                // transparence d'une icône, il la remplit de noir. La montagne
                // dorée sur transparence y deviendrait une tache sur un carré
                // noir.
                <link rel="apple-touch-icon" href=image("touch-icon.png") />

                // Le manifeste : c'est lui qui donne à Android le nom, l'icône
                // et la couleur de l'app installée. Sans lui, « Ajouter à
                // l'écran d'accueil » ne pose qu'un raccourci de navigateur,
                // sans nom propre et ouvert dans un onglet.
                <link rel="manifest" href="/manifest.webmanifest" />

                // Les fontes du corps sont demandées dès le premier octet du
                // HTML plutôt qu'à la découverte de la feuille de style : sans
                // ça, le texte s'affiche en fonte de repli puis saute.
                //
                // `r#as` et non `as_`. Sur un élément écrit en clair dans
                // `view!`, Leptos recopie le nom de l'attribut **tel quel** : il
                // ne traduit pas le souligné final. La balise sortait donc avec
                // un `as_="font"` que le navigateur ignore, et il le disait —
                // « <link rel=preload> cannot have the empty string as `as`
                // value ». Le preload ne servait à rien depuis le premier jour,
                // ce qui est précisément le contraire de ce que ces trois
                // lignes de commentaire promettent.
                //
                // `attr:as` ne marche pas davantage : il sort littéralement
                // lui aussi. `as` est un mot-clé de Rust, et l'échappement est
                // celui de Rust — `r#`.
                <link
                    rel="preload"
                    href="/fontes/Jost-Regular.woff2"
                    // `attr:as` et non `as_` : `as` est un mot-clé de Rust, et
                    // le raccourci `as_` n'est **pas** traduit par le macro —
                    // il sort tel quel dans le HTML. Le navigateur voyait donc
                    // un preload sans type de ressource et le refusait :
                    // « <link rel=preload> cannot have the empty string as
                    // `as` value ». La fonte n'était pas préchargée du tout,
                    // c'est-à-dire exactement ce que cette balise existe pour
                    // faire.
                    r#as="font"
                    type="font/woff2"
                    crossorigin="anonymous"
                />

                // La feuille de style est déclarée **ici**, dans l'enveloppe, et
                // non dans `App` : `HashedStylesheet` a besoin des options, qui
                // n'existent que de ce côté. Elle y écrit le nom avec son
                // empreinte — `ontbible.<empreinte>.css` — au lieu d'un nom fixe
                // qu'un navigateur garderait en cache par-dessus une refonte.
                <HashedStylesheet options=options.clone() id="leptos" />

                <StructuredEntry />
                <SkinBeforeFirstRender />

                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body class="page-grain min-h-screen">
                <App />
            </body>
        </html>
    }
}

/// Pose la peau du lecteur **avant** que la page n'existe.
///
/// ## Pourquoi un script, et pourquoi dans l'en-tête
///
/// Le thème vit dans le stockage du navigateur, que le serveur ne voit pas :
/// il rend donc toujours `mystique`, le défaut du site. Un lecteur qui a choisi
/// `parchemin` recevrait une nuit d'aubergine, puis du papier une fois le WASM
/// hydraté — un éclair de noir sur une page claire, sur **chaque** navigation.
///
/// Un script synchrone dans l'en-tête bloque l'analyse du document : il
/// s'exécute avant que `<body>` n'existe, donc avant la première peinture.
/// L'attribut est posé, la feuille s'applique dessus, et rien ne clignote.
///
/// C'est le seul script en clair de tout le site, et il ne fait que ça —
/// quatorze lignes, aucune dépendance, aucune requête.
///
/// ## Un cookie aurait été l'autre voie, et on l'a écartée
///
/// Lu côté serveur, il rendrait le bon thème dès le premier octet, script
/// compris. Il coûte une écriture d'en-tête sur une réponse que les pages ne
/// composent pas, un aller-retour de plus pour le poser, et une donnée du
/// lecteur qui voyage à chaque requête. Le reste des réglages est déjà dans
/// `localStorage` (§8 bis) ; une seconde mémoire pour un seul champ aurait
/// deux états à tenir d'accord.
///
/// ## Les quatre noms viennent du type, pas d'une liste écrite ici
///
/// `Theme::attribute` est la seule table. Une liste recopiée dans ce script
/// laisserait passer un thème renommé — l'attribut ne correspondrait plus, le
/// filtre le refuserait, et le lecteur retomberait sur le défaut sans qu'aucune
/// erreur ne le dise.
#[component]
fn SkinBeforeFirstRender() -> impl IntoView {
    view! { <script inner_html=skin_script()></script> }
}

/// Le script lui-même, séparé du composant pour qu'une épreuve puisse le lire.
///
/// Les deux tables qu'il porte — les quatre thèmes, les trois préfixes de la
/// liseuse — sont **engendrées** depuis `Theme::ALL` et `LA_LISEUSE`. Une
/// entrée ajoutée d'un côté ne peut pas manquer de l'autre.
///
/// Ce qui *peut* diverger est la **façon de comparer** : la condition de chemin
/// est écrite deux fois, ici en JavaScript et dans `is_reader` en Rust,
/// faute de pouvoir appeler la seconde depuis l'en-tête d'une page. C'est la
/// seule duplication de tout ce mécanisme, et `le_script_reprend_les_trois_
/// clauses_de_la_regle` en garde la forme.
fn skin_script() -> String {
    use crate::domain::reading::{Font, HebrewFont, Theme, Tree};

    let known = Theme::ALL
        .iter()
        .map(|theme| format!("'{}'", theme.attribute()))
        .collect::<Vec<_>>()
        .join(",");
    // **Les deux racines, depuis l'énumération.** `LA_LISEUSE` portait une
    // table de préfixes ; elle disait la même chose que `Tree`, et deux tables
    // qui disent la même chose finissent par en dire deux différentes.
    let reader = Tree::ALL
        .iter()
        .map(|tree| format!("'{}'", tree.root()))
        .collect::<Vec<_>>()
        .join(",");
    let fonts = Font::ALL
        .iter()
        .map(|font| format!("'{}'", font.attribute()))
        .collect::<Vec<_>>()
        .join(",");
    // The two Hebrew settings (ONTBibleApp#796): the corpus may only take the
    // faces that hold the teʿamim, the interface any of the nine.
    let hebrew_fonts = |fonts: &[HebrewFont]| {
        fonts
            .iter()
            .map(|font| format!("'{}'", font.attribute()))
            .collect::<Vec<_>>()
            .join(",")
    };
    let corpus_hebrew = hebrew_fonts(&HebrewFont::FOR_CORPUS);
    let interface_hebrew = hebrew_fonts(&HebrewFont::ALL);
    let (lower, upper, default_value) = (
        Theme::MIN_BODY_SIZE,
        Theme::MAX_BODY_SIZE,
        Theme::DEFAULT_BODY_SIZE,
    );
    let (line_lower, line_upper, line_default) = (
        Theme::MIN_LINE_SPACING,
        Theme::MAX_LINE_SPACING,
        Theme::DEFAULT_LINE_SPACING,
    );
    // **La largeur de la barre, avant la première peinture.** Lue après
    // l'hydratation seulement, une barre retenue à 360 s'ouvrirait à 280 puis
    // sauterait — et le texte avec elle, puisque son retrait suit. Les bornes
    // viennent de `fallback`, jamais recopiées ici : une valeur hors bornes est
    // ignorée, comme `read_width` l'ignore.
    let (sidebar_min, sidebar_max) = (
        crate::interface::fallback::MIN_WIDTH,
        crate::interface::fallback::MAX_WIDTH,
    );

    // `try` sur tout : `localStorage` **lève** quand le site est bloqué —
    // navigation privée stricte, cookies refusés — et une exception ici
    // arrêterait l'analyse de l'en-tête. La page partirait sans sa feuille.
    //
    // **Les deux réglages ne se posent pas pareil, et ce n'est pas une
    // inattention.** La peau est bornée à la liseuse : posée ailleurs, elle
    // mettrait du parchemin sous un massif d'aubergine. La taille, elle, se
    // pose partout — `--reading` n'est lue que par `.liseuse`, qui n'existe
    // que dans la liseuse. Une valeur inerte hors de son lieu n'a pas besoin
    // d'être bornée, et la borner coûterait une seconde condition à tenir
    // d'accord avec la première.
    // **La taille du texte d'iOS, comme l'app la suit.** Mesuré le 10 décembre
    // 2026 au simulateur : `font: -apple-system-body` rend 17 px au réglage par
    // défaut, 23 au plus grand cran ordinaire, 53 au plus grand d'accessibilité
    // — la table de Dynamic Type pour `body`. Ce document disait qu'aucun
    // réglage système ne remonte jusqu'au web ; Safari en remonte un.
    //
    // On n'en prend que le **rapport** à 17, appliqué aux 16 px de la racine :
    // au défaut il vaut 1, et le site est identique au pixel près. Poser la
    // police système telle quelle l'aurait grossi de 6 % pour tout le monde.
    //
    // **Sur écran tactile seulement.** Le Safari du Mac comprend aussi
    // `-apple-system-body`, et y rend 13 px : sans la garde, le site
    // rétrécirait d'un quart sur tous les Mac. Un `try` à part : un stockage
    // bloqué plus bas ne doit pas priver de cette mesure.
    //
    // C'est la seconde échelle de l'app qui se multiplie au curseur du corps
    // (`--reading`), comme le Dynamic Type s'y multiplie là-bas.
    format!(
        "try{{if(matchMedia('(pointer: coarse)').matches&&\
         CSS.supports('font','-apple-system-body')){{\
         var s=document.createElement('div');s.style.font='-apple-system-body';\
         document.documentElement.appendChild(s);\
         var t=parseFloat(getComputedStyle(s).fontSize);s.remove();\
         if(t>0){{var k=Math.min(Math.max(t/17,0.75),3.2);\
         if(k!==1)document.documentElement.style.fontSize=(k*100)+'%';}}}}\
         }}catch(e){{}}\
         try{{var o=JSON.parse(localStorage.getItem('ont.lecture')||'{{}}'),\
         r=document.documentElement,n=+o.corps;\
         if(n>={lower}&&n<={upper})r.style.setProperty('--reading-scale',n/{default_value});\
         var g=+o.interligne;\
         if(g>={line_lower}&&g<={line_upper})\
         r.style.setProperty('--line-spacing',1.68+(g-{line_default})/10);\
         if(o.coupure===!0)r.style.setProperty('--hyphenation','auto');\
         var p=location.pathname.replace(/\\/+$/,''),L=[{reader}],d=0;\
         for(var i=0;i<L.length;i++)if(p===L[i]||p.indexOf(L[i]+'/')===0)d=1;\
         if(d){{var c=[{known}];\
         if(c.indexOf(o.theme)>=0)r.setAttribute('data-theme',o.theme);\
         var f=[{fonts}];\
         if(f.indexOf(o.fonte)>=0)r.setAttribute('data-fonte',o.fonte);\
         if([{corpus_hebrew}].indexOf(o.hebreu_texte)>=0)\
         r.setAttribute('data-hebreu-texte',o.hebreu_texte);\
         if([{interface_hebrew}].indexOf(o.hebreu_interface)>=0)\
         r.setAttribute('data-hebreu-interface',o.hebreu_interface);}}\
         var C=/(^|;\\s*)ont\\.habillage=/.test(document.cookie),\
         H=o.habillage||'auto',\
         A=H==='edition'?L[0]:H==='application'?L[1]:\
         (matchMedia('(min-width: 64rem)').matches?L[0]:L[1]);\
         document.cookie='ont.habillage='+A.slice(4)+\
         ';path=/;max-age=31536000;samesite=lax';\
         if(d&&!C){{var Q=p;\
         for(var j=0;j<L.length;j++)if(p===L[j]||p.indexOf(L[j]+'/')===0)\
         Q=A+p.slice(L[j].length);\
         if(Q!==p)location.replace(Q+location.search+location.hash);}}\
         if(sessionStorage.getItem('ont.entre'))\
         r.classList.add('already-entered');\
         else sessionStorage.setItem('ont.entre','1');\
         }}catch(e){{}}\
         try{{var b=+localStorage.getItem('ont.barre.largeur');\
         if(b>={sidebar_min}&&b<={sidebar_max})\
         document.documentElement.style.setProperty('--sidebar-open',b+'px');\
         }}catch(e){{}}"
    )
}

/// Ce qu'un moteur de recherche comprend du site sans le lire.
///
/// `Book` et non `WebSite` : l'objet de ce domaine est une traduction, pas une
/// entreprise. C'est ce qui permet à un moteur de la relier à son auteur et à
/// son corpus public plutôt que de la classer comme une page parmi d'autres.
#[component]
fn StructuredEntry() -> impl IntoView {
    let entry = format!(
        r#"{{"@context":"https://schema.org","@type":"Book",
"name":"La Bible ONT","alternateName":"מקרא הקדם",
"inLanguage":"fr","bookFormat":"https://schema.org/EBook","url":"{ORIGIN}",
"author":{{"@type":"Person","name":"Gloire Bikouta"}},
"about":"Restitution française du corpus hébreu et araméen antique fondée sur l'ontologie hébraïque fonctionnelle.",
"sameAs":["https://github.com/ONTBible/ONTBibleTranslation","https://github.com/ONTBible"]}}"#
    );

    view! { <script type="application/ld+json" inner_html=entry></script> }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    // **Ici et pas dans les pages**, bien que la peau ne vaille que sur la
    // liseuse : c'est `ReaderSkin` — montée par `ReadingPage` — qui la
    // borne, et elle a besoin que le signal existe déjà quand elle se monte.
    //
    // Les pages de corpus continuent de l'appeler pour leurs propres niveaux de
    // texte ; la fonction est idempotente et leur rend ce signal-ci.
    crate::interface::design::provide_preferences();

    view! {
        <Router>
            // **L'arbre courant, posé une fois.** Tout ce qui compose une
            // adresse le lit ici plutôt que d'interroger le routeur soi-même :
            // une dépendance au routeur qui traverse trente composants est
            // trente endroits où un rendu isolé s'arrête.
            {
                crate::interface::tree::provide_tree();
                // Ce qu'un navigateur fait gratuitement en chargeant un
                // document, un routeur doit le refaire à la main : sans lui, on
                // touche « Lexique » au bas d'un chapitre de vingt-deux mille
                // pixels et l'on arrive au milieu du lexique.
                //
                // **Dans ce bloc, et non en composant.** Écrit en composant
                // rendant un fragment vide, il a tué l'hydratation — un
                // composant qui ne rend rien occupe quand même une place dans
                // le comptage des marqueurs. ==Ce qui ne rend rien ne doit pas
                // se rendre.==
                crate::interface::defilement::scroll_to_top();
                // Les raccourcis de l'app macOS — `raccourcis.rs`. Une fonction
                // et non un composant, pour la même raison.
                crate::interface::shortcuts::listen_to_keyboard();
            }
            <crate::interface::design::DirectionTracker />
            // Le segment de langue est délibéré (§4) : il épargne une migration
            // le jour d'une édition anglaise, et il ne coûte que trois
            // caractères. C'est `main.rs` qui envoie « / » vers « /fr ».
            // Pas d'en-tête ici : `Hero` le porte, pour que l'ouverture
            // soit une seule unité qui remplit l'écran. Les pages sans
            // ouverture — les légales, l'erreur — posent le leur.
            // **L'en-tête du site sous l'arbre de l'édition.**
            //
            // Il est rendu **ici et pas dans `ReadingPage`**, et ce n'est pas
            // une préférence de rangement : mesuré le 30 septembre 2026, posé
            // là-bas il rompt l'hydratation à `bloc.rs:106`, parce que cette
            // racine gouverne déjà le pied sous la condition voisine.
            //
            // ==Un second rendu d'un composant que la racine gouverne déjà est
            // un désaccord qui attend son tour.==
            //
            // Les pages hors arbre — l'accueil, « Le pourquoi » — portent le
            // leur : `Hero` pour la première, la page elle-même pour les
            // autres. D'où la double condition : une page de liseuse **et**
            // l'arbre de l'édition.
            // **L'en-tête du site, sous l'arbre de l'édition seulement.**
            //
            // Rendu **ici et pas dans `ReadingPage`** : mesuré le 30
            // septembre 2026, posé là-bas il rompt l'hydratation à
            // `bloc.rs:106`, parce que cette racine gouverne déjà le pied
            // sous une condition voisine.
            //
            // ==Un second rendu d'un composant que la racine gouverne déjà
            // est un désaccord qui attend son tour.==
            //
            // Avant `<main>`, et pas après : un en-tête posé sous le contenu
            // casse l'ordre du document, et un lecteur d'écran le lit en
            // dernier.
            //
            // Les pages hors arbre portent le leur — `Hero` pour l'accueil,
            // la page elle-même pour les légales. D'où la double condition :
            // une page de liseuse **et** l'arbre de l'édition.
            <Show when=move || under_tree(crate::domain::reading::Tree::Reader).get()>
                <crate::interface::design::Header />
            </Show>
            <main id="contenu">
                <Routes fallback=NotFound>
                    // `SsrMode::Async` : le serveur attend le verset du jour et
                    // rend la page entière d'un bloc.
                    //
                    // Par défaut, Leptos diffuse en flux — il envoie la page
                    // sans la carte, puis la pousse dans un `<template>` après
                    // `</html>`, et du JavaScript la remet à sa place. C'est
                    // bon pour une application ; c'est faux ici. Sans
                    // JavaScript, la carte n'existait pas, et un moteur de
                    // recherche ne la voyait pas non plus.
                    //
                    // Le coût est le temps d'analyse du vivier — mesurable en
                    // microsecondes, puisqu'il est en mémoire.
                    // ## `/admin`, à la racine et sans préfixe de langue
                    //
                    // Toutes les autres routes vivent sous `fr` ou `en`,
                    // parce qu'elles portent du contenu traduit. Celle-ci
                    // n'en porte pas : c'est un tableau de bord, et le mettre
                    // sous `/fr` promettrait un `/en/admin` qui n'existera
                    // jamais.
                    //
                    // Conséquence voulue : elle n'a **pas de sélecteur de
                    // thème**, donc elle rend toujours en `mystique`, où l'or
                    // de la marque est à 10,42:1 au lieu de 3,12:1 sur fond
                    // clair. La dette du dépôt est évitée par construction, et
                    // non par vigilance.
                    <Route path=StaticSegment("admin") view=Administration />
                    <Route path=StaticSegment("fr") view=Home ssr=SsrMode::Async />
                    <Route path=(StaticSegment("fr"), StaticSegment("why")) view=Why />
                    <Route path=(StaticSegment("fr"), StaticSegment("app")) view=Application />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("what-ont-is-not"))
                        view=Negations
                    />
                    // La page de l'auteur est **retirée jusqu'à sa relecture**.
                    //
                    // Son texte est un premier jet écrit d'après une source
                    // privée, et le document de reprise est formel : rien de
                    // cette page ne doit être mis en ligne avant qu'il l'ait
                    // relue. Le composant reste dans `pages/auteur.rs` — c'est
                    // la route qui manque, pas le travail.
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("privacy"))
                        view=Privacy
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("terms"))
                        view=Terms
                    />
                    // L'adresse d'assistance qu'exige la fiche App Store, et
                    // qu'Apple refuse quand elle pointe une page d'accueil.
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("support"))
                        view=Support
                    />
                    // L'« Accessibility URL » de l'étiquette d'accessibilité
                    // d'Apple — un champ facultatif de la fiche App Store, qui
                    // affiche publiquement le lien. Les neuf cases de
                    // l'étiquette sont un contrat **binaire** ; cette page est
                    // le seul endroit où les nuances se disent.
                    //
                    // Elle doit donc exister **avant** que l'URL soit collée
                    // dans App Store Connect : un lien mort sur la fiche serait
                    // pire que le champ laissé vide — c'est la règle du badge
                    // App Store du §8 quinquies, rejouée un cran plus loin.
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("accessibility"))
                        view=Accessibility
                    />

                    // ── L'arbre « liseuse » ───────────────────────────────────
                    //
                    // Toutes en `SsrMode::Async`, et c'est la même raison que
                    // pour le verset du jour : ces pages **sont** leurs
                    // données. En flux, le serveur enverrait une page vide
                    // suivie du texte dans un `<template>` — invisible sans
                    // JavaScript, et invisible pour la messagerie qui prépare
                    // l'aperçu d'un lien partagé.
                    //
                    // L'ordre compte : Leptos apparie la première route qui
                    // convient, donc la plus précise passe avant la plus
                    // générale — `part` et `pronunciation` avant le
                    // paramètre qui les avalerait.
                    //
                    // ## Onze routes, écrites deux fois
                    //
                    // Les deux arbres portent **les mêmes pages** sous deux
                    // racines. Elles sont écrites en toutes lettres et non
                    // engendrées par une macro, pour deux raisons :
                    //
                    // - `StaticSegment` demande un littéral, donc une boucle
                    //   sur `Tree::ALL` ne compilerait pas ;
                    // - une macro rendrait ce fichier **illisible au `grep`**,
                    //   et trois épreuves du dépôt le lisent comme du texte —
                    //   `static_routes_precede_the_book_route` et
                    //   `every_destination_has_its_route` les premières.
                    //
                    // La symétrie est donc tenue par une épreuve —
                    // `both_trees_carry_the_same_routes` — et non par
                    // la discipline : ==une redondance qu'aucune mesure ne
                    // garde finit par cesser d'en être une.==
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("bible"))
                        view=Read
                        ssr=SsrMode::Async
                    />
                    // **Avant celle du livre, et l'ordre compte.** Sans quoi
                    // `/fr/liseuse/bible/partie` ressemble à un livre nommé
                    // « partie ». Aucun identifiant de livre n'est un mot
                    // français — ce sont des translittérations de l'hébreu.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("bible"),
                            StaticSegment("part"),
                            ParamSegment("partie"),
                        )
                        view=Part
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("bible"),
                            ParamSegment("livre"),
                        )
                        view=Book
                        ssr=SsrMode::Async
                    />
                    // La route des liens partagés depuis l'app. Voir
                    // `interface::association`.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("bible"),
                            ParamSegment("livre"),
                            ParamSegment("unite"),
                        )
                        view=Passage
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("qahal"))
                        view=Qahal
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("chuqqot"))
                        view=Chuqqot
                        ssr=SsrMode::Async
                    />
                    // Le compte, et les réglages qui en dépendent. Les trois
                    // routes qui *agissent* — aller, retour, partir — restent
                    // dans `main.rs`, hors des arbres : elles écrivent des
                    // cookies, et `/fr/compte/retour` est l'adresse déclarée
                    // chez Google et GitHub.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("account"),
                            StaticSegment("reading"),
                        )
                        view=Settings
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("account"))
                        view=Account
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("account"),
                            StaticSegment("highlights"),
                        )
                        view=Highlights
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("account"),
                            StaticSegment("profile"),
                        )
                        view=Profile
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("search"),
                        )
                        view=Search
                        ssr=SsrMode::Async
                    />
                    // `pronunciation` avant le lemme, même piège que `part`.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("lexicon"),
                            StaticSegment("pronunciation"),
                        )
                        view=Pronunciation
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("reader"),
                            StaticSegment("lexicon"),
                            ParamSegment("lemme"),
                        )
                        view=Entry
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("reader"), StaticSegment("lexicon"))
                        view=Lexicon
                        ssr=SsrMode::Async
                    />

                    // ── L'arbre « webapp » ───────────────────────────────────
                    //
                    // Le jumeau du bloc ci-dessus, segment pour segment. La
                    // symétrie est éprouvée, pas confiée à la relecture.
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("webapp"), StaticSegment("bible"))
                        view=Read
                        ssr=SsrMode::Async
                    />
                    // **Avant celle du livre, et l'ordre compte.** Sans quoi
                    // `/fr/webapp/bible/partie` ressemble à un livre nommé
                    // « partie ». Aucun identifiant de livre n'est un mot
                    // français — ce sont des translittérations de l'hébreu.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("webapp"),
                            StaticSegment("bible"),
                            StaticSegment("part"),
                            ParamSegment("partie"),
                        )
                        view=Part
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("webapp"),
                            StaticSegment("bible"),
                            ParamSegment("livre"),
                        )
                        view=Book
                        ssr=SsrMode::Async
                    />
                    // La route des liens partagés depuis l'app. Voir
                    // `interface::association`.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("webapp"),
                            StaticSegment("bible"),
                            ParamSegment("livre"),
                            ParamSegment("unite"),
                        )
                        view=Passage
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("webapp"), StaticSegment("qahal"))
                        view=Qahal
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("webapp"), StaticSegment("chuqqot"))
                        view=Chuqqot
                        ssr=SsrMode::Async
                    />
                    // Le compte, et les réglages qui en dépendent. Les trois
                    // routes qui *agissent* — aller, retour, partir — restent
                    // dans `main.rs`, hors des arbres : elles écrivent des
                    // cookies, et `/fr/compte/retour` est l'adresse déclarée
                    // chez Google et GitHub.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("webapp"),
                            StaticSegment("account"),
                            StaticSegment("reading"),
                        )
                        view=Settings
                        ssr=SsrMode::Async
                    />
                    // **Async comme la Bible, qu'elle rend désormais** : l'adresse du
                    // compte n'a plus de page à elle, elle ouvre la feuille par-dessus
                    // la Bible. En rendu par flux, la `Head` de la Bible, posée dans un
                    // `Suspense`, arriverait après coup.
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("webapp"), StaticSegment("account"))
                        view=Account
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("webapp"),
                            StaticSegment("account"),
                            StaticSegment("highlights"),
                        )
                        view=Highlights
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("webapp"),
                            StaticSegment("account"),
                            StaticSegment("profile"),
                        )
                        view=Profile
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("webapp"),
                            StaticSegment("search"),
                        )
                        view=Search
                        ssr=SsrMode::Async
                    />
                    // `pronunciation` avant le lemme, même piège que `part`.
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("webapp"),
                            StaticSegment("lexicon"),
                            StaticSegment("pronunciation"),
                        )
                        view=Pronunciation
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(
                            StaticSegment("fr"),
                            StaticSegment("webapp"),
                            StaticSegment("lexicon"),
                            ParamSegment("lemme"),
                        )
                        view=Entry
                        ssr=SsrMode::Async
                    />
                    <Route
                        path=(StaticSegment("fr"), StaticSegment("webapp"), StaticSegment("lexicon"))
                        view=Lexicon
                        ssr=SsrMode::Async
                    />

                </Routes>
            </main>
            // **Le pied appartient à l'édition, pas à la webapp.**
            //
            // Il n'avait aucune condition et se posait donc sous la liseuse —
            // « La Bible ONT / Webapp · Lexique » sous la barre d'onglets, ce
            // qu'aucune app ne fait. `Header` avait été retiré en ne le rendant
            // pas dans `ReadingPage` ; le pied, lui, est rendu ici, donc
            // partout.
            //
            // La condition est le **compteur de la peau**, pas une table de
            // chemins : c'est la même question — *reste-t-il une page de
            // liseuse à l'écran ?* — et deux tables à tenir d'accord finissent
            // toujours par diverger.
            // **Le pied est partout. Corrigé le 2 octobre 2026.**
            //
            // Il s'effaçait sous la webapp, au motif qu'« aucune app ne met
            // "La Bible ONT / Liseuse · Lexique" sous une barre d'onglets ».
            // C'est vrai d'une app — et une app **est** le site entier, alors
            // que la webapp en est une partie. Elle n'avait donc **aucune
            // sortie** : l'accueil, « Le pourquoi », les pages légales
            // devenaient injoignables autrement qu'en tapant l'adresse.
            //
            // Le seul chemin restant était la marque en tête de la barre
            // latérale — `hidden lg:flex`, donc **absent sur téléphone**, et
            // muet partout ailleurs : une marque ne dit pas « accueil ».
            //
            // ==Une ressemblance qu'on porte jusqu'à retirer une sortie n'est
            // plus une ressemblance, c'est une impasse.== L'auteur l'a dit
            // ainsi : *« je n'ai aucun moyen de retourner à la home page
            // autrement que par l'URL, donc il faut ramener le footer »*.
            //
            // Rendu sans condition plutôt que sous un second `<Show>` : ce
            // fichier a payé deux pannes d'hydratation le 30 septembre, et la
            // forme la plus sûre est celle qui ne branche pas. Le dégagement
            // sous les barres est posé par le pied lui-même.
            <Footer />
        </Router>
    }
}

/// La page absente.
///
/// Elle s'ouvre comme les autres — c'est la seule chose qui la distingue d'une
/// erreur de serveur. Quelqu'un qui tombe dessus doit reconnaître le site
/// immédiatement, sinon il croit s'être trompé de domaine.
///
/// Elle ne s'excuse pas et ne propose pas un plan du site : elle ramène à
/// l'accueil, qui est la seule chose utile à qui s'est perdu. Et elle demande à
/// ne pas être indexée — une page d'erreur dans les résultats d'un moteur ne
/// sert personne.
#[component]
fn NotFound() -> impl IntoView {
    view! {
        <Head
            title="Page introuvable"
            description="Cette page n'existe pas."
            path="/fr"
            no_index=true
        />

        <Hero subdued=true>
            <p class="text-sm uppercase tracking-caps text-accent">"Introuvable"</p>
            <h1 class="text-balance">"Cette page n'existe pas"</h1>
            <p class="max-w-xl text-ink-soft text-balance">
                "Le lien est peut-être ancien, ou le passage n'a pas encore été traduit."
            </p>
            <Button href="/fr" principal=true>"Revenir à l'accueil"</Button>
        </Hero>
    }
}

#[cfg(test)]
mod skin_tests {
    use super::skin_script;
    use crate::domain::reading::{is_reader, Theme, Tree};

    /// ## Le script porte les deux tables, et rien de plus
    ///
    /// Il les engendre, donc elles ne peuvent pas manquer. Ce que l'épreuve
    /// attrape est l'inverse : un thème ou un préfixe **retiré** des tables
    /// alors que le script continuerait de le nommer — ce qui arriverait si
    /// quelqu'un figeait la chaîne un jour où le `format!` gênerait.
    /// ## Une route statique passe avant la route à paramètre, ou elle ne
    /// passe jamais
    ///
    /// `/fr/webapp/{livre}` capte **tout** ce qui a trois segments. Une route
    /// statique déclarée après elle n'est donc jamais atteinte — et la panne
    /// ne dit pas son nom : le lecteur reçoit « Ce livre n'est pas encore
    /// là », c'est-à-dire une réponse **plausible**, celle qu'on ne soupçonne
    /// pas d'être une erreur de routage.
    ///
    /// C'est arrivé le 29 septembre 2026 à `/fr/webapp/reglages`, écrite au
    /// bon endroit dans le fichier mais après la route du livre. L'auteur l'a
    /// vue en cherchant ses réglages ; aucune épreuve ne pouvait la voir,
    /// `every_destination_has_its_route` ne contrôlant que les cinq onglets.
    ///
    /// Le commentaire de `/fr/webapp/partie` annonçait déjà le piège. Un
    /// commentaire qui annonce un piège ne l'évite pas — il le documente au
    /// suivant, qui tombera dedans quand même.
    #[test]
    fn static_routes_precede_the_book_route() {
        let source = include_str!("app.rs");
        let book = source
            .find(r#"StaticSegment("webapp"), ParamSegment("livre")"#)
            .or_else(|| source.find("ParamSegment(\"livre\")"))
            .expect("la route du livre doit exister");

        // `settings` est sorti de cette liste : il vit sous `/fr/compte`,
        // où aucune route à paramètre ne le capte. Le garder ici aurait fait
        // une garde qui vérifie une contrainte disparue — et celles-là passent
        // au vert pour de mauvaises raisons.
        {
            let segment = "part";
            let static_file = source
                .find(&format!("StaticSegment(\"{segment}\")"))
                .unwrap_or_else(|| panic!("aucune route ne déclare `{segment}`"));
            assert!(
                static_file < book,
                "`/fr/webapp/{segment}` est déclarée **après** `/fr/webapp/{{livre}}`, \
                 qui capte tout ce qui a trois segments. Elle ne sera jamais \
                 atteinte, et le lecteur recevra « Ce livre n'est pas encore là » \
                 — une réponse plausible, donc une panne qu'on ne soupçonne pas."
            );
        }
    }

    /// Le Safari du Mac comprend `-apple-system-body` et y rend 13 px : sans la
    /// garde tactile, le site rétrécirait d'un quart sur tous les Mac, et rien
    /// ne le signalerait — la page resterait juste, seulement plus petite.
    #[test]
    fn ios_text_size_applies_only_to_touch() {
        let script = skin_script();
        let measure = script
            .find("-apple-system-body")
            .expect("le script ne lit plus la taille du texte d'iOS");
        let guard = script
            .find("(pointer: coarse)")
            .expect("la mesure n'est plus gardée par le toucher");
        assert!(guard < measure, "la garde tactile doit précéder la mesure");
        assert!(
            script.contains("/17"),
            "le rapport se prend à 17 px, la valeur d'iOS au réglage par défaut : \
             sans lui, le site grossirait de 6 % pour tout le monde"
        );
    }

    #[test]
    fn script_carries_exactly_the_two_tables() {
        let script = skin_script();
        for theme in Theme::ALL {
            assert!(
                script.contains(&format!("'{}'", theme.attribute())),
                "le script ignore le thème {}",
                theme.attribute()
            );
        }
        for font in crate::domain::reading::Font::ALL {
            assert!(
                script.contains(&format!("'{}'", font.attribute())),
                "le script ignore la fonte {}",
                font.attribute()
            );
        }
        for tree in Tree::ALL {
            assert!(
                script.contains(&format!("'{}'", tree.root())),
                "le script ignore la racine {}",
                tree.root()
            );
        }
        // Et rien qui ressemble à un chemin sans être dans la table.
        let paths: Vec<&str> = script
            .split('\'')
            .filter(|piece| piece.starts_with("/fr"))
            .collect();
        let roots: Vec<String> = Tree::ALL.iter().map(|a| a.root()).collect();
        assert_eq!(paths, roots, "le script nomme un chemin hors table");
    }

    /// ## Les trois clauses de la règle sont dans le script
    ///
    /// **Ce que cette épreuve prouve, et ce qu'elle ne prouve pas.**
    ///
    /// `is_reader` fait trois choses : elle ignore la barre finale, elle
    /// accepte le chemin exact, elle accepte le préfixe suivi d'une barre. Le
    /// script doit faire les trois, et l'épreuve vérifie que les trois **formes
    /// y sont écrites**.
    ///
    /// Elle ne les exécute pas : il n'y a pas de moteur JavaScript ici. C'est
    /// donc une garde de forme, pas de comportement — elle attrape une clause
    /// *supprimée*, pas une clause *fausse*. On la garde parce qu'une clause
    /// supprimée est le mode d'échec réel : on simplifie le script un jour
    /// où il gêne, et `/fr/webapp/` cesse silencieusement d'être la liseuse.
    ///
    /// Le comportement, lui, est éprouvé du côté Rust — et les cas de
    /// `reader_tests` sont ceux que le script doit reproduire.
    ///
    /// **L'équivalence a été mesurée le 21 septembre 2026**, et la méthode se
    /// rejoue en trois lignes : extraire le script de la page servie, le passer
    /// à `node`, et lui soumettre les cas des épreuves du domaine. Le
    /// JavaScript décide comme `is_reader`.
    ///
    /// Ce n'est pas en CI, et c'est un choix : le coureur devrait lever le
    /// serveur *et* avoir `node`, pour garder une clause de dix caractères.
    /// La mesure est notée ici pour qu'on sache qu'elle a eu lieu et comment
    /// la refaire — une équivalence affirmée sans avoir été mesurée une seule
    /// fois n'est qu'une intention.
    #[test]
    fn script_repeats_the_three_clauses_of_the_rule() {
        let script = skin_script();
        for (clause, what_it_does) in [
            (r"replace(/\/+$/,'')", "ignorer la barre finale"),
            ("p===L[i]", "accepter le chemin exact"),
            (
                "p.indexOf(L[i]+'/')===0",
                "accepter le préfixe suivi d'une barre",
            ),
        ] {
            assert!(
                script.contains(clause),
                "le script ne sait plus {what_it_does} — `{clause}` a disparu, \
                 alors que `c_est_la_liseuse` le fait toujours"
            );
        }
    }

    /// **Les deux arbres portent exactement les mêmes routes.**
    ///
    /// Les onze routes de la liseuse sont écrites deux fois, une par racine :
    /// `StaticSegment` demande un littéral, donc une boucle ne compilerait pas,
    /// et une macro rendrait ce fichier illisible au `grep` — or trois épreuves
    /// le lisent comme du texte.
    ///
    /// La redondance est donc tenue ici, et pas par la relecture :
    /// ==une redondance qu'aucune mesure ne garde finit par cesser d'en être
    /// une.== Une page ajoutée d'un seul côté serait joignable par une adresse
    /// que l'autre arbre ne connaît pas, et la bascule y mènerait à un 404 —
    /// silencieusement, puisque `paths::path_in` se contente de remplacer la
    /// racine.
    #[test]
    fn both_trees_carry_the_same_routes() {
        use crate::domain::reading::Tree;

        let source = include_str!("app.rs");
        let mut views = std::collections::BTreeMap::new();

        for tree in Tree::ALL {
            let marked = format!("StaticSegment(\"{}\")", tree.segment());
            let mut sequences = Vec::new();
            for block in source.split("<Route").skip(1) {
                let Some(end) = block.find("view=") else {
                    continue;
                };
                let (path, after) = block.split_at(end);
                if !path.contains(&marked) {
                    continue;
                }
                // Ce qui suit la racine, segments normalisés : le nom de l'arbre
                // en est retiré, de sorte que les deux jeux deviennent
                // comparables terme à terme.
                let next: Vec<String> = path
                    .split("Segment(\"")
                    .skip(1)
                    .filter_map(|s| s.split('"').next())
                    .filter(|s| *s != "fr" && *s != tree.segment())
                    .map(str::to_string)
                    .collect();
                let view = after
                    .trim_start_matches("view=")
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .next()
                    .unwrap_or_default()
                    .to_string();
                sequences.push((next, view));
            }
            sequences.sort();
            views.insert(tree, sequences);
        }

        let [reader, webapp] = Tree::ALL;
        assert!(
            !views[&reader].is_empty(),
            "aucune route relevée — le relevé lit-il encore ce fichier ?"
        );
        assert_eq!(
            views[&reader], views[&webapp],
            "les deux arbres ne portent pas les mêmes routes"
        );
    }

    /// Le témoin de la règle elle-même, depuis le côté qui l'emploie.
    #[test]
    fn rule_does_bound_the_reader() {
        assert!(is_reader("/fr/webapp/bereshit/bereshit-1"));
        assert!(!is_reader("/fr"));
    }
}
