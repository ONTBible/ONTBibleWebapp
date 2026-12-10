//! La frontière client ↔ serveur.
//!
//! C'est le seul module que les deux côtés partagent en entier, et c'est le
//! seul endroit où l'on sérialise. Les types qui voyagent sont donc des
//! **transports** et non des types du domaine : ils portent la forme du fil,
//! pas les invariants du métier.
//!
//! La conversion est ce qui protège le domaine. Le jour où le fil demandera un
//! champ de plus — un identifiant de fiche, un horodatage — c'est le transport
//! qui l'apprendra, pas `VersetQuotidien`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Le verset du jour, tel qu'il voyage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersetDuJourDto {
    pub renvoi: String,
    pub texte: String,
    pub chemin: String,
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
#[server(prefix = "/api", endpoint = "verset-du-jour")]
pub async fn verset_du_jour() -> Result<Option<VersetDuJourDto>, ServerFnError> {
    use std::sync::Arc;

    use crate::application::ports::{Horloge, Vivier};
    use crate::application::verset_du_jour::VersetDuJour;

    // Les deux dépendances viennent de la racine de composition, jamais d'un
    // global : c'est `main.rs` qui décide de quelle horloge et de quel vivier
    // il s'agit, et personne d'autre.
    let horloge = use_context::<Arc<dyn Horloge>>()
        .ok_or_else(|| ServerFnError::new("horloge absente du contexte"))?;
    let vivier = use_context::<Arc<dyn Vivier>>()
        .ok_or_else(|| ServerFnError::new("vivier absent du contexte"))?;

    Ok(VersetDuJour::new(horloge.as_ref(), vivier.as_ref())
        .aujourd_hui()
        .map(|v| VersetDuJourDto {
            renvoi: v.renvoi.clone(),
            texte: v.texte.clone(),
            chemin: v.chemin(),
        }))
}

// ───────────────────────────── la liseuse ─────────────────────────────────────

/// Le sommaire du corpus.
///
/// Les 70 livres, pas seulement les trois écrits : l'ampleur du chantier fait
/// partie de ce que le site dit. Un sommaire qui ne montrerait que l'écrit
/// laisserait croire que le corpus tient en trois livres.
#[server(prefix = "/api", endpoint = "sommaire")]
pub async fn sommaire() -> Result<Vec<crate::domaine::corpus::Ensemble>, ServerFnError> {
    Ok(corpus()?.sommaire().to_vec())
}

/// Une unité au sommaire d'un livre — sans son texte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UniteDto {
    pub id: String,
    pub titre: String,
    /// Le rang de l'unité dans son livre — 0 pour une introduction.
    ///
    /// La liste compose son libellé à partir de lui, au lieu de reprendre
    /// `titre` : celui-ci porte le nom du livre — « Bereshit 7 » — répété à
    /// chaque ligne alors qu'on est déjà dans *Bereshit*.
    pub numero: u32,
    /// Le renvoi classique — « 1:1 — 2:3 ». Absent sur une introduction.
    pub reference: Option<String>,
    pub brouillon: bool,
    pub versets: u32,
}

/// Un livre et la liste de ses unités.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LivreDto {
    pub id: String,
    pub titre: String,
    pub francais: String,
    pub hebreu: String,
    pub unites: Vec<UniteDto>,
    pub versets: u32,
}

/// Le sommaire d'un livre.
///
/// Il ne porte **pas** le texte des chapitres. Un livre complet pèse plusieurs
/// centaines de kilo-octets ; les envoyer pour dresser une liste de dix-neuf
/// lignes se paierait sur chaque visite, et deux fois — une pour le rendu,
/// une pour l'hydratation.
#[server(prefix = "/api", endpoint = "livre")]
pub async fn livre(id: String) -> Result<Option<LivreDto>, ServerFnError> {
    let Some(livre) = corpus()?.livre(&id) else {
        return Ok(None);
    };

    // L'introduction d'abord : c'est sa place dans le livre.
    let unites = livre
        .intro
        .iter()
        .chain(livre.chapitres.iter())
        .map(|c| UniteDto {
            id: c.id.clone(),
            titre: c.titre.clone(),
            numero: c.numero,
            reference: c.sous_titre.as_ref().and_then(|s| s.reference.clone()),
            brouillon: c.statut.est_provisoire(),
            versets: c.nombre_de_versets,
        })
        .collect();

    Ok(Some(LivreDto {
        id: livre.id.clone(),
        titre: livre.titre.clone(),
        francais: livre.francais.clone(),
        hebreu: livre.hebreu.clone(),
        unites,
        versets: livre.nombre_de_versets(),
    }))
}

