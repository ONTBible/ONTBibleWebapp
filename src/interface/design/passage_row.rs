//! One passage of the corpus in a list — its book, its address, its excerpt,
//! the word found. Search results and an entry's passages share it: the app's
//! `ONTPassageRow` (ONTBibleApp#1333).

use leptos::prelude::*;

use crate::api::SearchHitDto;
use crate::domain::register::match_range;
use crate::interface::design::verse::composer;
use crate::interface::lang::t;

/// The address inside a book already named: « 4 : 25 », « 4 », or the
/// introduction, whose identifier (`0-intro`) is never shown.
fn within_book(book_id: &str, unit_id: &str, verse: u32) -> String {
    let unit = unit_id
        .strip_prefix(book_id)
        .and_then(|rest| rest.strip_prefix('-'))
        .unwrap_or(unit_id);
    let name = if unit == "0-intro" {
        t("Introduction")
    } else {
        unit
    };
    if verse == 0 {
        name.to_string()
    } else {
        // A no-break space: the colon never starts a line.
        format!("{name}\u{a0}: {verse}")
    }
}

/// One line per verse and per level: a word twice in a verse gave two rows
/// opening the same place. An introduction has no verse, so its passages stay
/// apart.
pub fn one_per_verse(passages: Vec<SearchHitDto>) -> Vec<SearchHitDto> {
    let mut seen = std::collections::HashSet::new();
    passages
        .into_iter()
        .filter(|p| {
            let place = if p.verse == 0 {
                p.excerpt.clone()
            } else {
                p.verse.to_string()
            };
            seen.insert((p.unit_id.clone(), p.in_gloss, place))
        })
        .collect()
}

#[component]
pub fn PassageRow(hit: SearchHitDto) -> impl IntoView {
    let register = crate::interface::design::register();
    let tree = crate::interface::tree::current_tree();
    // **The anchor as well as the parameter.** `?v=` names the verse for the
    // page, which sets it apart; `#v` brings it into view.
    let path = match hit.verse {
        0 => crate::domain::paths::unit(tree, &hit.book_id, &hit.unit_id),
        number => format!(
            "{}#v{number}",
            crate::domain::paths::unit_path_with_verses(
                tree,
                &hit.book_id,
                &hit.unit_id,
                &number.to_string(),
            ),
        ),
    };
    let address = within_book(&hit.book_id, &hit.unit_id, hit.verse);

    let excerpt = composer(&hit.excerpt);
    let excerpt = match match_range(&excerpt, &hit.matched) {
        Some(range) => view! {
            {excerpt[..range.start].to_string()}
            <mark class="passage-match">{excerpt[range.clone()].to_string()}</mark>
            {excerpt[range.end..].to_string()}
        }
        .into_any(),
        None => excerpt.into_any(),
    };

    let book = StoredValue::new((
        hit.book_title,
        hit.book_short,
        hit.french_book,
        hit.book_gloss,
    ));
    let title = move || {
        book.with_value(|(ont, short, french, _)| {
            register.get().book_title(ont, short.as_deref(), french)
        })
    };
    let second_name = move || {
        book.with_value(|(ont, short, french, gloss)| {
            register
                .get()
                .book_subtitle(ont, short.as_deref(), french, gloss.as_deref())
        })
    };
    let ont_title =
        move || book.with_value(|(_, _, french, _)| !register.get().french_is_title(french));

    view! {
        <li class="border-b border-hairline/40 last:border-0">
            <a href=crate::interface::lang::href(&path) class="block py-4 no-underline">
                <span class="mb-1.5 flex flex-wrap items-baseline gap-x-2 text-sm">
                    <span class="font-semibold text-ink-strong" class=("hebrew-latin", ont_title)>
                        {title}
                    </span>
                    {move || {
                        second_name().map(|name| view! { <span class="text-ink-soft">{name}</span> })
                    }}
                    <span class="tabular-figures text-accent">{address}</span>
                    {hit
                        .in_gloss
                        .then(|| {
                            view! {
                                <span class="rounded-full border border-hairline px-2 text-ink-soft">
                                    {t("glose")}
                                </span>
                            }
                        })}
                </span>
                <span class="line-clamp-3 text-[0.92em] leading-relaxed text-ink-soft">
                    {excerpt}
                </span>
            </a>
        </li>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passage(unit: &str, verse: u32, in_gloss: bool, excerpt: &str) -> SearchHitDto {
        SearchHitDto {
            book_id: "bereshit".into(),
            book_title: "Bereshit".into(),
            book_short: None,
            french_book: "Genèse".into(),
            book_gloss: None,
            unit_id: unit.into(),
            unit_title: "Bereshit 4".into(),
            verse,
            excerpt: excerpt.into(),
            in_gloss,
            matched: String::new(),
        }
    }

    #[test]
    fn an_address_never_shows_an_identifier() {
        assert_eq!(within_book("bereshit", "bereshit-4", 25), "4\u{a0}: 25");
        assert_eq!(
            within_book("igeret-al-ha-adam", "igeret-al-ha-adam-17", 45),
            "17\u{a0}: 45"
        );
        assert_eq!(
            within_book("bereshit", "bereshit-0-intro", 0),
            "Introduction"
        );
    }

    #[test]
    fn a_verse_appears_once_per_level() {
        let kept = one_per_verse(vec![
            passage("bereshit-4", 1, false, "a"),
            passage("bereshit-4", 1, false, "b"),
            passage("bereshit-4", 1, true, "c"),
            passage("bereshit-0-intro", 0, false, "d"),
            passage("bereshit-0-intro", 0, false, "e"),
        ]);
        let excerpts: Vec<_> = kept.iter().map(|p| p.excerpt.as_str()).collect();
        assert_eq!(excerpts, ["a", "c", "d", "e"]);
    }
}
