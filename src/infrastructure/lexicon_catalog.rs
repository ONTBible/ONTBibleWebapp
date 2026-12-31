//! The lexicon in the order the page shows it, and the slices it is read in.
//!
//! ## Why a slice
//!
//! The list went from 394 entries to nearly nine thousand the day the Greek
//! words came in. Drawn whole, the page would weigh about seven megabytes. The
//! server keeps the list, sorted once, and gives a screenful or two at a time.

use std::sync::OnceLock;

use crate::application::ports::LexiconSlice;
use crate::domain::corpus::LexiconSummary;
use crate::domain::lexicon::{LexiconQuery, Start};
use crate::domain::register::{fold, index_letter};

pub struct Catalog {
    entries: Vec<LexiconSummary>,
    /// The letter each entry is filed under, rank by rank.
    letters: Vec<char>,
    /// Folded on the first search: a page that only lists does not pay for it.
    searchable: OnceLock<Vec<String>>,
}

/// The place of an entry in the list: its letter, then its title as a reader
/// types it. By **title**, because the key of a Greek word is `grc-genos`.
///
/// Computed once per entry (`sort_by_cached_key`): folding inside each
/// comparison took the app 1.7 s for four thousand entries.
pub fn place(entry: &LexiconSummary) -> (char, String, String) {
    let folded = fold(&entry.title)
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ')
        .collect();
    (index_letter(&entry.title), folded, entry.lemma.clone())
}

impl Catalog {
    /// `entries` already in the order of [`place`].
    pub fn of_sorted(entries: Vec<LexiconSummary>) -> Self {
        Self {
            letters: entries.iter().map(|e| index_letter(&e.title)).collect(),
            entries,
            searchable: OnceLock::new(),
        }
    }

    pub fn entries(&self) -> &[LexiconSummary] {
        &self.entries
    }

    pub fn slice(&self, query: &LexiconQuery, length: usize) -> LexiconSlice {
        let needle = ont::search::fold_recherche(query.search.trim());
        let searchable = (!needle.is_empty()).then(|| self.searchable());

        let ranks: Vec<usize> = (0..self.entries.len())
            .filter(|&rank| {
                let entry = &self.entries[rank];
                entry.belongs(query.scope)
                    && query.language.admits(&entry.languages)
                    && searchable.is_none_or(|texts| texts[rank].contains(&needle))
            })
            .collect();

        let mut letters: Vec<char> = ranks.iter().map(|&rank| self.letters[rank]).collect();
        letters.dedup();

        let start = match query.start {
            Start::Rank(rank) => rank.min(ranks.len()),
            // A letter the filter has emptied leads to the one after it.
            Start::Letter(letter) => ranks
                .iter()
                .position(|&rank| self.letters[rank] >= letter)
                .unwrap_or(0),
        };
        LexiconSlice {
            letters,
            start,
            total: ranks.len(),
            entries: ranks[start..]
                .iter()
                .take(length)
                .map(|&rank| self.entries[rank].clone())
                .collect(),
        }
    }

    fn searchable(&self) -> &[String] {
        self.searchable
            .get_or_init(|| self.entries.iter().map(searchable).collect())
    }
}

