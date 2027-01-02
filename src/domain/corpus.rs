//! Le corpus — sa structure, telle que la liseuse doit la montrer.
//!
//! Ces types sont le **portage** de ce que produit le pipeline. Ils lui sont
//! délibérément fidèles : ce qui s'imbrique dans le `.md` s'imbrique ici, et
//! une structure inventée pour le site aurait fini par diverger de la sienne.
//!
//! Mais fidèle n'est pas identique. Le pipeline sort du JSON à champs
//! optionnels, où « pas de sous-titre » et « sous-titre vide » se ressemblent.
//! Ici, un `Option` dit lequel des deux, et un `enum` interdit un type de bloc
//! qui n'existe pas. C'est l'analyse qui porte le doute, une fois, à la
//! frontière — pas chaque composant d'affichage.
//!
//! Ces types portent `Serialize` : ce sont eux qui voyagent du serveur au
//! navigateur, sans transport intermédiaire. La raison est écrite dans
//! [`crate::domain::text`] — c'est le même arbitrage.
//!
//! Aucune dépendance de données : ce module compile aussi bien pour le
//! navigateur que pour le serveur.

use serde::{Deserialize, Serialize};

use crate::domain::lexicon::{GreekForm, Scope, SourceLanguage, WordNature};
use crate::domain::text::{Node, Verse};

/// L'état d'un chapitre dans le vault.
///
/// Le pipeline n'en connaît que deux — `locked` et `draft` — et le vault
/// en compte aujourd'hui 33 contre 6.
///
/// Le site montre **les deux**. Un brouillon caché donnerait un corpus plus
/// petit qu'il n'est, et le lecteur qui suit un lien vers un chapitre en cours
/// tomberait sur un 404 sans comprendre pourquoi. Il porte donc une mention :
/// le texte est là, et il est annoncé pour ce qu'il est.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    /// `locked` — la traduction est arrêtée.
    #[serde(rename = "Acheve")]
    Complete,
    /// `draft` — elle peut encore bouger. Une mention l'accompagne.
    #[serde(rename = "Brouillon")]
    Draft,
}

impl Status {
    /// Vrai si le chapitre doit porter une mention de brouillon.
    pub fn is_provisional(self) -> bool {
        matches!(self, Status::Draft)
    }
}

/// Un bloc de chapitre — le niveau au-dessus du verset.
///
/// Cinq formes, et c'est tout ce que le pipeline produit : versets, titres
/// intercalaires, listes, paragraphes de commentaire, filets de séparation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Block {
    /// Une suite de versets. C'est la forme dominante — 613 blocs sur 806.
    #[serde(rename = "Versets")]
    Verses(Vec<Verse>),
    /// Un titre intercalaire. `level` vient du nombre de `#` du Markdown.
    #[serde(rename = "Titre")]
    Title { level: u8, nodes: Vec<Node> },
    /// Une liste. Chaque entrée est une suite de nœuds, donc un intraduisible
    /// dans une puce reste un intraduisible.
    #[serde(rename = "Liste")]
    List {
        ordered: bool,
        items: Vec<Vec<Node>>,
    },
    /// Un paragraphe de prose — une note, une remarque de traduction.
    #[serde(rename = "Paragraphe")]
    Paragraph(Vec<Node>),
    /// Une citation détachée — une question posée, une source rapportée.
    #[serde(rename = "Citation")]
    Quote(Vec<Node>),
    /// Un tableau. Chaque cellule est une suite de nœuds, donc un
    /// intraduisible reste cliquable dans une colonne.
    #[serde(rename = "Tableau")]
    Table {
        headers: Vec<Vec<Node>>,
        rows: Vec<Vec<Vec<Node>>>,
    },
    /// Un filet de séparation.
    #[serde(rename = "Filet")]
    Rule,
}

/// **Does the text carry its paragraphs?** Agreed with the vault on
/// 16 December 2026 (ONTBibleApp#658): a vault block is a paragraph, and the
/// verses of one paragraph share a block. A unit is paragraphed when at least
/// half of its verse blocks hold more than one verse.
///
/// Half, not « at least one »: four units have a single grouped block among
/// lone verses, and reading them paragraph by paragraph would put them at one
/// verse per line — worse than fusing. Port of `isParagraphed`, ONTKit
/// `Corpus/Block.swift`.
pub fn is_paragraphed(blocks: &[Block]) -> bool {
    let sizes: Vec<usize> = blocks
        .iter()
        .filter_map(|block| match block {
            Block::Verses(verses) => Some(verses.len()),
            _ => None,
        })
        .collect();
    !sizes.is_empty() && sizes.iter().filter(|&&n| n > 1).count() * 2 >= sizes.len()
}

/// The blocks of continuous reading: the text's own paragraphs when it carries
/// them, otherwise consecutive verses fused into one — a unit the vault has
/// not divided yet does not degrade while it catches up. Headings still cut:
/// prose must not run across a section title. Port of
/// `continuousReadingBlocks`, ONTKit `Corpus/Block.swift`.
pub fn continuous_reading_blocks(blocks: &[Block]) -> Vec<Block> {
    if is_paragraphed(blocks) {
        return blocks.to_vec();
    }
    let mut fused = Vec::with_capacity(blocks.len());
    let mut pending: Vec<Verse> = Vec::new();
    for block in blocks {
        match block {
            Block::Verses(verses) => pending.extend(verses.iter().cloned()),
            other => {
                if !pending.is_empty() {
                    fused.push(Block::Verses(std::mem::take(&mut pending)));
                }
                fused.push(other.clone());
            }
        }
    }
    if !pending.is_empty() {
        fused.push(Block::Verses(pending));
    }
    fused
}

