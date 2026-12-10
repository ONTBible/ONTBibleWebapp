//! Ce que l'écran d'administration montre — et rien de plus.
//!
//! # Pourquoi ce module est si petit
//!
//! Il ne porte **que la forme de la réponse** du backend. Pas de règle, pas de
//! calcul : le site n'a aucune autorité sur les droits, il les affiche. Toute
//! la logique vit dans `backend/src/domain/droits.rs`, et la redoubler ici
//! produirait deux vérités dont l'une vieillirait en silence.
//!
//! > ==Une liste recopiée d'un dépôt voisin ne se périme pas bruyamment : elle
//! > se relit comme une mesure.==
//!
//! D'où un parti pris qui se voit dans les types ci-dessous : `nature` et
//! `droits` sont des **chaînes**, non des énumérations. Une énumération
//! obligerait ce dépôt à connaître la liste des droits du backend, donc à la
//! recopier, donc à la laisser diverger le jour où un droit s'ajoute là-bas.
//! Le site affiche ce que le serveur a répondu.

use serde::{Deserialize, Serialize};

/// Un sujet déclaré dans `ONT_DROITS`, tel que le backend le rend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SujetDuRegistre {
    /// Ce que la déclaration portait, **sans l'arobase** — c'est `nature` qui
    /// dit laquelle des deux formes c'était.
    pub sujet: String,

    /// `"nom"` ou `"identifiant"`. Chaîne libre à dessein : voir l'en-tête.
    pub nature: String,

    /// Les clés des droits portés, dans l'ordre du backend.
    pub droits: Vec<String>,

    /// Ce sujet désigne-t-il un compte réel ?
    ///
    /// `None` veut dire **« on n'a pas pu vérifier »**, pas « non ». La
    /// distinction porte tout le sens de cette colonne : afficher « ne désigne
    /// personne » parce que la table n'a pas répondu transformerait une panne
    /// en accusation, et enverrait chercher une faute de frappe qui n'existe
    /// pas.
    pub designe: Option<bool>,

    /// Le nom d'usage que porte **aujourd'hui** le compte que ce sujet désigne.
    ///
    /// C'est ce qui rend le renommage visible : le sujet est figé dans
    /// `ONT_DROITS`, le nom du compte ne l'est pas. Le backend le remplit pour
    /// une ligne `identifiant` ; pour une ligne `nom`, il vaut toujours `None`,
    /// puisque la réponse serait le sujet lui-même.
    ///
    /// `None` ne veut donc pas dire « pas de nom » mais **« rien à montrer
    /// ici »** — compte sans nom, ligne `nom`, ou table muette. `designe` porte
    /// déjà la nuance pour ce qui en a besoin.
    ///
    /// `default`, parce que le champ arrive après la page : un backend qui ne le
    /// sert pas encore doit continuer de rendre le registre, pas une erreur.
    #[serde(default)]
    pub nom_actuel: Option<String>,
}

impl SujetDuRegistre {
    /// La forme telle qu'on l'écrirait dans `ONT_DROITS` — avec l'arobase pour
    /// un nom.
    ///
    /// Sert à l'affichage : montrer `gloiiire_` sans arobase obligerait le
    /// lecteur à se rappeler laquelle des deux colonnes dit la nature. Montrer
    /// `@gloiiire_` se recopie tel quel dans la configuration.
    pub fn tel_qu_ecrit(&self) -> String {
        if self.nature == "nom" {
            format!("@{}", self.sujet)
        } else {
            self.sujet.clone()
        }
    }
}

/// La clé du droit qui ouvre l'écran d'administration, telle que le backend
/// la sert dans `GET /droits`.
///
/// **Une clé et non une liste** : l'en-tête de ce module refuse de recopier
/// l'énumération du backend. Une clé est le contrat — `Droit::cle()` le dit
/// là-bas, « on ne renomme pas une clé sans casser les apps déjà
/// installées » —, et c'est la seule dont la page « Vous » a besoin.
pub const CLE_ADMINISTRATION: &str = "administration";

/// Ces droits ouvrent-ils l'écran d'administration ?
pub fn peut_administrer(droits: &[String]) -> bool {
    droits.iter().any(|d| d == CLE_ADMINISTRATION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seul_le_droit_d_administration_ouvre_l_ecran() {
        let atelier = vec!["atelier".to_string()];
        let les_deux = vec!["atelier".to_string(), "administration".to_string()];
        assert!(!peut_administrer(&[]));
        assert!(!peut_administrer(&atelier));
        assert!(peut_administrer(&les_deux));
    }

    #[test]
    fn une_reponse_sans_nom_actuel_se_lit_encore() {
        let brut = r#"{"sujet":"gloiiire_","nature":"nom","droits":["atelier"],"designe":true}"#;
        let sujet: SujetDuRegistre = serde_json::from_str(brut).expect("réponse d'avant le champ");
        assert_eq!(sujet.nom_actuel, None);
    }

    #[test]
    fn le_nom_actuel_est_lu_quand_le_backend_le_sert() {
        let brut = r#"{"sujet":"edcd7cb1","nature":"identifiant","droits":["administration"],"designe":true,"nom_actuel":"gloiiire_"}"#;
        let sujet: SujetDuRegistre = serde_json::from_str(brut).expect("réponse avec le champ");
        assert_eq!(sujet.nom_actuel.as_deref(), Some("gloiiire_"));
    }
}
