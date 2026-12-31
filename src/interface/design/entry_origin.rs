//! Where an entry comes from: the phrase that names its language, and the word
//! in its own script.

use leptos::prelude::*;

use crate::domain::corpus::LexiconEntry;
use crate::domain::lexicon::{GreekForm, SourceLanguage, WordNature};
use crate::interface::lang::t;

/// « Verbe grec », « Nom en araméen et en grec » — `FicheLanguageLabel`.
///
/// Whole phrases, one per case, never « Mot » and « hébreu » put together: the
/// agreement and the order change with the language of the interface. And
/// words, never a colour alone.
///
/// `None` when the entry shows no original form: better to say nothing than
/// « Mot hébreu » under a Latin word.
pub fn origin_label(entry: &LexiconEntry) -> Option<&'static str> {
    if entry.divine {
        Some(divine_label(entry.languages.first().copied()))
    } else if entry.is_name {
        name_label(&entry.languages)
    } else {
        entry
            .languages
            .first()
            .map(|&language| word_label(entry.nature, language))
    }
}

fn word_label(nature: WordNature, language: SourceLanguage) -> &'static str {
    use SourceLanguage::{Aramaic, Greek, Hebrew, Slavonic};
    use WordNature::{Verb, Word, WordAndVerb};
    match (nature, language) {
        (Word, Hebrew) => t("Mot hébreu"),
        (Verb, Hebrew) => t("Verbe hébreu"),
        (WordAndVerb, Hebrew) => t("Mot et verbe hébreu"),
        (Word, Aramaic) => t("Mot araméen"),
        (Verb, Aramaic) => t("Verbe araméen"),
        (WordAndVerb, Aramaic) => t("Mot et verbe araméen"),
        (Word, Greek) => t("Mot grec"),
        (Verb, Greek) => t("Verbe grec"),
        (WordAndVerb, Greek) => t("Mot et verbe grec"),
        // No Slavonic verb: only names reach us through it.
        (_, Slavonic) => t("Mot slavon"),
    }
}

/// A name of YHWH says so, with its language when the entry shows a form.
fn divine_label(language: Option<SourceLanguage>) -> &'static str {
    match language {
        None => t("Nom de YHWH"),
        Some(SourceLanguage::Hebrew) => t("Nom de YHWH en hébreu"),
        Some(SourceLanguage::Aramaic) => t("Nom de YHWH en araméen"),
        Some(SourceLanguage::Greek) => t("Nom de YHWH en grec"),
        Some(SourceLanguage::Slavonic) => t("Nom de YHWH en slavon"),
    }
}

fn name_label(languages: &[SourceLanguage]) -> Option<&'static str> {
    use SourceLanguage::{Aramaic, Greek, Hebrew, Slavonic};
    let label = match languages {
        [] => return None,
        [Hebrew, Greek] => t("Nom en hébreu et en grec"),
        [Aramaic, Greek] => t("Nom en araméen et en grec"),
        [Aramaic] => t("Nom en araméen"),
        [Greek] => t("Nom en grec"),
        [Slavonic] => t("Nom en slavon"),
        _ => t("Nom en hébreu"),
    };
    Some(label)
}

/// The word in its script: the Hebrew, and the Greek under it when the text
/// writes both.
///
/// A Greek word shows its lemma alone; a name shows each of its Greek names.
/// The Strong number follows the form it numbers.
#[component]
pub fn OriginalScript(entry: LexiconEntry) -> impl IntoView {
    let LexiconEntry {
        hebrew,
        mut greek,
        slavonic,
        is_name,
        languages,
        ..
    } = entry;
    if !is_name {
        greek.truncate(1);
    }
    let language = languages.first().copied().unwrap_or_default();
    let alone = hebrew.is_empty() && greek.is_empty();
    let alone_greek = hebrew.is_empty();

    view! {
        {(!hebrew.is_empty())
            .then(|| {
                view! {
                    // Un `span` en ligne, et non un bloc en `dir="rtl"` :
                    // celui-ci alignerait le mot à droite de l'écran, détaché
                    // du titre qu'il double.
                    <p class="mb-2">
                        <span
                            dir="rtl"
                            lang=language.html_lang()
                            class="font-hebrew text-3xl text-ink-strong"
                        >
                            {hebrew}
                        </span>
                    </p>
                }
            })}
        {(!greek.is_empty())
            .then(|| {
                view! {
                    <p class="mb-2 flex flex-wrap items-baseline gap-x-4 gap-y-1">
                        {greek
                            .into_iter()
                            .map(|GreekForm { form, strong }| {
                                view! {
                                    <span>
                                        <span
                                            lang="grc"
                                            class="font-names text-ink-strong"
                                            class=("text-3xl", alone_greek)
                                            class=("text-xl", !alone_greek)
                                        >
                                            {form}
                                        </span>
                                        {strong
                                            .map(|strong| {
                                                view! {
                                                    <span class="tabular-figures ms-2 text-sm text-ink-soft">
                                                        {strong}
                                                    </span>
                                                }
                                            })}
                                    </span>
                                }
                            })
                            .collect_view()}
                    </p>
                }
            })}
    {
        (!slavonic.is_empty()).then(|| {
            view! {
                <p class="mb-2 flex flex-wrap items-baseline gap-x-4 gap-y-1">
                    {slavonic
                        .into_iter()
                        .map(|form| {
                            view! {
                                <span
                                    lang="cu"
                                    class="font-slavonic text-ink-strong"
                                    class=("text-3xl", alone)
                                    class=("text-xl", !alone)
                                >
                                    {form}
                                </span>
                            }
                        })
                        .collect_view()}
                </p>
            }
        })
    }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_says_the_languages_the_text_writes_it_in() {
        use SourceLanguage::{Aramaic, Greek, Hebrew};
        let owner = Owner::new();
        owner.set();
        assert_eq!(
            name_label(&[Aramaic, Greek]),
            Some("Nom en araméen et en grec")
        );
        assert_eq!(name_label(&[Greek]), Some("Nom en grec"));
        assert_eq!(name_label(&[Hebrew]), Some("Nom en hébreu"));
        assert_eq!(
            name_label(&[SourceLanguage::Slavonic]),
            Some("Nom en slavon")
        );
        assert_eq!(name_label(&[]), None);
        assert_eq!(word_label(WordNature::Verb, Greek), "Verbe grec");
        assert_eq!(divine_label(Some(Hebrew)), "Nom de YHWH en hébreu");
        assert_eq!(divine_label(None), "Nom de YHWH");
    }
}
