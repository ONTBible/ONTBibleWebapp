//! Le corpus et le lexique : les noms dans le programme, le texte sur l'étagère.
//!
//! ## Une seule copie
//!
//! Le corpus vit dans `ONTBibleApp/dist/`, produit par le pipeline. La règle du
//! projet est qu'il n'en existe **qu'une** : `build.rs` le lit chez le voisin à
//! la compilation, et rien n'est recopié dans ce dépôt. Rafraîchir le corpus
//! demande de rejouer le pipeline **puis** de recompiler.
//!
//! ## Ce que le programme porte, et ce qu'il va chercher — 25 décembre 2026
//!
//! Il portait tout, 8,6 Mo de texte, et chaque livre l'alourdissait : une Lambda
//! a une limite dure de 250 Mo, et une visite touche une unité, pas soixante-dix
//! livres. Il ne porte plus que ce que toutes les pages demandent — le plan, les
//! noms des livres et de leurs unités, les noms du lexique.
//!
//! Le texte se lit à la demande (`infrastructure::shelves`), une unité ou une
//! fiche à la fois, puis se garde en mémoire. `build.rs` le découpe et donne à
//! chaque morceau l'empreinte de son contenu pour nom ; l'index embarqué porte
//! ces noms, donc **ce programme lit toujours le texte avec lequel il a été
//! compilé**, même pendant un déploiement et même après un retour en arrière.

use std::collections::HashMap;
use std::sync::Arc;

use crate::application::ports::{Corpus, FullEntry, Lexicon, LexiconSlice, TextUnavailable};
use crate::domain::corpus::{
    Block, Book, BookEntry, Chapter, Collection, Container, LexiconSummary, Occurrence,
    Pronunciation, Section, Status, Subtitle, Unit,
};
use crate::domain::lexicon::{GreekForm, LexiconQuery, SourceLanguage, WordNature};
use crate::domain::text::{LevelThreeTarget, Node, ReferenceScope, ReferenceTarget, Verse};
use crate::infrastructure::lexicon_catalog::{self, Catalog};
use crate::infrastructure::shelves::{Reader, Shelves};

const PLAN: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ONTBibleApp/dist/corpus.json"
));

/// The names, and the piece that holds the text of each — written by `build.rs`
/// (`shelve_the_text`), which is the only one to know this shape.
const INDEX: &str = include_str!(concat!(env!("OUT_DIR"), "/index.json"));

#[derive(serde::Deserialize)]
struct Index {
    books: Vec<BookNames>,
    glossary: Vec<GlossaryNames>,
    shemot: Vec<ShemNames>,
    /// The words of the other source languages — Greek today. Empty when the
    /// pipeline emits none.
    source_words: Vec<SourceWordNames>,
    search: String,
}

#[derive(serde::Deserialize)]
struct BookNames {
    id: String,
    title: String,
    #[serde(default)]
    short: Option<String>,
    french: String,
    hebrew: Option<String>,
    intro: Option<UnitNames>,
    chapters: Vec<UnitNames>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct UnitNames {
    id: String,
    n: u32,
    title: String,
    subtitle: Option<pipeline::Subtitle>,
    status: pipeline::Status,
    verse_count: u32,
    piece: String,
}

#[derive(serde::Deserialize)]
struct GlossaryNames {
    lemma: String,
    title: String,
    tagged: bool,
    forms: Vec<String>,
    hebrew: Option<String>,
    rendering: Option<String>,
    count: u32,
    #[serde(rename = "sourceSection")]
    source_section: Option<String>,
    nature: Option<String>,
    language: Option<String>,
    /// Le grec d'un mot dont la source en déclare (ONTBibleApp#1147).
    #[serde(default)]
    greek: Vec<GreekForm>,
    piece: String,
}

/// Les **Shemot** — les noms propres hébreux.
///
/// Un Shem n'a ni forme fléchie, ni rendu français : le pipeline les émet donc
/// dans leur propre fichier. Son écriture d'origine est hébraïque, araméenne,
/// grecque, ou deux à la fois.
#[derive(serde::Deserialize)]
struct ShemNames {
    /// What the name designates (« personne », « lieu », « nom divin »…).
    #[serde(default)]
    natures: Vec<String>,
    lemma: String,
    title: String,
    hebrew: Option<String>,
    language: Option<String>,
    #[serde(default)]
    greek: Vec<GreekForm>,
    #[serde(default, rename = "sourceForms")]
    source_forms: Vec<pipeline::SourceForm>,
    #[serde(default, rename = "bodyCount")]
    body_count: u32,
    piece: String,
}

/// A word of a source language, from the index of its lexicon.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SourceWordNames {
    key: String,
    title: String,
    greek: String,
    language: Option<String>,
    nature: Option<String>,
    strong: Option<String>,
    #[serde(default)]
    forms: Vec<String>,
    #[serde(default)]
    greek_forms: Vec<String>,
    piece: String,
}

/// What the shelf holds for a lexicon entry.
#[derive(serde::Deserialize)]
struct EntryText {
    definition: Vec<pipeline::Block>,
    occurrences: Vec<pipeline::Occurrence>,
}

fn index() -> Result<Index, serde_json::Error> {
    serde_json::from_str(INDEX)
}

/// The piece that holds the search index.
pub(super) fn search_piece() -> Result<String, serde_json::Error> {
    index().map(|index| index.search)
}

/// La feuille de prononciation — `lexique/prononciation.md`, passée en blocs.
///
/// **Elle reste dans le programme** : six kilo-octets, et la carte qui y mène
/// est en tête du lexique.
const PRONUNCIATION: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ONTBibleApp/dist/prononciation.json"
));

/// La table des renommages de la réforme de la graphie (ONTBibleTranslation#195)
/// — `dist/renames.json`, recopié par `build.rs`, vide quand le pipeline ne
/// l'émet pas encore.
const RENAMES: &str = include_str!(concat!(env!("OUT_DIR"), "/renames.json"));

/// La seule forme de la table que ce site sait lire. Une autre est refusée
/// plutôt que lue de travers : une ancienne adresse mal renvoyée est un 301,
/// et un 301 ne se reprend pas.
pub const RENAMES_SCHEMA: u32 = 1;

#[derive(serde::Deserialize)]
struct RenamesFile {
    schema: u32,
    #[serde(default)]
    lexicon: Vec<RenamePair>,
}

#[derive(serde::Deserialize)]
struct RenamePair {
    from: String,
    to: String,
}

/// Les renommages du lexique, tels que le pipeline les a recopiés du vault.
pub fn spelling_renames() -> Result<Vec<crate::domain::corpus::Rename>, String> {
    parse_renames(RENAMES)
}

