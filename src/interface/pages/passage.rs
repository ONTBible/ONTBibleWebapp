use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};

use crate::api::passage;
use crate::domain::selection;
use crate::interface::design::{
    provide_marks, provide_preferences, provide_selection, unit_name, Blocks, DraftNotice,
    ReadingBar, ReadingPage, ReadingSettings, SelectionBar,
};
use crate::interface::head::Head;

/// `/fr/webapp/{livre}/{unité}` — un passage.
///
/// ## La route la plus sensible du site
///
/// C'est celle qu'ouvrent les liens partagés depuis l'app, et celle que
/// l'association d'app réserve à iOS (voir [`crate::interface::association`]).
/// Elle est aujourd'hui servie par la Lambda de l'API ; le jour où le site
/// prend la racine du domaine, c'est cette page qui répond à sa place. Si elle
/// tombe, les liens déjà partagés tombent avec elle — et rien ne le signale.
///
/// ## Ce qu'elle montre, et ce que l'ancienne page ne montrait pas
///
/// La page de repli du backend affichait le renvoi et proposait l'app : le
/// corpus vivait dans le bundle de l'app, pas dans la Lambda, et l'y dupliquer
/// aurait créé une seconde source de vérité. Ici le corpus est embarqué à la
/// compilation depuis `dist/` — la **même** source que l'app — donc la page
/// peut enfin montrer le texte.
#[component]
pub fn Passage() -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();

    let key = move || {
        let p = params.read();
        (
            p.get("livre").unwrap_or_default(),
            p.get("unite").unwrap_or_default(),
        )
    };

    // Le `?v=` d'un lien partagé. Il ne participe pas au chargement — c'est le
    // même chapitre avec ou sans lui — donc il est lu à part de la ressource :
    // changer la sélection ne doit pas relancer une requête.
    let designated_verses = move || {
        query
            .read()
            .get("v")
            .map(|v| selection::verses(&v))
            .unwrap_or_default()
    };

    let content =
        Resource::new_blocking(key, |(book, unit)| async move { passage(book, unit).await });

    // Les réglages sont installés **ici** et non dans un composant plus bas :
    // c'est la page qui décide qu'on lit du corpus, donc c'est elle qui ouvre
    // la possibilité d'en éteindre les niveaux. Le lexique n'en a pas — une
    // fiche est un commentaire, elle n'a pas d'appareil critique à retirer.
    let preferences = provide_preferences();

    // **Le terme ouvre sa fiche par-dessus le chapitre, il ne navigue pas.**
    // Fourni ici et non dans la feuille : un contexte ne descend qu'à ses
    // enfants, et la feuille est un frère des versets.
    crate::interface::design::term_sheet::provide_open_term();

    let edition = crate::interface::tree::under_edition();
    let register = crate::interface::design::register();

    // La sélection est installée **par la page**, comme les réglages, et pour
    // la même raison : c'est elle qui décide qu'on lit du corpus, donc c'est
    // elle qui ouvre la possibilité d'en désigner des versets. Une fiche du
    // lexique n'en a pas — on n'y partage pas un extrait de définition.
    let choice = provide_selection();

    // Les surlignages du lecteur, s'il a un compte.
    //
    // Chargés **à part** du passage et non avec lui : le chapitre est le même
    // pour tout le monde et se met en cache au bord ; les marques sont propres
    // à une personne et ne doivent jamais y entrer. Les mêler dans une seule
    // ressource ferait servir les marques d'un lecteur à un autre.
    //
    // `Resource::new` et non `new_blocking` : la page ne doit pas attendre le
    // backend pour s'afficher. Sans compte, ou si le service ne répond pas, le
    // texte arrive quand même — c'est exactement l'état d'un lecteur sans
    // compte, et c'est le comportement juste.
    let marking = provide_marks(Vec::new());
    {
        Effect::new(move |_| {
            let (_book, unit) = key();
            let for_marks = unit.clone();
            leptos::task::spawn_local(async move {
                if let Ok(list) = crate::api::my_highlights(for_marks).await {
                    marking.set(list);
                }
            });
        });
    }

    // ── Retenir où l'on est, **une fois par unité ouverte** ──────────────────
    //
    // L'app suit la visibilité de chaque ligne et enregistre en continu. Ici
    // chaque écriture est une requête réseau : la faire au défilement
    // produirait des dizaines d'appels par chapitre, dont un seul compterait.
    // On vise donc le chapitre et non le verset — plus grossier, et assumé :
    // un signet qui vise juste vaut mieux qu'un signet précis qui coûte
    // cinquante requêtes.
    //
    // ## Pourquoi cet effet attend le chapitre au lieu de partir avec l'adresse
    //
    // Il partait avec elle, et passait l'**identifiant** d'unité là où le
    // backend attend un titre :
    //
    //     retenir_la_position(livre, unite.clone(), unite, 1)
    //                                                ↑ « bereshit-1 »
    //
    // `chapter_title` traverse la synchronisation et s'affiche : la page de
    // compte annonçait « Vous lisiez bereshit-1 », et l'app aurait mis le même
    // slug dans sa carte de reprise. Un identifiant n'est pas un titre, même
    // quand il lui ressemble — et il ne lui ressemble qu'en français.
    //
    // Le titre n'est connu qu'une fois le chapitre chargé. L'effet dépend donc
    // de la ressource, et ne part qu'avec elle.
    Effect::new(move |_| {
        let Some(Ok(Some(p))) = content.get() else {
            return;
        };
        let book = p.book_id.clone();
        let unit = p.chapter.id.clone();
        let title = p.chapter.title.clone();

        // Une première écriture à l'ouverture : elle vaut le signet de qui
        // ouvre et referme sans rien lire, et elle est le seul écrit d'un
        // navigateur qui n'exécute pas notre wasm.
        {
            // **Les deux écritures vont de pair.** Celle du compte transporte la
            // place d'un appareil à l'autre ; celle du navigateur la garde ici,
            // et c'est la seule qui existe pour un lecteur sans compte —
            // c'est-à-dire le cas normal du site.
            crate::interface::position::remember(&book, &unit, &title, 1);
            let (book, unit, title) = (book.clone(), unit.clone(), title.clone());
            leptos::task::spawn_local(async move {
                let _ = crate::api::remember_position(book, unit, title, 1).await;
            });
        }

        #[cfg(feature = "hydrate")]
        track_reading(book, unit, title);
        #[cfg(not(feature = "hydrate"))]
        let _ = (book, unit, title);
    });

    view! {
        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                let spotlight = designated_verses();
                match content.await {
                    Ok(Some(p)) => {
                        let chapter = p.chapter;
                        let draft = chapter.status.is_provisional();
                        // La description d'aperçu est le **texte** des versets
                        // désignés quand le lien en désigne : c'est ce que la
                        // personne a partagé, et c'est donc ce qu'une messagerie
                        // doit montrer. À défaut, le renvoi et le livre.
                        let description = preview(
                            &chapter,
                            &spotlight,
                            &p.book_title,
                            &p.french_book,
                        );

                        // Ce que la barre de sélection a besoin de savoir.
                        //
                        // `texts` est bâti **avant** tout retrait de niveau :
                        // c'est le verset entier qu'on copie, gloses et hébreu
                        // compris. Un lecteur qui a éteint la translittération
                        // l'a éteinte *pour lire*, pas pour amputer ce qu'il
                        // partage — et celui qui reçoit n'a pas ses réglages.
                        let texts: std::collections::BTreeMap<u32, String> = chapter
                            .verses()
                            .map(|v| (v.number, v.body()))
                            .collect();
                        // Le renvoi porte le titre du livre seul — « Bereshit »
                        // et non « Bereshit 1 », que `chapitre.titre` contient
                        // déjà. Les recoller donnerait « Bereshit 1 1:4 ».
                        let book_for_cross_reference = p.book_title.clone();
                        let rank = chapter.number;
                        let chapter_id = chapter.id.clone();

                        // **La pastille de renvoi, composée comme l'app la
                        // compose** — `ChapterView::pill` : le titre du
                        // livre, un point médian, et le **rang nu**.
                        //
                        // Nu, et c'est une correction que l'app a déjà payée :
                        // sa pastille disait « Bereshit · Parashah 1 », deux
                        // fois plus long pour une information que le lecteur a
                        // lui-même réglée — et la place manquant, iOS tronquait
                        // le texte à *rien*. Le rang, lui, change à chaque
                        // unité.
                        //
                        // Une introduction n'a pas de rang : elle garde son
                        // titre, comme le `guard chapter.n > 0` de l'app.
                        //
                        // Le livre suit le registre, comme chez l'app depuis
                        // #488 : « Genèse · 1 » quand le français reçu est en
                        // titre.
                        let pill = if rank == 0 {
                            Signal::stored(chapter.title.clone())
                        } else {
                            let (ont, short, french) =
                                (p.book_title.clone(), p.book_short.clone(), p.french_book.clone());
                            Signal::derive(move || {
                                format!(
                                    "{} · {rank}",
                                    register.get().book_title(&ont, short.as_deref(), &french)
                                )
                            })
                        };
                        let book_path = crate::domain::paths::book(crate::interface::tree::current_tree(), &p.book_id);

                        // Relevé **avant** le rendu : le `view!` consomme le
                        // chapitre, et le banc en a besoin.
                        #[cfg(debug_assertions)]
                        let bench = (
                            chapter
                                .verses()
                                .take(3)
                                .map(|v| v.body())
                                .collect::<Vec<_>>()
                                .join(" "),
                            format!("{} 1-3", chapter.title),
                        );

                        // **Le pont de navigation, et il en manquait les deux
                        // tiers.**
                        //
                        // `ChapterView::header` en pose trois pièces sur une
                        // ligne : le nom **français** en italique, le nom
                        // **hébreu**, et le renvoi reçu en chiffres de chasse
                        // fixe. Le site n'en portait qu'une, et il l'avait
                        // fausse — il écrivait « Bereshit 1:1 — 2:3 », c'est-à-
                        // dire la désignation ONT, que le titre juste au-dessus
                        // venait de donner. Le commentaire de l'app dit
                        // exactement ce qu'il ne faut pas faire : *« le nom
                        // français et le renvoi biblique, jamais la
                        // désignation principale »* (§2.6 du vault).
                        //
                        // Ce pont sert à **retrouver un passage qu'on connaît
                        // sous un autre nom**. Le redire sous le nom qu'on
                        // vient de lire ne le construit pas.
                        let subtitle = chapter.subtitle.clone();
                        // **Le second nom, selon le registre, sous l'app** —
                        // `headerNames.second` depuis le 11 décembre 2026 : nom
                        // reçu allumé, le nom ONT descend sous le numéro ;
                        // éteint, la glose ou le pont. Une introduction garde
                        // le nom que la presse lui donne. L'édition aussi.
                        let second_name = {
                            let ont = p.book_title.clone();
                            let short = p.book_short.clone();
                            let french = p.french_book.clone();
                            let gloss = p.book_gloss.clone();
                            let ranked = chapter.number > 0;
                            move |recorded: String| -> String {
                                if edition || !ranked {
                                    return recorded;
                                }
                                register
                                    .get()
                                    .book_subtitle(&ont, short.as_deref(), &french, gloss.as_deref())
                                    .unwrap_or(recorded)
                            }
                        };
                        let second_is_hebrew = {
                            let french = p.french_book.clone();
                            let ranked = chapter.number > 0;
                            move || !edition && ranked && register.get().french_is_title(&french)
                        };
                        let pill_book_hebrew = {
                            let french = p.french_book.clone();
                            Signal::derive(move || rank > 0 && !register.get().french_is_title(&french))
                        };
                        let lede = Box::new(move || {
                            view! {
                                {subtitle
                                    .map(|st| {
                                        view! {
                                            <p
                                                class="mb-5 flex flex-wrap items-baseline gap-x-2.5 gap-y-1 text-ink-soft"
                                                // Centré sous l'app, comme le
                                                // nom et le numéro au-dessus.
                                                class=("justify-center", !edition)
                                                class=("text-center", !edition)
                                            >
                                                // Le second nom est le nom ONT
                                                // quand le français est en
                                                // titre : de l'hébreu, donc le
                                                // jeton (ONTBibleApp#705).
                                                <span
                                                    class="italic"
                                                    class=("hebrew-latin", second_is_hebrew)
                                                >
                                                    {
                                                        let second_name = second_name.clone();
                                                        let recorded = st.french.clone();
                                                        move || second_name(recorded.clone())
                                                    }
                                                </span>
                                                // L'hébreu s'isole : sans
                                                // `dir`, le renvoi latin qui le
                                                // suit se réordonne autour de
                                                // lui. Sur un `span` en ligne,
                                                // et non sur le bloc — sinon
                                                // toute la ligne s'aligne à
                                                // droite (§8 bis).
                                                <span
                                                    dir="rtl"
                                                    lang="he"
                                                    class="font-hebrew hebrew-interface not-italic"
                                                >
                                                    {st.hebrew}
                                                </span>
                                                {st
                                                    .reference
                                                    .map(|r| {
                                                        view! {
                                                            <span class="tabular-figures">{r}</span>
                                                        }
                                                    })}
                                            </p>
                                        }
                                    })}
                                // Dans la colonne centrée sous l'app, comme le
                                // libellé de statut de `ChapterView.header`.
                                {draft
                                    .then(|| {
                                        view! {
                                            <div class=("flex", !edition) class=("justify-center", !edition)>
                                                <DraftNotice />
                                            </div>
                                        }
                                    })}
                                // **Le filet d'or, sous l'édition seulement.**
                                // L'app l'a retiré le 16 décembre 2026
                                // (ONTBibleApp#642) : le modèle que Gloire a
                                // montré n'en a pas, et le nom puis le grand
                                // numéro suffisent à faire un en-tête. L'édition
                                // garde l'aspect de la production.
                                {edition
                                    .then(|| {
                                        view! {
                                            <hr class="mt-6 border-0 border-t border-accent/40" />
                                        }
                                    })}
                            }
                                .into_any()
                        });

                        // ── Les outils de l'écran, construits une fois ───────
                        //
                        // Le « aA », et le banc de la carte de partage en
                        // développement.
                        //
                        // **Le banc est au niveau de la page** et non dans la
                        // barre de sélection, où il avait le défaut de ce qu'il
                        // mesure : cette barre n'apparaît qu'après un clic, donc
                        // un banc posé dedans demande la main qu'on n'a pas.
                        //
                        // Il compose sur les trois premiers versets, ce qui donne
                        // un passage de longueur crédible — un verset seul
                        // tomberait toujours dans le premier palier de taille, et
                        // on ne verrait jamais les quatre autres.
                        let tools: leptos::children::Children = Box::new(move || {
                            view! {
                                {
                                    #[cfg(debug_assertions)]
                                    {
                                        let (preview, place) = bench;
                                        view! {
                                            <crate::interface::design::share_image::CardBench
                                                text=preview
                                                cross_reference=place
                                            />
                                        }
                                            .into_any()
                                    }
                                    #[cfg(not(debug_assertions))]
                                    {
                                        ().into_any()
                                    }
                                }
                                <ReadingSettings preferences />
                            }
                                .into_any()
                        });

        // **Un seul des deux logements, et sous l'édition c'est la page.**
                        //
                        // *Sous l'app* : la barre du haut, où le « aA » est une
                        // capsule à droite d'une pastille de renvoi — le dessin
                        // d'iOS 26.
                        //
                        // *Sous l'édition* : rien de tout ça. `ReadingSettings`
                        // se pose lui-même en `fixed` au coin bas-droit, et c'est
                        // ainsi que `main` le rendait — **dans le corps de la
                        // page**, pas dans une rangée d'outils.
                        //
                        // Le passer par `action` paraissait plus propre et ne
                        // l'était pas : cette rangée porte `pointer-events-none`
                        // pour que sa largeur vide ne vole pas les clics de la
                        // colonne, et l'annulation descend. Le bouton n'y
                        // répondait ni au survol ni au clic.
                        //
                        // ==Un élément qui se positionne lui-même n'a rien à
                        // gagner dans un conteneur de mise en page, et il y hérite
                        // de tout ce que ce conteneur décide.==
                        let (bar, page_tools): (
                            Option<leptos::children::Children>,
                            Option<leptos::children::Children>,
                        ) = if edition {
                            (None, Some(tools))
                        } else {
                            (
                                Some(Box::new(move || {
                                    view! {
                                        <ReadingBar
                                            path=book_path
                                            pill=pill
                                            pill_book_hebrew=pill_book_hebrew
                                        >
                                            {tools()}
                                        </ReadingBar>
                                    }
                                        .into_any()
                                })),
                                None,
                            )
                        };

                        view! {
                            <Head
                                title=indexable_title(&chapter, &p.french_book, &spotlight)
                                description=description
                                // La forme que le routeur de l'app sait lire —
                                // le canonique y serait refusé.
                                app_argument=format!(
                                    "{}{}",
                                    crate::interface::head::ORIGIN,
                                    crate::domain::paths::to_share(&p.book_id, &chapter_id),
                                )
                                path=crate::domain::paths::unit(crate::interface::tree::current_tree(), &p.book_id, &chapter.id)
                            />

                            <ReadingPage
                                corpus=true
                                hebrew_corpus=rank != 0
                                reading=true
                                fil=vec![
                                    crate::interface::tree::bible_breadcrumb(),
                                    (
                                        crate::domain::paths::book(crate::interface::tree::current_tree(), &p.book_id),
                                        p.book_title.clone(),
                                    ),
                                ]
                                // **Le nom de l'unité, et non son rang dans le
                                // registre du lecteur.** Ce prop portait
                                // `unit_name` — « Chapitre 3 » —, et
                                // l'argument était l'accord avec le sommaire :
                                // *on touche « Chapitre 2 » au sommaire, on ne
                                // doit pas arriver sur « Bereshit 2 ».*
                                //
                                // **L'app tranche l'inverse, et elle le tranche
                                // deux fois.** Sa liste emploie bien le
                                // registre — `stub.label(french:)` dans
                                // `BibleTab` — mais son en-tête de lecture pose
                                // `chapter.title` tel quel. Les deux écrans ne
                                // disent donc pas la même chose **parce qu'ils
                                // ne répondent pas à la même question** : une
                                // liste dit *lequel*, un en-tête dit *lequel
                                // c'est*. « Chapitre 3 » est un rang, et un
                                // rang seul ne nomme rien une fois qu'on est
                                // dedans — le livre a disparu de l'écran.
                                //
                                // La pastille le répète juste au-dessus, et
                                // l'app le répète aussi : c'est la redite d'une
                                // adresse, celle qu'on relit sans la lire.
                                //
                                // La balise `<title>` portait déjà le nom ONT,
                                // et les deux concordent enfin.
                                //
                                // **Et c'est l'app qui tranche ainsi, donc son
                                // arbre seul.** Sous l'édition, le titre reprend
                                // `unit_name` : il n'y a pas de pastille
                                // au-dessus pour redire le livre, le fil le dit
                                // — et le registre choisi doit se retrouver là
                                // où le lecteur vient de le toucher.
                                title=if edition {
                                    unit_name(chapter.title.clone(), chapter.number)
                                } else {
                                    // Selon le registre, comme `headerNames.title`
                                    // chez l'app depuis le 11 décembre 2026 :
                                    // « Genèse 1 » nom reçu allumé. C'est ce que
                                    // la voix lit sur l'en-tête en deux lignes ;
                                    // une introduction, sans rang, garde son titre.
                                    Signal::derive({
                                        let title = chapter.title.clone();
                                        let ont = p.book_title.clone();
                                        let short = p.book_short.clone();
                                        let french = p.french_book.clone();
                                        move || {
                                            register.get().unit_title(
                                                &title,
                                                &ont,
                                                short.as_deref(),
                                                &french,
                                            )
                                        }
                                    })
                                }
                                lede=Some(lede)
                                // **Le nom du livre, puis son numéro en grand** —
                                // l'en-tête de l'app depuis ONTBibleApp#642. Une
                                // introduction n'a pas de numéro : elle garde
                                // son titre.
                                unit_heading=(!edition && chapter.number > 0)
                                    .then(|| crate::interface::design::UnitHeading {
                                        book: Signal::derive({
                                            let ont = p.book_title.clone();
                                            let short = p.book_short.clone();
                                            let french = p.french_book.clone();
                                            move || {
                                                register
                                                    .get()
                                                    .book_title(&ont, short.as_deref(), &french)
                                            }
                                        }),
                                        hebrew: Signal::derive({
                                            let french = p.french_book.clone();
                                            move || !register.get().french_is_title(&french)
                                        }),
                                        number: chapter.number,
                                    })
                                // **Deux logements pour les mêmes outils.**
                                //
                                // Sous l'app, le « aA » vit dans la barre du
                                // haut, à droite d'une pastille de renvoi — le
                                // dessin d'iOS 26, deux capsules qui flottent.
                                // La barre prend alors la place du fil, que
                                // `ReadingPage` tait.
                                //
                                // Sous l'édition, il n'y a pas de pastille à
                                // porter : le fil dit le livre, et c'est sa
                                // fonction. Le « aA » passe donc dans `action`,
                                // la place d'un seul objet en haut à droite — la
                                // même que le bouton de recherche de la Bible.
                                //
                                // ==Les outils sont construits une fois et
                                // rangés ailleurs ; ils ne sont pas écrits deux
                                // fois.== Le banc de la carte de partage ne se
                                // consomme qu'une fois — c'est un `FnOnce` —,
                                // donc deux branches qui le rendraient chacune
                                // ne compileraient pas. C'est le compilateur qui
                                // tient la règle ici.
                                bar=bar
                            >
                                // Sous l'édition, les outils se rendent ici —
                                // ils se placent en `fixed`, donc leur place
                                // dans le document ne décide de rien d'autre
                                // que de ce dont ils héritent.
                                {page_tools.map(|tools| tools())}
                                <SelectionBar
                                    selection=choice
                                    book=book_for_cross_reference
                                    chapter=rank
                                    texts=texts
                                    book_id=p.book_id.clone()
                                    unit_id=chapter_id.clone()
                                />

                                <crate::interface::design::term_sheet::TermSheet />

                                // Une introduction n'est pas du corpus : ses niveaux
                                // restent visibles (ONTBibleApp#751).
                                <Blocks blocks=chapter.blocks spotlight=spotlight all_levels=rank == 0 />

                                // Les notes de bas d'unité : les décisions de
                                // traduction que le vault consigne. Elles sont
                                // sous un filet et en retrait — ce n'est plus le
                                // texte, c'est ce qui l'explique.
                                {(!chapter.notes.is_empty())
                                    .then(|| {
                                        view! {
                                            <aside class="mt-20 border-t border-hairline pt-10 text-[0.92em] text-ink-soft">
                                                <h2 class="mb-6 text-sm uppercase tracking-caps text-accent">
                                                    "Notes de traduction"
                                                </h2>
                                                <Blocks blocks=chapter.notes />
                                            </aside>
                                        }
                                    })}

                                <Neighbors previous=p.previous next=p.next />
                            </ReadingPage>
                        }
                            .into_any()
                    }
                    _ => view! { <Absent /> }.into_any(),
                }
            })}
        </Suspense>
    }
}

