//! Le corpus, embarqué à la compilation.
//!
//! ## Pourquoi embarqué, et non lu sur le disque
//!
//! Le corpus vit dans `ONTBibleApp/dist/`, produit par le pipeline. La règle du
//! projet est qu'il n'en existe **qu'une** copie : le dupliquer ici créerait
//! une seconde source de vérité que personne ne penserait à mettre à jour.
//!
//! `include_str!` ne duplique rien — il pointe le fichier voisin et en colle le
//! contenu dans le binaire au moment de la compilation. Le serveur qui tourne
//! n'a donc aucun dossier de données à côté de lui, et ne peut pas tomber parce
//! qu'un déploiement l'aurait oublié.
//!
//! Le prix est connu et assumé : rafraîchir le corpus demande de rejouer le
//! pipeline **puis** de recompiler. Voir `build.rs`, qui dresse la liste des
//! livres tout seul.
//!
//! ## Pourquoi les livres sont analysés à la demande
//!
//! Trois livres pèsent 912 Ko ; soixante-dix en pèseront une vingtaine de méga.
//! Les analyser au démarrage se paierait sur le **démarrage à froid** de la
//! Lambda, qui est déjà de ~450 ms — et pour rien, puisqu'une visite touche un
//! livre, pas soixante-dix.
//!
//! Chaque livre a donc son [`OnceLock`] : le premier lecteur paie l'analyse,
//! les suivants lisent le résultat. Le sommaire et le lexique, eux, sont
//! analysés au démarrage : ils sont petits, et toute page en a besoin.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use crate::application::ports::{Corpus, Lexicon};
use crate::domain::corpus::{
    Block, Book, BookEntry, Chapter, Collection, Container, LexiconEntry, Occurrence,
    Pronunciation, Section, Status, Subtitle,
};
use crate::domain::text::{LevelThreeTarget, Node, ReferenceScope, ReferenceTarget, Verse};

// `BOOKS: &[(&str, &str)]` — l'identifiant du livre et son JSON.
include!(concat!(env!("OUT_DIR"), "/livres.rs"));

const PLAN: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ONTBibleApp/dist/corpus.json"
));

const GLOSSARY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ONTBibleApp/dist/glossary.json"
));

/// Les fiches des **Shemot** — les noms propres hébreux.
///
/// Un fichier à part du glossaire, et ce n'est pas un détail d'organisation :
/// un Shem n'a ni forme fléchie, ni rendu français, ni hébreu à citer, puisque
/// c'est **le nom lui-même** qui est l'hébreu. Le pipeline les émet donc dans
/// leur propre fichier, avec trois champs au lieu de treize.
const SHEMOT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ONTBibleApp/dist/shemot.json"
));

/// La feuille de prononciation — `lexique/prononciation.md`, passée en blocs.
///
/// **Analysée au démarrage**, contrairement aux occurrences : six kilo-octets,
/// et la carte qui y mène est en tête du lexique. Un `OnceLock` de plus
/// coûterait plus de lignes que l'analyse ne coûte de temps.
const PRONUNCIATION: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ONTBibleApp/dist/prononciation.json"
));

const OCCURRENCES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ONTBibleApp/dist/occurrences.json"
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
        } => Node::Hebrew {
            transliteration: translit,
            hebrew,
            // Le `match` est exhaustif : une troisième destination ajoutée au
            // pipeline casserait la compilation du site au lieu de s'y perdre.
            target: cible.map(|c| match c {
                pipeline::CibleDuNiveauTrois::Term { lemma } => LevelThreeTarget::Term(lemma),
                pipeline::CibleDuNiveauTrois::Shem { lemma } => LevelThreeTarget::Shem(lemma),
            }),
        },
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

