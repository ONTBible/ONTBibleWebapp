//! La frontière client ↔ serveur.
//!
//! C'est le seul module que les deux côtés partagent en entier, et c'est le
//! seul endroit où l'on sérialise. Les types qui voyagent sont donc des
//! **transports** et non des types du domaine : ils portent la forme du fil,
//! pas les invariants du métier.
//!
//! La conversion est ce qui protège le domaine. Le jour où le fil demandera un
//! champ de plus — un identifiant de fiche, un horodatage — c'est le transport
//! qui l'apprendra, pas `DailyVerse`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Le verset du jour, tel qu'il voyage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerseOfTheDayDto {
    #[serde(rename = "renvoi")]
    pub cross_reference: String,
    #[serde(rename = "texte")]
    pub text: String,
    #[serde(rename = "chemin")]
    pub path: String,
}

/// Le verset du jour.
///
/// Rendu côté serveur, puis sérialisé dans la page : le navigateur n'émet
/// aucune requête pour l'obtenir. C'est ce qui permet à la carte d'être
/// lisible avant que le JavaScript n'arrive — et de le rester s'il n'arrive
/// jamais.
///
/// `Ok(None)` et non une erreur quand le vivier est vide : ce n'est pas une
/// panne, c'est un corpus qui n'a encore rien de verrouillé. La page se tait.
#[server(prefix = "/api", endpoint = "verse-of-the-day")]
pub async fn verse_of_the_day() -> Result<Option<VerseOfTheDayDto>, ServerFnError> {
    use std::sync::Arc;

    use crate::application::ports::{Clock, Pool};
    use crate::application::verse_of_the_day::VerseOfTheDay;

    // Les deux dépendances viennent de la racine de composition, jamais d'un
    // global : c'est `main.rs` qui décide de quelle horloge et de quel vivier
    // il s'agit, et personne d'autre.
    let clock = use_context::<Arc<dyn Clock>>()
        .ok_or_else(|| ServerFnError::new("horloge absente du contexte"))?;
    let pool = use_context::<Arc<dyn Pool>>()
        .ok_or_else(|| ServerFnError::new("vivier absent du contexte"))?;

    Ok(VerseOfTheDay::new(clock.as_ref(), pool.as_ref())
        .today()
        .map(|v| VerseOfTheDayDto {
            cross_reference: v.cross_reference.clone(),
            text: v.text.clone(),
            path: v.path(),
        }))
}

// ───────────────────────────── la liseuse ─────────────────────────────────────

/// Le sommaire du corpus.
///
/// Les 70 livres, pas seulement les trois écrits : l'ampleur du chantier fait
/// partie de ce que le site dit. Un sommaire qui ne montrerait que l'écrit
/// laisserait croire que le corpus tient en trois livres.
#[server(prefix = "/api", endpoint = "contents")]
pub async fn table_of_contents() -> Result<Vec<crate::domain::corpus::Collection>, ServerFnError> {
    Ok(corpus()?.table_of_contents().to_vec())
}

/// Une unité au sommaire d'un livre — sans son texte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitDto {
    pub id: String,
    #[serde(rename = "titre")]
    pub title: String,
    /// Le rang de l'unité dans son livre — 0 pour une introduction.
    ///
    /// La liste compose son libellé à partir de lui, au lieu de reprendre
    /// `title` : celui-ci porte le nom du livre — « Bereshit 7 » — répété à
    /// chaque ligne alors qu'on est déjà dans *Bereshit*.
    #[serde(rename = "numero")]
    pub number: u32,
    /// Le renvoi classique — « 1:1 — 2:3 ». Absent sur une introduction.
    pub reference: Option<String>,
    #[serde(rename = "brouillon")]
    pub draft: bool,
    #[serde(rename = "versets")]
    pub verses: u32,
}

/// Un livre et la liste de ses unités.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookDto {
    pub id: String,
    #[serde(rename = "titre")]
    pub title: String,
    #[serde(rename = "francais")]
    pub french: String,
    #[serde(rename = "hebreu")]
    pub hebrew: String,
    /// Ce que le nom ONT veut dire — le second nom du registre ONT. Le texte
    /// complet d'un livre ne le porte pas : il vient du sommaire.
    #[serde(rename = "glose", default)]
    pub gloss: Option<String>,
    /// The vault's short name — `Register::book_name`.
    #[serde(rename = "court", default)]
    pub short: Option<String>,
    #[serde(rename = "unites")]
    pub units: Vec<UnitDto>,
    #[serde(rename = "versets")]
    pub verses: u32,
}

/// Le sommaire d'un livre.
///
/// Il ne porte **pas** le texte des chapitres : une liste de dix-neuf lignes ne
/// demande que des noms, et les noms sont sous la main — rien n'est lu sur
/// l'étagère pour cette page.
#[server(prefix = "/api", endpoint = "book")]
pub async fn book(id: String) -> Result<Option<BookDto>, ServerFnError> {
    let corpus = corpus()?;
    let Some(book) = corpus.book(&id) else {
        return Ok(None);
    };
    let gloss = crate::domain::corpus::book_entry(corpus.table_of_contents(), &id)
        .and_then(|entry| entry.gloss.clone());

    let units = book
        .units()
        .map(|c| UnitDto {
            id: c.id.clone(),
            title: c.title.clone(),
            number: c.number,
            reference: c.subtitle.as_ref().and_then(|s| s.reference.clone()),
            draft: c.status.is_provisional(),
            verses: c.verse_count,
        })
        .collect();

    Ok(Some(BookDto {
        id: book.id.clone(),
        title: book.title.clone(),
        french: book.french.clone(),
        hebrew: book.hebrew.clone(),
        gloss,
        short: book.short.clone(),
        units,
        verses: book.verse_count(),
    }))
}

/// Un voisin d'unité, pour la navigation de bas de page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NeighborDto {
    #[serde(rename = "chemin")]
    pub path: String,
    #[serde(rename = "titre")]
    pub title: String,
    /// Le rang de l'unité — pour la nommer dans le registre du lecteur.
    ///
    /// Le titre seul ne suffit pas : « Bereshit 2 » ne dit pas que c'est la
    /// deuxième, et la navigation afficherait le nom ONT là où le reste de la
    /// page suit le réglage.
    #[serde(rename = "numero")]
    pub number: u32,
}

/// Un passage, avec ce qu'il faut pour le situer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassageDto {
    #[serde(rename = "livre_id")]
    pub book_id: String,
    #[serde(rename = "livre_titre")]
    pub book_title: String,
    /// Le nom français du livre — « Genèse » pour *Bereshit*.
    ///
    /// Il voyage pour les **métadonnées**, pas pour la page : le corps du site
    /// nomme les livres par leur titre hébreu, et c'est une décision. Mais
    /// personne ne cherche « Bereshit 1 » sans connaître déjà le projet, et
    /// c'est précisément ceux qui ne le connaissent pas qu'un moteur amène.
    #[serde(rename = "livre_francais")]
    pub french_book: String,
    /// La glose du livre, pour le second nom de l'en-tête quand le nom reçu
    /// est éteint — `Register::subtitle`, comme `headerNames` chez l'app.
    #[serde(rename = "livre_glose", default)]
    pub book_gloss: Option<String>,
    /// The book's short name — `Register::book_name`.
    #[serde(rename = "livre_court", default)]
    pub book_short: Option<String>,
    #[serde(rename = "chapitre")]
    pub chapter: crate::domain::corpus::Chapter,
    #[serde(rename = "precedent")]
    pub previous: Option<NeighborDto>,
    #[serde(rename = "suivant")]
    pub next: Option<NeighborDto>,
}

