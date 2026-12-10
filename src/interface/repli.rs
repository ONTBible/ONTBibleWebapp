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

// ─────────────────────────── la largeur de la barre ──────────────────────────

/// **La barre se redimensionne en tirant son bord**, demandé par Gloire le
/// 10 décembre 2026 : « je veux pouvoir resize la largeur de la sidebar moi-même
/// comme sur iPadOS ».
///
/// Le défaut est la largeur que l'iPad pose, **280 pt**, mesurée le même jour.
/// Les bornes ne sont pas celles d'iPadOS — elles ne se mesurent pas sans
/// tirer le bord à la main, et `.sidebarAdaptable` ne les déclare nulle part.
/// Elles sont choisies pour le contenu :
///
/// - **220 px** : « Chazon Avraham » et « Sefar Gibbaraya » tiennent encore
///   entiers ; en dessous, les livres se tronquent l'un après l'autre et la
///   barre cesse de servir de sommaire ;
/// - **420 px** : « Toledot Adam ve-Chavah », le plus long titre du corpus,
///   s'y lit sans troncature, avec de la marge. Au-delà, la barre prend la
///   place du texte qu'elle sert.
pub const LARGEUR_MINIMALE: u32 = 220;
pub const LARGEUR_MAXIMALE: u32 = 420;
pub const LARGEUR_PAR_DEFAUT: u32 = 280;

/// Une clé à part et non un champ de `ont.barre` : le repli et la largeur
/// sont deux choix, et un format changé de l'un ne doit pas effacer l'autre.
const CLE_LARGEUR: &str = "ont.barre.largeur";

/// Ramener une position de pointeur à une largeur permise.
///
/// Arrondie au pixel : un nombre à virgule retenu dans le stockage se
/// relirait sans fin avec sa queue de décimales, et deux largeurs égales à
/// l'œil cesseraient de l'être pour le code.
pub fn borner(px: f64) -> u32 {
    if !px.is_finite() {
        return LARGEUR_PAR_DEFAUT;
    }
    (px.round() as i64).clamp(LARGEUR_MINIMALE as i64, LARGEUR_MAXIMALE as i64) as u32
}

/// La largeur retenue, si le lecteur en a choisi une — et si elle est
/// encore permise. Une valeur hors bornes vaut « pas encore choisie » : les
/// bornes peuvent bouger, et une barre retenue à 600 ne doit pas revenir.
pub fn lire_largeur() -> Option<u32> {
    #[cfg(feature = "hydrate")]
    {
        let brut = stockage()?.get_item(CLE_LARGEUR).ok().flatten()?;
        let n: u32 = brut.trim().parse().ok()?;
        (LARGEUR_MINIMALE..=LARGEUR_MAXIMALE)
            .contains(&n)
            .then_some(n)
    }
    #[cfg(not(feature = "hydrate"))]
    None
}

/// Retenir la largeur.
pub fn ecrire_largeur(px: u32) {
    #[cfg(feature = "hydrate")]
    if let Some(s) = stockage() {
        let _ = s.set_item(CLE_LARGEUR, &borner(f64::from(px)).to_string());
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = px;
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

    #[test]
    fn une_largeur_se_borne_aux_deux_bouts() {
        assert_eq!(borner(100.0), LARGEUR_MINIMALE);
        assert_eq!(borner(9_999.0), LARGEUR_MAXIMALE);
        assert_eq!(borner(300.0), 300);
    }

    #[test]
    fn une_largeur_s_arrondit_au_pixel() {
        assert_eq!(borner(300.4), 300);
        assert_eq!(borner(300.6), 301);
    }

    /// Un pointeur peut rendre une coordonnée absurde — hors de la fenêtre,
    /// ou `NaN` d'un événement synthétique. La barre ne doit jamais en hériter.
    #[test]
    fn une_largeur_absurde_retombe_sur_le_defaut() {
        assert_eq!(borner(f64::NAN), LARGEUR_PAR_DEFAUT);
        assert_eq!(borner(f64::INFINITY), LARGEUR_PAR_DEFAUT);
        assert_eq!(borner(-50.0), LARGEUR_MINIMALE);
    }

    #[test]
    fn le_defaut_est_dans_les_bornes() {
        assert!((LARGEUR_MINIMALE..=LARGEUR_MAXIMALE).contains(&LARGEUR_PAR_DEFAUT));
    }
}
