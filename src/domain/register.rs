//! Le nom d'un livre ou d'une section, selon le registre du lecteur.
//!
//! Porté de `Registre` dans l'app (`ONTKit/Corpus/Registre.swift`) — `title`,
//! `subtitle`, `frenchIsTitle` et le titre d'unité de `ReadingModel`. **La
//! règle vit ici et non dans une vue** : le sommaire, la barre latérale, la
//! page d'un livre, la pastille de lecture, « Reprendre » et « Mes
//! surlignages » la demandent tous à ce module. L'app avait payé l'inverse :
//! une copie privée de la règle dans une liste, aucune dans son sélecteur, qui
//! affichait donc le français quel que soit le réglage.
//!
//! ## Le français reçu passe en titre — 10 décembre 2026
//!
//! Décision de Gloire, prise dans l'app (ONTBibleApp#488) : « le fr reçu
//! activé ne met pas le nom des livres en fr », puis « tu as oublié de faire
//! la même chose pour les sections ». Allumé, le pont devient le titre et le
//! nom ONT passe dessous. Éteint, rien ne change.
//!
//! C'est une exception assumée à la §2.6 de la charte du vault — « le nom
//! hébreu translittéré est le vrai titre du livre » —, pour qui allume le
//! réglage.
//!
//! ## L'édition garde le nom ONT en titre
//!
//! La décision est née dans l'app, et c'est la webapp qui reproduit l'app.
//! L'édition reproduit la liseuse de la production — « pour l'UI de la
//! liseuse je veux vraiment la prod » — : ses titres restent les noms ONT, et
//! le réglage n'y change que la ligne de dessous, comme avant. C'est le rôle
//! que la vitrine tient dans l'app, qui garde elle aussi l'hébreu en titre.

use serde::{Deserialize, Serialize};

/// How the number of a numbered book is written.
///
/// The vault writes it in Hebrew, **as the last word**: *Qorintiyim Alef*,
/// *Yohanan Gimel*. A reader may prefer the digit first, as in the Bibles they
/// know: *1 Qorintiyim*. Port of `BookNumbering`, ONTKit
/// `Corpus/BookNaming.swift` (ONTBibleApp#674).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
// Stored in the browser under these names, which therefore never translate.
#[serde(rename_all = "lowercase")]
pub enum BookNumbering {
    /// *Qorintiyim Alef* — the vault's writing.
    #[default]
    Hebrew,
    /// *1 Qorintiyim*.
    Digits,
}

/// The ONT name of a book, as the reader chose to read it.
///
/// Gloire, 16 December 2026: a **short** name by default — the addressee or
/// the author, without the genre prefix: *El Titos* → *Titos*, *Igeret
/// Yohanan Alef* → *Yohanan Alef* —, and the full name for whoever turns it
/// on. The short name comes from the vault (the `Court` column of
/// `corpus-order.md`); a book that declares none keeps its title.
///
/// Only the **ONT name** changes. With the bridge on, the French stays the
/// title and this name goes underneath.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BookNaming {
    /// The vault's full name rather than the short one.
    pub full: bool,
    pub numbering: BookNumbering,
}

