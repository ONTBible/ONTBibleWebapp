use leptos::prelude::*;

use crate::domain::register::{BookNumbering, BridgeLanguage};
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;

use crate::api::my_account;
use crate::domain::account::Provider;
use crate::interface::design::{
    provide_preferences, Group, Link, ReadingPage, Row, SectionFooter, SectionHeader,
};
use crate::interface::head::Head;

/// `/fr/compte` — ouvrir un compte, ou le fermer.
///
/// ## Ce que le compte apporte, et ce qu'il ne change pas
///
/// Il **ajoute** les surlignages et les notes, et les fait suivre entre le site
/// et l'app. Il ne change rien à la lecture : le corpus, le lexique et le verset
/// du jour sont là sans lui, et le resteront.
///
/// Ce n'est pas une politesse — c'est la conséquence de ce que ces données
/// sont. Le backend le dit en tête de son module de synchronisation :
/// « les surlignages et les notes d'un lecteur de Bible, rattachés à une
/// identité, révèlent des convictions religieuses : article 9 du RGPD ». Un site
/// qui exigerait un compte pour lire ferait de cette lecture une donnée.
#[component]
pub fn Account() -> impl IntoView {
    // **Deux pages, une par arbre.** L'auteur a demandé le 10 décembre 2026
    // que la page « Vous » de la webapp soit *exactement* l'onglet Vous de
    // l'app iOS, et que rien n'y reste de l'ancienne sauf le choix de
    // l'habillage. L'édition garde la sienne : elle reproduit la production.
    //
    // **Sous la webapp, il n'y a plus de page du compte** — demandé par Gloire
    // le 10 décembre 2026 : « je veux que la page account en full screen ne
    // soit plus servie, et que lorsque je mets account dans l'URL ce soit le
    // popup qui s'ouvre ». L'adresse rend donc la Bible, et la feuille du compte
    // **ouverte par-dessus** : `provide_account` lit l'adresse au montage.
    //
    // La Bible et non une autre : c'est l'onglet où l'on arrive, et la feuille
    // se referme sur elle — `AccountSheet` la donne en `callback`.
    //
    // L'adresse reste celle du retour OAuth : un lecteur qui vient de se
    // connecter retrouve son compte ouvert, au-dessus de la Bible.
    if crate::interface::tree::under_edition() {
        view! { <EditionAccount /> }.into_any()
    } else {
        view! { <super::read::Read /> }.into_any()
    }
}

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

            // **L'habillage en tête**, avant même les réglages de lecture.
            //
            // Il était en seconde position et l'auteur ne l'a pas trouvé — « les
            // btn pour passer de webapp à liseuse web ont sauté ». Ils n'avaient
            // pas sauté : ils étaient sous une section longue, dans une page qui
            // en compte cinq.
            //
            // ==Un réglage qui change tout l'écran ne se range pas parmi ceux
            // qui changent un détail du texte.== C'est le plus structurant de
            // cette page — il décide de ce qu'on voit partout ailleurs — donc il
            // passe devant, et le reste garde son ordre.
            <LayoutChoice />
            <ReadingSection />
            <RegistrySection />
            <CorpusSection />
            <Credits />
        </ReadingPage>
    }
}

/// L'état ouvert : on peut reprendre sa lecture, ou partir.
#[component]
fn Open() -> impl IntoView {
    // Où l'on en était. C'est le seul endroit du site qui montre la position :
    // elle n'a de sens qu'ici, où l'on ne lit pas encore.
    let position = Resource::new_blocking(|| (), |_| async { crate::api::my_position().await });

    // **Reprendre sa lecture là où l'autre appareil l'a laissée.** C'est sans
    // doute le plus utile des trois : on ferme l'app sur l'iPhone à un verset,
    // on ouvre le site, et la reprise pointe déjà au bon endroit.
    Effect::new(move |_| {
        crate::interface::watch::watch_for(move || position.refetch());
    });

    view! {
        <p class="mb-6">
            "Votre compte est ouvert. Vos surlignages suivent entre ce site et l'application."
        </p>

        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                position
                    .await
                    .ok()
                    .flatten()
                    .map(|p| {
                        view! {
                            <p class="mb-6">
                                "Vous lisiez "
                                <Link href=crate::domain::paths::unit(crate::interface::tree::current_tree(), &p.book_id, &p.chapter_id)>{p.chapter_title.clone()}</Link>
                                // Le verset n'est pas nommé : le site retient
                                // l'unité, pas la ligne — voir
                                // `api::remember_position`. Annoncer un verset
                                // qu'on ne vise pas serait une précision fausse.
                                ". Reprendre là où vous en étiez ?"
                            </p>
                        }
                    })
            })}
        </Suspense>
        // `rel="external"` — et **c'est lui qui fait tout le travail**.
        //
        <MyProfile />
        <crate::interface::pages::account_passkeys::PasskeysSection />
        <MyVerses />

        // Une ancre ordinaire ne suffisait pas : le routeur de Leptos intercepte
        // *tous* les clics sur les liens internes, cherche le chemin dans ses
        // pages, ne le trouve pas — ces routes-ci sont posées avant lui, dans
        // `main.rs` — et rend sa page d'erreur.
        //
        // Le symptôme était exactement celui que Gloire a décrit : « ça ne
        // s'affiche que quand je recharge ». Au rechargement, le navigateur fait
        // une vraie requête, le serveur répond, tout marche. Au clic, jamais.
        //
        // `location/mod.rs:346` chez `leptos_router` : le routeur rend la main
        // si l'ancre porte `download` ou un `rel` contenant `external`.
        <a
            rel="external"
            href="/fr/compte/partir"
            class="inline-block rounded-full border border-gold/50 px-6 py-3 text-sm uppercase tracking-caps text-accent no-underline transition-colors hover:border-gold hover:bg-aubergine/40"
        >
            "Se déconnecter"
        </a>
    }
}

/// Ce que dit un retour de connexion qui a échoué.
///
/// **Une fonction libre et non une closure de la page** : c'est `Closed` qui
/// l'affiche, dans le pied de sa carte, et non plus la page en tête. Le
/// message doit vivre là où il se rend — sinon il faut le faire descendre par
/// un prop à travers deux composants, et la première refonte le décroche.
///
/// Les codes viennent de la route de retour, qui les pose dans l'adresse.
fn login_error() -> Option<&'static str> {
    use_query_map()
        .read()
        .get("erreur")
        .map(|code| match code.as_str() {
            "refus" => "La connexion a été interrompue. Rien n'a été enregistré.",
            "expire" => "La demande a expiré. Recommencez, ça ne prend qu'un instant.",
            "indisponible" => "Le service de comptes ne répond pas. Réessayez dans un moment.",
            "fournisseur" | "reponse" | "interne" => {
                "Quelque chose s'est mal passé de notre côté. Réessayez."
            }
            _ => "La connexion n'a pas abouti.",
        })
}

