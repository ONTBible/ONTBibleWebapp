// **La limite de récursion, ici aussi.**
//
// `recursion_limit` est un attribut **de crate**, et ce paquet en produit
// deux : la bibliothèque et ce binaire. Posée sur `lib.rs` le 10 décembre
// 2026, elle n'a jamais traversé jusqu'ici — et c'est le binaire qui a
// débordé dès que la vue a grandi.
//
// ==Un attribut de crate ne franchit pas une frontière de crate, et deux
// cibles d'un même paquet en sont deux.== L'erreur nomme pourtant le paquet,
// `ontbible`, ce qui laisse croire qu'un seul endroit suffit.
//
// La même valeur des deux côtés, pour qu'on n'ait jamais à se demander
// laquelle a mordu.
#![recursion_limit = "1024"]

//! La racine de composition — le seul endroit qui assemble les couches.
//!
//! C'est ici, et nulle part ailleurs, qu'on décide quelle réalisation concrète
//! répond à quel port. Une page ne choisit jamais son horloge : elle reçoit
//! celle que cette fonction a fournie. C'est ce qui permet d'en substituer une
//! autre — figée, décalée — sans toucher à une ligne d'affichage.

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use std::sync::Arc;

    use axum::Router;
    use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use ontbible::application::ports::{Clock, Corpus, Lexicon, Pool, Search};
    use ontbible::infrastructure::clock::SystemClock;
    use ontbible::infrastructure::corpus::{ShelvedCorpus, ShelvedLexicon};
    use ontbible::infrastructure::pool::EmbeddedPool;
    use ontbible::interface::app::{shell, App};

    // Le vivier est analysé une fois, au démarrage. Le refaire à chaque
    // requête coûterait 58 Ko de JSON pour un résultat identique.
    //
    // Et l'échec est fatal, délibérément : un site qui démarre sans vivier
    // servirait une page d'accueil muette, et on l'apprendrait par un lecteur.
    let pool: Arc<dyn Pool> = Arc::new(
        EmbeddedPool::load()
            .expect("daily.json illisible — le vivier est embarqué à la compilation"),
    );
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);

    // Le corpus et le lexique, mêmes règles : leurs **noms** sont embarqués, et
    // l'échec est fatal. Leur **texte** se lit à la demande sur l'étagère — S3 en
    // production, un dossier ailleurs — et rien n'en est lu au démarrage.
    let shelves = ontbible::infrastructure::shelves::open()
        .unwrap_or_else(|reason| panic!("l'étagère du texte ne s'ouvre pas : {reason}"));
    let corpus: Arc<dyn Corpus> =
        Arc::new(ShelvedCorpus::load(shelves.clone()).expect("les noms du corpus sont embarqués"));
    let lexicon: Arc<dyn Lexicon> = Arc::new(
        ShelvedLexicon::load(shelves.clone()).expect("les noms du lexique sont embarqués"),
    );
    let search: Arc<dyn Search> = Arc::new(
        ontbible::infrastructure::search::ShelvedSearch::load(shelves)
            .expect("le nom de l'index est embarqué"),
    );

    // Les redirections du lexique — **déduites du glossaire**, jamais écrites.
    //
    // Bâties une fois au démarrage : la table ne dépend que du glossaire, qui est
    // embarqué à la compilation. La recalculer par requête serait un parcours de
    // cent cinquante-huit lemmes pour un résultat invariant.
    //
    // Elle est **vide aujourd'hui**, et c'est voulu — voir
    // `lexicon_redirects`. Elle s'allumera d'elle-même quand le pipeline
    // portera les demi-anneaux jusqu'à la branche que la CI clone.
    //
    // Et **écrites aussi**, depuis la réforme de la graphie : `ḥesed` ne redonne
    // `chesed` par aucun calcul. La table vient du vault par `dist/` ; une paire
    // fautive est écartée ici et refusée par les épreuves, qui bloquent le
    // déploiement.
    let lemmas: Vec<String> = lexicon.entries().iter().map(|e| e.lemma.clone()).collect();
    let renames = ontbible::infrastructure::corpus::spelling_renames().unwrap_or_else(|reason| {
        eprintln!("  {reason} — aucun renommage écrit n'est appliqué");
        Vec::new()
    });
    for problem in ontbible::domain::corpus::rename_problems(&lemmas, &renames) {
        eprintln!("  renommage écarté : {problem:?}");
    }
    let redirects: Arc<std::collections::HashMap<String, String>> = Arc::new(
        ontbible::domain::corpus::lexicon_redirects(&lemmas, &renames)
            .into_iter()
            .collect(),
    );
    println!("  {} redirection(s) de lexique", redirects.len());

    // Le compte, joint chez le backend de l'app.
    //
    // La racine se lit dans l'environnement plutôt qu'en dur : c'est
    // aujourd'hui l'adresse `execute-api`, ce sera `api.ontbible.com` le jour où
    // elle servira — et un identifiant `execute-api` change si l'API est
    // recréée. À défaut, celle qui répond aujourd'hui, pour qu'un lancement
    // local sans variable ne soit pas muet.
    let accounts: Arc<dyn ontbible::application::ports::Accounts> =
        Arc::new(ontbible::infrastructure::accounts::BackendAccounts::new(
            std::env::var("ONT_API").unwrap_or_else(|_| {
                "https://j451hq8d3k.execute-api.eu-west-3.amazonaws.com".to_string()
            }),
        ));

    // Les passkeys passent par le même backend que les connexions.
    let passkeys: Arc<dyn ontbible::application::ports::Passkeys> =
        Arc::new(ontbible::infrastructure::accounts::BackendAccounts::new(
            std::env::var("ONT_API").unwrap_or_else(|_| {
                "https://j451hq8d3k.execute-api.eu-west-3.amazonaws.com".to_string()
            }),
        ));

    let synchronisation: Arc<dyn ontbible::application::ports::Syncing> =
        Arc::new(ontbible::infrastructure::accounts::BackendSync::new(
            std::env::var("ONT_API").unwrap_or_else(|_| {
                "https://j451hq8d3k.execute-api.eu-west-3.amazonaws.com".to_string()
            }),
        ));

    // L'administration. Son propre adaptateur plutôt qu'une méthode de plus
    // sur `BackendSync` : « sync » ne nomme pas le registre des droits, et
    // un port taillé au besoin d'un seul cas d'usage est la règle de
    // `ports.rs`.
    let administration: Arc<dyn ontbible::application::ports::Administration> = Arc::new(
        ontbible::infrastructure::accounts::BackendAdministration::new(
            std::env::var("ONT_API").unwrap_or_else(|_| {
                "https://j451hq8d3k.execute-api.eu-west-3.amazonaws.com".to_string()
            }),
        ),
    );

    let conf = get_configuration(None).unwrap();
    let addr = conf.leptos_options.site_addr;
    let leptos_options = conf.leptos_options;
    let routes = generate_route_list(App);

    // Les dépendances entrent par le contexte, à chaque requête. Le même clos
    // sert au rendu des pages et aux fonctions serveur — `leptos_routes_with_context`
    // enregistre les deux, donc il n'existe qu'un seul point d'injection.
    let dependencies = {
        let accounts_for_pages = accounts.clone();
        let sync_for_pages = synchronisation.clone();
        let admin_for_pages = administration.clone();
        let passkeys_for_pages = passkeys.clone();
        let pool = pool.clone();
        let clock = clock.clone();
        let corpus = corpus.clone();
        let lexicon = lexicon.clone();
        let search = search.clone();
        move || {
            provide_context(pool.clone());
            provide_context(clock.clone());
            provide_context(corpus.clone());
            provide_context(lexicon.clone());
            provide_context(search.clone());
            provide_context(accounts_for_pages.clone());
            provide_context(sync_for_pages.clone());
            provide_context(admin_for_pages.clone());
            provide_context(passkeys_for_pages.clone());
        }
    };

    // Le plan de site, composé depuis la liste des pages plutôt qu'écrit à la
    // main : un fichier statique se périme au premier ajout de route, et
    // personne ne s'en aperçoit avant de constater qu'une page n'est pas
    // indexée.
    let plan = {
        use ontbible::domain::paths;
        use ontbible::domain::reading::Tree;
        use ontbible::interface::head::{tree_pages, PAGES};

        // Les pages hors arbre, puis celles de **l'arbre canonique seul**. Les
        // deux arbres servent le même texte : les déclarer tous deux ferait du
        // contenu dupliqué, et les moteurs trancheraient eux-mêmes laquelle
        // montrer. Le `rel="canonical"` de chaque page dit déjà laquelle fait
        // foi ; le plan du site le répète au lieu de le contredire.
        let mut paths: Vec<String> = PAGES.iter().map(|c| c.to_string()).collect();
        paths.extend(tree_pages(Tree::CANONICAL));

        // Le corpus et le lexique s'ajoutent **calculés**, jamais écrits à la
        // main. Un plan de site figé se périme au premier livre traduit, et
        // personne ne s'en aperçoit : les pages existent, elles répondent, et
        // elles ne sont simplement jamais indexées.
        //
        // Les livres non écrits n'y sont pas : leur page dit « pas encore là »
        // et porte un `noindex`. Demander à un moteur de venir la chercher pour
        // qu'elle lui demande de repartir n'a pas de sens.
        for collection in corpus.table_of_contents() {
            for entry in collection.written_books() {
                paths.push(paths::book(Tree::CANONICAL, &entry.id));
                if let Some(found_book) = corpus.book(&entry.id) {
                    for unit in found_book.units() {
                        paths.push(paths::unit(Tree::CANONICAL, &entry.id, &unit.id));
                    }
                }
            }
        }
        for entry in lexicon.entries() {
            paths.push(paths::entry(Tree::CANONICAL, &entry.lemma));
        }

        // Every page once per **published** language (`Lang::published`): a
        // language enters the plan the day its interface is translated, not
        // before — its pages answer meanwhile, under `noindex`.
        use ontbible::domain::lang::{localize, Lang};
        let paths: Vec<String> = Lang::ALL
            .into_iter()
            .filter(|lang| lang.published())
            .flat_map(|lang| paths.iter().map(move |path| localize(path, lang)))
            .collect();
        let entries: String = paths
            .iter()
            // Each address on its host (`domain::hosts`), like the canonical.
            // Both hosts sit under the one domain property of the Search
            // Console, which accepts a sitemap that names its subdomains.
            .map(|path| {
                format!(
                    "<url><loc>{}</loc></url>",
                    ontbible::domain::hosts::absolute(path)
                )
            })
            .collect();
        log!("plan de site : {} adresses", paths.len());
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">{entries}</urlset>"#
        )
    };

    let app = Router::new()
        // L'autorisation donnée à l'app iOS d'ouvrir les liens du domaine.
        //
        // Posée **avant** tout le reste, et sur le chemin exact : Apple ne
        // tolère aucune redirection ici, et le fichier doit sortir en
        // `application/json`. Voir `interface::association` — les trois pièges
        // y sont écrits, ils sont tous silencieux.
        .route(
            "/.well-known/apple-app-site-association",
            axum::routing::get(|| async {
                (
                    [(axum::http::header::CONTENT_TYPE, "application/json")],
                    ontbible::interface::association::body(),
                )
            }),
        )
        // L'autorisation donnée à l'app **Android** d'ouvrir les liens du
        // domaine. Mêmes contraintes que celle d'Apple, en plus sévère : depuis
        // Android 12, un lien non vérifié ne propose plus de sélecteur, il part
        // droit au navigateur — et rien ne dit pourquoi.
        .route(
            "/.well-known/assetlinks.json",
            axum::routing::get(|| async {
                (
                    [(axum::http::header::CONTENT_TYPE, "application/json")],
                    ontbible::interface::association::assetlinks(),
                )
            }),
        )
        // Le manifeste d'application web — ce qui rend le site installable sur
        // Android, avec son nom, son icône et sa couleur.
        //
        // Servi par une **route** et non depuis `public/`, comme le fichier
        // d'association : le paquet Lambda ne porte que le binaire et
        // `hash.txt`, donc rien de `public/` n'y est joignable. Seuls `/pkg/`,
        // `/images/`, `/fontes/` et `robots.txt` partent vers le seau.
        //
        // Le fichier reste la source — `include_str!` le lit à la compilation.
        // L'écrire en Rust ferait deux endroits à tenir d'accord.
        .route(
            "/manifest.webmanifest",
            axum::routing::get(|| async {
                (
                    [(
                        axum::http::header::CONTENT_TYPE,
                        "application/manifest+json",
                    )],
                    include_str!("../public/manifest.webmanifest"),
                )
            }),
        )
        // La carte du site pour un agent qui le lit.
        //
        // Elle existe pour la raison qu'expose le §I de « Le pourquoi » : une
        // machine entraînée sur l'écrit du monde retombe par défaut dans le
        // cadre grec, et juge alors la restitution fautive. C'est arrivé — le
        // même modèle a changé d'avis quand on lui a demandé de relire depuis
        // l'ontologie hébraïque, sans que rien du site ait bougé.
        //
        // Le site ne pouvait pas le lui dire : le cadre est *dans* une page,
        // qu'il faut avoir trouvée. Ce fichier le pose à la racine, avant toute
        // lecture — c'est la même leçon, portée par l'infrastructure au lieu de
        // la prose.
        //
        // `text/plain` et non `text/markdown` : c'est ce que sert le standard,
        // et c'est ce qu'un outil qui ne le connaît pas sait encore afficher.
        .route(
            "/llms.txt",
            axum::routing::get(|| async {
                (
                    [(
                        axum::http::header::CONTENT_TYPE,
                        "text/plain; charset=utf-8",
                    )],
                    include_str!("../public/llms.txt"),
                )
            }),
        )
        // Le compte du lecteur — trois routes qui ne rendent aucune page.
        //
        // Elles posent des cookies et redirigent, donc elles vivent ici et non
        // dans le routeur de Leptos : une fonction serveur ne peut pas écrire
        // d'en-tête `Set-Cookie` sur une réponse qu'elle ne compose pas.
        //
        // Le `State` leur est donné à part, puis effacé par `with_state` : le
        // reste du routeur attend `LeptosOptions`, et mélanger les deux ferait
        // un état composite dont chaque route n'utiliserait qu'une moitié.
        .merge(
            axum::Router::new()
                .route(
                    "/fr/compte/aller/{provider}",
                    axum::routing::get(ontbible::interface::account::start),
                )
                .route(
                    "/fr/compte/retour",
                    axum::routing::get(ontbible::interface::account::callback),
                )
                .route(
                    "/fr/compte/partir",
                    axum::routing::get(ontbible::interface::account::sign_out),
                )
                .with_state(accounts.clone()),
        )
        // La connexion par passkey : elle pose la session, donc une route.
        .merge(
            axum::Router::new()
                .route(
                    "/fr/compte/passkey",
                    axum::routing::post(ontbible::interface::account::passkey_sign_in),
                )
                .with_state(passkeys.clone()),
        )
        // La clé IndexNow — ce qui prouve à Bing que nous tenons ce domaine.
        //
        // IndexNow est le seul chemin qui **n'exige aucun compte** : on pose une
        // clé à la racine, on POSTe la liste des adresses, et Bing, Yandex,
        // Naver et Seznam se la partagent. C'est ce qui débloque la recherche de
        // ChatGPT, qui lit l'index de Bing.
        //
        // Google, lui, **refuse le protocole** depuis 2021 et n'a pas changé
        // d'avis. Son index — donc Gemini — passe obligatoirement par la Search
        // Console, qui demande le compte de Gloire. Voir le §8 septies.
        //
        // **Ce n'est pas un secret**, et il ne faut pas la traiter comme tel :
        // sa publication *est* sa fonction. Elle ne donne aucun droit sur le
        // site ; elle atteste seulement que celui qui soumet des adresses est
        // celui qui sert le domaine.
        //
        // Le corps est la clé **nue** — pas de saut de ligne final, pas
        // d'espace. Bing compare l'octet, et un `\n` de trop rend 403 sans
        // dire lequel des deux fichiers il n'a pas aimé.
        .route(
            "/7162566e429a0cd82fba80f161e32026.txt",
            axum::routing::get(|| async {
                (
                    [(
                        axum::http::header::CONTENT_TYPE,
                        "text/plain; charset=utf-8",
                    )],
                    include_str!("../public/7162566e429a0cd82fba80f161e32026.txt"),
                )
            }),
        )
        .route(
            "/sitemap.xml",
            axum::routing::get(|| async move {
                (
                    [(axum::http::header::CONTENT_TYPE, "application/xml")],
                    plan,
                )
            }),
        )
        // La racine renvoie vers la langue. Une **redirection temporaire** et
        // non permanente : un 301 est mis en cache par le navigateur pour
        // toujours, et le jour où « / » devra choisir la langue du lecteur, on
        // ne pourrait plus reprendre la main sur les visiteurs déjà venus.
        .route(
            "/",
            axum::routing::get(|| async { axum::response::Redirect::temporary("/fr") }),
        )
        .leptos_routes_with_context(&leptos_options, routes, dependencies, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        // Les anciennes adresses du lexique.
        //
        // **Posée après les routes**, et c'est tout le sujet : une `layer`
        // d'Axum n'enveloppe que ce qui est déclaré **avant** elle. Placée
        // plus haut — le réflexe, puisqu'elle doit agir « avant » Leptos —
        // elle ne voyait aucune route du routeur, et les 114 redirections
        // engendrées rendaient toutes 404.
        //
        // « Avant » décrit l'ordre d'exécution d'une requête, « après »
        // l'ordre d'écriture des routes. Les deux mots disent la même
        // chose et se contredisent à la lecture.
        //
        // Une couche et non une route : une route `/fr/lexique/{lemme}` capterait
        // *toutes* les fiches, et il faudrait lui faire rendre la main pour
        // celles qui existent. Une couche regarde, agit quand elle reconnaît, et
        // passe la requête sinon — c'est exactement ce qu'on demande.
        //
        // La comparaison se fait sur le chemin **décodé**. `ʾ` est U+02BE et
        // s'écrit `%CA%BE` dans une adresse : les deux formes arrivent, et une
        // table qui compare la chaîne brute échoue sur celle qui est encodée.
        // C'est la famille du `+` et du `/` de PKCE, un cran plus bas — deux
        // représentations d'une même chaîne, dont une seule est celle qu'on a en
        // tête en écrivant la comparaison.
        .layer(axum::middleware::from_fn({
            let redirects = redirects.clone();
            move |query: axum::extract::Request, next: axum::middleware::Next| {
                let redirects = redirects.clone();
                async move {
                    let path = query.uri().path();

                    // **The app's own host.** `app.ontbible.com` opens on the
                    // Bible, as the app opens on its first tab. Temporary
                    // (307): the webapp's paths are about to lose their
                    // `/webapp` segment on this host, and a browser must not
                    // learn today's target for good.
                    let host = query
                        .headers()
                        .get(APP_HOST_HEADER)
                        .and_then(|value| value.to_str().ok());
                    if let Some(target) = app_host_entry(host, path) {
                        return axum::response::IntoResponse::into_response(
                            axum::response::Redirect::temporary(&target),
                        );
                    }

                    // **L'ancienne adresse de la liseuse.**
                    //
                    // Elle a déménagé de `/fr/lire` à `/fr/webapp` le
                    // 29 septembre 2026. Tout ce qui pointe l'ancienne doit
                    // continuer d'arriver — et ce n'est pas une politesse :
                    // `/fr/lire/{livre}/{unité}?v=1-3` est **la route des
                    // liens partagés depuis l'app** (§4), la raison d'être de
                    // toute cette page. Un lien envoyé hier dans une
                    // conversation doit ouvrir le passage, pas un 404.
                    //
                    // **Permanente, contrairement à la racine** : la cible
                    // est définitive, et l'on *veut* que le navigateur et les
                    // moteurs l'apprennent — un renvoi temporaire laisserait
                    // les index pointer l'ancienne adresse indéfiniment.
                    //
                    // `Redirect::permanent` rend un **308**, pas un 301, et
                    // la différence compte ici : un 301 autorise le client à
                    // retomber en `GET`, le 308 **préserve la méthode**. Sur
                    // une page ça ne change rien ; sur les fonctions serveur
                    // de `/api/`, qui sont des `POST`, un 301 transformerait
                    // l'appel en `GET` et rendrait une erreur qui ne
                    // nommerait pas sa cause.
                    //
                    // La requête garde sa **chaîne de requête** : `?v=1-3`
                    // désigne les versets, et la perdre rendrait le passage
                    // entier là où le lien désignait trois lignes.
                    // ## Les anciennes adresses, et il y en a trois âges
                    //
                    // `/fr/lire/*` est la forme d'origine, celle des liens
                    // partagés depuis l'app avant le 30 septembre. `/fr/webapp/*`
                    // sans `bible` est celle d'un seul jour — le 30 —, mais elle
                    // a circulé. Et les cinq onglets vivaient à la racine.
                    //
                    // ==Une adresse qu'on a servie une heure doit être renvoyée
                    // pour toujours.== On ne sait pas qui l'a copiée.
                    //
                    // Toutes vers l'arbre **canonique** : c'est l'adresse
                    // officielle du texte, et un lien reçu doit mener à la forme
                    // qui s'indexe. La préférence du lecteur corrigera ensuite,
                    // à l'arrivée.
                    // Une ancienne adresse de fiche peut aussi viser un lemme
                    // renommé : on suit les deux renvois **en un seul saut**,
                    // `/fr/webapp/lexicon/naḥor` droit sur la fiche vivante.
                    let legacy = legacy_path(path);
                    let candidate = legacy.as_deref().unwrap_or(path);
                    let renamed = lexicon_rename(candidate, &redirects);
                    let local = renamed.or(legacy);

                    // **Each page on its host** — the showcase on
                    // `ontbible.com`, the webapp on `app.ontbible.com`
                    // (23 December 2026). Taken after the legacy forms, so an
                    // old link crosses over in the same single hop:
                    // `ontbible.com/fr/lire/…?v=1-3` straight to
                    // `app.ontbible.com/fr/bible/…?v=1-3`. Without the edge's
                    // header — the local server, the CI — nothing crosses.
                    let destination = local.as_deref().unwrap_or(path);
                    if let Some(target) = cross_host(host, destination) {
                        let target = with_query_string(target, query.uri().query());
                        return axum::response::IntoResponse::into_response(
                            axum::response::Redirect::permanent(&target),
                        );
                    }
                    if let Some(target) = local {
                        let target = with_query_string(target, query.uri().query());
                        return axum::response::IntoResponse::into_response(
                            axum::response::Redirect::permanent(&target),
                        );
                    }
                    next.run(query).await
                }
            }
        }))
        // Le HTML n'est pas gardé, et il le **dit**.
        //
        // En pratique il ne l'était déjà pas : CloudFront ne le retient pas, et
        // sans `last-modified` un navigateur n'a aucune base pour le retenir non
        // plus. Mais ce silence tenait par accident. Or le déploiement efface
        // les anciens fichiers empreintés — un navigateur qui garderait le HTML
        // réclamerait un WASM supprimé, et la page arriverait morte.
        //
        // `no-cache` et non `no-store` : le premier autorise le retour arrière
        // et la mise en cache mémoire, il exige seulement de revalider avant de
        // réafficher. Le second interdirait jusqu'au bouton « précédent ».
        //
        // Posé ici et non dans CloudFront : c'est l'origine qui sait que la page
        // porte le verset du jour, lequel change à minuit. Une politique de CDN
        // l'imposerait aussi à `/pkg/`, qui veut exactement l'inverse.
        .layer(axum::middleware::map_response(no_cache))
        .with_state(leptos_options);

    // ── Le même binaire des deux côtés ────────────────────────────────────
    //
    // Sur Lambda il n'y a pas de port à ouvrir : le runtime pousse les
    // requêtes par une boucle d'événements, et `lambda_http` traduit chacune en
    // `http::Request` que le routeur axum comprend sans rien savoir de tout ça.
    //
    // La bascule se lit dans l'environnement plutôt que dans un drapeau de
    // compilation : deux binaires divergeraient, et c'est toujours celui qu'on
    // n'essaie pas en local qui casse. C'est le choix du backend de l'app, et
    // pour la même raison.
    if std::env::var("AWS_LAMBDA_FUNCTION_NAME").is_ok() {
        log!("ontbible sur Lambda");
        lambda_http::run(app)
            .await
            .expect("le runtime Lambda s'est arrêté");
    } else {
        log!("ontbible écoute sur http://{addr}");
        let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
        axum::serve(listener, app.into_make_service())
            .await
            .unwrap();
    }
}

