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
pub enum Collapse {
    /// La barre occupe sa colonne — c'est le défaut, et celui de l'app.
    #[default]
    #[serde(rename = "deploye")]
    Expanded,
    /// La navigation tient dans une capsule flottante, en haut.
    #[serde(rename = "replie")]
    Collapsed,
}

impl Collapse {
    /// L'attribut posé sur la racine du document.
    ///
    /// `None` quand la barre est dépliée : un attribut absent vaut le défaut,
    /// et laisser `data-barre="deploye"` traîner dirait « ce lecteur a choisi
    /// de déplier », ce qui est faux tant qu'il n'a rien touché.
    pub fn attribute(self) -> Option<&'static str> {
        match self {
            Collapse::Expanded => None,
            Collapse::Collapsed => Some("repliee"),
        }
    }

    /// L'autre état, pour le bouton.
    pub fn toggled(self) -> Self {
        match self {
            Collapse::Expanded => Collapse::Collapsed,
            Collapse::Collapsed => Collapse::Expanded,
        }
    }
}

// Read and written only in the browser; the server build sees it unused.
#[cfg(feature = "hydrate")]
const KEY: &str = "ont.barre";

#[cfg(feature = "hydrate")]
fn storage() -> Option<web_sys::Storage> {
    // Même garde que `position` et `opening` : un stockage refusé n'est pas
    // une panne. Sans lui, la barre se redéplie à chaque visite — désagréable,
    // pas cassé.
    web_sys::window()?.local_storage().ok().flatten()
}

/// Ce que le lecteur a retenu, ou le défaut.
pub fn read() -> Collapse {
    #[cfg(feature = "hydrate")]
    {
        let Some(raw) = storage().and_then(|s| s.get_item(KEY).ok().flatten()) else {
            return Collapse::Expanded;
        };
        // Une valeur illisible vaut « pas encore choisi ». C'est le repli des
        // trois autres clés du site, et il évite qu'un format changé ne laisse
        // un lecteur devant une barre qu'il ne sait plus déplier.
        serde_json::from_str(&raw).unwrap_or_default()
    }
    #[cfg(not(feature = "hydrate"))]
    Collapse::Expanded
}

/// Retenir le choix.
pub fn write(fallback: Collapse) {
    #[cfg(feature = "hydrate")]
    if let Some(s) = storage() {
        if let Ok(raw) = serde_json::to_string(&fallback) {
            let _ = s.set_item(KEY, &raw);
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = fallback;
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
pub const MIN_WIDTH: u32 = 220;
pub const MAX_WIDTH: u32 = 420;
pub const DEFAULT_WIDTH: u32 = 280;

/// Une clé à part et non un champ de `ont.barre` : le repli et la largeur
/// sont deux choix, et un format changé de l'un ne doit pas effacer l'autre.
#[cfg(feature = "hydrate")]
const WIDTH_KEY: &str = "ont.barre.largeur";

/// Ramener une position de pointeur à une largeur permise.
///
/// Arrondie au pixel : un nombre à virgule retenu dans le stockage se
/// relirait sans fin avec sa queue de décimales, et deux largeurs égales à
/// l'œil cesseraient de l'être pour le code.
pub fn clamp(px: f64) -> u32 {
    if !px.is_finite() {
        return DEFAULT_WIDTH;
    }
    (px.round() as i64).clamp(MIN_WIDTH as i64, MAX_WIDTH as i64) as u32
}

/// La largeur retenue, si le lecteur en a choisi une — et si elle est
/// encore permise. Une valeur hors bornes vaut « pas encore choisie » : les
/// bornes peuvent bouger, et une barre retenue à 600 ne doit pas revenir.
pub fn read_width() -> Option<u32> {
    #[cfg(feature = "hydrate")]
    {
        let raw = storage()?.get_item(WIDTH_KEY).ok().flatten()?;
        let n: u32 = raw.trim().parse().ok()?;
        (MIN_WIDTH..=MAX_WIDTH).contains(&n).then_some(n)
    }
    #[cfg(not(feature = "hydrate"))]
    None
}

/// Retenir la largeur.
pub fn write_width(px: u32) {
    #[cfg(feature = "hydrate")]
    if let Some(s) = storage() {
        let _ = s.set_item(WIDTH_KEY, &clamp(f64::from(px)).to_string());
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = px;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_the_expanded_sidebar() {
        // C'est le défaut de l'app, et celui qu'un lecteur neuf doit voir :
        // une navigation visible se découvre, une navigation pliée s'apprend.
        assert_eq!(Collapse::default(), Collapse::Expanded);
    }

    #[test]
    fn toggle_round_trips() {
        assert_eq!(Collapse::Expanded.toggled(), Collapse::Collapsed);
        assert_eq!(Collapse::Collapsed.toggled(), Collapse::Expanded);
        assert_eq!(Collapse::Expanded.toggled().toggled(), Collapse::Expanded);
    }

    #[test]
    fn only_fallback_sets_an_attribute() {
        // Un attribut absent vaut le défaut. Le poser quand même ferait croire
        // à un choix là où il n'y en a pas — et c'est ce que `data-theme`
        // évite déjà de son côté.
        assert_eq!(Collapse::Expanded.attribute(), None);
        assert_eq!(Collapse::Collapsed.attribute(), Some("repliee"));
    }

    #[test]
    fn serialization_survives_a_round_trip() {
        for state in [Collapse::Expanded, Collapse::Collapsed] {
            let raw = serde_json::to_string(&state).expect("sérialisable");
            let reread: Collapse = serde_json::from_str(&raw).expect("relisible");
            assert_eq!(reread, state, "{raw}");
        }
    }

    #[test]
    fn unreadable_value_yields_default() {
        let reread: Collapse = serde_json::from_str("\"nimportequoi\"").unwrap_or_default();
        assert_eq!(reread, Collapse::Expanded);
    }

    #[test]
    fn width_is_bounded_at_both_ends() {
        assert_eq!(clamp(100.0), MIN_WIDTH);
        assert_eq!(clamp(9_999.0), MAX_WIDTH);
        assert_eq!(clamp(300.0), 300);
    }

    #[test]
    fn width_rounds_to_pixel() {
        assert_eq!(clamp(300.4), 300);
        assert_eq!(clamp(300.6), 301);
    }

    /// Un pointeur peut rendre une coordonnée absurde — hors de la fenêtre,
    /// ou `NaN` d'un événement synthétique. La barre ne doit jamais en hériter.
    #[test]
    fn absurd_width_falls_back_to_default() {
        assert_eq!(clamp(f64::NAN), DEFAULT_WIDTH);
        assert_eq!(clamp(f64::INFINITY), DEFAULT_WIDTH);
        assert_eq!(clamp(-50.0), MIN_WIDTH);
    }

    #[test]
    fn default_is_within_bounds() {
        assert!((MIN_WIDTH..=MAX_WIDTH).contains(&DEFAULT_WIDTH));
    }
}
