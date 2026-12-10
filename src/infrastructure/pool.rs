//! Le vivier, embarqué dans le binaire.
//!
//! ## Pourquoi embarqué, et non lu à l'exécution
//!
//! Le site tourne en Lambda. Un fichier lu au démarrage s'ajoute au démarrage
//! à froid, déjà mesuré à ~450 ms ; 58 Ko dans le binaire ne coûtent rien et
//! ne peuvent pas manquer à l'appel. Un vivier absent en production serait une
//! page d'accueil muette, découverte par un lecteur avant nous.
//!
//! ## Pourquoi le fichier du dépôt voisin, et non une copie
//!
//! `daily.json` est produit par le pipeline de `ONTBibleApp`. Le copier ici
//! créerait une seconde vérité : le jour où le pipeline change sa règle
//! éditoriale — la longueur retenue, l'exclusion des brouillons — le site
//! garderait l'ancienne, et annoncerait un autre verset que l'app.
//!
//! On le lit donc **là où il est**, à la compilation. Si le dépôt voisin
//! manque, la compilation échoue avec le chemin en clair. C'est le
//! comportement voulu : mieux vaut un build qui refuse qu'un site qui ment.
//!
//! Le jour où le site se déploiera sans ce voisin, la sortie est connue :
//! `ONTBibleApp` publie `dist/` comme artefact de version, et un script le
//! récupère avant la compilation. Le chemin devient une variable, rien de
//! plus.

use ont::schema as pipeline;

use crate::application::ports::Pool;
use crate::domain::pool::DailyVerse;

const SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ONTBibleApp/dist/daily.json"
));

// La forme du fichier vient de `ont::schema::DailyFile`, et n'est plus
// redécrite ici.
//
// Ses noms de champs font une lettre — `b`, `c`, `n`, `r`, `t` — parce qu'ils
// sont répétés 251 fois et que ce fichier voyage aussi dans un widget iOS. Ils
// s'arrêtent au bord de cette fonction : le domaine nomme les choses en clair,
// et c'est cette conversion qui l'en protège.

pub struct EmbeddedPool {
    verses: Vec<DailyVerse>,
}

impl EmbeddedPool {
    /// Analyse le vivier.
    ///
    /// À faire une fois, au démarrage : la racine de composition le garde et
    /// le prête. Le refaire à chaque requête coûterait l'analyse de 58 Ko de
    /// JSON pour un résultat identique.
    pub fn load() -> Result<Self, serde_json::Error> {
        let file: pipeline::DailyFile = serde_json::from_str(SOURCE)?;
        Ok(Self {
            verses: file
                .verses
                .into_iter()
                .map(|l| DailyVerse {
                    book: l.b,
                    unit: l.c,
                    number: l.n,
                    cross_reference: l.r,
                    text: l.t,
                })
                .collect(),
        })
    }
}

impl Pool for EmbeddedPool {
    fn verses(&self) -> &[DailyVerse] {
        &self.verses
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_can_be_read() {
        let pool = EmbeddedPool::load().expect("daily.json illisible");
        let verses = pool.verses();

        // Le pipeline en produit 251 — unités verrouillées seulement. Le
        // nombre bougera à chaque verrouillage ; ce qui ne doit jamais bouger,
        // c'est qu'il y en ait.
        assert!(!verses.is_empty(), "vivier vide");

        // Aucun champ vide : un renvoi manquant donnerait une carte sans
        // référence, et un lien mort.
        for v in verses {
            assert!(!v.book.is_empty() && !v.unit.is_empty(), "{v:?}");
            assert!(!v.cross_reference.is_empty() && !v.text.is_empty(), "{v:?}");
            assert!(v.number >= 1, "{v:?}");
        }
    }

    #[test]
    fn pool_order_is_the_files_order() {
        // Le choix du verset est un indice dans ce tableau. Le trier, le
        // dédupliquer ou le filtrer ici ferait diverger le site de l'app sans
        // qu'aucun test de l'un ou de l'autre ne s'en aperçoive.
        let pool = EmbeddedPool::load().unwrap();
        let file: pipeline::DailyFile = serde_json::from_str(SOURCE).unwrap();
        assert_eq!(pool.verses().len(), file.verses.len());
        assert_eq!(pool.verses()[0].cross_reference, file.verses[0].r);
    }
}
