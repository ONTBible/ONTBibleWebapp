//! Le compte du lecteur — ce qu'il est, et ce qui le prouve.
//!
//! ## Le site ne signe rien lui-même
//!
//! L'échange du code d'autorisation contre une session est fait par le
//! **backend de l'app**, qui détient les secrets clients. Le site ne fait que
//! conduire le lecteur chez le fournisseur, recevoir le code au retour, et le
//! passer au backend.
//!
//! C'est ce qui permet aux deux plateformes de partager un compte : le lecteur
//! qui a surligné sur son iPhone retrouve ses surlignages ici, parce que c'est
//! le même serveur qui a délivré les deux sessions.
//!
//! ## Ce module ne connaît ni réseau ni horloge
//!
//! Il décrit ce qu'est une session et quand elle est périmée — en recevant
//! l'instant plutôt qu'en le lisant. C'est ce qui le rend éprouvable sans
//! attendre une heure.

use serde::{Deserialize, Serialize};

/// Chez qui le lecteur prouve son identité.
///
/// ## L'ordre des variantes n'est pas l'ordre d'affichage
///
/// Celui-ci est l'ordre dans lequel les trois ont été **branchés** : Google
/// d'abord, seul dont le client était déjà en « Application Web » chez le
/// backend, donc le seul qui ne demandait qu'une adresse de retour de plus.
/// Apple exigeait un Services ID, GitHub une adresse de retour de plus sur son
/// application existante.
///
/// C'est de l'histoire, et elle ne décide de rien à l'écran : voir
/// [`Provider::all`], qui porte l'ordre d'affichage et sa raison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Provider {
    Google,
    Apple,
    Github,
}

impl Provider {
    /// Le nom que le backend attend dans son chemin — `/auth/{ce nom}`.
    ///
    /// Repris tel quel de `Provider::parse` côté backend. Une divergence ici
    /// donnerait un `UnknownProvider`, c'est-à-dire une connexion qui échoue
    /// sans que le lecteur puisse rien y faire.
    pub fn key(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::Apple => "apple",
            Self::Github => "github",
        }
    }

    /// Ce qu'on écrit sur le bouton.
    pub fn name(self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::Apple => "Apple",
            Self::Github => "GitHub",
        }
    }

    /// Le fournisseur désigné par une clé, ou rien.
    ///
    /// Rien plutôt qu'une erreur : cette clé vient d'une adresse, donc de
    /// l'extérieur. Un chemin bricolé mène à une page qui le dit, pas à une
    /// panne.
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "google" => Some(Self::Google),
            "apple" => Some(Self::Apple),
            "github" => Some(Self::Github),
            _ => None,
        }
    }

    /// Tous, **dans l'ordre d'affichage** — celui de l'app.
    ///
    /// `AuthProvider.allCases` là-bas, et son commentaire dit pourquoi Apple
    /// ouvre : *« la revue App Store l'exige dès qu'un autre fournisseur tiers
    /// est proposé. Ce n'est pas une préférence, c'est une règle de
    /// publication. »*
    ///
    /// **Cette règle ne s'applique pas ici** — un site n'est relu par
    /// personne —, et l'ordre est quand même le sien. C'est une demande de
    /// l'auteur du 29 septembre 2026, et elle se tient : un lecteur qui passe
    /// du téléphone au site doit retrouver ses boutons à la même place. Un
    /// ordre différent sur les deux écrans se lit comme deux produits.
    ///
    /// Le site portait Google en tête, et c'était l'ordre du **branchement**
    /// recopié dans l'affichage — un accident d'implémentation devenu une
    /// composition.
    pub fn all() -> [Self; 3] {
        [Self::Apple, Self::Google, Self::Github]
    }

    /// Vrai quand le flux exige un vérificateur PKCE.
    ///
    /// Apple n'en veut pas — son flux natif s'en passe, et le backend le note :
    /// « le vérificateur PKCE, pour Google et GitHub. Absent pour Apple ». En
    /// envoyer un là où il n'est pas attendu fait échouer l'échange.
    pub fn requires_pkce(self) -> bool {
        !matches!(self, Self::Apple)
    }
}

/// Une passkey telle que « Vous » la liste — ce que le backend en rend
/// (`GET /passkeys`). La clé et le compteur ne quittent pas le serveur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasskeySummary {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    #[serde(default)]
    pub last_used_at: Option<i64>,
}

