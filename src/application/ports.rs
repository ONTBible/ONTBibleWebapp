//! Les ports — ce dont l'application a besoin, et rien de plus.
//!
//! Chaque trait est taillé au besoin d'un seul cas d'usage. C'est le `I` de
//! SOLID : un port large obligerait ses implémentations à porter des méthodes
//! dont personne ne se sert, et un faux de test à les inventer.

#[cfg(feature = "ssr")]
use std::sync::Arc;

#[cfg(feature = "ssr")]
use crate::domain::corpus::{Book, Chapter, Collection, LexiconSummary, Pronunciation};
use crate::domain::corpus::{LexiconEntry, Occurrence};
#[cfg(feature = "ssr")]
use crate::domain::lexicon::LexiconQuery;
use crate::domain::pool::DailyVerse;
#[cfg(feature = "ssr")]
use crate::domain::search::{Scope, SearchHit};

/// Savoir quel jour on est.
///
/// Le port ne rend ni une date ni une heure : un **numéro de jour**, compté
/// depuis le 1ᵉʳ janvier 1970. C'est tout ce dont le choix du verset a besoin,
/// et ça évite de faire entrer un type de date dans le domaine.
pub trait Clock: Send + Sync {
    fn day(&self) -> i64;
}

/// Accéder au vivier des versets du jour.
pub trait Pool: Send + Sync {
    fn verses(&self) -> &[DailyVerse];
}

/// The text exists, and could not be read this time.
///
/// Never to be confused with « absent »: the reader is told to try again, not
/// that nothing was ever written — and the page answers 503, not 404.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextUnavailable(pub String);

impl std::fmt::Display for TextUnavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "texte illisible — {}", self.0)
    }
}

impl std::error::Error for TextUnavailable {}

/// Accéder au corpus — la liseuse.
///
/// ## What is at hand, and what is fetched
///
/// The plan and the names answer at once. The text of a unit is fetched, so it
/// takes time and may fail — which is what `async` and `Result` say, on that
/// method and on no other. A page that only names things never waits.
#[cfg(feature = "ssr")]
#[async_trait::async_trait]
pub trait Corpus: Send + Sync {
    /// Le plan du corpus entier — les 70 livres, écrits ou non.
    ///
    /// Le sommaire cite tout : l'ampleur du chantier fait partie de ce que le
    /// site dit. Il ne porte pas le texte, seulement de quoi dresser la liste.
    fn table_of_contents(&self) -> &[Collection];

    /// Un livre et ses unités, sans leur texte. `None` s'il n'est pas écrit.
    fn book(&self, id: &str) -> Option<&Book>;

    /// Une unité avec son texte. `None` si le livre ne la porte pas.
    async fn chapter(
        &self,
        book: &str,
        unit: &str,
    ) -> Result<Option<Arc<Chapter>>, TextUnavailable>;
}

/// Accéder au lexique.
///
/// Un port distinct de [`Corpus`], et pas par purisme : une page de fiche n'a
/// aucun besoin du corpus, et une page de lecture aucun besoin du lexique.
/// Les fondre obligerait chaque faux de test à porter les deux.
#[cfg(feature = "ssr")]
#[async_trait::async_trait]
pub trait Lexicon: Send + Sync {
    /// Toutes les fiches, dans l'ordre de la liste, sans leur texte.
    fn entries(&self) -> &[LexiconSummary];

    /// The part of the list a reader is looking at, `length` entries at most.
    fn slice(&self, query: &LexiconQuery, length: usize) -> LexiconSlice;

    /// Une fiche par son lemme, et où le terme paraît dans le corpus.
    async fn entry(&self, lemma: &str) -> Result<Option<FullEntry>, TextUnavailable>;

    /// La feuille de prononciation, qui ouvre le lexique.
    ///
    /// **Sur ce port-ci et non sur [`Corpus`]** : c'est l'app qui l'a rangée
    /// là — `LexiconFeature` — et la raison tient. Elle ne parle pas du texte,
    /// elle parle de la façon de lire les mots que le lexique tient debout ;
    /// une page de lecture n'en a aucun besoin.
    fn pronunciation(&self) -> Option<&Pronunciation>;
}