fn parse_renames(source: &str) -> Result<Vec<crate::domain::corpus::Rename>, String> {
    let file: RenamesFile =
        serde_json::from_str(source).map_err(|e| format!("renames.json illisible : {e}"))?;
    if file.schema != RENAMES_SCHEMA {
        return Err(format!(
            "renames.json porte le schéma {}, ce site ne lit que le {RENAMES_SCHEMA}",
            file.schema
        ));
    }
    Ok(file
        .lexicon
        .into_iter()
        .map(|pair| crate::domain::corpus::Rename {
            from: pair.from,
            to: pair.to,
        })
        .collect())
}

// ───────────────────────────── la traduction ──────────────────────────────────
//
// Les formes du pipeline **ne sont plus décrites ici**. Elles viennent de
// `ont::schema`, la caisse du pipeline, qui est désormais l'unique description
// du contrat côté Rust.
//
// Ce qu'il y avait avant : 450 lignes de DTO qui redisaient, champ par champ,
// ce que le pipeline écrit déjà. Une troisième description après le TypeScript
// et le Swift — et trois descriptions du même contrat finissent par diverger.
//
// Quand elles divergeaient, le défaut était **muet**. Un type de nœud absent du
// relevé tombait dans une porte de sortie `#[serde(other)]`, la page
// s'affichait, et il manquait un mot. C'est arrivé sur `heb`, `link`, `quote`
// et `table`, qui ne vivent que dans les définitions du lexique et jamais dans
// un chapitre : le premier relevé n'avait parcouru que les chapitres.
//
// Cette porte de sortie n'existe plus, et c'est le vrai gain. Un type ajouté au
// pipeline **casse la compilation du site** — le `match` ci-dessous n'est plus
// exhaustif. Le garde-fou n'est plus un test qu'il faut penser à écrire ; c'est
// le compilateur.
//
// Le prix, honnêtement : un `dist/` périmé — produit par un pipeline plus
// récent que le site qu'on compile — ne s'analyse plus « en partie », il
// échoue. C'est le comportement voulu. Les deux naissent du même commit dans la
// CI, et en local `cargo` recompile dès que `dist/` bouge.

use ont::schema as pipeline;

fn to_nodes(sources: Vec<pipeline::Inline>) -> Vec<Node> {
    sources.into_iter().map(to_node).collect()
}

fn to_hebrew(
    transliteration: String,
    hebrew: String,
    cible: Option<pipeline::CibleDuNiveauTrois>,
    trailing: Vec<Node>,
) -> Node {
    Node::Hebrew {
        transliteration,
        hebrew,
        // Le `match` est exhaustif : une troisième destination ajoutée au
        // pipeline casserait la compilation du site au lieu de s'y perdre.
        target: cible.map(|c| match c {
            pipeline::CibleDuNiveauTrois::Term { lemma } => LevelThreeTarget::Term(lemma),
            pipeline::CibleDuNiveauTrois::Shem { lemma } => LevelThreeTarget::Shem(lemma),
        }),
        trailing,
    }
}

fn to_node(source: pipeline::Inline) -> Node {
    match source {
        pipeline::Inline::Text { v } => Node::Text(v),
        pipeline::Inline::Term { v, lemma } => Node::Untranslatable { word: v, lemma },
        // Un Shem porte la même forme qu'un `Term` — un mot et le lemme de sa
        // fiche — et s'en distingue par ce qu'il promet : un nom propre, non un
        // intraduisible. Le rendu les sépare par la couleur, pas par la forme.
        pipeline::Inline::Shem { v, lemma } => Node::Shem { word: v, lemma },
        pipeline::Inline::Accentuation { children } => Node::Emphasis(to_nodes(children)),
        pipeline::Inline::Gloss { children } => Node::Gloss(to_nodes(children)),
        pipeline::Inline::Em { children } => Node::Em(to_nodes(children)),
        pipeline::Inline::Translit {
            translit,
            hebrew,
            cible,
            trailing,
        } => to_hebrew(
            translit,
            hebrew,
            cible,
            to_nodes(trailing.unwrap_or_default()),
        ),
        pipeline::Inline::Renvoi { v, cible } => Node::CrossReference {
            label: v,
            target: cible,
        },
        // Une référence biblique. `systeme` et `chapitre` ne traversent pas :
        // le libellé les porte déjà sous la forme que le lecteur lit, et la
        // navigation n'a besoin que de `cible`. Les recopier donnerait deux
        // écritures du même fait, dont l'une finirait par mentir.
        //
        // `portee`, elle, traverse — non pour servir, mais pour que son `match`
        // exhaustif fasse rougir la compilation si le pipeline en ajoute une
        // quatrième.
        pipeline::Inline::Reference {
            v,
            livre,
            portee,
            cible,
            ..
        } => Node::Reference {
            label: v,
            cited_book: livre,
            scope: match portee {
                pipeline::PorteeDeLaReference::Chapitre => ReferenceScope::Chapter,
                pipeline::PorteeDeLaReference::Verset { n } => ReferenceScope::Verse { n },
                pipeline::PorteeDeLaReference::Plage { premier, dernier } => {
                    ReferenceScope::Range {
                        first: premier,
                        last: dernier,
                    }
                }
            },
            target: cible.map(|c| ReferenceTarget {
                book: c.livre,
                unit: c.unite,
                verse: c.verset,
            }),
        },
        pipeline::Inline::Heb { v } => Node::BareHebrew(v),
        pipeline::Inline::Link { href, children } => Node::Link {
            href,
            children: to_nodes(children),
        },
        pipeline::Inline::Break => Node::Break,
    }
}

fn to_blocks(sources: Vec<pipeline::Block>) -> Vec<Block> {
    sources.into_iter().map(to_block).collect()
}

fn to_block(source: pipeline::Block) -> Block {
    match source {
        pipeline::Block::Verses { verses } => Block::Verses(
            verses
                .into_iter()
                .map(|v| Verse {
                    number: v.n,
                    nodes: to_nodes(v.nodes),
                })
                .collect(),
        ),
        pipeline::Block::Heading { level, nodes } => Block::Title {
            level,
            nodes: to_nodes(nodes),
        },
        pipeline::Block::List { ordered, items } => Block::List {
            ordered,
            items: items.into_iter().map(to_nodes).collect(),
        },
        pipeline::Block::Para { nodes } => Block::Paragraph(to_nodes(nodes)),
        pipeline::Block::Quote { nodes } => Block::Quote(to_nodes(nodes)),
        pipeline::Block::Table { headers, rows } => Block::Table {
            headers: headers.into_iter().map(to_nodes).collect(),
            rows: rows
                .into_iter()
                .map(|line| line.into_iter().map(to_nodes).collect())
                .collect(),
        },
        pipeline::Block::Rule => Block::Rule,
    }
}

fn to_subtitle(source: pipeline::Subtitle) -> Subtitle {
    Subtitle {
        french: source.french,
        hebrew: source.hebrew,
        reference: source.reference,
    }
}