/// Un passage de la liseuse.
///
/// C'est la route qu'ouvrent les liens partagés depuis l'app — et celle que
/// l'association d'app réserve à iOS (voir [`crate::interface::association`]).
/// Elle doit donc répondre quoi qu'il arrive, y compris pour un chapitre encore
/// en brouillon : quelqu'un qui suit un lien vers un texte en cours doit voir
/// ce texte et sa mention, pas une page d'erreur.
#[server(prefix = "/api", endpoint = "passage")]
pub async fn passage(book: String, unit: String) -> Result<Option<PassageDto>, ServerFnError> {
    let corpus = corpus()?;
    let Some(found_book) = corpus.book(&book) else {
        return Ok(None);
    };
    let Some(chapter) = corpus.chapter(&book, &unit).await.map_err(unreadable)? else {
        return Ok(None);
    };

    // Les voisins se prennent dans l'ordre de lecture — introduction comprise,
    // puisqu'elle se lit avant le premier chapitre.
    let order: Vec<&crate::domain::corpus::Unit> = found_book.units().collect();
    let rank = order.iter().position(|c| c.id == unit);

    let neighbor = |index: Option<usize>| {
        index.and_then(|i| order.get(i)).map(|c| NeighborDto {
            path: crate::domain::paths::unit(crate::domain::reading::Tree::CANONICAL, &book, &c.id),
            title: c.title.clone(),
            number: c.number,
        })
    };

    Ok(Some(PassageDto {
        book_id: found_book.id.clone(),
        book_title: found_book.title.clone(),
        book_short: found_book.short.clone(),
        french_book: found_book.french.clone(),
        book_gloss: crate::domain::corpus::book_entry(corpus.table_of_contents(), &found_book.id)
            .and_then(|entry| entry.gloss.clone()),
        chapter: chapter.as_ref().clone(),
        previous: neighbor(rank.and_then(|r| r.checked_sub(1))),
        next: neighbor(rank.map(|r| r + 1)),
    }))
}

/// Quelques versets nommés, tirés du corpus.
///
/// C'est ce dont une page d'argumentation a besoin : citer *Bereshit* 1:2
/// pour montrer le **tohu vavohu**, sans embarquer les trente et un versets du
/// chapitre dans le HTML pour en montrer un.
///
/// Les numéros absents du chapitre sont **omis** plutôt que signalés : une
/// page qui cite se tait sur ce qu'elle ne trouve pas, elle ne tombe pas. Le
/// jour où une unité serait renumérotée, la démonstration perdrait un verset —
/// visible à la relecture, et sans page d'erreur pour le lecteur.
#[server(prefix = "/api", endpoint = "verses")]
pub async fn verses(
    book: String,
    unit: String,
    numbers: Vec<u32>,
) -> Result<Vec<crate::domain::text::Verse>, ServerFnError> {
    let Some(chapter) = corpus()?.chapter(&book, &unit).await.map_err(unreadable)? else {
        return Ok(Vec::new());
    };

    // L'ordre est celui de `numbers` et non celui du chapitre : une
    // démonstration cite parfois à rebours, et c'est elle qui décide.
    Ok(numbers
        .into_iter()
        .filter_map(|n| chapter.verse(n).cloned())
        .collect())
}

/// Le résumé d'une fiche, pour l'index du lexique.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryDto {
    /// Combien de fois le corpus emploie ce terme.
    pub occurrences: u32,
    #[serde(rename = "lemme")]
    pub lemma: String,
    #[serde(rename = "titre")]
    pub title: String,
    #[serde(rename = "hebreu")]
    pub hebrew: String,
    /// Its Greek, for a word or a name that only Greek writes.
    #[serde(rename = "grec", default, skip_serializing_if = "Option::is_none")]
    pub greek: Option<String>,
    /// Its Slavonic, for a name that neither Hebrew nor Greek writes.
    #[serde(rename = "slavon", default, skip_serializing_if = "Option::is_none")]
    pub slavonic: Option<String>,
    #[serde(rename = "rendu")]
    pub rendering: String,
    /// Vrai quand le corpus **marque** ce mot — `**mot**`, rendu en or.
    ///
    /// Elle voyage jusqu'à la liste parce que la teinte en dépend, comme de
    /// `is_name`.
    #[serde(rename = "marque")]
    pub marked: bool,
    /// L'espèce de l'entrée — un nom propre, ou un intraduisible.
    ///
    /// Elle voyage jusqu'à l'index parce que **la teinte en dépend**, et que la
    /// teinte est un contrat : l'or promet un intraduisible, la couleur du Shem
    /// promet un nom propre. Sans ce champ, l'index rendait les deux en or et
    /// apprenait au lecteur que l'or ne veut rien dire — sur la page même qui
    /// est censée le lui enseigner.
    #[serde(rename = "est_un_nom")]
    pub is_name: bool,
}

/// How many rows a slice of the lexicon holds: a few screens, so that the next
/// ones are there before the reader reaches the end.
pub const LEXICON_SLICE: usize = 120;

/// A few screens of the lexicon — `application::ports::LexiconSlice`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LexiconSliceDto {
    pub letters: Vec<char>,
    pub start: usize,
    pub total: usize,
    pub rows: Vec<SummaryDto>,
}

/// La part de l'index que le lecteur regarde.
#[server(prefix = "/api", endpoint = "lexicon")]
pub async fn lexicon(
    query: crate::domain::lexicon::LexiconQuery,
) -> Result<LexiconSliceDto, ServerFnError> {
    let slice = glossary()?.slice(&query, LEXICON_SLICE);
    Ok(LexiconSliceDto {
        letters: slice.letters,
        start: slice.start,
        total: slice.total,
        rows: slice
            .entries
            .into_iter()
            .map(|e| SummaryDto {
                occurrences: e.occurrences,
                greek: e
                    .hebrew
                    .is_empty()
                    .then(|| e.greek.into_iter().next().map(|greek| greek.form))
                    .flatten(),
                slavonic: (e.hebrew.is_empty())
                    .then(|| e.slavonic.into_iter().next())
                    .flatten(),
                lemma: e.lemma,
                title: e.title,
                hebrew: e.hebrew,
                rendering: e.rendering,
                // The list only uses this for the colour.
                marked: e.marked || e.divine,
                is_name: e.is_name,
            })
            .collect(),
    })
}

/// La feuille de prononciation, qui ouvre le lexique.
///
/// **Elle traverse le domaine telle quelle**, comme l'arbre du corpus et pour
/// la même raison (voir l'en-tête de ce module) : la recopier en transport
/// ferait deux descriptions du même arbre de blocs à tenir d'accord, et une
/// `Pronunciation` n'a aucun invariant que la sérialisation pourrait violer.
///
/// `None` quand le pipeline ne l'émet pas encore — le site se compile contre
/// le `dist/` qu'il trouve.
#[server(prefix = "/api", endpoint = "pronunciation")]
pub async fn pronunciation() -> Result<Option<crate::domain::corpus::Pronunciation>, ServerFnError>
{
    Ok(glossary()?.pronunciation().cloned())
}

/// Une fiche et ses renvois.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryDto {
    #[serde(rename = "entree")]
    pub entry: crate::domain::corpus::LexiconEntry,
    pub occurrences: Vec<SearchHitDto>,
}

/// Une fiche du lexique.
///
/// C'est ce que promet chaque mot d'or du corpus. Les occurrences en font
/// partie : une fiche qui définit sans montrer où le terme paraît laisse le
/// lecteur avec une définition et aucun moyen de la vérifier.
#[server(prefix = "/api", endpoint = "entry")]
pub async fn entry(lemma: String) -> Result<Option<EntryDto>, ServerFnError> {
    let found = glossary()?.entry(&lemma).await.map_err(unreadable)?;
    let corpus = corpus()?;
    Ok(found.map(|found| EntryDto {
        entry: found.entry,
        occurrences: found
            .occurrences
            .into_iter()
            .filter_map(|occurrence| {
                named_passage(
                    corpus.as_ref(),
                    occurrence.book,
                    occurrence.chapter,
                    occurrence.verse.unwrap_or(0),
                    occurrence.excerpt,
                    occurrence.in_gloss,
                    occurrence.shape,
                )
            })
            .collect(),
    }))
}

/// Le corpus, pris dans le contexte de la requête.
#[cfg(feature = "ssr")]
fn corpus() -> Result<std::sync::Arc<dyn crate::application::ports::Corpus>, ServerFnError> {
    use_context::<std::sync::Arc<dyn crate::application::ports::Corpus>>()
        .ok_or_else(|| ServerFnError::new("corpus absent du contexte"))
}

