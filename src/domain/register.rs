//! Le nom d'un livre ou d'une section, selon le registre du lecteur.
//!
//! Porté de `Registre` dans l'app (`ONTKit/Corpus/Registre.swift`) — `title`,
//! `subtitle`, `frenchIsTitle` et le titre d'unité de `ReadingModel`. **La
//! règle vit ici et non dans une vue** : le sommaire, la barre latérale, la
//! page d'un livre, la pastille de lecture, « Reprendre » et « Mes
//! surlignages » la demandent tous à ce module. L'app avait payé l'inverse :
//! une copie privée de la règle dans une liste, aucune dans son sélecteur, qui
//! affichait donc le français quel que soit le réglage.
//!
//! ## Le français reçu passe en titre — 10 décembre 2026
//!
//! Décision de Gloire, prise dans l'app (ONTBibleApp#488) : « le fr reçu
//! activé ne met pas le nom des livres en fr », puis « tu as oublié de faire
//! la même chose pour les sections ». Allumé, le pont devient le titre et le
//! nom ONT passe dessous. Éteint, rien ne change.
//!
//! C'est une exception assumée à la §2.6 de la charte du vault — « le nom
//! hébreu translittéré est le vrai titre du livre » —, pour qui allume le
//! réglage.
//!
//! ## L'édition garde le nom ONT en titre
//!
//! La décision est née dans l'app, et c'est la webapp qui reproduit l'app.
//! L'édition reproduit la liseuse de la production — « pour l'UI de la
//! liseuse je veux vraiment la prod » — : ses titres restent les noms ONT, et
//! le réglage n'y change que la ligne de dessous, comme avant. C'est le rôle
//! que la vitrine tient dans l'app, qui garde elle aussi l'hébreu en titre.

/// Ce qui décide du nom affiché : le réglage du lecteur, et l'habillage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register {
    /// « Le français reçu » — `Preferences::french`.
    pub received_french: bool,
    /// Vrai sous l'édition, où le nom ONT reste le titre quel que soit le
    /// réglage.
    pub ont_title_kept: bool,
}

impl Register {
    /// Le titre d'un livre ou d'une section.
    ///
    /// En titre, un pont prend sa majuscule initiale, et elle seule. Les ponts
    /// des sections s'écrivent « la Nouvelle Alliance », « les Écrits » : faits
    /// pour se lire *sous* le nom ONT, ils portent l'article en minuscule.
    pub fn title(self, ont: &str, french: &str) -> String {
        if self.french_is_title(french) {
            with_capital_initial(french.trim())
        } else {
            ont.to_string()
        }
    }

    /// Le nom sous le titre, ou `None` quand il n'y a rien à dire.
    ///
    /// Le nom ONT quand le français est en titre. Sinon le second nom du
    /// registre : le pont en français reçu, la glose sinon — et le pont quand
    /// il n'y a pas de glose, *Marqus* étant un nom d'homme dont « Marc » est
    /// tout ce qu'il y a à dire.
    ///
    /// **Un pont qui redit le nom ONT est tenu pour absent.** « Torah reste
    /// Torah », a dit Gloire : sans cette garde on lirait « Torah » sous
    /// « Torah ». Et ce n'est pas un cas d'avenir — quatre livres ont déjà un
    /// pont identique à leur nom, *Amos*, *Ruth*, *Esther* et *Daniel*, et le
    /// site les doublait.
    pub fn subtitle(self, ont: &str, french: &str, gloss: Option<&str>) -> Option<String> {
        let bridge = non_blank(french).filter(|bridge| !same_name(bridge, ont));
        if bridge.is_some() && self.french_titles() {
            return Some(ont.to_string());
        }
        let shown = if self.received_french {
            bridge
        } else {
            gloss.and_then(non_blank).or(bridge)
        };
        shown.map(str::to_string)
    }

    /// Vrai quand le titre affiché est le pont, qui ne prend donc pas
    /// l'italique de la translittération.
    ///
    /// Il lit le pont **brut**, comme l'app : *Amos*, dont le pont redit le
    /// nom, passe en romain avec les autres titres français, au lieu de rester
    /// seul en italique au milieu d'eux.
    pub fn french_is_title(self, french: &str) -> bool {
        self.french_titles() && non_blank(french).is_some()
    }

    /// Le titre d'une unité retenue — « Bereshit 2 » —, recomposé dans le
    /// registre du jour.
    ///
    /// Une position garde son titre **en texte**, au moment où on la pose : le
    /// relire tel quel figerait le registre du jour de la lecture. C'est le
    /// `ReadingModel.unitTitle` de l'app. Une introduction, ou un titre qui
    /// n'a pas la forme « livre rang », garde le titre retenu.
    pub fn unit_title(self, recorded: &str, ont: &str, french: &str) -> String {
        let rank = recorded
            .strip_prefix(ont)
            .and_then(|rest| rest.strip_prefix(' '))
            .filter(|n| n.bytes().all(|b| b.is_ascii_digit()) && n.bytes().any(|b| b != b'0'));
        match rank {
            Some(n) => format!("{} {n}", self.title(ont, french)),
            None => recorded.to_string(),
        }
    }

    fn french_titles(self) -> bool {
        self.received_french && !self.ont_title_kept
    }
}

/// Deux noms disent-ils le même mot ?
///
/// Insensible à la casse, aux apostrophes typographiques et aux blancs. L'app
/// compare aussi **sans les accents**, et le navigateur n'a pas de quoi le
/// faire sans embarquer une table Unicode dans le wasm. C'est une épreuve qui
/// tient l'écart (`infrastructure::corpus`) : sur chaque nom du corpus réel,
/// elle compare ce verdict à celui du repli du pipeline, `ont::search::fold`,
/// et rougit le jour où un pont ne diffère de son nom que par un accent.
pub fn same_name(a: &str, b: &str) -> bool {
    fold(a) == fold(b)
}