/// La feuille qui explique **comment se prononce ce qui est écrit**.
///
/// ## Pourquoi elle existe
///
/// Le corpus écrit `chokhmah`, `malʾakh`, `Chanokh` — et rien dans la graphie
/// n'avertit le lecteur quand il se trompe. L'auteur lui-même prononçait
/// *Chanokh* « cha-no-q » : les deux consonnes fausses, aucun signe pour le
/// lui dire. Une translittération sans diacritiques est faite pour **remonter
/// à la lettre**, jamais pour guider la bouche.
///
/// ## Elle ne se compose pas ici
///
/// Son titre et ses blocs viennent de `lexique/prononciation.md`, par le
/// pipeline. Le site les affiche et s'arrête là — c'est la règle que l'app
/// s'est donnée, mot pour mot : *« écrire ici une explication de la
/// prononciation en ferait une seconde source, qui divergerait du vault à la
/// première correction »*.
///
/// Et elle arrive en **blocs**, pas en markdown : le rendu pose alors l'or des
/// intraduisibles et la terre brûlée des noms propres sans une ligne de code
/// de plus, avec leurs liens vers les fiches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pronunciation {
    #[serde(rename = "titre")]
    pub title: String,
    #[serde(rename = "blocs")]
    pub blocks: Vec<Block>,
}

/// Le sous-titre d'un chapitre : ce que la tradition en dit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subtitle {
    /// Le nom français du livre — « Genèse ».
    #[serde(rename = "francais")]
    pub french: String,
    /// Son nom hébreu — « בְּרֵאשִׁית ».
    #[serde(rename = "hebreu")]
    pub hebrew: String,
    /// Le renvoi classique — « 1:1 — 2:3 ».
    ///
    /// Il compte : les unités de l'ONT ne coïncident pas avec les chapitres
    /// reçus, et sans ce renvoi personne ne saurait où il se trouve.
    ///
    /// Absent sur une **introduction**, qui ne recouvre aucun verset. D'où
    /// l'`Option` : une chaîne vide se serait affichée comme un tiret orphelin.
    pub reference: Option<String>,
}

/// Un chapitre — l'unité de lecture, et l'unité de partage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    /// Son identifiant — « bereshit-1 ». C'est lui qui est dans l'adresse.
    pub id: String,
    /// L'identifiant du livre auquel il appartient.
    #[serde(rename = "livre")]
    pub book: String,
    /// Son rang dans le livre.
    #[serde(rename = "numero")]
    pub number: u32,
    /// Son titre — « Bereshit 1 ».
    #[serde(rename = "titre")]
    pub title: String,
    #[serde(rename = "sous_titre")]
    pub subtitle: Option<Subtitle>,
    #[serde(rename = "statut")]
    pub status: Status,
    #[serde(rename = "blocs")]
    pub blocks: Vec<Block>,
    /// Les notes de bas de chapitre, si le vault en porte.
    pub notes: Vec<Block>,
    #[serde(rename = "nombre_de_versets")]
    pub verse_count: u32,
}

impl Chapter {
    /// Un verset par son numéro.
    ///
    /// Il faut traverser les blocs : le pipeline découpe un chapitre en
    /// plusieurs blocs de versets séparés par des titres intercalaires, donc la
    /// position d'un verset dans le chapitre n'est pas son numéro.
    pub fn verse(&self, number: u32) -> Option<&Verse> {
        self.blocks.iter().find_map(|block| match block {
            Block::Verses(verses) => verses.iter().find(|v| v.number == number),
            _ => None,
        })
    }

    /// Tous les versets du chapitre, dans l'ordre, blocs confondus.
    pub fn verses(&self) -> impl Iterator<Item = &Verse> {
        self.blocks.iter().flat_map(|block| match block {
            Block::Verses(verses) => verses.as_slice(),
            _ => &[],
        })
    }
}

/// A book: its names and its units, **without their text**.
///
/// The text of a unit is read on demand (`Corpus::chapter`). Everything a page
/// says *about* a book — its list, the neighbours of a unit, the site map — is
/// answered from here, without reading any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    pub id: String,
    /// Le titre translittéré — « Bereshit ».
    pub title: String,
    /// The vault's short name — « Titos » for « El Titos » —, absent when
    /// the book declares none (ONTBibleApp#608, #674).
    pub short: Option<String>,
    /// Le nom reçu en français — « Genèse ».
    pub french: String,
    pub hebrew: String,
    /// L'introduction, quand le livre en a une.
    pub intro: Option<Unit>,
    pub chapters: Vec<Unit>,
}

/// A unit as the lists name it: everything a [`Chapter`] has, but the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub id: String,
    /// Its rank in the book — 0 for an introduction.
    pub number: u32,
    pub title: String,
    pub subtitle: Option<Subtitle>,
    pub status: Status,
    pub verse_count: u32,
}

impl Book {
    /// The units in reading order. The introduction comes first: it is read
    /// before the first chapter, whatever place the pipeline gives it.
    pub fn units(&self) -> impl Iterator<Item = &Unit> {
        self.intro.iter().chain(self.chapters.iter())
    }