/// A few screens of the lexicon, and what the rest of the list holds.
#[cfg(feature = "ssr")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexiconSlice {
    /// Every letter the filtered list has, not only those of this slice.
    pub letters: Vec<char>,
    /// The rank of the first entry in the filtered list.
    pub start: usize,
    /// How many entries the filtered list has.
    pub total: usize,
    pub entries: Vec<LexiconSummary>,
}

/// A lexicon entry with everything its page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullEntry {
    pub entry: LexiconEntry,
    pub occurrences: Vec<Occurrence>,
}

/// Chercher dans le corpus.
#[cfg(feature = "ssr")]
#[async_trait::async_trait]
pub trait Search: Send + Sync {
    /// Les meilleures trouvailles d'abord.
    async fn search(&self, query: &str, scope: Scope) -> Result<Vec<SearchHit>, TextUnavailable>;
}

/// Ce que le site sait demander au backend de l'app, à propos d'un compte.
///
/// ## Pourquoi un port, alors qu'il n'y a qu'une seule réalisation
///
/// Pour la même raison que `Pool` : **l'éprouver sans réseau**. Un flux
/// d'authentification a des cas qu'on ne peut pas provoquer chez un vrai
/// fournisseur — un code déjà consommé, un jeton de rafraîchissement révoqué,
/// un backend qui répond `500`. Ce sont précisément ceux où le site doit se
/// comporter correctement, et les seuls qu'on ne verra jamais en développement.
///
/// ## Le site ne détient aucun secret
///
/// L'échange du code contre une session est fait par le backend, qui garde les
/// secrets clients. Ce port ne transporte donc jamais qu'un code d'autorisation
/// — inutilisable seul — et des jetons déjà délivrés.
#[cfg(feature = "ssr")]
#[async_trait::async_trait]
pub trait Accounts: Send + Sync {
    /// Échange un code d'autorisation contre une session.
    ///
    /// `redirect_uri` doit être **exactement** celle envoyée au fournisseur à
    /// l'aller : il la recompare, et le moindre écart — un `/` final, un
    /// paramètre en plus — donne un `invalid_grant` dont le message ne dit pas
    /// lequel des deux diffère.
    async fn open(
        &self,
        provider: crate::domain::account::Provider,
        code: &str,
        redirect_uri: &str,
        verifier: Option<&str>,
    ) -> Result<crate::domain::account::Session, AccountError>;

    /// Rend une session neuve à partir d'un jeton de rafraîchissement.
    ///
    /// **Le jeton ne sert qu'une fois.** Le backend le révoque en le
    /// consommant : deux rafraîchissements concurrents avec le même jeton
    /// donnent une session et une déconnexion, pas deux sessions.
    async fn refresh(&self, token: &str) -> Result<crate::domain::account::Session, AccountError>;
}

/// Ce qui peut mal se passer, du point de vue du site.
///
/// Trois cas et pas davantage, parce que le site n'en distingue que trois dans
/// ce qu'il montre : on redemande de se connecter, on réessaie plus tard, ou on
/// dit que le service ne répond pas. Un catalogue plus fin serait une précision
/// que rien ne consommerait.
#[cfg(feature = "ssr")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountError {
    /// Le code ou le jeton n'est pas — ou n'est plus — valide. On reconnecte.
    Rejected,
    /// Le backend a répondu autre chose qu'un succès. On réessaie.
    Unavailable,
    /// La réponse n'avait pas la forme attendue. C'est une rupture de contrat,
    /// et elle se distingue des deux autres : elle ne se résout ni en
    /// reconnectant ni en réessayant, elle se corrige dans le code.
    BrokenContract(String),
}

#[cfg(feature = "ssr")]
impl std::fmt::Display for AccountError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rejected => write!(f, "la connexion a été refusée"),
            Self::Unavailable => write!(f, "le service de comptes ne répond pas"),
            Self::BrokenContract(what) => write!(f, "réponse inattendue du backend : {what}"),
        }
    }
}

