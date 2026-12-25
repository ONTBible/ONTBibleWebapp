//! Les trois routes du compte, et le cookie qui garde la session.
//!
//! ## Pourquoi le jeton n'entre jamais dans une page
//!
//! Tout se passe côté serveur : c'est la Lambda du site qui conduit le lecteur
//! chez le fournisseur, reçoit le code au retour, et appelle le backend. La
//! session repart dans un cookie **`HttpOnly`**, qu'aucun script de la page ne
//! peut lire.
//!
//! Le backend autorise pourtant `allow_origins = ["*"]`, donc le navigateur
//! *pourrait* l'appeler directement. On s'en garde : un jeton posé dans
//! `localStorage` est lisible par n'importe quel script chargé ensuite — une
//! dépendance compromise, une extension, une injection. Celui-ci ne l'est par
//! aucun, et le prix est un aller-retour de plus vers notre propre serveur.
//!
//! ## Les trois routes
//!
//! | route | ce qu'elle fait |
//! |---|---|
//! | `/fr/compte/aller/{fournisseur}` | fabrique PKCE, pose le cookie d'aller, redirige |
//! | `/fr/compte/retour` | reçoit le code, échange, pose la session |
//! | `/fr/compte/partir` | efface les cookies |
//!
//! Elles sont posées **avant** le routeur de Leptos, comme l'association d'app :
//! ce sont des redirections et des en-têtes, pas des pages.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::application::ports::{Accounts, PasskeyError, Passkeys};
use crate::domain::account::Provider;
use crate::domain::lang::Lang;
use crate::infrastructure::accounts::Pkce;

/// Le cookie qui porte la session, une fois le compte ouvert.
pub const COOKIE_SESSION: &str = "ont_session";
/// Le cookie qui porte le vérificateur PKCE, le temps de l'aller-retour.
const START_COOKIE: &str = "ont_aller";

/// Où le fournisseur renvoie le lecteur.
///
/// **Doit être identique à l'octet** entre l'aller et l'échange : le
/// fournisseur la recompare, et un `/` final de différence donne un
/// `invalid_grant` dont le message ne dit pas lequel des deux diffère. D'où une
/// constante, plutôt que deux chaînes composées à deux endroits.
pub fn return_url() -> String {
    format!("{}/fr/compte/retour", crate::interface::head::ORIGIN)
}

/// L'adresse d'autorisation de chaque fournisseur.
///
/// Relevées dans leur documentation, pas devinées. Google et GitHub prennent
/// PKCE ; Apple demande en plus `response_mode=form_post` dès qu'on réclame des
/// portées — ce que nous ne faisons pas, donc `code` suffit.
fn authorization(f: Provider) -> &'static str {
    match f {
        Provider::Google => "https://accounts.google.com/o/oauth2/v2/auth",
        Provider::Apple => "https://appleid.apple.com/auth/authorize",
        Provider::Github => "https://github.com/login/oauth/authorize",
    }
}

/// Ce que chaque fournisseur veut qu'on lui demande.
///
/// Le strict minimum : on ne veut ni le nom, ni la photo, ni les contacts. Le
/// backend n'a besoin que d'un identifiant stable pour rattacher les
/// surlignages — et une portée qu'on ne demande pas est une donnée qu'on n'aura
/// jamais à protéger.
fn scopes(f: Provider) -> &'static str {
    match f {
        Provider::Google => "openid email",
        // **Apple ne reçoit aucune portée, et ce n'est pas un choix de goût.**
        //
        // Demander `email` — ou `name` — l'oblige à répondre en `form_post` :
        //
        //     invalid_request
        //     response_mode must be form_post when name or email scope
        //     is requested.
        //
        // Mesuré sur `appleid.apple.com`, les trois formes : sans portée il
        // rend sa page de connexion, avec `email` il refuse, avec
        // `email` + `form_post` il l'accepte de nouveau.
        //
        // Et `form_post` est un piège pour ce montage. Apple **POSTe** alors
        // vers l'adresse de retour, depuis son propre domaine : c'est une
        // requête inter-site, et notre cookie d'état est en `SameSite=Lax`, qui
        // voyage sur une navigation mais **pas sur un POST venu d'ailleurs**.
        // L'état et le vérifieur PKCE n'arriveraient jamais. On ne le
        // réparerait qu'en passant le cookie à `SameSite=None` — c'est-à-dire
        // en retirant à tout le site la protection contre la falsification de
        // requête, pour une adresse dont le backend n'a pas besoin.
        //
        // Car il n'en a pas besoin : `identity.email` y est facultatif — « if
        // let Some(email) » —, et c'est le `sub` de l'`id_token` qui rattache
        // les surlignages. Le commentaire ci-dessus le disait déjà : une portée
        // qu'on ne demande pas est une donnée qu'on n'aura jamais à protéger.
        Provider::Apple => "",
        // GitHub n'a pas d'`openid` : sa portée vide rend déjà le profil public
        // et l'identifiant, ce qui suffit.
        Provider::Github => "",
    }
}

