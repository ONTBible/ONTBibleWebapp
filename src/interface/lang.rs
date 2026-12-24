//! The language of the page being drawn — read from the address, once.
//!
//! Same shape as `tree.rs`: the router's location is read in one place and
//! handed down as a context, so a component that needs the language does not
//! depend on the router itself.

use std::borrow::Cow;

use leptos::prelude::*;
use leptos_router::{ParamSegment, PartialPathMatch, PathSegment, PossibleRouteMatch};

use crate::domain::lang::{localize, Lang};

/// The first segment of every page route: one of the seven language prefixes,
/// and nothing else.
///
/// A plain `ParamSegment` would accept `/xx/why` and leave each page to refuse
/// it. This one does not match an unknown prefix at all, so the router falls
/// through to `NotFound` — the 404 is decided where the route is.
///
/// Leptos matches routes **in the order they are declared** (`tuples.rs`,
/// `match_nested`): `/admin`, declared first, is never mistaken for a
/// language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LangSegment;

impl PossibleRouteMatch for LangSegment {
    fn optional(&self) -> bool {
        false
    }

    fn test<'a>(&self, path: &'a str) -> Option<PartialPathMatch<'a>> {
        let segment = path.strip_prefix('/').unwrap_or(path);
        let segment = &segment[..segment.find('/').unwrap_or(segment.len())];
        Lang::from_prefix(segment)?;
        ParamSegment("lang").test(path)
    }

    fn generate_path(&self, path: &mut Vec<PathSegment>) {
        path.push(PathSegment::Param(Cow::Borrowed("lang")));
    }
}

#[derive(Clone, Copy)]
struct CurrentLang(Signal<Lang>);

/// Puts the language of the address in the context. Called once, in `App`,
/// inside the router.
pub fn provide_lang() {
    let path = leptos_router::hooks::use_location().pathname;
    let current =
        Signal::derive(move || path.with(|path| Lang::from_path(path).unwrap_or_default()));
    provide_context(CurrentLang(current));
}

/// The language, as a signal — for what must follow a navigation.
pub fn lang() -> Signal<Lang> {
    match use_context::<CurrentLang>() {
        Some(CurrentLang(current)) => current,
        None => Signal::derive(Lang::default),
    }
}

/// The language now, without subscribing.
pub fn current_lang() -> Lang {
    match use_context::<CurrentLang>() {
        Some(CurrentLang(current)) => current.get_untracked(),
        None => Lang::default(),
    }
}

/// An `href` in the language of the page.
///
/// The domain's paths are written under `/fr` (`domain::lang`); every link the
/// interface draws goes through here, so a reader on `/en/…` stays on `/en/…`.
/// Anchors and external addresses come back untouched.
pub fn href(path: &str) -> String {
    localize(path, current_lang())
}

/// A word between the quotation marks of the page's language — « âme »,
/// “soul”, „Seele“, 「魂」.
pub fn quoted(text: &str) -> String {
    match current_lang() {
        Lang::French => format!("«\u{202F}{text}\u{202F}»"),
        Lang::Spanish => format!("«{text}»"),
        Lang::German => format!("„{text}“"),
        Lang::Japanese => format!("「{text}」"),
        Lang::English | Lang::Chinese | Lang::Hebrew => format!("“{text}”"),
    }
}