impl BookNaming {
    /// The words the vault writes as a final number. The corpus uses none
    /// past *Gimel*; *Dalet* waits for the next book in four. *He* is left out:
    /// it is also a word, and a fifth part exists nowhere.
    const HEBREW_ORDINALS: [(&'static str, u32); 4] =
        [("Alef", 1), ("Bet", 2), ("Gimel", 3), ("Dalet", 4)];

    /// The name to show, from the vault's title and its short name.
    pub fn name(self, title: &str, short: Option<&str>) -> String {
        let chosen = match short.filter(|s| !self.full && !s.trim().is_empty()) {
            Some(short) => short,
            None => title,
        };
        match self.numbering {
            BookNumbering::Hebrew => chosen.to_string(),
            BookNumbering::Digits => Self::digits_first(chosen),
        }
    }

    /// *Qorintiyim Alef* → *1 Qorintiyim*. A name without a final number stays
    /// as it is, and so does a name made of the number alone: it would have
    /// nothing to precede.
    fn digits_first(name: &str) -> String {
        let Some((rest, last)) = name.rsplit_once(' ') else {
            return name.to_string();
        };
        let rest = rest.trim();
        // « alef » as well as « Alef »: the vault writes both in its titles.
        // Only the first letter is raised, exactly as the app does.
        let mut letters = last.chars();
        let capitalized: String = letters
            .next()
            .map(|first| first.to_uppercase().chain(letters).collect())
            .unwrap_or_default();
        let number = Self::HEBREW_ORDINALS
            .iter()
            .find(|(word, _)| *word == capitalized)
            .map(|(_, n)| n);
        match number {
            Some(n) if !rest.is_empty() => format!("{n} {rest}"),
            _ => name.to_string(),
        }
    }
}

// `BRIDGES`, `UNIT_WORD`, `UNITS_WORD` — engendrés par `build.rs` depuis le
// catalogue de l'app, `app/Resources/Ponts.xcstrings` ; `GLOSSES` depuis
// `Gloses.xcstrings`.
include!(concat!(env!("OUT_DIR"), "/bridges.rs"));

/// La langue du pont — ONTBibleApp#587, 10 décembre 2026.
///
/// **Le pont se traduit, et la glose aussi depuis le 16 décembre 2026.** Le
/// pont est le nom que le lecteur connaît par sa tradition — « la Loi », *the
/// Law*, 律法 ; la glose est la traduction ONT elle-même. La règle « la glose
/// ne se traduit jamais » a été levée par Gloire, qui lisait « les Réalités
/// voilées » sous une interface en anglais (ONTBibleApp#710). Les
/// intraduisibles y restent en hébreu translittéré : « those who carry the
/// davar ».
///
/// Les sept langues de l'interface de l'app, chacune nommée **dans sa propre
/// langue** : on cherche « 日本語 », pas « japonais ».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BridgeLanguage {
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "ja")]
    Japanese,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "he")]
    Hebrew,
    #[serde(rename = "zh-Hans")]
    SimplifiedChinese,
}

impl BridgeLanguage {
    /// Dans l'ordre du sélecteur de l'app (`Registre.bridgeLanguages`).
    pub const ALL: [Self; 7] = [
        Self::French,
        Self::English,
        Self::Japanese,
        Self::German,
        Self::Spanish,
        Self::Hebrew,
        Self::SimplifiedChinese,
    ];

    /// Le code de langue du catalogue de l'app.
    pub fn code(self) -> &'static str {
        match self {
            Self::French => "fr",
            Self::English => "en",
            Self::Japanese => "ja",
            Self::German => "de",
            Self::Spanish => "es",
            Self::Hebrew => "he",
            Self::SimplifiedChinese => "zh-Hans",
        }
    }

    /// Son nom dans sa propre langue — l'endonyme.
    pub fn endonym(self) -> &'static str {
        match self {
            Self::French => "Français",
            Self::English => "English",
            Self::Japanese => "日本語",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::Hebrew => "עברית",
            Self::SimplifiedChinese => "简体中文",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.code() == code)
    }
}

/// Ce qui décide du nom affiché : le réglage du lecteur, et l'habillage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register {
    /// « Le nom reçu » — `Preferences::french`.
    pub received_french: bool,
    /// Vrai sous l'édition, où le nom ONT reste le titre quel que soit le
    /// réglage.
    pub ont_title_kept: bool,
    /// La langue du pont — `None` : celle de l'interface, c'est-à-dire le
    /// français tant que le site ne sert que lui.
    pub bridge_language: Option<BridgeLanguage>,
    /// Short or full book names, and how their number is written.
    pub naming: BookNaming,
}

impl Register {
    /// The ONT name of a **book**, as the reader chose it. Sections keep their
    /// name: only books have a short name and a number.
    pub fn book_name(self, title: &str, short: Option<&str>) -> String {
        self.naming.name(title, short)
    }

    /// [`Self::title`] for a book: its ONT name goes through the naming first.
    pub fn book_title(self, title: &str, short: Option<&str>, french: &str) -> String {
        self.title(&self.book_name(title, short), french)
    }

    /// [`Self::subtitle`] for a book.
    pub fn book_subtitle(
        self,
        title: &str,
        short: Option<&str>,
        french: &str,
        gloss: Option<&str>,
    ) -> Option<String> {
        self.subtitle(&self.book_name(title, short), french, gloss)
    }

    /// Le titre d'un livre ou d'une section.
    ///
    /// En titre, un pont prend sa majuscule initiale, et elle seule. Les ponts
    /// des sections s'écrivent « la Nouvelle Alliance », « les Écrits » : faits
    /// pour se lire *sous* le nom ONT, ils portent l'article en minuscule.
    pub fn title(self, ont: &str, french: &str) -> String {
        if self.french_is_title(french) {
            with_capital_initial(&self.bridge(french.trim()))
        } else {
            ont.to_string()
        }
    }

