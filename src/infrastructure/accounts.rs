//! Le compte, réalisé — PKCE d'un côté, le backend de l'app de l'autre.

use base64::Engine;
use sha2::{Digest, Sha256};

use crate::application::ports::{AccountError, Accounts, PasskeyError};
use crate::domain::account::{PasskeySummary, Provider, Session};

/// Un vérificateur PKCE et le défi qui en dérive.
///
/// ## Ce que PKCE empêche, et pourquoi le site en a besoin
///
/// Le code d'autorisation traverse le **navigateur du lecteur** : il apparaît
/// dans une barre d'adresse, dans un historique, dans les journaux d'un proxy.
/// Sans PKCE, quiconque l'intercepte avant nous peut l'échanger.
///
/// Avec, le code ne vaut que présenté avec le vérificateur — un secret que seul
/// celui qui a **commencé** le flux détient, et qui n'a jamais quitté le
/// serveur.
///
/// ## Trois détails de forme, et chacun casse l'échange
///
/// **`S256`, pas `plain`.** On envoie l'empreinte à l'aller, le secret au
/// retour. Envoyer le secret des deux côtés annulerait tout l'exercice.
///
/// **base64url, pas base64.** `+` et `/` deviennent `-` et `_` : les deux
/// premiers ont un sens dans une URL, et un `+` y devient une espace.
///
/// **Sans remplissage.** La spécification l'interdit, et un `=` laissé en place
/// fait refuser l'échange par un message qui parle de code invalide — donc qui
/// désigne le mauvais coupable.
#[derive(Debug, Clone)]
pub struct Pkce {
    /// Le secret, gardé côté serveur jusqu'au retour.
    pub verifier: String,
    /// Son empreinte, envoyée au fournisseur à l'aller.
    pub challenge: String,
}

impl Pkce {
    /// Un vérificateur neuf, tiré au hasard.
    ///
    /// Quatre-vingt-seize octets — au-dessus des quarante-trois signes minimum
    /// de la spécification, et sous les cent vingt-huit maximum une fois
    /// encodés. Le tirage vient du système, pas d'une graine : un vérificateur
    /// prévisible ne protège de rien.
    #[expect(
        clippy::new_without_default,
        reason = "un vérificateur PKCE est tiré au hasard : `Pkce::default()` laisserait croire à une valeur neutre"
    )]
    pub fn new() -> Self {
        use rand::RngCore;
        let mut bytes = [0u8; 96];
        rand::thread_rng().fill_bytes(&mut bytes);

        let verifier = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
        let digest = Sha256::digest(verifier.as_bytes());
        let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest);

        Self {
            verifier,
            challenge,
        }
    }
}

/// Le backend de l'app, joint par HTTP.
///
/// ## Pourquoi le site n'échange pas lui-même
///
/// Les secrets clients vivent dans la Lambda du backend, et doivent y rester :
/// les dupliquer ici ferait **deux endroits à faire tourner** le jour d'une
/// rotation, et l'un des deux serait oublié.
///
/// Ce n'est pas seulement de l'hygiène : c'est aussi ce qui donne un compte
/// **unique** aux deux plateformes. Le lecteur qui a surligné sur son iPhone
/// retrouve ses surlignages ici parce que c'est le même serveur qui a délivré
/// les deux sessions.
pub struct BackendAccounts {
    client: reqwest::Client,
    root: String,
}

impl BackendAccounts {
    /// `root` est l'origine du backend, sans barre finale — l'adresse
    /// `execute-api` aujourd'hui, `api.ontbible.com` le jour où elle servira.
    pub fn new(root: impl Into<String>) -> Self {
        Self {
            // Un délai borné, et court. Une Lambda de site qui attend un
            // backend muet finit par dépasser son propre délai d'exécution : le
            // lecteur reçoit alors une erreur de passerelle, sans page et sans
            // explication. Dix secondes laissent le temps d'un démarrage à
            // froid — mesuré à 450 ms — et coupent avant que le site ne tombe.
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .expect("un client HTTP sans réglage exotique"),
            root: root.into(),
        }
    }