/// Où mener une requête dont l'arbre diverge de la préférence du lecteur.
///
/// Rend `None` quand tout est en place — le cas courant.
///
/// ## Pourquoi le serveur, et pas le navigateur
///
/// Le script de l'en-tête sait déjà tout : il lit la préférence et la largeur
/// de l'écran avant la première peinture. Il peut donc corriger l'adresse — mais
/// seulement l'**adresse** : `history.replaceState` ne re-rend rien, et le
/// document servi reste celui de l'arbre demandé.
///
/// Mesuré au banc le 1er octobre 2026, dans un cadre de 390 px :
///
/// ```text
/// url après chargement : /fr/webapp/bible     ← corrigée
/// barre latérale       : absente              ← pas re-rendue
/// en-tête du site      : présent              ← celui de la liseuse
/// ```
///
/// ==Une adresse corrigée sans que le rendu suive est le mensonge qu'on
/// voulait éviter, dans l'autre sens.== Le serveur, lui, tranche avant de
/// composer : un seul chrome, et il correspond.
/// **La chaîne de requête repart avec le renvoi — et rien de plus.**
///
/// `?v=1-3` désigne des versets : la perdre rendrait le passage entier là où
/// le lien désignait trois lignes. C'est la raison d'être de cette fonction,
/// et elle était déjà tenue.
///
/// ## Pourquoi elle existe quand même, et c'est encore la même famille
///
/// Le code d'avant écrivait `None => cible`, donc il *visait* juste. Il ratait
/// un troisième cas qu'aucun serveur local ne produit : **`Some("")`**.
///
/// En production, la requête traverse API Gateway, et la Lambda reconstruit
/// son URI depuis l'événement. Une requête sans `?` arrive alors avec une
/// chaîne de requête **vide mais présente**, là où un `cargo leptos watch`
/// rend `None`. Le `format!` posait donc un point d'interrogation seul :
///
/// ```text
/// /fr/lire   308  location: /fr/liseuse/bible?
/// ```
///
/// ==Un cas que l'environnement de développement ne peut pas produire est un
/// cas qu'aucune épreuve locale ne couvre, et qu'aucun œil ne cherche.== C'est
/// le §7 bis pris par les en-têtes au lieu des empreintes : ce qui est servi
/// n'est pas ce qui est compilé.
///
/// ## Pourquoi le corriger ici, et non desserrer la garde
///
/// `…/bible?` est licite, et un navigateur l'ouvre. Mais c'est la cible de
/// **tous les liens partagés depuis l'app** depuis août : elle entre dans une
/// barre d'adresse, dans un signet, dans la canonicalisation d'un moteur — où
/// `…/bible?` et `…/bible` sont deux adresses pour un seul texte. Le site
/// porte un `canonical` pour éviter ce doublon ; il n'a pas à le fabriquer
/// lui-même dans un `location`.
///
/// Et la garde de `deployer.yml` est la **seule** chose qui l'a vu. Elle
/// accepte déjà deux formes d'écriture, relative et absolue : elle n'est pas
/// dogmatique, elle refusait une forme que nous ne voulons pas émettre.
/// Desserrer le seul témoin pour taire ce qu'il a trouvé, c'est le contrôle
/// qui ne peut plus rougir.
fn with_query_string(target: String, query: Option<&str>) -> String {
    match query.filter(|q| !q.is_empty()) {
        Some(q) => format!("{target}?{q}"),
        None => target,
    }
}