    /// Le nom sous le titre, ou `None` quand il n'y a rien à dire.
    ///
    /// Le nom ONT quand le français est en titre. Sinon le second nom du
    /// registre : le pont en français reçu, la glose sinon — et le pont quand
    /// il n'y a pas de glose, *Marqus* étant un nom d'homme dont « Marc » est
    /// tout ce qu'il y a à dire.
    ///
    /// **Un pont qui redit le nom ONT est tenu pour absent.** « Torah reste
    /// Torah », a dit Gloire : sans cette garde on lirait « Torah » sous
    /// « Torah ». Et ce n'est pas un cas d'avenir — quatre livres ont déjà un
    /// pont identique à leur nom, *Amos*, *Ruth*, *Esther* et *Daniel*, et le
    /// site les doublait.
    pub fn subtitle(self, ont: &str, french: &str, gloss: Option<&str>) -> Option<String> {
        let bridge = non_blank(french).filter(|bridge| !same_name(without_article(bridge), ont));
        if bridge.is_some() && self.french_titles() {
            return Some(ont.to_string());
        }
        // La règle 3 se juge sur le pont **français**, comme chez l'app : c'est
        // lui que le corpus compare au nom ONT. La traduction vient après.
        let bridge = bridge.map(|b| self.bridge(b));
        if self.received_french {
            bridge
        } else {
            gloss.and_then(non_blank).map(|g| self.gloss(g)).or(bridge)
        }
    }

    /// La glose dans la langue du pont — sans traduction, le français.
    ///
    /// `Registre.gloss` (ONTBibleApp#710) : la clé est la glose française du
    /// corpus, comme le pont. Une glose que la table ne porte pas encore reste
    /// en français plutôt que de disparaître.
    pub fn gloss(self, french: &str) -> String {
        let language = self.language();
        if language == BridgeLanguage::French {
            return french.to_string();
        }
        lookup(
            GLOSSES
                .iter()
                .find(|(key, _)| *key == french)
                .map(|(_, t)| *t),
            language,
        )
        .map_or_else(|| french.to_string(), str::to_string)
    }

    /// Le pont dans la langue choisie — sans traduction, le français.
    ///
    /// C'est `Registre.bridge` : la clé est le pont français du corpus. Une
    /// section que la table ne porte pas encore garde son pont français
    /// plutôt que de disparaître.
    pub fn bridge(self, french: &str) -> String {
        let language = self.language();
        if language == BridgeLanguage::French {
            return french.to_string();
        }
        lookup(
            BRIDGES
                .iter()
                .find(|(key, _)| *key == french)
                .map(|(_, t)| *t),
            language,
        )
        .map_or_else(|| french.to_string(), str::to_string)
    }

    /// « Chapitre 7 » dans la langue du pont — c'en est un : le nom que la
    /// tradition donne à la division, pas celui de l'ONT.
    pub fn unit_word(self, number: u32) -> String {
        match lookup(Some(UNIT_WORD), self.language()) {
            Some(pattern) if self.language() != BridgeLanguage::French => {
                pattern.replace("%lld", &number.to_string())
            }
            _ => format!("Chapitre {number}"),
        }
    }

    /// Le même au pluriel, pour l'en-tête du groupe des unités.
    pub fn units_word(self) -> String {
        match lookup(Some(UNITS_WORD), self.language()) {
            Some(word) if self.language() != BridgeLanguage::French => word.to_string(),
            _ => "Chapitres".to_string(),
        }
    }

    /// La langue dans laquelle un pont s'affiche — celle de l'interface, le
    /// français, quand le lecteur n'en a pas choisi.
    pub fn language(self) -> BridgeLanguage {
        self.bridge_language.unwrap_or(BridgeLanguage::French)
    }

    /// Vrai quand le titre affiché est le pont, qui ne prend donc pas
    /// l'italique de la translittération.
    ///
    /// Il lit le pont **brut**, comme l'app : *Amos*, dont le pont redit le
    /// nom, passe en romain avec les autres titres français, au lieu de rester
    /// seul en italique au milieu d'eux.
    pub fn french_is_title(self, french: &str) -> bool {
        self.french_titles() && non_blank(french).is_some()
    }