/// Le lexique, pris dans le contexte de la requête.
#[cfg(feature = "ssr")]
fn glossary() -> Result<std::sync::Arc<dyn crate::application::ports::Lexicon>, ServerFnError> {
    use_context::<std::sync::Arc<dyn crate::application::ports::Lexicon>>()
        .ok_or_else(|| ServerFnError::new("lexique absent du contexte"))
}

/// A text that could not be read, as the page learns it.
///
/// The cause goes to the log, where someone can act on it; the reader gets a
/// sentence. Without that line, a shelf that stops answering would leave no
/// trace anywhere but on the reader's screen.
#[cfg(feature = "ssr")]
fn unreadable(error: crate::application::ports::TextUnavailable) -> ServerFnError {
    eprintln!("  {error}");
    ServerFnError::new("texte momentanément illisible")
}

// ───────────────────────────── le compte ──────────────────────────────────────

/// Ce que le navigateur sait du compte — c'est-à-dire presque rien.
///
/// **Ni jeton, ni identité, ni adresse.** Le navigateur n'a besoin que de savoir
/// s'il faut proposer de se connecter ou de se déconnecter ; tout le reste vit
/// dans le cookie `HttpOnly`, que rien dans la page ne peut lire. Faire voyager
/// l'adresse électronique du lecteur pour l'afficher serait une donnée de plus à
/// protéger pour un gain d'affichage.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AccountState {
    #[serde(rename = "connecte")]
    pub signed_in: bool,
    /// The provider the reader signed in with, when the site recorded it —
    /// `None` for a session opened before the site started recording it.
    #[serde(default)]
    pub provider: Option<String>,
    /// The address the provider gave at sign-in — the identity card's third
    /// line. `None` when the provider gave none, or for a session opened before
    /// the site kept it.
    #[serde(default)]
    pub email: Option<String>,
}

/// Le compte est-il ouvert ?
///
/// Lu dans le cookie, côté serveur. Une session périmée compte comme fermée :
/// le jeton d'accès ne vaut qu'une heure, et proposer « se déconnecter » à
/// quelqu'un dont la session est morte l'enverrait vers une erreur.
#[server(prefix = "/api", endpoint = "my-account")]
pub async fn my_account() -> Result<AccountState, ServerFnError> {
    let session = valid_session().await;
    Ok(AccountState {
        signed_in: session.is_some(),
        provider: session.as_ref().and_then(|s| s.provider.clone()),
        email: session.and_then(|s| s.email),
    })
}

/// Ce que l'écran d'administration a le droit de montrer.
///
/// # Trois réponses, et pas une de moins
///
/// | | ce que l'écran en fait |
/// |---|---|
/// | `Ok(subjects)` | il affiche le registre |
/// | `Err(NoSession)` | il invite à se connecter |
/// | `Err(MissingRight)` | il dit que ce compte n'y a pas accès |
///
/// Les deux refus **ne se replient pas l'un sur l'autre**, et c'est la seule
/// chose que cette fonction a à garder. Dire « connectez-vous » à quelqu'un
/// dont la session est parfaite l'enverrait se reconnecter, réussir, et
/// retomber sur le même refus — une boucle que le backend a pris soin
/// d'éviter en séparant `401` de `403`.
///
/// # Pourquoi la page ne parle pas au backend elle-même
///
/// Le jeton vit dans un cookie `HttpOnly` : aucun script de la page ne peut le
/// lire, et c'est tout l'intérêt. C'est donc le **serveur du site** qui appelle
/// le backend, comme pour la synchronisation. Une page qui appellerait
/// `api.ontbible.com` depuis le navigateur devrait d'abord sortir le jeton du
/// cookie — c'est-à-dire renoncer à la protection qui le met là.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegistryRefusal {
    /// Aucune session, ou une session périmée.
    #[serde(rename = "SansSession")]
    NoSession,
    /// Session valide, droit absent.
    #[serde(rename = "SansLeDroit")]
    MissingRight,
    /// Le backend n'a pas pu répondre. Le message dit lequel des cas.
    #[serde(rename = "Indisponible")]
    Unavailable(String),
    /// The backend refused the request itself — a subject it cannot read, a
    /// key it does not know. Its sentence is for the person who typed.
    Refused(String),
}

#[cfg(feature = "ssr")]
fn registry_refusal(error: crate::application::ports::AdministrationError) -> RegistryRefusal {
    use crate::application::ports::AdministrationError as Error;
    match error {
        Error::MissingRight => RegistryRefusal::MissingRight,
        Error::Rejected => RegistryRefusal::NoSession,
        Error::Refused(why) => RegistryRefusal::Refused(why),
        other => RegistryRefusal::Unavailable(other.to_string()),
    }
}

/// Grant or remove rights: what `subject` holds **by grant** from now on.
///
/// `subject` is `@name` or a full identifier, as typed or as the registry
/// wrote it. `rights` is the whole desired list — the screen builds it from
/// the granted list the server last returned, never from what it shows.
#[server(prefix = "/api", endpoint = "set-rights")]
pub async fn set_rights(
    subject: String,
    rights: Vec<String>,
) -> Result<Result<crate::domain::administration::RightsChange, RegistryRefusal>, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(Err(RegistryRefusal::NoSession));
    };
    let administration =
        use_context::<std::sync::Arc<dyn crate::application::ports::Administration>>()
            .ok_or_else(|| ServerFnError::new("administration absente du contexte"))?;
    Ok(administration
        .set_rights(&session.access_token, subject.trim(), &rights)
        .await
        .map_err(registry_refusal))
}

/// Pourquoi une passkey n'a pas pu se faire — ce que l'écran doit dire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PasskeyRefusal {
    /// Pas de session : on se connecte d'abord.
    NoSession,
    /// La passkey a été refusée.
    Refused,
    /// Ajouter une passkey demande une connexion de moins de dix minutes.
    SignInAgain,
    /// Le service ne répond pas. On réessaie.
    Unavailable,
}

#[cfg(feature = "ssr")]
fn passkey_refusal(error: crate::application::ports::PasskeyError) -> PasskeyRefusal {
    use crate::application::ports::PasskeyError as Error;
    match error {
        Error::Rejected => PasskeyRefusal::Refused,
        Error::SignInAgain => PasskeyRefusal::SignInAgain,
        Error::Unavailable => PasskeyRefusal::Unavailable,
        Error::BrokenContract(why) => {
            eprintln!("passkeys : réponse inattendue du backend — {why}");
            PasskeyRefusal::Unavailable
        }
    }
}

#[cfg(feature = "ssr")]
fn passkeys_port() -> Result<std::sync::Arc<dyn crate::application::ports::Passkeys>, ServerFnError>
{
    use_context::<std::sync::Arc<dyn crate::application::ports::Passkeys>>()
        .ok_or_else(|| ServerFnError::new("passkeys absentes du contexte"))
}

/// Les options d'une connexion par passkey. Anonyme : on n'est pas connecté.
#[server(prefix = "/api", endpoint = "passkey-sign-in-options")]
pub async fn passkey_sign_in_options() -> Result<Result<String, PasskeyRefusal>, ServerFnError> {
    Ok(passkeys_port()?
        .sign_in_options()
        .await
        .map_err(passkey_refusal))
}

/// Les options pour ajouter une passkey au compte ouvert.
///
/// Le nom proposé à l'authentificateur — ce que le trousseau affichera — est
/// l'adresse du compte quand on la connaît.
#[server(prefix = "/api", endpoint = "passkey-add-options")]
pub async fn passkey_add_options() -> Result<Result<String, PasskeyRefusal>, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(Err(PasskeyRefusal::NoSession));
    };
    let display_name = session
        .email
        .clone()
        .unwrap_or_else(|| "La Bible ONT".to_string());
    Ok(passkeys_port()?
        .add_options(&session.access_token, &display_name)
        .await
        .map_err(passkey_refusal))
}