/// Où mène une adresse d'avant les deux arbres, s'il y en a une.
///
/// Rend `None` quand le chemin est déjà à sa place — le cas courant, et celui
/// qui doit coûter le moins.
///
/// ## Trois âges d'adresses, et aucun ne se périme
///
/// ```text
/// /fr/lire/{livre}/{unité}      la forme d'origine, dans le fichier
///                               d'association d'iOS
/// /fr/webapp/{livre}/{unité}    la forme du 30 septembre, sans `bible`
/// /fr/qahal, /fr/lexique, …     les cinq onglets, quand ils vivaient
///                               à la racine
/// ```
///
/// Toutes mènent à l'arbre **canonique**. Un lien reçu doit ouvrir la forme qui
/// s'indexe ; ce que le lecteur préfère se règle à l'arrivée, pas dans le lien
/// qu'on lui a envoyé.
/// Le renvoi d'une fiche dont le lemme a changé, s'il y en a un.
///
/// **Les anciens lemmes, sous les deux arbres.** Le préfixe était
/// `/fr/lexique/` quand le lexique vivait à la racine, puis
/// `/fr/{arbre}/lexique/`, et il est composé par `paths::lexicon` depuis que
/// les adresses sont passées à l'anglais — écrit à la main, il a rendu « adam »
/// injoignable une seconde fois, le 10 décembre 2026.
///
/// **301 et non 302** — l'ancienne adresse ne reviendra pas, et c'est la
/// décision de l'auteur : un moteur qui la détient doit transférer son
/// ancienneté à la nouvelle, ce qu'un 302 ne fait pas.
#[cfg(feature = "ssr")]
fn lexicon_rename(
    path: &str,
    redirects: &std::collections::HashMap<String, String>,
) -> Option<String> {
    let (tree, lemma) = ontbible::domain::reading::Tree::ALL
        .into_iter()
        .find_map(|tree| {
            path.strip_prefix(&format!("{}/", ontbible::domain::paths::lexicon(tree)))
                .map(|lemma| (tree, lemma))
        })?;
    let decoded = percent_encoding::percent_decode_str(lemma)
        .decode_utf8_lossy()
        .into_owned();
    let target = redirects.get(&decoded)?;
    Some(format!(
        "{}/{}",
        ontbible::domain::paths::lexicon(tree),
        percent_encoding::utf8_percent_encode(target, percent_encoding::NON_ALPHANUMERIC)
    ))
}