/// Le pipeline connaît un troisième statut, l'atelier — les unités en cours
/// d'écriture, que `dist/` ne publie jamais.
///
/// **Replier, et non tomber.** Un `unreachable!()` rendrait 500 sur une page
/// pour un cas que deux gardes déclarent impossible. La doctrine du dépôt est
/// l'inverse (§8 bis) : tolérer en production, refuser à `cargo test` — ici,
/// `no_workshop_unit_is_published`.
///
/// Named by no arm since 24 December 2026: ONTBibleApp renames « atelier » to
/// « workshop » (#929), and this variant keeps its old name only until no client
/// spells it. The price is the exhaustiveness of this one arm.
fn to_status(source: pipeline::Status) -> Status {
    match source {
        pipeline::Status::Locked => Status::Complete,
        pipeline::Status::Brouillon => Status::Draft,
        _ => Status::Draft,
    }
}

fn to_chapter(source: pipeline::Chapter) -> Chapter {
    Chapter {
        id: source.id,
        book: source.book_id,
        number: source.n,
        title: source.title,
        subtitle: source.subtitle.map(to_subtitle),
        status: to_status(source.status),
        blocks: to_blocks(source.blocks),
        notes: source
            .footer
            .map(|p| to_blocks(p.notes))
            .unwrap_or_default(),
        verse_count: source.verse_count,
    }
}

fn to_occurrence(source: pipeline::Occurrence) -> Occurrence {
    Occurrence {
        book: source.book_id,
        chapter: source.chapter_id,
        verse: source.verse,
        shape: source.form,
        excerpt: source.snippet,
        in_gloss: source.level == pipeline::TermLevel::Gloss,
    }
}

// ───────────────────────────── les noms ───────────────────────────────────────

/// The pieces of a book: unit id → the piece that holds its text.
type Pieces = HashMap<String, String>;

fn to_book(source: BookNames) -> (Book, Pieces) {
    let mut pieces = Pieces::new();
    let mut unit = |source: UnitNames| {
        pieces.insert(source.id.clone(), source.piece);
        Unit {
            id: source.id,
            number: source.n,
            title: source.title,
            subtitle: source.subtitle.map(to_subtitle),
            status: to_status(source.status),
            verse_count: source.verse_count,
        }
    };
    let book = Book {
        id: source.id,
        title: source.title,
        short: source.short,
        french: source.french,
        hebrew: source.hebrew.unwrap_or_default(),
        intro: source.intro.map(&mut unit),
        chapters: source.chapters.into_iter().map(unit).collect(),
    };
    (book, pieces)
}

/// The languages an entry announces: only those whose script it shows.
///
/// Hebrew is what a card gets when it declares nothing, so Hebrew without a
/// Hebrew form says nothing — « L'aveugle de naissance » is not a Hebrew name,
/// and a Latin word is not a Hebrew word (ONTBibleApp#1147).
fn shown_languages(
    code: Option<&str>,
    hebrew: &str,
    greek: &[GreekForm],
    slavonic: &[String],
) -> Vec<SourceLanguage> {
    let declared = SourceLanguage::from_code(code);
    let mut languages = Vec::new();
    if declared != SourceLanguage::Hebrew || !hebrew.is_empty() {
        languages.push(declared);
    }
    if !greek.is_empty() && !languages.contains(&SourceLanguage::Greek) {
        languages.push(SourceLanguage::Greek);
    }
    if !slavonic.is_empty() && !languages.contains(&SourceLanguage::Slavonic) {
        languages.push(SourceLanguage::Slavonic);
    }
    languages
}

/// The nature the pipeline gives a name of YHWH.
const DIVINE_NAME: &str = "nom divin";

fn to_summary(source: GlossaryNames) -> (LexiconSummary, String) {
    let hebrew = source.hebrew.unwrap_or_default();
    let languages = shown_languages(source.language.as_deref(), &hebrew, &source.greek, &[]);
    let summary = LexiconSummary {
        occurrences: source.count,
        lemma: source.lemma,
        title: source.title,
        hebrew,
        rendering: source.rendering.unwrap_or_default(),
        forms: source.forms,
        marked: source.tagged,
        divine: source.nature.as_deref() == Some(DIVINE_NAME),
        fixed: !source.tagged && source.source_section.is_some(),
        is_name: false,
        languages,
        nature: WordNature::from_code(source.nature.as_deref()),
        greek: source.greek,
        slavonic: Vec::new(),
    };
    (summary, source.piece)
}

fn to_shem_summary(source: ShemNames) -> (LexiconSummary, String) {
    let hebrew = source.hebrew.unwrap_or_default();
    let slavonic: Vec<String> = source
        .source_forms
        .into_iter()
        .filter(|form| SourceLanguage::from_code(Some(&form.language)) == SourceLanguage::Slavonic)
        .map(|form| form.form)
        .collect();
    let languages = shown_languages(
        source.language.as_deref(),
        &hebrew,
        &source.greek,
        &slavonic,
    );
    let summary = LexiconSummary {
        occurrences: source.body_count,
        lemma: source.lemma,
        title: source.title,
        hebrew,
        rendering: String::new(),
        forms: Vec::new(),
        marked: false,
        divine: source.natures.iter().any(|nature| nature == DIVINE_NAME),
        fixed: false,
        is_name: true,
        languages,
        nature: WordNature::default(),
        greek: source.greek,
        slavonic,
    };
    (summary, source.piece)
}

fn to_source_word_summary(source: SourceWordNames) -> (LexiconSummary, String) {
    let inflected = source
        .greek_forms
        .into_iter()
        .map(|form| GreekForm { form, strong: None });
    let lemma = GreekForm {
        form: source.greek,
        strong: source.strong,
    };
    let summary = LexiconSummary {
        occurrences: 0,
        lemma: source.key,
        title: source.title,
        hebrew: String::new(),
        rendering: String::new(),
        forms: source.forms,
        marked: false,
        divine: false,
        fixed: false,
        is_name: false,
        languages: vec![SourceLanguage::from_code(source.language.as_deref())],
        nature: WordNature::from_code(source.nature.as_deref()),
        greek: std::iter::once(lemma).chain(inflected).collect(),
        slavonic: Vec::new(),
    };
    (summary, source.piece)
}

// ───────────────────────────── les réalisations ───────────────────────────────

/// Le corpus : le plan et les noms sous la main, les unités sur l'étagère.
pub struct ShelvedCorpus {
    table_of_contents: Vec<Collection>,
    books: HashMap<String, (Book, Pieces)>,
    chapters: Reader<Chapter>,
}