    /// Une unité par son identifiant — l'introduction comprise.
    ///
    /// L'introduction est rangée à part dans le pipeline mais elle est servie
    /// par la même adresse : pour un lecteur, c'est une unité comme une autre.
    pub fn unit(&self, id: &str) -> Option<&Unit> {
        self.units().find(|unit| unit.id == id)
    }

    /// Le nombre de versets du livre.
    pub fn verse_count(&self) -> u32 {
        self.chapters.iter().map(|c| c.verse_count).sum()
    }
}

/// L'entrée d'un livre au sommaire — sans son texte.
///
/// Le sommaire cite les 70 livres ; trois seulement sont écrits. Charger leur
/// contenu pour dresser une liste coûterait le corpus entier à chaque visite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookEntry {
    pub id: String,
    #[serde(rename = "titre")]
    pub title: String,
    /// The vault's short name — « Titos » for « El Titos » —, absent when
    /// the book declares none (ONTBibleApp#608, #674).
    #[serde(rename = "court", default)]
    pub short: Option<String>,
    #[serde(rename = "francais")]
    pub french: String,
    #[serde(rename = "hebreu")]
    pub hebrew: String,
    /// Faux tant que le livre n'a pas une ligne. Il reste au sommaire :
    /// l'ampleur du chantier fait partie de ce que le site dit.
    #[serde(rename = "ecrit")]
    pub written: bool,
    /// Le nombre d'unités déjà traduites.
    #[serde(rename = "unites")]
    pub units: u32,
    /// Sa place dans le canon — le « 1 » de Bereshit. L'app l'affiche devant
    /// le titre d'un livre déplié (`BookRow`), et le pipeline le donne : on le
    /// gardait, on le jetait.
    #[serde(rename = "rang")]
    pub rank: u32,
    /// Le nombre de versets déjà traduits, toutes unités confondues — le
    /// « 495 v. » de l'app.
    #[serde(rename = "versets")]
    pub verses: u32,
    /// Le conteneur auquel il appartient, s'il y en a un.
    #[serde(rename = "conteneur")]
    pub container: Option<String>,
    /// Ce que le nom ONT veut dire — absent quand il n'a rien à dire de plus
    /// que son pont. *Marqus* est un nom d'homme.
    #[serde(rename = "glose")]
    pub gloss: Option<String>,
}

/// Un conteneur de livres — les *Eduyot*, les *Trei Asar*, les deux *Igerot*.
///
/// Il existait déjà dans les données, sous forme d'un identifiant porté par
/// chaque livre, et **aucune interface ne l'affichait**. Les vingt-et-une
/// *Igerot* se lisaient comme une liste plate, alors que leur ordre encode un
/// argument.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Container {
    pub id: String,
    #[serde(rename = "titre")]
    pub title: String,
    #[serde(rename = "francais")]
    pub french: String,
    /// Ce que le nom dit, quand ça n'est pas déjà le français.
    #[serde(rename = "glose")]
    pub gloss: Option<String>,
    /// La ligne de sens qui **précède** ce conteneur, quand la coupure est une
    /// rupture et non un rangement.
    ///
    /// Le *Ḥurban* est le seul à en porter une. Une césure marquée partout ne
    /// marquerait plus rien.
    #[serde(rename = "rupture")]
    pub divider: Option<String>,
}

/// Une section du sommaire — Torah, Nevi'im, Ketouvim, Nistarot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub id: String,
    #[serde(rename = "titre")]
    pub title: String,
    /// Le pont — « la Loi », « Écrits apocalyptiques ».
    #[serde(rename = "francais")]
    pub french: String,
    /// Ce que le nom dit — « la Fondation », « les Réalités voilées ».
    /// Absent quand il redirait le pont.
    #[serde(rename = "glose")]
    pub gloss: Option<String>,
    /// Dans l'ordre où leurs livres paraissent. Vide pour la plupart.
    #[serde(rename = "conteneurs")]
    pub containers: Vec<Container>,
    #[serde(rename = "livres")]
    pub books: Vec<BookEntry>,
}

/// L'un des deux ensembles — Kenesset, Berit Hadashah.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    #[serde(rename = "titre")]
    pub title: String,
    #[serde(rename = "francais")]
    pub french: String,
    #[serde(rename = "glose")]
    pub gloss: Option<String>,
    pub sections: Vec<Section>,
}

impl Collection {
    /// Les livres qui ont du texte, toutes sections confondues.
    pub fn written_books(&self) -> impl Iterator<Item = &BookEntry> {
        self.sections
            .iter()
            .flat_map(|s| s.books.iter())
            .filter(|l| l.written)
    }
}

/// L'entrée d'un livre au sommaire, par son identifiant.
///
/// Elle porte ce que le texte complet d'un livre ne porte pas : sa **glose**,
/// le second nom du registre ONT. La page d'un livre et « Mes surlignages » la
/// cherchent ici pour nommer le livre comme le sommaire le nomme.
pub fn book_entry<'a>(collections: &'a [Collection], id: &str) -> Option<&'a BookEntry> {
    collections
        .iter()
        .flat_map(|c| c.sections.iter())
        .flat_map(|s| s.books.iter())
        .find(|b| b.id == id)
}

