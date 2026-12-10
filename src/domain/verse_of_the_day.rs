//! Le choix du verset du jour.
//!
//! ## Pourquoi ce code existe en double
//!
//! L'app iOS, son widget et sa notification tombent sur le même verset le même
//! jour sans jamais se parler — parce que le choix est une **fonction de la
//! date**, et non un tirage. Si le site affiche le verset du jour, il doit
//! employer la même fonction, sinon il annoncerait un autre verset que le
//! téléphone du lecteur le même matin.
//!
//! L'original est `DailySelection`, dans
//! `ONTBibleApp/app/Packages/ONTKit/Sources/ONTKit/Reader/DailyVerse.swift`.
//! Ce module en est le portage littéral. Deux langages, donc deux
//! implémentations : c'est le seul endroit du projet où la duplication est
//! inévitable, et c'est pourquoi elle est isolée ici, pure, et éprouvée par des
//! tests qui rejouent les valeurs de l'original.
//!
//! ## Une permutation, pas un tirage
//!
//! Sur un vivier de 251 versets, un tirage ferait revenir le même verset deux
//! fois dans le mois avec quatre chances sur cinq — le paradoxe des
//! anniversaires. On avance donc d'un **pas fixe premier avec la taille du
//! vivier** : un tel pas engendre le groupe entier, donc il visite les 251
//! versets un par un avant d'en revoir un seul.
//!
//! Le pas vaut environ 0,618 × la taille — le nombre d'or, qui écarte au
//! maximum deux positions consécutives. Deux jours voisins restent donc
//! éloignés dans le corpus.

/// Le nombre d'or moins un — le rapport qui disperse le mieux deux positions
/// consécutives d'une suite additive.
const GOLDEN_RATIO: f64 = 0.618_033_988_749_895;

/// L'indice du verset du jour, dans un vivier de `size` éléments.
///
/// `day_number` est le nombre de jours écoulés depuis le 1ᵉʳ janvier 1970,
/// **dans le fuseau du lecteur**. Le domaine ne sait pas lire l'heure : c'est
/// la couche du dessus qui la lui donne, ce qui rend cette fonction pure et
/// permet de la tester sans horloge.
///
/// Rend `0` sur un vivier vide ou singleton — il n'y a alors rien à choisir.
pub fn index(day_number: i64, size: usize) -> usize {
    if size <= 1 {
        return 0;
    }

    let size_i64 = size as i64;
    // Le reste de Rust suit le signe du dividende, comme celui de Swift : une
    // date d'avant 1970 donnerait un indice négatif sans ce repli.
    let position = (((day_number % size_i64) + size_i64) % size_i64) as usize;

    (position * step(size)) % size
}

/// Le pas d'avancement — premier avec `size`, donc générateur du cycle.
///
/// On part de 0,618 × la taille et on avance jusqu'au premier entier premier
/// avec elle. Le décalage est de quelques unités au plus, donc la dispersion
/// reste celle du nombre d'or.
pub fn step(size: usize) -> usize {
    if size <= 2 {
        return 1;
    }
    let mut step = ((size as f64 * GOLDEN_RATIO) as usize).max(1);
    while gcd(step, size) != 1 {
        step += 1;
    }
    step
}

fn gcd(a: usize, b: usize) -> usize {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        let remainder = x % y;
        x = y;
        y = remainder;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les valeurs de l'original, relevées en exécutant le Swift.
    ///
    /// Ce n'est pas une propriété qu'on vérifie ici, c'est un **accord entre
    /// deux langages**. Le témoin a été produit en compilant le vrai
    /// `DailyVerse.swift` de l'app avec un calendrier en UTC, puis en lisant
    /// ses sorties. Si ce test tombe un jour, c'est que les deux
    /// implémentations ont divergé — et le site annoncerait alors un autre
    /// verset que le téléphone du lecteur, le même matin.
    ///
    /// Régénérer le témoin : compiler `DailySelection.index` avec un
    /// `Calendar` en UTC sur les mêmes `DAYS`.
    #[test]
    fn port_matches_swift_original() {
        const DAYS: [i64; 8] = [0, 1, 2, 17, 20_678, 20_679, -1, -365];
        const WITNESS: [(usize, [usize; 8]); 3] = [
            (7, [0, 4, 1, 5, 0, 4, 3, 3]),
            (251, [0, 155, 59, 125, 71, 226, 96, 151]),
            (1000, [0, 619, 238, 523, 682, 301, 381, 65]),
        ];

        for (size, expected) in WITNESS {
            for (day, expected) in DAYS.iter().zip(expected) {
                assert_eq!(index(*day, size), expected, "vivier de {size}, jour {day}");
            }
        }

        // Le pas, relevé au même endroit.
        assert_eq!(step(7), 4);
        assert_eq!(step(251), 155);
        assert_eq!(step(1000), 619);
    }

    #[test]
    fn empty_or_single_pool_picks_nothing() {
        assert_eq!(index(20_000, 0), 0);
        assert_eq!(index(20_000, 1), 0);
    }

    #[test]
    fn step_is_always_coprime_with_size() {
        // La propriété qui garantit qu'aucun verset ne revient avant que tous
        // soient passés. Si elle tombe, le cycle se referme trop tôt.
        for size in 2..=1_000 {
            assert_eq!(gcd(step(size), size), 1, "taille {size}");
        }
    }

    #[test]
    fn no_verse_repeats_before_all_have_been_shown() {
        // Le vivier réel fait 251 versets (§12 : unités verrouillées seulement).
        let size = 251;
        let mut seen = vec![false; size];
        for day in 0..size as i64 {
            let i = index(day, size);
            assert!(!seen[i], "le verset {i} revient au jour {day}");
            seen[i] = true;
        }
        assert!(
            seen.into_iter().all(|v| v),
            "des versets n'ont jamais été vus"
        );
    }

    #[test]
    fn adjacent_days_are_far_apart_in_corpus() {
        // Le but du nombre d'or : hier et aujourd'hui ne doivent pas être deux
        // versets consécutifs du même chapitre.
        let size = 251;
        for day in 0..200 {
            let a = index(day, size) as i64;
            let b = index(day + 1, size) as i64;
            let gap = (a - b).abs().min(size as i64 - (a - b).abs());
            assert!(gap > 10, "jour {day} : écart de {gap} seulement");
        }
    }

    #[test]
    fn pre_1970_date_does_not_overflow() {
        // Personne ne consultera le site en 1969, mais un fuseau mal converti
        // peut produire un numéro négatif — et un indice négatif paniquerait.
        assert!(index(-1, 251) < 251);
        assert!(index(-100_000, 251) < 251);
    }
}
