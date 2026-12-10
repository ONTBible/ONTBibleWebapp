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
//! `rights` sont des **chaînes**, non des énumérations. Une énumération
//! obligerait ce dépôt à connaître la liste des droits du backend, donc à la
//! recopier, donc à la laisser diverger le jour où un droit s'ajoute là-bas.
//! Le site affiche ce que le serveur a répondu.

use serde::{Deserialize, Serialize};

/// Un sujet déclaré dans `ONT_DROITS`, tel que le backend le rend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistrySubject {
    /// Ce que la déclaration portait, **sans l'arobase** — c'est `nature` qui
    /// dit laquelle des deux formes c'était.
    #[serde(rename = "sujet")]
    pub subject: String,

    /// `"nom"` ou `"identifiant"`. Chaîne libre à dessein : voir l'en-tête.
    pub nature: String,

    /// Les clés des droits portés, dans l'ordre du backend.
    #[serde(rename = "droits")]
    pub rights: Vec<String>,

    /// Ce sujet désigne-t-il un compte réel ?
    ///
    /// `None` veut dire **« on n'a pas pu vérifier »**, pas « non ». La
    /// distinction porte tout le sens de cette colonne : afficher « ne désigne
    /// personne » parce que la table n'a pas répondu transformerait une panne
    /// en accusation, et enverrait chercher une faute de frappe qui n'existe
    /// pas.
    #[serde(rename = "designe")]
    pub designated: Option<bool>,

    /// Le nom d'usage que porte **aujourd'hui** le compte que ce sujet désigne.
    ///
    /// C'est ce qui rend le renommage visible : le sujet est figé dans
    /// `ONT_DROITS`, le nom du compte ne l'est pas. Le backend le remplit pour
    /// une ligne `id` ; pour une ligne `name`, il vaut toujours `None`,
    /// puisque la réponse serait le sujet lui-même.
    ///
    /// `None` ne veut donc pas dire « pas de nom » mais **« rien à montrer
    /// ici »** — compte sans nom, ligne `name`, ou table muette. `designated` porte
    /// déjà la nuance pour ce qui en a besoin.
    ///
    /// `default`, parce que le champ arrive après la page : un backend qui ne le
    /// sert pas encore doit continuer de rendre le registre, pas une erreur.
    #[serde(default)]
    #[serde(rename = "nom_actuel")]
    pub current_name: Option<String>,
}

impl RegistrySubject {
    /// La forme telle qu'on l'écrirait dans `ONT_DROITS` — avec l'arobase pour
    /// un nom.
    ///
    /// Sert à l'affichage : montrer `gloiiire_` sans arobase obligerait le
    /// lecteur à se rappeler laquelle des deux colonnes dit la nature. Montrer
    /// `@gloiiire_` se recopie tel quel dans la configuration.
    pub fn as_written(&self) -> String {
        if self.nature == "nom" {
            format!("@{}", self.subject)
        } else {
            self.subject.clone()
        }
    }
}

/// La clé du droit qui ouvre l'écran d'administration, telle que le backend
/// la sert dans `GET /droits`.
///
/// **Une clé et non une liste** : l'en-tête de ce module refuse de recopier
/// l'énumération du backend. Une clé est le contrat — `Droit::key()` le dit
/// là-bas, « on ne renomme pas une clé sans casser les apps déjà
/// installées » —, et c'est la seule dont la page « Vous » a besoin.
pub const ADMINISTRATION_KEY: &str = "administration";

/// Ces droits ouvrent-ils l'écran d'administration ?
pub fn can_administer(rights: &[String]) -> bool {
    rights.iter().any(|d| d == ADMINISTRATION_KEY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_admin_right_opens_screen() {
        let workshop = vec!["atelier".to_string()];
        let both = vec!["atelier".to_string(), "administration".to_string()];
        assert!(!can_administer(&[]));
        assert!(!can_administer(&workshop));
        assert!(can_administer(&both));
    }

    #[test]
    fn response_without_current_name_still_reads() {
        let raw = r#"{"sujet":"gloiiire_","nature":"nom","droits":["atelier"],"designe":true}"#;
        let subject: RegistrySubject = serde_json::from_str(raw).expect("réponse d'avant le champ");
        assert_eq!(subject.current_name, None);
    }

    #[test]
    fn current_name_is_read_when_backend_serves_it() {
        let raw = r#"{"sujet":"edcd7cb1","nature":"identifiant","droits":["administration"],"designe":true,"nom_actuel":"gloiiire_"}"#;
        let subject: RegistrySubject = serde_json::from_str(raw).expect("réponse avec le champ");
        assert_eq!(subject.current_name.as_deref(), Some("gloiiire_"));
    }
}