fn fold(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            word.chars()
                .map(|c| match c {
                    '\u{2019}' | '\u{02BC}' => '\'',
                    other => other,
                })
                .flat_map(char::to_lowercase)
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn non_blank(text: &str) -> Option<&str> {
    (!text.trim().is_empty()).then_some(text)
}

fn with_capital_initial(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) if first.is_lowercase() => first.to_uppercase().chain(chars).collect(),
        _ => text.to_string(),
    }
}

/// Les épreuves de l'app (`RegistreTitleTests`), une à une, plus ce que le
/// site ajoute : l'édition, et le titre d'une unité retenue.
#[cfg(test)]
mod tests {
    use super::*;

    const ON: Register = Register {
        received_french: true,
        ont_title_kept: false,
    };
    const OFF: Register = Register {
        received_french: false,
        ont_title_kept: false,
    };
    const EDITION: Register = Register {
        received_french: true,
        ont_title_kept: true,
    };

    #[test]
    fn french_on_puts_the_bridge_in_title() {
        assert_eq!(ON.title("Bereshit", "Genèse"), "Genèse");
        assert_eq!(
            ON.subtitle("Bereshit", "Genèse", None).as_deref(),
            Some("Bereshit")
        );
        assert!(ON.french_is_title("Genèse"));
    }

    #[test]
    fn french_off_changes_nothing() {
        assert_eq!(OFF.title("Machazeh", "Apocalypse"), "Machazeh");
        assert_eq!(
            OFF.subtitle("Machazeh", "Apocalypse", Some("le machazeh"))
                .as_deref(),
            Some("le machazeh")
        );
        assert!(!OFF.french_is_title("Apocalypse"));
    }

    #[test]
    fn without_bridge_the_ont_name_stays() {
        assert_eq!(ON.title("Chazon Ezra", " "), "Chazon Ezra");
        assert!(!ON.french_is_title(""));
    }

    /// Le pendant de la vitrine de l'app : le titre reste le nom ONT, et la
    /// ligne de dessous suit le réglage comme avant.
    #[test]
    fn the_edition_keeps_the_ont_name_in_title() {
        assert_eq!(EDITION.title("Bereshit", "Genèse"), "Bereshit");
        assert!(!EDITION.french_is_title("Genèse"));
        assert_eq!(
            EDITION.subtitle("Bereshit", "Genèse", None).as_deref(),
            Some("Genèse")
        );
    }

    #[test]
    fn a_section_bridge_takes_a_capital_initial_and_only_it() {
        assert_eq!(
            ON.title("Kenesset", "l'Ancienne Alliance"),
            "L'Ancienne Alliance"
        );
        assert_eq!(
            ON.title("Nistarot", "les Écrits apocalyptiques"),
            "Les Écrits apocalyptiques"
        );
        assert_eq!(
            ON.subtitle("Kenesset", "l'Ancienne Alliance", Some("le Rassemblement"))
                .as_deref(),
            Some("Kenesset")
        );
        assert_eq!(
            OFF.subtitle("Kenesset", "l'Ancienne Alliance", Some("le Rassemblement"))
                .as_deref(),
            Some("le Rassemblement")
        );
    }

    /// « Torah reste Torah » — et *Amos*, *Ruth*, *Esther*, *Daniel*, dont le
    /// pont redit déjà le nom dans le corpus d'aujourd'hui.
    #[test]
    fn a_bridge_that_repeats_the_name_is_not_repeated() {
        assert_eq!(ON.title("Torah", "Torah"), "Torah");
        assert_eq!(ON.subtitle("Torah", "Torah", Some("la Fondation")), None);
        assert_eq!(
            OFF.subtitle("Torah", "Torah", Some("la Fondation"))
                .as_deref(),
            Some("la Fondation")
        );
        assert_eq!(
            EDITION.subtitle("Torah", "Torah", Some("la Fondation")),
            None
        );

        assert_eq!(ON.subtitle("Amos", "Amos", None), None);
        assert!(
            ON.french_is_title("Amos"),
            "lu brut, comme l'app : Amos passe en romain avec les autres titres"
        );
    }

    #[test]
    fn a_name_is_the_same_whatever_its_case_or_apostrophe() {
        assert!(same_name("Écrits", "écrits"));
        assert!(same_name(
            "l\u{2019}Ancienne  Alliance",
            "l'ancienne alliance"
        ));
        assert!(!same_name("Torah", "la Loi"));
    }

    #[test]
    fn a_recorded_unit_title_follows_the_register_of_the_day() {
        assert_eq!(
            ON.unit_title("Bereshit 3", "Bereshit", "Genèse"),
            "Genèse 3"
        );
        assert_eq!(
            OFF.unit_title("Bereshit 3", "Bereshit", "Genèse"),
            "Bereshit 3"
        );
        assert_eq!(
            EDITION.unit_title("Bereshit 3", "Bereshit", "Genèse"),
            "Bereshit 3"
        );
    }

    /// Ce qui n'a pas la forme « livre rang » garde le titre retenu : une
    /// introduction n'a pas de rang à traduire.
    #[test]
    fn a_unit_title_without_a_rank_is_kept() {
        for recorded in [
            "Chanokh, introduction",
            "Bereshit 0",
            "Bereshit",
            "Shemot 2",
        ] {
            assert_eq!(ON.unit_title(recorded, "Bereshit", "Genèse"), recorded);
        }
    }
}