/// L'identifiant client du **site**, par fournisseur.
///
/// ## Ce ne sont pas ceux de l'app, et c'est obligatoire
///
/// L'app iOS signe avec `com.labibleont.ONT` — un identifiant d'App ID, qu'Apple
/// n'accorde qu'à un flux natif. Le README du backend l'écrit : « Il ne
/// redeviendra nécessaire [un Services ID] que le jour où une version web
/// signera des comptes. » C'est ce jour-là.
///
/// **Un identifiant client n'est pas un secret** : il voyage en clair dans
/// l'adresse d'autorisation. Le secret, lui, ne quitte pas la Lambda du backend.
/// Le poser ici est donc correct, et le cacher n'apporterait rien qu'une
/// difficulté de plus au déploiement.
///
/// `None` signifie « pas encore déclaré chez le fournisseur ». La page de
/// compte n'affiche alors pas le bouton : mieux vaut une voie de moins qu'une
/// voie qui mène à une erreur du fournisseur, où le lecteur ne peut rien faire.
/// Le Services ID du **site**, créé le 27 août 2026.
///
/// Distinct de l'App ID `com.labibleont.ONT`, qu'Apple réserve au flux natif :
/// « The client_id used when calling the token endpoint should match the native
/// app's app id. The services ID should not be used here. » L'inverse est vrai
/// aussi — un navigateur veut le Services ID, et l'App ID y échouerait.
///
/// Il est écrit ici bien qu'inutilisé pour l'instant : le perdre coûterait de le
/// retrouver dans un portail, et **un Services ID ne se renomme pas** une fois
/// créé.
pub const APPLE_SERVICES_ID: &str = "com.labibleont.ont.webapp";

fn client_id(f: Provider) -> Option<&'static str> {
    match f {
        // Le client « Application Web » du backend, relevé dans
        // `ONTBibleApp/app/project.yml`. Il accepte plusieurs adresses de
        // retour : il suffit d'y ajouter celle du site.
        Provider::Google => {
            Some("154337904456-de9o2u3res51203irei6o0ggk1lvlkq5.apps.googleusercontent.com")
        }
        // Le Services ID, créé dans le portail Apple le 27 août 2026 —
        // `com.labibleont.ont.webapp`, avec `ontbible.com` en domaine et notre
        // adresse de retour.
        //
        // **Allumé le 30 août 2026, après sonde.** Le backend distingue les deux
        // flux depuis longtemps — il choisit le Services ID pour l'origine
        // `webapp`, signe le secret client avec cette identité, et n'envoie
        // `redirect_uri` que dans ce cas. Ce qui manquait n'était pas son code
        // mais la **valeur** dans sa configuration déployée, absente de
        // `oauth.env`, et dont le script de déploiement tolérait l'absence par
        // un `${APPLE_SERVICES_ID:-}` : elle traversait tout en silence et
        // arrivait vide sur la Lambda.
        //
        // Ce n'est pas allumé sur la parole de qui l'a posée, mais sur
        // `./scripts/sonder-les-fournisseurs.py`, qui a rendu :
        //
        //     apple 401 servi · le site le dit éteint → il peut être rallumé
        //
        // Le `401` dit que la requête est allée jusqu'à Apple, qui a refusé un
        // code bidon. Le `503` d'avant disait qu'elle n'était jamais partie.
        Provider::Apple => Some(APPLE_SERVICES_ID),
        // L'application `La Bible ONT` existante, à laquelle
        // `https://ontbible.com/fr/compte/retour` a été ajoutée : GitHub accepte
        // plusieurs adresses de retour, contrairement à ce qu'on avait cru.
        // L'identifiant n'est pas un secret ; le secret reste au backend.
        //
        // **Éteint le 30 août 2026, et il était allumé en production.**
        //
        // Le backend distingue bien les deux origines — mais pour GitHub il
        // attend deux **applications** distinctes, `github` et `github_web`, et
        // la seconde n'est pas configurée sur la Lambda déployée. Mesuré, même
        // requête et même code bidon, seule l'origine changeant :
        //
        //     origine app      401  « connexion refusée »        configuré
        //     origine webapp   503  « fournisseur non configuré »
        //
        // Un lecteur qui cliquait partait donc chez GitHub, autorisait, revenait
        // — et tombait sur une erreur où il ne pouvait rien faire. C'est le
        // défaut du badge App Store, en production cette fois.
        //
        // Il se rallume en une ligne le jour où le backend porte
        // `GITHUB_WEB_CLIENT_ID` et son secret. Ne pas le rallumer sans avoir
        // **resondé** : le code du backend sait déjà le faire, c'est sa
        // configuration qui décide, et aucune des deux ne se voit d'ici.
        Provider::Github => None,
    }
}