/// Une fiche de lexique.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LexiconEntry {
    /// Combien de fois le corpus emploie ce terme.
    ///
    /// **Il vient du glossaire, pas des occurrences.** Le pipeline le compte
    /// et l'écrit dans `glossary.json`, dont les noms restent dans le programme ;
    /// les occurrences, elles, se lisent avec la fiche. Afficher ce nombre dans
    /// l'index ne coûte donc rien.
    ///
    /// ==Un compte qu'on a déjà ne se recalcule pas à partir de ce qu'il
    /// résume.==
    ///
    /// Zéro quand le corpus ne l'emploie pas encore : la liste n'affiche alors
    /// rien, comme l'app.
    pub occurrences: u32,
    #[serde(rename = "lemme")]
    pub lemma: String,
    #[serde(rename = "titre")]
    pub title: String,
    #[serde(rename = "hebreu")]
    pub hebrew: String,
    /// Comment le terme est rendu, et où — « l'Être façonné du sol
    /// (Bereshit 1-7) ».
    #[serde(rename = "rendu")]
    pub rendering: String,
    /// Les formes attestées, quand elles diffèrent du lemme.
    #[serde(rename = "formes")]
    pub forms: Vec<String>,
    /// Vrai quand le corpus **marque** ce mot — `**mot**`, rendu en or.
    ///
    /// C'est le `tagged` du pipeline, et il sépare les deux espèces que le
    /// lexique réunit : cent cinq mots laissés debout dans le texte, et
    /// cinquante-cinq **traduits dans le corps** mais dont le rendu est fixé
    /// une fois pour toutes.
    ///
    /// Le site le jetait. Il n'en avait pas l'usage tant que son lexique était
    /// une liste ; il en a un depuis qu'il offre les segments de l'app —
    /// « Tout », « Intraduisibles », « Vocabulaire fixé », « Shemot ».
    ///
    /// **Faux sur un Shem**, qui n'est ni l'un ni l'autre : un nom propre n'est
    /// pas un mot qu'on a renoncé à traduire, c'est un mot qui n'en demande
    /// pas.
    #[serde(rename = "marque")]
    pub marked: bool,
    /// A name of YHWH: gold whether or not the text tags it (Gloire, 31
    /// December 2026), and its page says so.
    #[serde(default)]
    pub divine: bool,
    /// Vrai quand la table de traduction du vault (§3) **fixe** son rendu — voir
    /// [`LexiconSummary::fixed`].
    #[serde(rename = "fixe", default)]
    pub fixed: bool,
    /// Vrai quand la fiche nomme un **Shem** — un porteur — et non un
    /// intraduisible.
    ///
    /// Les deux vivent dans le même lexique et à la même adresse : c'est ce que
    /// le corpus suppose, `Node::Shem` et `Node::Untranslatable` pointant la
    /// même route. Mais ils ne se disent pas pareil, et le titre le dit.
    ///
    /// **Un champ plutôt qu'une déduction.** On pourrait deviner — un Shem n'a
    /// ni rendu, ni formes, ni hébreu à citer. Mais le §8 bis note que ces
    /// champs sont nuls sur plusieurs fiches du glossaire lui-même : la
    /// déduction se tromperait sur celles-là, et se tromperait en silence.
    #[serde(default)]
    #[serde(rename = "est_un_nom")]
    pub is_name: bool,
    /// Where it stands in its own script — see [`LexiconSummary::languages`].
    #[serde(default)]
    pub languages: Vec<SourceLanguage>,
    #[serde(default)]
    pub nature: WordNature,
    #[serde(default)]
    pub greek: Vec<GreekForm>,
    #[serde(default)]
    pub slavonic: Vec<String>,
    pub definition: Vec<Block>,
}

/// A lexicon entry as the index names it: everything but its definition.
///
/// [`LexiconEntry`] says what each field means; this one only leaves out the
/// text, which is read when the entry is opened (`Lexicon::entry`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexiconSummary {
    pub occurrences: u32,
    pub lemma: String,
    pub title: String,
    pub hebrew: String,
    pub rendering: String,
    pub forms: Vec<String>,
    pub marked: bool,
    /// A name of YHWH — [`LexiconEntry::divine`].
    pub divine: bool,
    /// Vrai quand la table de traduction du vault (§3) **fixe** son rendu.
    ///
    /// Pas « tout ce qui n'est pas marqué » : les mots courants — *bayit*, *yom*
    /// — ont une fiche sans que rien ne fixe leur rendu (ONTBibleApp#967).
    pub fixed: bool,
    pub is_name: bool,
    /// The languages the text writes it in. One for a word; a name may have two
    /// — *Kefaʾ* is written in Aramaic and, as Πέτρος, in Greek.
    pub languages: Vec<SourceLanguage>,
    /// Meaningless on a name, which is neither a word nor a verb.
    pub nature: WordNature,
    /// Its Greek spellings: the lemma of a Greek word, or the names a bearer
    /// has in Greek.
    pub greek: Vec<GreekForm>,
    /// A name's Slavonic spellings — `ꙁухе` for *Zucheus*.
    pub slavonic: Vec<String>,
}

impl LexiconSummary {
    /// Whether the list shows it under a scope (`LexiconCatalog.belongs`).
    pub fn belongs(&self, scope: Scope) -> bool {
        match scope {
            Scope::All => true,
            Scope::Untranslatable => self.marked,
            Scope::Fixed => self.fixed,
            Scope::Shemot => self.is_name,
            Scope::Verbs => !self.is_name && self.nature.is_verb(),
            Scope::Words => !self.is_name && self.nature.is_word(),
        }
    }