/// L'état fermé : on propose les fournisseurs déclarés.
#[component]
fn Closed() -> impl IntoView {
    let available_providers: Vec<Provider> = Provider::all()
        .into_iter()
        .filter(|f| crate::interface::public_account::available(*f))
        .collect();

    let partial = available_providers.len() < Provider::all().len();

    // **En local, aucun de ces boutons ne peut aboutir**, et il faut le dire.
    //
    // `return_url()` vaut `ORIGINE + /fr/compte/retour`, c'est-à-dire
    // `https://ontbible.com/…` — l'adresse enregistrée chez les trois
    // fournisseurs, et qu'on ne peut pas changer par hôte : chacun la
    // **recompare à l'octet** à l'échange.
    //
    // La chaîne, depuis `127.0.0.1` :
    //
    // ```text
    // 1  le cookie « ont_aller » est posé sur 127.0.0.1
    // 2  le fournisseur reçoit redirect_uri = https://ontbible.com/…
    // 3  il renvoie le lecteur sur ontbible.com — une autre origine
    // 4  le cookie n'y existe pas → « cookie d'aller absent »
    // ```
    //
    // ==Un parcours qui ne peut pas aboutir ne doit pas commencer.== Gloire
    // l'a essayé « très souvent » avant qu'on ne mesure pourquoi : rien à
    // l'écran ne distinguait un échec systématique d'une panne passagère, et
    // la fenêtre du fournisseur qui se referme ressemble à un incident.
    //
    // Le discriminant est le **profil de compilation** et non l'hôte observé :
    // `cargo leptos watch` compile en debug, le déploiement en release. Une
    // lecture de `window.location` serait plus exacte et coûterait un
    // désaccord d'hydratation pour un cas que ce test couvre entièrement.
    if cfg!(debug_assertions) {
        return view! {
            <SectionHeader subdued=true>"Compte"</SectionHeader>
            <p class="text-ink">
                "La connexion ne fonctionne pas sur ce serveur local."
            </p>
            <p class="mt-3 text-ink-soft">
                "L'adresse de retour enregistrée chez Apple, Google et GitHub est "
                <code>"ontbible.com"</code>
                " — ils y renvoient quoi qu'il arrive, et le cookie posé ici ne l'y suit pas. "
                "Pour ouvrir une session, allez sur "
                <Link href="https://ontbible.com/fr/liseuse/compte">"ontbible.com"</Link>
                "."
            </p>
            <p class="mt-3 text-ink-soft">
                "Tout le reste du site se vérifie ici : la lecture, le lexique, la recherche, "
                "les réglages et les surlignages, qui fonctionnent sans compte."
            </p>
        }
        .into_any();
    }

    view! {
        <SectionHeader subdued=true>"Compte"</SectionHeader>

        // **Des capsules pleines, en aplat de marque.** Elles étaient cerclées
        // et en capitales espacées — la forme que le design system réserve à
        // une *seconde* voie, et la voix de l'édition. Or c'est ici l'action
        // principale de l'écran, et l'app la peint en `brandInk` avec
        // `onBrandAccent` dessus : le même aplat que la carte de
        // prononciation, et pour la même raison — « ceci n'est pas du corpus,
        // c'est l'app qui te parle ».
        //
        // Pleine largeur et empilées, comme là-bas : trois libellés
        // « Continuer avec … » côte à côte ne tiennent sur aucun téléphone, et
        // une action principale ne se met pas en concurrence avec elle-même.
        <div class="flex flex-col gap-3">
            {available_providers
                .iter()
                .map(|f| {
                    let f = *f;
                    view! {
                        <a
                            // Même raison qu'à la déconnexion : ces routes sont
                            // servies avant le routeur, qui rendrait son 404.
                            rel="external"
                            href=format!("/fr/compte/aller/{}", f.key())
                            class="pressed hover-lift hover-lift--raised flex items-center justify-center gap-3 rounded-full bg-brand-ink px-6 py-3.5 text-center font-heading text-on-brand-accent no-underline"
                        >
                            // **La marque, en monochrome.** L'app portait trois
                            // provenances pour trois boutons — `apple.logo`,
                            // un `g.circle.fill` qui n'est pas le G de Google,
                            // et trois chevrons pour GitHub. Trois graisses,
                            // trois grilles.
                            //
                            // L'auteur a tranché pour Ionicons, monochrome, le
                            // 29 septembre 2026 : les trois prennent alors la
                            // teinte de leur bouton au lieu d'y poser la leur.
                            //
                            // **Google demande son mark en quatre couleurs**,
                            // et aucune variante monochrome officielle
                            // n'existe — mesuré côté app, cinq sources du kit
                            // essayées. C'est donc un écart connu, pas un
                            // oubli ; et il coûte moins ici, un site n'étant
                            // relu par personne. Ce qu'on garde est que les
                            // deux écrans se ressemblent.
                            <svg
                                aria-hidden="true"
                                viewBox="0 0 512 512"
                                fill="currentColor"
                                class="size-[1.15em] shrink-0"
                            >
                                <path d=crate::interface::design::symbols::trace(
                                    &format!("marque-{}", f.key()),
                                    false,
                                ) />
                            </svg>
                            <span>"Continuer avec " {f.name()}</span>
                        </a>
                    }
                })
                .collect_view()}
            <crate::interface::pages::account_passkeys::PasskeySignIn />
        </div>

        {partial
            .then(|| {
                view! {
                    <p class="short-note mt-3 px-4 text-[0.82em] text-ink-soft/80">
                        "D'autres façons de se connecter arrivent."
                    </p>
                }
            })}

        // **L'échec s'ajoute à l'explication, il ne la remplace pas.**
        //
        // C'est une leçon que l'app a payée cher : son message d'erreur
        // *remplaçait* le pied, donc une connexion ratée effaçait la seule
        // phrase qui dit que le compte est facultatif — et laissait croire
        // l'app cassée. Un examinateur de l'App Store l'a vue ainsi le
        // 19 août 2026.
        //
        // Le site avait la même forme sous un autre nom : l'erreur était un
        // bloc en tête de page, détaché, et la phrase qui rassure vivait
        // quatre écrans plus bas.
        <SectionFooter>
            {move || {
                login_error()
                    .map(|message| {
                        view! {
                            // La braise de la gamme et non le rouge du système :
                            // un échec se lit sans crier.
                            <span
                                role="alert"
                                class="mb-2 block rounded-block bg-emphasis/12 px-3 py-2 text-emphasis"
                            >
                                {message}
                            </span>
                        }
                    })
            }}
            "La lecture, les surlignages et les notes fonctionnent entièrement sans compte. "
            "La connexion ne sert qu'à les retrouver sur un autre appareil."
        </SectionFooter>
    }
    .into_any()
}