    /// Le titre d'une unité retenue — « Bereshit 2 » —, recomposé dans le
    /// registre du jour.
    ///
    /// Une position garde son titre **en texte**, au moment où on la pose : le
    /// relire tel quel figerait le registre du jour de la lecture. C'est le
    /// `ReadingModel.unitTitle` de l'app. Une introduction, ou un titre qui
    /// n'a pas la forme « livre rang », garde le titre retenu.
    pub fn unit_title(
        self,
        recorded: &str,
        ont: &str,
        short: Option<&str>,
        french: &str,
    ) -> String {
        let rank = recorded
            .strip_prefix(ont)
            .and_then(|rest| rest.strip_prefix(' '))
            .filter(|n| n.bytes().all(|b| b.is_ascii_digit()) && n.bytes().any(|b| b != b'0'));
        match rank {
            Some(n) => format!("{} {n}", self.book_title(ont, short, french)),
            None => recorded.to_string(),
        }
    }

    /// Is the unit title `unit_title` shows an ONT name — a transliteration,
    /// set in Literata italic (Gloire, 23 December 2026)?
    ///
    /// Not simply the negation of `french_is_title`: an introduction keeps its
    /// recorded ONT title even under French titles, and so does a title that
    /// has not the « book rank » shape.
    pub fn unit_title_is_ont(
        self,
        recorded: &str,
        ont: &str,
        short: Option<&str>,
        french: &str,
    ) -> bool {
        !self.french_is_title(french) || self.unit_title(recorded, ont, short, french) == recorded
    }

    fn french_titles(self) -> bool {
        self.received_french && !self.ont_title_kept
    }
}

/// Deux noms disent-ils le même mot ?
///
/// Insensible à la casse, aux apostrophes typographiques et aux blancs. L'app
/// compare aussi **sans les accents**, et le navigateur n'a pas de quoi le
/// faire sans embarquer une table Unicode dans le wasm. C'est une épreuve qui
/// tient l'écart (`infrastructure::corpus`) : sur chaque nom du corpus réel,
/// elle compare ce verdict à celui du repli du pipeline, `ont::search::fold`,
/// et rougit le jour où un pont ne diffère de son nom que par un accent.
/// The bridge without its French article: « la Torah » repeats *Torah*.
/// Gloire wanted the article (16 December 2026: « la Torah, comme les
/// Évangiles »); without this, « Torah » would sit under « La Torah ». Port of
/// `withoutArticle`, ONTKit `Registre.swift` (ONTBibleApp#679).
fn without_article(text: &str) -> &str {
    // The articles of the French bridge, which are removed — never translated.
    const ARTICLES: [&str; 5] = ["la ", "le ", "les ", "l'", "l\u{2019}"];
    let lowered = text.to_lowercase();
    ARTICLES
        .iter()
        .find(|article| lowered.starts_with(*article))
        .and_then(|article| text.get(article.len()..))
        .unwrap_or(text)
}

pub fn same_name(a: &str, b: &str) -> bool {
    fold(a) == fold(b)
}

include!(concat!(env!("OUT_DIR"), "/latin_fold.rs"));