/// La navigation d'une unité à la suivante.
///
/// Elle est en bas et non en haut : quelqu'un qui arrive ici vient lire, et lui
/// proposer de partir avant qu'il n'ait commencé serait absurde. En bas, il a
/// fini — et c'est le seul moment où « la suite » veut dire quelque chose.
#[component]
fn Neighbors(
    previous: Option<crate::api::NeighborDto>,
    next: Option<crate::api::NeighborDto>,
) -> impl IntoView {
    if previous.is_none() && next.is_none() {
        return ().into_any();
    }

    view! {
        <nav class="mt-20 flex flex-wrap justify-between gap-6 border-t border-hairline pt-10 text-sm uppercase tracking-caps">
            {previous
                .map(|v| {
                    let name = unit_name(v.title, v.number);
                    view! {
                        <a href=v.path class="text-accent no-underline">
                            <span aria-hidden="true">"← "</span>
                            {move || name.get()}
                        </a>
                    }
                })}
            // La marge automatique pousse le suivant à droite même quand le
            // précédent manque — sur la première unité d'un livre.
            {next
                .map(|v| {
                    let name = unit_name(v.title, v.number);
                    view! {
                        <a href=v.path class="ms-auto text-accent no-underline">
                            {move || name.get()}
                            <span aria-hidden="true">" →"</span>
                        </a>
                    }
                })}
        </nav>
    }
    .into_any()
}

