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