/// Tous les versets que le lecteur a marqués, rangés par livre.
///
/// ## Elle n'existe que pour un compte ouvert
///
/// Sans lui, il n'y a rien à montrer — et une liste vide accompagnée d'un
/// « connectez-vous pour voir » serait un cadre vide qui promet quelque chose.
/// Le composant n'est donc rendu que par `Open`.
///
/// ## L'ordre du corpus, et le texte recomposé
///
/// La liste suit l'ordre des livres, pas celui des marques : on cherche « ce
/// que j'ai marqué dans *Bereshit* », pas « ce que j'ai marqué mardi ». Et le
/// texte de chaque verset est **recomposé depuis le corpus** — il n'est stocké
/// nulle part, ce qui le garde juste quand une traduction est révisée.
/// `standalone` : l'écran « Surlignages » de la webapp, qui porte déjà son titre.
#[component]
fn MyVerses(#[prop(optional)] standalone: bool) -> impl IntoView {
    let register = crate::interface::design::register();
    let verses = Resource::new_blocking(|| (), |_| async { crate::api::my_verses().await });

    // Un surlignage posé sur le téléphone paraît ici sans qu'on recharge.
    // C'est le même mécanisme que pour le profil, et sans la réserve de
    // l'édition : on ne modifie pas cette liste en place, on la regarde.
    Effect::new(move |_| {
        crate::interface::watch::watch_for(move || verses.refetch());
    });
    // `None` = toutes. Le filtre vit ici et non dans l'adresse : c'est un
    // regard qu'on porte sur sa propre liste, pas un endroit qu'on partage.
    let (filter, set_filter) = signal(None::<String>);

    view! {
        <div class=if standalone { "" } else { "mt-14 border-t border-hairline pt-10" }>
            {(!standalone).then(|| view! { <h2 class="text-2xl">"Vos versets"</h2> })}

            <Transition fallback=|| {
                view! {
                    <crate::interface::design::Loading rows=2 button=true />
                }
            }>
                {move || Suspend::new(async move {
                    let all_verses = verses.await.unwrap_or_default();

                    // Les couleurs employées, avec leur compte, dans l'ordre de
                    // la palette et non d'apparition : un filtre dont les
                    // pastilles changent de place d'une visite à l'autre se
                    // relit à chaque fois.
                    let colors: Vec<(&'static str, &'static str, &'static str, usize)> =
                        crate::domain::highlight::Color::all()
                            .into_iter()
                            .filter_map(|c| {
                                let n = all_verses.iter().filter(|v| v.color == c.key()).count();
                                (n > 0).then_some((c.key(), c.name(), c.tint(), n))
                            })
                            .collect();

                    let total_all: usize = colors.iter().map(|(_, _, _, n)| n).sum();
                    let chosen = filter.get();
                    let list: Vec<_> = match &chosen {
                        Some(key) => all_verses.into_iter().filter(|v| v.color == *key).collect(),
                        None => all_verses,
                    };
                    if list.is_empty() && chosen.is_none() {
                        return view! {
                            <p class="text-ink-soft">
                                "Vous n'avez encore rien surligné. Ouvrez un chapitre, "
                                "touchez un verset, et choisissez une couleur."
                            </p>
                        }
                            .into_any();
                    }

                    // Groupé par livre, dans l'ordre où la fonction serveur les
                    // rend — elle a déjà trié selon le sommaire du corpus, donc
                    // il n'y a qu'à couper aux changements de livre.
                    struct BookGroup {
                        book_id: String,
                        ont_title: String,
                        short: Option<String>,
                        french: String,
                        gloss: Option<String>,
                        verses: Vec<crate::api::HighlightedVerse>,
                    }
                    let mut groups: Vec<BookGroup> = Vec::new();
                    for v in list {
                        match groups.last_mut() {
                            Some(group) if group.book_id == v.book_id => group.verses.push(v),
                            _ => groups.push(BookGroup {
                                book_id: v.book_id.clone(),
                                ont_title: v.book_title.clone(),
                                short: v.book_short.clone(),
                                french: v.french_book.clone(),
                                gloss: v.book_gloss.clone(),
                                verses: vec![v],
                            }),
                        }
                    }

                    let count: usize = groups.iter().map(|g| g.verses.len()).sum();

                    view! {
                        // Le filtre ne paraît qu'à partir de deux couleurs : à
                        // une seule il ne trierait rien, et proposerait un geste
                        // sans effet. C'est la condition de l'app, à l'identique.
                        {(colors.len() > 1)
                            .then(|| {
                                view! {
                                    <div class="mb-8 flex flex-wrap gap-2" role="group" aria-label="Filtrer par couleur">
                                        <ColorFilter
                                            key=None
                                            name="Toutes".to_string()
                                            tint=None
                                            count=total_all
                                            chosen=chosen.clone()
                                            apply=set_filter
                                        />
                                        {colors
                                            .iter()
                                            .map(|(key, name, tint, n)| {
                                                view! {
                                                    <ColorFilter
                                                        key=Some(key.to_string())
                                                        name=name.to_string()
                                                        tint=Some(tint.to_string())
                                                        count=*n
                                                        chosen=chosen.clone()
                                                        apply=set_filter
                                                    />
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                }
                            })}

                        <p class="tabular-figures mb-8 text-sm text-ink-soft">
                            {count} " verset" {(count > 1).then_some("s")} " marqué"
                            {(count > 1).then_some("s")}
                        </p>

                        {groups
                            .into_iter()
                            .map(|BookGroup { ont_title: ont, short, french, gloss, verses, .. }| {
                                // **Le titre et le nom de dessous suivent le
                                // registre**, comme l'en-tête de `MesSurlignages`
                                // depuis #488 : le français reçu allumé met
                                // « Genèse » en titre et *Bereshit* dessous.
                                //
                                // Le nom de dessous suivait jusqu'ici le pont seul,
                                // quel que soit le réglage — la glose n'arrivait
                                // jamais jusqu'à cet écran.
                                let heading = {
                                    let (ont, short, french) =
                                        (ont.clone(), short.clone(), french.clone());
                                    move || register.get().book_title(&ont, short.as_deref(), &french)
                                };
                                // Le nom ONT est de l'hébreu, en titre comme
                                // dessous : le jeton (ONTBibleApp#705).
                                let french_title = Signal::derive({
                                    let french = french.clone();
                                    move || register.get().french_is_title(&french)
                                });
                                let second = move || {
                                    register.get().book_subtitle(
                                        &ont,
                                        short.as_deref(),
                                        &french,
                                        gloss.as_deref(),
                                    )
                                };
                                view! {
                                    <section class="mb-10">
                                        <h3 class="mb-4">
                                            <span
                                                class="block text-sm uppercase tracking-caps text-accent"
                                                class=("hebrew-latin", move || !french_title.get())
                                            >
                                                {heading}
                                            </span>
                                            {move || {
                                                second()
                                                    .map(|name| {
                                                        view! {
                                                            <span
                                                                class="block text-sm text-ink-soft"
                                                                class=("hebrew-latin", french_title.get())
                                                            >
                                                                {name}
                                                            </span>
                                                        }
                                                    })
                                            }}
                                        </h3>
                                        <ul class="m-0 list-none p-0">
                                            {verses
                                                .into_iter()
                                                .map(|v| view! { <VerseItem v /> })
                                                .collect_view()}
                                        </ul>
                                    </section>
                                }
                            })
                            .collect_view()}
                    }
                        .into_any()
                })}
            </Transition>
        </div>
    }
}

/// Un verset marqué, avec sa teinte et sa note.
///
/// La couleur se pose sur un **filet de gauche** et non sur le fond, comme dans
/// la liseuse : ici les entrées se suivent en liste, et cinq fonds colorés à la
/// file feraient une bande dessinée. Le filet dit la même chose en pesant moins.
#[component]
fn VerseItem(v: crate::api::HighlightedVerse) -> impl IntoView {
    let tint = crate::domain::highlight::Color::from_key(&v.color)
        .map(|c| c.tint())
        .unwrap_or("#E8C973");
    let path = crate::domain::paths::unit_path_with_verses(
        crate::interface::tree::current_tree(),
        &v.book_id,
        &v.unit_id,
        &v.verse.to_string(),
    );

    // The reference follows the reader's naming and register, as
    // `MesSurlignages` does since ONTBibleApp#674.
    let reference = {
        let register = crate::interface::design::register();
        let (recorded, ont, short, french) = (
            v.unit_title.clone(),
            v.book_title.clone(),
            v.book_short.clone(),
            v.french_book.clone(),
        );
        move || {
            register
                .get()
                .unit_title(&recorded, &ont, short.as_deref(), &french)
        }
    };

    view! {
        <li class="mb-6 border-s-2 ps-4" style=format!("border-color: {tint}")>
            // Le renvoi à gauche, la date à droite — la disposition de
            // `LigneDeSurlignage` dans l'app. La date dit quand on a marqué, ce
            // qui est la seule chose que la référence ne dit pas.
            <div class="flex items-baseline justify-between gap-4">
                <Link href=path>
                    <span class="tabular-figures text-sm text-ink-soft">
                        {reference} ":" {v.verse}
                    </span>
                </Link>
                <span class="tabular-figures shrink-0 text-sm text-ink-soft/70">
                    {v.when_displayed}
                </span>
            </div>
            // Le texte passe par `composer` : il vient du corpus, donc il porte
            // les espaces ordinaires devant les ponctuations doubles que le
            // français veut insécables. C'est la règle du §8 bis, et elle vaut
            // pour toute chaîne du corpus posée dans une page.
            <p class="mt-1 mb-0">
                {crate::interface::design::verse::composer(&v.text)}
            </p>
            {v
                .note
                .map(|note| {
                    view! {
                        <p class="mt-2 mb-0 flex gap-2 text-sm text-ink-soft">
                            <span aria-hidden="true" class="text-accent">"❞"</span>
                            <span>{note}</span>
                        </p>
                    }
                })}
        </li>
    }
}

/// Une pastille du filtre de couleur.
///
/// Elle porte son **compte**, comme dans l'app : sans lui, on choisit une
/// couleur pour découvrir qu'elle ne garde rien, et l'on recommence.
#[component]
fn ColorFilter(
    key: Option<String>,
    name: String,
    tint: Option<String>,
    count: usize,
    chosen: Option<String>,
    apply: WriteSignal<Option<String>>,
) -> impl IntoView {
    let active = chosen == key;
    let to_apply = key.clone();
    view! {
        <button
            type="button"
            aria-pressed=active.to_string()
            class="flex items-center gap-2 rounded-full border px-3 py-1 text-sm transition-colors motion-reduce:transition-none"
            class=("border-accent", active)
            class=("text-ink-strong", active)
            class=("border-hairline", !active)
            class=("text-ink-soft", !active)
            on:click=move |_| apply.set(to_apply.clone())
        >
            {tint
                .map(|t| {
                    view! {
                        <span
                            aria-hidden="true"
                            class="size-2.5 shrink-0 rounded-full"
                            style=format!("background-color: {t}")
                        />
                    }
                })}
            <span>{name}</span>
            <span class="tabular-figures text-ink-soft/70">{count}</span>
        </button>
    }
}

/// Le profil du lecteur — ce qu'il choisit de dire de lui.
///
/// ## Il se lit d'abord, il s'écrit ensuite
///
/// Le premier état est un **affichage**, pas un formulaire. Un compte neuf n'a
/// rien à montrer et le dit en une phrase ; un compte qui a un profil le montre
/// tel qu'il est. On n'ouvre les champs que sur un geste — sinon la page de
/// compte s'ouvre sur un travail à faire, alors qu'elle sert d'abord à
/// retrouver ce qu'on a.
///
/// ## Le portrait vient de l'app, et le site n'y touche pas
///
/// Le téléverser demanderait un stockage que le projet n'a pas. On affiche
/// celui qui existe, on relit sa valeur avant d'écrire le reste pour ne pas
/// l'effacer, et à défaut on montre les initiales — ce que fait l'app quand un
/// lecteur n'a pas posé d'image.
/// `standalone` : l'écran « Profil » de la webapp, qui porte déjà son titre.
#[component]
fn MyProfile(#[prop(optional)] standalone: bool) -> impl IntoView {
    // **`Transition` et non `Suspense`, et c'est tout le sujet de PRO-250.**
    //
    // Les deux attendent une ressource ; ils ne font pas la même chose quand
    // elle se **recharge**. `Suspense` retombe sur sa forme d'attente — donc
    // il échange un bloc contre un autre, et deux blocs n'ont jamais tout à
    // fait la même hauteur. `Transition` garde la vue en place et la remplace
    // quand la donnée est là.
    //
    // ==Un bloc qu'on échange bouge ; un bloc qu'on remplit, non.==
    //
    // Ça compte ici plus qu'ailleurs, parce que ce profil se **relit tout
    // seul** : après un enregistrement, et à chaque passage de `watch`. Avec
    // `Suspense`, chacun de ces rechargements faisait disparaître le nom, la
    // bio et le portrait pour les faire revenir — un clignotement que le
    // lecteur n'a pas demandé et qui ne lui apprend rien.
    //
    // La forme d'attente ne sert donc plus qu'au **premier** affichage, quand
    // il n'y a rien à garder. C'est exactement ce qu'on lui demande.
    let profile = Resource::new_blocking(|| (), |_| async { crate::api::my_profile().await });
    let (edited, set_edited) = signal(false);
    let save = ServerAction::<crate::api::SaveMyProfile>::new();

    // Après un enregistrement, on relit : le backend garde le plus récent des
    // deux profils, donc ce qu'on vient d'envoyer n'est pas forcément ce qui
    // fait foi. Afficher notre propre envoi mentirait dans ce cas.
    Effect::new(move |_| {
        if save.version().get() > 0 {
            profile.refetch();
            set_edited.set(false);
        }
    });

    // **Et on relit aussi sans qu'on ait rien fait ici.**
    //
    // Le lecteur a deux appareils, parfois trois. Un profil modifié sur son
    // iPhone n'atteint ce site que si quelqu'un redemande — HTTP ne laisse pas
    // le serveur parler le premier. `watch::watch_for` redemande.
    //
    // On n'y touche pas pendant qu'il édite : écraser un champ en cours de
    // frappe serait pire que l'attente qu'on cherche à supprimer.
    //
    //   Rafraîchir ce que quelqu'un est en train d'écrire, c'est lui prendre
    //   son travail des mains.
    Effect::new(move |_| {
        crate::interface::watch::watch_for(move || {
            if !edited.get_untracked() {
                profile.refetch();
            }
        });
    });

    view! {
        <div class=if standalone { "" } else { "mt-14 border-t border-hairline pt-10" }>
            {(!standalone).then(|| view! { <h2 class="text-2xl">"Vous"</h2> })}

            <Transition fallback=|| {
                view! {
                    <crate::interface::design::Loading
                        portrait=true
                        rows=3
                        button=true
                    />
                }
            }>
                {move || Suspend::new(async move {
                    let p = profile.await.ok().flatten().unwrap_or_default();
                    let empty = p.is_empty();
                    let initials = p.initials();
                    let name = p.bar_name();
                    let at_handle = p.at_handle();
                    let bio = p.bio.clone();
                    let portrait = p.portrait.clone();
                    let (u, pr, n, b) = (
                        p.username.clone(),
                        p.first_name.clone(),
                        p.name.clone(),
                        p.bio.clone(),
                    );

                    view! {
                        <Show
                            when=move || !edited.get()
                            fallback=move || {
                                let (u, pr, n, b) = (
                                    u.clone(),
                                    pr.clone(),
                                    n.clone(),
                                    b.clone(),
                                );
                                view! {
                                    <ActionForm action=save>
                                        <Champ name="nom_dusage" label="Nom d'usage" value=u />
                                        <Champ name="prenom" label="Prénom" value=pr />
                                        <Champ name="nom" label="Nom" value=n />
                                        <label class="mt-4 block">
                                            <span class="mb-2 block text-sm uppercase tracking-caps text-ink-soft">
                                                "Bio"
                                            </span>
                                            <textarea
                                                name="bio"
                                                rows="3"
                                                class="w-full rounded-sm border border-hairline bg-surface/40 px-4 py-3 text-base text-ink focus:border-accent focus:outline-none"
                                            >
                                                {b}
                                            </textarea>
                                        </label>
                                        <div class="mt-4 flex gap-3">
                                            <button
                                                type="submit"
                                                class="rounded-full border border-accent px-5 py-1 text-sm uppercase tracking-caps text-accent"
                                            >
                                                "Enregistrer"
                                            </button>
                                            <button
                                                type="button"
                                                class="rounded-full border border-hairline px-5 py-1 text-sm uppercase tracking-caps text-ink-soft"
                                                on:click=move |_| set_edited.set(false)
                                            >
                                                "Annuler"
                                            </button>
                                        </div>
                                    </ActionForm>
                                }
                            }
                        >
                            {
                                let (initials, name, at_handle, bio, portrait) = (
                                    initials.clone(),
                                    name.clone(),
                                    at_handle.clone(),
                                    bio.clone(),
                                    portrait.clone(),
                                );
                                view! {
                                    <div class="flex items-start gap-4">
                                        // Le portrait, ou les initiales. Jamais un
                                        // trou : un profil sans image est un cas
                                        // normal, pas une donnée manquante.
                                        // Le champ porte des **octets en base64**, pas
                                        // une adresse : il passe par
                                        // `portrait_url`, qui reconnaît le
                                        // format et compose le `data:` URI. Posé tel
                                        // quel dans `src=`, il rendait une icône
                                        // d'image cassée.
                                        //
                                        // Un format inconnu rend `None`, donc les
                                        // initiales : un type MIME deviné est un
                                        // défaut qui attend.
                                        {match portrait
                                            .as_deref()
                                            .and_then(crate::domain::profile::portrait_url)
                                        {
                                            Some(src) => {
                                                view! {
                                                    <img
                                                        src=src
                                                        alt=""
                                                        class="size-14 shrink-0 rounded-full object-cover"
                                                    />
                                                }
                                                    .into_any()
                                            }
                                            None => {
                                                view! {
                                                    <span
                                                        aria-hidden="true"
                                                        class="flex size-14 shrink-0 items-center justify-center rounded-full border border-hairline text-lg text-ink-soft"
                                                    >
                                                        {initials}
                                                    </span>
                                                }
                                                    .into_any()
                                            }
                                        }}
                                        <div class="min-w-0">
                                            <p class="mb-0 text-lg text-ink-strong">{name}</p>
                                            {at_handle
                                                .map(|a| {
                                                    view! {
                                                        <p class="mb-0 text-sm text-ink-soft">{a}</p>
                                                    }
                                                })}
                                            {(!bio.is_empty())
                                                .then(|| view! { <p class="mt-3 mb-0">{bio}</p> })}
                                            {empty
                                                .then(|| {
                                                    view! {
                                                        <p class="mt-1 mb-0 text-ink-soft">
                                                            "Vous n'avez rien écrit de vous. Ce que vous mettrez ici \
                                                             vous suivra dans l'application."
                                                        </p>
                                                    }
                                                })}
                                            <button
                                                type="button"
                                                class="mt-4 rounded-full border border-hairline px-4 py-1 text-sm uppercase tracking-caps text-ink-soft"
                                                on:click=move |_| set_edited.set(true)
                                            >
                                                {if empty { "Se présenter" } else { "Modifier" }}
                                            </button>
                                        </div>
                                    </div>
                                }
                            }
                        </Show>
                    }
                })}
            </Transition>
        </div>
    }
}

/// Un champ de texte du formulaire de profil.
#[component]
fn Champ(name: &'static str, label: &'static str, value: String) -> impl IntoView {
    view! {
        <label class="mt-4 block">
            <span class="mb-2 block text-sm uppercase tracking-caps text-ink-soft">
                {label}
            </span>
            <input
                type="text"
                name=name
                value=value
                autocomplete="off"
                class="w-full rounded-sm border border-hairline bg-surface/40 px-4 py-3 text-base text-ink focus:border-accent focus:outline-none"
            />
        </label>
    }
}

/// La section « Lecture » de l'app.
///
/// Elle porte trois entrées là-bas — réglages, options de partage, surlignages
/// avec leur compteur. Le site en a deux, et l'absence est nommée plus bas.
#[component]
fn ReadingSection() -> impl IntoView {
    view! {
        <SectionHeader subdued=true>"Lecture"</SectionHeader>
        <Group>
            // **Les réglages sont atteignables d'ici**, et pas seulement
            // depuis le bouton « aA » d'un chapitre. C'est ce que l'app fait,
            // et la raison tient : on veut parfois régler sa typographie
            // **avant** d'ouvrir un texte, et le bouton « aA » n'existe que
            // dans un texte ouvert.
            //
            // Le lien mène à la Bible, où la feuille s'ouvre : le site n'a pas
            // d'écran de réglages à lui, et lui en fabriquer un ferait une
            // seconde copie des mêmes bascules.
            <Row
                path=Some(crate::domain::paths::settings(crate::interface::tree::current_tree()))
                title=Box::new(|| view! { "Réglages de lecture" }.into_any())
                subtitle=Box::new(|| {
                    view! { "Thème, fonte, taille, niveaux du texte" }.into_any()
                })
            />
            <Row
                path=Some(format!(
                    "{}#versets",
                    crate::domain::paths::account(crate::interface::tree::current_tree())
                ))
                title=Box::new(|| view! { "Surlignages" }.into_any())
                subtitle=Box::new(|| view! { "Ce que vous avez marqué" }.into_any())
            />
        </Group>
        // **« Options de partage » n'y est pas**, et ce n'est pas un oubli :
        // l'écran qu'elle règle chez l'app est l'action *Image*, qui rend un
        // carré de 1080 px. Le site ne la porte pas encore — une entrée qui
        // règlerait une action inexistante serait « allumée vers rien ».
        <SectionFooter>
            "Les réglages s'ouvrent aussi par le bouton « aA » d'un chapitre, "
            "au moment où l'on décide d'éteindre une glose."
        </SectionFooter>
    }
}

/// Le registre — **le réglage qui décide de ce qu'on lit**, pas de son état.
///
/// ## Pourquoi il est ici et non dans les réglages de lecture
///
/// L'app l'en a sorti délibérément, et son commentaire dit pourquoi : il était
/// rangé « entre la disposition des versets et la taille du texte », c'est-à-
/// dire **avec la typographie**. Or il ne change pas la façon dont le texte se
/// présente : il change **ce que les livres sont appelés**, donc le corpus tel
/// que le lecteur le rencontre.
///
/// Le site l'avait au même mauvais endroit — dans la feuille « aA », entre les
/// gloses et le corps. Il y reste atteignable en lecture, où l'on bascule d'un
/// geste ; il a désormais **sa carte** ici, où l'on décide.
///
/// ## Et le texte qui l'accompagne n'est pas une notice
///
/// C'est l'explication la plus longue de l'app, et elle a sa raison : ce
/// réglage est **une béquille allumée par défaut**, et l'éteindre fait
/// apparaître des mots que le lecteur n'a peut-être jamais lus. Sans le pied,
/// il le remet sans comprendre ce qu'il vient de voir.
#[component]
fn RegistrySection() -> impl IntoView {
    // **`provide_preferences` et non `preferences`** : il faut pouvoir
    // **écrire**, et `preferences()` ne rend qu'un signal de lecture — son
    // repli muet rendrait d'ailleurs un signal constant, donc un interrupteur
    // qui ne commute rien. Elle est idempotente : appelée ici, elle retrouve
    // celui qu'`App` a posé pour tout le site, et la bascule est donc la même
    // que celle de la feuille « aA ».
    let prefs = provide_preferences();
    let received = Signal::derive(move || prefs.get().french);

    view! {
        // **La sortie vers le site, depuis le 10 décembre 2026.**
        //
        // Le pied de page a disparu sous la webapp ce jour-là — l'auteur la
        // veut clone de l'app iPadOS, et une app n'a pas de pied. Mais il
        // était la seule porte vers l'accueil, « Le pourquoi » et les pages
        // légales : la marque de la barre latérale était partie une heure
        // plus tôt.
        //
        // ==Une sortie qu'on retire se déplace ; elle ne se supprime pas.==
        // Sans ça on ne quitterait plus la webapp qu'en tapant une adresse,
        // et c'est l'impasse d'octobre rouverte en silence.
        //
        // Ici, parce que c'est là que l'app range tout ce qui parle d'elle-
        // même — le corpus, les crédits, les mentions.
        <SectionHeader subdued=true>"Le site"</SectionHeader>
        <Group>
            <Row
                path=Some("/fr".to_string())
                title=Box::new(|| view! { "La Bible ONT" }.into_any())
                subtitle=Box::new(|| view! { "Le propos, l'auteur, et ce que l'ONT n'est pas" }.into_any())
            />
        </Group>

        <SectionHeader subdued=true>"Le Corpus"</SectionHeader>
        <Group>
            <li>
                <label class="group flex cursor-pointer items-center justify-between gap-6 px-4 py-3.5">
                    <span class="text-ink">"Le nom reçu"</span>
                    <input
                        type="checkbox"
                        class="peer sr-only"
                        prop:checked=move || received.get()
                        on:change=move |_| prefs.update(|p| p.french = !p.french)
                    />
                    <span class="relative h-6 w-11 shrink-0 rounded-full bg-ink-soft/25 transition-colors peer-checked:bg-accent/40 peer-focus-visible:outline peer-focus-visible:outline-2 peer-focus-visible:outline-accent motion-reduce:transition-none">
                        <span class="absolute top-1/2 start-0.5 size-5 -translate-y-1/2 rounded-full bg-ink-soft transition-transform group-has-[:checked]:translate-x-5 group-has-[:checked]:bg-accent motion-reduce:transition-none"></span>
                    </span>
                </label>
            </li>
            // **La langue du pont, à part de celle de l'interface** —
            // ONTBibleApp#587 : on peut lire en anglais et garder des ponts
            // français. Éteint, il n'y a pas de pont, donc rien à choisir : la
            // ligne disparaît, comme chez l'app.
            {move || {
                received
                    .get()
                    .then(|| {
                        view! {
                            <li>
                                <label class="flex items-center justify-between gap-6 px-4 py-3.5">
                                    <span class="text-ink">"Langue du pont"</span>
                                    <select
                                        class="max-w-[12rem] rounded-md bg-transparent text-end text-ink-soft focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                                        on:change=move |event| {
                                            let code = event_target_value(&event);
                                            prefs
                                                .update(|p| {
                                                    p.bridge_language = BridgeLanguage::from_code(&code);
                                                });
                                        }
                                    >
                                        <option
                                            value=""
                                            selected=move || prefs.get().bridge_language.is_none()
                                        >
                                            "Comme l'interface"
                                        </option>
                                        {BridgeLanguage::ALL
                                            .into_iter()
                                            .map(|language| {
                                                view! {
                                                    // Chaque langue nommée dans la sienne, et
                                                    // déclarée comme telle : `lang` choisit les
                                                    // glyphes justes pour 日本語 et 简体中文.
                                                    <option
                                                        value=language.code()
                                                        lang=language.code()
                                                        selected=move || {
                                                            prefs.get().bridge_language == Some(language)
                                                        }
                                                    >
                                                        {language.endonym()}
                                                    </option>
                                                }
                                            })
                                            .collect_view()}
                                    </select>
                                </label>
                            </li>
                        }
                    })
            }}
            // **Short names by default, full ones for whoever turns them on**
            // — Gloire, 16 December 2026 (ONTBibleApp#674): « Titos » rather
            // than « El Titos ». Shown with the bridge on too: the ONT name
            // then goes under the French, and that is what this changes.
            <li>
                <label class="group flex cursor-pointer items-center justify-between gap-6 px-4 py-3.5">
                    <span class="text-ink">"Noms complets"</span>
                    <input
                        type="checkbox"
                        class="peer sr-only"
                        prop:checked=move || prefs.get().full_book_names
                        on:change=move |_| prefs.update(|p| p.full_book_names = !p.full_book_names)
                    />
                    <span class="relative h-6 w-11 shrink-0 rounded-full bg-ink-soft/25 transition-colors peer-checked:bg-accent/40 peer-focus-visible:outline peer-focus-visible:outline-2 peer-focus-visible:outline-accent motion-reduce:transition-none">
                        <span class="absolute top-1/2 start-0.5 size-5 -translate-y-1/2 rounded-full bg-ink-soft transition-transform group-has-[:checked]:translate-x-5 group-has-[:checked]:bg-accent motion-reduce:transition-none"></span>
                    </span>
                </label>
            </li>
            <li>
                <label class="flex items-center justify-between gap-6 px-4 py-3.5">
                    <span class="text-ink">"Numérotation des livres"</span>
                    <select
                        class="max-w-[12rem] rounded-md bg-transparent text-end text-ink-soft focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                        on:change=move |event| {
                            let digits = event_target_value(&event) == "digits";
                            prefs
                                .update(|p| {
                                    p.book_numbering = if digits {
                                        BookNumbering::Digits
                                    } else {
                                        BookNumbering::Hebrew
                                    };
                                });
                        }
                    >
                        // The Hebrew words as the vault writes them, then
                        // digits: neither translates.
                        <option
                            value="hebrew"
                            selected=move || prefs.get().book_numbering == BookNumbering::Hebrew
                        >
                            "Alef, Bet"
                        </option>
                        <option
                            value="digits"
                            selected=move || prefs.get().book_numbering == BookNumbering::Digits
                        >
                            "1, 2"
                        </option>
                    </select>
                </label>
            </li>
        </Group>
        <SectionFooter>
            "Allumé, les livres portent le nom qu'on leur connaît — « Apocalypse », "
            "« la Loi », « Chapitre 7 ». Éteint, ils portent ce que leur nom hébreu veut "
            "dire : « le machazeh de Yohanan », « la Fondation », « Parashah 7 »."
            <br /><br />
            "L'écart n'est pas une nuance de traduction. La "
            <i>"torah"</i> " est l'instruction qui vise ; le grec l'a rendue par "
            <i>"nomos"</i> ", le code qui contraint, et le français en a hérité « la Loi »."
            <br /><br />
            "Ce réglage est une béquille, et il est allumé pour qu'on puisse marcher avant "
            "de savoir. En l'éteignant, des mots apparaissent que vous n'avez peut-être "
            "jamais lus — " <i>"parashah"</i> ", la division que le scribe hébreu traçait en "
            "laissant un blanc, mille ans avant qu'on numérote des chapitres."
        </SectionFooter>
    }
}

/// Le choix de l'habillage — **l'application, ou l'édition**.
///
/// ## Pourquoi il est ici et pas dans la feuille « aA »
///
/// La feuille porte ce qui change **le texte** : ses niveaux, son corps, sa
/// fonte, sa peau. L'habillage ne touche pas au texte — les deux rendent la
/// même mesure, la même fonte, la même composition, et c'est ce fait mesuré qui
/// a permis de garder les deux sans les faire diverger.
///
/// Il change ce qu'il y a **autour**, c'est-à-dire la façon dont on circule. Et
/// une façon de circuler se décide une fois, là où l'on décide — pas au milieu
/// d'un chapitre. C'est la même raison qui a sorti le registre des réglages de
/// lecture : il y était rangé avec la typographie alors qu'il change ce que les
/// livres sont appelés.
///
/// ## Deux lignes nommées, et non un interrupteur
///
/// Un interrupteur dirait « habillage de l'application » avec un rond à
/// basculer, et le lecteur ne saurait pas ce que l'autre état lui donne. Deux
/// lignes disent chacune **ce qu'on y voit** — les onglets en bas, ou l'en-tête
/// du site — et le choix se fait sur la conséquence, pas sur le nom.
#[component]
fn LayoutChoice() -> impl IntoView {
    use crate::domain::reading::Layout;

    let prefs = provide_preferences();

    view! {
        <SectionHeader subdued=true>"L'habillage"</SectionHeader>
        <Group>
            {Layout::ALL
                .into_iter()
                .map(|layout| {
                    let selected = Signal::derive(move || prefs.get().layout == layout);
                    view! {
                        <li>
                            <label class="pressed--row hover-lift flex cursor-pointer items-start justify-between gap-5 px-4 py-3.5">
                                <span class="min-w-0">
                                    <span class="block text-ink">{layout.label()}</span>
                                    <span class="choice-note mt-1 block text-sm text-ink-soft text-pretty">
                                        {layout.note()}
                                    </span>
                                </span>
                                <input
                                    type="radio"
                                    name="habillage"
                                    class="peer sr-only"
                                    prop:checked=move || selected.get()
                                    on:change=move |_| prefs.update(|p| p.layout = layout)
                                />
                                // Le témoin est **plein quand il est choisi**, et
                                // c'est la seule marque : deux ronds cerclés dont
                                // l'un porte un point se distinguent mal quand on
                                // voit mal.
                                <span
                                    aria-hidden="true"
                                    class="mt-1 flex size-5 shrink-0 items-center justify-center rounded-full border border-ink-soft/50 peer-checked:border-accent peer-focus-visible:outline peer-focus-visible:outline-2 peer-focus-visible:outline-accent"
                                >
                                    <span
                                        class="size-2.5 rounded-full bg-accent transition-opacity motion-reduce:transition-none"
                                        class=("opacity-0", move || !selected.get())
                                    ></span>
                                </span>
                            </label>
                        </li>
                    }
                })
                .collect_view()}
        </Group>
        <SectionFooter>
            "Le texte ne bouge pas d'un habillage à l'autre\u{a0}: même largeur de "
            "colonne, même fonte, même composition. Ce qui change est ce qu'il y a "
            "autour — la façon d'aller d'un livre à l'autre."
            <br /><br />
            "L'adresse suit\u{a0}: l'application vit sous "
            // **Composées, pas écrites.** La garde de `domain::paths` a rougi
            // sur ce texte, et elle avait raison : une adresse nommée à la main
            // dans une explication se périme comme une adresse nommée à la main
            // dans un lien. Elle mentirait au lecteur au lieu de le perdre, ce
            // qui est pire.
            <code>{Layout::Application.resolve(false).root()}</code>
            ", l'édition sous "
            <code>{Layout::Edition.resolve(false).root()}</code>
            ". Changer d'habillage vous laisse "
            <b>"sur la même page"</b> ", dans l'autre arbre — jamais à son accueil."
            <br /><br />
            "Votre choix est retenu dans ce navigateur, avec les autres réglages de "
            "lecture. Il ne demande aucun compte."
        </SectionFooter>
    }
}

/// L'état du chantier, comme `YouTab` le donne.
///
/// ## Pourquoi il est ici et pas seulement sur l'accueil
///
/// L'accueil l'annonce à qui **découvre** le projet — c'est un argument, et il
/// y est le cinquième bloc. Ici c'est autre chose : le lecteur qui revient veut
/// savoir *ce qui a bougé depuis la dernière fois*. L'app le range de même,
/// sous « Le Corpus », dans l'onglet où l'on va voir ses affaires.
///
/// Les nombres viennent du `manifest.json` du pipeline, figés par `build.rs` —
/// **jamais recopiés**. Un site qui annonce trois livres quand le vault en a
/// cinq ment sans que personne ne le remarque.
///
/// ## En lignes, pas en grille
///
/// Le site a déjà `Stats`, une grille de quatre cellules, et elle est juste
/// là où elle est : sur l'accueil, elle **frappe**. Dans une liste de réglages,
/// une grille rompt la colonne — l'app emploie des `LabeledContent`, c'est-à-
/// dire un intitulé à gauche et sa valeur à droite. C'est ce que `Row` fait
/// déjà, et c'est pour ça qu'elle a un prop `value`.
#[component]
fn CorpusSection() -> impl IntoView {
    view! {
        <Group>
            <Row
                title=Box::new(|| view! { "Livres rédigés" }.into_any())
                value=Box::new(|| {
                    view! {
                        <span class="tabular-figures whitespace-nowrap">
                            {env!("CORPUS_LIVRES_ECRITS")} " / " {env!("CORPUS_LIVRES")}
                        </span>
                    }
                        .into_any()
                })
            />
            <Row
                title=Box::new(|| view! { "Unités" }.into_any())
                value=Box::new(|| {
                    view! { <span class="tabular-figures">{env!("CORPUS_UNITES")}</span> }
                        .into_any()
                })
            />
            <Row
                title=Box::new(|| view! { "Versets" }.into_any())
                value=Box::new(|| {
                    view! { <span class="tabular-figures">{env!("CORPUS_VERSETS")}</span> }
                        .into_any()
                })
            />
            <Row
                title=Box::new(|| view! { "Entrées de lexique" }.into_any())
                value=Box::new(|| {
                    view! { <span class="tabular-figures">{env!("CORPUS_LEXIQUE")}</span> }
                        .into_any()
                })
            />
        </Group>
        <SectionFooter>
            "La Bible ONT est une restitution en cours. Le corpus s'étend à mesure que "
            "les unités sont verrouillées."
        </SectionFooter>
    }
}

/// Les crédits — et ce n'est pas de la politesse.
///
/// ## L'OFL l'exige
///
/// Les six familles de lecture et les deux fontes hébraïques sont sous SIL
/// Open Font License. Elle autorise la redistribution **à condition que la
/// licence parte avec** — `scripts/fontes.sh` copie donc les fichiers de
/// licence dans `public/fontes/`, et son en-tête dit pourquoi SBL Hebrew et
/// Taamey Frank CLM n'y entrent jamais.
///
/// Un fichier posé à côté d'une fonte satisfait la lettre. Le nommer dans
/// l'interface satisfait ce que la lettre protège : **on sait qui a dessiné ce
/// qu'on lit.** L'app le fait, sous « Crédits », et le site ne le faisait nulle
/// part.
///
/// ## Et la traduction porte un nom
///
/// « Gloire Bikouta », jamais « Sha'eliel » : c'est le nom interne au vault, et
/// il n'en sort pas.
#[component]
fn Credits() -> impl IntoView {
    view! {
        <SectionHeader subdued=true>"Crédits"</SectionHeader>
        <Group>
            <Row
                title=Box::new(|| view! { "Traduction" }.into_any())
                value=Box::new(|| view! { "Gloire Bikouta" }.into_any())
            />
            <Row
                title=Box::new(|| view! { "Corps du texte" }.into_any())
                value=Box::new(|| view! { "Literata — OFL" }.into_any())
            />
            <Row
                title=Box::new(|| view! { "Titres" }.into_any())
                value=Box::new(|| view! { "Jost — OFL" }.into_any())
            />
            <Row
                title=Box::new(|| view! { "Hébreu" }.into_any())
                value=Box::new(|| view! { "Ezra SIL — OFL" }.into_any())
            />
        </Group>
    }
}

// ══ « Vous », comme l'app ═══════════════════════════════════════════════════
//
// L'onglet Vous de l'app iOS (`YouTab.swift`), section par section, dans son
// ordre et avec ses mots. Trois écarts, tous arbitrés par l'auteur le
// 10 décembre 2026 :
//
// - **pas de Notifications** : le site n'en envoie pas (§8 quinquies) ;
// - **pas d'Options de partage** : l'image de partage n'a pas de réglages ici ;
// - **l'habillage**, qui n'existe que sur le site, a sa propre section — c'est
//   la seule chose gardée de l'ancienne page.

/// Ce que l'écran Compte contient — **sans** sa page autour.
///
/// Deux hôtes le rendent, et c'est pourquoi il est détaché :
///
/// | | où | pour qui |
/// |---|---|---|
/// | l'adresse `/fr/webapp/account` | `Read` + la feuille ouverte | l'adresse directe, le retour OAuth |
/// | la feuille centrée | [`AccountSheet`] | l'iPad, depuis la barre latérale |
///
/// C'est la forme de l'app : `YouTab` est le même écran dans l'onglet de
/// l'iPhone et dans la feuille de l'iPad (`RootView.swift`). Deux copies
/// finiraient par diverger, et celle qu'on ne regarde pas serait celle de la
/// feuille.
#[component]
pub fn AccountBody() -> impl IntoView {
    let state = Resource::new_blocking(|| (), |_| async { my_account().await });

    view! {
        // `vous-de-l-app` : les rangées de cet onglet sont des réglages, en
        // graisse normale (`ontCarteDeLigne`), là où celles de la Bible
        // sont des titres en `headline`. La feuille fait la différence.
        <div class="account-in-app">
            // `Transition` et non `Suspense` : c'est ce qui empêche la section
            // de sauter quand l'état du compte arrive (PRO-250).
            <Transition fallback=|| {
                view! { <crate::interface::design::Loading rows=3 button=true /> }
            }>
                {move || Suspend::new(async move {
                    let signed_in = state.await.map(|e| e.signed_in).unwrap_or(false);
                    if signed_in {
                        view! { <AccountOpenInApp /> }.into_any()
                    } else {
                        view! { <AccountClosedInApp /> }.into_any()
                    }
                })}
            </Transition>

            <SectionHeader subdued=true>"Lecture"</SectionHeader>
            <Group>
                <Row
                    path=Some(crate::domain::paths::settings(crate::interface::tree::current_tree()))
                    title=Box::new(|| view! { "Réglages de lecture" }.into_any())
                />
                <Row
                    path=Some(crate::domain::paths::highlights(crate::interface::tree::current_tree()))
                    title=Box::new(|| view! { "Surlignages" }.into_any())
                />
            </Group>

            <RegistrySection />
            <AppCorpus />
            <LayoutChoice />
            <AppCredits />
        </div>
    }
}

/// Le compte est-il ouvert en feuille ? Un signal partagé entre la rangée qui
/// l'ouvre — dans la barre latérale — et la feuille qui le montre.
///
/// Un **type** et non un `RwSignal<bool>` nu dans le contexte : Leptos range
/// le contexte par type, et un second booléen fourni ailleurs écraserait
/// celui-ci sans qu'aucune erreur ne le dise.
#[derive(Clone, Copy)]
pub struct AccountOpen(pub RwSignal<bool>);

/// Pose le signal. À appeler une fois, là où la chrome de l'app est montée —
/// au-dessus de la barre latérale **et** de la feuille, pour que les deux le
/// voient.
pub fn provide_account() {
    // **Ouverte dès l'arrivée si l'adresse est la sienne.** La navigation — donc
    // ce contexte — est remontée à chaque page : lire l'adresse ici suffit, sans
    // écouter le routeur. Et le serveur la lit aussi : la feuille sort ouverte
    // du HTML, sans un éclair de la Bible seule avant l'hydratation.
    let path = leptos_router::hooks::use_location()
        .pathname
        .get_untracked();
    // Its screens too — `/account/profile` opens the sheet on « Profil ».
    let by_path =
        crate::domain::paths::account_location(&path, crate::domain::reading::Tree::Webapp)
            .is_some();
    provide_context(AccountOpen(RwSignal::new(by_path)));
}

/// Ouvre la feuille du compte. Rend `false` si personne ne l'a fournie : la
/// rangée laisse alors son lien naviguer, et l'on arrive sur la page.
///
/// ==Un geste qui ne trouve pas sa feuille doit retomber sur l'adresse, pas sur
/// rien.==
pub fn open_account() -> bool {
    match use_context::<AccountOpen>() {
        Some(AccountOpen(open)) => {
            open.set(true);
            true
        }
        None => false,
    }
}

/// Le compte en feuille centrée — l'iPad, `RootView.swift` :
/// `.ontFeuille(presentee: $compteOuvert, titre: "Compte", paliers: .pleine)`.
///
/// Demandé par l'auteur le 10 décembre 2026 : « la même popup que l'iPad
/// plutôt que page fullscreen ». L'app en donne la raison : *un compte se
/// consulte puis se referme, il n'est pas un endroit où l'on reste.*
///
/// ## Le corps n'existe qu'après la première ouverture
///
/// La feuille est montée en permanence — c'est ce qui lui permet d'animer sa
/// fermeture. Si son corps l'était aussi, ses ressources `new_blocking`
/// (l'état du compte, les droits) partiraient au backend **à chaque page
/// rendue par le serveur**, pour un compte que presque personne n'ouvre.
///
/// Monté à la première ouverture, il ne coûte rien avant, et il **reste**
/// après : rouvrir la feuille ne relance pas les requêtes, et la fermeture a
/// encore quelque chose à animer.
///
/// Le serveur rend donc la feuille vide, et le navigateur aussi tant qu'on ne
/// l'a pas ouverte : les deux côtés concordent, pas de désaccord
/// d'hydratation.
#[component]
pub fn AccountSheet() -> impl IntoView {
    use crate::domain::paths::{account, account_location, bible, AccountScreen};
    use crate::domain::reading::Tree;

    let Some(AccountOpen(open)) = use_context::<AccountOpen>() else {
        return ().into_any();
    };
    // Monté d'emblée si la feuille s'ouvre dès l'arrivée : le serveur doit alors
    // rendre le compte, pas une feuille vide qui se remplirait après coup.
    let already_open = RwSignal::new(open.get_untracked());
    Effect::new(move |_| {
        if open.get() {
            already_open.set(true);
        }
    });

    // **The stack: one screen at most above the account**, the depth the app's
    // « Vous » sheet has. `shown` is what is mounted; `leaving` keeps a screen
    // mounted while it slides out, so that popping is a gesture and not a cut.
    let tree = Tree::Webapp;
    let arrived_on = leptos_router::hooks::use_location()
        .pathname
        .get_untracked();
    let shown = RwSignal::new(account_location(&arrived_on, tree).flatten());
    let leaving = RwSignal::new(false);
    let first_render = StoredValue::new(true);
    // Where the keyboard was when a screen was pushed — given back on the way
    // out, or it would fall to the top of the document.
    #[cfg(feature = "hydrate")]
    let trigger = StoredValue::new_local(None::<web_sys::HtmlElement>);

    let show = move |target: Option<AccountScreen>| match target {
        Some(screen) => {
            #[cfg(feature = "hydrate")]
            if shown.get_untracked().is_none() {
                trigger.set_value(
                    web_sys::window()
                        .and_then(|w| w.document())
                        .and_then(|d| d.active_element())
                        .and_then(|e| {
                            leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e).ok()
                        }),
                );
            }
            leaving.set(false);
            shown.set(Some(screen));
        }
        None => {
            if shown.get_untracked().is_some() && !leaving.get_untracked() {
                leaving.set(true);
                // Should `animationend` never come — an animation disabled by
                // a user style sheet —, the screen must not stay on top.
                set_timeout(
                    move || {
                        if leaving.get_untracked() {
                            leaving.set(false);
                            shown.set(None);
                        }
                    },
                    std::time::Duration::from_millis(700),
                );
            }
        }
    };
    let on_location =
        Callback::new(move |path: String| show(account_location(&path, tree).flatten()));
    let on_left = Callback::new(move |_: ()| {
        leaving.set(false);
        shown.set(None);
        #[cfg(feature = "hydrate")]
        if let Some(element) = trigger.get_value() {
            if element.is_connected() {
                let _ = element.focus();
            }
            trigger.set_value(None);
        }
    });
    let root = account(tree);
    let root_for_back = root.clone();
    let on_back = Callback::new(move |_: ()| {
        #[cfg(feature = "hydrate")]
        crate::interface::sheet_history::go_up(&root_for_back, move |path| {
            show(account_location(&path, tree).flatten())
        });
        #[cfg(not(feature = "hydrate"))]
        let _ = &root_for_back;
    });

    // **Closing discards the stack** — a sheet reopens on its root. After the
    // fade, not before: switching to the account while it fades would show it.
    Effect::new(move |previous: Option<bool>| {
        let now = open.get();
        if previous == Some(true) && !now {
            set_timeout(
                move || {
                    if open.try_get_untracked() == Some(false) {
                        leaving.set(false);
                        shown.set(None);
                    }
                },
                std::time::Duration::from_millis(250),
            );
        }
        now
    });

    view! {
        // L'adresse suit la feuille : ouverte d'un geste, l'adresse devient
        // `/account` — elle se partage, se recharge, et rouvre la feuille. Et
        // chaque écran empilé a la sienne, `/account/profile`…
        <crate::interface::design::sheet::Sheet
            open=open
            title="Compte"
            full=true
            url=root
            return_path=bible(tree)
            on_location=on_location
            // **A closure that returns a closure**: the sheet runs the outer
            // one once, to build its card; the inner one is the reactive view,
            // which follows `shown`. Returning the view itself would have read
            // `shown` once — the server would show the screen it arrived on,
            // and no push would ever appear (the bench caught it).
            overlay=move || move || {
                // The screen present on arrival does not slide in: it was
                // already there. Read once, on the first render — the
                // server's and the browser's, which must agree.
                let instant = first_render.get_value();
                first_render.set_value(false);
                shown
                    .get()
                    .map(|screen| {
                        view! {
                            <crate::interface::design::sheet_page::SheetPage
                                title=screen.title()
                                on_back=on_back
                                leaving=leaving
                                on_left=on_left
                                instant=instant
                            >
                                {account_screen(screen)}
                            </crate::interface::design::sheet_page::SheetPage>
                        }
                    })
            }
        >
            <Show when=move || already_open.get()>
                // Beneath a pushed screen the account is still there — and
                // out of reach of the keyboard, or Tab would wander behind.
                <div inert=move || (shown.get().is_some() && !leaving.get()).then_some("")>
                    <AccountBody />
                </div>
            </Show>
        </crate::interface::design::sheet::Sheet>
    }
    .into_any()
}

/// What each pushed screen shows — the edition's full pages, without their
/// page: the bar carries the title.
fn account_screen(screen: crate::domain::paths::AccountScreen) -> AnyView {
    use crate::domain::paths::AccountScreen;
    match screen {
        AccountScreen::Profile => view! { <MyProfile standalone=true /> }.into_any(),
        AccountScreen::Reading => view! {
            <crate::interface::design::SettingsControls preferences=crate::interface::design::provide_preferences() />
        }
        .into_any(),
        AccountScreen::Highlights => view! { <MyVerses standalone=true /> }.into_any(),
    }
}

/// Déconnecté — `AccountSection`, cas `.signedOut` et `.failed`.
#[component]
fn AccountClosedInApp() -> impl IntoView {
    let available_providers: Vec<Provider> = Provider::all()
        .into_iter()
        .filter(|f| crate::interface::public_account::available(*f))
        .collect();

    view! {
        <SectionHeader subdued=true>"Compte"</SectionHeader>
        <Group>
            // Les boutons **dans** la carte, empilés : la forme de l'app, où la
            // section porte une pile de capsules et non une rangée.
            <li class="flex flex-col gap-2 p-3">
                {available_providers
                    .iter()
                    .map(|f| {
                        let f = *f;
                        view! {
                            <a
                                rel="external"
                                href=format!("/fr/compte/aller/{}", f.key())
                                class="pressed hover-lift hover-lift--raised flex items-center justify-center gap-3 rounded-full bg-brand-ink px-6 py-3 text-center text-on-brand-accent no-underline"
                            >
                                <svg
                                    aria-hidden="true"
                                    viewBox="0 0 512 512"
                                    fill="currentColor"
                                    class="size-[1.15em] shrink-0"
                                >
                                    <path d=crate::interface::design::symbols::trace(
                                        &format!("marque-{}", f.key()),
                                        false,
                                    ) />
                                </svg>
                                <span>"Continuer avec " {f.name()}</span>
                            </a>
                        }
                    })
                    .collect_view()}
                <crate::interface::pages::account_passkeys::PasskeySignIn />
            </li>
        </Group>
        <SectionFooter>
            {move || {
                login_error()
                    .map(|message| {
                        view! {
                            <span
                                role="alert"
                                class="mb-2 block rounded-block bg-emphasis/12 px-3 py-2 text-emphasis"
                            >
                                {message}
                            </span>
                        }
                    })
            }}
            "La lecture, les surlignages et les notes fonctionnent entièrement sans compte. "
            "La connexion ne sert qu'à les retrouver sur un autre appareil."
            // **Le serveur local, dit au pied et non en tête.** La connexion
            // ne peut pas y aboutir — l'adresse de retour déclarée chez les
            // fournisseurs est `ontbible.com` (PRO-249). Le message occupait
            // tout le haut de la page ; il en est la note, pas le sujet.
            {cfg!(debug_assertions)
                .then(|| {
                    view! {
                        <span class="mt-2 block">
                            "Sur ce serveur local, la connexion ne peut pas aboutir\u{a0}: "
                            "les fournisseurs renvoient vers "
                            <Link href="https://ontbible.com/fr/webapp/compte">"ontbible.com"</Link>
                            "."
                        </span>
                    }
                })}
        </SectionFooter>
    }
}

/// Connecté — `AccountSection`, cas `.signedIn`.
///
/// La section de synchronisation de l'app n'a pas d'équivalent : le site ne
/// garde rien sur l'appareil qui demanderait d'être poussé, il lit et écrit au
/// serveur directement.
/// **The identity card at the top of the signed-in account** — the app's
/// `EnTeteDuProfil` (`ProfilDuLecteur.swift`), read in the Swift:
///
/// ```text
/// NavigationLink → EditeurDuProfil
/// HStack(spacing: 14) · .padding(.vertical, 4)
/// ├─ Portrait 56 pt
/// └─ VStack(alignment: .leading, spacing: 3)
///    ├─ nomAffiche      headline     theme.ink    (or « Ajouter votre nom », accent)
///    ├─ @nomDUsage      subheadline  theme.accent
///    ├─ HStack(spacing: 5)  caption  .secondary     — only with a session
///    │  ├─ the provider's mark, 14 pt
///    │  └─ session.email, or else the provider's name
///    └─ bio             footnote     .secondary   lineLimit(2)
/// ```
///
/// Measured on the app's « Vous » sheet (2 px per pt): a 96 pt row — 64 of text,
/// 4 of padding and 12 of row inset on each side —, the portrait centred and
/// 20 pt from the card's edge.
///
/// **The address is the session's, not the profile's**: the one the provider
/// gave at sign-in, which tells the reader *which account* they are in. The
/// profile's address is a contact the reader chose to give, and may be empty.
#[component]
fn IdentityCard() -> impl IntoView {
    let profile = Resource::new(|| (), |_| async { crate::api::my_profile().await });
    let account = Resource::new(|| (), |_| async { my_account().await });

    view! {
        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                let Some(p) = profile.await.ok().flatten() else {
                    return ().into_any();
                };
                let state = account.await.ok();
                let provider = state
                    .as_ref()
                    .and_then(|a| a.provider.as_deref())
                    .and_then(Provider::from_key);
                // Une session ouverte par passkey n'a ni fournisseur ni adresse :
                // la carte le dit en clair, plutôt que de laisser la ligne vide.
                let by_passkey = state.as_ref().and_then(|a| a.provider.as_deref()) == Some("passkey");
                let third = state
                    .and_then(|a| a.email)
                    .filter(|e| !e.trim().is_empty())
                    .or_else(|| provider.map(|f| f.name().to_string()))
                    .or_else(|| by_passkey.then(|| "Connecté avec une passkey".to_string()));
                let name = p.display_name();
                let handle = (!p.username.is_empty()).then(|| format!("@{}", p.username));
                let bio = Some(p.bio.trim().to_string()).filter(|b| !b.is_empty());
                let path = crate::domain::paths::profile(crate::interface::tree::current_tree());
                view! {
                    <Group>
                        <li class="identity-card hover-lift ps-5">
                            <A
                                href=path
                                attr:class="pressed--row flex items-center gap-3 text-ink no-underline"
                                attr:aria-description="Modifie votre profil"
                            >
                                <div class="system-font flex min-w-0 flex-1 items-center gap-3.5 py-4 pe-4">
                                    <crate::interface::design::Avatar
                                        profile=p.clone()
                                        size="size-14"
                                        initials_text="text-xl"
                                    />
                                    <div class="flex min-w-0 flex-col gap-[3px]">
                                        {match name {
                                            Some(n) => view! {
                                                <span class="truncate text-[length:var(--ont-ui-headline-size)] leading-[1.375rem] font-semibold text-ink">
                                                    {n}
                                                </span>
                                            }
                                            .into_any(),
                                            None => view! {
                                                <span class="truncate text-[length:var(--ont-ui-headline-size)] leading-[1.375rem] font-semibold text-accent">
                                                    "Ajouter votre nom"
                                                </span>
                                            }
                                            .into_any(),
                                        }}
                                        {handle
                                            .map(|h| view! {
                                                <span class="truncate text-[length:var(--ont-ui-subheadline-size)] leading-[1.25rem] text-accent">
                                                    {h}
                                                </span>
                                            })}
                                        {(provider.is_some() || third.is_some())
                                            .then(|| view! {
                                                <span class="label-ink-half flex min-w-0 items-center gap-[5px] text-[length:var(--ont-ui-caption-size)] leading-[1rem]">
                                                    {provider
                                                        .map(|f| view! {
                                                            <svg
                                                                role="img"
                                                                aria-label=format!("Connecté avec {}", f.name())
                                                                viewBox="0 0 512 512"
                                                                fill="currentColor"
                                                                class="size-[0.875rem] shrink-0"
                                                            >
                                                                <path d=crate::interface::design::symbols::trace(
                                                                    &format!("marque-{}", f.key()),
                                                                    false,
                                                                ) />
                                                            </svg>
                                                        })}
                                                    {third.map(|t| view! { <span class="truncate">{t}</span> })}
                                                </span>
                                            })}
                                        {bio
                                            .map(|b| view! {
                                                <span class="label-ink-half line-clamp-2 text-[length:var(--ont-ui-footnote-size)] leading-[1.125rem]">
                                                    {b}
                                                </span>
                                            })}
                                    </div>
                                </div>
                                <crate::interface::design::Chevron />
                            </A>
                        </li>
                    </Group>
                }
                .into_any()
            })}
        </Suspense>
    }
}