/// Ce que montre une messagerie quand le lien y est collé.
///
/// Les versets désignés d'abord : un lien vers `?v=1-3` a été partagé **pour**
/// ces trois versets, et l'aperçu qui montrerait autre chose trahirait
/// l'intention de qui l'a envoyé.
///
/// Le corps seul, sans gloses ni translittérations — c'est déjà la règle du
/// verset du jour, et pour la même raison : sortie de son appareil critique, où
/// elle est consultable et attribuée, une glose devient une affirmation sans
/// recours.
/// Le titre d'onglet et de résultat — le nom hébreu, puis le renvoi reçu.
///
/// ## Pourquoi le nom français y entre, alors que la page ne le porte pas
///
/// Le site nomme les livres par leur titre hébreu, et c'est une décision : le
/// corpus s'appelle *Bereshit*, pas Genèse. Elle tient dans la page, où le
/// lecteur est déjà arrivé.
///
/// Elle ne tient pas dans un moteur. **Personne ne cherche « Bereshit 1 » sans
/// connaître déjà le projet** — et ce sont exactement ceux qui ne le
/// connaissent pas qu'un moteur amène. Les cent soixante-trois pages du corpus
/// étaient donc introuvables par la seule requête qui les désigne pour un
/// lecteur français.
///
/// Le renvoi reçu est entre parenthèses, et dans cet ordre : le nom du corpus
/// d'abord, celui qu'on connaît ensuite. C'est ce que fait le fil d'Ariane de
/// la page, et c'est le sens du projet — on ne remplace pas le nom, on le
/// traduit à côté.
///
/// **Une introduction ne prend pas de numéro.** Son rang vaut zéro, et
/// « Genèse 0 » désignerait un chapitre qui n'existe pas — le genre d'entrée
/// qu'un moteur affiche telle quelle pendant des mois.
fn indexable_title(
    chapter: &crate::domain::corpus::Chapter,
    french: &str,
    spotlight: &[u32],
) -> String {
    // Le renvoi des versets désignés, quand le lien en désigne.
    //
    // ## Ce que l'aperçu d'une messagerie montrait, et qui mentait
    //
    // Relevé par la session Android sur un partage réel : Gloire envoie
    // *Bereshit* 19:1 depuis l'app, et iMessage annonce « Bereshit 19 ». Le
    // destinataire voit une carte qui promet un chapitre entier, touche, et
    // arrive sur un verset. La promesse et l'arrivée ne coïncidaient pas.
    //
    // La description, elle, suivait déjà le paramètre — c'est le titre seul qui
    // l'ignorait. Le défaut était donc **invisible sur la page** : l'onglet dit
    // « Bereshit 19 », ce qui est juste pour qui lit le chapitre. Il ne se voyait
    // que dans un aperçu, c'est-à-dire chez quelqu'un d'autre.
    //
    // Et il pèse au-delà d'une bulle : messageries et moteurs mettent ces titres
    // en cache. Sans renvoi, toutes les citations d'un même chapitre portaient
    // **le même titre**.
    //
    // Le renvoi passe par `selection::label`, celui du corpus — « 1, 4-6 » avec
    // son espace française. C'est ce que l'app affiche, et ce que le renvoi du
    // chapeau affiche déjà : trois écritures d'un même ensemble feraient douter
    // laquelle fait foi.
    let cross_reference = if spotlight.is_empty() {
        String::new()
    } else {
        format!(":{}", crate::domain::selection::label(spotlight))
    };

    let seul = format!("{}{cross_reference}", chapter.title);
    if french.is_empty() || chapter.title.contains(french) {
        return seul;
    }

    // Le renvoi paraît **deux fois** — « Bereshit 19:1 (Genèse 19:1) ». Un
    // lecteur qui cherche « Genèse 19:1 » doit trouver la chaîne entière ;
    // « Bereshit 19:1 (Genèse 19) » désignerait deux passages dans le même titre.
    let with_bridge = match chapter.number {
        0 => format!("{} ({french}){cross_reference}", chapter.title),
        n => format!("{seul} ({french} {n}{cross_reference})"),
    };

    // ## Le pont tombe quand il ne tient plus
    //
    // Mesuré : « Toledot Adam ve-Chavah 5:1, 3, 5, 7, 9, 11 (Vie d'Adam et Ève
    // 5:1, 3, 5, 7, 9, 11) » fait **97 signes**, contre les soixante qu'un moteur
    // affiche — suffixe compris. Ce qui tombe est la fin, donc le nom du site,
    // puis le pont, puis le renvoi français.
    //
    // Plutôt que de laisser couper au hasard, on choisit ce qu'on garde : le nom
    // du corpus et son renvoi. **C'est ce qui identifie le passage** ; le pont
    // français aide à le trouver, il ne le désigne pas.
    //
    // Le seuil compte le suffixe « — La Bible ONT » que `Head` ajoutera, faute de
    // quoi on borne une chaîne qui n'est pas celle qui s'affiche.
    const MAX_DISPLAYED: usize = 60;
    let suffix = " — La Bible ONT".chars().count();
    if with_bridge.chars().count() + suffix <= MAX_DISPLAYED {
        with_bridge
    } else {
        seul
    }
}