pub(crate) fn fold(text: &str) -> String {
    text.split_whitespace()
        .map(|word| word.chars().flat_map(fold_char).collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}

/// One character as the comparison reads it: nothing for a half-ring.
fn fold_char(c: char) -> impl Iterator<Item = char> {
    let folded = match c {
        // Les demi-anneaux tombent, comme dans `ont::search::fold`
        // (ONTBibleApp#677) : « ʿAmos » redit son pont « Amos ».
        '\u{02BE}' | '\u{02BF}' => None,
        '\u{2019}' | '\u{02BC}' => Some('\''),
        // The vault's spelling of 21 December 2026 (vault #285): « Řūth » must
        // redo its bridge « Ruth ». Diacritics fold as the search folds them;
        // the schwa has no decomposition and folds to the vowel it is read as.
        'ə' => Some('e'),
        'Ə' => Some('E'),
        other => Some(
            LATIN_FOLD
                .binary_search_by_key(&other, |&(accented, _)| accented)
                .map_or(other, |i| LATIN_FOLD[i].1),
        ),
    };
    folded.into_iter().flat_map(char::to_lowercase)
}

/// **Where a word stands in a passage**, as bytes of the passage itself, read
/// on the fold: « malakhi » finds *Malʾakhi*. A half-ring opening the word is
/// taken with it. Under two characters, nothing is highlighted. The rule of the
/// app's passage rows (ONTBibleApp#1333).
pub fn match_range(text: &str, needle: &str) -> Option<std::ops::Range<usize>> {
    let needle: Vec<char> = fold(needle).chars().collect();
    if needle.len() < 2 {
        return None;
    }
    // Each folded character keeps the place it came from.
    let folded: Vec<(char, usize, usize)> = text
        .char_indices()
        .flat_map(|(start, c)| {
            let end = start + c.len_utf8();
            let c = if c.is_whitespace() { ' ' } else { c };
            fold_char(c).map(move |f| (f, start, end))
        })
        .collect();
    let found = folded
        .windows(needle.len())
        .find(|window| window.iter().map(|(c, _, _)| c).eq(needle.iter()))?;
    let mut start = found[0].1;
    let end = found[found.len() - 1].2;
    if let Some(ring @ ('\u{02BE}' | '\u{02BF}')) = text[..start].chars().next_back() {
        start -= ring.len_utf8();
    }
    Some(start..end)
}

/// **The letter a word is filed under in an index**, read on its fold: `ʿĀdāh`
/// under A, `ḥesed` under H (ONTBibleApp#1022).
///
/// The first *unaccented* letter is not that letter. It skipped every accented
/// initial: « ḥesed » was filed under E, « ḥokhmah » under O, and « ḥuqqah »
/// stood alone under U.
pub fn index_letter(word: &str) -> char {
    fold(word)
        .chars()
        .find(char::is_ascii_alphabetic)
        .map_or('—', |letter| letter.to_ascii_uppercase())
}

fn lookup(
    table: Option<&'static [(&'static str, &'static str)]>,
    language: BridgeLanguage,
) -> Option<&'static str> {
    table?
        .iter()
        .find(|(code, _)| *code == language.code())
        .map(|(_, t)| *t)
}

fn non_blank(text: &str) -> Option<&str> {
    (!text.trim().is_empty()).then_some(text)
}

fn with_capital_initial(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) if first.is_lowercase() => first.to_uppercase().chain(chars).collect(),
        _ => text.to_string(),
    }
}

/// Les épreuves de l'app (`RegistreTitleTests`), une à une, plus ce que le
/// site ajoute : l'édition, et le titre d'une unité retenue.
#[cfg(test)]
mod tests {
    /// The cases the app settled (ONTBibleApp#1022), and the ones production
    /// showed misfiled on 25 December 2026.
    #[test]
    fn a_match_takes_the_half_ring_that_opens_the_word() {
        let found = |text: &str, needle: &str| {
            super::match_range(text, needle).map(|range| text[range].to_string())
        };
        assert_eq!(found("le ʿĀdāh vint", "adah"), Some("ʿĀdāh".into()));
        assert_eq!(found("un Malʾakhi.", "malakhi"), Some("Malʾakhi".into()));
        assert_eq!(found("un mot", "autre"), None);
        assert_eq!(found("un mot", "m"), None);
    }

    #[test]
    fn an_index_reads_the_folded_word() {
        for (word, letter) in [
            ("ʿĀdāh", 'A'),
            ("ʾel", 'E'),
            ("ḥesed", 'H'),
            ("ḥokhmah", 'H'),
            ("ḥuqqah", 'H'),
            ("Řūaḥ", 'R'),
            ("Məthūshāʾél", 'M'),
            ("16", '—'),
        ] {
            assert_eq!(super::index_letter(word), letter, "{word}");
        }
    }

    /// Un nom qui ne diffère de son pont que par un demi-anneau le redit :
    /// « ʿAmos » sous « Amos » serait un doublon (vault #243).
    #[test]
    fn half_rings_do_not_make_a_name_different() {
        assert!(same_name("ʿAmos", "Amos"));
        assert!(same_name("ʾEster", "Ester"));
        assert!(!same_name("Rut", "Ruth"));
        // The vault's spelling of 21 December 2026 (vault #285): diacritics
        // fold as the search folds them, so the bridge is not said twice.
        assert!(same_name("Řūth", "Ruth"));
        assert!(same_name("Tōřāh", without_article("la Torah")));
        assert!(same_name("Bəmidbar", "Bemidbar"));
        assert!(same_name("Yəhōshuaʿ", "Yehoshua"));
        assert!(!same_name("Šəmōt", "Shemot"));
    }

