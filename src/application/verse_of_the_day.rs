//! Le cas d'usage : quel verset aujourd'hui.
//!
//! Il ne lit ni fichier ni horloge — il reçoit les deux par leurs ports. C'est
//! ce qui permet de vérifier « quel verset le 12 août ? » sans attendre le
//! 12 août.

use crate::application::ports::{Clock, Pool};
use crate::domain::pool::DailyVerse;
use crate::domain::verse_of_the_day::index;

pub struct VerseOfTheDay<'a> {
    clock: &'a dyn Clock,
    pool: &'a dyn Pool,
}

impl<'a> VerseOfTheDay<'a> {
    pub fn new(clock: &'a dyn Clock, pool: &'a dyn Pool) -> Self {
        Self { clock, pool }
    }

    /// Le verset d'aujourd'hui.
    ///
    /// `None` sur un vivier vide — ce qui n'arrive que si le pipeline n'a
    /// encore verrouillé aucune unité. La page se tait alors, plutôt que
    /// d'annoncer un verset qui n'existe pas.
    pub fn today(&self) -> Option<&'a DailyVerse> {
        let verses = self.pool.verses();
        if verses.is_empty() {
            return None;
        }
        verses.get(index(self.clock.day(), verses.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FrozenClock(i64);
    impl Clock for FrozenClock {
        fn day(&self) -> i64 {
            self.0
        }
    }

    struct FixedPool(Vec<DailyVerse>);
    impl Pool for FixedPool {
        fn verses(&self) -> &[DailyVerse] {
            &self.0
        }
    }

    fn pool(n: u32) -> FixedPool {
        FixedPool(
            (0..n)
                .map(|i| DailyVerse {
                    book: "bereshit".into(),
                    unit: "bereshit-1".into(),
                    number: i + 1,
                    cross_reference: format!("Bereshit 1:{}", i + 1),
                    text: format!("verset {i}"),
                })
                .collect(),
        )
    }

    #[test]
    fn empty_pool_yields_nothing() {
        let empty = FixedPool(Vec::new());
        assert!(VerseOfTheDay::new(&FrozenClock(20_678), &empty)
            .today()
            .is_none());
    }

    #[test]
    fn same_day_always_gives_same_verse() {
        // La propriété qui compte : trois lectures d'un même jour — la page,
        // un rechargement, un partage — doivent s'accorder.
        let v = pool(251);
        let service = VerseOfTheDay::new(&FrozenClock(20_678), &v);
        let a = service.today().unwrap();
        let b = service.today().unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn next_day_changes_verse() {
        let v = pool(251);
        let yesterday = FrozenClock(20_678);
        let tomorrow = FrozenClock(20_679);
        assert_ne!(
            VerseOfTheDay::new(&yesterday, &v).today(),
            VerseOfTheDay::new(&tomorrow, &v).today()
        );
    }

    #[test]
    fn path_points_at_verse_not_unit() {
        let v = pool(1);
        let verse = VerseOfTheDay::new(&FrozenClock(0), &v).today().unwrap();
        // Le chemin est **celui de l'arbre canonique** : un verset du jour part
        // dans un aperçu de messagerie, et c'est l'adresse officielle du texte
        // qu'on veut y voir.
        assert_eq!(
            verse.path(),
            crate::domain::paths::unit_path_with_verses(
                crate::domain::reading::Tree::CANONICAL,
                "bereshit",
                "bereshit-1",
                "1",
            )
        );
    }
}