fn preview(
    chapter: &crate::domain::corpus::Chapter,
    spotlight: &[u32],
    book: &str,
    french: &str,
) -> String {
    let chosen: Vec<String> = spotlight
        .iter()
        .filter_map(|number| chapter.verse(*number))
        .map(|v| v.body())
        .collect();

    if !chosen.is_empty() {
        return truncate(&chosen.join(" "), 200);
    }

    // Sans sélection, le début du chapitre — c'est ce qu'on verrait en
    // l'ouvrant — **précédé de ce que la page est**.
    //
    // Les deux cas ne s'adressent pas au même lecteur, et c'est pourquoi ils
    // diffèrent. Avec sélection, la page arrive par un lien partagé : ce qui
    // compte est le verset qu'on a voulu montrer, et un préfixe le repousserait
    // hors du cadre d'une messagerie. Sans sélection, la page arrive par un
    // moteur, devant quelqu'un qui ne sait pas encore ce qu'il regarde — le
    // premier verset seul ne le lui dit pas.
    //
    // Le premier verset de *Bereshit* 1 mesure cinquante-six signes : la
    // description tenait donc dans un tiers de ce qu'un moteur affiche, et le
    // reste était perdu.
    let opening = format!(
        "{} — La Bible ONT.",
        indexable_title(chapter, french, spotlight)
    );

    match chapter.verses().next() {
        Some(first) => truncate(&format!("{opening} {}", first.body()), 200),
        None => format!("{opening} {book} — un passage restitué depuis l'hébreu."),
    }
}

