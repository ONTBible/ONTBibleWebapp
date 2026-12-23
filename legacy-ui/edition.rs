// Edition-only code, retired 23 December 2026. Not compiled.
// Each block names the file it came from.

// ── from src/interface/design/table_of_contents.rs ──

/// Une partie, dépliée — son intertitre, puis tous ses livres.
///
/// L'intertitre est un `<h3>` en capitales espacées et en or, comme `main` :
/// c'est la forme que le site réserve à ce qui **range** sans être une
/// destination. Il n'est pas cliquable, et c'est juste — la partie n'a plus de
/// page à ouvrir depuis ici, puisque ses livres sont déjà là.
///
/// Les livres passent par [`summary_row`], la même fonction que la page
/// d'une partie : les en-têtes de conteneur et la césure du *Ḥurban* viennent
/// avec, sans qu'on ait à les redire.
fn expanded_shelf(section: Section) -> AnyView {
    let heading = title_of(section.title.clone(), None, section.french.clone());
    let second = second_name(
        section.title.clone(),
        None,
        section.french.clone(),
        section.gloss.clone(),
        "mb-5",
    );

    view! {
        <div class="mb-12 last:mb-0">
            <h3 class="mb-1 text-sm uppercase tracking-caps text-accent">{heading}</h3>
            {second}
            <Group>
                {lay_out(section).into_iter().map(summary_row).collect_view()}
            </Group>
        </div>
    }
    .into_any()
}

// ── from src/interface/design/table_of_contents.rs — summary_row, the edition's book line ──

    // **Sous l'app, la rangée de `BookRow`.** Le rang, le titre en italique,
    // « 495 v. » ou « à venir » — et pas de nom hébreu : l'app n'en met pas
    // dans ses listes. Arbitré par l'auteur le 10 décembre 2026, devant les
    // deux iPad côte à côte. L'édition garde sa ligne, hébreu compris.
    if !crate::interface::tree::under_edition() {
        return app_book_row(book);
    }

    let name = title_of(book.title.clone(), book.short.clone(), book.french.clone());
    let hebrew = book.hebrew.clone();
    let second = second_name(
        book.title.clone(),
        book.short.clone(),
        book.french.clone(),
        book.gloss.clone(),
        "",
    );

    view! {
        <Row
            names=true
            path=book.written.then(|| crate::domain::paths::book(crate::interface::tree::current_tree(), &book.id))
            title=Box::new(move || {
                view! {
                    {name}
                    // Le nom hébreu double le titre latin : un lecteur d'écran
                    // le prononcerait deux fois.
                    //
                    // **`ml-` et non `ms-`, et c'est le piège du `dir`.** Une
                    // marge logique se résout dans la direction de **l'élément
                    // qui la porte** : sur un `span` en `rtl`, `margin-inline-
                    // start` est à **droite**. L'écart se posait donc après le
                    // mot hébreu, et le titre latin s'y soudait —
                    // « Bereshitבְּרֵאשִׁית », exactement le défaut que le §8 bis
                    // raconte pour le lexique.
                    //
                    // ==Une propriété logique dans un îlot bidirectionnel
                    // s'inverse par rapport à la ligne qui le contient.== Ici on
                    // veut un écart du côté du texte latin, donc du côté
                    // physique gauche, donc une propriété physique.
                    <span
                        aria-hidden="true"
                        dir="rtl"
                        lang="he"
                        class="ml-2.5 font-hebrew text-[0.9em] font-normal text-ink-soft"
                    >
                        {hebrew}
                    </span>
                }
                    .into_any()
            })
            subtitle=Box::new(move || second.into_any())
        />
    }
    .into_any()

// ── from src/interface/design/resume_card.rs — the edition's surface card ──

            attr:class=if hero {
                // **16 px, the app's `ONTHero`** — measured on the Bible tab,
                // 10 December 2026: its text starts 17 pt from the slab's edge
                // (16 and the « R »'s bearing), the site's started at 21.5.
                "pressed hover-lift hover-lift--raised mb-8 flex min-h-[4.75rem] items-center gap-4 \
                 rounded-block bg-brand-ink px-4 py-4 text-on-brand-accent no-underline"
            } else {
                "pressed hover-lift hover-lift--raised list-card mb-8 flex items-center gap-4 \
                 rounded-block bg-surface px-5 py-4 no-underline"
            }

// ── from src/interface/design/reading_settings.rs — the edition's floating « aA » ──

                class=move || {
                    if under_edition {
                        "halo settle fixed end-6 z-50 flex size-14 items-center \
                         justify-center rounded-full border border-gold/30 bg-surface-raised \
                         text-accent transition-[transform,border-color,box-shadow,opacity] \
                         duration-200 ease-out hover:border-gold/60 active:scale-95 \
                         focus-visible:outline focus-visible:outline-2 \
                         focus-visible:outline-offset-2 focus-visible:outline-accent \
                         motion-reduce:transition-none"
                    } else {
                        "pressed glass settle flex size-9 items-center justify-center \
                         rounded-full text-accent focus-visible:outline focus-visible:outline-2 \
                         focus-visible:outline-offset-2 focus-visible:outline-accent"
                    }
                }
                style=move || {
                    under_edition.then_some("bottom: calc(1.5rem + env(safe-area-inset-bottom))")
                }