    /// Une glose que la table ne porte pas reste en français, et le français
    /// ne passe jamais par la table — ONTBibleApp#710.
    #[test]
    fn a_gloss_falls_back_to_french() {
        let english = Register {
            received_french: false,
            bridge_language: Some(BridgeLanguage::English),
            ..ON
        };
        assert_eq!(
            english.gloss("une glose qui n'existe pas"),
            "une glose qui n'existe pas"
        );
        let french = Register {
            bridge_language: None,
            ..english
        };
        assert_eq!(french.gloss("aux Galatiyim"), "aux Galatiyim");
    }

    /// Quand la table est là, la glose suit la langue du pont, et le sous-titre
    /// d'un livre aussi. Elle est absente tant que la branche de l'app lue
    /// n'a pas reçu ONTBibleApp#710 : le cas se tait alors, il ne ment pas.
    #[test]
    fn a_gloss_follows_the_bridge_language() {
        let Some((key, translations)) = GLOSSES.first() else {
            return;
        };
        let Some((code, translated)) = translations.iter().find(|(code, _)| *code == "en") else {
            return;
        };
        assert_eq!(*code, "en");
        let english = Register {
            received_french: false,
            bridge_language: Some(BridgeLanguage::English),
            ..ON
        };
        assert_eq!(english.gloss(key), *translated);
        assert_eq!(
            english.subtitle("Galatiyim", "", Some(key)).as_deref(),
            Some(*translated)
        );
    }
    use super::*;

    const ON: Register = Register {
        received_french: true,
        ont_title_kept: false,
        bridge_language: None,
        naming: BookNaming {
            full: false,
            numbering: BookNumbering::Hebrew,
        },
    };
    const OFF: Register = Register {
        received_french: false,
        ont_title_kept: false,
        bridge_language: None,
        naming: BookNaming {
            full: false,
            numbering: BookNumbering::Hebrew,
        },
    };
    const EDITION: Register = Register {
        received_french: true,
        ont_title_kept: true,
        bridge_language: None,
        naming: BookNaming {
            full: false,
            numbering: BookNumbering::Hebrew,
        },
    };

    #[test]
    fn a_recorded_unit_title_takes_the_short_name() {
        assert_eq!(
            OFF.unit_title("El Titos 2", "El Titos", Some("Titos"), "Tite"),
            "Titos 2"
        );
        assert_eq!(
            ON.unit_title("El Titos 2", "El Titos", Some("Titos"), "Tite"),
            "Tite 2"
        );
        assert_eq!(
            OFF.book_subtitle("El Titos", Some("Titos"), "Tite", None)
                .as_deref(),
            Some("Tite")
        );
        assert_eq!(
            ON.book_subtitle("El Titos", Some("Titos"), "Tite", None)
                .as_deref(),
            Some("Titos")
        );
    }

    /// What is shown decides the italic, not the register alone (Gloire,
    /// 23 December 2026: every transliteration in Literata italic).
    #[test]
    fn an_ont_unit_title_is_known_by_what_is_shown() {
        // French titles: « Tite 2 » is the bridge, upright.
        assert!(!ON.unit_title_is_ont("El Titos 2", "El Titos", Some("Titos"), "Tite"));
        // ONT titles, short name included: a transliteration.
        assert!(OFF.unit_title_is_ont("El Titos 2", "El Titos", Some("Titos"), "Tite"));
        // The edition keeps the ONT title.
        assert!(EDITION.unit_title_is_ont("El Titos 2", "El Titos", Some("Titos"), "Tite"));
        // An introduction keeps its recorded ONT title even under French titles.
        assert!(ON.unit_title_is_ont(
            "CHAZON AVRAHAM",
            "Chazon Avraham",
            None,
            "Apocalypse d'Abraham"
        ));
        // A book without bridge stays ONT.
        assert!(ON.unit_title_is_ont("Chanokh 3", "Chanokh", None, ""));
    }

    #[test]
    fn a_bridge_that_only_adds_its_article_is_not_repeated() {
        assert_eq!(ON.title("Torah", "la Torah"), "La Torah");
        assert_eq!(ON.subtitle("Torah", "la Torah", None), None);
        assert_eq!(
            OFF.subtitle("Torah", "la Torah", Some("l'instruction"))
                .as_deref(),
            Some("l'instruction")
        );
        // A bridge that says something else keeps its place.
        assert_eq!(
            ON.subtitle("Torah", "la Loi", None).as_deref(),
            Some("Torah")
        );
    }

