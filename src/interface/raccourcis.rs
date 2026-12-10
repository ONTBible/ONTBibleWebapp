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

/// **Ce que le site lit du code de l'app est un contrat, et il se garde.**
///
/// Relevé par la session macOS le 10 décembre 2026 : chaque lecture que le
/// site fait de l'app transforme un réglage en contrat, et un contrat qu'aucun
/// contrôle ne garde se brise en silence. Ces épreuves lisent le Swift — la CI
/// clone l'app à côté du site, comme elle le fait pour `dist/` — et refusent
/// toute divergence. Elles rougissent **ici**, au prochain `cargo test`, au
/// lieu d'attendre qu'un lecteur remarque qu'un raccourci ne fait plus la même
/// chose des deux côtés.
#[cfg(test)]
mod contrat_avec_l_app {
    use std::path::PathBuf;

    fn source(chemin: &str) -> String {
        let fichier = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../ONTBibleApp/app")
            .join(chemin);
        std::fs::read_to_string(&fichier).unwrap_or_else(|e| {
            panic!(
                "{} est illisible ({e}). Le site lit l'app à côté de lui, comme pour dist/.",
                fichier.display()
            )
        })
    }

    /// Les menus du Mac, bouton par bouton : le libellé, puis son raccourci.
    #[test]
    fn la_table_du_site_est_celle_des_menus_du_mac() {
        let mac = source("MacSources/ONTMacApp.swift");
        let attendus = [
            ("Reprendre", "\"1\", modifiers: .command"),
            ("Qahal", "\"2\", modifiers: .command"),
            ("Bible", "\"3\", modifiers: .command"),
            ("Lexique", "\"4\", modifiers: .command"),
            ("Chuqqot", "\"5\", modifiers: .command"),
            ("Le compte", "\",\", modifiers: .command"),
            ("Gloses", "\"2\", modifiers: [.command, .option]"),
            (
                "Translittération et hébreu",
                "\"3\", modifiers: [.command, .option]",
            ),
            ("Le français reçu", "\"f\", modifiers: [.command, .option]"),
            (
                "Versets à la suite",
                "\"v\", modifiers: [.command, .option]",
            ),
            ("Couper les mots", "\"c\", modifiers: [.command, .option]"),
            ("Agrandir le texte", "\"=\", modifiers: [.command, .shift]"),
            ("Réduire le texte", "\"-\", modifiers: [.command, .shift]"),
            ("Thème suivant", "\"t\", modifiers: [.command, .shift]"),
            ("Police suivante", "\"p\", modifiers: [.command, .option]"),
        ];
        let lignes: Vec<&str> = mac.lines().collect();
        for (libelle, raccourci) in attendus {
            let ouverture = [
                format!("Button(\"{libelle}\")"),
                format!("Toggle(\"{libelle}\""),
            ];
            let i = lignes
                .iter()
                .position(|l| ouverture.iter().any(|o| l.contains(o.as_str())))
                .unwrap_or_else(|| panic!("« {libelle} » a disparu des menus du Mac"));
            let suite = lignes[i..(i + 3).min(lignes.len())].join("\n");
            assert!(
                suite.contains(&format!(".keyboardShortcut({raccourci})")),
                "« {libelle} » n'a plus le raccourci {raccourci} sur le Mac : \
                 mettre `classer` d'accord, ou dire à la session macOS que le site le lit"
            );
        }
    }

    /// Les deux ressorts que `style/main.css` échantillonne en `linear()`.
    /// Leurs courbes sont **calculées** depuis ces paramètres : s'ils bougent,
    /// il faut recalculer, et rien d'autre ne le dirait.
    #[test]
    fn les_ressorts_du_site_sont_ceux_de_l_app() {
        let mouvement =
            source("Packages/ONTDesignSystem/Sources/ONTDesignSystem/Motion/ONTMouvement.swift");
        for (nom, parametres) in [
            ("ressort", "response: 0.38, dampingFraction: 0.74"),
            ("pop", "response: 0.32, dampingFraction: 0.66"),
        ] {
            assert!(
                mouvement.contains(&format!(
                    "static let {nom} = Animation.spring({parametres})"
                )),
                "`ONTMouvement.{nom}` n'est plus ({parametres}) : recalculer les courbes \
                 `--ont-{nom}` de style/main.css (la méthode est dans son commentaire)"
            );
        }
    }
}