fn to_chapter(source: pipeline::Chapter) -> Chapter {
    Chapter {
        id: source.id,
        book: source.book_id,
        number: source.n,
        title: source.title,
        subtitle: source.subtitle.map(|s| Subtitle {
            french: s.french,
            hebrew: s.hebrew,
            reference: s.reference,
        }),
        // Deux états, et le contrat le dit maintenant en type plutôt qu'en
        // chaîne. La comparaison à `"locked"` qu'il y avait ici tenait sur une
        // orthographe : le jour où le pipeline aurait écrit `"Locked"`, tout le
        // corpus serait passé en brouillon sans qu'aucun test ne bronche.
        //
        // **Une troisième variante existe en amont, et elle n'est pas encore
        // nommable ici.** `pipeline::Status::Atelier` — les unités de
        // `in-writing/` du vault, 183 contre 60 publiées — est fusionnée dans
        // `device` depuis le 9 décembre 2026 (#412). Ce `match` cessera d'être
        // exhaustif le jour où `device` atteindra `dev`, et **pas avant** :
        // c'est `dev` que clonent `eprouver.yml`, `deployer.yml` et
        // `veiller.yml`. L'écrire aujourd'hui ne rendrait pas le site robuste,
        // ça le rendrait incompilable — une variante inconnue échoue aussi
        // franchement qu'un `match` troué.
        //
        // ==Une branche posée avant la variante qu'elle attrape casse
        // exactement ce qu'elle protège.== L'ordre n'est donc pas un détail de
        // calendrier : c'est la seule façon dont les deux dépôts passent du
        // vert au vert.
        //
        // Ce qu'il faudra écrire est d'un mot, et l'arbitrage est pris :
        //
        //     pipeline::Status::Atelier => Statut::Brouillon,
        //
        // **Replier, et non tomber.** Un `unreachable!()` rendrait 500 sur la
        // page d'un livre entier — ce `match` tourne dans la Lambda, à la
        // première visite d'un livre —, c'est-à-dire la panne la plus bruyante
        // possible pour un cas que deux gardes déclarent impossible. La
        // doctrine du dépôt est l'inverse, et elle est écrite au §8 bis :
        // tolérer en production, refuser à `cargo test`. Ici, c'est
        // `no_workshop_unit_is_embedded`.
        status: match source.status {
            pipeline::Status::Locked => Status::Complete,
            pipeline::Status::Brouillon => Status::Draft,
            // **Posée le 9 décembre 2026 au soir, après la promotion** —
            // `device → dev`, `cafa2b6`. L'arbitrage était écrit ci-dessus
            // depuis le matin et n'a pas bougé : replier, ne pas tomber.
            //
            // L'ordre a tenu : la variante est arrivée sur `dev` d'abord, et
            // cette ligne ensuite. L'inverse aurait cassé la CI pendant toute
            // la journée.
            //
            // Named by no arm since 24 December 2026: ONTBibleApp renames
            // « atelier » to « workshop » (#929), and this variant keeps its
            // old name only until no client spells it. The last arm is the
            // workshop unit, whatever it is called — the price is the
            // exhaustiveness of this one arm, and a fourth status would fold
            // into a draft too, which is the arbitration written above.
            _ => Status::Draft,
        },
        blocks: to_blocks(source.blocks),
        notes: source
            .footer
            .map(|p| to_blocks(p.notes))
            .unwrap_or_default(),
        verse_count: source.verse_count,
    }
}

fn to_book(source: pipeline::Book) -> Book {
    Book {
        id: source.id,
        title: source.title,
        short: source.short,
        // `french` est un `String` dans le contrat, et non un `Option` : le
        // pipeline en garantit un pour les soixante-dix slots. C'était un
        // `Option` ici, par prudence — une prudence que le contrat rend
        // inutile, puisqu'il l'affirme. `hebrew`, lui, manque réellement sur
        // dix-huit livres.
        french: source.french,
        hebrew: source.hebrew.unwrap_or_default(),
        intro: source.intro.map(to_chapter),
        chapters: source.chapters.into_iter().map(to_chapter).collect(),
    }
}