/// Ce que le backend rend après un échange réussi.
///
/// Les noms des champs sont ceux du backend, à la lettre : c'est du JSON qui
/// traverse, et un `refreshToken` au lieu de `refresh_token` donnerait une
/// désérialisation qui échoue là où tout semble juste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    /// Durée de vie du jeton d'accès, en secondes. Une heure côté backend.
    pub expires_in: i64,
    /// **Vrai si le compte vient d'être créé** — pas un horodatage.
    ///
    /// Le site le lisait en `i64`, « l'instant de création en millisecondes ».
    /// C'était faux depuis le début, et le backend le dit noir sur blanc :
    /// « Vrai si le compte vient d'être créé — le client peut alors proposer de
    /// téléverser les annotations déjà prises hors ligne. »
    ///
    /// Le coût n'a pas été une valeur bizarre : `serde` refusait tout le corps,
    /// et **toute connexion échouait** sur `BrokenContract` — c'est-à-dire, à
    /// l'écran, « quelque chose s'est mal passé de notre côté ». La connexion
    /// avait réussi chez le fournisseur *et* chez le backend ; seule la lecture
    /// de la réponse tombait.
    pub created: bool,
    /// L'instant où **ce site** a reçu la session, en millisecondes.
    ///
    /// Le backend ne l'envoie pas — il donne `expires_in`, une durée, qui ne
    /// veut rien dire sans l'instant d'où on la compte. C'est donc au client de
    /// le noter, et `BackendAccounts::read` le fait au seul endroit où toutes
    /// les réponses passent.
    ///
    /// `#[serde(default)]` pour deux raisons : le corps du backend ne le porte
    /// pas, et il doit pouvoir être relu du cookie où le site l'a écrit.
    #[serde(default)]
    #[serde(rename = "recu_ms")]
    pub received_ms: i64,
    /// **The provider the reader signed in with** — `apple`, `google`,
    /// `github` — recorded by this site at the OAuth return.
    ///
    /// Gloire, 10 December 2026, about the identity card at the top of the
    /// account sheet: the app shows the provider's logo and name under the
    /// handle (« Apple »), the site could not — it never knew. The backend does
    /// not send it, and the profile deliberately carries no provider identifier.
    /// The callback knows it, though: it is the key of the start cookie.
    ///
    /// Like `received_ms`, it belongs to the site alone: `default` because the
    /// backend body never carries it, and so that a cookie written before this
    /// field reads back as « unknown » instead of failing — failing would sign
    /// every reader out. It is **carried over** at renewal, where a fresh
    /// session comes from the backend without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// **The address the provider gave**, when it gave one — the backend's own
    /// field, under its own wire name.
    ///
    /// The backend's contract, in its words: « on la rend, on ne la garde
    /// pas » — it identifies the account by the provider's `subject`, never by
    /// this address, which changes or is masked (Apple offers a relay). It is
    /// there to tell the reader *which account* they are signed in with: the
    /// third line of the identity card, as in the app (`session.email`).
    ///
    /// **Absent at refresh**, where the backend did not ask the provider again,
    /// « le client conserve alors celle qu'il avait » — hence the carry-over in
    /// `refresh_session`, the same as for `provider`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

impl Session {
    /// Vrai quand le jeton d'accès ne vaut plus rien à cet instant.
    ///
    /// ## La marge de soixante secondes n'est pas de la prudence
    ///
    /// Entre le moment où l'on juge un jeton valide et celui où le backend le
    /// reçoit, il y a un aller-retour réseau. Un jeton qui expire dans deux
    /// secondes passerait le test ici et serait refusé là-bas — et l'erreur
    /// serait un `401` qu'on prendrait pour une déconnexion.
    ///
    /// Une minute est plus longue que n'importe quel appel, et vingt fois plus
    /// courte que la durée de vie du jeton.
    pub fn expired(&self, now_ms: i64) -> bool {
        const MARGIN_MS: i64 = 60_000;
        now_ms + MARGIN_MS >= self.end_ms()
    }

