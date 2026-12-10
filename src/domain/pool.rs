//! Le vivier du verset du jour.
//!
//! Le type est **plat** — pas d'arbre d'inline, seulement le corps de la
//! traduction. C'est un choix de l'app, repris ici : un verset du jour se lit
//! d'une traite, et les gloses de l'ONT font parfois quarante mots.
//!
//! Le vivier ne retient que les **unités verrouillées** (§12) : un brouillon
//! ne fait pas référence. C'est le pipeline qui applique cette règle, pas
//! l'affichage — sinon elle finirait appliquée à deux endroits sur trois.

/// Un verset du vivier quotidien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyVerse {
    pub book: String,
    pub unit: String,
    pub number: u32,
    /// Le renvoi affichable — « Bereshit 1:1 ».
    pub cross_reference: String,
    /// Le corps de la traduction, sans gloses ni translittérations.
    pub text: String,
}

impl DailyVerse {
    /// Le lien vers le passage, dans la liseuse.
    ///
    /// Le segment de langue est délibéré (§4) : il épargne une migration le
    /// jour d'une édition anglaise, et il ne coûte que trois caractères.
    pub fn path(&self) -> String {
        crate::domain::paths::unit_path_with_verses(
            crate::domain::reading::Tree::CANONICAL,
            &self.book,
            &self.unit,
            &self.number.to_string(),
        )
    }
}