/// Une fiche de Shem, ramenée à la forme d'une entrée de lexique.
///
/// Les trois champs manquants restent vides, et le rendu les tolère déjà : le
/// §8 bis note que `hebrew`, `rendering` et `forms` sont nuls sur plusieurs
/// fiches du glossaire lui-même. Un Shem est simplement le cas où ils le sont
/// toujours.
///
/// **Le lemme est la clé, et il est le même des deux côtés.** C'est ce qui
/// permet à `/fr/lexique/{lemme}` de servir les deux sans que le lecteur ait à
/// savoir lequel il consulte — et c'est ce que le corpus suppose déjà, puisque
/// `Node::Shem` et `Node::Untranslatable` pointent la même route.
fn entry_from_shem(source: pipeline::ShemEntry) -> LexiconEntry {
    LexiconEntry {
        // Le pipeline ne compte pas les noms propres, et l'app n'affiche rien
        // quand le compte est nul. Zéro dit donc la même chose des deux côtés.
        occurrences: 0,
        lemma: source.lemma,
        title: source.title,
        hebrew: String::new(),
        rendering: String::new(),
        forms: Vec::new(),
        // Un nom propre n'est pas un mot qu'on a renoncé à traduire : c'est un
        // mot qui n'en demande pas. Il n'est donc d'aucun des deux segments.
        marked: false,
        is_name: true,
        definition: to_blocks(source.definition),
    }
}

fn entry(source: pipeline::GlossaryEntry) -> LexiconEntry {
    LexiconEntry {
        occurrences: source.count,
        lemma: source.lemma,
        title: source.title,
        hebrew: source.hebrew.unwrap_or_default(),
        rendering: source.rendering.unwrap_or_default(),
        forms: source.forms,
        marked: source.tagged,
        is_name: false,
        definition: to_blocks(source.definition.unwrap_or_default()),
    }
}

// ───────────────────────────── les réalisations ───────────────────────────────

/// Le corpus embarqué.
/// L'analyse d'un livre, faite à la première visite : `None` si son JSON ne se
/// lit pas.
type ParsedOnce = OnceLock<Option<Arc<Book>>>;

pub struct EmbeddedCorpus {
    table_of_contents: Vec<Collection>,
    /// Le JSON de chaque livre, et son analyse une fois faite.
    books: HashMap<&'static str, (&'static str, ParsedOnce)>,
}

impl EmbeddedCorpus {
    pub fn load() -> Result<Self, serde_json::Error> {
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

        let books = BOOKS
            .iter()
            .map(|(id, source)| (*id, (*source, OnceLock::new())))
            .collect();

        Ok(Self {
            table_of_contents,
            books,
        })
    }
}

impl Corpus for EmbeddedCorpus {
    fn table_of_contents(&self) -> &[Collection] {
        &self.table_of_contents
    }

    fn book(&self, id: &str) -> Option<Arc<Book>> {
        let (source, cache) = self.books.get(id)?;
        // L'analyse peut échouer si le pipeline change de forme. Elle rend
        // alors `None`, et la page répond « introuvable » — au lieu de tomber
        // et d'emporter la requête. Le test `tout_le_corpus_s_analyse` interdit
        // que ça arrive sans qu'on le sache.
        cache
            .get_or_init(|| {
                serde_json::from_str::<pipeline::Book>(source)
                    .ok()
                    .map(|dto| Arc::new(to_book(dto)))
            })
            .clone()
    }
}

/// Le lexique embarqué.
pub struct EmbeddedLexicon {
    entries: Vec<LexiconEntry>,
    /// Le lemme vers son rang dans `entries` — une recherche de fiche est un
    /// accès direct et non un parcours des 105 entrées.
    index: HashMap<String, usize>,
    occurrences: OnceLock<HashMap<String, Vec<Occurrence>>>,
    /// `None` quand le pipeline ne l'émet pas encore.
    ///
    /// **Une absence et non une panne** : le site se compile contre le `dist/`
    /// qu'il trouve, et un `dist/` produit avant cette feuille est un `dist/`
    /// légitime. La carte du lexique ne se pose alors pas — plutôt qu'un lien
    /// vers une page vide, qui est la seule chose pire qu'une carte absente.
    pronunciation: Option<Pronunciation>,
}