/// The host the visitor asked for. API Gateway refuses any `Host` but its
/// own, so CloudFront forwards everything except it, and its edge function
/// passes the original on under this name (`infra/domaines.tf`). It is set at
/// the edge, over whatever the visitor sent, so it can be trusted for routing.
#[cfg(feature = "ssr")]
const APP_HOST_HEADER: &str = "x-ont-host";

/// The webapp's own host.
#[cfg(feature = "ssr")]
const APP_HOST: &str = ontbible::domain::hosts::APP_HOST;

/// Where a page asked on the wrong host lives, absolute — or `None` when it is
/// on its host, when either host serves it, or when the host is unknown (the
/// local server, the CloudFront name used to check a deployment).
fn cross_host(host: Option<&str>, path: &str) -> Option<String> {
    use ontbible::domain::hosts::{host_for, Host};
    let current = Host::from_name(host?)?;
    let wanted = host_for(path)?;
    (wanted != current).then(|| format!("{}{path}", wanted.origin()))
}

/// Where a bare entry on the app's host leads: its first tab.
#[cfg(feature = "ssr")]
fn app_host_entry(host: Option<&str>, path: &str) -> Option<String> {
    if host != Some(APP_HOST) {
        return None;
    }
    use ontbible::domain::lang::{localize, Lang};
    let bible = ontbible::domain::paths::bible(ontbible::domain::reading::Tree::Webapp);
    if path == "/" {
        return Some(bible);
    }
    // A language root keeps its language: `app.ontbible.com/en` opens the
    // English Bible, not the French one.
    let lang = Lang::from_path(path)?;
    (path.trim_end_matches('/') == format!("/{}", lang.prefix())).then(|| localize(&bible, lang))
}