    /// `BookNamingTests`, case by case.
    #[test]
    fn the_short_name_is_the_default_and_the_title_its_fallback() {
        let standard = BookNaming::default();
        assert_eq!(standard.name("El Titos", Some("Titos")), "Titos");
        assert_eq!(standard.name("Bereshit", None), "Bereshit");
        assert_eq!(standard.name("El Titos", Some("")), "El Titos");
        let full = BookNaming {
            full: true,
            ..standard
        };
        assert_eq!(full.name("El Titos", Some("Titos")), "El Titos");
    }

    #[test]
    fn digits_move_the_final_hebrew_number_first() {
        let digits = BookNaming {
            full: false,
            numbering: BookNumbering::Digits,
        };
        assert_eq!(digits.name("Qorintiyim Alef", None), "1 Qorintiyim");
        assert_eq!(
            digits.name("Igeret Yohanan Gimel", Some("Yohanan Gimel")),
            "3 Yohanan"
        );
        assert_eq!(digits.name("Shemuel alef", None), "1 Shemuel");
        // Digits apply to full names too.
        let full = BookNaming {
            full: true,
            ..digits
        };
        assert_eq!(
            full.name("Igeret Yohanan Alef", Some("Yohanan Alef")),
            "1 Igeret Yohanan"
        );
    }

    #[test]
    fn a_name_without_a_final_number_is_left_alone() {
        let digits = BookNaming {
            full: false,
            numbering: BookNumbering::Digits,
        };
        assert_eq!(digits.name("Bereshit", None), "Bereshit");
        assert_eq!(digits.name("Alef", None), "Alef");
        assert_eq!(digits.name("Divrei He", None), "Divrei He");
        assert_eq!(digits.name("Divrei Hayamim", None), "Divrei Hayamim");
        assert_eq!(digits.name("Shir Hashirim", None), "Shir Hashirim");
    }

    #[test]
    fn french_on_puts_the_bridge_in_title() {
        assert_eq!(ON.title("Bereshit", "Genèse"), "Genèse");
        assert_eq!(
            ON.subtitle("Bereshit", "Genèse", None).as_deref(),
            Some("Bereshit")
        );
        assert!(ON.french_is_title("Genèse"));
    }

    #[test]
    fn french_off_changes_nothing() {
        assert_eq!(OFF.title("Machazeh", "Apocalypse"), "Machazeh");
        assert_eq!(
            OFF.subtitle("Machazeh", "Apocalypse", Some("le machazeh"))
                .as_deref(),
            Some("le machazeh")
        );
        assert!(!OFF.french_is_title("Apocalypse"));
    }

    #[test]
    fn without_bridge_the_ont_name_stays() {
        assert_eq!(ON.title("Chazon Ezra", " "), "Chazon Ezra");
        assert!(!ON.french_is_title(""));
    }

    /// Le pendant de la vitrine de l'app : le titre reste le nom ONT, et la
    /// ligne de dessous suit le réglage comme avant.
    #[test]
    fn the_edition_keeps_the_ont_name_in_title() {
        assert_eq!(EDITION.title("Bereshit", "Genèse"), "Bereshit");
        assert!(!EDITION.french_is_title("Genèse"));
        assert_eq!(
            EDITION.subtitle("Bereshit", "Genèse", None).as_deref(),
            Some("Genèse")
        );
    }

    #[test]
    fn a_section_bridge_takes_a_capital_initial_and_only_it() {
        assert_eq!(
            ON.title("Kenesset", "l'Ancienne Alliance"),
            "L'Ancienne Alliance"
        );
        assert_eq!(
            ON.title("Nistarot", "les Écrits apocalyptiques"),
            "Les Écrits apocalyptiques"
        );
        assert_eq!(
            ON.subtitle("Kenesset", "l'Ancienne Alliance", Some("le Rassemblement"))
                .as_deref(),
            Some("Kenesset")
        );
        assert_eq!(
            OFF.subtitle("Kenesset", "l'Ancienne Alliance", Some("le Rassemblement"))
                .as_deref(),
            Some("le Rassemblement")
        );
    }

