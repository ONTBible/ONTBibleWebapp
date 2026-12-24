//! A sentence of prose with its inline marks, written once per language.
//!
//! The legal pages and the essays carry links, bold words and code inside
//! their sentences. Splitting a sentence around each of them would hand a
//! translator fragments whose order is fixed by French. Instead the catalogue
//! holds the whole sentence with three marks, and each language places them
//! where its own grammar wants:
//!
//! ```text
//! **bold**   *emphasis*   `code`   [text](address)
//! {{word|lemma}}   an untranslatable, in gold, linked to its entry
//! {{word}}         an untranslatable with no entry
//! ==name==         a Hebrew proper name — the vault's own mark for it
//! ~word~           a Greek word, in italics and tagged `grc`
//! <<מילה>>         Hebrew script, right to left
//! ```
//!
//! Nothing else is a mark: an asterisk or a bracket that does not close is
//! left as text, so a stray one shows instead of swallowing the sentence.

/// One piece of a marked sentence, in reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece<'a> {
    Text(&'a str),
    Strong(&'a str),
    Emphasis(&'a str),
    Code(&'a str),
    Link {
        text: &'a str,
        href: &'a str,
    },
    Term {
        text: &'a str,
        lemma: Option<&'a str>,
    },
    Name(&'a str),
    Greek(&'a str),
    Hebrew(&'a str),
}

/// Cuts a marked sentence into its pieces.
pub fn parse(sentence: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    let mut text_start = 0;
    let mut cursor = 0;
    while cursor < sentence.len() {
        let rest = &sentence[cursor..];
        let found = if let Some(inner) = rest.strip_prefix("**") {
            inner
                .find("**")
                .map(|end| (Piece::Strong(&inner[..end]), 2 + end + 2))
        } else if let Some(inner) = rest.strip_prefix('*') {
            inner
                .find('*')
                .filter(|end| *end > 0)
                .map(|end| (Piece::Emphasis(&inner[..end]), 1 + end + 1))
        } else if let Some(inner) = rest.strip_prefix('`') {
            inner
                .find('`')
                .map(|end| (Piece::Code(&inner[..end]), 1 + end + 1))
        } else if let Some(inner) = rest.strip_prefix("{{") {
            inner.find("}}").map(|end| {
                let body = &inner[..end];
                let piece = match body.split_once('|') {
                    Some((text, lemma)) => Piece::Term {
                        text,
                        lemma: Some(lemma),
                    },
                    None => Piece::Term {
                        text: body,
                        lemma: None,
                    },
                };
                (piece, 2 + end + 2)
            })
        } else if let Some(inner) = rest.strip_prefix("==") {
            inner
                .find("==")
                .map(|end| (Piece::Name(&inner[..end]), 2 + end + 2))
        } else if let Some(inner) = rest.strip_prefix('~') {
            inner
                .find('~')
                .filter(|end| *end > 0)
                .map(|end| (Piece::Greek(&inner[..end]), 1 + end + 1))
        } else if let Some(inner) = rest.strip_prefix("<<") {
            inner
                .find(">>")
                .map(|end| (Piece::Hebrew(&inner[..end]), 2 + end + 2))
        } else if let Some(inner) = rest.strip_prefix('[') {
            inner.find("](").and_then(|middle| {
                let after = &inner[middle + 2..];
                after.find(')').map(|end| {
                    let piece = Piece::Link {
                        text: &inner[..middle],
                        href: &after[..end],
                    };
                    (piece, 1 + middle + 2 + end + 1)
                })
            })
        } else {
            None
        };
        match found {
            Some((piece, length)) => {
                if text_start < cursor {
                    pieces.push(Piece::Text(&sentence[text_start..cursor]));
                }
                pieces.push(piece);
                cursor += length;
                text_start = cursor;
            }
            None => cursor += rest.chars().next().map_or(1, char::len_utf8),
        }
    }
    if text_start < sentence.len() {
        pieces.push(Piece::Text(&sentence[text_start..]));
    }
    pieces
}

/// The addresses a sentence links to, in order — what every translation of
/// it must keep.
pub fn link_targets(sentence: &str) -> Vec<&str> {
    parse(sentence)
        .into_iter()
        .filter_map(|piece| match piece {
            Piece::Link { href, .. } => Some(href),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_one_piece() {
        assert_eq!(
            parse("Droit français."),
            vec![Piece::Text("Droit français.")]
        );
    }

    #[test]
    fn the_three_marks_are_cut_in_order() {
        assert_eq!(
            parse("Le site **ne suit pas**, voir `eu-west-3` et [GitHub](https://github.com)."),
            vec![
                Piece::Text("Le site "),
                Piece::Strong("ne suit pas"),
                Piece::Text(", voir "),
                Piece::Code("eu-west-3"),
                Piece::Text(" et "),
                Piece::Link {
                    text: "GitHub",
                    href: "https://github.com"
                },
                Piece::Text("."),
            ]
        );
    }

    #[test]
    fn terms_and_names_carry_their_lemma() {
        assert_eq!(
            parse("{{Baraʾ|baraʾ}} et {{musar}} à ==Yerushalayim=="),
            vec![
                Piece::Term {
                    text: "Baraʾ",
                    lemma: Some("baraʾ")
                },
                Piece::Text(" et "),
                Piece::Term {
                    text: "musar",
                    lemma: None
                },
                Piece::Text(" à "),
                Piece::Name("Yerushalayim"),
            ]
        );
    }

    #[test]
    fn one_star_is_emphasis_two_are_bold() {
        assert_eq!(
            parse("*avec* et **pas**"),
            vec![
                Piece::Emphasis("avec"),
                Piece::Text(" et "),
                Piece::Strong("pas")
            ]
        );
    }

    #[test]
    fn greek_and_hebrew_scripts_are_marked() {
        assert_eq!(
            parse("~psychē~ et <<לְשׁוֹן>>"),
            vec![
                Piece::Greek("psychē"),
                Piece::Text(" et "),
                Piece::Hebrew("לְשׁוֹן")
            ]
        );
    }

    #[test]
    fn an_unclosed_mark_stays_text() {
        assert_eq!(parse("a ** b [c d"), vec![Piece::Text("a ** b [c d")]);
    }

    #[test]
    fn non_ascii_text_is_kept_whole() {
        assert_eq!(
            parse("**רק** כתובת"),
            vec![Piece::Strong("רק"), Piece::Text(" כתובת")]
        );
    }

    #[test]
    fn link_targets_lists_the_addresses() {
        assert_eq!(
            link_targets("[a](/fr/privacy) et [b](mailto:x@y)"),
            vec!["/fr/privacy", "mailto:x@y"]
        );
    }
}
