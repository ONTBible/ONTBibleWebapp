//! Les raccourcis clavier de l'app macOS, sur le site.
//!
//! ## D'où vient la table
//!
//! Des menus de l'app (`ONTMacApp.swift`, `.commands`), pas d'une invention :
//! un lecteur qui passe du Mac au site doit retrouver les mêmes gestes. Demandé
//! par l'auteur le 10 décembre 2026 — « cmd+, … cmd+1, cmd+2 pour les tabs,
//! cmd+k pour la search ».
//!
//! ⌘K n'est pas dans l'app : c'est une demande de l'auteur pour le site, et
//! l'écart est signalé à la session macOS.
//!
//! ## Ce qu'on ne prend pas au navigateur
//!
//! ⌘= ⌘− ⌘0 et ⌘[ : le navigateur les fait déjà, et exactement comme l'app —
//! son zoom est la taille de l'interface, son retour est « Revenir ». ⌘B attend
//! le repli de la barre latérale, qui n'existe pas encore sur le site.
//!
//! ## Pourquoi la touche physique et non le caractère
//!
//! Sur un clavier AZERTY, ⌘1 envoie « & » ; avec ⌥, macOS change la lettre
//! (⌥F donne « ƒ »). Les chiffres et les combinaisons à ⌥ se lisent donc dans
//! `KeyboardEvent.code` — la touche, quelle que soit la disposition. La
//! virgule, le plus et le moins, eux, se lisent dans le caractère : c'est lui
//! que l'app déclare (`","`), et il ne tombe pas au même endroit selon le
//! clavier.
//!
//! ## Ce qu'un navigateur garde pour lui
//!
//! Dans un onglet, ⌘1 à ⌘9 changent d'onglet, ⌘, ouvre les réglages du
//! navigateur, ⇧⌘T rouvre un onglet fermé : selon le navigateur, la page ne les
//! reçoit pas. Dans la webapp installée, il n'y a plus d'onglets, et ils
//! arrivent. On écoute tout et on laisse le navigateur trancher — un raccourci
//! qu'il garde ne casse rien, il ne fait simplement pas le nôtre.

/// Ce qu'un raccourci demande.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raccourci {
    Reprendre,
    Qahal,
    Bible,
    Lexique,
    Chuqqot,
    Compte,
    Rechercher,
    Gloses,
    Niveau3,
    Francais,
    Continu,
    Coupure,
    AgrandirLeTexte,
    ReduireLeTexte,
    ThemeSuivant,
    FonteSuivante,
}

/// La table de l'app, lue depuis une frappe.
///
/// `code` est la touche physique (`Digit1`, `KeyF`), `touche` le caractère
/// produit. Rend `None` pour tout ce qui n'est pas à nous — et c'est le cas
/// le plus courant : on ne retient la frappe que si elle est dans la table.
pub fn classer(
    commande: bool,
    option: bool,
    majuscule: bool,
    controle: bool,
    code: &str,
    touche: &str,
) -> Option<Raccourci> {
    use Raccourci::*;
    if !commande || controle {
        return None;
    }
    match (option, majuscule) {
        (false, false) => match code {
            "Digit1" => Some(Reprendre),
            "Digit2" => Some(Qahal),
            "Digit3" => Some(Bible),
            "Digit4" => Some(Lexique),
            "Digit5" => Some(Chuqqot),
            "KeyK" => Some(Rechercher),
            _ if touche == "," => Some(Compte),
            _ => None,
        },
        (true, false) => match code {
            "Digit2" => Some(Gloses),
            "Digit3" => Some(Niveau3),
            "KeyF" => Some(Francais),
            "KeyV" => Some(Continu),
            "KeyC" => Some(Coupure),
            "KeyP" => Some(FonteSuivante),
            _ => None,
        },
        (false, true) => match (code, touche) {
            (_, "+" | "=") => Some(AgrandirLeTexte),
            (_, "-" | "_") => Some(ReduireLeTexte),
            ("KeyT", _) => Some(ThemeSuivant),
            _ => None,
        },
        (true, true) => None,
    }
}