#[component]
fn AccountOpenInApp() -> impl IntoView {
    view! {
        // **The identity card first**, where the app puts it: the top of the
        // tab. It replaces the « Profil » row — it *is* the way to the profile.
        <IdentityCard />
        <AdministrationSection />
        <crate::interface::pages::account_passkeys::PasskeysSection />
        <SectionHeader subdued=true>"Compte"</SectionHeader>

        <Group>
            // `<a>` et non `<A>` : `sign_out` est une route du serveur, qui pose
            // un cookie. Le routeur la chercherait parmi les pages.
            <li class="hover-lift ps-4">
                <a
                    rel="external"
                    href="/fr/compte/partir"
                    class="pressed--row hairline flex items-center border-b border-hairline/50 py-2.5 pe-4 text-ink no-underline"
                >
                    "Se déconnecter"
                </a>
            </li>
            <li class="hover-lift ps-4">
                <A
                    href="/fr/privacy"
                    attr:class="pressed--row hairline flex items-center py-2.5 pe-4 text-[var(--ont-danger)] no-underline"
                >
                    "Supprimer mon compte"
                </A>
            </li>
        </Group>
        <SectionFooter>
            "La suppression efface la copie sur le serveur. Vos annotations restent "
            "sur cet appareil."
        </SectionFooter>
    }
}