/// Un cookie de session, avec les quatre attributs qui comptent.
///
/// **`HttpOnly`** — aucun script ne le lit, c'est tout l'intérêt du montage.
/// **`Secure`** — jamais en clair sur le réseau.
/// **`SameSite=Lax`** — il voyage sur une navigation venue d'ailleurs, ce qu'il
/// faut pour le retour du fournisseur, mais pas sur une requête de fond ; c'est
/// ce qui coupe la falsification de requête.
/// **`Path=/`** — la session vaut pour tout le site, pas seulement pour la page
/// qui l'a posée.
/// Le cookie de session, fabriqué **au seul endroit** qui le fabrique.
///
/// Deux chemins le posent : `callback`, à l'ouverture, et `api::valid_session`,
/// au renouvellement. Deux recettes finiraient par donner deux durées, ou deux
/// encodages — et l'écart ne se verrait qu'au bout d'une heure, chez un lecteur
/// dont la session tombe sur un chemin et tient sur l'autre.
///
/// Soixante jours : la durée du jeton de rafraîchissement, pas celle du jeton
/// d'accès. Le second se renouvelle tout seul tant que le premier vaut ; le
/// caler sur une heure déconnecterait le lecteur chaque heure.
pub fn session_cookie(serialized: &str) -> String {
    cookie(COOKIE_SESSION, &encode(serialized), 60 * 24 * 3600)
}

/// The domain the account cookies are shared on — `ontbible.com` **and**
/// `app.ontbible.com` (23 December 2026).
///
/// The providers send the reader back to `ontbible.com/fr/compte/retour`, the
/// only address registered with Google, GitHub and Apple. A host-only cookie
/// set there was invisible on `app.ontbible.com`: a reader signed in from the
/// webapp came back signed in on the other host only — and the PKCE cookie
/// written when leaving from the webapp could not be read on return.
///
/// None in a debug build: a browser refuses `Domain=ontbible.com` from
/// `127.0.0.1`, and the account would stop working on the local server.
const COOKIE_DOMAIN: Option<&str> = if cfg!(debug_assertions) {
    None
} else {
    Some("ontbible.com")
};

fn domain_attribute() -> String {
    COOKIE_DOMAIN.map_or_else(String::new, |domain| format!("; Domain={domain}"))
}

fn cookie(name: &str, value: &str, duration_s: i64) -> String {
    format!(
        "{name}={value}; Max-Age={duration_s}; Path=/{}; HttpOnly; Secure; SameSite=Lax",
        domain_attribute()
    )
}

/// Le même cookie, vidé — c'est ainsi qu'on en efface un.
fn clearing_cookie(name: &str) -> String {
    format!(
        "{name}=; Max-Age=0; Path=/{}; HttpOnly; Secure; SameSite=Lax",
        domain_attribute()
    )
}

/// The host-only cookie of before 23 December 2026, cleared.
///
/// A browser keeps it **beside** the shared one — they differ by their domain —
/// and sends both, the older first. Left in place, it would be read before the
/// fresh session for up to sixty days. Every write of a session clears it, and
/// so does signing out. None while cookies are host-only, where clearing it
/// would clear the session just written.
pub fn legacy_host_only_clearing(name: &str) -> Option<String> {
    COOKIE_DOMAIN.map(|_| format!("{name}=; Max-Age=0; Path=/; HttpOnly; Secure; SameSite=Lax"))
}

/// Lit un cookie dans l'en-tête, ou rien.
pub fn read_cookie(headers: &axum::http::HeaderMap, name: &str) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|piece| piece.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_string())
}

