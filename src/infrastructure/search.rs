//! L'index de recherche, et la requête qu'on lui pose.
//!
//! ## L'index est embarqué, comme le corpus
//!
//! `include_str!` pointe `dist/search.json` — 698 Ko, 1255 enregistrements
//! aujourd'hui. Rien n'est dupliqué : le fichier reste chez le pipeline, et un
//! binaire sans dossier de données à côté ne peut pas tomber parce qu'un
//! déploiement l'aurait oublié. C'est la règle du §8 bis.
//!
//! Il est analysé **à la première recherche** et non au démarrage, par un
//! `OnceLock` : la plupart des visites ne cherchent rien, et le démarrage à
//! froid de la Lambda se paie sur elles.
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
use std::sync::OnceLock;

use crate::domain::search::{judge, Level, Scope, MINIMUM, RESULT_CAP};

const INDEX: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ONTBibleApp/dist/search.json"
));

#[derive(serde::Deserialize)]
struct File {
    records: Vec<ont::schema::SearchRecord>,
}

fn records() -> &'static [ont::schema::SearchRecord] {
    static LOADED: OnceLock<Vec<ont::schema::SearchRecord>> = OnceLock::new();
    LOADED.get_or_init(|| {
        serde_json::from_str::<File>(INDEX)
            .map(|f| {
                f.records
                    .into_iter()
                    .map(|mut record| {
                        record.t = ont::search::contracter(&record.t);
                        record.g = ont::search::contracter(&record.g);
                        record
                    })
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Les lemmes que l'index connaît, pour savoir si une requête en est un.
///
/// L'app passe ceux du **lexique** ; on prend ici l'union des `l` de l'index.
/// Le résultat est le même : un lemme du lexique qu'aucun enregistrement ne
/// porte ne pourrait de toute façon rien apparier, la règle du barème étant
/// « ce lemme est-il dans *ce* record ». La différence est qu'on n'a pas
/// besoin du lexique — donc pas d'un second chargement, ni d'un contexte que
/// cette fonction n'a aucune raison de connaître.
///
/// Keyed by the contracted form, since that is what the query becomes; the
/// value is the raw identifier, since that is what each record's `l` carries.
fn lemmas() -> &'static HashMap<String, String> {
    static LOADED: OnceLock<HashMap<String, String>> = OnceLock::new();
    LOADED.get_or_init(|| {
        records()
            .iter()
            .flat_map(|r| r.l.iter())
            .map(|lemma| (ont::search::contracter(lemma), lemma.clone()))
            .collect()
    })
}

/// Une trouvaille, telle que la page l'affiche.
pub struct SearchHit {
    pub book_id: String,
    pub unit_id: String,
    pub verse: u32,
    pub excerpt: String,
    pub level: Level,
    pub points: i32,
}

/// Cherche, et rend les meilleurs d'abord.
///
/// ## Le départage n'est pas décoratif
///
/// À points égaux on classe par identifiant d'unité **croissant**, comme l'app.
/// Sans lui, l'ordre serait celui du parcours de l'index — stable, mais
/// arbitraire, et différent du sien. Deux listes plausibles dont on ne saurait
/// pas laquelle est la bonne.
pub fn search(query: &str, scope: Scope) -> Vec<SearchHit> {
    let raw = query.trim();
    if raw.chars().count() < MINIMUM {
        return Vec::new();
    }

    let hebrew_needle = is_hebrew(raw).then(|| ont::search::strip_hebrew(raw));
    let needle = ont::search::fold_recherche(raw);
    let lemma_needle = lemmas().get(&needle).cloned();

    let mut findings: Vec<SearchHit> = Vec::new();
    for r in records() {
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

    #[test]
    fn index_parses_and_is_not_empty() {
        let all = records();
        assert!(
            all.len() > 500,
            "l'index n'en porte que {} — il ne s'est pas analysé",
            all.len()
        );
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