fn legacy_path(path: &str) -> Option<String> {
    // ## Les mots français, renvoyés à leur forme anglaise
    //
    // Les adresses sont passées à l'anglais le 10 décembre 2026 — décision de
    // l'auteur, une adresse étant du code. Les trois âges ci-dessous rendent
    // une cible ; elle traverse ensuite la traduction, et un chemin qui n'avait
    // pas d'âge la traverse aussi. Un seul saut dans tous les cas : un lien
    // `/fr/lire/…` mène directement à `/fr/reader/bible/…`, jamais à une
    // adresse qui renverrait encore.
    let legacy = legacy_path_by_age(path);
    let origin = legacy.as_deref().unwrap_or(path);
    // Les routes du compte n'ont pas d'âge et ne se traduisent pas encore :
    // `/fr/compte/retour` est l'adresse enregistrée chez Google et GitHub.
    if origin == path && is_account_route(path) {
        return None;
    }
    let target = ontbible::domain::paths::to_english(origin).or(legacy);
    // ## The edition is retired — 23 December 2026
    //
    // Gloire: one reader, the webapp; the edition's UI goes to `legacy-ui/`.
    // Its addresses were canonical for three months, so they are in indexes,
    // bookmarks and conversations: every one of them leads to the same page in
    // the webapp, in one hop — `/fr/lire/…` and `/fr/liseuse/…` included.
    let candidate = target.as_deref().unwrap_or(path);
    if ontbible::domain::reading::Tree::from_path(candidate)
        == Some(ontbible::domain::reading::Tree::Reader)
    {
        return Some(ontbible::domain::paths::path_in(
            ontbible::domain::reading::Tree::Webapp,
            candidate,
        ));
    }
    target
}

