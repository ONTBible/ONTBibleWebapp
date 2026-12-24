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
                {
                    let text =
                        without_continuations(&std::fs::read_to_string(&path).unwrap_or_default());
                    let mut rest = text.as_str();
                    while let Some(found) = ["t(\"", "t_key(\""]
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
                        let mut literal = String::new();
                        let mut chars = rest.chars();
                        while let Some(c) = chars.next() {
                            match c {
                                '\\' => literal.extend(chars.next()),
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