    /// Lit une réponse du backend, ou dit pourquoi elle n'en est pas une.
    ///
    /// Les trois cas du port se décident ici, et le partage est celui-ci : un
    /// `4xx` est un refus — le code est consommé, le jeton révoqué, rien ne
    /// sert de réessayer. Tout le reste est une indisponibilité.
    async fn read(response: reqwest::Response) -> Result<Session, AccountError> {
        let status = response.status();
        if status.is_client_error() {
            return Err(AccountError::Rejected);
        }
        if !status.is_success() {
            return Err(AccountError::Unavailable);
        }
        // ── L'instant de réception se pose ici, et nulle part ailleurs ────
        //
        // Le backend donne `expires_in`, une **durée**, qui ne veut rien dire
        // sans l'instant d'où on la compte. Le client doit donc le noter — et
        // ce point est le seul par lequel *toutes* les réponses passent,
        // ouverture comme renouvellement. Le poser dans l'appelant demanderait
        // de ne pas l'oublier deux fois.
        let mut session = response
            .json::<Session>()
            .await
            .map_err(|error| AccountError::BrokenContract(error.to_string()))?;
        session.received_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        Ok(session)
    }
}

#[async_trait::async_trait]
impl Accounts for BackendAccounts {
    async fn open(
        &self,
        provider: Provider,
        code: &str,
        redirect_uri: &str,
        verifier: Option<&str>,
    ) -> Result<Session, AccountError> {
        // Le corps est bâti à la main plutôt que par une structure : le backend
        // **omet** `code_verifier` pour Apple, et un `Option::None` sérialisé
        // en `null` n'est pas la même chose qu'une clé absente. Son
        // `#[serde(default)]` couvre la clé manquante, pas la clé nulle — c'est
        // le piège déjà rencontré sur `reference` et `verse` au §8 bis.
        // `origine: "webapp"` — le champ que le backend a ajouté le 27 août 2026
        // pour choisir entre deux identités chez un même fournisseur.
        //
        // ## Pourquoi il existe, et pourquoi il vaut « web » ici sans condition
        //
        // Apple accorde un code au **flux natif** contre l'App ID
        // `com.labibleont.ONT`, et au **flux web** contre un Services ID.
        // GitHub, lui, n'accepte qu'une adresse de retour par application : le
        // site a donc la sienne, avec son propre couple identifiant/secret.
        //
        // Le site est la webapp. On envoie donc toujours `"webapp"`, y
        // compris pour Google — que le backend ignore, son client « Application
        // Web » servant aux deux. Conditionner l'envoi au fournisseur ferait une
        // règle de plus à tenir d'accord avec la sienne, pour rien.
        //
        // **L'absence vaut `"app"` côté backend**, et c'est ce qui rend le champ
        // sûr : les versions installées de l'app ne l'envoient pas et ne le
        // pourront jamais rétroactivement. Un défaut à « webapp » les casserait
        // toutes.
        //
        // La valeur est **`webapp`** et non `web`, choisie par Gloire : c'est le
        // nom du dépôt — `ONTBibleWebapp` — et celui du Services ID Apple,
        // `com.labibleont.ont.webapp`. Un troisième mot pour la même chose
        // aurait fait chercher lequel des trois fait foi.
        let mut body = serde_json::json!({
            "code": code,
            "redirect_uri": redirect_uri,
            "origine": "webapp",
        });
        if let Some(v) = verifier {
            body["code_verifier"] = serde_json::Value::String(v.to_string());
        }

        let response = self
            .client
            .post(format!("{}/auth/{}", self.root, provider.key()))
            .json(&body)
            .send()
            .await
            .map_err(|_| AccountError::Unavailable)?;

        Self::read(response).await
    }