/// Enregistre la passkey que le navigateur vient de créer.
///
/// Le nom qu'elle portera dans « Vous » dit d'où elle vient : elle suit
/// ensuite le trousseau, mais c'est ici qu'elle est née.
#[server(prefix = "/api", endpoint = "passkey-add")]
pub async fn passkey_add(credential: String) -> Result<Result<(), PasskeyRefusal>, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(Err(PasskeyRefusal::NoSession));
    };
    let Ok(mut body) = serde_json::from_str::<serde_json::Value>(&credential) else {
        return Ok(Err(PasskeyRefusal::Refused));
    };
    body["name"] = serde_json::Value::String("Ajoutée sur ontbible.com".to_string());
    Ok(passkeys_port()?
        .add(&session.access_token, &body.to_string())
        .await
        .map_err(passkey_refusal))
}

/// Une passkey telle que « Vous » l'affiche — dates déjà en français.
///
/// Mises en forme au serveur, qui a de quoi dater : le wasm n'embarque pas de
/// bibliothèque de dates pour deux lignes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasskeyRow {
    pub id: String,
    pub name: String,
    pub added: String,
    pub used: Option<String>,
}

/// Les passkeys du compte ouvert.
#[server(prefix = "/api", endpoint = "my-passkeys")]
pub async fn my_passkeys() -> Result<Result<Vec<PasskeyRow>, PasskeyRefusal>, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(Err(PasskeyRefusal::NoSession));
    };
    Ok(passkeys_port()?
        .list(&session.access_token)
        .await
        .map(|keys| {
            keys.into_iter()
                .map(|k| PasskeyRow {
                    id: k.id,
                    name: k.name,
                    added: french_date(k.created_at * 1000),
                    used: k.last_used_at.map(|at| french_date(at * 1000)),
                })
                .collect()
        })
        .map_err(passkey_refusal))
}

/// Retire une passkey du compte ouvert.
#[server(prefix = "/api", endpoint = "passkey-remove")]
pub async fn passkey_remove(id: String) -> Result<Result<(), PasskeyRefusal>, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(Err(PasskeyRefusal::NoSession));
    };
    Ok(passkeys_port()?
        .remove(&session.access_token, &id)
        .await
        .map_err(passkey_refusal))
}

/// The journal of right changes, most recent first.
#[server(prefix = "/api", endpoint = "rights-journal")]
pub async fn rights_journal(
) -> Result<Result<Vec<crate::domain::administration::JournalEntry>, RegistryRefusal>, ServerFnError>
{
    let Some(session) = valid_session().await else {
        return Ok(Err(RegistryRefusal::NoSession));
    };
    let administration =
        use_context::<std::sync::Arc<dyn crate::application::ports::Administration>>()
            .ok_or_else(|| ServerFnError::new("administration absente du contexte"))?;
    Ok(administration
        .journal(&session.access_token)
        .await
        .map(|mut entries| {
            // RFC 3339 in UTC sorts as text; the screen promises newest first
            // whatever order the backend keeps.
            entries.sort_by(|a, b| b.when.cmp(&a.when));
            entries
        })
        .map_err(registry_refusal))
}

#[server(prefix = "/api", endpoint = "registry")]
pub async fn registry() -> Result<
    Result<Vec<crate::domain::administration::RegistrySubject>, RegistryRefusal>,
    ServerFnError,
> {
    // ## Un `Result` dans un `Result`, et ce n'est pas une maladresse
    //
    // Le `ServerFnError` extérieur est réservé à ce qui **ne devrait pas
    // arriver** : contexte absent, sérialisation cassée. Leptos le rend en
    // erreur de transport, et une page ne peut rien en dire d'utile.
    //
    // Un compte sans droit, lui, est un état parfaitement normal du système —
    // c'est même l'état de presque tous les comptes. Le replier en
    // `ServerFnError` ferait d'une réponse légitime une panne, et l'écran
    // afficherait « une erreur est survenue » là où la vérité est « vous
    // n'avez pas ce droit ».
    //
    // > ==Un refus prévu n'est pas une panne.==
    let Some(session) = valid_session().await else {
        return Ok(Err(RegistryRefusal::NoSession));
    };

    let administration =
        use_context::<std::sync::Arc<dyn crate::application::ports::Administration>>()
            .ok_or_else(|| ServerFnError::new("administration absente du contexte"))?;

    Ok(administration
        .registry(&session.access_token)
        .await
        .map_err(registry_refusal))
}

/// Le compte connecté peut-il ouvrir l'écran d'administration ?
///
/// **`false` dans tous les cas d'échec**, et c'est l'inverse du registre. Là,
/// une panne doit se dire, parce qu'on est venu chercher l'écran. Ici, on ne
/// demande rien : la page « Vous » montre une entrée de plus ou n'en montre
/// pas. Un message d'erreur sur la page de presque tous les comptes, pour une
/// section que presque aucun ne verra, serait une panne fabriquée.
///
/// Et ce n'est pas une garde : `/admin` vérifie le droit elle-même, chez le
/// backend, à chaque chargement. Cette fonction ne décide que d'un lien.
#[server(prefix = "/api", endpoint = "can-administer")]
pub async fn can_administer() -> Result<bool, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(false);
    };
    let administration =
        use_context::<std::sync::Arc<dyn crate::application::ports::Administration>>()
            .ok_or_else(|| ServerFnError::new("administration absente du contexte"))?;
    Ok(administration
        .my_rights(&session.access_token)
        .await
        .map(|rights| crate::domain::administration::can_administer(&rights))
        .unwrap_or(false))
}

/// Les surlignages du lecteur pour une unité.
///
/// Vide quand il n'y a pas de compte — et **pas une erreur** : lire sans compte
/// est le cas normal du site, pas une panne. Une erreur ferait afficher un
/// message d'échec à quelqu'un qui n'a rien demandé.
#[server(prefix = "/api", endpoint = "my-highlights")]
pub async fn my_highlights(
    unit: String,
) -> Result<Vec<crate::domain::highlight::Highlight>, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(Vec::new());
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Syncing>>()
        .ok_or_else(|| ServerFnError::new("synchronisation absente du contexte"))?;

    match sync.pull(&session.access_token, None).await {
        Ok(pulled) => Ok(pulled
            .highlights
            .into_iter()
            // On filtre sur l'unité **et** sur la visibilité : le backend rend
            // tout le corpus et les pierres tombales avec. Les garder ici
            // dessinerait des surlignages que le lecteur a effacés ailleurs.
            .filter(|s| s.chapter_id == unit && s.visible())
            .collect()),
        // Une synchronisation qui échoue ne doit pas empêcher de lire : la page
        // s'affiche sans les marques, ce qui est exactement l'état de quelqu'un
        // qui n'a pas de compte.
        Err(_) => Ok(Vec::new()),
    }
}

/// Pose, change ou retire un surlignage.
///
/// `color` absente veut dire **retirer** — et c'est une pierre tombale qu'on
/// envoie, pas une absence. Le commentaire de l'app dit pourquoi :
///
/// > « Supprimer physiquement un surlignage ne se synchronise pas : l'appareil
/// > qui efface n'a plus rien à envoyer, et celui qui reçoit ne voit qu'un objet
/// > manquant — indistinguable d'un objet qu'il n'a pas encore. Il le renvoie
/// > donc, et le surlignage ressuscite au prochain échange. »
#[server(prefix = "/api", endpoint = "set-highlight")]
pub async fn set_highlight(
    book: String,
    unit: String,
    verses: Vec<u32>,
    color: Option<String>,
    note: Option<String>,
) -> Result<bool, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(false);
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Syncing>>()
        .ok_or_else(|| ServerFnError::new("synchronisation absente du contexte"))?;

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let marks: Vec<crate::domain::highlight::Highlight> = verses
        .into_iter()
        .map(|verse| crate::domain::highlight::Highlight {
            // L'identifiant est composé et non tiré au hasard : le backend
            // apparie par `(chapter_id, verse)`, donc un identifiant neuf à
            // chaque envoi ne créerait pas de doublon — mais il rendrait deux
            // envois du même geste indiscernables dans les journaux.
            id: format!("{unit}-{verse}"),
            book_id: book.clone(),
            chapter_id: unit.clone(),
            verse,
            // Une pierre tombale garde une couleur, et l'app note qu'elle n'a
            // plus d'importance : « si elle est inconnue, on retombe sur une
            // valeur quelconque plutôt que de perdre la suppression ».
            color: color.clone().unwrap_or_else(|| "gold".to_string()),
            note: note.clone().filter(|n| !n.trim().is_empty()),
            updated_at: now,
            deleted: color.is_none(),
        })
        .collect();

    // Aucune position ici : poser une couleur n'est pas lire. Elles voyagent
    // par la même route parce que le backend n'en offre qu'une, pas parce
    // qu'elles vont ensemble — mêler les deux ferait avancer le signet du
    // lecteur chaque fois qu'il surligne un verset qu'il vient de retrouver.
    Ok(sync
        .push(&session.access_token, &marks, None, None)
        .await
        .is_ok())
}

