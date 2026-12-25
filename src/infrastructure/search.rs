//! L'index de recherche, et la requête qu'on lui pose.
//!
//! ## L'index est sur l'étagère, comme le texte
//!
//! C'est un seul morceau, lu **à la première recherche** et gardé ensuite : la
//! plupart des visites ne cherchent rien, et l'index grandit avec le corpus —
//! 1,2 Mo aujourd'hui. Voir `infrastructure::shelves`.
//!
//! ## Le pliage vient du pipeline, jamais d'ici
//!
//! `ont::search::fold` et `strip_hebrew` sont ceux qui ont produit l'index. Les
//! réécrire ferait deux normalisations à tenir d'accord — et le jour où elles
//! divergeraient d'un accent, la requête ne trouverait plus ce que l'index
//! contient, sans que rien ne le signale.
//!
//! ## And the reading folds one step further — since 23 December 2026
//!
//! The spelling of 21 December writes `ruaḥ`, `bə-řéʾshīth`: the folded index
//! says `ruah`, the reader types `ruach`, and nothing matched. The app folds
//! *at reading time* (ONTBibleApp#821): `contracter` drops the linking hyphen
//! and absorbs the `c` and `t` before an `h`. The published index keeps the
//! old fold, for the apps already installed, so the step is applied here, to
//! the query (`fold_recherche`) and to the text read from the index, once, when
//! it loads.

use std::collections::HashMap;
use std::sync::Arc;

use crate::application::ports::{Search, TextUnavailable};
use crate::domain::search::{judge, Scope, SearchHit, MINIMUM, RESULT_CAP};
use crate::infrastructure::shelves::{Reader, Shelves};

/// The index once read, in the form the queries take.
struct Index {
    records: Vec<ont::schema::SearchRecord>,
    /// Les lemmes que l'index connaît, pour savoir si une requête en est un.
    ///
    /// L'app passe ceux du **lexique** ; on prend ici l'union des `l` de
    /// l'index. Le résultat est le même : un lemme du lexique qu'aucun
    /// enregistrement ne porte ne pourrait de toute façon rien apparier, la
    /// règle du barème étant « ce lemme est-il dans *ce* record ».
    ///
    /// Keyed by the contracted form, since that is what the query becomes; the
    /// value is the raw identifier, since that is what each record's `l` carries.
    lemmas: HashMap<String, String>,
}

impl Index {
    fn parse(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        #[derive(serde::Deserialize)]
        struct File {
            records: Vec<ont::schema::SearchRecord>,
        }

        let mut records = serde_json::from_slice::<File>(bytes)?.records;
        for record in &mut records {
            record.t = ont::search::contracter(&record.t);
            record.g = ont::search::contracter(&record.g);
        }
        let lemmas = records
            .iter()
            .flat_map(|r| r.l.iter())
            .map(|lemma| (ont::search::contracter(lemma), lemma.clone()))
            .collect();
        Ok(Self { records, lemmas })
    }
}

/// La recherche, sur un index qui se charge à la première requête.
pub struct ShelvedSearch {
    piece: String,
    index: Reader<Index>,
}

impl ShelvedSearch {
    pub fn load(shelves: Arc<dyn Shelves>) -> Result<Self, serde_json::Error> {
        Ok(Self {
            piece: super::corpus::search_piece()?,
            index: Reader::new(shelves),
        })
    }
}

#[async_trait::async_trait]
impl Search for ShelvedSearch {
    async fn search(&self, query: &str, scope: Scope) -> Result<Vec<SearchHit>, TextUnavailable> {
        let raw = query.trim();
        // Too short to search: nothing is read for it either.
        if raw.chars().count() < MINIMUM {
            return Ok(Vec::new());
        }
        let index = self.index.read(&self.piece, Index::parse).await?;
        Ok(rank(&index, raw, scope))
    }
}