/// Les routes du compte, qui agissent et ne se renvoient nulle part : les trois
/// d'OAuth, et la connexion par passkey (#265). Celle-ci a été renvoyée en
/// `308` à sa mise en ligne — la leçon de l'épreuve d'à côté, rejouée.
fn is_account_route(path: &str) -> bool {
    const ACCOUNT_ROUTES: [&str; 4] = [
        "/fr/compte/aller/",
        "/fr/compte/retour",
        "/fr/compte/partir",
        "/fr/compte/passkey",
    ];
    ACCOUNT_ROUTES
        .iter()
        .any(|route| path == route.trim_end_matches('/') || path.starts_with(route))
}

fn legacy_path_by_age(path: &str) -> Option<String> {
    use ontbible::domain::paths;
    use ontbible::domain::reading::Tree;

    // ## Les trois routes du compte ne se renvoient nulle part
    //
    // **Et il a fallu le mesurer.** Le commentaire d'à côté affirmait qu'elles
    // « sont servies avant ce middleware, donc n'arrivent jamais ici ». C'était
    // faux : `from_fn` est posée après elles dans le code, mais elle **enveloppe
    // le routeur entier** — mergées avant ou après, toutes les requêtes la
    // traversent.
    //
    // ```text
    // /fr/compte/aller/google   308 /fr/liseuse/compte/aller/google
    // /fr/compte/partir         308 /fr/liseuse/compte/partir
    // ```
    //
    // Le lecteur partait chez Google, revenait, et tombait sur une adresse que
    // rien ne sert. ==Une exemption qu'on affirme sans la mesurer est une
    // exemption qui n'existe pas.==
    //
    // Elles restent où elles sont pour une raison qui ne se déplace pas :
    // `/fr/compte/retour` est l'adresse enregistrée chez Google et chez GitHub.
    if is_account_route(path) {
        return None;
    }

    let root = Tree::CANONICAL.root();

    // Les deux formes du corpus. `/fr/lire` d'abord, puis `/fr/webapp` sans
    // `bible` — et l'ordre compte : la seconde est un préfixe des adresses
    // vivantes, donc on vérifie d'abord qu'on n'y est pas déjà.
    for legacy in ["/fr/lire", "/fr/webapp"] {
        let Some(next) = path
            .strip_prefix(legacy)
            .filter(|s| s.is_empty() || s.starts_with('/'))
        else {
            continue;
        };
        // `/fr/webapp/bible…`, `/fr/webapp/compte…` were the webapp's own
        // addresses until 23 December 2026, when it lost its segment: they keep
        // their suite under the new root, and the French words still cross the
        // translation that follows.
        if legacy == "/fr/webapp"
            && [
                "/bible",
                "/lexique",
                "/lexicon",
                "/qahal",
                "/chuqqot",
                "/compte",
                "/account",
                "/rechercher",
                "/search",
            ]
            .iter()
            .any(|live| next == *live || next.starts_with(&format!("{live}/")))
        {
            return Some(format!("{root}{next}"));
        }
        return Some(format!("{root}/bible{next}"));
    }

    // Les cinq onglets, quand ils étaient à la racine de `/fr`.
    for (old, target) in [
        ("/fr/qahal", paths::qahal(Tree::CANONICAL)),
        ("/fr/chuqqot", paths::chuqqot(Tree::CANONICAL)),
        ("/fr/lexique", paths::lexicon(Tree::CANONICAL)),
        ("/fr/compte", paths::account(Tree::CANONICAL)),
        ("/fr/rechercher", paths::search(Tree::CANONICAL)),
    ] {
        // Since the webapp lost its segment, `/fr/qahal` *is* the tab again:
        // renvoyer une adresse vers elle-même serait une boucle.
        if target == old {
            continue;
        }
        if path == old {
            return Some(target);
        }
        // `/fr/lexique/{lemme}` et `/fr/compte/lecture` gardent leur suite.
        if let Some(next) = path.strip_prefix(&format!("{old}/")) {
            return Some(format!("{target}/{next}"));
        }
    }

    None
}

/// Le binaire est aussi compilé pour le navigateur, où il n'a rien à démarrer :
/// l'entrée côté client est `hydrate()`, dans `lib.rs`.
#[cfg(not(feature = "ssr"))]
pub fn main() {}

/// Déclare le HTML non gardé, et ne touche à rien d'autre.
///
/// Le filtre porte sur le type de contenu plutôt que sur le chemin : c'est ce
/// que la réponse **est** qui décide, pas l'adresse qui l'a produite. Une route
/// qui rendrait du JSON ou du XML — l'association, le plan de site — garde donc
/// sa propre politique, et une page ajoutée demain hérite de celle-ci sans
/// qu'on ait à y penser.
///
/// Une réponse qui porte déjà un `cache-control` n'est pas touchée.
///
/// ## En développement, **rien** n'est gardé
///
/// Et ce n'est pas un confort, c'est une correction. En mode `watch`,
/// `hash.txt` n'est pas recalculé : la feuille garde son nom empreinté pendant
/// qu'on en réécrit le contenu. Le serveur ne posant aucune politique sur
/// `/pkg/`, un navigateur applique alors son cache heuristique — et Safari
/// resservait sa copie sans même revalider.
///
/// La page capturée au simulateur portait donc le style d'il y a une heure. On
/// mesure un décalage, on cherche la cause dans la règle qu'on vient d'écrire,
/// et la règle n'est jamais arrivée. C'est le §8 ter à l'envers : les
/// empreintes protègent la production précisément parce que le nom change avec
/// le contenu, et en développement il ne change pas.
///
/// La production n'est pas touchée : CloudFront envoie `/pkg/` au seau, jamais
/// à la Lambda, et c'est lui qui pose l'année d'`immutable`.
#[cfg(feature = "ssr")]
async fn no_cache(mut response: axum::response::Response) -> axum::response::Response {
    use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};

    if response.headers().contains_key(CACHE_CONTROL) {
        return response;
    }

    // `no-store` et non `no-cache` : on ne veut pas d'une révalidation, on veut
    // qu'il n'y ait rien à révalider. Un `304` sur une feuille dont le nom n'a
    // pas bougé rendrait exactement l'ancienne.
    if cfg!(debug_assertions) {
        response.headers_mut().insert(
            CACHE_CONTROL,
            axum::http::HeaderValue::from_static("no-store"),
        );
        return response;
    }

    let html = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"));

    // `no-cache` et non `no-store` : le premier autorise le retour arrière et
    // la mise en cache mémoire, il exige seulement de revalider avant de
    // réafficher. Le second interdirait jusqu'au bouton « précédent ».
    if html {
        response.headers_mut().insert(
            CACHE_CONTROL,
            axum::http::HeaderValue::from_static("no-cache"),
        );
    }
    response
}