/// Où le lecteur en était, la dernière fois.
///
/// Vide sans compte, et **pas une erreur** — même règle que pour les
/// surlignages : lire sans compte est le cas normal du site.
#[server(prefix = "/api", endpoint = "my-position")]
pub async fn my_position() -> Result<Option<crate::domain::highlight::Position>, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(None);
    };
    Ok(pulled(&session, "ma-position")
        .await
        .and_then(|m| m.position))
}

/// Retient où le lecteur en est.
///
/// ## Pourquoi ce n'est pas fait à chaque verset visible
///
/// L'app suit la visibilité des lignes et enregistre en continu ; le site
/// appelle cette fonction serveur, donc chaque appel est une requête réseau.
/// Le faire au défilement produirait des dizaines d'écritures par chapitre,
/// dont une seule compterait — la dernière.
///
/// Elle est donc appelée **à l'ouverture d'une unité**, et une fois. C'est plus
/// grossier que l'app, et c'est assumé : « Reprendre » ramène au début du
/// dernier chapitre ouvert plutôt qu'au verset exact. Un signet qui vise le
/// chapitre juste vaut mieux qu'un signet précis qui coûte cinquante requêtes.
#[server(prefix = "/api", endpoint = "save-position")]
pub async fn remember_position(
    book: String,
    unit: String,
    title: String,
    verse: u32,
) -> Result<bool, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(false);
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Syncing>>()
        .ok_or_else(|| ServerFnError::new("synchronisation absente du contexte"))?;

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let position = crate::domain::highlight::Position {
        book_id: book,
        chapter_id: unit,
        chapter_title: title,
        verse,
        updated_at: now,
    };

    // Aucun surlignage : on ne pousse que la position. Le backend accepte une
    // liste vide — son `highlights` porte `#[serde(default)]` — et une liste
    // vide ne supprime rien, elle n'apparie simplement avec rien.
    Ok(sync
        .push(&session.access_token, &[], Some(&position), None)
        .await
        .is_ok())
}

/// Un verset surligné, avec de quoi le lire sans ouvrir le chapitre.
///
/// ## Pourquoi le texte voyage ici, alors qu'on ne le stocke jamais
///
/// Le backend ne garde que la **référence** — livre, unité, numéro —, et c'est
/// une décision qui tient : les surlignages d'un lecteur de Bible rattachés à
/// une identité relèvent de l'article 9 du RGPD, donc on en stocke le moins
/// possible.
///
/// Le texte, lui, est **recomposé à l'affichage** depuis le corpus embarqué. Il
/// n'a jamais été stocké, il ne traverse aucune base : il est simplement
/// rapproché de la référence au moment où l'on dresse la liste. C'est aussi ce
/// qui la garde juste quand une traduction est révisée — la référence ne bouge
/// pas, le texte suit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightedVerse {
    #[serde(rename = "livre_id")]
    pub book_id: String,
    /// Le titre du livre, tel qu'on l'affiche — « Bereshit ».
    #[serde(rename = "livre_titre")]
    pub book_title: String,
    /// Son nom français — « Genèse ». L'app le pose sous le titre dans l'en-tête
    /// de chaque livre ; sans lui, un lecteur qui connaît « Genèse » et pas
    /// « Bereshit » ne reconnaît pas la section où il a marqué.
    #[serde(rename = "livre_francais")]
    pub french_book: String,
    /// Sa glose — le second nom quand le lecteur a éteint le français reçu.
    #[serde(rename = "livre_glose", default)]
    pub book_gloss: Option<String>,
    /// Its short name — `Register::book_name`.
    #[serde(rename = "livre_court", default)]
    pub book_short: Option<String>,
    #[serde(rename = "unite_id")]
    pub unit_id: String,
    /// Le titre de l'unité — « Bereshit 1 ».
    #[serde(rename = "unite_titre")]
    pub unit_title: String,
    #[serde(rename = "verset")]
    pub verse: u32,
    /// Le texte du verset, recomposé depuis le corpus.
    #[serde(rename = "texte")]
    pub text: String,
    /// La couleur, telle qu'elle voyage — `gold`, `olive`…
    #[serde(rename = "couleur")]
    pub color: String,
    pub note: Option<String>,
    /// Millisecondes depuis l'époque, pour trier du plus récent au plus ancien.
    #[serde(rename = "quand")]
    pub when: i64,
    /// La date, déjà écrite — « 12 août 2026 ».
    ///
    /// Composée **côté serveur** parce que `chrono` n'entre que sous `ssr` : le
    /// faire dans le navigateur demanderait de l'embarquer dans le wasm pour
    /// écrire cinq mots. Et le rendu du serveur porte alors la date, donc elle
    /// est là avant l'hydratation comme pour le reste de la page.
    #[serde(rename = "quand_affiche")]
    pub when_displayed: String,
}

/// Écrit une date française à partir d'un instant en millisecondes.
///
/// Le mois est en toutes lettres et non abrégé : l'app abrège parce qu'une
/// ligne de liste sur téléphone est étroite, le site a la place. Les deux
/// disent la même date.
#[cfg(feature = "ssr")]
fn french_date(ms: i64) -> String {
    use chrono::Datelike;
    const MONTHS: [&str; 12] = [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ];
    let Some(when) = chrono::DateTime::from_timestamp_millis(ms) else {
        return String::new();
    };
    let day = when.day();
    // « 1er », et seulement le premier : c'est l'usage français, et « 1 août »
    // se lit comme une coquille.
    let ordinal = if day == 1 {
        "1ᵉʳ".to_string()
    } else {
        day.to_string()
    };
    format!(
        "{ordinal} {} {}",
        MONTHS[(when.month0() as usize).min(11)],
        when.year()
    )
}

