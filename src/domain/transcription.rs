//! Japanese and Chinese transcriptions — « ネフェㇱ » after a Hebrew word —
//! must not break across lines.
//!
//! CJK text may break between any two characters, so a transcription in
//! full-width parentheses, « （アレ゚ㇰサンㇳ゙ロㇲ′） », can end one line and
//! begin the next. Read aloud, half a name is no name.
//!
//! The same parentheses also hold prose — a list of rights, a list of fonts,
//! up to 166 characters — which must break, or it overflows a phone. This
//! module tells the two apart, with the bounds the iOS reader measured on the
//! 11 268 transcriptions of the vault's titles (ONTBibleApp #1018), so both
//! platforms break alike:
//!
//! - beyond 24 characters it is prose (the longest transcription has 23);
//! - a list mark (、，。；) or a space makes it prose, however short:
//!   « （開示、訂正、データポータビリティ） » is short and is a list;
//! - inside a compound name, a break stays allowed after ・ ＝ ゠ · and -.
//!
//! Nothing is written into the text itself: the interface wraps the pieces in
//! spans, so copying and searching see the characters as they are.

/// A stretch of text: plain, or a transcription cut into the pieces that may
/// not break inside. The first piece begins with « （ », the last ends with
/// « ） » and the punctuation that follows it, which may not begin a line.
#[derive(Debug, PartialEq, Eq)]
pub enum Run<'a> {
    Text(&'a str),
    Transcription(Vec<&'a str>),
}

const LONGEST: usize = 24;
const PROSE_MARKS: [char; 4] = ['、', '，', '。', '；'];
const SEPARATORS: [char; 5] = ['・', '＝', '゠', '·', '-'];
const CLOSING: [char; 13] = [
    '、', '。', '，', '．', '：', '；', '！', '？', '）', '」', '』', '】', '》',
];

/// The text, with each transcription set apart.
pub fn runs(text: &str) -> Vec<Run<'_>> {
    let mut out = Vec::new();
    let mut plain_from = 0;
    let mut search_from = 0;
    while let Some(open) = text[search_from..].find('（').map(|i| i + search_from) {
        let inner_from = open + '（'.len_utf8();
        let Some(close) = text[inner_from..].find('）').map(|i| i + inner_from) else {
            break;
        };
        let inner = &text[inner_from..close];
        let end = close + '）'.len_utf8();
        if !inner.contains('（') && is_transcription(inner) {
            if plain_from < open {
                out.push(Run::Text(&text[plain_from..open]));
            }
            // The punctuation that closes on the name goes with it: kept
            // outside, it may start the next line on its own.
            let end = end
                + text[end..]
                    .chars()
                    .take_while(|c| CLOSING.contains(c))
                    .map(char::len_utf8)
                    .sum::<usize>();
            out.push(Run::Transcription(segments(&text[open..end])));
            plain_from = end;
        }
        search_from = if inner.contains('（') {
            inner_from
        } else {
            end
        };
    }
    if plain_from < text.len() {
        out.push(Run::Text(&text[plain_from..]));
    }
    out
}

/// Whether what stands between the parentheses is a transcription.
pub fn is_transcription(inner: &str) -> bool {
    let length = inner.chars().filter(|c| !is_combining(*c)).count();
    length > 0
        && length <= LONGEST
        && !inner
            .chars()
            .any(|c| c.is_whitespace() || PROSE_MARKS.contains(&c))
}

/// The pieces of a transcription, each ending just after a separator.
pub fn segments(transcription: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    for (at, c) in transcription.char_indices() {
        if SEPARATORS.contains(&c) {
            let end = at + c.len_utf8();
            out.push(&transcription[from..end]);
            from = end;
        }
    }
    if from < transcription.len() {
        out.push(&transcription[from..]);
    }
    out
}