/// Cherche, et rend les meilleurs d'abord.
///
/// ## Le départage n'est pas décoratif
///
/// À points égaux on classe par identifiant d'unité **croissant**, comme l'app.
/// Sans lui, l'ordre serait celui du parcours de l'index — stable, mais
/// arbitraire, et différent du sien. Deux listes plausibles dont on ne saurait
/// pas laquelle est la bonne.
fn rank(index: &Index, raw: &str, scope: Scope) -> Vec<SearchHit> {
    let hebrew_needle = is_hebrew(raw).then(|| ont::search::strip_hebrew(raw));
    let needle = ont::search::fold_recherche(raw);
    let lemma_needle = index.lemmas.get(&needle).cloned();

    let mut findings: Vec<SearchHit> = Vec::new();
    for r in &index.records {
        for (level, points) in judge(
            &r.t,
            &r.g,
            &r.h,
            &r.l,
            matches!(r.k, ont::schema::RecordKind::Heading),
            &needle,
            hebrew_needle.as_deref(),
            lemma_needle.as_deref(),
            scope,
        ) {
            findings.push(SearchHit {
                book_id: r.b.clone(),
                unit_id: r.c.clone(),
                verse: r.v,
                excerpt: r.x.clone(),
                level,
                points,
            });
        }
    }

    findings.sort_by(|a, b| {
        b.points
            .cmp(&a.points)
            .then_with(|| a.unit_id.cmp(&b.unit_id))
    });
    findings.truncate(RESULT_CAP);
    findings
}

/// Vrai si la chaîne porte au moins un caractère du bloc hébreu.
///
/// Un seul suffit : on ne tape pas une lettre hébraïque par accident, et un
/// mot mêlé — « le ברא » — se cherche mieux par l'hébreu que par le français.
fn is_hebrew(string: &str) -> bool {
    string
        .chars()
        .any(|c| ('\u{0590}'..='\u{05FF}').contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::search::Level;

    fn search(query: &str, scope: Scope) -> Vec<SearchHit> {
        use crate::infrastructure::shelves::{open, wait};
        let search = ShelvedSearch::load(open().expect("l'étagère")).expect("l'index embarqué");
        wait(search.search(query, scope)).expect("l'index se lit")
    }

    /// Une requête trop courte ne rend rien, et ne coûte pas le parcours.
    #[test]
    fn single_letter_does_not_search() {
        assert!(search("a", Scope::Everywhere).is_empty());
        assert!(search(" ", Scope::Everywhere).is_empty());
    }

    /// **Le pliage doit être celui de l'index.**
    ///
    /// Si `fold` divergeait, une requête accentuée ne trouverait plus rien alors
    /// que le mot est là. On le vérifie sur un mot du corpus écrit des deux
    /// façons : c'est le seul cas dont on connaisse la réponse d'avance.
    #[test]
    fn accent_does_not_change_result() {
        let without = search("etat", Scope::Everywhere).len();
        let with = search("état", Scope::Everywhere).len();
        assert_eq!(without, with, "« etat » et « état » doivent trouver pareil");
        assert!(without > 0, "le corpus porte « l'état sans ordre »");
    }

    #[test]
    fn best_come_first() {
        let found = search("terre", Scope::Everywhere);
        assert!(found.len() > 1);
        for pair in found.windows(2) {
            assert!(
                pair[0].points >= pair[1].points,
                "le classement doit décroître"
            );
        }
    }

    /// La portée doit **retirer** et non déclasser.
    #[test]
    fn searching_glosses_returns_only_glosses() {
        let glosses = search("commenc", Scope::Glosses);
        assert!(
            glosses.iter().all(|t| t.level == Level::Gloss),
            "une trouvaille de corps a survécu à la portée « gloses »"
        );
    }

    #[test]
    fn ceiling_is_held() {
        // « e » est trop court ; « es » traverse presque tout le corpus.
        assert!(search("es", Scope::Everywhere).len() <= RESULT_CAP);
    }

    #[test]
    fn the_query_folds_as_the_app_reads() {
        use ont::search::{contracter, fold_recherche};
        assert_eq!(fold_recherche("ruaḥ"), fold_recherche("ruach"));
        assert_eq!(fold_recherche("bə-řéʾshīth"), "bereshit");
        assert_eq!(contracter("tch"), "t");
    }

    #[test]
    fn ruach_finds_its_verses() {
        assert!(
            !search("ruach", Scope::Everywhere).is_empty(),
            "« ruach » ne trouve rien dans l'index"
        );
        assert!(!search("ruah", Scope::Everywhere).is_empty());
    }
}