/// Ce qui peut arriver avec une passkey.
///
/// Un type à part, pour la raison d'[`AdministrationError`] : un `403`
/// (« reconnexion requise ») n'est pas un `401`. Le premier veut une **vraie**
/// connexion avant d'ajouter une passkey ; rafraîchir la session n'y changerait
/// rien, et le replier sur « reconnecte-toi » ferait boucler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasskeyError {
    /// Passkey refusée, ou session absente.
    Rejected,
    /// Ajouter une passkey demande une connexion de moins de dix minutes.
    SignInAgain,
    /// Le backend n'a pas répondu, ou a répondu une panne. On réessaie.
    Unavailable,
    /// La réponse n'avait pas la forme attendue — ça se corrige dans le code.
    BrokenContract(String),
}

/// Les passkeys — ONTBibleApp#617.
///
/// Le site ne vérifie rien : il relaie. Les options et les réponses de
/// l'authentificateur passent **telles quelles**, en JSON, entre le navigateur
/// et le backend, qui seul vérifie. Le jeton, lui, ne quitte jamais le serveur
/// du site.
#[cfg(feature = "ssr")]
#[async_trait::async_trait]
pub trait Passkeys: Send + Sync {
    /// Les options d'une connexion par passkey (anonyme).
    async fn sign_in_options(&self) -> Result<String, PasskeyError>;
    /// La connexion elle-même : la réponse de l'authentificateur contre une
    /// session.
    async fn sign_in(
        &self,
        credential: &str,
    ) -> Result<crate::domain::account::Session, PasskeyError>;
    /// Les options de création — `SignInAgain` sans connexion récente.
    async fn add_options(&self, token: &str, display_name: &str) -> Result<String, PasskeyError>;
    async fn add(&self, token: &str, credential: &str) -> Result<(), PasskeyError>;
    async fn list(
        &self,
        token: &str,
    ) -> Result<Vec<crate::domain::account::PasskeySummary>, PasskeyError>;
    async fn remove(&self, token: &str, id: &str) -> Result<(), PasskeyError>;
}

/// Ce qui peut arriver en demandant le registre.
///
/// # Pourquoi un type distinct d'[`AccountError`]
///
/// Il lui faut un quatrième cas que l'autre n'a pas, et qui est **tout
/// l'intérêt de cet écran** : authentifié, mais sans le droit.
///
/// `AccountError::Rejected` veut dire « reconnecte-toi ». Replier un `403`
/// dessus enverrait se reconnecter quelqu'un dont la session est parfaite — et
/// la reconnexion réussirait, et le refus reviendrait, indéfiniment. C'est
/// exactement la boucle que le backend a pris soin d'éviter en distinguant
/// `401` de `403` :
///
/// > « `401` dit « recommence avec un jeton » : l'app rafraîchit et réessaie.
/// > `403` dit « ton jeton est bon, et ça ne suffit pas » : réessayer ne
/// > servira à rien. »
///
/// Un port taillé au besoin d'un seul cas d'usage — le `I` de SOLID, comme dit
/// l'en-tête de ce fichier — coûte un type de plus et garde la distinction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdministrationError {
    /// Pas de session, ou une session périmée. On reconnecte.
    Rejected,
    /// Session valide, droit absent. **Se reconnecter n'y changera rien.**
    MissingRight,
    /// Le backend n'a pas répondu, ou a répondu une erreur. On réessaie.
    Unavailable,
    /// La réponse n'avait pas la forme attendue — ça se corrige dans le code.
    BrokenContract(String),
    /// The backend refused the request itself (422): a subject it cannot
    /// read, or a key it does not know. Carries its message, which is meant
    /// for the person who typed the subject.
    Refused(String),
}

#[cfg(feature = "ssr")]
impl std::fmt::Display for AdministrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rejected => write!(f, "la session a expiré"),
            Self::MissingRight => write!(f, "ce compte n'a pas le droit d'administration"),
            Self::Unavailable => write!(f, "le backend ne répond pas"),
            Self::BrokenContract(what) => write!(f, "réponse inattendue du backend : {what}"),
            Self::Refused(why) => write!(f, "{why}"),
        }
    }
}