/// « Administration » — **seulement** pour un compte qui porte le droit
/// `administration`. Demandé par l'auteur le 10 décembre 2026, juste au-dessus
/// de « Compte », à l'identique dans l'app.
///
/// Un **nom** et non « Administrer », qu'avait demandé l'auteur : arbitrage de
/// la session iOS, parce que tous les en-têtes de section de l'app sont des
/// noms — « Lecture », « Compte », « Crédits ». Un verbe y serait le seul.
///
/// Pour tous les autres comptes, rien : ni section vide, ni titre, ni marge.
/// Une entrée qu'on ne peut pas ouvrir ne s'annonce pas.
///
/// `new_blocking` : la réponse arrive avec le premier octet, donc la section
/// est là dès le rendu du serveur au lieu de pousser la carte « Compte » vers
/// le bas une fois la page affichée.
#[component]
fn AdministrationSection() -> impl IntoView {
    let open = Resource::new_blocking(|| (), |_| async { crate::api::can_administer().await });

    view! {
        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                open
                    .await
                    .unwrap_or(false)
                    .then(|| {
                        view! {
                            <SectionHeader subdued=true>"Administration"</SectionHeader>
                            <Group>
                                <Row
                                    path=Some(crate::domain::paths::administration())
                                    title=Box::new(|| view! { "Registre des droits" }.into_any())
                                    subtitle=Box::new(|| {
                                        view! { "Qui porte quel droit" }.into_any()
                                    })
                                />
                            </Group>
                        }
                    })
            })}
        </Suspense>
    }
}