    async fn refresh(&self, token: &str) -> Result<Session, AccountError> {
        let response = self
            .client
            .post(format!("{}/auth/refresh", self.root))
            .json(&serde_json::json!({ "refresh_token": token }))
            .send()
            .await
            .map_err(|_| AccountError::Unavailable)?;

        Self::read(response).await
    }
}

/// Les passkeys, sur le même backend et le même client que les connexions.
#[async_trait::async_trait]
impl crate::application::ports::Passkeys for BackendAccounts {
    async fn sign_in_options(&self) -> Result<String, PasskeyError> {
        let response = self
            .client
            .post(format!("{}/auth/passkey/login/start", self.root))
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|_| PasskeyError::Unavailable)?;
        passkey_text(response).await
    }

    async fn sign_in(&self, credential: &str) -> Result<Session, PasskeyError> {
        let response = self
            .client
            .post(format!("{}/auth/passkey/login/finish", self.root))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(credential.to_string())
            .send()
            .await
            .map_err(|_| PasskeyError::Unavailable)?;
        Self::read(response).await.map_err(|error| match error {
            AccountError::Rejected => PasskeyError::Rejected,
            AccountError::Unavailable => PasskeyError::Unavailable,
            AccountError::BrokenContract(why) => PasskeyError::BrokenContract(why),
        })
    }

    async fn add_options(&self, token: &str, display_name: &str) -> Result<String, PasskeyError> {
        let response = self
            .client
            .post(format!("{}/auth/passkey/register/start", self.root))
            .header(reqwest::header::AUTHORIZATION, BackendSync::bearer(token))
            .json(&serde_json::json!({ "display_name": display_name }))
            .send()
            .await
            .map_err(|_| PasskeyError::Unavailable)?;
        passkey_text(response).await
    }

    async fn add(&self, token: &str, credential: &str) -> Result<(), PasskeyError> {
        let response = self
            .client
            .post(format!("{}/auth/passkey/register/finish", self.root))
            .header(reqwest::header::AUTHORIZATION, BackendSync::bearer(token))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(credential.to_string())
            .send()
            .await
            .map_err(|_| PasskeyError::Unavailable)?;
        passkey_text(response).await.map(|_| ())
    }

    async fn list(&self, token: &str) -> Result<Vec<PasskeySummary>, PasskeyError> {
        let response = self
            .client
            .get(format!("{}/passkeys", self.root))
            .header(reqwest::header::AUTHORIZATION, BackendSync::bearer(token))
            .send()
            .await
            .map_err(|_| PasskeyError::Unavailable)?;
        let text = passkey_text(response).await?;
        serde_json::from_str(&text).map_err(|error| PasskeyError::BrokenContract(error.to_string()))
    }

    async fn remove(&self, token: &str, id: &str) -> Result<(), PasskeyError> {
        // L'identifiant est du base64url : rien à échapper dans un chemin.
        let response = self
            .client
            .delete(format!("{}/passkeys/{id}", self.root))
            .header(reqwest::header::AUTHORIZATION, BackendSync::bearer(token))
            .send()
            .await
            .map_err(|_| PasskeyError::Unavailable)?;
        passkey_text(response).await.map(|_| ())
    }
}