/// Le registre des droits, lu et modifié chez le backend.
///
/// The write half arrived with ONTBibleApp #453 — the route exists now, so the
/// port offers it. Granting and removing are one gesture: a desired state.
#[cfg(feature = "ssr")]
#[async_trait::async_trait]
pub trait Administration: Send + Sync {
    /// Tous les sujets déclarés, et si chacun désigne un compte.
    async fn registry(
        &self,
        token: &str,
    ) -> Result<Vec<crate::domain::administration::RegistrySubject>, AdministrationError>;

    /// Les clés des droits **du porteur du jeton** — `GET /droits`.
    ///
    /// Distinct de `registry` et pour la raison du backend : celle-ci répond
    /// pour soi, à tout compte, et sa réponse est « rien » pour presque tous ;
    /// l'autre répond pour les autres, et seulement à qui en a le droit.
    async fn my_rights(&self, token: &str) -> Result<Vec<String>, AdministrationError>;

    /// `PUT /administration/droits` — what `subject` holds **by grant** from
    /// now on. The whole list, not a change; an empty list removes every
    /// grant. The base (`ONT_DROITS`) is untouched whatever is sent.
    async fn set_rights(
        &self,
        token: &str,
        subject: &str,
        rights: &[String],
    ) -> Result<crate::domain::administration::RightsChange, AdministrationError>;

    /// `GET /administration/journal` — who changed what, and when.
    async fn journal(
        &self,
        token: &str,
    ) -> Result<Vec<crate::domain::administration::JournalEntry>, AdministrationError>;
}

/// La synchronisation des surlignages, telle que le site en a besoin.
///
/// Deux gestes seulement — tirer et pousser —, parce que le backend n'en offre
/// pas d'autres et qu'un troisième serait une invention du site.
#[cfg(feature = "ssr")]
#[async_trait::async_trait]
pub trait Syncing: Send + Sync {
    /// Ce que le serveur a, depuis `since` s'il est donné.
    ///
    /// **`since` ne filtre pas la position** : le backend la rend à chaque
    /// appel, quel que soit le paramètre. C'est délibéré de sa part, et il faut
    /// le savoir — une position qu'on croirait inchangée parce qu'on n'a rien
    /// demandé serait en fait toujours la plus récente.
    ///
    /// Et la réponse **contient les pierres tombales**. Les écarter ici casserait
    /// la propagation des suppressions ; elles s'écartent à l'affichage.
    async fn pull(&self, token: &str, since: Option<i64>) -> Result<PullResult, AccountError>;

    /// Envoie ce qu'on a changé.
    ///
    /// Le backend rend `204` et un corps vide : il n'y a rien à relire, et
    /// attendre du JSON là où il n'y en a pas ferait échouer un envoi réussi.
    async fn push(
        &self,
        token: &str,
        highlights: &[crate::domain::highlight::Highlight],
        position: Option<&crate::domain::highlight::Position>,
        profile: Option<&crate::domain::profile::Profile>,
    ) -> Result<(), AccountError>;
}

/// Ce qu'un `pull` rapporte.
#[cfg(feature = "ssr")]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PullResult {
    #[serde(default)]
    pub highlights: Vec<crate::domain::highlight::Highlight>,
    /// La position de lecture, s'il y en a une.
    ///
    /// **`since` ne la filtre pas** : le backend la rend à chaque appel, quel
    /// que soit le paramètre. Une position qu'on croirait inchangée parce qu'on
    /// n'a rien demandé est en fait toujours la plus récente.
    #[serde(default)]
    pub position: Option<crate::domain::highlight::Position>,
    /// Le profil du lecteur, s'il en a écrit un.
    ///
    /// Rendu à chaque tirage comme la position, et pour la même raison : il ne
    /// porte pas d'horodatage que `since` saurait filtrer, donc le backend ne
    /// peut pas savoir s'il a changé depuis la dernière fois.
    #[serde(default)]
    #[serde(rename = "profil")]
    pub profile: Option<crate::domain::profile::Profile>,
    /// L'horodatage du serveur — à renvoyer tel quel au prochain `since`.
    ///
    /// On renvoie **celui du serveur** et non notre propre horloge : deux
    /// machines ne sont jamais d'accord à la milliseconde, et un décalage de
    /// quelques secondes ferait manquer des changements sans que rien ne le
    /// signale.
    pub server_time: i64,
}