impl ShelvedCorpus {
    pub fn load(shelves: Arc<dyn Shelves>) -> Result<Self, serde_json::Error> {
        let plan: pipeline::CorpusFile = serde_json::from_str(PLAN)?;

        let table_of_contents = plan
            .corpora
            .into_iter()
            // **Déstructuration exhaustive, et c'est une garde.**
            //
            // Le mappage se faisait par accès de champ — `e.id`, `e.title`. Un
            // champ ajouté au schéma du pipeline passait alors en silence : le
            // site ne le voyait jamais, et rien ne le disait. C'est déjà
            // arrivé, `groups` a existé en amont bien avant d'atteindre le
            // sommaire.
            //
            // Écrit ainsi, le compilateur devient le contrôle : un champ neuf
            // donne `error[E0027]: pattern does not mention field`, sur la
            // ligne du mappage, sans test à écrire ni à se rappeler d'écrire.
            //
            // Et un champ qu'on ignore **délibérément** s'écrit `_` : la
            // décision est dans le code au lieu d'être une omission. `order` en
            // est un — le pipeline range déjà les corpus dans l'ordre voulu.
            //
            // **Ne jamais mettre `..` dans ces motifs** : ça rétablit
            // exactement le silence qu'on vient de supprimer.
            .map(
                // **`..` dans chaque motif**, et c'est délibéré : le pipeline ajoute
                // des champs (le nom court, `short`, ONTBibleApp#608), et un
                // motif sans `..` cassait la compilation du site à chacun — avant
                // même qu'il en ait l'usage. Un champ **retiré** ou **retypé**,
                // lui, casse toujours : c'est celui-là que la veille doit voir.
                |pipeline::CorpusOutline {
                     id,
                     title,
                     french,
                     glose,
                     order: _,
                     modes,
                     ..
                 }| Collection {
                    id,
                    // Le pont vers le français est **facultatif** dans le schéma, et
                    // il le faut : le corpus publié atteint des liseuses plus
                    // anciennes que lui, qui n'ont pas cette clé.
                    //
                    // Le site, lui, embarque le corpus à la compilation — il ne
                    // lira jamais un corpus d'hier. Mais il partage la structure du
                    // pipeline, donc il doit décider quoi faire de l'absence.
                    //
                    // Il retombe sur le titre ONT plutôt que sur rien : c'est la
                    // règle déjà suivie deux lignes plus bas pour la glose, et un
                    // sommaire qui affiche une ligne vide se lit comme une panne.
                    french: french.unwrap_or_else(|| title.clone()),
                    title,
                    gloss: glose,
                    sections: modes
                        .into_iter()
                        .map(
                            |pipeline::ModeOutline {
                                 id,
                                 title,
                                 french,
                                 glose,
                                 order: _,
                                 groups,
                                 books,
                                 ..
                             }| Section {
                                id,
                                french: french.unwrap_or_else(|| title.clone()),
                                title,
                                gloss: glose,
                                containers: groups
                                    .into_iter()
                                    .map(
                                        |pipeline::Group {
                                             id,
                                             title,
                                             french,
                                             glose,
                                             rupture,
                                             ..
                                         }| Container {
                                            id,
                                            title,
                                            french,
                                            gloss: glose,
                                            divider: rupture,
                                        },
                                    )
                                    .collect(),
                                books: books
                                    .into_iter()
                                    .map(
                                        |pipeline::BookOutline {
                                             id,
                                             slot,
                                             title,
                                             french,
                                             glose,
                                             short,
                                             hebrew,
                                             group_id,
                                             empty,
                                             intro: _,
                                             chapters,
                                             ..
                                         }| BookEntry {
                                            id,
                                            title,
                                            short,
                                            french,
                                            hebrew: hebrew.unwrap_or_default(),
                                            written: !empty,
                                            units: chapters.len() as u32,
                                            rank: slot,
                                            verses: chapters.iter().map(|c| c.verse_count).sum(),
                                            container: group_id,
                                            gloss: glose,
                                        },
                                    )
                                    .collect(),
                            },
                        )
                        .collect(),
                },
            )
            .collect();

        let books = index()?
            .books
            .into_iter()
            .map(|names| (names.id.clone(), to_book(names)))
            .collect();

        Ok(Self {
            table_of_contents,
            books,
            chapters: Reader::new(shelves),
        })
    }
}

#[async_trait::async_trait]
impl Corpus for ShelvedCorpus {
    fn table_of_contents(&self) -> &[Collection] {
        &self.table_of_contents
    }

    fn book(&self, id: &str) -> Option<&Book> {
        self.books.get(id).map(|(book, _)| book)
    }

    async fn chapter(
        &self,
        book: &str,
        unit: &str,
    ) -> Result<Option<Arc<Chapter>>, TextUnavailable> {
        let Some(piece) = self
            .books
            .get(book)
            .and_then(|(_, pieces)| pieces.get(unit))
        else {
            return Ok(None);
        };
        self.chapters
            .read(piece, |bytes| serde_json::from_slice(bytes).map(to_chapter))
            .await
            .map(Some)
    }
}

/// Le lexique : les noms sous la main, les définitions sur l'étagère.
pub struct ShelvedLexicon {
    catalog: Catalog,
    /// Le lemme vers son rang dans le catalogue et le morceau qui porte son texte.
    index: HashMap<String, (usize, String)>,
    texts: Reader<(Vec<Block>, Vec<Occurrence>)>,
    /// `None` quand le pipeline ne l'émet pas encore.
    ///
    /// **Une absence et non une panne** : le site se compile contre le `dist/`
    /// qu'il trouve, et un `dist/` produit avant cette feuille est un `dist/`
    /// légitime. La carte du lexique ne se pose alors pas — plutôt qu'un lien
    /// vers une page vide, qui est la seule chose pire qu'une carte absente.
    pronunciation: Option<Pronunciation>,
}

impl ShelvedLexicon {
    pub fn load(shelves: Arc<dyn Shelves>) -> Result<Self, serde_json::Error> {
        let index = index()?;

        // ── Deux fichiers du pipeline, un seul lexique ───────────────────────
        //
        //     glossary.json   les intraduisibles déclarés au §2.5, balisés `**gras**`
        //     shemot.json     les lemmes cibles d'un `[[link]]` du corpus
        //
        // Ce sont **deux emplois** de la même fiche, et `moreh` est les deux : le
        // §2.5 le déclare, et *Bereshit* 12 écrit « jusqu'au chêne de [[Moreh]] ».
        // `build.rs` n'en garde qu'une, celle du glossaire — l'ordre du pipeline
        // (`niveau_trois.rs::le_glossaire_passe_avant_les_shemot`), pour que le
        // même mot ouvre la même fiche ici et dans l'app. Et
        // `two_doors_of_a_lemma_lead_to_the_same_text` refuse le jour où les deux
        // textes différeraient.
        let mut entries: Vec<(LexiconSummary, String)> = index
            .glossary
            .into_iter()
            .map(to_summary)
            .chain(index.shemot.into_iter().map(to_shem_summary))
            .chain(index.source_words.into_iter().map(to_source_word_summary))
            .collect();
        entries.sort_by_cached_key(|(summary, _)| lexicon_catalog::place(summary));

        Ok(Self {
            index: entries
                .iter()
                .enumerate()
                .map(|(rank, (e, piece))| (e.lemma.clone(), (rank, piece.clone())))
                .collect(),
            catalog: Catalog::of_sorted(entries.into_iter().map(|(summary, _)| summary).collect()),
            texts: Reader::new(shelves),
            // Elle **se tait** si elle ne s'analyse pas, au lieu de faire
            // échouer tout le lexique : des centaines de fiches ne valent pas
            // d'être perdues pour une feuille d'appoint.
            pronunciation: serde_json::from_str::<pipeline::PrononciationFile>(PRONUNCIATION)
                .ok()
                .map(|dto| Pronunciation {
                    title: dto.title,
                    blocks: to_blocks(dto.blocks),
                }),
        })
    }