    pub fn with_definition(self, definition: Vec<Block>) -> LexiconEntry {
        LexiconEntry {
            occurrences: self.occurrences,
            lemma: self.lemma,
            title: self.title,
            hebrew: self.hebrew,
            rendering: self.rendering,
            forms: self.forms,
            marked: self.marked,
            divine: self.divine,
            fixed: self.fixed,
            is_name: self.is_name,
            languages: self.languages,
            nature: self.nature,
            greek: self.greek,
            slavonic: self.slavonic,
            definition,
        }
    }
}

/// Un endroit du corpus où le terme paraît.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Occurrence {
    #[serde(rename = "livre")]
    pub book: String,
    #[serde(rename = "chapitre")]
    pub chapter: String,
    /// Le verset, quand le terme y tombe.
    ///
    /// `None` pour les 319 occurrences qui vivent dans un titre intercalaire ou
    /// une note de chapitre : elles sont réelles, mais elles ne pointent aucun
    /// numéro. Le lien mène alors au chapitre.
    #[serde(rename = "verset")]
    pub verse: Option<u32>,
    /// La forme employée là — elle peut différer du lemme.
    #[serde(rename = "forme")]
    pub shape: String,
    /// Le contexte, tel que le pipeline le coupe.
    #[serde(rename = "extrait")]
    pub excerpt: String,
    /// In a gloss and not in the body of the verse.
    #[serde(rename = "glose", default)]
    pub in_gloss: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verse(number: u32) -> Verse {
        Verse {
            number,
            nodes: vec![Node::Text(format!("verset {number}"))],
        }
    }

    fn verses(numbers: &[u32]) -> Block {
        Block::Verses(numbers.iter().map(|&n| verse(n)).collect())
    }

    fn title() -> Block {
        Block::Title {
            level: 2,
            nodes: vec![Node::Text("Les toledot".into())],
        }
    }

    fn shape(blocks: &[Block]) -> Vec<Vec<u32>> {
        blocks
            .iter()
            .map(|b| match b {
                Block::Verses(v) => v.iter().map(|v| v.number).collect(),
                _ => vec![0],
            })
            .collect()
    }

    #[test]
    fn a_paragraphed_unit_keeps_its_paragraphs() {
        let blocks = [verses(&[1, 2, 3]), verses(&[4]), verses(&[5, 6])];
        assert!(is_paragraphed(&blocks));
        assert_eq!(
            shape(&continuous_reading_blocks(&blocks)),
            vec![vec![1, 2, 3], vec![4], vec![5, 6]]
        );
    }

    #[test]
    fn an_undivided_unit_fuses_but_headings_still_cut() {
        let blocks = [
            verses(&[1]),
            verses(&[2]),
            title(),
            verses(&[3]),
            verses(&[4]),
        ];
        assert!(!is_paragraphed(&blocks));
        assert_eq!(
            shape(&continuous_reading_blocks(&blocks)),
            vec![vec![1, 2], vec![0], vec![3, 4]]
        );
    }

    #[test]
    fn one_grouped_block_among_lone_verses_is_not_enough() {
        let blocks = [verses(&[1]), verses(&[2, 3]), verses(&[4]), verses(&[5])];
        assert!(!is_paragraphed(&blocks));
    }

    #[test]
    fn exactly_half_grouped_counts_as_paragraphed() {
        assert!(is_paragraphed(&[verses(&[1, 2]), verses(&[3])]));
        assert!(!is_paragraphed(&[title()]));
    }

    fn chapter() -> Chapter {
        Chapter {
            id: "bereshit-1".into(),
            book: "bereshit".into(),
            number: 1,
            title: "Bereshit 1".into(),
            subtitle: None,
            status: Status::Draft,
            // Deux blocs de versets séparés par un titre : c'est la forme
            // réelle d'un chapitre du vault, et celle qui piège une recherche
            // naïve par indice.
            blocks: vec![
                Block::Verses(vec![verse(1), verse(2)]),
                Block::Title {
                    level: 2,
                    nodes: vec![Node::Text("L'état sans ordre".into())],
                },
                Block::Verses(vec![verse(3)]),
            ],
            notes: vec![],
            verse_count: 3,
        }
    }

    #[test]
    fn verse_is_found_beyond_blocks() {
        // Le troisième verset vit dans le second bloc. Le chercher à l'indice 2
        // du premier échouerait.
        assert_eq!(chapter().verse(3), Some(&verse(3)));
        assert_eq!(chapter().verse(9), None);
    }

    #[test]
    fn verses_come_out_in_chapter_order() {
        let c = chapter();
        let numbers: Vec<u32> = c.verses().map(|v| v.number).collect();
        assert_eq!(numbers, [1, 2, 3]);
    }

    #[test]
    fn introduction_is_a_unit_like_any_other() {
        let unit = |id: &str, number| Unit {
            id: id.into(),
            number,
            title: "Bereshit".into(),
            subtitle: None,
            status: Status::Draft,
            verse_count: 3,
        };
        let book = Book {
            id: "bereshit".into(),
            title: "Bereshit".into(),
            short: None,
            french: "Genèse".into(),
            hebrew: "בְּרֵאשִׁית".into(),
            intro: Some(unit("bereshit-intro", 0)),
            chapters: vec![unit("bereshit-1", 1)],
        };
        // Rangée à part par le pipeline, elle se trouve par la même adresse —
        // et elle se lit la première.
        assert!(book.unit("bereshit-intro").is_some());
        assert!(book.unit("bereshit-1").is_some());
        assert_eq!(book.units().next().map(|u| u.number), Some(0));
    }
}