/// `/fr/compte/aller/{fournisseur}` — on part chez le fournisseur.
pub async fn start(
    Path(key): Path<String>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Response {
    let lang = requested_lang(&params);
    let Some(provider) = Provider::from_key(&key) else {
        return redirect(&account_page(lang, Some("fournisseur")), None);
    };
    let Some(client) = client_id(provider) else {
        return redirect(&account_page(lang, Some("indisponible")), None);
    };

    let pkce = Pkce::new();
    let callback = return_url();

    // Le fournisseur est mis dans le cookie d'aller plutôt que dans l'adresse
    // de retour : celle-ci doit rester **identique à l'octet** entre l'aller et
    // l'échange, donc on ne peut rien y ajouter.
    //
    // ## L'état, et pourquoi il a fini par être nécessaire
    //
    // On avait écrit ici qu'« un paramètre `state` que l'on relirait sans le
    // comparer ne protégerait de rien ». C'est vrai, et ce n'était pas une
    // raison de ne pas en poser un : la réponse était de le **comparer**.
    //
    // Tant que seuls Google et GitHub étaient allumés, l'omission ne coûtait
    // rien — PKCE lie le code à la session. Un code obtenu par un tiers a été
    // émis contre *son* défi ; l'échange envoie *notre* vérificateur, et le
    // fournisseur refuse.
    //
    // **Apple n'a pas de PKCE** — son flux natif s'en passe et le backend
    // n'en attend pas. Rien ne liait donc son code à qui l'avait demandé. La
    // présence du cookie n'y suffit pas : elle dit qu'un départ a eu lieu, pas
    // que *ce* code en vient. Un lecteur au milieu d'une connexion Apple, à qui
    // l'on fait ouvrir un retour portant le code d'un autre, se retrouvait dans
    // le compte de cet autre — avec ses surlignages, que le backend range à
    // juste titre sous l'article 9 du RGPD.
    //
    // L'état est donc tiré comme un vérificateur — quatre-vingt-seize octets du
    // système —, gardé dans le cookie, envoyé au fournisseur, et **comparé** au
    // retour. Il vaut pour les trois : là où PKCE protège déjà, il ne coûte
    // qu'un champ.
    let state = Pkce::new().verifier;
    // The reader's language rides in the start cookie, fourth piece: the
    // return address must stay byte-identical, so it cannot carry it.
    let start = format!(
        "{}|{}|{}|{}",
        provider.key(),
        pkce.verifier,
        state,
        lang.prefix()
    );

    let mut url = format!(
        "{}?client_id={}&redirect_uri={}&response_type=code&state={}",
        authorization(provider),
        encode(client),
        encode(&callback),
        encode(&state),
    );
    let p = scopes(provider);
    if !p.is_empty() {
        url.push_str(&format!("&scope={}", encode(p)));
    }
    if provider.requires_pkce() {
        url.push_str(&format!(
            "&code_challenge={}&code_challenge_method=S256",
            encode(&pkce.challenge)
        ));
    }

    // Dix minutes : le temps de se connecter chez le fournisseur, pas celui
    // d'oublier l'onglet ouvert. Au-delà, le code serait de toute façon périmé
    // chez lui.
    redirect(&url, Some(cookie(START_COOKIE, &start, 600)))
}

/// `/fr/compte/retour` — le fournisseur nous renvoie le lecteur.
pub async fn callback(
    State(accounts): State<Arc<dyn Accounts>>,
    Query(params): Query<std::collections::HashMap<String, String>>,
    headers: axum::http::HeaderMap,
) -> Response {
    /// Dit au journal pourquoi un retour n'a pas abouti.
    ///
    /// ## Pourquoi ça n'existait pas, et pourquoi il le fallait
    ///
    /// La route rendait un code grossier dans l'adresse — `interne`,
    /// `response`, `provider` mènent au **même** message — et n'écrivait rien.
    /// Le 31 août 2026, une connexion Apple a échoué chez l'auteur ; les
    /// journaux de la Lambda ne portaient que les `START`/`END` d'AWS, et il n'y
    /// avait aucun moyen de savoir laquelle des trois branches avait tiré.
    ///
    /// Une panne qui ne laisse pas de trace se rediagnostique à chaque fois, et
    /// elle se rediagnostique **chez le lecteur**, en lui demandant de
    /// recommencer pour voir.
    ///
    /// On note les **clés** reçues, jamais leurs valeurs : le `code` d'un
    /// fournisseur s'échange contre une session, et un journal n'est pas
    /// l'endroit où le laisser traîner.
    fn record(what: &str, params: &std::collections::HashMap<String, String>) {
        let mut keys: Vec<&str> = params.keys().map(String::as_str).collect();
        keys.sort_unstable();
        eprintln!("compte/retour a échoué — {what} · paramètres reçus : {keys:?}");
    }

    // Back in the language the reader left from (25 December 2026): the
    // return used to land on the French account page whatever the language.
    let lang = read_cookie(&headers, START_COOKIE)
        .map(|start| lang_of_start(&start))
        .unwrap_or(Lang::French);

    // Un refus n'est pas une panne : le lecteur a pu changer d'avis sur l'écran
    // du fournisseur. On revient sans rien dire de plus.
    if params.contains_key("error") {
        return redirect(
            &account_page(lang, Some("refus")),
            Some(clearing_cookie(START_COOKIE)),
        );
    }
    let Some(code) = params.get("code") else {
        // Sans `code`, la réponse n'est pas celle qu'on attend. Le cas qui le
        // produit en pratique est un fournisseur qui **POSTe** au lieu de
        // rediriger : la route ne lit que la requête d'adresse, donc elle ne
        // voit rien.
        record("aucun code dans l'adresse", &params);
        return redirect(
            &account_page(lang, Some("reponse")),
            Some(clearing_cookie(START_COOKIE)),
        );
    };

    // Sans le cookie d'aller, ce retour ne vient pas d'un départ que nous avons
    // conduit : on refuse. C'est ce qui empêche qu'un lien fabriqué ouvre une
    // session chez quelqu'un qui l'a simplement cliqué.
    let Some(start) = read_cookie(&headers, START_COOKIE) else {
        record("cookie d'aller absent", &params);
        return redirect(&account_page(lang, Some("expire")), None);
    };
    let mut pieces = start.split('|');
    let (Some(key), Some(verifier), Some(expected_state)) =
        (pieces.next(), pieces.next(), pieces.next())
    else {
        record("cookie d'aller mal formé", &params);
        // Un cookie à deux morceaux vient d'un départ d'avant l'état. Il expire
        // en dix minutes ; on refuse plutôt que de retomber sur l'ancien
        // comportement, qui est précisément celui qu'on corrige.
        return redirect(
            &account_page(lang, Some("expire")),
            Some(clearing_cookie(START_COOKIE)),
        );
    };

    // **L'état renvoyé doit être celui qu'on a émis.** C'est ce qui lie ce code
    // à ce départ, et c'est la seule liaison qu'ait le flux Apple.
    //
    // La comparaison n'est pas à temps constant : le secret fait cent
    // vingt-huit signes tirés du système, il est comparé une fois par requête,
    // et il change à chaque départ. Il n'y a rien à extraire par le temps.
    if params.get("state").map(String::as_str) != Some(expected_state) {
        record("l'état ne concorde pas", &params);
        return redirect(
            &account_page(lang, Some("expire")),
            Some(clearing_cookie(START_COOKIE)),
        );
    }
    let Some(provider) = Provider::from_key(key) else {
        record("fournisseur inconnu dans le cookie", &params);
        return redirect(
            &account_page(lang, Some("fournisseur")),
            Some(clearing_cookie(START_COOKIE)),
        );
    };

    let verifier = provider.requires_pkce().then_some(verifier);
    match accounts.open(provider, code, &return_url(), verifier).await {
        Ok(mut session) => {
            // **The provider, recorded here and nowhere else**: this is the
            // only place that knows it — the key of the start cookie. The card
            // at the top of the account sheet shows its logo and name.
            session.provider = Some(provider.key().to_string());
            let Ok(serialized) = serde_json::to_string(&session) else {
                record("session illisible à la sérialisation", &params);
                return redirect(
                    &account_page(lang, Some("interne")),
                    Some(clearing_cookie(START_COOKIE)),
                );
            };
            // Le cookie vit soixante jours — la durée du jeton de
            // rafraîchissement, pas celle du jeton d'accès. Le second se
            // renouvelle tout seul tant que le premier vaut ; le caler sur une
            // heure déconnecterait le lecteur chaque heure.
            let session_cookie = session_cookie(&serialized);
            let mut response = (
                StatusCode::FOUND,
                [
                    (header::LOCATION, account_page(lang, None)),
                    (header::SET_COOKIE, clearing_cookie(START_COOKIE)),
                    (header::SET_COOKIE, session_cookie),
                ],
            )
                .into_response();
            append_legacy_clearing(&mut response, COOKIE_SESSION);
            response
        }
        Err(error) => {
            // La cause exacte vient du backend et ne se devine pas d'ici.
            record(
                &format!("le backend a refusé l'échange : {error:?}"),
                &params,
            );
            let what = match error {
                crate::application::ports::AccountError::Rejected => "refus",
                crate::application::ports::AccountError::Unavailable => "indisponible",
                crate::application::ports::AccountError::BrokenContract(_) => "interne",
            };
            redirect(
                &account_page(lang, Some(what)),
                Some(clearing_cookie(START_COOKIE)),
            )
        }
    }
}

/// La seule origine d'où une connexion par passkey peut venir.
const SITE_ORIGIN: &str = "https://ontbible.com";

/// The webapp's own host, which signs in too since 23 December 2026. The
/// backend checks the ceremony's origin as well (`domain::passkey::ORIGIN` in
/// ONTBibleApp): until it accepts this one, a passkey from here is refused
/// there, with an error and no session — never a wrong one.
const APP_ORIGIN: &str = "https://app.ontbible.com";

/// La connexion par passkey : la réponse de l'authentificateur contre une
/// session, posée en cookie comme après un fournisseur.
///
/// ## Une route, et non une fonction serveur
///
/// Pour la même raison que `retour` : elle pose `Set-Cookie`.
///
/// ## La CSRF de connexion, et les deux gardes qui la ferment
///
/// Cette route n'a besoin d'aucun cookie pour en poser un. Une page hostile
/// pourrait donc y envoyer **sa propre** passkey signée, et connecter le
/// visiteur au compte de l'attaquant — où il écrirait ses notes. Deux gardes :
///
/// - **l'origine** doit être `https://ontbible.com` — le navigateur la pose,
///   et une page ne peut pas la falsifier ;
/// - **le corps doit être du JSON** — un formulaire d'un autre site ne sait
///   envoyer que des types « simples », et un `fetch` en JSON depuis ailleurs
///   déclenche une requête préalable que le site ne permet pas.
pub async fn passkey_sign_in(
    State(passkeys): State<Arc<dyn Passkeys>>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    if !matches!(origin, Some(SITE_ORIGIN | APP_ORIGIN)) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let json = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"));
    if !json {
        return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response();
    }
    // Une assertion fait quelques centaines d'octets ; au-delà, ce n'en est pas une.
    if body.len() > 16 * 1024 {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    }
    match passkeys.sign_in(&body).await {
        Ok(mut session) => {
            // Le « fournisseur » de cette session : la carte du compte dira
            // « Connecté avec une passkey ».
            session.provider = Some("passkey".to_string());
            let Ok(serialized) = serde_json::to_string(&session) else {
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            };
            let mut response = (
                StatusCode::NO_CONTENT,
                [(header::SET_COOKIE, session_cookie(&serialized))],
            )
                .into_response();
            append_legacy_clearing(&mut response, COOKIE_SESSION);
            response
        }
        Err(PasskeyError::Rejected | PasskeyError::SignInAgain) => {
            StatusCode::UNAUTHORIZED.into_response()
        }
        Err(PasskeyError::Unavailable) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        Err(PasskeyError::BrokenContract(why)) => {
            eprintln!("compte/passkey : réponse inattendue du backend — {why}");
            StatusCode::BAD_GATEWAY.into_response()
        }
    }
}

/// `/fr/compte/partir` — on se déconnecte.
///
/// Le cookie est effacé, et rien n'est dit au backend : le jeton d'accès est
/// **irrévocable** par construction — c'est pour ça qu'il ne vit qu'une heure.
/// Prétendre le révoquer donnerait une fausse assurance.
pub async fn sign_out(Query(params): Query<std::collections::HashMap<String, String>>) -> Response {
    let home = crate::domain::lang::localize("/fr", requested_lang(&params));
    let mut response = redirect(&home, Some(clearing_cookie(COOKIE_SESSION)));
    append_legacy_clearing(&mut response, COOKIE_SESSION);
    response
}

fn append_legacy_clearing(response: &mut Response, name: &str) {
    if let Some(value) = legacy_host_only_clearing(name).and_then(|c| c.parse().ok()) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
}

/// La page du compte, dans l'arbre canonique, avec la raison d'un échec.
///
/// Elle visait `/fr/compte`, l'adresse des onglets d'avant les deux arbres, que
/// le serveur renvoyait ensuite au canonique : deux sauts pour un retour de
/// connexion. Composée ici, elle n'en fait plus qu'un — et elle suit l'arbre si
/// son nom change, ce qu'une adresse écrite à la main ne fait pas.
fn account_page(lang: Lang, error: Option<&str>) -> String {
    let page = crate::domain::lang::localize(
        &crate::domain::paths::account(crate::domain::reading::Tree::CANONICAL),
        lang,
    );
    match error {
        Some(what) => format!("{page}?erreur={what}"),
        None => page,
    }
}

/// The language a link asked for with `?lang=`, French otherwise.
fn requested_lang(params: &std::collections::HashMap<String, String>) -> Lang {
    params
        .get("lang")
        .and_then(|prefix| Lang::from_prefix(prefix))
        .unwrap_or(Lang::French)
}

/// The language carried by a start cookie, French for a cookie from before
/// it carried one.
fn lang_of_start(start: &str) -> Lang {
    start
        .split('|')
        .nth(3)
        .and_then(Lang::from_prefix)
        .unwrap_or(Lang::French)
}

fn redirect(target: &str, cookie: Option<String>) -> Response {
    let mut response =
        (StatusCode::FOUND, [(header::LOCATION, target.to_string())]).into_response();
    if let Some(c) = cookie {
        if let Ok(value) = c.parse() {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    response
}

/// Encodage d'un composant d'adresse.
///
/// Repris du backend, à la lettre, plutôt qu'une dépendance de plus : la liste
/// des signes sûrs est celle de la RFC 3986, et elle ne bouge pas.
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reader_comes_back_in_the_language_they_left_from() {
        let mut params = std::collections::HashMap::new();
        assert_eq!(requested_lang(&params), Lang::French);
        params.insert("lang".to_string(), "ja".to_string());
        assert_eq!(requested_lang(&params), Lang::Japanese);
        params.insert("lang".to_string(), "xx".to_string());
        assert_eq!(requested_lang(&params), Lang::French);

        assert_eq!(lang_of_start("google|verifier|state|en"), Lang::English);
        // A cookie set before the language rode in it.
        assert_eq!(lang_of_start("google|verifier|state"), Lang::French);

        assert!(account_page(Lang::English, None).starts_with("/en/"));
        assert!(account_page(Lang::French, Some("expire")).starts_with("/fr/"));
    }

    /// Ce que la page propose est exactement ce que la route sait faire.
    ///
    /// Les deux listes vivent dans deux modules — l'une doit voyager jusqu'au
    /// navigateur, l'autre porte des identifiants et reste au serveur. Deux
    /// listes finissent toujours par diverger ; celle-ci ne peut plus.
    /// ## Apple ne demande aucune portée, et le compilateur ne peut pas le tenir
    ///
    /// Ajouter `email` — le geste naturel de qui veut « bien faire » — fait
    /// refuser Apple :
    ///
    ///     response_mode must be form_post when name or email scope is requested
    ///
    /// Et le repli évident, `response_mode=form_post`, casse le montage plus
    /// discrètement : Apple POSTe alors depuis son domaine vers le nôtre, et le
    /// cookie d'état est en `SameSite=Lax`, qui ne voyage pas sur un POST
    /// inter-site. L'état et le vérifieur PKCE n'arriveraient jamais — une
    /// connexion qui échoue *après* qu'Apple a dit oui, donc là où l'on cherche
    /// la faute chez soi.
    ///
    /// Le backend n'en a pas besoin : `identity.email` y est facultatif, et
    /// c'est le `sub` de l'`id_token` qui rattache les surlignages.
    #[test]
    fn apple_requests_no_scope() {
        assert_eq!(
            scopes(Provider::Apple),
            "",
            "une portée `name` ou `email` oblige Apple au `form_post`, que notre \
             cookie `SameSite=Lax` ne peut pas suivre"
        );
    }

    /// Le fait et la mécanique doivent s'accorder, et ce test le tient.
    ///
    /// `public_account::available` décide ce que la page affiche ; `client_id`
    /// décide ce que la route sait faire. S'ils divergent, on obtient soit un
    /// bouton qui mène à une erreur, soit une route utilisable que personne ne
    /// voit.
    #[test]
    fn page_and_route_agree_on_providers() {
        for f in Provider::all() {
            assert_eq!(
                crate::interface::public_account::available(f),
                client_id(f).is_some(),
                "{} : la page et la route ne disent pas la même chose",
                f.name()
            );
        }
    }

    #[test]
    fn cookie_carries_the_four_attributes_that_matter() {
        let c = cookie("x", "y", 60);
        for expected in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/"] {
            assert!(c.contains(expected), "« {expected} » manque à {c}");
        }
    }

    /// Effacer, c'est reposer le même cookie vide et périmé.
    ///
    /// Les attributs doivent être **les mêmes** qu'à la pose : un navigateur
    /// qui ne les reconnaît pas laisse l'ancien en place, et la déconnexion
    /// n'a lieu qu'en apparence.
    /// On the local server the cookies stay host-only, and the legacy clearing
    /// must not exist there: it would clear the session it follows.
    #[test]
    fn a_debug_build_keeps_host_only_cookies() {
        assert!(
            cfg!(debug_assertions),
            "épreuve écrite pour la construction de test"
        );
        assert!(!cookie(COOKIE_SESSION, "x", 60).contains("Domain="));
        assert_eq!(legacy_host_only_clearing(COOKIE_SESSION), None);
    }

    #[test]
    fn clearing_sets_the_same_attributes() {
        let e = clearing_cookie(COOKIE_SESSION);
        assert!(e.contains("Max-Age=0"));
        for expected in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/"] {
            assert!(e.contains(expected), "« {expected} » manque à {e}");
        }
    }

    #[test]
    fn the_cookie_read_is_the_one_sought() {
        let mut headers = axum::http::HeaderMap::new();
        headers.insert(
            header::COOKIE,
            "autre=1; ont_session=abc; encore=2".parse().unwrap(),
        );
        assert_eq!(
            read_cookie(&headers, COOKIE_SESSION).as_deref(),
            Some("abc")
        );
        assert_eq!(read_cookie(&headers, "absent"), None);
    }

    /// L'adresse de retour est absolue et unique.
    ///
    /// Le fournisseur la recompare à l'octet : deux façons de la composer
    /// donneraient un `invalid_grant` dont le message ne dit pas laquelle des
    /// deux diffère.
    #[test]
    fn callback_url_is_absolute() {
        let r = return_url();
        assert!(r.starts_with("https://"), "{r}");
        assert!(r.ends_with("/fr/compte/retour"), "{r}");
        assert!(!r.contains("//fr"), "double barre : {r}");
    }

    #[test]
    fn encoding_protects_what_breaks_a_path() {
        assert_eq!(encode("a b"), "a%20b");
        assert_eq!(encode("https://x/y"), "https%3A%2F%2Fx%2Fy");
        assert_eq!(encode("openid email"), "openid%20email");
        assert_eq!(
            encode("Aa0-_.~"),
            "Aa0-_.~",
            "les signes sûrs passent tels quels"
        );
    }

    /// La route qui pose une session par passkey, et ses deux gardes contre la
    /// CSRF de connexion. Le faux backend accepte toute réponse : ce qui est
    /// éprouvé ici, c'est la porte, pas la cryptographie — elle vit au backend.
    mod passkey_sign_in_route {
        use super::*;
        use crate::application::ports::PasskeyError;
        use crate::domain::account::{PasskeySummary, Session};

        struct AcceptingBackend;

        #[async_trait::async_trait]
        impl Passkeys for AcceptingBackend {
            async fn sign_in_options(&self) -> Result<String, PasskeyError> {
                Ok("{}".into())
            }
            async fn sign_in(&self, _: &str) -> Result<Session, PasskeyError> {
                Ok(serde_json::from_value(serde_json::json!({
                    "access_token": "a",
                    "refresh_token": "r",
                    "expires_in": 3600,
                    "created": false,
                    "received_ms": 0,
                }))
                .expect("une session de test"))
            }
            async fn add_options(&self, _: &str, _: &str) -> Result<String, PasskeyError> {
                Ok("{}".into())
            }
            async fn add(&self, _: &str, _: &str) -> Result<(), PasskeyError> {
                Ok(())
            }
            async fn list(&self, _: &str) -> Result<Vec<PasskeySummary>, PasskeyError> {
                Ok(Vec::new())
            }
            async fn remove(&self, _: &str, _: &str) -> Result<(), PasskeyError> {
                Ok(())
            }
        }

        async fn status_and_cookie(
            origin: Option<&str>,
            content_type: &str,
        ) -> (StatusCode, Option<String>) {
            let mut headers = HeaderMap::new();
            if let Some(origin) = origin {
                headers.insert(header::ORIGIN, origin.parse().unwrap());
            }
            headers.insert(header::CONTENT_TYPE, content_type.parse().unwrap());
            let response = passkey_sign_in(
                State(Arc::new(AcceptingBackend) as Arc<dyn Passkeys>),
                headers,
                "{}".to_string(),
            )
            .await;
            let cookie = response
                .headers()
                .get(header::SET_COOKIE)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string);
            (response.status(), cookie)
        }

        #[tokio::test]
        async fn without_the_site_origin_no_session_is_opened() {
            for origin in [
                None,
                Some("https://evil.example"),
                Some("https://labibleont.com"),
            ] {
                let (status, cookie) = status_and_cookie(origin, "application/json").await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{origin:?}");
                assert!(cookie.is_none());
            }
        }

        /// Un formulaire d'un autre site n'envoie pas de JSON.
        #[tokio::test]
        async fn a_form_post_is_refused() {
            let (status, cookie) =
                status_and_cookie(Some(SITE_ORIGIN), "application/x-www-form-urlencoded").await;
            assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
            assert!(cookie.is_none());
        }

        /// The webapp's host signs in too (23 December 2026).
        #[tokio::test]
        async fn from_the_app_host_the_session_is_opened() {
            let (status, cookie) = status_and_cookie(Some(APP_ORIGIN), "application/json").await;
            assert_eq!(status, StatusCode::NO_CONTENT);
            assert!(cookie.is_some());
        }

        #[tokio::test]
        async fn from_the_site_the_session_is_opened_and_says_passkey() {
            let (status, cookie) = status_and_cookie(Some(SITE_ORIGIN), "application/json").await;
            assert_eq!(status, StatusCode::NO_CONTENT);
            let cookie = cookie.expect("un cookie de session");
            assert!(cookie.contains("HttpOnly") && cookie.contains("Secure"));
            // `encode` échappe tout sauf les non-réservés : la marque se lit
            // sous sa forme échappée, `%22provider%22%3A%22passkey%22`.
            assert!(
                cookie.contains(&encode(r#""provider":"passkey""#)),
                "{cookie}"
            );
        }
    }
}