#[cfg(all(test, feature = "ssr"))]
mod redirect_tests {
    use super::app_host_entry;
    use super::cross_host;
    use super::legacy_path;
    use super::with_query_string;
    use ontbible::domain::paths;
    use ontbible::domain::reading::Tree;

    /// The cutover of 23 December 2026: each page on its host, in one hop.
    #[test]
    fn a_page_on_the_wrong_host_crosses_over() {
        let show = Some("ontbible.com");
        let app = Some("app.ontbible.com");
        assert_eq!(
            cross_host(show, "/fr/bible/bereshit/bereshit-1").as_deref(),
            Some("https://app.ontbible.com/fr/bible/bereshit/bereshit-1")
        );
        assert_eq!(
            cross_host(app, "/fr/why").as_deref(),
            Some("https://ontbible.com/fr/why")
        );
        // On its host: nothing.
        assert_eq!(cross_host(app, "/fr/bible"), None);
        assert_eq!(cross_host(show, "/fr/why"), None);
        // What acts answers where it is asked.
        assert_eq!(cross_host(app, "/fr/compte/passkey"), None);
        assert_eq!(cross_host(show, "/fr/compte/retour"), None);
        assert_eq!(
            cross_host(app, "/.well-known/apple-app-site-association"),
            None
        );
        // Unknown host — the local server, the CloudFront name: nothing.
        assert_eq!(cross_host(None, "/fr/bible"), None);
        assert_eq!(
            cross_host(Some("d1158mwsz5tj2z.cloudfront.net"), "/fr/bible"),
            None
        );
    }

    /// A link shared from the app crosses over with its legacy form in the
    /// same hop — the middleware composes `legacy_path` then `cross_host`.
    #[test]
    fn a_shared_link_reaches_the_app_host_in_one_hop() {
        let local = legacy_path("/fr/lire/bereshit/bereshit-1").expect("a legacy form");
        let target = cross_host(Some("ontbible.com"), &local).expect("crosses over");
        assert_eq!(
            target,
            "https://app.ontbible.com/fr/bible/bereshit/bereshit-1"
        );
    }

    /// **Une chaîne de requête vide ne pose pas de point d'interrogation.**
    ///
    /// Le défaut mesuré en production le 28 novembre 2026 : `/fr/lire` rendait
    /// `location: /fr/liseuse/bible?`. Aucune épreuve ne pouvait le voir, et
    /// aucun serveur local ne pouvait le produire — derrière API Gateway, une
    /// requête sans `?` arrive avec une chaîne de requête **vide mais
    /// présente**, quand un serveur local rend `None`.
    ///
    /// D'où une fonction pure plutôt qu'un `match` en ligne dans le
    /// middleware : ==ce qu'un environnement ne peut pas produire se mesure
    /// en appelant le décideur, jamais en servant une page.==
    ///
    /// Les trois cas sont là, et le second est celui qui manquait.
    #[test]
    fn empty_query_string_adds_no_question_mark() {
        let target = || "/fr/liseuse/bible/bereshit/bereshit-1".to_string();

        assert_eq!(with_query_string(target(), None), target());
        assert_eq!(with_query_string(target(), Some("")), target());
        assert_eq!(
            with_query_string(target(), Some("v=1-3")),
            format!("{}?v=1-3", target()),
            "les versets désignés doivent repartir avec le renvoi"
        );
    }

    /// **Les trois routes du compte ne se renvoient nulle part.**
    ///
    /// Ce sont les seules qui *agissent* — elles écrivent des cookies —, et
    /// `/fr/compte/retour` est l'adresse enregistrée chez Google et chez
    /// GitHub. Les renvoyer casse la connexion : le lecteur part chez le
    /// fournisseur, revient, et tombe sur une adresse que rien ne sert.
    ///
    /// L'épreuve existe parce que le commentaire qui la remplaçait était faux.
    /// Il affirmait que ces routes n'atteignent jamais le middleware, étant
    /// déclarées avant lui — or `from_fn` enveloppe le routeur entier. Mesuré :
    /// elles rendaient `308 /fr/liseuse/compte/aller/google`.
    ///
    /// ==Une exemption qu'on affirme sans la mesurer est une exemption qui
    /// n'existe pas.==
    #[test]
    fn account_routes_redirect_nowhere() {
        for route in [
            "/fr/compte/aller/google",
            "/fr/compte/aller/apple",
            "/fr/compte/aller/github",
            "/fr/compte/retour",
            "/fr/compte/retour?code=abc&state=xyz",
            "/fr/compte/partir",
            "/fr/compte/passkey",
        ] {
            assert_eq!(
                legacy_path(route.split('?').next().unwrap_or(route)),
                None,
                "{route} est renvoyée — la connexion casse"
            );
        }
    }

    #[test]
    fn the_app_host_opens_on_the_bible() {
        let app = Some("app.ontbible.com");
        assert_eq!(app_host_entry(app, "/").as_deref(), Some("/fr/bible"));
        assert_eq!(app_host_entry(app, "/fr").as_deref(), Some("/fr/bible"));
        assert_eq!(app_host_entry(app, "/fr/").as_deref(), Some("/fr/bible"));
        // A page of the app is served where it is asked.
        assert_eq!(app_host_entry(app, "/fr/webapp/lexicon"), None);
        // The showcase site keeps its home, and so does any other host.
        assert_eq!(app_host_entry(Some("ontbible.com"), "/fr"), None);
        assert_eq!(app_host_entry(app, "/en").as_deref(), Some("/en/bible"));
        assert_eq!(app_host_entry(app, "/zh/").as_deref(), Some("/zh/bible"));
        assert_eq!(app_host_entry(app, "/en/why"), None);
        assert_eq!(app_host_entry(None, "/"), None);
    }