/// Écoute le clavier pour toute la session. À appeler une fois, dans `App`.
///
/// Une fonction et non un composant, pour la raison que `defilement.rs` a
/// payée : un composant qui ne rend rien occupe quand même une place dans le
/// comptage des marqueurs d'hydratation.
pub fn ecouter_le_clavier() {
    #[cfg(feature = "hydrate")]
    {
        use crate::domaine::chemins;
        use crate::domaine::lecture::{Fonte, Theme};
        use leptos::prelude::*;

        let prefs = crate::interface::design::fournir_preferences();
        let naviguer = leptos_router::hooks::use_navigate();

        let _ = window_event_listener(leptos::ev::keydown, move |ev| {
            if ev.repeat() {
                return;
            }
            let Some(raccourci) = classer(
                ev.meta_key(),
                ev.alt_key(),
                ev.shift_key(),
                ev.ctrl_key(),
                &ev.code(),
                &ev.key(),
            ) else {
                return;
            };
            ev.prevent_default();

            let arbre = crate::interface::arbre::arbre_maintenant();
            let aller = |chemin: String| naviguer(&chemin, Default::default());
            let suivant = |i: usize, n: usize| (i + 1) % n;

            match raccourci {
                Raccourci::Reprendre => aller(match crate::interface::position::lire() {
                    Some(p) => chemins::unite_au_verset(
                        arbre,
                        &p.book_id,
                        &p.chapter_id,
                        &p.verse.to_string(),
                    ),
                    None => chemins::bible(arbre),
                }),
                Raccourci::Qahal => aller(chemins::qahal(arbre)),
                Raccourci::Bible => aller(chemins::bible(arbre)),
                Raccourci::Lexique => aller(chemins::lexique(arbre)),
                Raccourci::Chuqqot => aller(chemins::chuqqot(arbre)),
                Raccourci::Compte => aller(chemins::compte(arbre)),
                Raccourci::Rechercher => aller(chemins::rechercher(arbre)),
                Raccourci::Gloses => prefs.update(|p| p.gloses = !p.gloses),
                Raccourci::Niveau3 => prefs.update(|p| p.niveau_3 = !p.niveau_3),
                Raccourci::Francais => prefs.update(|p| p.francais = !p.francais),
                Raccourci::Continu => prefs.update(|p| p.continu = !p.continu),
                Raccourci::Coupure => prefs.update(|p| p.coupure = !p.coupure),
                Raccourci::AgrandirLeTexte => prefs.update(|p| {
                    p.corps = (p.corps + 1).min(Theme::CORPS_MAXIMUM);
                }),
                Raccourci::ReduireLeTexte => prefs.update(|p| {
                    p.corps = p.corps.saturating_sub(1).max(Theme::CORPS_MINIMUM);
                }),
                Raccourci::ThemeSuivant => prefs.update(|p| {
                    let i = Theme::TOUS.iter().position(|t| *t == p.theme).unwrap_or(0);
                    p.theme = Theme::TOUS[suivant(i, Theme::TOUS.len())];
                }),
                Raccourci::FonteSuivante => prefs.update(|p| {
                    let i = Fonte::TOUTES
                        .iter()
                        .position(|f| *f == p.fonte)
                        .unwrap_or(0);
                    p.fonte = Fonte::TOUTES[suivant(i, Fonte::TOUTES.len())];
                }),
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Raccourci::*;

    fn cmd(code: &str, touche: &str) -> Option<Raccourci> {
        classer(true, false, false, false, code, touche)
    }

    /// La table de l'app, ligne à ligne. Sur AZERTY, ⌘1 envoie « & » : c'est
    /// la touche qui décide, et l'épreuve le passe exprès.
    #[test]
    fn les_onglets_suivent_l_app_quel_que_soit_le_clavier() {
        assert_eq!(cmd("Digit1", "&"), Some(Reprendre));
        assert_eq!(cmd("Digit2", "é"), Some(Qahal));
        assert_eq!(cmd("Digit3", "\""), Some(Bible));
        assert_eq!(cmd("Digit4", "'"), Some(Lexique));
        assert_eq!(cmd("Digit5", "("), Some(Chuqqot));
        assert_eq!(
            cmd("KeyM", ","),
            Some(Compte),
            "⌘, sur AZERTY : la virgule est sur la touche M"
        );
        assert_eq!(cmd("Comma", ","), Some(Compte));
        assert_eq!(cmd("KeyK", "k"), Some(Rechercher));
    }

    #[test]
    fn option_lit_la_touche_et_non_la_lettre_transformee() {
        let opt = |code, touche| classer(true, true, false, false, code, touche);
        assert_eq!(opt("KeyF", "ƒ"), Some(Francais));
        assert_eq!(opt("Digit2", "™"), Some(Gloses));
        assert_eq!(opt("KeyP", "π"), Some(FonteSuivante));
    }

    #[test]
    fn on_laisse_au_navigateur_ce_qu_il_fait_deja() {
        assert_eq!(
            cmd("Equal", "="),
            None,
            "⌘= est le zoom, donc la taille de l'interface"
        );
        assert_eq!(cmd("Minus", "-"), None);
        assert_eq!(cmd("Digit0", "à"), None);
        assert_eq!(cmd("BracketLeft", "["), None, "⌘[ est déjà « Revenir »");
        assert_eq!(
            classer(false, false, false, false, "Digit1", "1"),
            None,
            "sans ⌘"
        );
        assert_eq!(
            classer(true, false, false, true, "Digit1", "1"),
            None,
            "⌃⌘ n'est pas à nous"
        );
    }

    #[test]
    fn majuscule_regle_le_corps_et_le_theme() {
        let maj = |code, touche| classer(true, false, true, false, code, touche);
        assert_eq!(maj("Equal", "+"), Some(AgrandirLeTexte));
        assert_eq!(
            maj("Slash", "+"),
            Some(AgrandirLeTexte),
            "le + d'AZERTY n'est pas sur la touche ="
        );
        assert_eq!(maj("Minus", "_"), Some(ReduireLeTexte));
        assert_eq!(maj("KeyT", "T"), Some(ThemeSuivant));
    }
}
