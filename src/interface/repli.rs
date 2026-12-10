//! Le repli de la barre latérale, retenu d'une visite à l'autre.
//!
//! ## Pourquoi une clé à part, et non un champ de `ont.lecture`
//!
//! `ont.lecture` porte les sept réglages du texte — les gloses, la fonte,
//! l'interligne. Le repli n'en est pas un : il ne change rien à ce qu'on lit,
//! seulement à la place dont on dispose pour le lire.
//!
//! Et la raison pratique pèse autant que la raison de fond : des réglages se
//! perdent sans conséquence, une disposition se perd une fois et se remarque.
//! C'est l'argument qui avait déjà séparé `ont.position` de `ont.lecture`.
//!
//! ## Ce que l'app fait, et qu'on reprend
//!
//! Sur iPad, `TabView(.sidebarAdaptable)` est **un seul composant à deux
//! formes** : la barre dépliée, ou une capsule d'onglets flottante en haut.
//! Un bouton bascule de l'une à l'autre, et la liste se recentre **pendant**
//! la transformation, pas après.
//!
//! ==Ce n'est pas une barre qui disparaît : c'est la même navigation, pliée.==
//! D'où un seul état booléen et deux rendus, plutôt que deux composants qu'il
//! faudrait tenir d'accord.

use serde::{Deserialize, Serialize};

/// La barre est-elle dépliée ou pliée ?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Repli {
    /// La barre occupe sa colonne — c'est le défaut, et celui de l'app.
    #[default]
    Deploye,
    /// La navigation tient dans une capsule flottante, en haut.
    Replie,
}

impl Repli {
    /// L'attribut posé sur la racine du document.
    ///
    /// `None` quand la barre est dépliée : un attribut absent vaut le défaut,
    /// et laisser `data-barre="deploye"` traîner dirait « ce lecteur a choisi
    /// de déplier », ce qui est faux tant qu'il n'a rien touché.
    pub fn attribut(self) -> Option<&'static str> {
        match self {
            Repli::Deploye => None,
            Repli::Replie => Some("repliee"),
        }
    }

    /// L'autre état, pour le bouton.
    pub fn bascule(self) -> Self {
        match self {
            Repli::Deploye => Repli::Replie,
            Repli::Replie => Repli::Deploye,
        }
    }
}

const CLE: &str = "ont.barre";

#[cfg(feature = "hydrate")]
fn stockage() -> Option<web_sys::Storage> {
    // Même garde que `position` et `ouverture` : un stockage refusé n'est pas
    // une panne. Sans lui, la barre se redéplie à chaque visite — désagréable,
    // pas cassé.
    web_sys::window()?.local_storage().ok().flatten()
}

/// Ce que le lecteur a retenu, ou le défaut.
pub fn lire() -> Repli {
    #[cfg(feature = "hydrate")]
    {
        let Some(brut) = stockage().and_then(|s| s.get_item(CLE).ok().flatten()) else {
            return Repli::Deploye;
        };
        // Une valeur illisible vaut « pas encore choisi ». C'est le repli des
        // trois autres clés du site, et il évite qu'un format changé ne laisse
        // un lecteur devant une barre qu'il ne sait plus déplier.
        serde_json::from_str(&brut).unwrap_or_default()
    }
    #[cfg(not(feature = "hydrate"))]
    Repli::Deploye
}

/// Retenir le choix.
pub fn ecrire(repli: Repli) {
    #[cfg(feature = "hydrate")]
    if let Some(s) = stockage() {
        if let Ok(brut) = serde_json::to_string(&repli) {
            let _ = s.set_item(CLE, &brut);
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = repli;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_defaut_est_la_barre_depliee() {
        // C'est le défaut de l'app, et celui qu'un lecteur neuf doit voir :
        // une navigation visible se découvre, une navigation pliée s'apprend.
        assert_eq!(Repli::default(), Repli::Deploye);
    }

    #[test]
    fn la_bascule_fait_l_aller_et_le_retour() {
        assert_eq!(Repli::Deploye.bascule(), Repli::Replie);
        assert_eq!(Repli::Replie.bascule(), Repli::Deploye);
        assert_eq!(Repli::Deploye.bascule().bascule(), Repli::Deploye);
    }

    #[test]
    fn seul_le_repli_pose_un_attribut() {
        // Un attribut absent vaut le défaut. Le poser quand même ferait croire
        // à un choix là où il n'y en a pas — et c'est ce que `data-theme`
        // évite déjà de son côté.
        assert_eq!(Repli::Deploye.attribut(), None);
        assert_eq!(Repli::Replie.attribut(), Some("repliee"));
    }

    #[test]
    fn la_serialisation_traverse_un_aller_retour() {
        for etat in [Repli::Deploye, Repli::Replie] {
            let brut = serde_json::to_string(&etat).expect("sérialisable");
            let relu: Repli = serde_json::from_str(&brut).expect("relisible");
            assert_eq!(relu, etat, "{brut}");
        }
    }

    #[test]
    fn une_valeur_illisible_rend_le_defaut() {
        let relu: Repli = serde_json::from_str("\"nimportequoi\"").unwrap_or_default();
        assert_eq!(relu, Repli::Deploye);
    }
}