// ── from src/interface/pages/read.rs — the edition's kicker and lede ──

            kicker=if edition { "Le corpus" } else { "" }
            title=if edition { "Lire" } else { "La Bible ONT" }
            lede=edition
                .then(|| {
                    Box::new(|| {
                        view! {
                            <p class="text-ink-soft text-pretty">
                                "Le plan entier, et ce qui en est traduit. Les titres en or se lisent ; \
                                 les autres attendent leur tour."
                            </p>
                        }
                            .into_any()
                    }) as leptos::children::Children
                })

// ── from src/interface/pages/lexicon.rs — the edition's kicker and lede ──

            kicker=if edition { "Les mots laissés debout" } else { "" }
            title="Lexique"
            lede=edition
                .then(|| {
                    Box::new(|| {
                        view! {
                            <p class="text-ink-soft text-pretty">
                                "Ce que la restitution a choisi de ne pas traduire, et comment elle \
                                 le rend. Et les noms propres, qu'elle garde dans leur forme hébraïque. \
                                 Chaque mot d'or et chaque nom du corpus mène ici."
                            </p>
                        }
                            .into_any()
                    }) as leptos::children::Children
                })

// ── from src/interface/pages/book.rs — the edition's kicker (French name) ──

                        // **Le second nom, et il manquait.**
                        //
                        // Le commentaire du chapeau, deux écrans plus bas,
                        // promet « le second nom sous le titre, petit, avec le
                        // nom hébreu ». Il n'y était pas : la valeur était
                        // relevée, puis jamais posée — un `unused_variable` que
                        // rien d'autre ne signalait, la page s'affichant très
                        // bien sans.
                        //
                        // Même garde que la balise de titre : un livre dont le
                        // nom ONT contient déjà son nom français — ou qui n'en
                        // a pas — ne le redit pas.
                        let french = (!book.french.is_empty()
                            && !book.title.contains(&book.french))
                            .then(|| book.french.clone());

// ── from src/interface/pages/passage.rs — the edition's gold rule under the unit heading ──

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

// ── from src/interface/pages/passage.rs — the edition put « aA » in the page body ──

if edition { (None, Some(tools)) } else { … }

// ── from src/interface/pages/passage.rs — the edition's page title ──

title=if edition { unit_name(chapter.title.clone(), chapter.number) } else { … }

// ── from src/interface/pages/account.rs — edition body of pub fn Highlights() -> impl IntoView { ──

    view! {
        <Head
            title="Vos surlignages"
            description="Les versets que vous avez marqués, par couleur. Ils suivent \
                         votre compte entre le site et l'application."
            path=crate::domain::paths::highlights(crate::interface::tree::current_tree())
            no_index=true
        />
        <ReadingPage list=true title="Surlignages">
            <MyVerses standalone=true />
        </ReadingPage>
    }
    .into_any()

// ── from src/interface/pages/account.rs — edition body of pub fn Profile() -> impl IntoView { ──

    view! {
        <Head
            title="Votre profil"
            description="Votre nom et votre portrait, tels qu'ils suivent votre compte \
                         sur tous vos appareils."
            path=crate::domain::paths::profile(crate::interface::tree::current_tree())
            no_index=true
        />
        <ReadingPage list=true title="Profil">
            <MyProfile standalone=true />
        </ReadingPage>
    }
    .into_any()

// ── from src/interface/pages/settings.rs — edition body of pub fn Settings() -> impl IntoView { ──

    let preferences = provide_preferences();

    view! {
        // Ce n'est pas une page qu'un moteur doit servir : elle ne porte aucun
        // contenu, seulement des interrupteurs, et elle est vide sans
        // JavaScript.
        <Head
            title="Réglages de lecture"
            description="Thème, fonte, taille, interligne et niveaux du texte — la liseuse \
                         de La Bible ONT se règle sans compte."
            path=crate::domain::paths::settings(crate::interface::tree::current_tree())
            no_index=true
        />

        // **Sous « Vous », et non sous la Bible.**
        //
        // Elle était à `/fr/webapp/reglages`, donc l'onglet **Bible**
        // s'allumait en y arrivant — on partait de « Vous » et l'on se
        // retrouvait ailleurs. Et la mémoire de l'onglet Bible retenait cette
        // page comme sa dernière place : y revenir ramenait aux réglages au
        // lieu du corpus.
        //
        // C'est la structure de l'app : `YouTab` pousse `ReadingSettingsSheet`
        // comme une destination **de son onglet**. L'adresse le dit maintenant.
        <ReadingPage
            list=true
            fil=vec![(crate::domain::paths::account(crate::interface::tree::current_tree()), "Compte".to_string())]
            title="Lecture"
        >
            <div class="max-w-measure">
                <SettingsControls preferences />
            </div>
        </ReadingPage>
    }
    .into_any()

// ── from src/interface/pages/account.rs ──