impl EmbeddedLexicon {
    pub fn load() -> Result<Self, serde_json::Error> {
        let glossary: pipeline::GlossaryFile = serde_json::from_str(GLOSSARY)?;
        let shemot: pipeline::ShemotFile = serde_json::from_str(SHEMOT)?;

        // ── Les deux fichiers font un seul lexique ───────────────────────────
        //
        // Le site publiait `shemot.json` pour les liseuses depuis l'audit (A10)
        // et **ne le consultait pas lui-même**. Les 2 878 liens de Shem du
        // corpus menaient donc tous à « Fiche introuvable » — mesuré : la page
        // d'`eden` faisait 9 752 octets, exactement celle d'un lemme inventé.
        //
        // Le commentaire d'`Absent` disait pourtant qu'on ne pouvait pas y
        // arriver, « les liens d'or venant du même pipeline que le lexique ».
        // Vrai des intraduisibles, faux des Shemot — et c'est la phrase qui a
        // fermé la question pendant dix jours.
        // ── Une fiche peut sortir par les deux portes ───────────────────────
        //
        // Ce ne sont pas deux fichiers, mais **deux emplois** de la même fiche
        // dans le corpus, et le pipeline les compte séparément :
        //
        //     glossary.json   les intraduisibles déclarés au §2.5, balisés `**gras**`
        //     shemot.json     les lemmes cibles d'un `[[link]]` du corpus
        //
        // `moreh` est les deux : le §2.5 le déclare — « celui qui pointe du doigt
        // la direction » — et *Bereshit* 12 écrit « jusqu'au chêne de [[Moreh]] ».
        // Le concept et le lieu, ce que la fiche affirme elle-même : « ce n'est
        // pas une collision de graphies : le lieu porte le nom du concept ».
        //
        // **Ce n'est donc pas un défaut à réparer, c'est un fait à fusionner.**
        // Les deux entrées portent la même définition, au même octet — on n'en
        // garde qu'une, et `chaque_lemme_n_a_qu_une_fiche` refuse le jour où
        // elles différeraient, parce qu'alors ce serait deux fiches rivales pour
        // une seule adresse.
        //
        // **Le glossaire l'emporte**, et ce n'est pas un choix : c'est celui du
        // pipeline, `niveau_trois.rs::le_glossaire_passe_avant_les_shemot`. Son
        // commentaire dit pourquoi l'ordre doit être fixé — « sans quoi la même
        // entrée ouvrirait une fiche ou l'autre selon l'ordre de parcours d'un
        // `HashSet`, qui n'est pas stable ». Trancher autrement ici ferait ouvrir
        // au site une fiche que l'app n'ouvre pas, pour le même mot touché.
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut entries: Vec<LexiconEntry> = Vec::new();
        for entry in glossary
            .entries
            .into_iter()
            .map(entry)
            .chain(shemot.entries.into_iter().map(entry_from_shem))
        {
            if seen.insert(entry.lemma.clone()) {
                entries.push(entry);
            }
        }
        // L'ordre du pipeline suit le vault. Une page de lexique se lit par
        // ordre alphabétique du lemme — et c'est le lemme, pas le titre, qui
        // fait foi : c'est lui qui est dans l'adresse.
        //
        // **Read as an index reads it** (`index_order`): by raw code points,
        // `ḥ`, `ʾ` and `ʿ` all came after Z.
        entries.sort_by(|a, b| crate::domain::register::index_order(&a.lemma, &b.lemma));

        let index = entries
            .iter()
            .enumerate()
            .map(|(rank, e)| (e.lemma.clone(), rank))
            .collect();

        Ok(Self {
            entries,
            index,
            occurrences: OnceLock::new(),
            // Elle **se tait** si elle ne s'analyse pas, au lieu de faire
            // échouer tout le lexique : cent cinq fiches ne valent pas d'être
            // perdues pour une feuille d'appoint.
            pronunciation: serde_json::from_str::<pipeline::PrononciationFile>(PRONUNCIATION)
                .ok()
                .map(|dto| Pronunciation {
                    title: dto.title,
                    blocks: to_blocks(dto.blocks),
                }),
        })
    }
}