/// Coupe à la limite d'un mot, et pose une ellipse.
///
/// Une coupe brutale au caractère près tomberait au milieu d'un mot, et sur du
/// texte multi-octets elle tomberait au milieu d'un caractère — ce qui n'est
/// même pas une chaîne valide.
fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let coupe: String = text.chars().take(limit).collect();
    match coupe.rfind(' ') {
        Some(space_index) => format!("{}…", &coupe[..space_index]),
        None => format!("{coupe}…"),
    }
}

/// Le passage qui n'existe pas.
#[component]
fn Absent() -> impl IntoView {
    // **Et elle répond 404.**
    //
    // C'est la correction de `fiche.rs`, portée à ses trois sœurs le
    // 28 novembre 2026. Là-bas le commentaire dit ce que son absence a coûté :
    // dix jours à ne pas voir que 2 878 liens menaient à des fiches vides,
    // « parce qu'un relevé par code voyait `200` sur chaque fiche et concluait
    // qu'elles existaient toutes ». Il a fallu comparer les **octets**.
    //
    // Le `noindex` ci-dessous suffit au référencement. Il ne suffit pas à la
    // **mesure** : un relevé par code HTTP est le premier instrument qu'on sort
    // pour savoir ce qu'un site sert, et c'est le seul que personne ne pense à
    // vérifier.
    //
    // Mesuré en production le 28 novembre : `/fr/lire/henoch` et
    // `/fr/lire/bereshit/bereshit-99` rendaient `200`.
    //
    // ==Une page introuvable qui répond « tout va bien » est une garde
    // retournée contre celui qui mesure.==
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::NOT_FOUND);
    }

    view! {
        <Head
            title="Passage introuvable"
            description="Ce passage n'a pas encore été restitué."
            path=crate::domain::paths::bible(crate::interface::tree::current_tree())
            no_index=true
        />

        <ReadingPage
                                corpus=true
            fil=vec![crate::interface::tree::bible_breadcrumb()]
            kicker="Le corpus"
            title="Ce passage n'est pas encore là"
        >
            <p class="text-ink-soft text-pretty">
                "Le lien est peut-être ancien, ou l'unité n'a pas encore été traduite. \
                 Le sommaire dit ce qui se lit aujourd'hui."
            </p>
        </ReadingPage>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_lands_on_a_blank() {
        assert_eq!(truncate("un deux trois quatre", 12), "un deux…");
    }

    #[test]
    fn short_text_is_not_cut() {
        assert_eq!(truncate("court", 200), "court");
    }

    /// La coupe compte des **caractères**, pas des octets : une limite en
    /// octets tomberait au milieu d'un « é » et produirait une chaîne invalide.
    #[test]
    fn cut_does_not_break_a_multibyte_character() {
        let text = "éééééééééé ééééé";
        let coupe = truncate(text, 12);
        assert!(text.starts_with(coupe.trim_end_matches('…')));
    }
}

