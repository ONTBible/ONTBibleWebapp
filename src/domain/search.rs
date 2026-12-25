//! Le classement des résultats de recherche.
//!
//! ## Pourquoi il vit ici et non dans l'infrastructure
//!
//! Le pliage d'une chaîne — enlever les diacritiques, passer en minuscules —
//! est une affaire de bibliothèque : c'est `ont::search::fold`, et le site
//! l'emprunte au pipeline plutôt que de le réécrire. Le **classement**, lui,
//! est une décision éditoriale : un titre pèse plus qu'un corps, un mot entier
//! plus qu'un fragment, une glose moins que le texte. Ces nombres se relisent,
//! se discutent, et doivent s'éprouver sans index ni fichier.
//!
//! ## Les valeurs viennent de l'app, à l'unité près
//!
//! Relevées dans `ONTKit/Search/Search.swift`. Ce n'est pas un hommage : un
//! lecteur qui cherche « ruach » sur son téléphone et sur le site doit voir les
//! mêmes résultats **dans le même ordre**. Deux barèmes voisins donneraient deux
//! listes plausibles, et l'on ne saurait pas laquelle est la bonne.

use serde::{Deserialize, Serialize};

/// Une trouvaille, telle que la page l'affiche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub book_id: String,
    pub unit_id: String,
    pub verse: u32,
    pub excerpt: String,
    pub level: Level,
    pub points: i32,
}

/// Où l'on cherche.
///
/// Les libellés sont ceux de l'app — `SearchScope` — parce qu'ils s'affichent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Scope {
    /// « Dans le texte » — le corps de la traduction seul.
    #[serde(rename = "Corps")]
    Body,
    /// « Dans les gloses » — le niveau 2 seul.
    #[serde(rename = "Gloses")]
    Glosses,
    /// « Partout ».
    #[default]
    #[serde(rename = "Partout")]
    Everywhere,
}

impl Scope {
    pub fn key(self) -> &'static str {
        match self {
            Self::Body => "corps",
            Self::Glosses => "gloses",
            Self::Everywhere => "partout",
        }
    }

    /// Ce qu'on lit sur le segment.
    ///
    /// **Un mot, pas une phrase.** Ils lisaient « Dans le texte » et « Dans les
    /// gloses » — justes, et trop longs : les trois segments passaient sur deux
    /// lignes sur un téléphone, ce qui n'est plus un contrôle segmenté mais
    /// trois boutons empilés. Un segmenté dit *ce qu'on choisit*, pas une
    /// phrase complète ; la question — « où chercher » — est portée par leur
    /// rangée, pas répétée dans chacun.
    ///
    /// C'est la règle des segments du lexique, qui disent « Intraduisibles »,
    /// « Vocabulaire fixé », « Tout », « Shemot ».
    pub fn label(self) -> &'static str {
        match self {
            Self::Body => "Texte",
            Self::Glosses => "Gloses",
            Self::Everywhere => "Partout",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "corps" => Self::Body,
            "gloses" => Self::Glosses,
            _ => Self::Everywhere,
        }
    }

    pub fn all() -> [Self; 3] {
        [Self::Everywhere, Self::Body, Self::Glosses]
    }
}

/// Le niveau où la trouvaille a eu lieu — le texte, ou sa glose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Level {
    #[serde(rename = "Corps")]
    Body,
    #[serde(rename = "Glose")]
    Gloss,
}

/// La longueur minimale d'une requête.
///
/// Une lettre ramènerait la moitié du corpus, et le temps de l'afficher
/// dépasserait celui de taper la seconde.
pub const MINIMUM: usize = 2;

/// Le nombre de résultats rendus au plus.
pub const RESULT_CAP: usize = 300;

/// Ce qu'un enregistrement vaut pour une requête, ou rien s'il ne dit rien.
///
/// Les trois voies sont exclusives dans cet ordre, et c'est celui de l'app :
///
/// 1. **l'hébreu** — la requête est en hébreu, on ne regarde que `h` ;
/// 2. **le corps**, puis **la glose** — les deux peuvent répondre ;
/// 3. **le lemme**, et seulement si rien d'autre n'a répondu : un mot qui est
///    à la fois un lemme et un mot courant ne doit pas compter deux fois.
#[expect(
    clippy::too_many_arguments,
    reason = "le portage de la fonction de l'app, argument pour argument : chaque aiguille est déjà repliée par l'appelant, une fois pour toute la recherche"
)]
pub fn judge(
    folded_body: &str,
    folded_gloss: &str,
    bare_hebrew: &str,
    lemmas: &[String],
    is_title: bool,
    needle: &str,
    hebrew_needle: Option<&str>,
    lemma_needle: Option<&str>,
    scope: Scope,
) -> Vec<(Level, i32)> {
    // L'hébreu court-circuite tout : on cherche une forme, pas un sens, et la
    // faire concourir avec la traduction mêlerait deux questions.
    if let Some(hebrew_needle) = hebrew_needle {
        return if bare_hebrew.contains(hebrew_needle) {
            vec![(Level::Body, 500)]
        } else {
            Vec::new()
        };
    }

    let mut found = Vec::new();

    if scope != Scope::Glosses {
        if let Some(place) = folded_body.find(needle) {
            let mut points = 300;
            // Un texte qui **commence** par ce qu'on cherche répond mieux qu'un
            // texte qui le contient au milieu.
            if folded_body.starts_with(needle) {
                points += 60;
            }
            // Et un mot entier mieux qu'un fragment : chercher « or » ne doit
            // pas remonter tout ce qui contient « corps » avant les vrais.
            if whole_word(folded_body, place, needle.len()) {
                points += 40;
            }
            if is_title {
                points += 30;
            }
            found.push((Level::Body, points));
        }
    }

    if scope != Scope::Body && !folded_gloss.is_empty() && folded_gloss.contains(needle) {
        found.push((Level::Gloss, 150));
    }

    if found.is_empty() {
        if let Some(lemma) = lemma_needle {
            if lemmas.iter().any(|l| l == lemma) {
                found.push((Level::Body, 100));
            }
        }
    }

    found
}

