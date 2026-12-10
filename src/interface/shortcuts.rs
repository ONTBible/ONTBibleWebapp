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
pub enum Shortcut {
    Resume,
    Qahal,
    Bible,
    Lexicon,
    Chuqqot,
    Account,
    Search,
    Glosses,
    Level3,
    French,
    Continuous,
    Hyphenation,
    IncreaseTextSize,
    DecreaseTextSize,
    NextTheme,
    NextFont,
}

/// La table de l'app, lue depuis une frappe.
///
/// `code` est la touche physique (`Digit1`, `KeyF`), `key` le caractère
/// produit. Rend `None` pour tout ce qui n'est pas à nous — et c'est le cas
/// le plus courant : on ne retient la frappe que si elle est dans la table.
pub fn classify(
    command: bool,
    option: bool,
    uppercase: bool,
    ctrl: bool,
    code: &str,
    key: &str,
) -> Option<Shortcut> {
    use Shortcut::*;
    if !command || ctrl {
        return None;
    }
    match (option, uppercase) {
        (false, false) => match code {
            "Digit1" => Some(Resume),
            "Digit2" => Some(Qahal),
            "Digit3" => Some(Bible),
            "Digit4" => Some(Lexicon),
            "Digit5" => Some(Chuqqot),
            "KeyK" => Some(Search),
            _ if key == "," => Some(Account),
            _ => None,
        },
        (true, false) => match code {
            "Digit2" => Some(Glosses),
            "Digit3" => Some(Level3),
            "KeyF" => Some(French),
            "KeyV" => Some(Continuous),
            "KeyC" => Some(Hyphenation),
            "KeyP" => Some(NextFont),
            _ => None,
        },
        (false, true) => match (code, key) {
            (_, "+" | "=") => Some(IncreaseTextSize),
            (_, "-" | "_") => Some(DecreaseTextSize),
            ("KeyT", _) => Some(NextTheme),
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
pub fn listen_to_keyboard() {
    #[cfg(feature = "hydrate")]
    {
        use crate::domain::paths;
        use crate::domain::reading::{Font, Theme};
        use leptos::prelude::*;

        let prefs = crate::interface::design::provide_preferences();
        let navigate = leptos_router::hooks::use_navigate();

        let _ = window_event_listener(leptos::ev::keydown, move |ev| {
            if ev.repeat() {
                return;
            }
            let Some(shortcut) = classify(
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

            let tree = crate::interface::tree::current_tree();
            let start = |path: String| navigate(&path, Default::default());
            let next = |i: usize, n: usize| (i + 1) % n;

            match shortcut {
                Shortcut::Resume => start(match crate::interface::position::read() {
                    Some(p) => paths::unit_path_with_verses(
                        tree,
                        &p.book_id,
                        &p.chapter_id,
                        &p.verse.to_string(),
                    ),
                    None => paths::bible(tree),
                }),
                Shortcut::Qahal => start(paths::qahal(tree)),
                Shortcut::Bible => start(paths::bible(tree)),
                Shortcut::Lexicon => start(paths::lexicon(tree)),
                Shortcut::Chuqqot => start(paths::chuqqot(tree)),
                Shortcut::Account => start(paths::account(tree)),
                Shortcut::Search => start(paths::search(tree)),
                Shortcut::Glosses => prefs.update(|p| p.glosses = !p.glosses),
                Shortcut::Level3 => prefs.update(|p| p.level_3 = !p.level_3),
                Shortcut::French => prefs.update(|p| p.french = !p.french),
                Shortcut::Continuous => prefs.update(|p| p.continuous = !p.continuous),
                Shortcut::Hyphenation => prefs.update(|p| p.hyphenation = !p.hyphenation),
                Shortcut::IncreaseTextSize => prefs.update(|p| {
                    p.body = (p.body + 1).min(Theme::MAX_BODY_SIZE);
                }),
                Shortcut::DecreaseTextSize => prefs.update(|p| {
                    p.body = p.body.saturating_sub(1).max(Theme::MIN_BODY_SIZE);
                }),
                Shortcut::NextTheme => prefs.update(|p| {
                    let i = Theme::ALL.iter().position(|t| *t == p.theme).unwrap_or(0);
                    p.theme = Theme::ALL[next(i, Theme::ALL.len())];
                }),
                Shortcut::NextFont => prefs.update(|p| {
                    let i = Font::ALL.iter().position(|f| *f == p.font).unwrap_or(0);
                    p.font = Font::ALL[next(i, Font::ALL.len())];
                }),
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Shortcut::*;

    fn cmd(code: &str, key: &str) -> Option<Shortcut> {
        classify(true, false, false, false, code, key)
    }

    /// La table de l'app, ligne à ligne. Sur AZERTY, ⌘1 envoie « & » : c'est
    /// la touche qui décide, et l'épreuve le passe exprès.
    #[test]
    fn tabs_follow_the_app_whatever_the_keyboard() {
        assert_eq!(cmd("Digit1", "&"), Some(Resume));
        assert_eq!(cmd("Digit2", "é"), Some(Qahal));
        assert_eq!(cmd("Digit3", "\""), Some(Bible));
        assert_eq!(cmd("Digit4", "'"), Some(Lexicon));
        assert_eq!(cmd("Digit5", "("), Some(Chuqqot));
        assert_eq!(
            cmd("KeyM", ","),
            Some(Account),
            "⌘, sur AZERTY : la virgule est sur la touche M"
        );
        assert_eq!(cmd("Comma", ","), Some(Account));
        assert_eq!(cmd("KeyK", "k"), Some(Search));
    }

    #[test]
    fn option_reads_the_key_not_the_transformed_letter() {
        let opt = |code, key| classify(true, true, false, false, code, key);
        assert_eq!(opt("KeyF", "ƒ"), Some(French));
        assert_eq!(opt("Digit2", "™"), Some(Glosses));
        assert_eq!(opt("KeyP", "π"), Some(NextFont));
    }

    #[test]
    fn leaves_browser_default_untouched() {
        assert_eq!(
            cmd("Equal", "="),
            None,
            "⌘= est le zoom, donc la taille de l'interface"
        );
        assert_eq!(cmd("Minus", "-"), None);
        assert_eq!(cmd("Digit0", "à"), None);
        assert_eq!(cmd("BracketLeft", "["), None, "⌘[ est déjà « Revenir »");
        assert_eq!(
            classify(false, false, false, false, "Digit1", "1"),
            None,
            "sans ⌘"
        );
        assert_eq!(
            classify(true, false, false, true, "Digit1", "1"),
            None,
            "⌃⌘ n'est pas à nous"
        );
    }

    #[test]
    fn uppercase_adjusts_body_and_theme() {
        let shift = |code, key| classify(true, false, true, false, code, key);
        assert_eq!(shift("Equal", "+"), Some(IncreaseTextSize));
        assert_eq!(
            shift("Slash", "+"),
            Some(IncreaseTextSize),
            "le + d'AZERTY n'est pas sur la touche ="
        );
        assert_eq!(shift("Minus", "_"), Some(DecreaseTextSize));
        assert_eq!(shift("KeyT", "T"), Some(NextTheme));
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
mod app_contract {
    use std::path::PathBuf;

    fn source(path: &str) -> String {
        let file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../ONTBibleApp/app")
            .join(path);
        std::fs::read_to_string(&file).unwrap_or_else(|e| {
            panic!(
                "{} est illisible ({e}). Le site lit l'app à côté de lui, comme pour dist/.",
                file.display()
            )
        })
    }

    /// Les menus du Mac, bouton par bouton : le libellé, puis son raccourci.
    #[test]
    fn site_table_matches_mac_menus() {
        let mac = source("MacSources/ONTMacApp.swift");
        let expected = [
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
        let rows: Vec<&str> = mac.lines().collect();
        for (label, shortcut) in expected {
            let opening = [
                format!("Button(\"{label}\")"),
                format!("Toggle(\"{label}\""),
            ];
            let i = rows
                .iter()
                .position(|l| opening.iter().any(|o| l.contains(o.as_str())))
                .unwrap_or_else(|| panic!("« {label} » a disparu des menus du Mac"));
            let next = rows[i..(i + 3).min(rows.len())].join("\n");
            assert!(
                next.contains(&format!(".keyboardShortcut({shortcut})")),
                "« {label} » n'a plus le raccourci {shortcut} sur le Mac : \
                 mettre `classer` d'accord, ou dire à la session macOS que le site le lit"
            );
        }
    }

    /// Les deux ressorts que `style/main.css` échantillonne en `linear()`.
    /// Leurs courbes sont **calculées** depuis ces paramètres : s'ils bougent,
    /// il faut recalculer, et rien d'autre ne le dirait.
    #[test]
    fn site_springs_are_the_apps() {
        let motion =
            source("Packages/ONTDesignSystem/Sources/ONTDesignSystem/Motion/ONTMouvement.swift");
        for (name, params) in [
            ("ressort", "response: 0.38, dampingFraction: 0.74"),
            ("pop", "response: 0.32, dampingFraction: 0.66"),
        ] {
            assert!(
                motion.contains(&format!("static let {name} = Animation.spring({params})")),
                "`ONTMouvement.{name}` n'est plus ({params}) : recalculer les courbes \
                 `--ont-{name}` de style/main.css (la méthode est dans son commentaire)"
            );
        }
    }
}