/// Le corps d'une réponse de passkey, ou ce que son statut veut dire.
async fn passkey_text(response: reqwest::Response) -> Result<String, PasskeyError> {
    match response.status() {
        reqwest::StatusCode::UNAUTHORIZED => return Err(PasskeyError::Rejected),
        reqwest::StatusCode::FORBIDDEN => return Err(PasskeyError::SignInAgain),
        status if !status.is_success() => return Err(PasskeyError::Unavailable),
        _ => {}
    }
    response
        .text()
        .await
        .map_err(|error| PasskeyError::BrokenContract(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le défi est l'empreinte du vérificateur, encodée comme la spécification
    /// l'exige.
    ///
    /// Le vecteur vient de la RFC 7636, annexe B — c'est le seul cas dont on
    /// connaisse la réponse d'avance, et c'est donc le seul qui vaille pour
    /// éprouver l'encodage.
    #[test]
    fn challenge_follows_rfc_7636() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let digest = Sha256::digest(verifier.as_bytes());
        let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest);
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    /// Un vérificateur neuf tient dans les bornes, et ne se répète pas.
    ///
    /// Les bornes viennent de la spécification : entre 43 et 128 signes. En
    /// dessous, le secret est trop court pour protéger ; au-dessus, des
    /// fournisseurs refusent.
    #[test]
    fn new_verifier_is_conformant_and_unique() {
        let a = Pkce::new();
        let b = Pkce::new();

        assert!(
            (43..=128).contains(&a.verifier.len()),
            "{} signes, hors des bornes de la RFC",
            a.verifier.len()
        );
        assert_ne!(a.verifier, b.verifier, "deux tirages identiques");
        assert_ne!(a.challenge, b.challenge);
    }

    /// Ni remplissage, ni signe qui change de sens dans une adresse.
    ///
    /// Un `=` fait refuser l'échange ; un `+` devient une espace dans une chaîne
    /// de requête ; un `/` y ouvre un segment. Les trois donnent le même
    /// symptôme — un message qui parle de code invalide, donc qui désigne le
    /// mauvais coupable.
    #[test]
    fn encoding_carries_nothing_that_breaks_a_path() {
        for _ in 0..32 {
            let p = Pkce::new();
            for string in [&p.verifier, &p.challenge] {
                assert!(!string.contains('='), "remplissage laissé : {string}");
                assert!(!string.contains('+'), "un + devient une espace : {string}");
                assert!(!string.contains('/'), "un / ouvre un segment : {string}");
            }
        }
    }
}

// ───────────────────────── la synchronisation ─────────────────────────────────

use crate::application::ports::{PullResult, Syncing};
use crate::domain::highlight::Highlight;

/// La synchronisation, chez le backend de l'app.
///
/// Le même client HTTP que les comptes, et pour la même raison : c'est le
/// serveur du site qui parle au backend, jamais le navigateur. Le jeton reste
/// dans le cookie `HttpOnly`, donc hors de portée de tout script.
pub struct BackendSync {
    client: reqwest::Client,
    root: String,
}

impl BackendSync {
    pub fn new(root: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .expect("un client HTTP sans réglage exotique"),
            root: root.into(),
        }
    }

    /// L'en-tête d'authentification, **exactement** comme le backend l'attend.
    ///
    /// Son `strip_prefix("Bearer ")` est sensible à la casse et exige l'espace
    /// unique : `bearer x` échoue, `Bearer  x` aussi. Et l'échec est un `401`
    /// dont le message est volontairement pauvre — le backend l'assume :
    /// « détailler pourquoi une authentification échoue renseigne surtout celui
    /// qui cherche à la contourner ». On ne saura donc pas que c'est l'espace.
    pub(crate) fn bearer(token: &str) -> String {
        format!("Bearer {token}")
    }
}