/// La page « Vous » de l'édition — celle d'avant le 10 décembre 2026.
#[component]
fn EditionAccount() -> impl IntoView {
    let query = use_query_map();
    let state = Resource::new_blocking(|| (), |_| async { my_account().await });

    let _ = &query;

    view! {
        <Head
            title="Votre compte"
            description="Ouvrir un compte pour retrouver vos surlignages et vos notes \
                         d'un appareil à l'autre. La lecture, elle, n'en demande aucun."
            path=crate::domain::paths::account(crate::interface::tree::current_tree())
        />

        // ── C'est un écran de la webapp, pas une page du site ─────────────
        //
        // **Elle rendait `Header` et `Block`**, c'est-à-dire la chrome de
        // l'édition : la navigation en capitales au-dessus de tout, et un
        // conteneur qui fait au moins la hauteur de l'écran.
        //
        // Conséquence, et c'était le plus gros trou du fork : toucher « Vous »
        // dans la barre d'onglets **sortait de la webapp**. Plus de barre,
        // plus de barre latérale, plus de thème — le lecteur qui lisait sur
        // parchemin recevait une nuit d'aubergine et l'en-tête d'un site
        // vitrine. Il n'y avait pas de retour visible vers là d'où il venait,
        // hors le bouton du navigateur.
        //
        // Ça ne se voyait dans aucun fichier : `ACCOUNT` déclare son chemin
        // dans la navigation, et la page le rend à sa façon quatre cents
        // lignes plus loin. `ReadingPage` est ce qui porte la chrome et la
        // peau — la règle du §8 undecies, « les pages de la liseuse sont
        // exactement celles qui l'emploient » — donc s'en passer, c'est en
        // sortir.
        //
        // **`liste=true`**, comme l'app : `YouTab` est une `List` de sections,
        // pas un texte suivi. Le grand titre serré à gauche, et la liste
        // commence.
        //
        // Ce que l'ancien commentaire disait reste vrai et n'a plus d'objet :
        // deux `Block` faisaient deux trous d'un demi-écran. `ReadingPage`
        // n'en pose qu'un.
        <ReadingPage list=true title="Vous">
            <div>
                // L'erreur est descendue dans le pied de la carte du compte —
                // voir `Closed`. Ici, détachée en tête, elle **remplaçait**
                // l'explication dans le regard du lecteur au lieu de s'y
                // ajouter.
                <Transition fallback=|| {
                    view! {
                        // **Trois lignes, et le compte vient d'une mesure.** Le bloc résolu porte
                        // deux lignes — « Votre compte est ouvert… » — puis une
                        // troisième quand une position existe. La réserve était à
                        // quatre, et l'image de différence d'un enregistrement a
                        // montré un décalage d'environ 25 px à l'arrivée : une
                        // hauteur de ligne, exactement le trop-plein.
                        //
                        // ==Une réserve trop haute fait sauter le contenu vers le
                        // haut ; une réserve trop basse le fait sauter vers le bas.
                        // Les deux se voient, et seule la bonne ne se voit pas.==
                        <crate::interface::design::Loading rows=3 />
                    }
                }>
                    {move || Suspend::new(async move {
                        let signed_in = state.await.map(|e| e.signed_in).unwrap_or(false);
                        if signed_in {
                            view! { <Open /> }.into_any()
                        } else {
                            view! { <Closed /> }.into_any()
                        }
                    })}
                </Transition>
            </div>

            // **Ce que nous gardons** — trois paragraphes qui étaient une
            // section d'édition, avec son `h2` en corps 2xl. C'est un **pied
            // de carte** : une note attachée au réglage qui la motive, pas la
            // suite d'un texte. L'app range ses explications longues de la
            // même façon, en `footer:` de `Section`.
            <SectionFooter>
                "Ce compte garde la " <b>"référence"</b> " du verset — son livre, son unité, "
                "son numéro —, la couleur choisie et la note écrite. "
                <b>"Jamais le texte du verset"</b> ", qui est déjà là. Un surlignage se "
                "rattache à un verset et non à une position dans le texte : c'est ce qui le "
                "garde juste quand une traduction est révisée. Tout s'efface depuis "
                <Link href="/fr/privacy">"la page de confidentialité"</Link>
                ", immédiatement et complètement."
            </SectionFooter>

            <ReadingSection />
            <RegistrySection />
            <CorpusSection />
            <Credits />
        </ReadingPage>
    }
}

// ── from src/interface/app.rs — the edition's site header above the reader ──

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

// ── from src/interface/tree.rs ──

/// Sommes-nous sous l'arbre de l'**édition** — la liseuse du site ?
///
/// Lu une fois, sans s'abonner : ce qui en dépend se décide au montage, et une
/// page ne change pas d'arbre sans se remonter.
///
/// C'est la question que posent les pages pour savoir quel registre composer :
/// un rappel en capitales et un chapeau en prose sous l'édition, un grand titre
/// serré et rien d'autre sous l'app. ==Le registre se demande une fois, en haut
/// de la page ; il ne se redérive pas à chaque prop.==
pub fn under_edition() -> bool {
    current_tree() == Tree::Reader
}