/// Les deux demi-anneaux que la translittération emploie — l'alef et le ayin.
///
/// `ʾ` est U+02BE, `ʿ` est U+02BF. **Ce sont des consonnes, pas des ornements.**
const HALF_RINGS: [char; 2] = ['\u{02BE}', '\u{02BF}'];

/// La forme qu'un lemme avait avant que les demi-anneaux ne comptent.
///
/// Une fonction pure, pour qu'elle s'éprouve sans glossaire.
pub fn strip_lemma(lemma: &str) -> String {
    lemma.chars().filter(|c| !HALF_RINGS.contains(c)).collect()
}

/// Les redirections du lexique — **déduites, jamais écrites**.
///
/// ## Ce qu'elles réparent
///
/// Le 13 septembre 2026, le pipeline a cessé de jeter `ʾ` et `ʿ` en fabriquant
/// les clés du glossaire : ce sont des consonnes, et `malʾakh` l'envoyé tombait
/// sur la même clé que `malakh` régner — de sorte que la fiche du verbe, 347
/// emplois, ne pouvait pas être écrite.
///
/// Quarante-quatre clés changent donc. Les anciennes sont dans `sitemap.xml`,
/// donc déclarées aux moteurs ; sans redirection elles rendent 404. L'auteur a
/// tranché pour du **301**.
///
/// ## Pourquoi aucune table n'est écrite
///
/// L'ancienne clé est exactement la nouvelle **privée de ses demi-anneaux**. La
/// table se déduit donc, et trois choses en découlent :
///
/// - **zéro ligne à la main** — quarante-quatre lignes recopiées seraient
///   quarante-quatre occasions de se tromper ;
/// - **elle ne se périme pas** : la prochaine fiche à demi-anneau est couverte
///   sans que personne n'y pense ;
/// - **et elle ne fait rien avant l'heure.** Tant que le glossaire ne porte
///   aucun demi-anneau, elle est vide. Une table écrite à la main aujourd'hui
///   casserait quarante-quatre adresses qui fonctionnent.
///
/// ## La règle qui évite de se retourner contre son but
///
/// **Une redirection ne capte jamais un chemin qui est lui-même un lemme
/// vivant.** La fiche existante gagne, toujours.
///
/// Sans cette exclusion, `malʾakh` engendrerait une redirection depuis `malakh`
/// — qui est le lemme du verbe, avec sa propre fiche. L'adresse naturelle du
/// verbe deviendrait une redirection permanente vers l'envoyé, et un `301` se
/// met en cache sans expiration : le lecteur qui l'a suivie une fois ne
/// retrouverait plus jamais le verbe. On aurait reprise d'une main ce que le
/// changement de clé venait de rendre possible.
pub fn lexicon_redirects(lemmas: &[String], renames: &[Rename]) -> Vec<(String, String)> {
    let live: std::collections::HashSet<&str> = lemmas.iter().map(String::as_str).collect();
    let usable: Vec<&Rename> = {
        let refused = rename_problems(lemmas, renames);
        renames
            .iter()
            .filter(|r| !refused.iter().any(|p| p.concerns(&r.from)))
            .collect()
    };

    // ── Écrit, puis déduit ───────────────────────────────────────────────────
    //
    // La table de la réforme passe **avant** la déduction : elle dit ce qu'une
    // ancienne adresse servait, ce qu'aucun calcul sur la clé neuve ne retrouve.
    // Et chaque source écrite apporte aussi **sa propre forme dépouillée** — la
    // clé d'avant septembre. Sans elle, `leolam` mènerait à `leʿolam`, qui
    // n'existe plus : une 301 vers une 404, ou une chaîne de deux 301. On va
    // donc droit au lemme vivant, en un saut.
    let mut table: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for rename in &usable {
        table.insert(rename.from.clone(), rename.to.clone());
        table
            .entry(strip_lemma(&rename.from))
            .or_insert_with(|| rename.to.clone());
    }

    // La déduction de septembre. Deux lemmes vivants peuvent donner la même
    // forme dépouillée (`roʾeh` et `roʿeh` → `roeh`) : le premier par ordre des
    // codes l'emporte, comme avant — un ordre et non une règle, faute de mieux
    // dans les données.
    let mut deduced: Vec<(String, String)> = lemmas
        .iter()
        .filter(|l| l.chars().any(|c| HALF_RINGS.contains(&c)))
        .map(|l| (strip_lemma(l), l.clone()))
        .collect();
    deduced.sort();
    for (old, lemma) in deduced {
        table.entry(old).or_insert(lemma);
    }

    // ── Puis la forme qu'on tape ─────────────────────────────────────────────
    //
    // Un lecteur qui écrit l'adresse à la main n'a ni `ḥ` ni `ə` sur son clavier :
    // `hesed` et `ruah` rendaient 404 (relevé par le Vault, 23 décembre 2026). La
    // forme repliée de chaque lemme vivant — et de chaque ancienne clé écrite —
    // mène donc à sa fiche, par le même repli que les noms du registre.
    //
    // Elle passe **en dernier** : elle ne sait rien de ce qu'une adresse servait.
    // Et une forme qui replie vers deux fiches distinctes n'est écrite **nulle
    // part** : un 301 se met en cache sans expiration, et le lecteur qui serait
    // tombé sur la mauvaise ne retrouverait plus l'autre. Mieux vaut une 404.
    let mut folded: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    let sources = lemmas
        .iter()
        .map(|l| (l.as_str(), l.as_str()))
        .chain(usable.iter().map(|r| (r.from.as_str(), r.to.as_str())));
    for (source, target) in sources {
        folded
            .entry(super::register::fold(source))
            .or_default()
            .insert(target.to_string());
    }
    for (typed, targets) in folded {
        if let [target] = Vec::from_iter(targets).as_slice() {
            table.entry(typed).or_insert_with(|| target.clone());
        }
    }

    // L'exclusion, et c'est tout le sujet : une redirection ne capte jamais un
    // chemin qui est lui-même un lemme vivant.
    table
        .into_iter()
        .filter(|(old, target)| !live.contains(old.as_str()) && old != target)
        .collect()
}

