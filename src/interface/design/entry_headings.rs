//! The headings that recur from one lexicon entry to the next, said in the
//! language of the interface (ONTBibleApp#1255).
//!
//! An entry's text only exists in French. Headings such as « Prononciation »
//! title almost every entry: they are landmarks of the interface. A heading
//! proper to one entry stays as written. Port of `EntryHeading.swift`.

use crate::domain::corpus::Block;
use crate::domain::text::Node;
use crate::interface::lang::{t, t_key};

const RECURRING: [&str; 18] = [
    t_key("D'où nous le savons"),
    t_key("Prononciation"),
    t_key("Formes"),
    t_key("Ce que le mot dit"),
    t_key("Voir aussi"),
    t_key("Le même nom"),
    t_key("En grec"),
    t_key("Ce que le corpus en fait"),
    t_key("Ce que le texte en fait"),
    t_key("Le singulier"),
    t_key("Le pluriel"),
    t_key("Ce que le pluriel dit"),
    t_key("Où elle se trouve"),
    t_key("Où il se trouve"),
    t_key("Où cela se trouve"),
    t_key("Où c'est"),
    t_key("Le livre qui porte son nom"),
    t_key("La ville"),
];

/// The entry's blocks, with their recurring headings translated.
pub fn localize_headings(blocks: Vec<Block>) -> Vec<Block> {
    blocks
        .into_iter()
        .map(|block| match block {
            Block::Title { level, nodes } => Block::Title {
                level,
                nodes: localize(nodes),
            },
            other => other,
        })
        .collect()
}

fn localize(nodes: Vec<Node>) -> Vec<Node> {
    match nodes.as_slice() {
        [Node::Text(heading)] => match recurring(heading) {
            Some(french) => vec![Node::Text(t(french).to_string())],
            None => nodes,
        },
        // « Le Shém »: the word stays an untranslatable one, only the article
        // changes.
        [Node::Text(article), term @ Node::Untranslatable { lemma, .. }]
            if article == "Le " && lemma == "shem" =>
        {
            around(term.clone(), t("Le %@"))
        }
        _ => nodes,
    }
}

/// The vault writes a straight apostrophe; a curly one must not send the
/// heading back to French.
fn recurring(heading: &str) -> Option<&'static str> {
    let written = heading.trim().replace('’', "'");
    RECURRING.into_iter().find(|french| *french == written)
}

fn around(term: Node, pattern: &str) -> Vec<Node> {
    let Some((before, after)) = pattern.split_once("%@") else {
        return vec![term];
    };
    [
        Node::Text(before.to_string()),
        term,
        Node::Text(after.to_string()),
    ]
    .into_iter()
    .filter(|node| !matches!(node, Node::Text(text) if text.is_empty()))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(nodes: Vec<Node>) -> Vec<Node> {
        match localize_headings(vec![Block::Title { level: 2, nodes }]).remove(0) {
            Block::Title { nodes, .. } => nodes,
            other => panic!("not a title: {other:?}"),
        }
    }

    fn shem() -> Node {
        Node::Untranslatable {
            word: "Shém".into(),
            lemma: "shem".into(),
        }
    }

    /// Without a language context the page is French: what matters here is
    /// which headings are recognised and that the term survives.
    #[test]
    fn a_heading_proper_to_one_entry_stays_as_written() {
        let own = vec![Node::Text("La tour et le nom".into())];
        assert_eq!(title(own.clone()), own);
        assert_eq!(
            recurring("D’où nous le savons "),
            Some("D'où nous le savons")
        );
        assert_eq!(recurring("La tour"), None);
    }

    #[test]
    fn only_the_article_moves_around_the_shem() {
        assert_eq!(
            title(vec![Node::Text("Le ".into()), shem()]),
            vec![Node::Text("Le ".into()), shem()]
        );
        assert_eq!(around(shem(), "%@"), vec![shem()]);
        assert_eq!(
            around(shem(), "The %@"),
            vec![Node::Text("The ".into()), shem()]
        );
    }
}