/// Tous les versets que le lecteur a marqués.
///
/// ## L'ordre est celui du corpus, pas celui des marques
///
/// On lit une Bible dans son ordre, et l'on cherche « ce que j'ai marqué dans
/// *Bereshit* » plutôt que « ce que j'ai marqué mardi ». Trier par date
/// disperserait un même chapitre à travers la liste.
///
/// Vide sans compte, et **pas une erreur** : lire sans compte est le cas normal
/// du site. Vide aussi quand la synchronisation échoue — la page dit alors
/// qu'il n'y a rien, ce qui est faux mais inoffensif, là où un message d'échec
/// inquiéterait pour un incident passager.
#[server(prefix = "/api", endpoint = "my-verses")]
pub async fn my_verses() -> Result<Vec<HighlightedVerse>, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(Vec::new());
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Syncing>>()
        .ok_or_else(|| ServerFnError::new("synchronisation absente du contexte"))?;
    let corpus = corpus()?;

    let Ok(pulled) = sync.pull(&session.access_token, None).await else {
        return Ok(Vec::new());
    };

    // Les pierres tombales et les couleurs inconnues n'entrent pas : la
    // première est une suppression venue d'un autre appareil, la seconde vient
    // d'une version plus récente de l'app.
    let highlights: Vec<_> = pulled
        .highlights
        .into_iter()
        .filter(|marked| marked.visible())
        .collect();

    // The units those verses live in, **together** and not one after the other:
    // forty marks over forty units would otherwise wait forty times.
    let places: std::collections::HashSet<(String, String)> = highlights
        .iter()
        .map(|marked| (marked.book_id.clone(), marked.chapter_id.clone()))
        .collect();
    let mut reads = tokio::task::JoinSet::new();
    for place in places {
        let corpus = corpus.clone();
        reads.spawn(async move {
            let unit = corpus.chapter(&place.0, &place.1).await;
            unit.map(|unit| (place, unit))
        });
    }
    let mut units = std::collections::HashMap::new();
    while let Some(read) = reads.join_next().await {
        let (place, unit) = read
            .map_err(|error| ServerFnError::new(error.to_string()))?
            .map_err(unreadable)?;
        units.insert(place, unit);
    }

    let mut found: Vec<HighlightedVerse> = Vec::new();
    for marked in highlights {
        let Some(book) = corpus.book(&marked.book_id) else {
            continue;
        };
        let place = (marked.book_id.clone(), marked.chapter_id.clone());
        let Some(Some(unit)) = units.get(&place) else {
            continue;
        };
        // Un verset qui n'existe plus — unité renumérotée, passage réécrit — est
        // **omis** plutôt que rendu vide. La marque survit côté serveur ; c'est
        // seulement la ligne qui n'a rien à montrer.
        let Some(verse) = unit.verse(marked.verse) else {
            continue;
        };

        found.push(HighlightedVerse {
            french_book: book.french.clone(),
            book_gloss: crate::domain::corpus::book_entry(corpus.table_of_contents(), &book.id)
                .and_then(|entry| entry.gloss.clone()),
            when_displayed: french_date(marked.updated_at),
            book_id: marked.book_id.clone(),
            book_title: book.title.clone(),
            book_short: book.short.clone(),
            unit_id: marked.chapter_id.clone(),
            unit_title: unit.title.clone(),
            verse: marked.verse,
            text: verse.body(),
            color: marked.color.clone(),
            note: marked.note.clone(),
            when: marked.updated_at,
        });
    }

    // L'ordre du corpus : par livre tel qu'il est rangé, puis par unité, puis
    // par verset. On s'appuie sur le sommaire plutôt que sur l'alphabet — un
    // corpus n'est pas rangé par nom.
    let book_rank = |id: &str| {
        corpus
            .table_of_contents()
            .iter()
            .flat_map(|e| e.sections.iter())
            .flat_map(|s| s.books.iter())
            .position(|l| l.id == id)
            .unwrap_or(usize::MAX)
    };
    found.sort_by(|a, b| {
        book_rank(&a.book_id)
            .cmp(&book_rank(&b.book_id))
            .then(a.unit_id.cmp(&b.unit_id))
            .then(a.verse.cmp(&b.verse))
    });

    Ok(found)
}

/// La session du cookie, si elle vaut encore.
///
/// Trois causes d'absence, indistinguables ici et c'est voulu : pas de cookie,
/// cookie illisible, session périmée. Dans les trois cas le site se comporte
/// comme s'il n'y avait pas de compte — le seul comportement qui ne ment pas.
#[cfg(feature = "ssr")]
async fn valid_session() -> Option<crate::domain::account::Session> {
    use crate::interface::account::{read_cookie, COOKIE_SESSION};

    // `extract` plutôt que le contexte : Leptos n'y met pas la requête, et
    // l'extracteur d'axum est le chemin prévu depuis une fonction serveur.
    let headers: axum::http::HeaderMap = leptos_axum::extract().await.ok()?;
    let raw = read_cookie(&headers, COOKIE_SESSION)?;
    let decoded = percent_decode(&raw);
    let session: crate::domain::account::Session = serde_json::from_str(&decoded).ok()?;

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis() as i64;

    if !session.expired(now) {
        return Some(session);
    }

    // ── Périmée : on renouvelle ──────────────────────────────────────────────
    //
    // ## Ce qui était écrit ici, et qui était faux
    //
    // « On ne renouvelle pas ici. Une fonction serveur ne compose pas la
    // réponse — elle rendrait un jeton neuf que rien ne garderait. »
    //
    // C'est faux : `leptos_axum::ResponseOptions` vit dans le contexte et
    // permet d'ajouter un en-tête à la réponse, `Set-Cookie` compris. Éprouvé
    // en compilant avant d'écrire une ligne de ce bloc.
    //
    // Le coût de cette phrase : `refresh` était **déclaré au port et
    // implémenté**, et appelé de nulle part. Une session mourait au bout d'une
    // heure alors que son cookie vit soixante jours — le lecteur se connectait
    // le matin, revenait l'après-midi, et ses surlignages ne suivaient plus
    // sans qu'aucune erreur ne le dise. Il aurait fallu rouvrir la question,
    // et le commentaire disait qu'elle était close.
    //
    // ## Une seule fois par requête
    //
    // Une page rend plusieurs fonctions serveur ; toutes appellent ceci. Sans
    // garde, chacune présenterait le **même** jeton de rafraîchissement, et un
    // jeton à usage unique invaliderait les suivantes. On range donc la session
    // renouvelée dans le contexte de la requête : la première la demande, les
    // autres la trouvent.
    //
    // Ça ne coordonne pas deux **requêtes** parallèles du navigateur, et rien
    // ici ne le peut : elles ont deux contextes. Le pire cas reste une
    // déconnexion que le lecteur répare en se reconnectant — pas une perte.
    if let Some(existing) = use_context::<RenewedSession>() {
        return Some(existing.0);
    }

    refresh_session(&session).await
}

/// La session de cette requête, renouvelée **une seule fois** quelle que soit
/// la raison — horloge dépassée, ou refus du backend.
#[cfg(feature = "ssr")]
async fn refresh_once(
    session: &crate::domain::account::Session,
) -> Option<crate::domain::account::Session> {
    if let Some(existing) = use_context::<RenewedSession>() {
        // Déjà renouvelée dans cette requête. La rendre de nouveau ferait
        // présenter deux fois le même jeton à usage unique, et le second appel
        // serait refusé — c'est la panne qu'on répare, pas celle qu'on rejoue.
        return (existing.0.access_token != session.access_token).then_some(existing.0);
    }
    refresh_session(session).await
}

/// Échange le jeton de rafraîchissement contre une session neuve.
///
/// ## Pourquoi ce n'est plus une branche de `valid_session`
///
/// Parce que **le calcul local d'expiration s'est trompé**, le 9 décembre
/// 2026. Le site tenait une session pour valide, le backend refusait son
/// jeton, et personne ne renouvelait : trente `401` d'affilée, une page de
/// compte vide, et pas une tentative.
///
/// Il fallait donc pouvoir renouveler **sur un refus du backend** et non
/// seulement sur une horloge. C'est le même geste ; il a maintenant deux
/// appelants.
#[cfg(feature = "ssr")]
async fn refresh_session(
    session: &crate::domain::account::Session,
) -> Option<crate::domain::account::Session> {
    let accounts = use_context::<std::sync::Arc<dyn crate::application::ports::Accounts>>()?;
    // **Le renouvellement qui échoue est la panne la plus silencieuse du
    // compte**, et la plus probable : le commentaire ci-dessus dit lui-même que
    // deux requêtes parallèles du navigateur présentent le **même** jeton à
    // usage unique, et que la seconde est alors refusée. Le lecteur obtient
    // une page où son compte est ouvert et où tout le reste est vide.
    //
    // On ne le répare pas ici — ça demande de coordonner deux requêtes, ce que
    // ce code ne peut pas. On le **nomme**, pour qu'il cesse d'être
    // indiscernable d'un compte neuf.
    let mut fresh = match accounts.refresh(&session.refresh_token).await {
        Ok(fresh) => fresh,
        Err(error) => {
            eprintln!(
                "session : le renouvellement a échoué — {error:?}. Le cookie \
                 était là et la session périmée ; cette requête se comporte \
                 donc comme s'il n'y avait pas de compte."
            );
            return None;
        }
    };

    // Le cookie repart pour soixante jours — la durée du jeton de
    // rafraîchissement, pas celle du jeton d'accès. C'est ce que fait déjà
    // `account::callback`, et deux durées différentes pour un même cookie
    // finiraient par en faire deux comportements.
    // **Carried over**: the backend's fresh session does not know the
    // provider — only the site does. Without this line, the card would lose
    // its logo an hour after sign-in, at the first renewal.
    fresh.provider = session.provider.clone();
    // The backend's own rule for the address: absent at refresh, « le client
    // conserve alors celle qu'il avait ». Kept only when the fresh session
    // brings none — should it ever bring one, it is newer.
    if fresh.email.is_none() {
        fresh.email = session.email.clone();
    }

    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        if let Ok(serialized) = serde_json::to_string(&fresh) {
            let biscuit = crate::interface::account::session_cookie(&serialized);
            if let Ok(value) = axum::http::HeaderValue::from_str(&biscuit) {
                response.append_header(axum::http::header::SET_COOKIE, value);
            }
            // The host-only cookie of before the shared domain, which would
            // otherwise be read before this one (`legacy_host_only_clearing`).
            if let Some(value) = crate::interface::account::legacy_host_only_clearing(
                crate::interface::account::COOKIE_SESSION,
            )
            .and_then(|c| axum::http::HeaderValue::from_str(&c).ok())
            {
                response.append_header(axum::http::header::SET_COOKIE, value);
            }
        }
    }

    provide_context(RenewedSession(fresh.clone()));
    Some(fresh)
}