/// Un renommage de la réforme de la graphie : l'ancienne clé, la nouvelle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rename {
    pub from: String,
    pub to: String,
}

/// Ce qui rend une paire de la table inemployable. Chacune est **écartée** au
/// démarrage — le site sert quand même — et **refusée** par l'épreuve
/// `the_embedded_renames_are_consistent`, qui bloque le déploiement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenameProblem {
    /// La cible n'a pas de fiche : la 301 mènerait à une 404.
    TargetNotLive { from: String, to: String },
    /// La source a encore sa fiche : la rediriger la rendrait injoignable,
    /// et un 301 se met en cache sans expiration.
    SourceIsLive { from: String },
    /// Deux paires pour une même source : laquelle, personne ne le sait.
    DuplicateSource { from: String },
}

impl RenameProblem {
    fn concerns(&self, from: &str) -> bool {
        match self {
            Self::TargetNotLive { from: f, .. }
            | Self::SourceIsLive { from: f }
            | Self::DuplicateSource { from: f } => f == from,
        }
    }
}

pub fn rename_problems(lemmas: &[String], renames: &[Rename]) -> Vec<RenameProblem> {
    let live: std::collections::HashSet<&str> = lemmas.iter().map(String::as_str).collect();
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut problems = Vec::new();
    for rename in renames {
        if !seen.insert(rename.from.as_str()) {
            problems.push(RenameProblem::DuplicateSource {
                from: rename.from.clone(),
            });
        }
        if live.contains(rename.from.as_str()) {
            problems.push(RenameProblem::SourceIsLive {
                from: rename.from.clone(),
            });
        }
        if !live.contains(rename.to.as_str()) {
            problems.push(RenameProblem::TargetNotLive {
                from: rename.from.clone(),
                to: rename.to.clone(),
            });
        }
    }
    problems
}

#[cfg(test)]
mod redirects {
    use super::*;

    fn table(lemmas: &[&str]) -> Vec<(String, String)> {
        let v: Vec<String> = lemmas.iter().map(|s| s.to_string()).collect();
        lexicon_redirects(&v, &[])
    }

    #[test]
    fn glossary_without_half_ring_redirects_nothing() {
        assert!(table(&["adam", "bara", "malakh"]).is_empty());
    }

    #[test]
    fn half_ring_generates_its_stripped_form() {
        assert_eq!(
            table(&["ʾadam", "baraʾ", "raqiaʿ"]),
            vec![
                ("adam".into(), "ʾadam".into()),
                ("bara".into(), "baraʾ".into()),
                ("raqia".into(), "raqiaʿ".into()),
            ]
        );
    }

    /// Le cas qui a motivé l'exclusion, et le seul des quarante-quatre.
    #[test]
    fn live_lemma_is_never_captured() {
        let t = table(&["malakh", "malʾakh"]);
        assert!(
            t.is_empty(),
            "`malakh` est un lemme vivant — le rediriger vers `malʾakh` rendrait \
             la fiche du verbe injoignable, et un 301 ne se reprend pas : {t:?}"
        );
    }

    /// Le seul des quarante-quatre où le tiret pouvait piéger — la session de
    /// l'app y a trouvé un défaut dans son premier jet, qui rendait
    /// `basarʾechad`.
    #[test]
    fn dash_survives_the_stripping() {
        assert_eq!(
            table(&["basar-ʾechad"]),
            vec![("basar-echad".into(), "basar-ʾechad".into())]
        );
    }

    #[test]
    fn two_lemmas_with_same_stripped_form_yield_one_entry() {
        // `ʿani` pauvre et `ʾani` moi dépouillent tous deux en `ani` : l'ancienne
        // adresse était ambiguë, et aucune redirection ne peut la désambiguïser.
        // On en garde une seule, la première par ordre, plutôt que d'en écrire
        // deux dont la seconde ne servirait jamais.
        let t = table(&["ʿani", "ʾani"]);
        assert_eq!(t.len(), 1, "{t:?}");
        assert_eq!(t[0].0, "ani");
    }

    fn renames(pairs: &[(&str, &str)]) -> Vec<Rename> {
        pairs
            .iter()
            .map(|(f, t)| Rename {
                from: f.to_string(),
                to: t.to_string(),
            })
            .collect()
    }