/// Suit le verset qu'on lit, et l'écrit en partant.
///
/// ## Ce qu'il répare
///
/// Le site écrivait la position **une fois par unité ouverte, au verset 1**. Qui
/// lit un chapitre de quarante-six versets et revient le lendemain retombait
/// donc au début, quel qu'ait été son arrêt. C'est le défaut exact que l'app a
/// corrigé de son côté — « qui lit en faisant défiler, sans jamais rien
/// désigner, ne déplaçait jamais sa reprise ; c'était l'usage principal, pas un
/// cas limite ».
///
/// ## Une écriture par séance, et non par défilement
///
/// L'app suit la visibilité de chaque ligne et enregistre en continu : chez elle
/// c'est un écrit local. Ici chaque écriture est une **requête réseau**. On
/// retient donc le verset dans une variable au fil du défilement — ce qui ne
/// coûte rien — et l'on n'écrit qu'en **quittant** : onglet changé, application
/// mise en fond, ou navigation vers une autre page.
///
/// `visibilitychange` est le bon moment et non `beforeunload` : sur mobile, une
/// page mise en fond n'émet souvent jamais le second, et c'est précisément là
/// qu'on ferme une lecture.
///
/// ## Le verset retenu est celui qu'on lit, pas celui qui affleure
///
/// On prend le **dernier** verset dont le haut est passé au-dessus du tiers
/// supérieur de la fenêtre. Prendre le premier visible ramènerait au verset
/// qu'on vient de finir de faire disparaître ; prendre celui du milieu de
/// l'écran donnerait, sur un verset long, un numéro qu'on n'a pas encore lu.
#[cfg(feature = "hydrate")]
fn track_reading(book: String, unit: String, title: String) {
    use wasm_bindgen::prelude::Closure;
    use wasm_bindgen::JsCast;

    let seen = std::rc::Rc::new(std::cell::Cell::new(0u32));

    // ── Au défilement : on regarde, on ne réseaute pas ───────────────────────
    let on_scroll = {
        let seen = seen.clone();
        Closure::<dyn FnMut()>::new(move || {
            let Some(window) = leptos::prelude::window().document() else {
                return;
            };
            let Ok(nodes) = window.query_selector_all("[data-verset]") else {
                return;
            };
            let threshold = leptos::prelude::window()
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
                / 3.0;

            let mut last = 0u32;
            for i in 0..nodes.length() {
                let Some(node) = nodes.item(i) else {
                    continue;
                };
                let Ok(element) = node.dyn_into::<web_sys::Element>() else {
                    continue;
                };
                if element.get_bounding_client_rect().top() > threshold {
                    break;
                }
                if let Some(n) = element
                    .get_attribute("data-verset")
                    .and_then(|v| v.parse::<u32>().ok())
                {
                    last = n;
                }
            }
            if last > 0 {
                seen.set(last);
            }
        })
    };

    // ── En partant : on écrit, une fois ──────────────────────────────────────
    let on_leave = {
        let seen = seen.clone();
        Closure::<dyn FnMut()>::new(move || {
            let cache = leptos::prelude::window()
                .document()
                .map(|d| d.visibility_state() == web_sys::VisibilityState::Hidden)
                .unwrap_or(false);
            if !cache {
                return;
            }
            let verse = seen.get();
            if verse == 0 {
                return;
            }
            crate::interface::position::remember(&book, &unit, &title, verse);
            let (book, unit, title) = (book.clone(), unit.clone(), title.clone());
            leptos::task::spawn_local(async move {
                let _ = crate::api::remember_position(book, unit, title, verse).await;
            });
        })
    };

    let window = leptos::prelude::window();
    let _ = window.add_event_listener_with_callback("scroll", on_scroll.as_ref().unchecked_ref());
    if let Some(document) = window.document() {
        let _ = document.add_event_listener_with_callback(
            "visibilitychange",
            on_leave.as_ref().unchecked_ref(),
        );
    }

    // Les fermetures doivent survivre à cette fonction : le navigateur les
    // rappellera longtemps après. `forget` les confie au moteur — c'est une
    // fuite bornée, une paire par unité ouverte, et l'alternative serait de
    // tenir un registre pour un gain nul.
    on_scroll.forget();
    on_leave.forget();
}