/// Les chiffres du corpus — les trois lignes de l'app, dans ses mots.
#[component]
fn AppCorpus() -> impl IntoView {
    view! {
        <Group>
            <Row
                title=Box::new(|| view! { "Slots rédigés" }.into_any())
                value=Box::new(|| {
                    view! {
                        <span class="tabular-figures whitespace-nowrap">
                            {env!("CORPUS_LIVRES_ECRITS")} " / " {env!("CORPUS_LIVRES")}
                        </span>
                    }
                        .into_any()
                })
            />
            <Row
                title=Box::new(|| view! { "Versets" }.into_any())
                value=Box::new(|| {
                    view! { <span class="tabular-figures">{env!("CORPUS_VERSETS")}</span> }
                        .into_any()
                })
            />
            <Row
                title=Box::new(|| view! { "Entrées de lexique" }.into_any())
                value=Box::new(|| {
                    view! { <span class="tabular-figures">{env!("CORPUS_LEXIQUE")}</span> }
                        .into_any()
                })
            />
        </Group>
        <SectionFooter>
            "La Bible ONT est une restitution en cours. Le corpus s'étend à mesure que "
            "les unités sont verrouillées."
        </SectionFooter>
    }
}

/// Les crédits de l'app, et la fonte du corps qu'elle oublie.
///
/// L'app écrit « Titres — Frank Ruhl Libre » : ses titres sont en Jost depuis
/// août (`ONTFonts.display`). On écrit ce qui est vrai, et l'écart est signalé
/// à la session iOS. Literata reste nommée : la licence OFL veut que la
/// licence parte avec la fonte, et la nommer satisfait ce que la lettre protège.
#[component]
fn AppCredits() -> impl IntoView {
    view! {
        <SectionHeader subdued=true>"Crédits"</SectionHeader>
        <Group>
            <Row
                title=Box::new(|| view! { "Traduction" }.into_any())
                value=Box::new(|| view! { "Gloire Bikouta" }.into_any())
            />
            <Row
                title=Box::new(|| view! { "Hébreu" }.into_any())
                value=Box::new(|| {
                    view! {
                        "Ezra SIL, Cardo, Frank Ruhl Libre, David Libre, Libertinus Serif, "
                        "Bellefair, Noto Sans Hebrew, Arimo, Alef — SIL Open Font License"
                    }
                        .into_any()
                })
            />
            <Row
                title=Box::new(|| view! { "Titres" }.into_any())
                value=Box::new(|| view! { "Jost — OFL" }.into_any())
            />
            <Row
                title=Box::new(|| view! { "Corps du texte" }.into_any())
                value=Box::new(|| view! { "Literata — OFL" }.into_any())
            />
        </Group>
    }
}

/// `/fr/<arbre>/compte/surlignages` — le `NavigationLink` « Surlignages ».
#[component]
pub fn Highlights() -> impl IntoView {
    // **Sous la webapp, l'adresse n'a pas de page** : elle ouvre la feuille du
    // compte sur cet écran, par-dessus la Bible — comme `/account`. Les deux
    // arbres gardent la même route vers la même vue ; c'est la vue qui se
    // départage, et `both_trees_carry_the_same_routes` le tient.
    if !crate::interface::tree::under_edition() {
        return view! { <super::read::Read /> }.into_any();
    }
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
}

/// `/fr/<arbre>/compte/profil` — l'en-tête du profil, et son écran.
#[component]
pub fn Profile() -> impl IntoView {
    // **Sous la webapp, l'adresse n'a pas de page** : elle ouvre la feuille du
    // compte sur cet écran, par-dessus la Bible — comme `/account`. Les deux
    // arbres gardent la même route vers la même vue ; c'est la vue qui se
    // départage, et `both_trees_carry_the_same_routes` le tient.
    if !crate::interface::tree::under_edition() {
        return view! { <super::read::Read /> }.into_any();
    }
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
}