/// Vrai quand la trouvaille est bordée de non-lettres des deux côtés.
///
/// On regarde des **octets** bornés par `find`, donc les indices tombent sur des
/// frontières de caractères ; les voisins se relisent en caractères pour que
/// « é » compte comme une lettre.
fn whole_word(haystack: &str, start: usize, length: usize) -> bool {
    let before = haystack[..start].chars().next_back();
    let after = haystack[start + length..].chars().next();
    !before.is_some_and(char::is_alphabetic) && !after.is_some_and(char::is_alphabetic)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn judge_body(body: &str, needle: &str) -> Vec<(Level, i32)> {
        judge(
            body,
            "",
            "",
            &[],
            false,
            needle,
            None,
            None,
            Scope::Everywhere,
        )
    }

    #[test]
    fn whole_word_weighs_more_than_fragment() {
        let full = judge_body("la lumiere", "lumiere")[0].1;
        let fragment = judge_body("les lumieres", "lumiere")[0].1;
        assert!(
            full > fragment,
            "« lumiere » dans « la lumiere » doit devancer « lumieres »"
        );
    }

    #[test]
    fn text_start_weighs_more_than_middle() {
        assert!(judge_body("bara elohim", "bara")[0].1 > judge_body("elohim bara", "bara")[0].1);
    }

    /// Le barème de l'app, à l'unité — c'est la seule chose qui garantit deux
    /// listes identiques sur les deux plateformes.
    #[test]
    fn scale_is_the_apps() {
        assert_eq!(judge_body("bara elohim", "bara"), vec![(Level::Body, 400)]);
        assert_eq!(
            judge_body("elohim bara ciel", "bara"),
            vec![(Level::Body, 340)]
        );
        assert_eq!(
            judge_body("elohim barasse", "bara"),
            vec![(Level::Body, 300)]
        );
    }

    #[test]
    fn title_outranks_equal_body() {
        let title = judge(
            "bara",
            "",
            "",
            &[],
            true,
            "bara",
            None,
            None,
            Scope::Everywhere,
        )[0]
        .1;
        assert_eq!(title, 400 + 30);
    }

    #[test]
    fn gloss_scores_lower_than_text() {
        let two = judge(
            "bara",
            "commencer",
            "",
            &[],
            false,
            "bara",
            None,
            None,
            Scope::Everywhere,
        );
        assert_eq!(two.len(), 1, "la glose ne contient pas l'aiguille");
        let gloss = judge(
            "",
            "bara",
            "",
            &[],
            false,
            "bara",
            None,
            None,
            Scope::Everywhere,
        );
        assert_eq!(gloss, vec![(Level::Gloss, 150)]);
    }

    /// Une portée qui exclut un niveau ne doit pas seulement le déclasser.
    #[test]
    fn scope_really_discards_what_it_excludes() {
        let body_only = judge(
            "bara",
            "bara",
            "",
            &[],
            false,
            "bara",
            None,
            None,
            Scope::Body,
        );
        assert!(body_only.iter().all(|(n, _)| *n == Level::Body));
        let gloss_only = judge(
            "bara",
            "bara",
            "",
            &[],
            false,
            "bara",
            None,
            None,
            Scope::Glosses,
        );
        assert!(gloss_only.iter().all(|(n, _)| *n == Level::Gloss));
    }

    /// **Le lemme ne compte que si rien d'autre n'a répondu.**
    ///
    /// Sans cette exclusion, un mot qui est à la fois un lemme et un mot du
    /// texte remonterait deux fois pour la même trouvaille.
    #[test]
    fn lemma_does_not_duplicate_a_text_hit() {
        let lemmas = vec!["bara".to_string()];
        let in_text = judge(
            "bara elohim",
            "",
            "",
            &lemmas,
            false,
            "bara",
            None,
            Some("bara"),
            Scope::Everywhere,
        );
        assert_eq!(in_text.len(), 1);

        let outside_text = judge(
            "au commencement",
            "",
            "",
            &lemmas,
            false,
            "bara",
            None,
            Some("bara"),
            Scope::Everywhere,
        );
        assert_eq!(outside_text, vec![(Level::Body, 100)]);
    }

    /// L'hébreu ne concourt pas avec la traduction : il la remplace.
    #[test]
    fn hebrew_query_looks_only_at_hebrew() {
        let found = judge(
            "bara",
            "",
            "ברא אלהים",
            &[],
            false,
            "bara",
            Some("ברא"),
            None,
            Scope::Everywhere,
        );
        assert_eq!(found, vec![(Level::Body, 500)]);

        let absent = judge(
            "bara",
            "",
            "אלהים",
            &[],
            false,
            "bara",
            Some("ברא"),
            None,
            Scope::Everywhere,
        );
        assert!(absent.is_empty(), "le corps ne doit pas rattraper l'hébreu");
    }

    #[test]
    fn accented_letter_is_a_letter() {
        // « ete » dans « etre » n'est pas un mot entier ; le voisin est « r ».
        assert!(!whole_word("etre", 0, 3));
        assert!(whole_word("ete", 0, 3));
    }
}