    fn with(lemmas: &[&str], pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        let v: Vec<String> = lemmas.iter().map(|s| s.to_string()).collect();
        lexicon_redirects(&v, &renames(pairs))
    }

    /// Le cas que la déduction ne peut pas voir : rien à dépouiller dans `ḥesed`
    /// ne redonne `chesed`.
    #[test]
    fn a_written_rename_redirects_what_no_stripping_finds() {
        let t = with(&["ḥesed"], &[("chesed", "ḥesed")]);
        assert!(t.contains(&("chesed".into(), "ḥesed".into())), "{t:?}");
    }

    /// La clé d'avant septembre va droit au lemme vivant, en un seul saut :
    /// `leolam` ne passe pas par `leʿolam`, qui n'existe plus.
    #[test]
    fn the_september_key_of_a_renamed_lemma_jumps_straight_to_it() {
        let t = with(&["le-ʿolam"], &[("leʿolam", "le-ʿolam")]);
        assert!(t.contains(&("leʿolam".into(), "le-ʿolam".into())), "{t:?}");
        assert!(t.contains(&("leolam".into(), "le-ʿolam".into())), "{t:?}");
        assert!(
            t.iter().all(|(_, target)| target == "le-ʿolam"),
            "aucune redirection ne vise une clé morte : {t:?}"
        );
    }

    /// La table écrite l'emporte sur la déduction pour une même ancienne clé :
    /// elle sait ce que l'adresse servait, le calcul ne le sait pas.
    #[test]
    fn a_written_rename_wins_over_a_deduced_one() {
        // `reshit` se déduirait de `reʾshit` ; la table l'envoie ailleurs.
        let t = with(&["reʾshit", "reshit-autre"], &[("reshit", "reshit-autre")]);
        assert!(
            t.contains(&("reshit".into(), "reshit-autre".into())),
            "{t:?}"
        );
    }

    #[test]
    fn a_rename_towards_a_missing_entry_is_refused_and_ignored() {
        let lemmas = vec!["ḥesed".to_string()];
        let pairs = renames(&[("chesed", "hesed")]);
        assert_eq!(
            rename_problems(&lemmas, &pairs),
            vec![RenameProblem::TargetNotLive {
                from: "chesed".into(),
                to: "hesed".into()
            }]
        );
        assert!(
            lexicon_redirects(&lemmas, &pairs)
                .iter()
                .all(|(old, _)| old != "chesed"),
            "une 301 vers une 404 est pire qu'une 404"
        );
    }

    /// L'adresse tapée sans diacritiques mène à la fiche.
    #[test]
    fn the_typed_form_leads_to_the_entry() {
        let t = table(&["ḥesed", "ruaḥ", "bəmidbar"]);
        assert!(t.contains(&("hesed".into(), "ḥesed".into())), "{t:?}");
        assert!(t.contains(&("ruah".into(), "ruaḥ".into())), "{t:?}");
        assert!(t.contains(&("bemidbar".into(), "bəmidbar".into())), "{t:?}");
    }

    /// Une fiche disparue garde sa forme tapée : `nahor` suit `naḥor` vers sa
    /// nouvelle fiche, en un seul saut.
    #[test]
    fn the_typed_form_of_a_renamed_key_follows_it() {
        let t = with(
            &["naḥor-fils-de-teraḥ"],
            &[("naḥor", "naḥor-fils-de-teraḥ")],
        );
        assert!(
            t.contains(&("nahor".into(), "naḥor-fils-de-teraḥ".into())),
            "{t:?}"
        );
        assert!(
            t.contains(&("nahor-fils-de-terah".into(), "naḥor-fils-de-teraḥ".into())),
            "{t:?}"
        );
    }

    /// Deux fiches pour une forme tapée : aucune n'est sûre, donc aucune.
    #[test]
    fn an_ambiguous_typed_form_redirects_nowhere() {
        let t = table(&["ṭov", "tôv"]);
        assert!(t.iter().all(|(old, _)| old != "tov"), "{t:?}");
    }

    /// La forme tapée ne capte jamais un lemme vivant.
    #[test]
    fn the_typed_form_never_captures_a_live_lemma() {
        let t = table(&["hesed", "ḥesed"]);
        assert!(t.iter().all(|(old, _)| old != "hesed"), "{t:?}");
    }

    #[test]
    fn a_rename_from_a_live_entry_is_refused_and_ignored() {
        let lemmas = vec!["malakh".to_string(), "malʾakh".to_string()];
        let pairs = renames(&[("malakh", "malʾakh")]);
        assert_eq!(
            rename_problems(&lemmas, &pairs),
            vec![RenameProblem::SourceIsLive {
                from: "malakh".into()
            }]
        );
        assert!(lexicon_redirects(&lemmas, &pairs).is_empty());
    }

    #[test]
    fn a_duplicated_source_is_refused_whole() {
        let lemmas = vec!["ḥesed".to_string(), "ḥen".to_string()];
        let pairs = renames(&[("chesed", "ḥesed"), ("chesed", "ḥen")]);
        assert_eq!(
            rename_problems(&lemmas, &pairs),
            vec![RenameProblem::DuplicateSource {
                from: "chesed".into()
            }]
        );
        assert!(
            lexicon_redirects(&lemmas, &pairs)
                .iter()
                .all(|(old, _)| old != "chesed"),
            "deux cibles pour une source : aucune n'est sûre"
        );
    }
}