    /// Une fiche, sans son texte.
    pub fn summary(&self, lemma: &str) -> Option<&LexiconSummary> {
        self.index
            .get(lemma)
            .map(|(rank, _)| &self.catalog.entries()[*rank])
    }
}

#[async_trait::async_trait]
impl Lexicon for ShelvedLexicon {
    fn entries(&self) -> &[LexiconSummary] {
        self.catalog.entries()
    }

    fn slice(&self, query: &LexiconQuery, length: usize) -> LexiconSlice {
        self.catalog.slice(query, length)
    }

    async fn entry(&self, lemma: &str) -> Result<Option<FullEntry>, TextUnavailable> {
        let Some((rank, piece)) = self.index.get(lemma) else {
            return Ok(None);
        };
        let text = self
            .texts
            .read(piece, |bytes| {
                serde_json::from_slice(bytes).map(|text: EntryText| {
                    (
                        to_blocks(text.definition),
                        text.occurrences.into_iter().map(to_occurrence).collect(),
                    )
                })
            })
            .await?;
        let (definition, occurrences) = text.as_ref().clone();
        Ok(Some(FullEntry {
            entry: self.catalog.entries()[*rank]
                .clone()
                .with_definition(definition),
            occurrences,
        }))
    }

    fn pronunciation(&self) -> Option<&Pronunciation> {
        self.pronunciation.as_ref()
    }
}

/// The corpus and the lexicon as this build made them, for the tests that walk
/// through the whole text.
#[cfg(test)]
pub mod whole {
    use super::*;
    use crate::infrastructure::shelves::{open, wait};

    pub fn corpus() -> ShelvedCorpus {
        ShelvedCorpus::load(open().expect("l'étagère")).expect("le corpus s'ouvre")
    }

    pub fn lexicon() -> ShelvedLexicon {
        ShelvedLexicon::load(open().expect("l'étagère")).expect("le lexique s'ouvre")
    }

    pub fn chapter(corpus: &ShelvedCorpus, book: &str, unit: &str) -> Arc<Chapter> {
        wait(corpus.chapter(book, unit))
            .unwrap_or_else(|error| panic!("{book}/{unit} : {error}"))
            .unwrap_or_else(|| panic!("« {unit} » a disparu de « {book} »"))
    }

    /// Every unit of every book, read from the shelf.
    pub fn chapters() -> Vec<Arc<Chapter>> {
        let corpus = corpus();
        corpus
            .books
            .values()
            .flat_map(|(book, _)| book.units().map(|unit| (&book.id, &unit.id)))
            .map(|(book, unit)| chapter(&corpus, book, unit))
            .collect()
    }