/// La session renouvelée pendant cette requête, s'il y en a eu une.
///
/// Elle vit dans le contexte de la requête et nulle part ailleurs : c'est ce qui
/// borne le renouvellement à un par requête sans rien retenir entre elles.
#[cfg(feature = "ssr")]
#[derive(Clone)]
struct RenewedSession(crate::domain::account::Session);

/// Décodage d'un composant d'adresse — l'inverse de `interface::account::encode`.
#[cfg(feature = "ssr")]
fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"),
                16,
            ) {
                output.push(byte);
                i += 3;
                continue;
            }
        }
        output.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

/// Une trouvaille, telle que la page l'affiche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHitDto {
    #[serde(rename = "livre_id")]
    pub book_id: String,
    #[serde(rename = "livre_titre")]
    pub book_title: String,
    /// The book's short name and French bridge, so that the reference follows
    /// the reader's naming and register (ONTBibleApp#674).
    #[serde(rename = "livre_court", default)]
    pub book_short: Option<String>,
    #[serde(rename = "livre_francais", default)]
    pub french_book: String,
    #[serde(rename = "unite_id")]
    pub unit_id: String,
    #[serde(rename = "unite_titre")]
    pub unit_title: String,
    /// `0` hors d'un verset — un titre de section, une introduction.
    #[serde(rename = "verset")]
    pub verse: u32,
    #[serde(rename = "extrait")]
    pub excerpt: String,
    /// Vrai quand la trouvaille est dans une glose et non dans le corps.
    #[serde(rename = "dans_une_glose")]
    pub in_gloss: bool,
    #[serde(rename = "livre_glose", default)]
    pub book_gloss: Option<String>,
    /// What the excerpt highlights: the query, or the form an entry found.
    #[serde(rename = "mot", default)]
    pub matched: String,
}

/// A passage with its book named — the one shape search results and an entry's
/// passages share (ONTBibleApp#1333). A passage whose book or unit is gone is
/// left out rather than shown under its identifiers.
#[cfg(feature = "ssr")]
fn named_passage(
    corpus: &dyn crate::application::ports::Corpus,
    book_id: String,
    unit_id: String,
    verse: u32,
    excerpt: String,
    in_gloss: bool,
    matched: String,
) -> Option<SearchHitDto> {
    let book = corpus.book(&book_id)?;
    let unit = book.unit(&unit_id)?;
    Some(SearchHitDto {
        book_title: book.title.clone(),
        book_short: book.short.clone(),
        french_book: book.french.clone(),
        book_gloss: crate::domain::corpus::book_entry(corpus.table_of_contents(), &book.id)
            .and_then(|entry| entry.gloss.clone()),
        unit_title: unit.title.clone(),
        book_id,
        unit_id,
        verse,
        excerpt,
        in_gloss,
        matched,
    })
}

/// Cherche dans le corpus.
///
/// ## Pourquoi côté serveur
///
/// L'index fait 1,2 Mo. L'app l'embarque parce qu'elle doit chercher hors
/// ligne ; le site n'a pas cette contrainte, et l'envoyer au navigateur
/// tripleraient le poids du premier chargement pour une fonctionnalité que la
/// plupart des visites n'emploient pas.
///
/// ## Le titre du livre et de l'unité viennent du corpus
///
/// L'index ne porte que des identifiants — `bereshit`, `bereshit-1`. Les
/// afficher tels quels donnerait une liste de slugs. On les rapproche du
/// sommaire, et une trouvaille dont le livre a disparu est **omise** plutôt que
/// rendue sans nom.
#[server(prefix = "/api", endpoint = "search")]
pub async fn search(query: String, scope: String) -> Result<Vec<SearchHitDto>, ServerFnError> {
    use crate::domain::search::{Level, Scope};

    let corpus = corpus()?;
    let place = Scope::from_key(&scope);
    let hits = use_context::<std::sync::Arc<dyn crate::application::ports::Search>>()
        .ok_or_else(|| ServerFnError::new("recherche absente du contexte"))?
        .search(&query, place)
        .await
        .map_err(unreadable)?;

    Ok(hits
        .into_iter()
        .filter_map(|t| {
            named_passage(
                corpus.as_ref(),
                t.book_id,
                t.unit_id,
                t.verse,
                t.excerpt,
                t.level == Level::Gloss,
                query.clone(),
            )
        })
        .collect())
}

/// Tire la moisson du backend, et **dit pourquoi** quand elle ne vient pas.
///
/// ## Ce que le `.ok()` d'avant coûtait
///
/// Trois fonctions serveur tiraient la même moisson et avalaient l'erreur de
/// la même façon. Une panne du backend, un jeton refusé et un contrat rompu
/// rendaient alors exactement ce que rend un compte neuf : **rien**.
///
/// Le 9 décembre 2026, Gloire a vu « Vous n'avez rien écrit de vous » sur un
/// compte dont le serveur portait le profil — nom, prénom, bio, et un portrait
/// de 125 672 octets. Trois heures de recherche, et aucune des deux Lambda
/// n'avait écrit une ligne : il n'y avait rien à lire parce qu'on n'écrivait
/// rien.
///
/// > ==Une page qui ne peut pas lire ne doit pas dire qu'il n'y a rien à
/// > lire.== Les deux phrases se ressemblent à l'écran et ne s'y réparent pas
/// > de la même façon.
///
/// On note **où** et **pourquoi**, jamais le jeton ni le contenu : un journal
/// n'est pas l'endroit où laisser traîner une session, et le profil est la
/// donnée qu'on protège.
#[cfg(feature = "ssr")]
async fn pulled(
    session: &crate::domain::account::Session,
    place: &str,
) -> Option<crate::application::ports::PullResult> {
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Syncing>>()?;

    let error = match sync.pull(&session.access_token, None).await {
        Ok(m) => return Some(m),
        Err(error) => error,
    };

    // ── Un refus du backend est une **mesure**, pas un accident ──────────────
    //
    // `Rejected` est son `401` : il dit que ce jeton ne vaut plus rien, et c'est
    // lui qui l'a émis. Notre `expired` ne fait que le *prédire*, à partir
    // d'une durée et d'un instant que nous avons notés nous-mêmes.
    //
    // ==On ne devine pas la validité d'un jeton : celui qui la connaît est
    // celui qui l'a émis.== Le 9 décembre 2026, la prédiction disait « encore
    // bon » pendant que le backend rendait trente `401` d'affilée — et comme
    // rien ne renouvelait sur un refus, la page restait vide indéfiniment.
    if !matches!(error, crate::application::ports::AccountError::Rejected) {
        eprintln!("{place} : le backend n'a pas rendu la moisson — {error:?}");
        return None;
    }

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    // Les quatre nombres du calcul qui s'est trompé, et rien d'autre : ni le
    // jeton, ni le contenu.
    eprintln!(
        "{place} : jeton refusé alors que nous le croyions bon — reçu à {}, \
         valable {} s, fin calculée {}, maintenant {}. On renouvelle et on \
         retente une fois.",
        session.received_ms,
        session.expires_in,
        session.end_ms(),
        now
    );

    let Some(fresh) = refresh_once(session).await else {
        eprintln!("{place} : le renouvellement n'a rien rendu — la session est finie");
        return None;
    };

    // **Une seule reprise, jamais une boucle.** Si le jeton neuf est refusé à
    // son tour, le défaut n'est plus l'expiration, et réessayer ne ferait que
    // le répéter.
    match sync.pull(&fresh.access_token, None).await {
        Ok(m) => {
            eprintln!("{place} : la reprise après renouvellement a réussi");
            Some(m)
        }
        Err(error) => {
            eprintln!(
                "{place} : refusé **aussi** avec un jeton neuf — {error:?}. \
                 Ce n'est donc pas l'expiration."
            );
            None
        }
    }
}

