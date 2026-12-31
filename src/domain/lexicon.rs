//! What a lexicon entry is, and how a reader narrows the list.
//!
//! The rules are the app's (`LexiconCatalog`, ONTBibleApp#1063 and #1064): the
//! three clients must show the same words under the same filter. They hold
//! without a corpus, so they are tested without one.

use serde::{Deserialize, Serialize};

/// The language in which **the text writes** a word — not where the word comes
/// from. *Parʿoh* is an Egyptian name the text writes in Hebrew.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SourceLanguage {
    #[default]
    Hebrew,
    Aramaic,
    Greek,
    /// Old Church Slavonic, the only witness of some names (ONTBibleApp#1215).
    Slavonic,
}

impl SourceLanguage {
    /// The pipeline writes an ISO 639 code, or nothing for Hebrew. A code this
    /// build does not know reads as Hebrew, so that the entry stays.
    pub fn from_code(code: Option<&str>) -> Self {
        match code {
            Some("arc") => Self::Aramaic,
            Some("grc") => Self::Greek,
            Some("cu") => Self::Slavonic,
            _ => Self::Hebrew,
        }
    }

    /// The `lang` attribute of a word written in it.
    pub fn html_lang(self) -> &'static str {
        match self {
            Self::Hebrew => "he",
            Self::Aramaic => "arc",
            Self::Greek => "grc",
            Self::Slavonic => "cu",
        }
    }
}

/// What a word is. A name has none: it is filed under « Shemot ».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WordNature {
    #[default]
    Word,
    Verb,
    WordAndVerb,
}

impl WordNature {
    /// Absent or unknown is a word, the pipeline's default.
    pub fn from_code(code: Option<&str>) -> Self {
        match code {
            Some("verbe") => Self::Verb,
            Some("mot et verbe") => Self::WordAndVerb,
            _ => Self::Word,
        }
    }

    pub fn is_verb(self) -> bool {
        self != Self::Word
    }

    pub fn is_word(self) -> bool {
        self != Self::Verb
    }
}

/// A Greek spelling and its Strong number — `Πέτρος`, `G4074`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GreekForm {
    pub form: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strong: Option<String>,
}

/// What kind of entry the list shows — `LexiconModel.Scope`, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Scope {
    #[default]
    All,
    Untranslatable,
    Fixed,
    Shemot,
    Verbs,
    Words,
}

impl Scope {
    pub const ALL: [Scope; 6] = [
        Self::All,
        Self::Untranslatable,
        Self::Fixed,
        Self::Shemot,
        Self::Verbs,
        Self::Words,
    ];

    /// How the address writes it — `?show=verbs`.
    pub fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Untranslatable => "untranslatable",
            Self::Fixed => "fixed",
            Self::Shemot => "shemot",
            Self::Verbs => "verbs",
            Self::Words => "words",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|scope| scope.key() == key)
            .unwrap_or_default()
    }
}

/// Which language the list keeps — combines with every [`Scope`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LanguageChoice {
    #[default]
    Any,
    Only(SourceLanguage),
}

impl LanguageChoice {
    pub const ALL: [LanguageChoice; 5] = [
        Self::Any,
        Self::Only(SourceLanguage::Hebrew),
        Self::Only(SourceLanguage::Aramaic),
        Self::Only(SourceLanguage::Greek),
        Self::Only(SourceLanguage::Slavonic),
    ];

    /// How the address writes it — `?language=greek`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::Only(SourceLanguage::Hebrew) => "hebrew",
            Self::Only(SourceLanguage::Aramaic) => "aramaic",
            Self::Only(SourceLanguage::Greek) => "greek",
            Self::Only(SourceLanguage::Slavonic) => "slavonic",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|choice| choice.key() == key)
            .unwrap_or_default()
    }

    /// A name written in Hebrew and in Greek answers to both.
    pub fn admits(self, languages: &[SourceLanguage]) -> bool {
        match self {
            Self::Any => true,
            Self::Only(language) => languages.contains(&language),
        }
    }
}

/// Where a slice of the list begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Start {
    Letter(char),
    Rank(usize),
}

impl Default for Start {
    fn default() -> Self {
        Self::Rank(0)
    }
}

/// What a reader asks of the list.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LexiconQuery {
    pub scope: Scope,
    pub language: LanguageChoice,
    pub search: String,
    pub start: Start,
}

impl LexiconQuery {
    /// The same list, wherever each one starts in it.
    pub fn same_list(&self, other: &Self) -> bool {
        self.scope == other.scope
            && self.language == other.language
            && self.search.trim() == other.search.trim()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_code_keeps_the_entry() {
        assert_eq!(SourceLanguage::from_code(None), SourceLanguage::Hebrew);
        assert_eq!(
            SourceLanguage::from_code(Some("syc")),
            SourceLanguage::Hebrew
        );
        assert_eq!(
            SourceLanguage::from_code(Some("grc")),
            SourceLanguage::Greek
        );
        assert_eq!(WordNature::from_code(Some("adverbe")), WordNature::Word);
    }

    #[test]
    fn a_word_that_is_also_a_verb_is_in_both_lists() {
        let qahal = WordNature::from_code(Some("mot et verbe"));
        assert!(qahal.is_verb() && qahal.is_word());
        let halakh = WordNature::from_code(Some("verbe"));
        assert!(halakh.is_verb() && !halakh.is_word());
    }

    #[test]
    fn a_name_in_two_languages_answers_to_each() {
        let kefa = [SourceLanguage::Aramaic, SourceLanguage::Greek];
        assert!(LanguageChoice::Any.admits(&kefa));
        assert!(LanguageChoice::Only(SourceLanguage::Greek).admits(&kefa));
        assert!(!LanguageChoice::Only(SourceLanguage::Hebrew).admits(&kefa));
    }

    #[test]
    fn every_filter_comes_back_from_its_address() {
        for scope in Scope::ALL {
            assert_eq!(Scope::from_key(scope.key()), scope);
        }
        for choice in LanguageChoice::ALL {
            assert_eq!(LanguageChoice::from_key(choice.key()), choice);
        }
        assert_eq!(Scope::from_key("nonsense"), Scope::All);
    }
}
