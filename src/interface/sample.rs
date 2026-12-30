//! Le verset de démonstration.
//!
//! **Provisoire, et destiné à disparaître.**
//!
//! Deux pages montrent Bereshit 1:1 — l'accueil pour la comparaison, « Le
//! pourquoi » pour les trois niveaux. Le texte est écrit ici en dur, une seule
//! fois, le temps que le site sache lire `dist/` — le corpus construit par
//! `ONTBibleApp`.
//!
//! C'est la seule duplication du texte de la traduction dans ce dépôt. Elle
//! est isolée dans ce module pour qu'on sache exactement quoi supprimer le jour
//! où l'adaptateur de corpus existera : les composants, eux, prennent déjà des
//! `Node` du domaine et n'auront rien à changer.

use crate::domain::lang::t_key;
use crate::domain::text::{Node, Verse};

/// Bereshit 1:1, tel que le pipeline le produit.
pub fn bereshit_1_1() -> Verse {
    Verse {
        number: 1,
        nodes: vec![
            Node::Text("Quand ".into()),
            Node::Untranslatable {
                word: "Elohim".into(),
                lemma: "elohim".into(),
            },
            Node::Text(" ".into()),
            Node::Hebrew {
                transliteration: "elohim".into(),
                hebrew: "אֱלֹהִים".into(),
                target: None,
                trailing: Vec::new(),
            },
            Node::Text(" commença à orchestrer ".into()),
            Node::Hebrew {
                transliteration: "bara".into(),
                hebrew: "בָּרָא".into(),
                target: None,
                trailing: Vec::new(),
            },
            Node::Text(" ".into()),
            Node::Gloss(vec![Node::Text(
                "à inaugurer dans l'existence fonctionnelle, à attribuer des rôles et des \
                 fonctions comme un roi investit son royaume"
                    .into(),
            )]),
            Node::Text(" les ".into()),
            Node::Emphasis(vec![Node::Text("Cieux".into())]),
            Node::Text(" et la ".into()),
            Node::Emphasis(vec![Node::Text("Terre".into())]),
            Node::Text(" ".into()),
            Node::Hebrew {
                transliteration: "hashamayim ve'ha'aretz".into(),
                hebrew: "הַשָּׁמַיִם וְהָאָרֶץ".into(),
                target: None,
                trailing: Vec::new(),
            },
            Node::Text(" ".into()),
            Node::Gloss(vec![Node::Text(
                "c'est-à-dire la totalité du cosmos, du plus haut au plus bas".into(),
            )]),
            Node::Text(" —".into()),
        ],
    }
}

/// Le même verset chez Louis Segond, 1910 — dans le domaine public.
///
/// Citer une traduction moderne serait une contrefaçon, et une démonstration
/// n'en a pas besoin : c'est justement une traduction ancienne et respectée
/// qui rend l'écart parlant.
pub const SEGOND_1910: &str = t_key("Au commencement, Dieu créa les cieux et la terre.");
pub const SEGOND_SOURCE: &str = t_key("Louis Segond, 1910 — domaine public");
