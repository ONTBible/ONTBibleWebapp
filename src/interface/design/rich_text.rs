use leptos::prelude::*;

use crate::domain::rich_text::{parse, Piece};
use crate::interface::design::{Link, ProperName, Term};

/// Draws a marked sentence — `**bold**`, `*emphasis*`, `` `code` ``,
/// `[text](address)`, `{{term|lemma}}`, `==name==`, `~greek~`, `<<עברית>>` —
/// with the elements the page used to write by hand.
///
/// It takes the sentence already translated: `rich(t("…"))`. The links go
/// through [`Link`], so an address of the site follows the page's language.
pub fn rich(sentence: impl Into<String>) -> impl IntoView {
    let sentence: String = sentence.into();
    let pieces: Vec<AnyView> = parse(&sentence)
        .into_iter()
        .map(|piece| match piece {
            Piece::Text(text) => transcribed(text).into_any(),
            Piece::Strong(text) => view! { <strong>{text.to_string()}</strong> }.into_any(),
            Piece::Emphasis(text) => view! { <em>{text.to_string()}</em> }.into_any(),
            Piece::Greek(text) => view! { <i lang="grc">{text.to_string()}</i> }.into_any(),
            Piece::Hebrew(text) => view! {
                <span dir="rtl" lang="he" class="font-hebrew">
                    {text.to_string()}
                </span>
            }
            .into_any(),
            Piece::Code(text) => view! { <code>{text.to_string()}</code> }.into_any(),
            Piece::Link { text, href } => {
                // Owned before the view: Link's children run later, and a
                // borrow of the sentence would not live that long.
                let text = text.to_string();
                view! { <Link href=href.to_string()>{text}</Link> }.into_any()
            }
            Piece::Term { text, lemma } => {
                let text = text.to_string();
                match lemma {
                    Some(lemma) => view! { <Term lemma=lemma.to_string()>{text}</Term> }.into_any(),
                    None => view! { <Term>{text}</Term> }.into_any(),
                }
            }
            Piece::Name(text) => {
                let text = text.to_string();
                view! { <ProperName>{text}</ProperName> }.into_any()
            }
        })
        .collect();
    pieces
}

/// Plain text, with each Japanese or Chinese transcription kept from breaking
/// inside — `domain::transcription` decides what is one. Each piece is a span
/// that does not wrap; between pieces, after ・ ＝ ゠ · -, a line may break.
/// Nothing is added to the characters: a copy gives back the text as written.
pub fn transcribed(text: &str) -> impl IntoView {
    use crate::domain::transcription::{runs, Run};
    runs(text)
        .into_iter()
        .map(|run| match run {
            Run::Text(text) => text.to_string().into_any(),
            Run::Transcription(pieces) => view! {
                <span class="transcription">
                    {pieces
                        .into_iter()
                        .map(|piece| view! { <span>{piece.to_string()}</span> })
                        .collect_view()}
                </span>
            }
            .into_any(),
        })
        .collect_view()
}