/// Le profil du lecteur, ou rien.
///
/// Vide sans compte, et **pas une erreur** : lire sans compte est le cas normal
/// du site.
#[server(prefix = "/api", endpoint = "my-profile")]
pub async fn my_profile() -> Result<Option<crate::domain::profile::Profile>, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(None);
    };
    let Some(m) = pulled(&session, "mon-profil").await else {
        return Ok(None);
    };
    // **Une moisson reçue sans profil n'est pas la même panne.** Celle-ci dit
    // que le backend a répondu et que le compte n'en porte pas — ce qui se
    // répare chez lui, pas ici. Les deux lignes se distinguent au journal, et
    // c'est tout ce qu'on leur demande.
    if m.profile.is_none() {
        eprintln!(
            "mon-profil : moisson reçue, et sans profil — {} surlignage(s), \
             position {}",
            m.highlights.len(),
            if m.position.is_some() {
                "présente"
            } else {
                "absente"
            }
        );
    }
    Ok(m.profile)
}

/// Écrit le profil.
///
/// ## L'horodatage est posé ici, et il le faut
///
/// Le backend garde le plus récent des deux. Un profil envoyé sans horodatage
/// vaudrait zéro et **perdrait toujours** contre celui du téléphone : le
/// lecteur écrirait sa bio sur le site et la verrait revenir inchangée, sans
/// qu'aucune erreur ne le dise.
///
/// ## Les blancs sont rognés
///
/// Un nom d'usage « gloire » et « gloire » ne sont pas le même aux yeux d'une
/// comparaison, et l'un des deux vient d'un espace qu'on n'a pas vu en tapant.
#[server(prefix = "/api", endpoint = "save-my-profile")]
pub async fn save_my_profile(
    username: String,
    first_name: String,
    name: String,
    bio: String,
) -> Result<bool, ServerFnError> {
    let Some(session) = valid_session().await else {
        return Ok(false);
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Syncing>>()
        .ok_or_else(|| ServerFnError::new("synchronisation absente du contexte"))?;

    // **Trois champs que cette page ne montre pas, et qu'elle ne doit pas
    // effacer.**
    //
    // Le portrait vient de l'app, qui sait le poser. L'adresse et son
    // consentement viennent de l'app aussi, depuis le 22 septembre 2026. Les
    // trois sont relus et repassés tels quels.
    //
    // ==C'est la forme de perte la plus silencieuse qui soit== : les champs
    // portent `#[serde(default)]`, donc les omettre ne produit aucune erreur —
    // ils repartent vides, le backend garde le plus récent, et l'écriture du
    // site gagne. Le lecteur modifierait sa bio ici et perdrait l'adresse
    // saisie sur son téléphone, sans qu'une ligne le dise.
    //
    // Et le consentement moins que tout le reste : ==un consentement ne
    // s'écrase pas par effet de bord==. Le modifier depuis le site demanderait
    // une case dédiée avec son explication, ce qui est un chantier et non un
    // champ.
    let old = pulled(&session, "enregistrer-mon-profil")
        .await
        .and_then(|m| m.profile);
    let portrait = old.as_ref().and_then(|p| p.portrait.clone());
    let email = old.as_ref().map(|p| p.email.clone()).unwrap_or_default();
    let consented_emails = old.as_ref().and_then(|p| p.consented_emails);

    let profile = crate::domain::profile::Profile {
        username: username.trim().to_string(),
        first_name: first_name.trim().to_string(),
        name: name.trim().to_string(),
        bio: bio.trim().to_string(),
        email,
        consented_emails,
        portrait,
        updated_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0),
    };

    Ok(sync
        .push(&session.access_token, &[], None, Some(&profile))
        .await
        .is_ok())
}

// ─────────────────────────── les mises à jour ────────────────────────────────

/// One thing a version brought, in the reader's language when translated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightDto {
    pub title: String,
    pub text: String,
}

/// One version of the app, as the updates page shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseDto {
    pub channel: crate::domain::release::Channel,
    pub version: String,
    pub date: Option<(u16, u8, u8)>,
    pub platforms: Vec<crate::domain::release::Platform>,
    pub highlights: Vec<HighlightDto>,
    /// A beta delivery whose version is now on the App Store.
    pub released: bool,
    /// A beta delivery released for iPhone and iPad, not yet for the Mac.
    pub mac_pending: bool,
}

/// The app's versions, newest first. `column` is the translation to read:
/// `None` for French.
///
/// A version written in advance for the App Store is left out until Apple has
/// it on sale.
#[server(prefix = "/api", endpoint = "releases")]
pub async fn release_history(column: Option<usize>) -> Result<Vec<ReleaseDto>, ServerFnError> {
    use crate::domain::release::{standing, version_key, Delivery, Standing};
    use crate::infrastructure::releases::{ready, store_version, RELEASES};

    let deliveries: Vec<Delivery<'static>> = RELEASES
        .iter()
        .map(|r| Delivery {
            channel: r.channel,
            version: r.version,
            date: r.date,
            platforms: r.platforms,
        })
        .collect();
    let store = if deliveries.is_empty() {
        None
    } else {
        store_version().await
    };

    let mut list: Vec<ReleaseDto> = RELEASES
        .iter()
        .zip(&deliveries)
        .filter_map(|(release, delivery)| {
            let mut mac_pending = false;
            let (date, released) = match standing(*delivery, &deliveries, store.as_ref()) {
                Standing::Released(date) => (date, true),
                Standing::TestedThenReleased(date) => (Some(date), true),
                Standing::TestedThenReleasedExceptMac(date) => {
                    mac_pending = true;
                    (Some(date), true)
                }
                Standing::InTesting(date) => (Some(date), false),
                Standing::NotYetOnSale => return None,
            };
            // Checked after the standing, which reads every delivery.
            if !ready(release.highlights) {
                return None;
            }
            let highlights = in_language(release.highlights, column);
            Some(ReleaseDto {
                channel: release.channel,
                version: release.version.to_string(),
                date,
                platforms: release.platforms.to_vec(),
                highlights,
                released,
                mac_pending,
            })
        })
        .collect();

    list.sort_by(|a, b| (version_key(&b.version), b.date).cmp(&(version_key(&a.version), a.date)));
    Ok(list)
}

/// The highlights in the reader's language; no column means French.
#[cfg(feature = "ssr")]
fn in_language(
    highlights: &[crate::infrastructure::releases::Highlight],
    column: Option<usize>,
) -> Vec<HighlightDto> {
    let pick = |french: &str, others: &[Option<&str>; 6]| -> String {
        column
            .and_then(|c| others.get(c).copied().flatten())
            .unwrap_or(french)
            .to_string()
    };
    highlights
        .iter()
        .map(|h| HighlightDto {
            title: pick(h.title, &h.titles),
            text: pick(h.text, &h.texts),
        })
        .collect()
}

/// One day of changes to the public corpus, as the updates page shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorpusUpdateDto {
    pub date: (u16, u8, u8),
    pub highlights: Vec<HighlightDto>,
}

/// What changed in the public corpus, newest first.
#[server(prefix = "/api", endpoint = "corpus-updates")]
pub async fn corpus_history(column: Option<usize>) -> Result<Vec<CorpusUpdateDto>, ServerFnError> {
    use crate::infrastructure::releases::{ready, CORPUS_UPDATES};

    let mut list: Vec<CorpusUpdateDto> = CORPUS_UPDATES
        .iter()
        .filter(|day| ready(day.highlights))
        .map(|day| CorpusUpdateDto {
            date: day.date,
            highlights: in_language(day.highlights, column),
        })
        .collect();
    list.sort_by_key(|day| std::cmp::Reverse(day.date));
    Ok(list)
}