/// A sentence of the interface, in the language of the page.
///
/// The key is the French sentence, as in the app's catalogue: the code keeps
/// readable text, and a sentence missing from the catalogue shows in French
/// instead of disappearing. `scripts/porter-les-chaines.py` writes the table
/// from the app's `Localizable.xcstrings` and `i18n/interface.json`.
pub fn t(french: &'static str) -> &'static str {
    translate(french, current_lang())
}

pub use crate::domain::lang::t_key;

/// **A sentence cut around inline elements** — a link, an italic word. The key
/// writes `{0}`, `{1}`… where they stand, and the pieces between come back in
/// order: `Vous lisiez {0}. Reprendre ?` gives `["Vous lisiez ", ". Reprendre ?"]`.
/// Each language may move its text around the markers, never the markers
/// themselves — the catalogue's test holds that order.
pub fn t_parts(french: &'static str) -> Vec<&'static str> {
    split_at_markers(t(french))
}

/// The pieces of a sentence between its `{N}` markers.
pub fn split_at_markers(sentence: &'static str) -> Vec<&'static str> {
    let mut pieces = Vec::new();
    let mut rest = sentence;
    while let Some(start) = rest.find('{') {
        let Some(length) = rest[start..].find('}') else {
            break;
        };
        pieces.push(&rest[..start]);
        rest = &rest[start + length + 1..];
    }
    pieces.push(rest);
    pieces
}

/// A count, in the language of the page: written out in French, as the
/// edition has always set it (« soixante-sept »), in digits everywhere else —
/// `domain::numbers` only knows French words.
pub fn count(n: u32, capitalized: bool) -> String {
    match current_lang() {
        Lang::French if capitalized => crate::domain::numbers::in_words_capitalized(n),
        Lang::French => crate::domain::numbers::in_words(n),
        _ => n.to_string(),
    }
}

/// A sentence with values: each `{N}` becomes `values[N]`. By index and not by
/// position, because a language may reorder them — Japanese counts « {1}書の
/// うち{0}書 », the whole before the part.
pub fn t_with(french: &'static str, values: &[String]) -> String {
    let mut out = t(french).to_string();
    for (index, value) in values.iter().enumerate() {
        out = out.replace(&format!("{{{index}}}"), value);
    }
    out
}

/// The same lookup, for a language known without a context.
pub fn translate(french: &'static str, lang: Lang) -> &'static str {
    let Some(column) = Lang::ALL
        .iter()
        .position(|candidate| *candidate == lang)
        .and_then(|index| index.checked_sub(1))
    else {
        return french;
    };
    match crate::interface::catalogue::ENTRIES.binary_search_by(|(key, _)| key.cmp(&french)) {
        Ok(index) => crate::interface::catalogue::ENTRIES[index].1[column],
        Err(_) => french,
    }
}

#[cfg(test)]
mod catalogue_tests {
    use super::translate;
    use crate::domain::lang::Lang;
    use crate::interface::catalogue::ENTRIES;

    /// The lookup is a binary search: an unsorted table answers « absent » for
    /// sentences it holds, and the page silently falls back to French.
    #[test]
    fn the_table_is_sorted_and_unique() {
        for pair in ENTRIES.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "{:?} avant {:?}",
                pair[0].0,
                pair[1].0
            );
        }
    }

    #[test]
    fn french_is_the_key_itself() {
        assert_eq!(
            translate("une phrase hors catalogue", Lang::Japanese),
            "une phrase hors catalogue"
        );
        if let Some((key, _)) = ENTRIES.first() {
            assert_eq!(translate(key, Lang::French), *key);
        }
    }

    #[test]
    fn every_column_is_its_language() {
        for (key, row) in ENTRIES {
            for (index, lang) in Lang::ALL.iter().skip(1).enumerate() {
                assert_eq!(translate(key, *lang), row[index]);
                assert!(
                    !row[index].is_empty(),
                    "« {key} » vide en {}",
                    lang.prefix()
                );
            }
        }
    }

    /// A translation keeps its markers: a missing `{N}` loses a value, an extra
    /// one shows its braces. `t_with` replaces them by index, so their order may
    /// change; `t_parts` cuts by position, and its sentences keep the order.
    #[test]
    fn every_translation_keeps_its_markers() {
        let markers = |sentence: &str| -> Vec<String> {
            sentence
                .match_indices('{')
                .filter_map(|(at, _)| {
                    sentence[at..]
                        .find('}')
                        .map(|end| sentence[at..at + end + 1].to_string())
                })
                .collect()
        };
        for (key, row) in ENTRIES {
            let mut expected = markers(key);
            expected.sort();
            for translation in row {
                let mut found = markers(translation);
                found.sort();
                assert_eq!(expected, found, "« {key} » → « {translation} »");
                let mut links = crate::domain::rich_text::link_targets(key);
                let mut kept = crate::domain::rich_text::link_targets(translation);
                links.sort_unstable();
                kept.sort_unstable();
                assert_eq!(
                    links, kept,
                    "a translation keeps every link: « {key} » → « {translation} »"
                );
            }
        }
    }

    /// **Every `t("…")` of the site has its entry.** Without this, a sentence
    /// added to a page stays French under `/ja/` and nothing says so — the
    /// generator must be run again.
    #[test]
    fn every_cited_sentence_is_in_the_catalogue() {
        let cited = cited_sentences();
        let missing: Vec<String> = cited
            .into_iter()
            .filter(|cited| {
                ENTRIES
                    .binary_search_by(|(key, _)| key.cmp(&cited.as_str()))
                    .is_err()
            })
            .collect();
        assert!(
            missing.is_empty(),
            "relancer scripts/porter-les-chaines.py : {missing:?}"
        );
    }

    /// A Rust line continuation — a backslash, the newline, the next line's
    /// indentation — is not part of the string it continues.
    fn without_continuations(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\\' && chars.peek() == Some(&'\n') {
                while chars.peek().is_some_and(|next| next.is_whitespace()) {
                    chars.next();
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    /// The literals passed to `t(…)` in `src/`, found without a regex crate.
    fn cited_sentences() -> Vec<String> {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|ext| ext == "rs")
                    && !path.ends_with("catalogue.rs")
                    // This file names the functions it looks for.
                    && !path.ends_with("interface/lang.rs")
                {
                    let text =
                        without_continuations(&std::fs::read_to_string(&path).unwrap_or_default());
                    // A file's tests speak about the functions, they do not
                    // call them for the reader.
                    let shown = ["#[cfg(test)]", "#[cfg(all(test"]
                        .iter()
                        .filter_map(|marker| text.find(marker))
                        .min()
                        .map_or(text.as_str(), |start| &text[..start]);
                    let mut rest = shown;
                    while let Some(found) = ["t(", "t_key(", "t_parts(", "t_with("]
                        .iter()
                        .filter_map(|needle| rest.find(needle).map(|at| (at, needle.len())))
                        .min()
                    {
                        let (at, length) = found;
                        let before = rest[..at].chars().next_back();
                        rest = &rest[at + length..];
                        if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                            continue;
                        }
                        // `cargo fmt` may put the literal on the next line.
                        let Some(opened) = rest.trim_start().strip_prefix('"') else {
                            continue;
                        };
                        let mut literal = String::new();
                        let mut chars = opened.chars();
                        while let Some(c) = chars.next() {
                            match c {
                                '\\' => match chars.next() {
                                    Some('n') => literal.push('\n'),
                                    other => literal.extend(other),
                                },
                                '"' => break,
                                c => literal.push(c),
                            }
                        }
                        // The documentation writes `t("…")`: an ellipsis is not a sentence.
                        if literal != "…" {
                            out.push(literal);
                        }
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut out,
        );
        out
    }
}