    /// The retired edition: every address leads to its twin in the webapp,
    /// in one hop, query left to `with_query_string`.
    #[test]
    fn edition_paths_lead_to_the_webapp() {
        for (from, to) in [
            ("/fr/reader", "/fr/bible"),
            ("/fr/reader/bible", "/fr/bible"),
            (
                "/fr/reader/bible/bereshit/bereshit-1",
                "/fr/bible/bereshit/bereshit-1",
            ),
            ("/fr/reader/lexicon/bara", "/fr/lexicon/bara"),
            ("/fr/liseuse/lexique/bara", "/fr/lexicon/bara"),
            (
                "/fr/lire/bereshit/bereshit-1",
                "/fr/bible/bereshit/bereshit-1",
            ),
        ] {
            assert_eq!(legacy_path(from).as_deref(), Some(to), "{from}");
        }
        assert_eq!(legacy_path("/fr/bible"), None);
        assert_eq!(legacy_path("/fr/why"), None);
        assert_eq!(legacy_path("/fr/compte/retour"), None);
    }

    /// Les trois âges d'adresses mènent tous à l'arbre canonique.
    #[test]
    fn old_paths_lead_to_canonical() {
        let k = Tree::CANONICAL;
        for (since, expected) in [
            ("/fr/lire", paths::bible(k)),
            (
                "/fr/lire/bereshit/bereshit-1",
                paths::unit(k, "bereshit", "bereshit-1"),
            ),
            ("/fr/webapp", paths::bible(k)),
            ("/fr/webapp/bereshit", paths::book(k, "bereshit")),
            ("/fr/webapp/qahal", paths::qahal(k)),
            ("/fr/webapp/chuqqot", paths::chuqqot(k)),
            ("/fr/webapp/lexique/bara", paths::entry(k, "bara")),
            ("/fr/lexique", paths::lexicon(k)),
            ("/fr/lexique/bara", paths::entry(k, "bara")),
            ("/fr/compte", paths::account(k)),
            ("/fr/compte/lecture", paths::settings(k)),
            ("/fr/rechercher", paths::search(k)),
        ] {
            assert_eq!(
                legacy_path(since),
                Some(expected.clone()),
                "{since} ne mène pas à {expected}"
            );
        }
    }

    /// **Une adresse vivante ne se renvoie pas.**
    ///
    /// C'est le piège du préfixe : `/fr/webapp` est à la fois une ancienne
    /// adresse et la racine d'un arbre vivant. Sans la garde, `/fr/webapp/bible`
    /// deviendrait `/fr/liseuse/bible/bible`.
    #[test]
    fn live_path_is_not_redirected() {
        // Only the webapp is live since 23 December 2026.
        for tree in [Tree::Webapp] {
            for live in [
                paths::bible(tree),
                paths::book(tree, "bereshit"),
                paths::unit(tree, "bereshit", "bereshit-1"),
                paths::part(tree, "torah"),
                paths::lexicon(tree),
                paths::entry(tree, "bara"),
                paths::pronunciation(tree),
                paths::qahal(tree),
                paths::chuqqot(tree),
                paths::account(tree),
                paths::settings(tree),
                paths::search(tree),
            ] {
                assert_eq!(
                    legacy_path(&live),
                    None,
                    "{live} est renvoyée alors qu'elle est à sa place"
                );
            }
        }
    }

    /// Les pages hors arbre ne bougent pas non plus.
    #[test]
    fn pages_outside_a_tree_do_not_move() {
        for fixed in [
            "/fr",
            "/fr/app",
            "/fr/why",
            "/fr/what-ont-is-not",
            "/fr/privacy",
            "/fr/terms",
            "/fr/support",
            "/fr/accessibility",
            "/admin",
        ] {
            assert_eq!(legacy_path(fixed), None, "{fixed} est renvoyée");
        }
    }

    /// **Les adresses françaises mènent à leur forme anglaise**, en un saut.
    ///
    /// Elles ont été servies jusqu'au 10 décembre 2026 : partagées, mises en
    /// signet, indexées. Chacune doit arriver, et directement — un lien
    /// `/fr/lire/…` ne doit pas passer par `/fr/liseuse/…` avant d'atteindre
    /// `/fr/reader/…`.
    #[test]
    fn french_paths_lead_to_their_english_form() {
        for (since, expected) in [
            ("/fr/l-app", "/fr/app"),
            ("/fr/le-pourquoi", "/fr/why"),
            ("/fr/ce-que-l-ont-n-est-pas", "/fr/what-ont-is-not"),
            ("/fr/confidentialite", "/fr/privacy"),
            ("/fr/conditions", "/fr/terms"),
            ("/fr/assistance", "/fr/support"),
            ("/fr/accessibilite", "/fr/accessibility"),
            ("/fr/liseuse/bible", "/fr/bible"),
            ("/fr/liseuse/bible/partie/torah", "/fr/bible/part/torah"),
            (
                "/fr/liseuse/bible/bereshit/bereshit-1",
                "/fr/bible/bereshit/bereshit-1",
            ),
            ("/fr/liseuse/lexique/bara", "/fr/lexicon/bara"),
            (
                "/fr/webapp/lexique/prononciation",
                "/fr/lexicon/pronunciation",
            ),
            ("/fr/webapp/compte/lecture", "/fr/account/reading"),
            ("/fr/webapp/compte/surlignages", "/fr/account/highlights"),
            ("/fr/webapp/compte/profil", "/fr/account/profile"),
            ("/fr/liseuse/rechercher", "/fr/search"),
            (
                "/fr/lire/bereshit/bereshit-1",
                "/fr/bible/bereshit/bereshit-1",
            ),
        ] {
            assert_eq!(
                legacy_path(since).as_deref(),
                Some(expected),
                "{since} ne mène pas à {expected}"
            );
        }
    }

    /// **Une unité du corpus ne se traduit pas**, même si son nom ressemblait
    /// à un mot de la table : seuls les segments de structure se traduisent.
    #[test]
    fn corpus_identifier_is_not_translated() {
        assert_eq!(
            legacy_path("/fr/webapp/bible/compte/lecture"),
            Some("/fr/bible/compte/lecture".to_string())
        );
        assert_eq!(legacy_path("/fr/bible/compte/lecture"), None);
        assert_eq!(legacy_path("/fr/bible/bereshit/partie"), None);
    }
}