    /// « Torah reste Torah » — et *Amos*, *Ruth*, *Esther*, *Daniel*, dont le
    /// pont redit déjà le nom dans le corpus d'aujourd'hui.
    #[test]
    fn a_bridge_that_repeats_the_name_is_not_repeated() {
        assert_eq!(ON.title("Torah", "Torah"), "Torah");
        assert_eq!(ON.subtitle("Torah", "Torah", Some("la Fondation")), None);
        assert_eq!(
            OFF.subtitle("Torah", "Torah", Some("la Fondation"))
                .as_deref(),
            Some("la Fondation")
        );
        assert_eq!(
            EDITION.subtitle("Torah", "Torah", Some("la Fondation")),
            None
        );

        assert_eq!(ON.subtitle("Amos", "Amos", None), None);
        assert!(
            ON.french_is_title("Amos"),
            "lu brut, comme l'app : Amos passe en romain avec les autres titres"
        );
    }

    #[test]
    fn a_name_is_the_same_whatever_its_case_or_apostrophe() {
        assert!(same_name("Écrits", "écrits"));
        assert!(same_name(
            "l\u{2019}Ancienne  Alliance",
            "l'ancienne alliance"
        ));
        assert!(!same_name("Torah", "la Loi"));
    }

    #[test]
    fn a_recorded_unit_title_follows_the_register_of_the_day() {
        assert_eq!(
            ON.unit_title("Bereshit 3", "Bereshit", None, "Genèse"),
            "Genèse 3"
        );
        assert_eq!(
            OFF.unit_title("Bereshit 3", "Bereshit", None, "Genèse"),
            "Bereshit 3"
        );
        assert_eq!(
            EDITION.unit_title("Bereshit 3", "Bereshit", None, "Genèse"),
            "Bereshit 3"
        );
    }

    fn in_language(code: &str) -> Register {
        Register {
            bridge_language: BridgeLanguage::from_code(code),
            ..ON
        }
    }

    /// Les cas de `BridgeLanguageTests`, sur la table réelle de l'app.
    #[test]
    fn the_bridge_follows_its_language_and_the_gloss_never_does() {
        assert_eq!(in_language("en").title("Bereshit", "Genèse"), "Genesis");
        assert_eq!(in_language("de").title("Torah", "la Loi"), "Das Gesetz");
        assert_eq!(in_language("ja").title("Torah", "la Loi"), "律法");
        // Éteint, la glose — jamais traduite, quelle que soit la langue du pont.
        let off = Register {
            received_french: false,
            ..in_language("en")
        };
        assert_eq!(
            off.subtitle("Machazeh", "Apocalypse", Some("le machazeh"))
                .as_deref(),
            Some("le machazeh")
        );
        // Le nom ONT dessous ne se traduit pas non plus.
        assert_eq!(
            in_language("en")
                .subtitle("Bereshit", "Genèse", None)
                .as_deref(),
            Some("Bereshit")
        );
    }

    /// La règle 3 se juge sur le pont français, avant toute traduction.
    #[test]
    fn a_repeated_bridge_stays_absent_in_every_language() {
        assert_eq!(in_language("ja").subtitle("Amos", "Amos", None), None);
        assert_eq!(in_language("ja").title("Amos", "Amos"), "アモス書");
    }

    /// Un pont que la table ne porte pas garde son français plutôt que de
    /// disparaître.
    #[test]
    fn an_untranslated_bridge_keeps_its_french() {
        assert_eq!(
            in_language("en").title("Nistarot", "les Écrits apocalyptiques"),
            "Les Écrits apocalyptiques"
        );
    }

    #[test]
    fn the_unit_word_is_a_bridge() {
        assert_eq!(ON.unit_word(7), "Chapitre 7");
        assert_eq!(in_language("en").unit_word(7), "Chapter 7");
        assert_eq!(in_language("ja").unit_word(7), "第7章");
        assert_eq!(in_language("de").units_word(), "Kapitel");
        assert_eq!(ON.units_word(), "Chapitres");
    }

    #[test]
    fn every_language_has_its_code_and_back() {
        for language in BridgeLanguage::ALL {
            assert_eq!(BridgeLanguage::from_code(language.code()), Some(language));
        }
    }

    /// Ce qui n'a pas la forme « livre rang » garde le titre retenu : une
    /// introduction n'a pas de rang à traduire.
    #[test]
    fn a_unit_title_without_a_rank_is_kept() {
        for recorded in [
            "Chanokh, introduction",
            "Bereshit 0",
            "Bereshit",
            "Shemot 2",
        ] {
            assert_eq!(
                ON.unit_title(recorded, "Bereshit", None, "Genèse"),
                recorded
            );
        }
    }
}