    /// Every lexicon entry, read from the shelf.
    pub fn full_entries() -> Vec<FullEntry> {
        let lexicon = lexicon();
        lexicon
            .entries()
            .iter()
            .map(|e| {
                wait(lexicon.entry(&e.lemma))
                    .unwrap_or_else(|error| panic!("{} : {error}", e.lemma))
                    .unwrap_or_else(|| panic!("« {} » n'a pas de fiche", e.lemma))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::shelves::wait;

    /// A file as the pipeline published it, before `build.rs` cut it.
    fn published<T: serde::de::DeserializeOwned>(file: &str) -> T {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ONTBibleApp/dist")
            .join(file);
        let source = std::fs::read(&path).unwrap_or_else(|e| panic!("{} : {e}", path.display()));
        serde_json::from_slice(&source).unwrap_or_else(|e| panic!("{file} : {e}"))
    }

    /// A word of a source language cites names that may not have their entry yet
    /// (ONTBibleApp#1063). None of them may be a link to a missing page.
    #[test]
    fn a_source_word_only_links_to_entries_that_exist() {
        fn cited(value: &serde_json::Value, found: &mut Vec<String>) {
            if let Some(object) = value.as_object() {
                for (kind, inner) in object {
                    if kind == "Shem" || kind == "Intraduisible" {
                        found.extend(inner["lemma"].as_str().map(str::to_owned));
                    }
                    cited(inner, found);
                }
            } else if let Some(array) = value.as_array() {
                array.iter().for_each(|inner| cited(inner, found));
            }
        }

        let entries = super::whole::full_entries();
        let known: std::collections::HashSet<&str> =
            entries.iter().map(|e| e.entry.lemma.as_str()).collect();
        for entry in entries.iter().filter(|e| e.entry.lemma.starts_with("grc-")) {
            let mut found = Vec::new();
            cited(
                &serde_json::to_value(&entry.entry.definition).expect("une définition"),
                &mut found,
            );
            for lemma in found {
                assert!(
                    known.contains(lemma.as_str()),
                    "{} cite « {lemma} », qui n'a pas de fiche",
                    entry.entry.lemma
                );
            }
        }
    }

    /// **La table du vault est cohérente avec le glossaire qu'on embarque.**
    ///
    /// Au démarrage, une paire fautive est seulement écartée — le site doit
    /// servir. Ici elle est refusée, et c'est ce qui bloque le déploiement :
    /// une cible sans fiche ferait une 301 vers une 404, une source encore
    /// vivante rendrait sa fiche injoignable.
    #[test]
    fn a_filled_table_reads_in_order() {
        let renames = parse_renames(
            r#"{"schema":1,"lexicon":[{"from":"chesed","to":"ḥesed"},{"from":"leʿolam","to":"le-ʿolam"}]}"#,
        )
        .expect("une table de schéma 1 se lit");
        assert_eq!(
            renames,
            vec![
                crate::domain::corpus::Rename {
                    from: "chesed".into(),
                    to: "ḥesed".into()
                },
                crate::domain::corpus::Rename {
                    from: "leʿolam".into(),
                    to: "le-ʿolam".into()
                },
            ]
        );
    }

    /// Une forme inconnue est refusée, pas lue de travers.
    #[test]
    fn an_unknown_schema_is_refused() {
        let refusal = parse_renames(r#"{"schema":2,"lexicon":[]}"#).expect_err("schéma 2 refusé");
        assert!(refusal.contains("schéma 2"), "{refusal}");
    }

    /// Le pipeline peut omettre `lexicon` le jour où seule `books` existe.
    #[test]
    fn a_table_without_lexicon_reads_as_empty() {
        assert_eq!(parse_renames(r#"{"schema":1}"#), Ok(vec![]));
    }

    #[test]
    fn the_embedded_renames_are_consistent() {
        let renames = spelling_renames().expect("la table des renommages se lit");
        let lexicon = whole::lexicon();
        let lemmas: Vec<String> = lexicon.entries().iter().map(|e| e.lemma.clone()).collect();
        let problems = crate::domain::corpus::rename_problems(&lemmas, &renames);
        assert!(
            problems.is_empty(),
            "table des renommages incohérente : {problems:?}"
        );
    }

    // Le test `tout_le_corpus_s_analyse_sans_type_inconnu` vivait ici.
    //
    // Il parcourait tout le corpus en JSON brut et vérifiait qu'aucune
    // étiquette `t` n'échappait à deux listes écrites à la main. Il rendait
    // acceptable la porte de sortie `#[serde(other)]` des anciens DTO : sans
    // lui, un type de bloc ajouté au pipeline disparaissait des pages sans un
    // mot — le texte était simplement plus court, et personne ne compare la
    // longueur d'un chapitre d'une semaine à l'autre.
    //
    // Les deux ont disparu ensemble. Le site lit maintenant `ont::schema`,
    // donc un type inconnu n'est plus omis : le `match` de `node` cesse
    // d'être exhaustif et **la compilation échoue**. Et ces deux listes
    // d'étiquettes étaient elles-mêmes une quatrième description du contrat,
    // à tenir à jour à la main — exactement ce qu'on venait de supprimer.

    /// Chaque livre listé par `build.rs` s'analyse réellement.
    ///
    /// `book()` rend `None` sur échec plutôt que de tomber : sans ce test, un
    /// livre devenu illisible se manifesterait par un 404, ce qui ressemble
    /// beaucoup trop à « ce livre n'est pas encore écrit ».
    /// Deux entrées d'un même lemme portent la **même** fiche.
    ///
    /// ## Ce que la garde d'avant demandait, et pourquoi c'était la mauvaise
    ///
    /// Elle exigeait qu'aucun lemme ne soit servi deux fois. Elle rougissait donc
    /// sur `moreh`, et j'ai cru tenir un défaut du vault — au point d'arrêter une
    /// session voisine qui s'apprêtait à couper la fiche en deux.
    ///
    /// **Ce n'est pas un défaut.** Une fiche sort par **deux portes**, et le
    /// critère n'est ni la casse de son nom de fichier ni rien qui la concerne :
    /// c'est son **emploi dans le corpus**, relevé par la session qui tient le
    /// pipeline —
    ///
    /// ```text
    /// glossary.json   les intraduisibles déclarés au §2.5, balisés `**gras**`
    /// shemot.json     les lemmes cibles d'un `[[link]]`   (inline.rs:455)
    /// ```
    ///
    /// `moreh` est les deux : déclaré au §2.5, et lié depuis *Bereshit* 12 —
    /// « jusqu'au chêne de [[Moreh]] ». Le concept **et** le lieu.
    ///
    /// ## Ce que cette garde demande à la place
    ///
    /// Que les deux portes mènent au **même texte**. Deux entrées identiques sont
    /// un emploi double, que `build.rs` fusionne ; deux entrées **différentes**
    /// seraient deux fiches rivales pour une seule adresse, et l'une deviendrait
    /// injoignable sans que rien ne dise laquelle.
    ///
    /// C'est la question que l'ancien message posait à l'envers : il *répondait*
    /// « l'une est injoignable » au lieu de **demander** si les contenus
    /// diffèrent. Une garde qui détecte bien et explique mal envoie chercher au
    /// mauvais endroit.
    ///
    /// ## Elle relit les sources, pas le lexique fusionné
    ///
    /// Après `build.rs`, il n'y a plus de doublon à voir — c'est tout l'objet de
    /// la fusion. Une garde posée sur le résultat mesurerait donc son propre
    /// effet, et passerait toujours.
    #[test]
    fn two_doors_of_a_lemma_lead_to_the_same_text() {
        let glossary: pipeline::GlossaryFile = published("glossary.json");
        let shemot: pipeline::ShemotFile = published("shemot.json");

        let by_lemma: std::collections::BTreeMap<String, Vec<Block>> = glossary
            .entries
            .into_iter()
            .map(|e| (e.lemma, to_blocks(e.definition.unwrap_or_default())))
            .collect();

        let mut shared_count = 0usize;
        let mut diverging: Vec<String> = Vec::new();
        for shem in shemot.entries {
            if let Some(definition) = by_lemma.get(&shem.lemma) {
                shared_count += 1;
                if *definition != to_blocks(shem.definition) {
                    diverging.push(shem.lemma);
                }
            }
        }

        // Le témoin positif, et il est **inversé** par rapport aux autres gardes
        // de ce fichier : ici, zéro partage est l'état normal. Ce qu'on refuse de
        // laisser passer en silence, c'est un relevé qui ne lirait aucune des deux
        // sources — auquel cas il n'y aurait rien à comparer et tout paraîtrait
        // sain.
        assert!(
            !by_lemma.is_empty(),
            "aucune entrée lue au glossaire — le relevé est cassé, pas le lexique"
        );

        assert!(
            diverging.is_empty(),
            "{} lemme(s) servis par deux fiches de textes DIFFÉRENTS : {diverging:?}\n\
             Deux portes mènent au même lemme, ce qui est normal — le §2.5 le \
             déclare et le corpus le lie. Mais elles doivent mener au même texte : \
             une seule adresse pour deux contenus en rend un injoignable, et rien \
             ne dit lequel.\n\
             La réparation est à la source, pas ici : les deux fiches doivent être \
             discernables avant d'être émises.",
            diverging.len()
        );

        // Ce que la fusion a effectivement absorbé, dit à voix haute plutôt que
        // constaté en silence — c'est ce nombre qui bougera le jour où un second
        // mot sera déclaré **et** lié.
        println!("  {shared_count} lemme(s) employés des deux côtés, fusionnés");
    }

    /// **Aucune unité d'atelier n'entre dans le site.**
    ///
    /// Le pipeline a gagné un troisième statut le 9 décembre 2026 —
    /// `workshop`, les unités de `in-writing/` du vault, 183 contre 60
    /// publiées. Elles ne sortent **jamais** dans `dist/`, et
    /// `scripts/corpus.sh` le refuse déjà en amont, mesuré sur le JSON produit
    /// plutôt que sur la variable qui a servi à le bâtir.
    ///
    /// Celle-ci est la seconde garde, et elle ne mesure pas la même chose : la
    /// première dit *ce que l'amont a accepté de publier*, celle-ci dit **ce
    /// que ce site-ci met sur l'étagère**. Les deux dépôts n'ont ni le même arbre de
    /// travail ni le même calendrier — `build.rs` découpe le `dist/` qu'il
    /// trouve à côté, et un `dist/` bâti à la main depuis une branche qui sert
    /// l'atelier n'a jamais croisé la garde d'amont.
    ///
    /// ==Une garde d'amont dit ce qu'elle a publié, jamais ce que l'aval en a
    /// pris.==
    ///
    /// Ce qu'elle refuse est précis, et c'est ce qui la rend nécessaire : le
    /// site montre les brouillons **avec** leur mention (§8 bis), donc une
    /// unité d'atelier qui lui arriverait serait *servie* — un texte en cours
    /// d'écriture publié sur `ontbible.com`, annoncé pour autre chose que ce
    /// qu'il est. Le défaut ne se verrait pas : la page s'affiche, elle porte
    /// un bandeau, et rien ne distingue « encore en travail » de « pas encore
    /// arrêté ».
    ///
    /// Elle lit le JSON et non `pipeline::Status`, pour deux raisons qui vont
    /// dans le même sens. De calendrier : la variante vit sur `device`, la CI
    /// clone `dev`, donc un test qui la nommerait ne compilerait pas
    /// aujourd'hui. Et de fond : l'enum ne dit que ce que l'amont a voulu
    /// écrire, pas ce qui est écrit.
    /// Toutes les valeurs de clé `status`, à n'importe quelle profondeur.
    ///
    /// Récursif et non ciblé sur `chapters` : une unité se range aussi sous
    /// `intro`, et le jour où le pipeline en ajoute un troisième endroit, une
    /// garde qui nommait les chemins se tairait dessus.
    ///
    /// Elle vit **hors** du test qui l'emploie, pour qu'un cas dont on
    /// connaisse la réponse puisse l'appeler — voir
    /// `workshop_guard_sees_it_in_both_places`.
    fn statuses(value: &serde_json::Value, found: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(object) => {
                for (key, v) in object {
                    if key == "status" {
                        if let Some(s) = v.as_str() {
                            found.push(s.to_string());
                        }
                    }
                    statuses(v, found);
                }
            }
            serde_json::Value::Array(list) => {
                for v in list {
                    statuses(v, found);
                }
            }
            _ => {}
        }
    }

    /// **La garde ci-dessous est éprouvée par un cas dont on sait la réponse.**
    ///
    /// Elle passe au vert sur le corpus réel, et c'est exactement ce qu'on
    /// espérait d'elle — ==une mesure qui confirme ce qu'on espère doit être
    /// éprouvée par un cas qui doit la faire rougir== (§8 nonies). Le corpus
    /// publié ne portant aucune unité d'atelier, ce cas-là ne peut venir que
    /// d'ici.
    ///
    /// Les deux endroits comptent : une unité se range sous `chapters`, et une
    /// introduction sous `intro`. La forme d'avant ne parcourait que la
    /// première dans l'intention de son auteur ; c'est le parcours récursif qui
    /// couvre les deux, et c'est ça qu'on mesure.
    #[test]
    fn workshop_guard_sees_it_in_both_places() {
        let under_intro = serde_json::json!({
            "id": "x", "intro": { "status": "atelier" }, "chapters": []
        });
        let under_chapter = serde_json::json!({
            "id": "x", "chapters": [{ "status": "locked" }, { "status": "atelier" }]
        });
        let healthy = serde_json::json!({
            "id": "x", "intro": { "status": "locked" },
            "chapters": [{ "status": "brouillon" }]
        });

        for (what, value) in [("intro", &under_intro), ("chapitre", &under_chapter)] {
            let mut found = Vec::new();
            statuses(value, &mut found);
            assert!(
                found.iter().any(|s| s == "atelier"),
                "l'atelier posé sous « {what} » a échappé au parcours : {found:?}"
            );
        }

        let mut found = Vec::new();
        statuses(&healthy, &mut found);
        // Trié : l'ordre de parcours d'un objet JSON dépend de la carte que
        // `serde_json` emploie, donc d'un drapeau de compilation. Une garde qui
        // en dépendrait mesurerait ce drapeau.
        found.sort();
        assert_eq!(
            found,
            vec!["brouillon".to_string(), "locked".to_string()],
            "un corpus sain ne doit rien rendre d'autre que ses deux statuts"
        );
    }

    #[test]
    fn no_workshop_unit_is_published() {
        let corpus = whole::corpus();
        let shelves = crate::infrastructure::shelves::open().expect("l'étagère");
        let mut seen: std::collections::BTreeMap<String, usize> = Default::default();
        for (book, pieces) in corpus.books.values() {
            for (unit, piece) in pieces {
                let bytes = wait(shelves.fetch(piece))
                    .unwrap_or_else(|error| panic!("{}/{unit} : {error}", book.id));
                let value: serde_json::Value = serde_json::from_slice(&bytes)
                    .unwrap_or_else(|error| panic!("{}/{unit} : {error}", book.id));
                let mut found = Vec::new();
                statuses(&value, &mut found);
                for status in found {
                    assert!(
                        status != "atelier" && status != "workshop",
                        "« {}/{unit} » est une unité d'atelier.\n\
                         \n\
                         Le corpus publié ne porte que `locked` et `brouillon`. Une\n\
                         unité d'atelier ici veut dire que ce `dist/` n'a pas été\n\
                         bâti par `scripts/corpus.sh`, qui refuse de les publier —\n\
                         donc à la main, depuis une branche de l'app qui sert\n\
                         l'atelier. Rebâtir `dist/` plutôt que desserrer cette\n\
                         garde : le site sert les brouillons avec leur mention, il\n\
                         servirait donc celle-ci.",
                        book.id
                    );
                    *seen.entry(status).or_default() += 1;
                }
            }
        }

        // ==Une garde qui ne compte rien ne distingue pas « aucun atelier » de
        // « aucun statut lu ».== Le jour où la clé change de nom, le parcours
        // ci-dessus ne trouve plus rien et passe au vert sur un corpus qu'il
        // n'a pas regardé.
        assert!(
            !seen.is_empty(),
            "aucun statut relevé — la clé « status » a changé de nom, et cette \
             garde ne mesure plus rien"
        );
        println!("  statuts publiés : {seen:?}");
    }

    /// Every piece the program names is on the shelf, and reads.
    ///
    /// The deployment pushes the shelf of the same build: what this test walks
    /// is what production will find.
    #[test]
    fn everything_the_index_names_can_be_read() {
        assert!(!whole::chapters().is_empty());
        assert!(!whole::full_entries().is_empty());
        // The names in the index and the text on the shelf say the same thing.
        let corpus = whole::corpus();
        for (book, _) in corpus.books.values() {
            for unit in book.units() {
                let chapter = whole::chapter(&corpus, &book.id, &unit.id);
                assert_eq!(
                    (&chapter.id, &chapter.book, chapter.number, &chapter.title),
                    (&unit.id, &book.id, unit.number, &unit.title)
                );
                assert_eq!(chapter.verse_count, unit.verse_count);
            }
        }
    }

    /// Le sommaire porte les 70 livres, pas seulement les trois écrits.
    #[test]
    fn table_of_contents_carries_the_whole_plan() {
        let corpus = whole::corpus();
        let total: usize = corpus
            .table_of_contents()
            .iter()
            .flat_map(|e| e.sections.iter())
            .map(|s| s.books.len())
            .sum();
        assert_eq!(total, 70, "le plan du corpus a changé de taille");

        let written: Vec<&str> = corpus
            .table_of_contents()
            .iter()
            .flat_map(|e| e.written_books())
            .map(|l| l.id.as_str())
            .collect();
        // Ce que le sommaire dit d'écrit doit être lisible. Une
        // divergence donnerait un lien de sommaire vers un livre absent.
        for id in &written {
            assert!(
                corpus.book(id).is_some(),
                "le sommaire annonce « {id} » comme écrit, mais aucun fichier ne l'accompagne"
            );
        }
    }

    /// La comparaison du registre rend, sur tout le corpus, le verdict du
    /// pipeline — voir `domain::register::same_name`.
    ///
    /// Le navigateur compare les noms sans plier les accents : il n'a pas de
    /// table Unicode, et le site ne lui en embarque pas pour une seule règle.
    /// Le pipeline, lui, les plie (`ont::search::fold`, la normalisation de
    /// l'index de l'app). Sur chaque nom réel, les deux doivent dire la même
    /// chose. Le jour où un pont ne diffère de son nom que par un accent, ce
    /// test rougit — et c'est le signal d'apprendre au navigateur à plier.
    #[test]
    fn the_register_comparison_agrees_with_the_pipeline_fold() {
        let corpus = whole::corpus();
        let mut names: Vec<(&str, &str)> = Vec::new();
        for collection in corpus.table_of_contents() {
            names.push((&collection.title, &collection.french));
            for section in &collection.sections {
                names.push((&section.title, &section.french));
                names.extend(
                    section
                        .containers
                        .iter()
                        .map(|c| (c.title.as_str(), c.french.as_str())),
                );
                names.extend(
                    section
                        .books
                        .iter()
                        .map(|b| (b.title.as_str(), b.french.as_str())),
                );
            }
        }

        let mut repeated = Vec::new();
        for (ont, french) in names {
            let pipeline = ont::search::fold(ont) == ont::search::fold(french);
            assert_eq!(
                crate::domain::register::same_name(ont, french),
                pipeline,
                "« {ont} » et son pont « {french} » : le navigateur et le pipeline ne \
                 rendent pas le même verdict"
            );
            if pipeline {
                repeated.push(ont);
            }
        }

        // Sans un cas positif, l'épreuve ne prouverait rien. Le corpus en porte :
        // *Amos*, *Ruth*, *Esther*, *Daniel* — et *Torah* depuis ONTBibleApp#488.
        assert!(
            !repeated.is_empty(),
            "aucun pont ne redit son nom : l'épreuve ne compare plus rien"
        );
    }

    /// Une fiche se trouve, et ses occurrences pointent des versets réels.
    ///
    /// Le lien d'une occurrence doit mener quelque part. C'est exactement le
    /// défaut qu'on répare : un or qui promet une fiche et n'y mène pas.
    ///
    /// **Toutes** les occurrences de **toutes** les fiches : une seule référence
    /// morte suffit à produire une page vide, et rien ne la signalerait.
    #[test]
    fn every_occurrence_leads_to_a_verse() {
        let chapters: HashMap<(String, String), Arc<Chapter>> = whole::chapters()
            .into_iter()
            .map(|c| ((c.book.clone(), c.id.clone()), c))
            .collect();
        let entries = whole::full_entries();

        let elohim = entries
            .iter()
            .find(|e| e.entry.lemma == "ʾelohim")
            .expect("la fiche « ʾelohim »");
        assert!(!elohim.entry.definition.is_empty());
        assert!(
            !elohim.occurrences.is_empty(),
            "« elohim » paraît dans le corpus"
        );

        for occurrence in entries.iter().flat_map(|e| &e.occurrences) {
            let place = (occurrence.book.clone(), occurrence.chapter.clone());
            let chapter = chapters
                .get(&place)
                .unwrap_or_else(|| panic!("l'occurrence cite {place:?}, absent du corpus"));
            if let Some(number) = occurrence.verse {
                assert!(
                    chapter.verse(number).is_some(),
                    "l'occurrence cite {} v.{number}, absent du chapitre",
                    occurrence.chapter
                );
            }
        }
    }

    /// Le lexique est trié par lemme — c'est l'ordre de la page d'index. Each
    /// letter therefore appears once: a rail that repeats one is no index.
    /// The rule the three clients share (ONTBibleApp#967): the vault's
    /// translation table fixes a rendering, not the mere absence of a mark.
    #[test]
    fn only_a_word_of_the_translation_table_is_fixed_vocabulary() {
        let fixed = |tagged: bool, section: serde_json::Value| {
            let names = serde_json::json!({
                "lemma": "bayit", "title": "Bayit", "tagged": tagged, "forms": [],
                "hebrew": null, "rendering": null, "count": 0,
                "sourceSection": section, "piece": "x",
            });
            to_summary(serde_json::from_value(names).expect("une fiche"))
                .0
                .fixed
        };
        assert!(fixed(false, "3.1".into()));
        assert!(!fixed(false, serde_json::Value::Null));
        assert!(!fixed(true, "3.2".into()));
    }

    #[test]
    fn a_name_of_yhwh_is_known_even_untagged() {
        let word = serde_json::json!({
            "lemma": "yah", "title": "Yāh", "tagged": false, "forms": [],
            "count": 0, "nature": "nom divin", "piece": "x",
        });
        let divine = |natures: serde_json::Value| {
            let name = serde_json::json!({
                "lemma": "yah", "title": "Yāh", "natures": natures, "piece": "x",
            });
            to_shem_summary(serde_json::from_value(name).expect("un nom"))
                .0
                .divine
        };
        assert!(
            to_summary(serde_json::from_value(word).expect("une fiche"))
                .0
                .divine
        );
        assert!(divine(serde_json::json!(["nom divin"])));
        assert!(!divine(serde_json::json!(["personne"])));
    }

    #[test]
    fn lexicon_is_alphabetical() {
        let lexicon = whole::lexicon();
        let mut letters: Vec<char> = lexicon
            .entries()
            .iter()
            .map(|e| crate::domain::register::index_letter(&e.title))
            .collect();
        letters.dedup();
        let mut sorted = letters.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(letters, sorted);
        assert!(letters.len() > 15, "trop peu de lettres : {letters:?}");
    }
}