/// Un voisin d'unité, pour la navigation de bas de page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoisinDto {
    pub chemin: String,
    pub titre: String,
    /// Le rang de l'unité — pour la nommer dans le registre du lecteur.
    ///
    /// Le titre seul ne suffit pas : « Bereshit 2 » ne dit pas que c'est la
    /// deuxième, et la navigation afficherait le nom ONT là où le reste de la
    /// page suit le réglage.
    pub numero: u32,
}

/// Un passage, avec ce qu'il faut pour le situer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassageDto {
    pub livre_id: String,
    pub livre_titre: String,
    /// Le nom français du livre — « Genèse » pour *Bereshit*.
    ///
    /// Il voyage pour les **métadonnées**, pas pour la page : le corps du site
    /// nomme les livres par leur titre hébreu, et c'est une décision. Mais
    /// personne ne cherche « Bereshit 1 » sans connaître déjà le projet, et
    /// c'est précisément ceux qui ne le connaissent pas qu'un moteur amène.
    pub livre_francais: String,
    pub chapitre: crate::domaine::corpus::Chapitre,
    pub precedent: Option<VoisinDto>,
    pub suivant: Option<VoisinDto>,
}

/// Un passage de la liseuse.
///
/// C'est la route qu'ouvrent les liens partagés depuis l'app — et celle que
/// l'association d'app réserve à iOS (voir [`crate::interface::association`]).
/// Elle doit donc répondre quoi qu'il arrive, y compris pour un chapitre encore
/// en brouillon : quelqu'un qui suit un lien vers un texte en cours doit voir
/// ce texte et sa mention, pas une page d'erreur.
#[server(prefix = "/api", endpoint = "passage")]
pub async fn passage(livre: String, unite: String) -> Result<Option<PassageDto>, ServerFnError> {
    let Some(ouvrage) = corpus()?.livre(&livre) else {
        return Ok(None);
    };
    let Some(chapitre) = ouvrage.chapitre(&unite) else {
        return Ok(None);
    };

    // Les voisins se prennent dans l'ordre de lecture — introduction comprise,
    // puisqu'elle se lit avant le premier chapitre.
    let ordre: Vec<&crate::domaine::corpus::Chapitre> = ouvrage
        .intro
        .iter()
        .chain(ouvrage.chapitres.iter())
        .collect();
    let rang = ordre.iter().position(|c| c.id == unite);

    let voisin = |indice: Option<usize>| {
        indice
            .and_then(|i| ordre.get(i))
            .map(|c: &&crate::domaine::corpus::Chapitre| VoisinDto {
                chemin: crate::domaine::chemins::unite(
                    crate::domaine::lecture::Arbre::CANONIQUE,
                    &livre,
                    &c.id,
                ),
                titre: c.titre.clone(),
                numero: c.numero,
            })
    };

    Ok(Some(PassageDto {
        livre_id: ouvrage.id.clone(),
        livre_titre: ouvrage.titre.clone(),
        livre_francais: ouvrage.francais.clone(),
        chapitre: chapitre.clone(),
        precedent: voisin(rang.and_then(|r| r.checked_sub(1))),
        suivant: voisin(rang.map(|r| r + 1)),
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
#[server(prefix = "/api", endpoint = "versets")]
pub async fn versets(
    livre: String,
    unite: String,
    numeros: Vec<u32>,
) -> Result<Vec<crate::domaine::texte::Verset>, ServerFnError> {
    let Some(ouvrage) = corpus()?.livre(&livre) else {
        return Ok(Vec::new());
    };
    let Some(chapitre) = ouvrage.chapitre(&unite) else {
        return Ok(Vec::new());
    };

    // L'ordre est celui de `numeros` et non celui du chapitre : une
    // démonstration cite parfois à rebours, et c'est elle qui décide.
    Ok(numeros
        .into_iter()
        .filter_map(|n| chapitre.verset(n).cloned())
        .collect())
}

/// Le résumé d'une fiche, pour l'index du lexique.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumeDto {
    /// Combien de fois le corpus emploie ce terme — zéro pour un nom propre.
    pub occurrences: u32,
    pub lemme: String,
    pub titre: String,
    pub hebreu: String,
    pub rendu: String,
    /// Vrai quand le corpus **marque** ce mot — `**mot**`, rendu en or.
    ///
    /// Elle voyage jusqu'à l'index parce que le lexique y offre les segments de
    /// l'app : « Intraduisibles » sont les marqués, « Vocabulaire fixé » les
    /// autres. Sans ce champ, les deux segments montreraient la même liste.
    pub marque: bool,
    /// L'espèce de l'entrée — un nom propre, ou un intraduisible.
    ///
    /// Elle voyage jusqu'à l'index parce que **la teinte en dépend**, et que la
    /// teinte est un contrat : l'or promet un intraduisible, la couleur du Shem
    /// promet un nom propre. Sans ce champ, l'index rendait les deux en or et
    /// apprenait au lecteur que l'or ne veut rien dire — sur la page même qui
    /// est censée le lui enseigner.
    pub est_un_nom: bool,
}

/// L'index du lexique.
#[server(prefix = "/api", endpoint = "lexique")]
pub async fn lexique() -> Result<Vec<ResumeDto>, ServerFnError> {
    Ok(glossaire()?
        .entrees()
        .iter()
        .map(|e| ResumeDto {
            occurrences: e.occurrences,
            lemme: e.lemme.clone(),
            titre: e.titre.clone(),
            hebreu: e.hebreu.clone(),
            rendu: e.rendu.clone(),
            marque: e.marque,
            est_un_nom: e.est_un_nom,
        })
        .collect())
}

/// La feuille de prononciation, qui ouvre le lexique.
///
/// **Elle traverse le domaine telle quelle**, comme l'arbre du corpus et pour
/// la même raison (voir l'en-tête de ce module) : la recopier en transport
/// ferait deux descriptions du même arbre de blocs à tenir d'accord, et une
/// `Prononciation` n'a aucun invariant que la sérialisation pourrait violer.
///
/// `None` quand le pipeline ne l'émet pas encore — le site se compile contre
/// le `dist/` qu'il trouve.
#[server(prefix = "/api", endpoint = "prononciation")]
pub async fn prononciation() -> Result<Option<crate::domaine::corpus::Prononciation>, ServerFnError>
{
    Ok(glossaire()?.prononciation().cloned())
}

/// Une fiche et ses renvois.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FicheDto {
    pub entree: crate::domaine::corpus::Entree,
    pub occurrences: Vec<crate::domaine::corpus::Occurrence>,
}

/// Une fiche du lexique.
///
/// C'est ce que promet chaque mot d'or du corpus. Les occurrences en font
/// partie : une fiche qui définit sans montrer où le terme paraît laisse le
/// lecteur avec une définition et aucun moyen de la vérifier.
#[server(prefix = "/api", endpoint = "fiche")]
pub async fn fiche(lemme: String) -> Result<Option<FicheDto>, ServerFnError> {
    let lexique = glossaire()?;
    Ok(lexique.entree(&lemme).map(|entree| FicheDto {
        entree: entree.clone(),
        occurrences: lexique.occurrences(&lemme),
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
fn glossaire() -> Result<std::sync::Arc<dyn crate::application::ports::Lexique>, ServerFnError> {
    use_context::<std::sync::Arc<dyn crate::application::ports::Lexique>>()
        .ok_or_else(|| ServerFnError::new("lexique absent du contexte"))
}

// ───────────────────────────── le compte ──────────────────────────────────────

/// Ce que le navigateur sait du compte — c'est-à-dire presque rien.
///
/// **Ni jeton, ni identité, ni adresse.** Le navigateur n'a besoin que de savoir
/// s'il faut proposer de se connecter ou de se déconnecter ; tout le reste vit
/// dans le cookie `HttpOnly`, que rien dans la page ne peut lire. Faire voyager
/// l'adresse électronique du lecteur pour l'afficher serait une donnée de plus à
/// protéger pour un gain d'affichage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EtatDuCompte {
    pub connecte: bool,
}

/// Le compte est-il ouvert ?
///
/// Lu dans le cookie, côté serveur. Une session périmée compte comme fermée :
/// le jeton d'accès ne vaut qu'une heure, et proposer « se déconnecter » à
/// quelqu'un dont la session est morte l'enverrait vers une erreur.
#[server(prefix = "/api", endpoint = "mon-compte")]
pub async fn mon_compte() -> Result<EtatDuCompte, ServerFnError> {
    Ok(EtatDuCompte {
        connecte: session_valide().await.is_some(),
    })
}

/// Ce que l'écran d'administration a le droit de montrer.
///
/// # Trois réponses, et pas une de moins
///
/// | | ce que l'écran en fait |
/// |---|---|
/// | `Ok(sujets)` | il affiche le registre |
/// | `Err(SansSession)` | il invite à se connecter |
/// | `Err(SansLeDroit)` | il dit que ce compte n'y a pas accès |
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
pub enum RefusDuRegistre {
    /// Aucune session, ou une session périmée.
    SansSession,
    /// Session valide, droit absent.
    SansLeDroit,
    /// Le backend n'a pas pu répondre. Le message dit lequel des cas.
    Indisponible(String),
}

#[server(prefix = "/api", endpoint = "le-registre")]
pub async fn le_registre() -> Result<
    Result<Vec<crate::domaine::administration::SujetDuRegistre>, RefusDuRegistre>,
    ServerFnError,
> {
    use crate::application::ports::ErreurDAdministration as Erreur;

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
    let Some(session) = session_valide().await else {
        return Ok(Err(RefusDuRegistre::SansSession));
    };

    let administration =
        use_context::<std::sync::Arc<dyn crate::application::ports::Administration>>()
            .ok_or_else(|| ServerFnError::new("administration absente du contexte"))?;

    match administration.registre(&session.access_token).await {
        Ok(sujets) => Ok(Ok(sujets)),
        Err(Erreur::SansLeDroit) => Ok(Err(RefusDuRegistre::SansLeDroit)),
        Err(Erreur::Refuse) => Ok(Err(RefusDuRegistre::SansSession)),
        Err(autre) => Ok(Err(RefusDuRegistre::Indisponible(autre.to_string()))),
    }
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
#[server(prefix = "/api", endpoint = "peut-administrer")]
pub async fn peut_administrer() -> Result<bool, ServerFnError> {
    let Some(session) = session_valide().await else {
        return Ok(false);
    };
    let administration =
        use_context::<std::sync::Arc<dyn crate::application::ports::Administration>>()
            .ok_or_else(|| ServerFnError::new("administration absente du contexte"))?;
    Ok(administration
        .mes_droits(&session.access_token)
        .await
        .map(|droits| crate::domaine::administration::peut_administrer(&droits))
        .unwrap_or(false))
}

/// Les surlignages du lecteur pour une unité.
///
/// Vide quand il n'y a pas de compte — et **pas une erreur** : lire sans compte
/// est le cas normal du site, pas une panne. Une erreur ferait afficher un
/// message d'échec à quelqu'un qui n'a rien demandé.
#[server(prefix = "/api", endpoint = "mes-surlignages")]
pub async fn mes_surlignages(
    unite: String,
) -> Result<Vec<crate::domaine::surlignage::Surlignage>, ServerFnError> {
    let Some(session) = session_valide().await else {
        return Ok(Vec::new());
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Synchronisation>>()
        .ok_or_else(|| ServerFnError::new("synchronisation absente du contexte"))?;

    match sync.tirer(&session.access_token, None).await {
        Ok(moisson) => Ok(moisson
            .highlights
            .into_iter()
            // On filtre sur l'unité **et** sur la visibilité : le backend rend
            // tout le corpus et les pierres tombales avec. Les garder ici
            // dessinerait des surlignages que le lecteur a effacés ailleurs.
            .filter(|s| s.chapter_id == unite && s.visible())
            .collect()),
        // Une synchronisation qui échoue ne doit pas empêcher de lire : la page
        // s'affiche sans les marques, ce qui est exactement l'état de quelqu'un
        // qui n'a pas de compte.
        Err(_) => Ok(Vec::new()),
    }
}

/// Pose, change ou retire un surlignage.
///
/// `couleur` absente veut dire **retirer** — et c'est une pierre tombale qu'on
/// envoie, pas une absence. Le commentaire de l'app dit pourquoi :
///
/// > « Supprimer physiquement un surlignage ne se synchronise pas : l'appareil
/// > qui efface n'a plus rien à envoyer, et celui qui reçoit ne voit qu'un objet
/// > manquant — indistinguable d'un objet qu'il n'a pas encore. Il le renvoie
/// > donc, et le surlignage ressuscite au prochain échange. »
#[server(prefix = "/api", endpoint = "poser-surlignage")]
pub async fn poser_surlignage(
    livre: String,
    unite: String,
    versets: Vec<u32>,
    couleur: Option<String>,
    note: Option<String>,
) -> Result<bool, ServerFnError> {
    let Some(session) = session_valide().await else {
        return Ok(false);
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Synchronisation>>()
        .ok_or_else(|| ServerFnError::new("synchronisation absente du contexte"))?;

    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let marques: Vec<crate::domaine::surlignage::Surlignage> = versets
        .into_iter()
        .map(|verset| crate::domaine::surlignage::Surlignage {
            // L'identifiant est composé et non tiré au hasard : le backend
            // apparie par `(chapter_id, verse)`, donc un identifiant neuf à
            // chaque envoi ne créerait pas de doublon — mais il rendrait deux
            // envois du même geste indiscernables dans les journaux.
            id: format!("{unite}-{verset}"),
            book_id: livre.clone(),
            chapter_id: unite.clone(),
            verse: verset,
            // Une pierre tombale garde une couleur, et l'app note qu'elle n'a
            // plus d'importance : « si elle est inconnue, on retombe sur une
            // valeur quelconque plutôt que de perdre la suppression ».
            color: couleur.clone().unwrap_or_else(|| "gold".to_string()),
            note: note.clone().filter(|n| !n.trim().is_empty()),
            updated_at: maintenant,
            deleted: couleur.is_none(),
        })
        .collect();

    // Aucune position ici : poser une couleur n'est pas lire. Elles voyagent
    // par la même route parce que le backend n'en offre qu'une, pas parce
    // qu'elles vont ensemble — mêler les deux ferait avancer le signet du
    // lecteur chaque fois qu'il surligne un verset qu'il vient de retrouver.
    Ok(sync
        .pousser(&session.access_token, &marques, None, None)
        .await
        .is_ok())
}

/// Où le lecteur en était, la dernière fois.
///
/// Vide sans compte, et **pas une erreur** — même règle que pour les
/// surlignages : lire sans compte est le cas normal du site.
#[server(prefix = "/api", endpoint = "ma-position")]
pub async fn ma_position() -> Result<Option<crate::domaine::surlignage::Position>, ServerFnError> {
    let Some(session) = session_valide().await else {
        return Ok(None);
    };
    Ok(moisson(&session, "ma-position")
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
#[server(prefix = "/api", endpoint = "retenir-la-position")]
pub async fn retenir_la_position(
    livre: String,
    unite: String,
    titre: String,
    verset: u32,
) -> Result<bool, ServerFnError> {
    let Some(session) = session_valide().await else {
        return Ok(false);
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Synchronisation>>()
        .ok_or_else(|| ServerFnError::new("synchronisation absente du contexte"))?;

    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let position = crate::domaine::surlignage::Position {
        book_id: livre,
        chapter_id: unite,
        chapter_title: titre,
        verse: verset,
        updated_at: maintenant,
    };

    // Aucun surlignage : on ne pousse que la position. Le backend accepte une
    // liste vide — son `highlights` porte `#[serde(default)]` — et une liste
    // vide ne supprime rien, elle n'apparie simplement avec rien.
    Ok(sync
        .pousser(&session.access_token, &[], Some(&position), None)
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
pub struct VersetSurligne {
    pub livre_id: String,
    /// Le titre du livre, tel qu'on l'affiche — « Bereshit ».
    pub livre_titre: String,
    /// Son nom français — « Genèse ». L'app le pose sous le titre dans l'en-tête
    /// de chaque livre ; sans lui, un lecteur qui connaît « Genèse » et pas
    /// « Bereshit » ne reconnaît pas la section où il a marqué.
    pub livre_francais: String,
    pub unite_id: String,
    /// Le titre de l'unité — « Bereshit 1 ».
    pub unite_titre: String,
    pub verset: u32,
    /// Le texte du verset, recomposé depuis le corpus.
    pub texte: String,
    /// La couleur, telle qu'elle voyage — `gold`, `olive`…
    pub couleur: String,
    pub note: Option<String>,
    /// Millisecondes depuis l'époque, pour trier du plus récent au plus ancien.
    pub quand: i64,
    /// La date, déjà écrite — « 12 août 2026 ».
    ///
    /// Composée **côté serveur** parce que `chrono` n'entre que sous `ssr` : le
    /// faire dans le navigateur demanderait de l'embarquer dans le wasm pour
    /// écrire cinq mots. Et le rendu du serveur porte alors la date, donc elle
    /// est là avant l'hydratation comme pour le reste de la page.
    pub quand_affiche: String,
}

/// Écrit une date française à partir d'un instant en millisecondes.
///
/// Le mois est en toutes lettres et non abrégé : l'app abrège parce qu'une
/// ligne de liste sur téléphone est étroite, le site a la place. Les deux
/// disent la même date.
#[cfg(feature = "ssr")]
fn date_francaise(ms: i64) -> String {
    use chrono::Datelike;
    const MOIS: [&str; 12] = [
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
    let Some(quand) = chrono::DateTime::from_timestamp_millis(ms) else {
        return String::new();
    };
    let jour = quand.day();
    // « 1er », et seulement le premier : c'est l'usage français, et « 1 août »
    // se lit comme une coquille.
    let ordinal = if jour == 1 {
        "1ᵉʳ".to_string()
    } else {
        jour.to_string()
    };
    format!(
        "{ordinal} {} {}",
        MOIS[(quand.month0() as usize).min(11)],
        quand.year()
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
#[server(prefix = "/api", endpoint = "mes-versets")]
pub async fn mes_versets() -> Result<Vec<VersetSurligne>, ServerFnError> {
    let Some(session) = session_valide().await else {
        return Ok(Vec::new());
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Synchronisation>>()
        .ok_or_else(|| ServerFnError::new("synchronisation absente du contexte"))?;
    let corpus = corpus()?;

    let Ok(moisson) = sync.tirer(&session.access_token, None).await else {
        return Ok(Vec::new());
    };

    let mut trouves: Vec<VersetSurligne> = Vec::new();
    for marque in moisson.highlights {
        // Les pierres tombales et les couleurs inconnues n'entrent pas : la
        // première est une suppression venue d'un autre appareil, la seconde
        // vient d'une version plus récente de l'app.
        if !marque.visible() {
            continue;
        }
        let Some(livre) = corpus.livre(&marque.book_id) else {
            continue;
        };
        let Some(unite) = livre.chapitre(&marque.chapter_id) else {
            continue;
        };
        // Un verset qui n'existe plus — unité renumérotée, passage réécrit — est
        // **omis** plutôt que rendu vide. La marque survit côté serveur ; c'est
        // seulement la ligne qui n'a rien à montrer.
        let Some(verset) = unite.verset(marque.verse) else {
            continue;
        };

        trouves.push(VersetSurligne {
            livre_francais: livre.francais.clone(),
            quand_affiche: date_francaise(marque.updated_at),
            livre_id: marque.book_id.clone(),
            livre_titre: livre.titre.clone(),
            unite_id: marque.chapter_id.clone(),
            unite_titre: unite.titre.clone(),
            verset: marque.verse,
            texte: verset.corps(),
            couleur: marque.color.clone(),
            note: marque.note.clone(),
            quand: marque.updated_at,
        });
    }

    // L'ordre du corpus : par livre tel qu'il est rangé, puis par unité, puis
    // par verset. On s'appuie sur le sommaire plutôt que sur l'alphabet — un
    // corpus n'est pas rangé par nom.
    let rang_du_livre = |id: &str| {
        corpus
            .sommaire()
            .iter()
            .flat_map(|e| e.sections.iter())
            .flat_map(|s| s.livres.iter())
            .position(|l| l.id == id)
            .unwrap_or(usize::MAX)
    };
    trouves.sort_by(|a, b| {
        rang_du_livre(&a.livre_id)
            .cmp(&rang_du_livre(&b.livre_id))
            .then(a.unite_id.cmp(&b.unite_id))
            .then(a.verset.cmp(&b.verset))
    });

    Ok(trouves)
}

/// La session du cookie, si elle vaut encore.
///
/// Trois causes d'absence, indistinguables ici et c'est voulu : pas de cookie,
/// cookie illisible, session périmée. Dans les trois cas le site se comporte
/// comme s'il n'y avait pas de compte — le seul comportement qui ne ment pas.
#[cfg(feature = "ssr")]
async fn session_valide() -> Option<crate::domaine::compte::Session> {
    use crate::interface::compte::{lire_cookie, COOKIE_SESSION};

    // `extract` plutôt que le contexte : Leptos n'y met pas la requête, et
    // l'extracteur d'axum est le chemin prévu depuis une fonction serveur.
    let entetes: axum::http::HeaderMap = leptos_axum::extract().await.ok()?;
    let brut = lire_cookie(&entetes, COOKIE_SESSION)?;
    let decode = percent_decode(&brut);
    let session: crate::domaine::compte::Session = serde_json::from_str(&decode).ok()?;

    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis() as i64;

    if !session.perimee(maintenant) {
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
    // Le coût de cette phrase : `renouveler` était **déclaré au port et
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
    if let Some(deja) = use_context::<SessionRenouvelee>() {
        return Some(deja.0);
    }

    renouveler_la_session(&session).await
}

/// La session de cette requête, renouvelée **une seule fois** quelle que soit
/// la raison — horloge dépassée, ou refus du backend.
#[cfg(feature = "ssr")]
async fn renouveler_une_fois(
    session: &crate::domaine::compte::Session,
) -> Option<crate::domaine::compte::Session> {
    if let Some(deja) = use_context::<SessionRenouvelee>() {
        // Déjà renouvelée dans cette requête. La rendre de nouveau ferait
        // présenter deux fois le même jeton à usage unique, et le second appel
        // serait refusé — c'est la panne qu'on répare, pas celle qu'on rejoue.
        return (deja.0.access_token != session.access_token).then_some(deja.0);
    }
    renouveler_la_session(session).await
}

/// Échange le jeton de rafraîchissement contre une session neuve.
///
/// ## Pourquoi ce n'est plus une branche de `session_valide`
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
async fn renouveler_la_session(
    session: &crate::domaine::compte::Session,
) -> Option<crate::domaine::compte::Session> {
    let comptes = use_context::<std::sync::Arc<dyn crate::application::ports::Comptes>>()?;
    // **Le renouvellement qui échoue est la panne la plus silencieuse du
    // compte**, et la plus probable : le commentaire ci-dessus dit lui-même que
    // deux requêtes parallèles du navigateur présentent le **même** jeton à
    // usage unique, et que la seconde est alors refusée. Le lecteur obtient
    // une page où son compte est ouvert et où tout le reste est vide.
    //
    // On ne le répare pas ici — ça demande de coordonner deux requêtes, ce que
    // ce code ne peut pas. On le **nomme**, pour qu'il cesse d'être
    // indiscernable d'un compte neuf.
    let fraiche = match comptes.renouveler(&session.refresh_token).await {
        Ok(fraiche) => fraiche,
        Err(erreur) => {
            eprintln!(
                "session : le renouvellement a échoué — {erreur:?}. Le cookie \
                 était là et la session périmée ; cette requête se comporte \
                 donc comme s'il n'y avait pas de compte."
            );
            return None;
        }
    };

    // Le cookie repart pour soixante jours — la durée du jeton de
    // rafraîchissement, pas celle du jeton d'accès. C'est ce que fait déjà
    // `compte::retour`, et deux durées différentes pour un même cookie
    // finiraient par en faire deux comportements.
    if let Some(reponse) = use_context::<leptos_axum::ResponseOptions>() {
        if let Ok(serialisee) = serde_json::to_string(&fraiche) {
            let biscuit = crate::interface::compte::cookie_de_session(&serialisee);
            if let Ok(valeur) = axum::http::HeaderValue::from_str(&biscuit) {
                reponse.append_header(axum::http::header::SET_COOKIE, valeur);
            }
        }
    }

    provide_context(SessionRenouvelee(fraiche.clone()));
    Some(fraiche)
}

/// La session renouvelée pendant cette requête, s'il y en a eu une.
///
/// Elle vit dans le contexte de la requête et nulle part ailleurs : c'est ce qui
/// borne le renouvellement à un par requête sans rien retenir entre elles.
#[cfg(feature = "ssr")]
#[derive(Clone)]
struct SessionRenouvelee(crate::domaine::compte::Session);

/// Décodage d'un composant d'adresse — l'inverse de `interface::compte::encoder`.
#[cfg(feature = "ssr")]
fn percent_decode(valeur: &str) -> String {
    let octets = valeur.as_bytes();
    let mut sortie = Vec::with_capacity(octets.len());
    let mut i = 0;
    while i < octets.len() {
        if octets[i] == b'%' && i + 2 < octets.len() {
            if let Ok(octet) = u8::from_str_radix(
                std::str::from_utf8(&octets[i + 1..i + 3]).unwrap_or("zz"),
                16,
            ) {
                sortie.push(octet);
                i += 3;
                continue;
            }
        }
        sortie.push(octets[i]);
        i += 1;
    }
    String::from_utf8_lossy(&sortie).into_owned()
}

/// Une trouvaille, telle que la page l'affiche.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrouvailleDto {
    pub livre_id: String,
    pub livre_titre: String,
    pub unite_id: String,
    pub unite_titre: String,
    /// `0` hors d'un verset — un titre de section, une introduction.
    pub verset: u32,
    pub extrait: String,
    /// Vrai quand la trouvaille est dans une glose et non dans le corps.
    pub dans_une_glose: bool,
}

/// Cherche dans le corpus.
///
/// ## Pourquoi côté serveur
///
/// L'index fait 698 Ko. L'app l'embarque parce qu'elle doit chercher hors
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
#[server(prefix = "/api", endpoint = "rechercher")]
pub async fn rechercher(
    requete: String,
    portee: String,
) -> Result<Vec<TrouvailleDto>, ServerFnError> {
    use crate::domaine::recherche::{Niveau, Portee};

    let corpus = corpus()?;
    let ou = Portee::depuis_cle(&portee);

    let mut sortie = Vec::new();
    for t in crate::infrastructure::recherche::chercher(&requete, ou) {
        let Some(livre) = corpus.livre(&t.livre_id) else {
            continue;
        };
        let Some(unite) = livre.chapitre(&t.unite_id) else {
            continue;
        };
        sortie.push(TrouvailleDto {
            livre_titre: livre.titre.clone(),
            unite_titre: unite.titre.clone(),
            livre_id: t.livre_id,
            unite_id: t.unite_id,
            verset: t.verset,
            extrait: t.extrait,
            dans_une_glose: t.niveau == Niveau::Glose,
        });
    }
    Ok(sortie)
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
async fn moisson(
    session: &crate::domaine::compte::Session,
    ou: &str,
) -> Option<crate::application::ports::Moisson> {
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Synchronisation>>()?;

    let erreur = match sync.tirer(&session.access_token, None).await {
        Ok(m) => return Some(m),
        Err(erreur) => erreur,
    };

    // ── Un refus du backend est une **mesure**, pas un accident ──────────────
    //
    // `Refuse` est son `401` : il dit que ce jeton ne vaut plus rien, et c'est
    // lui qui l'a émis. Notre `perimee` ne fait que le *prédire*, à partir
    // d'une durée et d'un instant que nous avons notés nous-mêmes.
    //
    // ==On ne devine pas la validité d'un jeton : celui qui la connaît est
    // celui qui l'a émis.== Le 9 décembre 2026, la prédiction disait « encore
    // bon » pendant que le backend rendait trente `401` d'affilée — et comme
    // rien ne renouvelait sur un refus, la page restait vide indéfiniment.
    if !matches!(erreur, crate::application::ports::ErreurDeCompte::Refuse) {
        eprintln!("{ou} : le backend n'a pas rendu la moisson — {erreur:?}");
        return None;
    }

    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    // Les quatre nombres du calcul qui s'est trompé, et rien d'autre : ni le
    // jeton, ni le contenu.
    eprintln!(
        "{ou} : jeton refusé alors que nous le croyions bon — reçu à {}, \
         valable {} s, fin calculée {}, maintenant {}. On renouvelle et on \
         retente une fois.",
        session.recu_ms,
        session.expires_in,
        session.fin_ms(),
        maintenant
    );

    let Some(fraiche) = renouveler_une_fois(session).await else {
        eprintln!("{ou} : le renouvellement n'a rien rendu — la session est finie");
        return None;
    };

    // **Une seule reprise, jamais une boucle.** Si le jeton neuf est refusé à
    // son tour, le défaut n'est plus l'expiration, et réessayer ne ferait que
    // le répéter.
    match sync.tirer(&fraiche.access_token, None).await {
        Ok(m) => {
            eprintln!("{ou} : la reprise après renouvellement a réussi");
            Some(m)
        }
        Err(erreur) => {
            eprintln!(
                "{ou} : refusé **aussi** avec un jeton neuf — {erreur:?}. \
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
#[server(prefix = "/api", endpoint = "mon-profil")]
pub async fn mon_profil() -> Result<Option<crate::domaine::profil::Profil>, ServerFnError> {
    let Some(session) = session_valide().await else {
        return Ok(None);
    };
    let Some(m) = moisson(&session, "mon-profil").await else {
        return Ok(None);
    };
    // **Une moisson reçue sans profil n'est pas la même panne.** Celle-ci dit
    // que le backend a répondu et que le compte n'en porte pas — ce qui se
    // répare chez lui, pas ici. Les deux lignes se distinguent au journal, et
    // c'est tout ce qu'on leur demande.
    if m.profil.is_none() {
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
    Ok(m.profil)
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
#[server(prefix = "/api", endpoint = "enregistrer-mon-profil")]
pub async fn enregistrer_mon_profil(
    nom_dusage: String,
    prenom: String,
    nom: String,
    bio: String,
) -> Result<bool, ServerFnError> {
    let Some(session) = session_valide().await else {
        return Ok(false);
    };
    let sync = use_context::<std::sync::Arc<dyn crate::application::ports::Synchronisation>>()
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
    let ancien = moisson(&session, "enregistrer-mon-profil")
        .await
        .and_then(|m| m.profil);
    let portrait = ancien.as_ref().and_then(|p| p.portrait.clone());
    let courriel = ancien
        .as_ref()
        .map(|p| p.courriel.clone())
        .unwrap_or_default();
    let courriels_consentis = ancien.as_ref().and_then(|p| p.courriels_consentis);

    let profil = crate::domaine::profil::Profil {
        nom_dusage: nom_dusage.trim().to_string(),
        prenom: prenom.trim().to_string(),
        nom: nom.trim().to_string(),
        bio: bio.trim().to_string(),
        courriel,
        courriels_consentis,
        portrait,
        updated_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0),
    };

    Ok(sync
        .pousser(&session.access_token, &[], None, Some(&profil))
        .await
        .is_ok())
}