    /// L'instant, en millisecondes, où le jeton cesse d'être utilisable.
    pub fn end_ms(&self) -> i64 {
        self.received_ms + self.expires_in * 1_000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(received_ms: i64, expires_in: i64) -> Session {
        Session {
            access_token: "a".into(),
            refresh_token: "r".into(),
            expires_in,
            created: false,
            received_ms,
            provider: None,
            email: None,
        }
    }

    /// The provider survives the cookie, and a cookie written **before** the
    /// field existed still reads — as « unknown », never as an error. An error
    /// would sign out every reader at the deploy.
    #[test]
    fn the_provider_round_trips_and_old_cookies_still_read() {
        let mut session: Session = serde_json::from_str(
            r#"{"access_token":"a","refresh_token":"r","expires_in":3600,"created":false}"#,
        )
        .expect("a backend body without provider reads");
        assert_eq!(session.provider, None);
        assert_eq!(session.email, None);

        // The sign-in body carries the address; it must land in the field.
        let signed_in: Session = serde_json::from_str(
            r#"{"access_token":"a","refresh_token":"r","expires_in":3600,"created":true,"email":"g@exemple.fr"}"#,
        )
        .expect("a sign-in body with an address reads");
        assert_eq!(signed_in.email.as_deref(), Some("g@exemple.fr"));

        session.provider = Some("apple".to_string());
        session.email = Some("lecteur@privaterelay.appleid.com".to_string());
        let cookie = serde_json::to_string(&session).expect("serialises");
        let back: Session = serde_json::from_str(&cookie).expect("reads back");
        assert_eq!(back.provider.as_deref(), Some("apple"));
        assert_eq!(
            back.email.as_deref(),
            Some("lecteur@privaterelay.appleid.com")
        );

        // None is not written at all: an old reader of the cookie, should one
        // remain somewhere, never sees a key it does not know.
        session.provider = None;
        session.email = None;
        let cookie = serde_json::to_string(&session).expect("serialises");
        assert!(!cookie.contains("provider"));
        assert!(!cookie.contains("email"));
    }

    #[test]
    fn keys_are_the_backends() {
        for f in Provider::all() {
            assert_eq!(Provider::from_key(f.key()), Some(f));
        }
        assert_eq!(Provider::from_key("facebook"), None);
        assert_eq!(Provider::from_key(""), None);
    }

    #[test]
    fn only_apple_goes_without_pkce() {
        assert!(Provider::Google.requires_pkce());
        assert!(Provider::Github.requires_pkce());
        assert!(
            !Provider::Apple.requires_pkce(),
            "le backend dit « absent pour Apple » — en envoyer un ferait échouer l'échange"
        );
    }

    /// Un jeton d'une heure est périmé une minute avant l'heure.
    ///
    /// La marge est le cœur du test : sans elle, un jeton jugé valide ici
    /// arriverait expiré au backend, et le `401` se lirait comme une
    /// déconnexion.
    #[test]
    fn margin_expires_before_deadline() {
        let s = session(1_000_000, 3600);
        assert!(!s.expired(1_000_000), "neuf à la création");
        assert!(!s.expired(1_000_000 + 3_500_000), "encore bon à 3 500 s");
        assert!(
            s.expired(1_000_000 + 3_541_000),
            "à 59 secondes de l'échéance, on renouvelle déjà"
        );
        assert!(s.expired(1_000_000 + 3_600_000), "à l'échéance");
        assert!(s.expired(i64::MAX / 2), "bien après");
    }

    /// Une session de durée nulle ou négative est périmée d'emblée.
    ///
    /// Le backend n'en produit pas, mais ce qui traverse un réseau se lit comme
    /// venant de l'extérieur : une durée absurde doit conduire à renouveler,
    /// jamais à faire confiance.
    #[test]
    fn absurd_duration_expires_immediately() {
        assert!(session(1_000, 0).expired(1_000));
        assert!(session(1_000, -3600).expired(1_000));
    }
}

/// L'accord avec le backend sur le champ `origine`.
///
/// Il décide quelle identité le backend présente au fournisseur — App ID pour le
/// flux natif, Services ID pour le web. Une valeur qui ne serait plus reconnue
/// ferait présenter la mauvaise, et Apple rendrait `invalid_grant` : une erreur
/// qui parle du **code**, donc qui désigne le mauvais coupable.
#[cfg(all(test, feature = "ssr"))]
mod contract {
    /// Le backend connaît toujours `origine`, et « web » y reste une valeur.
    ///
    /// Se tait si le dépôt voisin n'est pas là — un test d'accord ne peut pas
    /// exiger la présence de ce avec quoi il accorde.
    /// ## `Session` vit dans `application/mod.rs`, pas dans `interface/`
    ///
    /// L'épreuve d'à côté lit `interface/mod.rs` — le bon fichier pour
    /// l'**entrée** de la route. Mais ce que le backend *rend* est décrit dans
    /// `application/mod.rs`, et aucune garde ne le regardait.
    ///
    /// Le prix a été exact : `created` y est un **booléen** — « vrai si le
    /// compte vient d'être créé » — et le site le lisait en `i64`, « l'instant
    /// de création en millisecondes ». `serde` refusait alors tout le corps, et
    /// **toute connexion échouait** après avoir réussi chez le fournisseur et
    /// chez le backend.
    ///
    /// Une garde qui lit la bonne source dans le mauvais fichier passe au vert
    /// exactement comme une garde qui lit la bonne : c'est ce qui la rend pire
    /// qu'une garde absente.
    #[test]
    fn backend_session_has_the_types_we_assume() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ONTBibleApp/backend/src/application/mod.rs"
        );
        let Ok(source) = std::fs::read_to_string(path) else {
            return;
        };
        let Some(block) = source
            .split("pub struct Session {")
            .nth(1)
            .and_then(|remainder| remainder.split('}').next())
        else {
            panic!("`pub struct Session` introuvable dans application/mod.rs");
        };
        // On relève la source plutôt que de la redire : c'est tout l'objet.
        for (champ, expected) in [
            ("access_token", "String"),
            ("refresh_token", "String"),
            ("expires_in", "i64"),
            ("created", "bool"),
            ("email", "Option<String>"),
        ] {
            let line = block
                .lines()
                .find(|l| l.trim_start().starts_with(&format!("pub {champ}:")))
                .unwrap_or_else(|| panic!("le backend ne porte plus de champ `{champ}`"));
            assert!(
                line.contains(expected),
                "le backend écrit `{}` là où le site attend `{expected}` — \
                 une désérialisation qui échoue fait échouer *toute* connexion",
                line.trim()
            );
        }
        // `received_ms` est au site seul : le backend ne l'envoie pas, et il ne
        // doit pas apparaître chez lui sous peine de vouloir dire autre chose.
        assert!(
            !block.contains("recu_ms"),
            "le backend a pris un champ `recu_ms` — il faut alors décider lequel fait foi"
        );
        // Same for `provider`: the site writes it, and a backend field of the
        // same name would fill it with whatever *it* means by the word.
        assert!(
            !block.contains("pub provider"),
            "the backend now has a `provider` field — decide which one is authoritative"
        );
    }

    #[test]
    fn backend_always_knows_the_origin() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ONTBibleApp/backend/src/interface/mod.rs"
        );
        let Ok(source) = std::fs::read_to_string(path) else {
            return;
        };
        // Tant que le champ n'est pas fusionné chez lui, il ignore ce qu'on
        // envoie — aucun `deny_unknown_fields` sur `SignInBody`. Le test ne
        // rougit donc pas avant l'heure, il attend.
        if !source.contains("origine") {
            return;
        }
        assert!(
            source.contains("\"webapp\"") || source.contains("Webapp"),
            "le backend connaît `origine` mais « webapp » n'y paraît plus : le \
             site enverrait une valeur qu'il ne reconnaît pas, et présenterait \
             la mauvaise identité au fournisseur"
        );
    }

    /// Aucun `deny_unknown_fields` sur le corps de connexion.
    ///
    /// C'est ce qui permet au site d'envoyer `origine` **avant** que le backend
    /// ne le connaisse — serde l'ignore. Le jour où quelqu'un l'ajoute par
    /// hygiène, tout envoi du site échouerait d'un coup, et le message parlerait
    /// d'un champ inconnu sans dire lequel des deux dépôts a bougé.
    #[test]
    fn sign_in_body_tolerates_an_extra_field() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ONTBibleApp/backend/src/interface/mod.rs"
        );
        let Ok(source) = std::fs::read_to_string(path) else {
            return;
        };
        let body = source
            .split("struct SignInBody")
            .nth(1)
            .and_then(|remainder| remainder.split('}').next())
            .unwrap_or("");
        assert!(
            !source
                .split("struct SignInBody")
                .next()
                .unwrap_or("")
                .lines()
                .rev()
                .take(3)
                .any(|l| l.contains("deny_unknown_fields")),
            "un `deny_unknown_fields` est apparu sur `SignInBody` : le site \
             envoie `origine`, et tous ses envois échoueraient"
        );
        assert!(!body.is_empty(), "SignInBody doit exister côté backend");
    }
}