#[async_trait::async_trait]
impl Syncing for BackendSync {
    async fn pull(&self, token: &str, since: Option<i64>) -> Result<PullResult, AccountError> {
        let mut url = format!("{}/sync", self.root);
        if let Some(when) = since {
            url.push_str(&format!("?since={when}"));
        }

        let response = self
            .client
            .get(url)
            .header(reqwest::header::AUTHORIZATION, Self::bearer(token))
            .send()
            .await
            .map_err(|_| AccountError::Unavailable)?;

        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(AccountError::Rejected);
        }
        if !status.is_success() {
            return Err(AccountError::Unavailable);
        }
        response
            .json::<PullResult>()
            .await
            .map_err(|error| AccountError::BrokenContract(error.to_string()))
    }

    async fn push(
        &self,
        token: &str,
        highlights: &[Highlight],
        position: Option<&crate::domain::highlight::Position>,
        profile: Option<&crate::domain::profile::Profile>,
    ) -> Result<(), AccountError> {
        // La position est **omise**, jamais mise à `null`.
        //
        // Le backend la déclare `Option` avec `#[serde(default)]` : une clé
        // absente vaut « rien à changer ». Un `null` explicite passerait aussi —
        // `Option` le lit — mais la clé absente est ce que fait l'app, et deux
        // clients qui envoient deux formes pour la même intention finissent par
        // découvrir que l'une des deux ne marchait pas.
        let mut body = serde_json::json!({ "highlights": highlights });
        if let Some(p) = position {
            body["position"] = serde_json::to_value(p).unwrap_or(serde_json::Value::Null);
        }
        // Le profil suit la même règle que la position : omis, jamais `null`.
        if let Some(p) = profile {
            body["profil"] = serde_json::to_value(p).unwrap_or(serde_json::Value::Null);
        }

        let response = self
            .client
            .put(format!("{}/sync", self.root))
            .header(reqwest::header::AUTHORIZATION, Self::bearer(token))
            .json(&body)
            .send()
            .await
            .map_err(|_| AccountError::Unavailable)?;

        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(AccountError::Rejected);
        }
        // `204 No Content` : on ne lit pas le corps, il n'y en a pas. En
        // attendre du JSON ferait échouer un envoi qui a réussi.
        if status.is_success() {
            Ok(())
        } else {
            Err(AccountError::Unavailable)
        }
    }
}

#[cfg(test)]
mod sync_tests {
    use super::*;

    /// L'en-tête est celui que le backend sait lire.
    ///
    /// Son `strip_prefix` exige la capitale et l'espace unique, et son `401` ne
    /// dit pas lequel des deux manque. Un test vaut mieux qu'une relecture.
    #[test]
    fn bearer_has_exact_form() {
        let e = BackendSync::bearer("abc.def.ghi");
        assert_eq!(e, "Bearer abc.def.ghi");
        assert!(e.starts_with("Bearer "), "capitale et espace unique");
        assert!(
            !e.starts_with("bearer"),
            "le backend est sensible à la casse"
        );
        assert!(
            !e.contains("  "),
            "un espace en trop suffit à faire échouer"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────

/// Le registre des droits, lu chez le backend.
///
/// Même client, même raison que les deux au-dessus : c'est le **serveur du
/// site** qui parle au backend. Le jeton ne quitte jamais le cookie `HttpOnly`,
/// donc aucun script de page ne peut l'atteindre — et personne ne peut appeler
/// `/administration/droits` depuis une console de navigateur en reprenant la
/// session de quelqu'un d'autre.
pub struct BackendAdministration {
    client: reqwest::Client,
    root: String,
}

impl BackendAdministration {
    pub fn new(root: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .expect("un client HTTP sans réglage exotique"),
            root: root.into(),
        }
    }
}

#[async_trait::async_trait]
impl crate::application::ports::Administration for BackendAdministration {
    async fn registry(
        &self,
        token: &str,
    ) -> Result<
        Vec<crate::domain::administration::RegistrySubject>,
        crate::application::ports::AdministrationError,
    > {
        use crate::application::ports::AdministrationError as Error;

        #[derive(serde::Deserialize)]
        struct Body {
            #[serde(rename = "sujets")]
            subjects: Vec<crate::domain::administration::RegistrySubject>,
        }

        let response = self
            .client
            .get(format!("{}/administration/droits", self.root))
            .header(reqwest::header::AUTHORIZATION, BackendSync::bearer(token))
            .send()
            .await
            .map_err(|_| Error::Unavailable)?;

        // **Les deux refus ne se replient pas l'un sur l'autre.** Le backend
        // les sépare exprès ; les confondre ici annulerait la distinction au
        // dernier mètre, et l'écran enverrait se reconnecter quelqu'un dont la
        // session est parfaite.
        match response.status() {
            reqwest::StatusCode::UNAUTHORIZED => return Err(Error::Rejected),
            reqwest::StatusCode::FORBIDDEN => return Err(Error::MissingRight),
            status if !status.is_success() => return Err(Error::Unavailable),
            _ => {}
        }

        response
            .json::<Body>()
            .await
            .map(|body| body.subjects)
            .map_err(|error| Error::BrokenContract(error.to_string()))
    }

    async fn set_rights(
        &self,
        token: &str,
        subject: &str,
        rights: &[String],
    ) -> Result<
        crate::domain::administration::RightsChange,
        crate::application::ports::AdministrationError,
    > {
        // The backend's field names, which are its contract.
        #[derive(serde::Serialize)]
        struct Body<'a> {
            #[serde(rename = "sujet")]
            subject: &'a str,
            #[serde(rename = "droits")]
            rights: &'a [String],
        }
        let response = self
            .client
            .put(format!("{}/administration/droits", self.root))
            .header(reqwest::header::AUTHORIZATION, BackendSync::bearer(token))
            .json(&Body { subject, rights })
            .send()
            .await
            .map_err(|_| crate::application::ports::AdministrationError::Unavailable)?;
        read_administration_response(response).await
    }

    async fn journal(
        &self,
        token: &str,
    ) -> Result<
        Vec<crate::domain::administration::JournalEntry>,
        crate::application::ports::AdministrationError,
    > {
        #[derive(serde::Deserialize)]
        struct Body {
            #[serde(rename = "entrees")]
            entries: Vec<crate::domain::administration::JournalEntry>,
        }
        let response = self
            .client
            .get(format!("{}/administration/journal", self.root))
            .header(reqwest::header::AUTHORIZATION, BackendSync::bearer(token))
            .send()
            .await
            .map_err(|_| crate::application::ports::AdministrationError::Unavailable)?;
        read_administration_response::<Body>(response)
            .await
            .map(|body| body.entries)
    }

    async fn my_rights(
        &self,
        token: &str,
    ) -> Result<Vec<String>, crate::application::ports::AdministrationError> {
        use crate::application::ports::AdministrationError as Error;

        // `account` voyage aussi ; on ne le lit pas. Un champ qu'on ne montre
        // pas n'a pas à traverser jusqu'à la page.
        #[derive(serde::Deserialize)]
        struct Body {
            #[serde(
                rename = "droits",
                deserialize_with = "crate::domain::administration::read_rights"
            )]
            rights: Vec<String>,
        }