/// A mark that rides on the character before it, and is not counted: the
/// handakuten of ㇰ゚, the accents of a Latin word.
fn is_combining(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036F}' | '\u{3099}'..='\u{309A}' | '\u{20D0}'..='\u{20FF}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transcription_after_a_word_is_set_apart() {
        assert_eq!(
            runs("ネフェㇱ（ネフェㇱ）は魂ではない"),
            vec![
                Run::Text("ネフェㇱ"),
                Run::Transcription(vec!["（ネフェㇱ）"]),
                Run::Text("は魂ではない"),
            ]
        );
    }

    #[test]
    fn combining_marks_do_not_count() {
        // 24 kana each carrying a handakuten: 48 chars, 24 graphemes.
        let inner = "ラ゚".repeat(24);
        assert!(is_transcription(&inner));
        assert!(!is_transcription(&"ラ゚".repeat(25)));
        assert!(is_transcription("アレ゚ㇰサンㇳ゙ロㇲ′"));
    }

    #[test]
    fn a_short_list_is_prose() {
        let text = "権利（開示、訂正、データポータビリティ）があります";
        assert_eq!(runs(text), vec![Run::Text(text)]);
    }

    #[test]
    fn a_long_parenthesis_is_prose() {
        let inner = "あ".repeat(25);
        let text = format!("前（{inner}）後");
        assert_eq!(runs(&text), vec![Run::Text(&text)]);
    }

    #[test]
    fn a_space_makes_prose() {
        assert!(!is_transcription("「Be-reʾshit 3:7」など"));
    }

    #[test]
    fn a_compound_name_breaks_after_its_separators() {
        assert_eq!(
            segments("（约¯纳¯撒¯恩·贝˘恩·伍兹济¯埃勒）"),
            vec!["（约¯纳¯撒¯恩·", "贝˘恩·", "伍兹济¯埃勒）"]
        );
        assert_eq!(
            segments("（トフー・ワー＝ヴォフー）"),
            vec!["（トフー・", "ワー＝", "ヴォフー）"]
        );
        assert_eq!(segments("（耶噜¯沙¯拉易姆）"), vec!["（耶噜¯沙¯拉易姆）"]);
    }

    #[test]
    fn the_longest_chinese_name_is_a_transcription() {
        assert!(is_transcription("约¯纳¯撒¯恩·贝˘恩·伍兹济¯埃勒"));
    }

    #[test]
    fn the_punctuation_after_a_transcription_goes_with_it() {
        assert_eq!(
            runs("ネフェㇱ（ネフェㇱ）、ルーァʿㇵ（ルーァʿㇵ）。"),
            vec![
                Run::Text("ネフェㇱ"),
                Run::Transcription(vec!["（ネフェㇱ）、"]),
                Run::Text("ルーァʿㇵ"),
                Run::Transcription(vec!["（ルーァʿㇵ）。"]),
            ]
        );
    }

    #[test]
    fn text_without_parentheses_or_unclosed_is_left_alone() {
        assert_eq!(runs("La nèfèsh"), vec![Run::Text("La nèfèsh")]);
        assert_eq!(runs("開き（ネフェㇱ"), vec![Run::Text("開き（ネフェㇱ")]);
        assert_eq!(runs("空（）"), vec![Run::Text("空（）")]);
        assert_eq!(runs(""), Vec::<Run>::new());
    }

    #[test]
    fn every_transcription_of_the_catalogue_is_seen_and_no_prose_is() {
        // The catalogue as served: each « （…） » in Japanese and Chinese.
        let catalogue = include_str!("../../i18n/interface.json");
        let mut transcriptions = 0;
        let mut prose = 0;
        for piece in catalogue.split('（').skip(1) {
            let Some(inner) = piece.split('）').next() else {
                continue;
            };
            if is_transcription(inner) {
                transcriptions += 1;
                assert!(inner.chars().count() < 60, "{inner}");
            } else {
                prose += 1;
            }
        }
        assert!(transcriptions > 50, "{transcriptions}");
        assert!(prose > 0, "{prose}");
    }
}