/// Everything a reader may type to find an entry, folded like the query. The
/// line break never appears in a folded query, so a search does not run from
/// one field into the next.
fn searchable(entry: &LexiconSummary) -> String {
    [&entry.title, &entry.lemma, &entry.rendering, &entry.hebrew]
        .into_iter()
        .chain(&entry.forms)
        .chain(entry.greek.iter().map(|greek| &greek.form))
        .chain(&entry.slavonic)
        .filter(|field| !field.is_empty())
        .map(|field| ont::search::fold_recherche(field))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::lexicon::{GreekForm, LanguageChoice, Scope, SourceLanguage, WordNature};

    const ALL: usize = usize::MAX;
    const SLICE: usize = 120;

    fn word(lemma: &str, title: &str) -> LexiconSummary {
        LexiconSummary {
            occurrences: 0,
            lemma: lemma.into(),
            title: title.into(),
            hebrew: String::new(),
            rendering: String::new(),
            forms: Vec::new(),
            marked: false,
            fixed: false,
            divine: false,
            is_name: false,
            languages: vec![SourceLanguage::Hebrew],
            nature: WordNature::Word,
            greek: Vec::new(),
            slavonic: Vec::new(),
        }
    }

    fn greek(lemma: &str, title: &str, form: &str) -> LexiconSummary {
        LexiconSummary {
            languages: vec![SourceLanguage::Greek],
            greek: vec![GreekForm {
                form: form.into(),
                strong: None,
            }],
            slavonic: Vec::new(),
            ..word(lemma, title)
        }
    }

    fn catalog(mut entries: Vec<LexiconSummary>) -> Catalog {
        entries.sort_by_cached_key(place);
        Catalog::of_sorted(entries)
    }

    fn titles(slice: &LexiconSlice) -> Vec<&str> {
        slice.entries.iter().map(|e| e.title.as_str()).collect()
    }

    fn small() -> Catalog {
        let kefa = LexiconSummary {
            is_name: true,
            languages: vec![SourceLanguage::Aramaic, SourceLanguage::Greek],
            greek: vec![GreekForm {
                form: "Πέτρος".into(),
                strong: Some("G4074".into()),
            }],
            slavonic: Vec::new(),
            ..word("kefa", "Kefaʾ")
        };
        let halakh = LexiconSummary {
            nature: WordNature::Verb,
            ..word("halakh", "halakh")
        };
        catalog(vec![
            greek("grc-logos", "logos", "λόγος"),
            kefa,
            halakh,
            word("ʾadam", "ʾadam"),
            greek("grc-genos", "genos", "γένος"),
        ])
    }

    #[test]
    fn greek_words_stand_among_the_others_by_title() {
        let slice = small().slice(&LexiconQuery::default(), ALL);
        assert_eq!(
            titles(&slice),
            ["ʾadam", "genos", "halakh", "Kefaʾ", "logos"]
        );
        assert_eq!(slice.letters, ['A', 'G', 'H', 'K', 'L']);
    }

    #[test]
    fn filters_combine() {
        let catalog = small();
        let of = |scope, language| {
            titles(&catalog.slice(
                &LexiconQuery {
                    scope,
                    language,
                    ..Default::default()
                },
                ALL,
            ))
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
        };
        let greek = LanguageChoice::Only(SourceLanguage::Greek);
        assert_eq!(of(Scope::All, greek), ["genos", "Kefaʾ", "logos"]);
        assert_eq!(of(Scope::Words, greek), ["genos", "logos"]);
        assert_eq!(of(Scope::Shemot, greek), ["Kefaʾ"]);
        assert_eq!(of(Scope::Verbs, LanguageChoice::Any), ["halakh"]);
    }

    /// Accents, the final sigma and capitals do not matter, and the Greek name
    /// of a bearer finds the bearer.
    #[test]
    fn greek_is_found_as_it_is_typed() {
        let catalog = small();
        let find = |search: &str| {
            titles(&catalog.slice(
                &LexiconQuery {
                    search: search.into(),
                    ..Default::default()
                },
                ALL,
            ))
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
        };
        assert_eq!(find("πετρος"), ["Kefaʾ"]);
        assert_eq!(find("λογος"), ["logos"]);
        assert_eq!(find("ΛΟΓΟΣ"), ["logos"]);
        assert_eq!(find("grc-genos"), ["genos"]);
        assert_eq!(find("  "), ["ʾadam", "genos", "halakh", "Kefaʾ", "logos"]);
        assert!(find("zzz").is_empty());
    }

    #[test]
    fn slices_follow_each_other_without_a_gap() {
        let count = SLICE + 30;
        let catalog = catalog((0..count).map(|n| word(&format!("a{n:04}"), "a")).collect());
        let at = |start| {
            catalog.slice(
                &LexiconQuery {
                    start,
                    ..Default::default()
                },
                SLICE,
            )
        };
        let first = at(Start::Rank(0));
        let second = at(Start::Rank(first.entries.len()));
        assert_eq!((first.entries.len(), second.entries.len()), (SLICE, 30));
        assert_eq!(second.start, SLICE);
        assert_eq!(second.entries[0].lemma, format!("a{SLICE:04}"));
        assert!(at(Start::Rank(count + 5)).entries.is_empty());
    }

    #[test]
    fn a_letter_leads_to_its_first_entry_or_to_the_next_letter() {
        let catalog = small();
        let first = |letter| {
            catalog
                .slice(
                    &LexiconQuery {
                        start: Start::Letter(letter),
                        ..Default::default()
                    },
                    1,
                )
                .entries[0]
                .title
                .clone()
        };
        assert_eq!(first('H'), "halakh");
        assert_eq!(first('I'), "Kefaʾ");
    }
}