        let response = self
            .client
            .get(format!("{}/droits", self.root))
            .header(reqwest::header::AUTHORIZATION, BackendSync::bearer(token))
            .send()
            .await
            .map_err(|_| Error::Unavailable)?;

        match response.status() {
            reqwest::StatusCode::UNAUTHORIZED => return Err(Error::Rejected),
            status if !status.is_success() => return Err(Error::Unavailable),
            _ => {}
        }

        response
            .json::<Body>()
            .await
            .map(|body| body.rights)
            .map_err(|error| Error::BrokenContract(error.to_string()))
    }
}

/// The four answers of an administration route, read the same way for each.
///
/// **422 carries a sentence for a person** — a subject the backend cannot
/// read, a key it does not know — and the screen shows it under the field.
/// The two refusals stay apart, as everywhere else in this module.
async fn read_administration_response<T: serde::de::DeserializeOwned>(
    response: reqwest::Response,
) -> Result<T, crate::application::ports::AdministrationError> {
    use crate::application::ports::AdministrationError as Error;
    match response.status() {
        reqwest::StatusCode::UNAUTHORIZED => Err(Error::Rejected),
        reqwest::StatusCode::FORBIDDEN => Err(Error::MissingRight),
        reqwest::StatusCode::UNPROCESSABLE_ENTITY => {
            #[derive(serde::Deserialize)]
            struct Refusal {
                error: String,
            }
            let why = response
                .json::<Refusal>()
                .await
                .map(|r| r.error)
                .unwrap_or_else(|_| "demande refusée par le serveur".to_string());
            Err(Error::Refused(why))
        }
        status if !status.is_success() => Err(Error::Unavailable),
        _ => response
            .json::<T>()
            .await
            .map_err(|error| Error::BrokenContract(error.to_string())),
    }
}