impl Lexicon for EmbeddedLexicon {
    fn entries(&self) -> &[LexiconEntry] {
        &self.entries
    }

    fn entry(&self, lemma: &str) -> Option<&LexiconEntry> {
        self.index.get(lemma).map(|rank| &self.entries[*rank])
    }

    fn pronunciation(&self) -> Option<&Pronunciation> {
        self.pronunciation.as_ref()
    }

    fn occurrences(&self, lemma: &str) -> Vec<Occurrence> {
        self.occurrences
            .get_or_init(|| {
                serde_json::from_str::<pipeline::OccurrencesFile>(OCCURRENCES)
                    .map(|dto| {
                        dto.by_lemma
                            .into_iter()
                            .map(|(lemma, list)| {
                                let list = list
                                    .into_iter()
                                    .map(|o| Occurrence {
                                        book: o.book_id,
                                        chapter: o.chapter_id,
                                        verse: o.verse,
                                        shape: o.form,
                                        excerpt: o.snippet,
                                    })
                                    .collect();
                                (lemma, list)
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            })
            .get(lemma)
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let lexicon = EmbeddedLexicon::load().expect("le lexique se charge");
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
    /// un emploi double, que `load` fusionne ; deux entrées **différentes**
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
    /// Après `load`, il n'y a plus de doublon à voir — c'est tout l'objet de
    /// la fusion. Une garde posée sur le résultat mesurerait donc son propre
    /// effet, et passerait toujours.
    #[test]
    fn two_doors_of_a_lemma_lead_to_the_same_text() {
        let glossary: pipeline::GlossaryFile =
            serde_json::from_str(GLOSSARY).expect("le glossaire s'ouvre");
        let shemot: pipeline::ShemotFile =
            serde_json::from_str(SHEMOT).expect("les Shemot s'ouvrent");

        let by_lemma: std::collections::BTreeMap<String, LexiconEntry> = glossary
            .entries
            .into_iter()
            .map(entry)
            .map(|e| (e.lemma.clone(), e))
            .collect();

        let mut shared_count = 0usize;
        let mut diverging: Vec<String> = Vec::new();
        for shem in shemot.entries.into_iter().map(entry_from_shem) {
            if let Some(other) = by_lemma.get(&shem.lemma) {
                shared_count += 1;
                if other.definition != shem.definition {
                    diverging.push(shem.lemma.clone());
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
    /// que ce binaire-ci embarque**. Les deux dépôts n'ont ni le même arbre de
    /// travail ni le même calendrier — `build.rs` colle le `dist/` qu'il
    /// trouve à côté, et un `dist/` bâti à la main depuis une branche qui sert
    /// l'atelier n'a jamais croisé la garde d'amont.
    ///
    /// ==Une garde d'amont dit ce qui a été publié, jamais ce qui a été
    /// embarqué.==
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
    fn no_workshop_unit_is_embedded() {
        let mut seen: std::collections::BTreeMap<String, usize> = Default::default();
        for (id, source) in BOOKS {
            let value: serde_json::Value = serde_json::from_str(source)
                .unwrap_or_else(|error| panic!("le livre « {id} » ne s'analyse pas : {error}"));
            let mut found = Vec::new();
            statuses(&value, &mut found);
            for status in &found {
                *seen.entry(status.clone()).or_default() += 1;
                assert_ne!(
                    status.as_str(),
                    "atelier",
                    "le livre « {id} » embarque une unité d'atelier.\n\
                     \n\
                     Le corpus publié ne porte que `locked` et `brouillon`. Une\n\
                     unité d'atelier ici veut dire que ce `dist/` n'a pas été\n\
                     bâti par `scripts/corpus.sh`, qui refuse de les publier —\n\
                     donc à la main, depuis une branche de l'app qui sert\n\
                     l'atelier. Rebâtir `dist/` plutôt que desserrer cette\n\
                     garde : le site sert les brouillons avec leur mention, il\n\
                     servirait donc celle-ci."
                );
            }
        }

        // ==Une garde qui ne compte rien ne distingue pas « aucun atelier » de
        // « aucun statut lu ».== Le jour où la clé change de nom, le parcours
        // ci-dessus ne trouve plus rien et passe au vert sur un corpus qu'il
        // n'a pas regardé.
        assert!(
            !seen.is_empty(),
            "aucun statut relevé dans les {} livre(s) embarqué(s) — la clé \
             « status » a changé de nom, et cette garde ne mesure plus rien",
            BOOKS.len()
        );
        println!("  statuts embarqués : {seen:?}");
    }

    #[test]
    fn every_embedded_book_parses() {
        for (id, source) in BOOKS {
            // On analyse ici en direct plutôt que par `book()` : celui-ci
            // avale l'erreur pour ne pas tomber en production, et un test qui
            // dit « ça ne marche pas » sans dire pourquoi coûte une heure.
            if let Err(error) = serde_json::from_str::<pipeline::Book>(source) {
                panic!("le livre « {id} » ne s'analyse pas : {error}");
            }
        }

        let corpus = EmbeddedCorpus::load().expect("corpus.json");
        for (id, _) in BOOKS {
            assert!(corpus.book(id).is_some());
        }
    }

    /// Le sommaire porte les 70 livres, pas seulement les trois écrits.
    #[test]
    fn table_of_contents_carries_the_whole_plan() {
        let corpus = EmbeddedCorpus::load().unwrap();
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
        // Ce que le sommaire dit d'écrit doit être ce qui est embarqué. Une
        // divergence donnerait un lien de sommaire vers un livre absent.
        let embedded: Vec<&str> = BOOKS.iter().map(|(id, _)| *id).collect();
        for id in &written {
            assert!(
                embedded.contains(id),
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
        let corpus = EmbeddedCorpus::load().unwrap();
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

    /// Le fichier d'occurrences s'analyse.
    ///
    /// `occurrences()` rend une liste vide quand il échoue — c'est le bon
    /// comportement en production, où une fiche sans renvois vaut mieux qu'une
    /// page en erreur. Mais « vide » et « illisible » se ressemblent trop pour
    /// qu'un test s'en contente.
    #[test]
    fn occurrences_parse() {
        serde_json::from_str::<pipeline::OccurrencesFile>(OCCURRENCES).expect("occurrences.json");
    }

    /// Une fiche se trouve, et ses occurrences pointent des versets réels.
    #[test]
    fn entry_carries_its_occurrences() {
        let lexicon = EmbeddedLexicon::load().expect("glossary.json");
        let corpus = EmbeddedCorpus::load().unwrap();

        let elohim = lexicon.entry("ʾelohim").expect("la fiche « ʾelohim »");
        assert!(!elohim.definition.is_empty());

        let occurrences = lexicon.occurrences("ʾelohim");
        assert!(!occurrences.is_empty(), "« elohim » paraît dans le corpus");

        // Le lien d'une occurrence doit mener quelque part. C'est exactement le
        // défaut qu'on répare : un or qui promet une fiche et n'y mène pas.
        //
        // Toutes les occurrences, pas seulement la première : une seule
        // référence morte suffit à produire une page vide, et rien ne la
        // signalerait.
        for occurrence in &occurrences {
            let book = corpus
                .book(&occurrence.book)
                .unwrap_or_else(|| panic!("livre « {} » absent", occurrence.book));
            let chapter = book
                .chapter(&occurrence.chapter)
                .unwrap_or_else(|| panic!("chapitre « {} » absent", occurrence.chapter));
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
    #[test]
    fn lexicon_is_alphabetical() {
        let lexicon = EmbeddedLexicon::load().unwrap();
        let mut letters: Vec<char> = lexicon
            .entries()
            .iter()
            .map(|e| crate::domain::register::index_letter(&e.lemma))
            .collect();
        letters.dedup();
        let mut sorted = letters.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(letters, sorted);
        assert!(letters.len() > 15, "trop peu de lettres : {letters:?}");
    }
}
