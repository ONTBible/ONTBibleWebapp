//! Les réglages de lecture — éteindre les niveaux du texte.
//!
//! ## Ce n'est pas une préférence d'affichage
//!
//! Le portage reprend le mot de l'app, dans `ONTKit/Reader/Reader.swift` :
//!
//! > Les deux premiers champs ne sont pas des préférences d'affichage : ce sont
//! > les **niveaux du texte**, et pouvoir les éteindre est la raison d'être de
//! > la liseuse.
//!
//! Le corps de la traduction ne s'éteint jamais. Ce qui s'éteint, c'est
//! l'appareil critique : la glose qui explicite l'implicite hébreu, et le mot
//! original avec sa translittération.
//!
//! ## Ce qui n'est **pas** réglable, et pourquoi
//!
//! Ni les intraduisibles, ni les accentuations. L'app n'en offre pas la
//! bascule non plus, et son moteur de rendu dit pourquoi :
//!
//! > Une accentuation survit à l'extinction des niveaux : elle appartient au
//! > corps, pas à l'appareil critique.
//!
//! Un intraduisible n'est pas un commentaire ajouté au texte — c'est le texte,
//! qu'on a refusé de traduire. L'éteindre ne rendrait pas la lecture plus
//! simple : il laisserait un trou. Et la promesse de l'or — une fiche, et le
//! lien la tient — cesserait d'être tenue selon un réglage.
//!
//! ## Le nettoyage, qui est le vrai travail
//!
//! Retirer un nœud laisse ses blancs derrière lui. Une glose se pose **après**
//! le mot qu'elle éclaire et **avant** la ponctuation qui suit : l'ôter donne
//! « habitant , et la face ». Une translittération est encadrée d'espaces :
//! l'ôter en laisse deux. C'est le même défaut que celui déjà corrigé sur les
//! aperçus de messagerie, et il se corrige au même endroit.

use crate::domain::lang::t_key;
use serde::{Deserialize, Serialize};

use crate::domain::text::Node;

/// La peau de la page — les quatre thèmes de la liseuse de l'app.
///
/// ## Le site en offrait zéro, et c'était écrit
///
/// Le `CLAUDE.md` disait, au §8 bis : « Ce que le site n'emprunte pas : taille
/// du corps, interligne, fonte, **thème**. L'app a raison de les offrir — elle
/// est un lecteur, et un lecteur s'adapte à qui le tient. Le site est une
/// **édition** : sa nuit d'aubergine est une décision, pas un défaut qu'on
/// propose de corriger. »
///
/// **L'auteur a tranché autrement le 21 septembre 2026** : « je veux que la
/// webapp soit identique en tout point à l'app iOS — icône, design system, DA,
/// feature, tout. Je veux que l'user ait l'app iOS, mais en webapp. » Le thème
/// est une feature de la liseuse ; il entre.
///
/// Ce que la décision d'avant gardait de vrai est le **défaut** : le site
/// ouvre sur `Mystique` là où l'app ouvre sur `Parchment`. L'édition a une
/// peau ; le lecteur peut en changer.
///
/// ## Les noms ne se traduisent pas
///
/// Ce sont ceux de l'app — `ReadingTheme` dans `ONTKit/Reader/Reader.swift` —
/// et ils doivent le rester : un lecteur qui passe du téléphone au site doit
/// retrouver les mêmes mots dans le même menu. `mystique` est d'ailleurs né
/// ici et a été transposé là-bas ; c'est le seul des quatre dont ce dépôt soit
/// la source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Le papier de l'app — son défaut à elle, et il ne suit pas le système.
    #[serde(rename = "parchemin")]
    Parchment,
    /// Le blanc franc.
    #[serde(rename = "clair")]
    Light,
    /// Le gris neutre.
    #[serde(rename = "sombre")]
    Dark,
    /// La nuit d'aubergine — la peau de ce site, et son défaut.
    #[default]
    Mystique,
}

/// Les chemins où la peau du lecteur s'applique — **les deux arbres**.
///
/// ## Une table, et non deux qui disent la même chose
///
/// Il y avait ici `LA_LISEUSE = ["/fr/webapp", "/fr/lexique"]`, posée avant que
/// le site ne serve deux arbres. Elle répondait à la même question qu'[`Tree`]
/// — *sommes-nous dans la liseuse ?* — avec une seconde liste à tenir d'accord.
///
/// ==Deux tables qui disent la même chose finissent par en dire deux
/// différentes.== Celle-ci dérive donc d'`Tree::ALL`, et un arbre renommé
/// emporte le thème avec lui.
///
/// La forme de la comparaison ne change pas : égalité, ou préfixe **suivi d'une
/// barre**. Le piège est le mot voisin — `/fr/webappnt-ils` n'est pas sous
/// `/fr/webapp`, et un `starts_with` nu le dirait.
pub fn is_reader(path: &str) -> bool {
    Tree::from_path(path).is_some()
}

impl Theme {
    /// Les bornes du corps, **reprises du curseur de l'app**.
    ///
    /// `Slider(in: 11...28, step: 1)`, défaut 19 — écrites une fois là-bas
    /// dans `TaillesAuClavier.corps`, pour qu'un raccourci ne puisse pas
    /// atteindre une valeur que le curseur refuse. Même raison ici.
    pub const MIN_BODY_SIZE: u8 = 11;
    pub const MAX_BODY_SIZE: u8 = 28;
    pub const DEFAULT_BODY_SIZE: u8 = 19;

    /// Les bornes de l'interligne — celles de l'app, `0,2...1,0` par pas de
    /// 0,1. Le défaut est 0,5, et il rend les 1,68 que le §5 a mesurés.
    pub const MIN_LINE_SPACING: u8 = 2;
    pub const MAX_LINE_SPACING: u8 = 10;
    pub const DEFAULT_LINE_SPACING: u8 = 5;

    /// Les quatre, dans l'ordre du menu de l'app.
    pub const ALL: [Theme; 4] = [Theme::Parchment, Theme::Light, Theme::Dark, Theme::Mystique];

    /// Ce que porte `<html data-theme="…">`, et donc le sélecteur des jetons.
    ///
    /// **La même chaîne sert des deux côtés du fil** : elle voyage dans le
    /// JSON du navigateur *et* dans l'attribut que lit `jetons.css`. Deux
    /// tables — une pour sérialiser, une pour l'attribut — finiraient par
    /// diverger sur le jour où l'on renommerait un thème.
    pub fn attribute(self) -> &'static str {
        match self {
            Theme::Parchment => "parchemin",
            Theme::Light => "clair",
            Theme::Dark => "sombre",
            Theme::Mystique => "mystique",
        }
    }

    /// Le nom dans le menu — celui de l'app, capitale comprise.
    pub fn label(self) -> &'static str {
        match self {
            Theme::Parchment => t_key("Parchemin"),
            Theme::Light => t_key("Clair"),
            Theme::Dark => t_key("Sombre"),
            Theme::Mystique => t_key("Mystique"),
        }
    }
}

/// La fonte du corps — **les sept de l'app**, `ReadingFont`.
///
/// ## Pourquoi sept et pas une
///
/// Le site n'en offrait aucune, et le `CLAUDE.md` le défendait : « le site est
/// une **édition** : sa nuit d'aubergine, son corps à 21 px et sa Literata sont
/// des décisions, pas des défauts qu'on propose de corriger ».
///
/// L'auteur a tranché autrement le 21 septembre 2026 — « identique en tout
/// point à l'app iOS, feature comprise ». Et sur ce point-ci la décision
/// d'avant était plus fragile qu'elle n'en avait l'air : **une fonte n'est pas
/// un goût quand on lit mal.** L'œil qui bute sur une romane à fort contraste
/// ne bute pas sur une linéale, et c'est mesurable sur la vitesse de lecture,
/// pas sur l'opinion.
///
/// Ce qui reste vrai est le **défaut** : Literata, ici comme là-bas.
///
/// ## Six embarquées, une du système
///
/// Georgia est fournie par la plateforme des deux côtés. L'app le note — « on
/// ne contrôle pas ses fichiers » —, et un navigateur l'a aussi. Les six autres
/// voyagent en woff2 par `scripts/fontes.sh`, **en trois coupes chacune** :
/// Regular, Italic, SemiBold.
///
/// Les trois comptent, et l'app dit pourquoi : *une famille amputée de son
/// italique se résout quand même, en pente simulée, penchée à la main par le
/// moteur de rendu.* Chez nous c'est pire — la translittération du niveau 3
/// **est** en italique, donc une famille incomplète abîme précisément la pièce
/// que la liseuse existe pour montrer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Font {
    /// Dessinée par TypeTogether pour Google Play Books — et déjà le corps de
    /// l'app comme du site.
    #[default]
    Literata,
    EbGaramond,
    Spectral,
    SourceSerif,
    Newsreader,
    Jost,
    Georgia,
}

impl Font {
    /// Les sept, dans l'ordre du menu de l'app.
    pub const ALL: [Font; 7] = [
        Font::Literata,
        Font::EbGaramond,
        Font::Spectral,
        Font::SourceSerif,
        Font::Newsreader,
        Font::Jost,
        Font::Georgia,
    ];

    /// Ce que porte `<html data-fonte="…">`, et donc le sélecteur de la feuille.
    ///
    /// La même chaîne sert des deux côtés du fil — elle voyage dans le JSON du
    /// navigateur *et* dans l'attribut que lit la feuille. Deux tables
    /// finiraient par diverger le jour d'un renommage.
    pub fn attribute(self) -> &'static str {
        match self {
            Font::Literata => "literata",
            Font::EbGaramond => "eb-garamond",
            Font::Spectral => "spectral",
            Font::SourceSerif => "source-serif",
            Font::Newsreader => "newsreader",
            Font::Jost => "jost",
            Font::Georgia => "georgia",
        }
    }

    /// Le nom dans le menu — celui de l'app, à la lettre.
    pub fn label(self) -> &'static str {
        match self {
            Font::Literata => "Literata",
            Font::EbGaramond => "EB Garamond",
            Font::Spectral => "Spectral",
            Font::SourceSerif => "Source Serif",
            Font::Newsreader => "Newsreader",
            Font::Jost => "Jost",
            Font::Georgia => "Georgia",
        }
    }

    /// Ce que la fonte apporte, en une ligne — **les phrases de l'app**.
    ///
    /// Elles sont reprises mot pour mot, et c'est délibéré : un lecteur qui
    /// passe du téléphone au site doit retrouver les mêmes mots pour choisir la
    /// même chose. L'app les introduit ainsi — « de quoi choisir sans être
    /// typographe ».
    pub fn note(self) -> &'static str {
        match self {
            Font::Literata => t_key("Dessinée pour la lecture longue à l'écran"),
            Font::EbGaramond => t_key("La lettre du livre imprimé classique"),
            Font::Spectral => t_key("Ouverte et franche, tient les petites tailles"),
            Font::SourceSerif => t_key("Neutre, elle s'efface derrière le texte"),
            Font::Newsreader => t_key("Étroite, plus de texte par écran"),
            Font::Jost => t_key("Géométrique — la fonte de l'édition imprimée"),
            Font::Georgia => t_key("La fonte du système, robuste et familière"),
        }
    }
}

/// The typeface of square Hebrew script — **the app's `HebrewFont`**.
///
/// **Two settings, not one** (Gloire, 23 December 2026, ONTBibleApp#796): the
/// corpus Hebrew carries the teʿamim, the interface Hebrew — lexicon, entries,
/// introductions, headings — only the niqqud, and not every typeface holds both.
///
/// Measured by the iOS session with HarfBuzz on the 3,777 distinct words of
/// Bereshit: when a vowel and a taʿam fall under the same letter, only Ezra SIL
/// and Cardo set them side by side. Noto Sans Hebrew and Arimo stack them;
/// David Libre, Libertinus, Alef and Bellefair have none of the 31 teʿamim.
/// Open Sans, proposed too, loses the ḥolam and the dagesh: left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HebrewFont {
    #[default]
    EzraSil,
    Cardo,
    FrankRuhlLibre,
    DavidLibre,
    LibertinusSerif,
    Bellefair,
    NotoSansHebrew,
    Arimo,
    Alef,
}

impl HebrewFont {
    /// The nine, in the order of the app's menu — what the interface may take.
    pub const ALL: [HebrewFont; 9] = [
        HebrewFont::EzraSil,
        HebrewFont::Cardo,
        HebrewFont::FrankRuhlLibre,
        HebrewFont::DavidLibre,
        HebrewFont::LibertinusSerif,
        HebrewFont::Bellefair,
        HebrewFont::NotoSansHebrew,
        HebrewFont::Arimo,
        HebrewFont::Alef,
    ];

    /// What the corpus text may take: the faces that set vowel and taʿam side
    /// by side.
    pub const FOR_CORPUS: [HebrewFont; 2] = [HebrewFont::EzraSil, HebrewFont::Cardo];

    /// What `<html data-hebreu-texte="…">` and `data-hebreu-interface` carry —
    /// and what the stored JSON carries, so one table serves both.
    pub fn attribute(self) -> &'static str {
        match self {
            HebrewFont::EzraSil => "ezra-sil",
            HebrewFont::Cardo => "cardo",
            HebrewFont::FrankRuhlLibre => "frank-ruhl-libre",
            HebrewFont::DavidLibre => "david-libre",
            HebrewFont::LibertinusSerif => "libertinus-serif",
            HebrewFont::Bellefair => "bellefair",
            HebrewFont::NotoSansHebrew => "noto-sans-hebrew",
            HebrewFont::Arimo => "arimo",
            HebrewFont::Alef => "alef",
        }
    }

    /// The CSS family, as `style/main.css` declares it. Every face but Ezra
    /// SIL is declared under an `ONT Hebrew` name carrying its `size-adjust`.
    pub fn family(self) -> &'static str {
        match self {
            HebrewFont::EzraSil => "Ezra SIL",
            HebrewFont::Cardo => "ONT Hebrew Cardo",
            HebrewFont::FrankRuhlLibre => "ONT Hebrew Frank Ruhl Libre",
            HebrewFont::DavidLibre => "ONT Hebrew David Libre",
            HebrewFont::LibertinusSerif => "ONT Hebrew Libertinus Serif",
            HebrewFont::Bellefair => "ONT Hebrew Bellefair",
            HebrewFont::NotoSansHebrew => "ONT Hebrew Noto Sans",
            HebrewFont::Arimo => "ONT Hebrew Arimo",
            HebrewFont::Alef => "ONT Hebrew Alef",
        }
    }

    /// The height of the ב, as a fraction of the em — read by the iOS session
    /// in each file's `glyf` table. Ezra SIL's eye is very large (0.705): the
    /// others are scaled up by `0.705 / height` so that changing face never
    /// makes the Hebrew smaller. The CSS `size-adjust` of each face is this
    /// ratio, and `size_adjust_matches_the_bet_heights` holds the two together.
    pub fn bet_height(self) -> f64 {
        match self {
            HebrewFont::EzraSil => 0.705,
            HebrewFont::Cardo => 0.617,
            HebrewFont::FrankRuhlLibre => 0.597,
            HebrewFont::DavidLibre => 0.528,
            HebrewFont::LibertinusSerif => 0.565,
            HebrewFont::Bellefair => 0.456,
            HebrewFont::NotoSansHebrew => 0.584,
            HebrewFont::Arimo => 0.599,
            HebrewFont::Alef => 0.525,
        }
    }

    /// The name in the menu — a typeface name, never translated.
    pub fn label(self) -> &'static str {
        match self {
            HebrewFont::EzraSil => "Ezra SIL",
            HebrewFont::Cardo => "Cardo",
            HebrewFont::FrankRuhlLibre => "Frank Ruhl Libre",
            HebrewFont::DavidLibre => "David Libre",
            HebrewFont::LibertinusSerif => "Libertinus Serif",
            HebrewFont::Bellefair => "Bellefair",
            HebrewFont::NotoSansHebrew => "Noto Sans Hebrew",
            HebrewFont::Arimo => "Arimo",
            HebrewFont::Alef => "Alef",
        }
    }

    /// One line on what the face brings — **the app's sentences**, word for word.
    pub fn note(self) -> &'static str {
        match self {
            HebrewFont::EzraSil => t_key("Dessinée pour le texte biblique, teʿamim compris"),
            HebrewFont::Cardo => t_key("Dessinée pour les philologues, teʿamim compris"),
            HebrewFont::FrankRuhlLibre => t_key("La lettre classique de l'imprimerie hébraïque"),
            HebrewFont::DavidLibre => t_key("Une lettre de livre, sobre"),
            HebrewFont::LibertinusSerif => t_key("Une lettre de livre, fine"),
            HebrewFont::Bellefair => t_key("Élancée, une lettre de titre"),
            HebrewFont::NotoSansHebrew => t_key("Sans empattement, nette et légère"),
            HebrewFont::Arimo => t_key("Sans empattement, franche"),
            HebrewFont::Alef => t_key("Sans empattement, ronde"),
        }
    }

    /// Reads a stored value without ever failing: an unknown face — removed,
    /// or written by a future version — falls back to the default instead of
    /// throwing away every other setting with it.
    fn lenient<'de, D: serde::Deserializer<'de>>(d: D) -> Result<HebrewFont, D::Error> {
        let stored = String::deserialize(d)?;
        Ok(Self::ALL
            .into_iter()
            .find(|font| font.attribute() == stored)
            .unwrap_or_default())
    }

    /// Same, and the corpus face must also be one of [`Self::FOR_CORPUS`]: a
    /// face that stacks vowel and taʿam would misplace the cantillation.
    fn lenient_for_corpus<'de, D: serde::Deserializer<'de>>(d: D) -> Result<HebrewFont, D::Error> {
        let font = Self::lenient(d)?;
        Ok(if Self::FOR_CORPUS.contains(&font) {
            font
        } else {
            HebrewFont::default()
        })
    }
}

/// **Où l'on est** — l'arbre d'adresses, et non ce que le lecteur préfère.
///
/// ## Deux notions que le 30 septembre a séparées
///
/// Le site sert deux produits sous deux racines. `Tree` est un **fait** : il se
/// lit dans le chemin, il n'a pas de défaut, et il décide du chrome rendu comme
/// de la forme des liens qu'on pose. [`Layout`] est un **souhait** : ce que le
/// lecteur a demandé, qui peut diverger de l'arbre où il vient d'atterrir.
///
/// ```text
/// /fr/liseuse/…   l'édition : en-tête du site, nav horizontale, pied de page
/// /fr/webapp/…    l'app : barre latérale, barre d'onglets, corpus épinglé
/// ```
///
/// Quand les deux divergent — un lien vers la liseuse ouvert sur un téléphone
/// dont la préférence dit « l'app » —, ==c'est l'adresse qui s'aligne, jamais le
/// rendu qui se tait==. Une URL qui affiche autre chose que ce qu'elle nomme est
/// une URL qui ment : on la copie, on la repartage, on la met en signet.
// `Ord` parce qu'une épreuve range les deux arbres dans une table pour comparer
// leurs routes terme à terme. L'ordre est celui de la déclaration — la liseuse
// d'abord, qui est la canonique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tree {
    /// L'édition — la forme lisible sans JavaScript, et celle qui s'indexe.
    #[default]
    #[serde(rename = "liseuse")]
    Reader,
    /// L'app — les barres, le corpus, les onglets.
    Webapp,
}

impl Tree {
    /// Les deux, dans l'ordre de leur préséance.
    pub const ALL: [Tree; 2] = [Tree::Reader, Tree::Webapp];

    /// L'arbre qui s'indexe — **l'adresse officielle du texte**.
    ///
    /// Arbitré le 30 septembre 2026. C'est la liseuse, pour une raison qui n'est
    /// pas un goût : elle est la forme lisible **sans JavaScript**, celle qu'un
    /// moteur reçoit entière au premier octet. Les pages de l'autre arbre
    /// portent un `rel="canonical"` vers leur jumelle, et le plan du site ne
    /// déclare que celle-ci.
    ///
    /// **The webapp since 23 December 2026**: the edition is retired, and every
    /// one of its addresses leads to its twin here (`legacy_path`).
    pub const CANONICAL: Tree = Tree::Webapp;

    /// Le segment de chemin, sans barres — « liseuse » ou « webapp ».
    ///
    /// C'est **la seule table** : les routes, les composeurs de chemins et le
    /// script de l'en-tête la citent, jamais un littéral recopié. Un renommage
    /// se fait ici et se propage ; recopié, il laisserait des pages joignables
    /// par une adresse que plus rien n'engendre.
    pub fn segment(self) -> &'static str {
        match self {
            Tree::Reader => "reader",
            Tree::Webapp => "webapp",
        }
    }

    /// The webapp's sections — the first segment of each of its addresses.
    ///
    /// Since 23 December 2026 the webapp has no segment of its own: it lives at
    /// `/fr/bible`, `/fr/lexicon`… so that `app.ontbible.com/fr/bible/…` reads
    /// as the app (Gloire's decision, step 2 of the redesign). Its membership
    /// is therefore told by these words, never by the prefix `/fr`, which the
    /// showcase pages share.
    pub const WEBAPP_SECTIONS: [&'static str; 6] =
        ["bible", "lexicon", "qahal", "chuqqot", "account", "search"];

    /// La racine, barre comprise — `/fr/reader`, ou `/fr` pour la webapp.
    ///
    /// Sans barre finale : elle se concatène avec une suite qui commence par la
    /// sienne.
    pub fn root(self) -> String {
        match self {
            Tree::Reader => format!("/fr/{}", self.segment()),
            Tree::Webapp => "/fr".to_string(),
        }
    }

    /// The prefixes that place a path in this tree — the root for the retired
    /// edition, one per section for the webapp. The head script reads the same
    /// list (`app.rs::skin_script`), so both sides decide alike.
    pub fn prefixes(self) -> Vec<String> {
        match self {
            Tree::Reader => vec![self.root()],
            Tree::Webapp => Self::WEBAPP_SECTIONS
                .iter()
                .map(|section| format!("{}/{section}", self.root()))
                .collect(),
        }
    }

    /// L'arbre que désigne un chemin, s'il en désigne un.
    ///
    /// **Même forme que [`is_reader`]** — égalité, ou préfixe suivi d'une
    /// barre. Le piège est le mot voisin : `/fr/webappnt-ils` n'est pas sous
    /// `/fr/webapp`, et un simple `starts_with` le dirait.
    pub fn from_path(path: &str) -> Option<Tree> {
        // Every interface language shares the same tree: `/en/bible` is the
        // webapp as much as `/fr/bible` (24 December 2026).
        let path = crate::domain::lang::as_french(path);
        let path = path.trim_end_matches('/');
        Tree::ALL.into_iter().find(|tree| {
            tree.prefixes()
                .iter()
                .any(|prefix| path == prefix || path.starts_with(&format!("{prefix}/")))
        })
    }

    /// L'autre — celui vers lequel on bascule.
    pub fn other(self) -> Tree {
        match self {
            Tree::Reader => Tree::Webapp,
            Tree::Webapp => Tree::Reader,
        }
    }
}

/// L'habillage de la liseuse — **l'app, ou l'édition**.
///
/// ## Deux produits, et l'auteur a refusé de choisir
///
/// Le 21 septembre 2026 il a demandé une webapp *identique en tout point* à
/// l'app iOS. Le 30, il a regardé les deux côte à côte et dit l'inverse :
/// « finalement la liseuse est peut-être mieux ». Les deux jugements sont
/// justes, et ils ne portent pas sur la même chose.
///
/// Ce qui les distingue **n'est pas la composition du texte**, et c'est le fait
/// qui a tranché : les deux rendent la même mesure de 38 rem, la même fonte, la
/// même règle typographique. Mesuré sur les deux HTML servis le 30 septembre.
/// Ce qui change est l'**habillage** — tout ce qui entoure le texte sans en
/// faire partie :
///
/// ```text
/// l'app        barre des cinq onglets, barre latérale du corpus,
///              capsules de verre flottantes, barre collante
/// l'édition    l'en-tête du site, son pied de page, le fil d'Ariane seul,
///              et le bouton « aA » flottant en bas
/// ```
///
/// ## Le défaut reste l'app, et ce n'est pas un arbitrage de plus
///
/// C'est celui qu'il a demandé, et un lecteur qui vient du téléphone doit
/// retrouver ses gestes sans rien régler. L'édition est **un choix**, et un
/// choix se pose — il ne se subit pas.
///
/// ## Une préférence, pas deux adresses
///
/// Deux jeux d'adresses auraient dédoublé les cent soixante-trois pages du
/// corpus dans les index, et forcé chaque lien partagé à trancher pour son
/// destinataire. ==Un habillage est une façon de regarder, pas un lieu.== Il
/// vit donc avec les autres réglages, dans la même clé du stockage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
// La valeur retenue dans le stockage est celle que le script lit pour poser le
// cookie, donc elle ne se traduit nulle part. Comme `Theme`.
#[serde(rename_all = "lowercase")]
pub enum Layout {
    /// **L'appareil décide** — grand écran l'édition, petit écran l'app.
    ///
    /// C'est le défaut, et ce n'est pas un compromis : les deux chromes ont été
    /// dessinés chacun pour une taille. La barre latérale du corpus demande
    /// seize rem et demie qu'un téléphone n'a pas ; l'en-tête centré du site
    /// suppose une largeur où un titre et cinq entrées tiennent sur une ligne.
    #[default]
    Auto,
    /// L'édition partout, quel que soit l'appareil.
    Edition,
    /// L'app partout.
    Application,
}

impl Layout {
    /// Les trois, dans l'ordre où le sélecteur les pose.
    ///
    /// `Auto` en tête : c'est le défaut, et une liste qui commence par une
    /// exception apprend l'exception avant la règle.
    pub const ALL: [Layout; 3] = [Layout::Auto, Layout::Edition, Layout::Application];

    /// La valeur retenue, telle que le script la relit.
    ///
    /// **Ce n'est plus un attribut CSS.** Il y a eu, le 30 septembre au soir, un
    /// montage où les deux chromes vivaient dans le même document et où un
    /// `data-layout` en peignait un. Il a été retiré le même soir : `display:
    /// none` cache la peinture, il n'annule pas le travail — la barre latérale
    /// lançait ses deux requêtes et sérialisait le corpus entier, pour un chrome
    /// que le lecteur ne voyait pas. Cent soixante-six kilo-octets par page, et
    /// le coût croît avec le corpus.
    pub fn key(self) -> &'static str {
        match self {
            Layout::Auto => "auto",
            Layout::Edition => "edition",
            Layout::Application => "application",
        }
    }

    /// L'arbre que ce souhait désigne, la largeur de l'écran étant connue.
    ///
    /// C'est la **seule** fonction qui traduit un souhait en fait, et le script
    /// de l'en-tête la rejoue en JavaScript — l'épreuve `le_script_resout_l_auto`
    /// tient les deux d'accord.
    pub fn resolve(self, large_screen: bool) -> Tree {
        match self {
            Layout::Edition => Tree::Reader,
            Layout::Application => Tree::Webapp,
            Layout::Auto if large_screen => Tree::Reader,
            Layout::Auto => Tree::Webapp,
        }
    }

    /// Le nom qu'en donne le sélecteur.
    pub fn label(self) -> &'static str {
        match self {
            Layout::Auto => "Selon l'appareil",
            Layout::Application => "L'application",
            Layout::Edition => "L'édition",
        }
    }

    /// Ce que le lecteur y gagne, en une ligne.
    ///
    /// Les deux notes disent une **conséquence visible**, jamais un nom de
    /// composant : « les onglets en bas » se constate, « BarreDOnglets » ne dit
    /// rien à qui lit.
    pub fn note(self) -> &'static str {
        match self {
            Layout::Auto => {
                "L'édition sur un grand écran, l'application sur un téléphone. \
                 Chaque chrome a été dessiné pour une taille."
            }
            Layout::Application => {
                "Les cinq onglets en bas, le corpus dans une barre latérale, \
                 les capsules du haut. Ce que vous avez sur le téléphone."
            }
            Layout::Edition => {
                "L'en-tête du site et son pied de page, le fil d'Ariane seul, \
                 et rien autour du texte. La liseuse d'avant."
            }
        }
    }
}

/// Ce que le lecteur a choisi de voir.
/// `serde(default)` sur chaque champ, et ce n'est pas une précaution de style :
/// ces valeurs viennent du **stockage du navigateur**, écrit par une version
/// antérieure du site. Le jour où un quatrième réglage apparaît, les réglages
/// déjà retenus n'en portent pas la clé — sans cette tolérance, ils seraient
/// tous jetés d'un coup, et chaque lecteur retrouverait les défauts. L'app fait
/// la même chose, champ par champ, dans son `init(from:)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Niveau 2 — ce que le champ sémantique hébreu portait implicitement.
    #[serde(rename = "gloses")]
    pub glosses: bool,
    /// Niveau 3 — la translittération et l'hébreu.
    #[serde(rename = "niveau_3")]
    pub level_3: bool,
    /// Les versets coulent en prose, numéros en exposant.
    #[serde(rename = "continu")]
    pub continuous: bool,
    /// Nommer les livres et les sections dans le français reçu.
    ///
    /// **Vrai par défaut**, et c'est délibéré : un lecteur qui arrive doit
    /// pouvoir se repérer avec les mots qu'il connaît. « Apocalypse », « la
    /// Loi », « Actes des Apôtres ».
    ///
    /// À faux, il lit ce que le nom ONT veut dire — « le *machazeh* de
    /// Yohanan », « la Fondation », « les *gevurot* de YHWH par ses *neviim* ».
    /// Les intraduisibles y restent en hébreu, là où le français les rend.
    ///
    /// **L'écart entre les deux est le projet lui-même** : *torah*,
    /// l'instruction qui vise, est devenue *nomos*, le code qui contraint. Le
    /// réglage laisse le lecteur passer d'un monde à l'autre au lieu de le lui
    /// raconter.
    #[serde(rename = "francais")]
    pub french: bool,
    /// La langue du pont — `None` : celle de l'interface. ONTBibleApp#587 :
    /// on peut garder des ponts français sous une interface anglaise, ou
    /// l'inverse. La glose, elle, ne se traduit jamais.
    #[serde(rename = "langue_du_pont")]
    pub bridge_language: Option<crate::domain::register::BridgeLanguage>,
    /// La taille du corps de la traduction, **dans l'unité de l'app**.
    ///
    /// ## Deux échelles, et les confondre est un contresens
    ///
    /// L'app en porte deux, et son code dit pourquoi en nommant l'auteur :
    ///
    /// > Un lecteur atteint de kératocône monte le corps du texte très haut
    /// > pour lire, et n'a aucune raison de faire enfler du même geste une
    /// > barre latérale qui lui mangerait la place où ce texte s'affiche.
    ///
    /// | | l'app | le site |
    /// |---|---|---|
    /// | l'interface | ⌘+ / ⌘−, sept crans de 0,85 à 1,50 | le zoom du navigateur |
    /// | le corps du texte | un curseur, 11 à 28 | **ce champ** |
    ///
    /// Le site n'avait que la première, et par chance elle était déjà juste :
    /// la feuille est tout entière en `rem`, donc le zoom et la taille de
    /// police par défaut du navigateur commandent déjà — c'est le rôle que
    /// `@ScaledMetric` tient chez elle. Ce qui manquait est la seconde.
    ///
    /// ## Pourquoi 11 à 28 et pas un pourcentage
    ///
    /// Ce sont **les bornes du curseur de l'app**, `Slider(in: 11...28,
    /// step: 1)`, et son défaut est 19. Garder son unité plutôt qu'un facteur
    /// rend les deux réglages littéralement comparables : un lecteur à 24 sur
    /// son téléphone est à 24 ici, et la même valeur voyage dans le même
    /// champ. Un pourcentage aurait demandé une conversion — donc un endroit
    /// où se tromper, et un jour où les deux divergent.
    ///
    /// Le site n'applique pas ces points tels quels : son corps de lecture
    /// n'est pas celui de l'app, il a été mesuré ici (§5). Ce qui voyage est
    /// le **rapport au défaut** — 19 laisse le site exactement tel qu'il est.
    #[serde(rename = "corps")]
    pub body: u8,
    /// L'interligne, **dans l'unité de l'app** — `lineSpacing`, de 0,2 à 1,0.
    ///
    /// ## Pourquoi son unité n'est pas celle du web
    ///
    /// SwiftUI compte un **supplément** : `.lineSpacing` s'ajoute à
    /// l'interligne naturel de la fonte, et l'app le multiplie par la taille
    /// du corps. La CSS, elle, compte un **total** — `line-height: 1,68` est
    /// la hauteur entière d'une ligne, fonte comprise.
    ///
    /// Les deux ne se convertissent pas exactement : le supplément naturel de
    /// Literata n'est pas un nombre que ce dépôt connaît. Ce qu'on tient, et
    /// qui suffit, c'est **le défaut et l'amplitude** :
    ///
    /// | | app | site |
    /// |---|---|---|
    /// | défaut | 0,5 | **1,68** — la valeur du §5 |
    /// | plus serré | 0,2 | 1,38 |
    /// | plus aéré | 1,0 | 2,18 |
    ///
    /// Le défaut du site rend donc **exactement** ce qu'il rendait avant ce
    /// réglage, et c'est une condition : le §5 a mesuré 1,68 et dit pourquoi.
    /// Un curseur dont le cran du milieu déplacerait la valeur documentée
    /// changerait la composition de tout le monde pour offrir un réglage à
    /// quelques-uns.
    ///
    /// ## En **dixièmes**, et non en flottant
    ///
    /// L'app le porte en `Double`, mais son curseur avance `step: 0.1` : ce
    /// sont **neuf crans**, pas un continuum. Les compter en entier a trois
    /// effets, et les trois comptent ici :
    ///
    /// - `Preferences` reste `Eq`, donc comparable — un flottant ne l'est pas,
    ///   et c'est ce qui a refusé la première écriture ;
    /// - la sérialisation est exacte : `0.7` ne s'écrit pas en binaire, et un
    ///   aller-retour par `localStorage` peut rendre `0.7000000000000001` ;
    /// - deux réglages identiques se reconnaissent, ce dont un signal a besoin
    ///   pour ne pas se déclencher sur une égalité qui n'en est pas une.
    ///
    /// C'est le même choix que `body`, qui compte des points entiers.
    #[serde(rename = "interligne")]
    pub line_spacing: u8,
    /// Couper les mots en fin de ligne.
    ///
    /// **Éteint par défaut, comme chez l'app**, et sa raison vaut mot pour
    /// mot ici : *« la césure hache les mots, et qui grossit le texte pour le
    /// voir se retrouve avec plus de coupures, pas moins »*. C'est la phrase
    /// qui décide, sur un site dont l'auteur lit à 0,6/10.
    ///
    /// Le site l'avait posée **globalement** sur `p`, donc allumée pour tout
    /// le monde et sans moyen de l'éteindre. Elle devient un réglage du
    /// lecteur, là où elle change quelque chose — dans le corpus.
    #[serde(rename = "coupure")]
    pub hyphenation: bool,
    /// La peau de la page.
    ///
    /// Elle vit ici, avec les niveaux du texte, parce qu'elle vit **au même
    /// endroit chez le lecteur** : une seule clé dans le stockage du
    /// navigateur, un seul panneau, un seul signal. C'est aussi ce que fait
    /// l'app, dont les réglages de lecture portent son `ReadingTheme`.
    ///
    /// Elle ne traverse pas `strip_lemma` pour autant : ce n'est pas un niveau
    /// du texte, et rien ne se retire quand elle change.
    pub theme: Theme,
    /// La fonte du corps, choisie par le lecteur.
    #[serde(rename = "fonte")]
    pub font: Font,
    /// L'habillage de la liseuse — les barres de l'app, ou l'édition du site.
    ///
    /// Comme le thème, il ne traverse pas `strip_lemma` : ce n'est pas un niveau
    /// du texte, et **rien du texte ne change quand il bascule**. C'est ce qui
    /// rend la bascule sûre — elle ne peut pas faire disparaître un mot.
    #[serde(rename = "habillage")]
    pub layout: Layout,
    /// The vault's full book names rather than the short ones — « El Titos »
    /// rather than « Titos ». Off by default: Gloire, 16 December 2026.
    #[serde(rename = "noms_complets")]
    pub full_book_names: bool,
    /// How a numbered book writes its number: *Qorintiyim Alef* or
    /// *1 Qorintiyim*.
    #[serde(rename = "numerotation")]
    pub book_numbering: crate::domain::register::BookNumbering,
    /// The Hebrew of the corpus text (verse, teʿamim) — always one of
    /// [`HebrewFont::FOR_CORPUS`].
    #[serde(
        rename = "hebreu_texte",
        deserialize_with = "HebrewFont::lenient_for_corpus"
    )]
    pub corpus_hebrew_font: HebrewFont,
    /// The Hebrew of the interface: lexicon, entries, introductions, headings.
    #[serde(rename = "hebreu_interface", deserialize_with = "HebrewFont::lenient")]
    pub interface_hebrew_font: HebrewFont,
}

impl Default for Preferences {
    /// Tout est montré, et les versets se tiennent séparés.
    ///
    /// Ce sont les défauts de l'app, repris tels quels — un lecteur qui ouvre
    /// l'un puis l'autre doit voir la même chose. Et c'est le seul défaut
    /// honnête : le site montre d'abord ce que la traduction fait, puis laisse
    /// en retirer.
    fn default() -> Self {
        Self {
            french: true,
            bridge_language: None,
            glosses: true,
            level_3: true,
            continuous: false,
            theme: Theme::Mystique,
            body: Theme::DEFAULT_BODY_SIZE,
            line_spacing: Theme::DEFAULT_LINE_SPACING,
            hyphenation: false,
            font: Font::Literata,
            // **`Auto`, et il a fallu le mesurer pour s'en apercevoir.**
            //
            // Ce champ valait `Application`, alors que le type dit le contraire
            // à deux lignes de sa définition — « `Auto` : c'est le défaut » — et
            // que tout le §8 duodecies en dépend. Un lecteur neuf avait donc
            // « L'application » cochée dans « Vous », jamais « Selon
            // l'appareil » : sur un grand écran, `/fr/liseuse/…` se faisait
            // renvoyer vers la webapp, et la préférence se figeait au premier
            // chargement.
            //
            // Les deux chemins divergeaient en silence : un `ont.lecture`
            // **sans** la clé retombe sur `Layout::default()`, donc `Auto` ;
            // **aucun** `ont.lecture` passe par ici, donc `Application`. Le même
            // lecteur voyait deux sites selon qu'il avait déjà réglé autre
            // chose.
            //
            // ==Un défaut écrit deux fois est un défaut qu'on peut contredire,
            // et le second exemplaire n'a aucune raison d'être relu.==
            //
            // Trouvé le 2 octobre 2026 en vidant le profil d'un simulateur iPad
            // et en relevant ce que la page réécrit toute seule. L'auteur avait
            // la même lecture : *« j'ai l'impression que par défaut on est
            // application dans les settings et pas en selon appareil »*.
            layout: Layout::Auto,
            full_book_names: false,
            book_numbering: crate::domain::register::BookNumbering::Hebrew,
            corpus_hebrew_font: HebrewFont::EzraSil,
            interface_hebrew_font: HebrewFont::EzraSil,
        }
    }
}

impl Preferences {
    /// How books are named, from the two settings.
    pub fn book_naming(self) -> crate::domain::register::BookNaming {
        crate::domain::register::BookNaming {
            full: self.full_book_names,
            numbering: self.book_numbering,
        }
    }

    /// Le corps seul — ni glose, ni translittération.
    ///
    /// C'est ce qu'emploie une citation hors de la liseuse : un aperçu de
    /// messagerie, une carte de partage. Sortie de son appareil critique, où
    /// elle est consultable et attribuée, une glose devient une affirmation
    /// sans recours.
    ///
    /// L'app a la même chose, et sous le même nom d'intention —
    /// `composeBare` force les deux à faux, indépendamment des réglages.
    pub fn bare() -> Self {
        Self {
            // Le registre reste le français : une citation sortie de son
            // appareil critique doit être **reconnaissable**. « Apocalypse »
            // hors contexte situe le lecteur ; « le machazeh de Yohanan » le
            // laisse devant un mot qu'aucune fiche n'accompagne plus.
            french: true,
            // Le français : la signature d'un verset partagé reste « La Bible
            // ONT » dans toutes les langues, et son renvoi avec elle.
            bridge_language: None,
            glosses: false,
            level_3: false,
            continuous: false,
            // Sans effet ici : ni la peau ni la taille ne dépouillent quoi
            // que ce soit, et une citation qui part vers un aperçu de
            // messagerie n'emporte ni couleur ni corps. Les deux champs
            // doivent être remplis, ils n'ont pas à être choisis.
            theme: Theme::Mystique,
            body: Theme::DEFAULT_BODY_SIZE,
            line_spacing: Theme::DEFAULT_LINE_SPACING,
            hyphenation: false,
            font: Font::Literata,
            // Sans effet, comme le thème et le corps : une carte de partage
            // n'a pas de barres à montrer ni d'en-tête à poser. La valeur est
            // là parce que la structure l'exige, et le défaut est le bon —
            // c'est-à-dire celui du type, depuis qu'il l'est aussi plus haut.
            layout: Layout::Auto,
            full_book_names: false,
            book_numbering: crate::domain::register::BookNumbering::Hebrew,
            corpus_hebrew_font: HebrewFont::EzraSil,
            interface_hebrew_font: HebrewFont::EzraSil,
        }
    }
}

/// Applique les réglages à un arbre de nœuds.
///
/// Quatre passes, et l'ordre compte :
///
/// 1. **retirer** les nœuds éteints, en descendant dans les enfants ;
/// 2. **fondre** les fragments de texte devenus voisins — c'est ce qui met les
///    blancs orphelins côte à côte, où on peut les voir ;
/// 3. **rejoindre** les phrases qu'un retour coupe, quand les gloses sont
///    éteintes ([`join_interrupted_sentences`]) ;
/// 4. **resserrer** les blancs.
///
/// Sans la deuxième, les suivantes ne verraient rien : chaque espace serait seul
/// dans son fragment, et parfaitement légitime.
pub fn prepare(nodes: &[Node], preferences: Preferences) -> Vec<Node> {
    let kept = merge(retirer(without_edge_breaks(nodes), preferences));
    // Only in an annotated text: one without a single note has its line breaks
    // for their own sake, and keeps them.
    let annotated = nodes
        .iter()
        .any(|node| matches!(node, Node::Gloss(_) | Node::Hebrew { .. }));
    let kept = if annotated && !preferences.glosses {
        merge(join_interrupted_sentences(kept))
    } else {
        kept
    };
    tighten(kept)
}

/// **Without the glosses, a line ends only between two sentences** (Gloire,
/// 30 December 2026 — the app's `joiningInterruptedSentences`,
/// ONTBibleApp#1101).
///
/// A line of the vault is a line on screen. With the glosses, those breaks air
/// a dense text; without them they cut Bereshit 1:27 in three. A finished
/// sentence keeps its breaks, speech opens on a new line, Hebrew holds its own;
/// everywhere else the sentence goes on, and the break becomes a space.
fn join_interrupted_sentences(nodes: Vec<Node>) -> Vec<Node> {
    let in_gap = |node: &Node| match node {
        Node::Break => true,
        Node::Text(text) => text.trim().is_empty(),
        _ => false,
    };
    let mut output: Vec<Node> = Vec::with_capacity(nodes.len());
    let mut rest = nodes.as_slice();
    while let Some(node) = rest.first() {
        let length = rest.iter().take_while(|node| in_gap(node)).count();
        let (gap, after) = rest.split_at(length);
        if !gap.contains(&Node::Break) {
            output.push(node.clone());
            rest = &rest[1..];
            continue;
        }
        let before = output.last().and_then(edge_text);
        match standing_break(before, after.first().and_then(edge_text)) {
            StandingBreak::All => output.extend_from_slice(gap),
            StandingBreak::One => output.push(Node::Break),
            StandingBreak::None => output.push(Node::Text(" ".into())),
        }
        rest = after;
    }
    output
}

/// What remains of a run of line breaks.
enum StandingBreak {
    All,
    One,
    None,
}

fn standing_break(before: Option<String>, after: Option<String>) -> StandingBreak {
    let last = before.and_then(|text| {
        text.chars()
            .rev()
            .find(|c| !c.is_whitespace() && !"»”’)]\"".contains(*c))
    });
    let first = after.and_then(|text| text.chars().find(|c| !c.is_whitespace()));
    match (last, first) {
        (Some(last), Some(_)) if ".!?…".contains(last) => StandingBreak::All,
        (Some(_), Some('«' | '“')) => StandingBreak::One,
        (Some(_), Some(_)) => StandingBreak::None,
        _ => StandingBreak::All,
    }
}

/// The text a node shows beside a line break; nothing for Hebrew, which holds
/// its line.
fn edge_text(node: &Node) -> Option<String> {
    match node {
        Node::Text(text) => Some(text.clone()),
        Node::Untranslatable { word, .. }
        | Node::Shem { word, .. }
        | Node::CrossReference { label: word, .. }
        | Node::Reference { label: word, .. } => Some(word.clone()),
        Node::Hebrew {
            transliteration, ..
        } => Some(transliteration.clone()),
        Node::Emphasis(children) | Node::Em(children) | Node::Link { children, .. } => {
            Some(children.iter().filter_map(edge_text).collect())
        }
        Node::Gloss(_) | Node::BareHebrew(_) | Node::Break => None,
    }
}

/// Les nœuds d'un verset, sans les sauts de ligne qui le bordent.
///
/// **Un saut de ligne au bord d'un verset n'est pas une coupe, c'est une
/// couture.** Depuis les paragraphes de lecture du vault (décision de Gloire,
/// 16 décembre 2026), les versets d'un même paragraphe se suivent sans ligne
/// vide, et le pipeline les relie par un `break` final : 445 versets en
/// portent un. Rendu tel quel, chaque verset recommencerait une ligne en
/// lecture suivie, et le paragraphe disparaîtrait.
///
/// Le `break` **à l'intérieur** d'un verset — la coupe d'un parallélisme —
/// reste. C'est la règle d'iOS (`ONTTextRenderer`) et d'Android
/// (`withoutEdgeLineBreaks`). Un fragment qui ne porte que des blancs, coincé
/// entre le bord et le saut, tombe avec lui : il ne dit rien.
pub fn without_edge_breaks(nodes: &[Node]) -> &[Node] {
    let blank = |node: &Node| matches!(node, Node::Text(t) if t.trim().is_empty());
    let edge = |node: &Node| matches!(node, Node::Break) || blank(node);
    let mut start = 0;
    let mut end = nodes.len();
    // On ne rogne des blancs que s'ils mènent à un saut : un verset qui
    // commence par une espace garde son espace.
    if nodes[start..end]
        .iter()
        .take_while(|n| edge(n))
        .any(|n| matches!(n, Node::Break))
    {
        while start < end && edge(&nodes[start]) {
            start += 1;
        }
    }
    if nodes[start..end]
        .iter()
        .rev()
        .take_while(|n| edge(n))
        .any(|n| matches!(n, Node::Break))
    {
        while end > start && edge(&nodes[end - 1]) {
            end -= 1;
        }
    }
    &nodes[start..end]
}

fn retirer(nodes: &[Node], p: Preferences) -> Vec<Node> {
    nodes
        .iter()
        .filter_map(|node| match node {
            Node::Gloss(_) if !p.glosses => None,
            Node::Hebrew { .. } | Node::BareHebrew(_) if !p.level_3 => None,

            // Les conteneurs sont conservés, mais leur contenu est nettoyé :
            // une glose peut en contenir une autre, et une accentuation peut
            // contenir une translittération.
            Node::Gloss(children) => Some(Node::Gloss(retirer(children, p))),
            Node::Emphasis(children) => Some(Node::Emphasis(retirer(children, p))),
            Node::Em(children) => Some(Node::Em(retirer(children, p))),
            Node::Link { href, children } => Some(Node::Link {
                href: href.clone(),
                children: retirer(children, p),
            }),

            other => Some(other.clone()),
        })
        .collect()
}

/// Fond les fragments de texte devenus voisins.
///
/// **Récursive**, et ça n'allait pas de soi : un niveau 3 retiré à l'intérieur
/// d'une glose laisse deux fragments voisins *dans la glose*. Une fusion qui ne
/// travaillerait qu'au premier niveau ne les verrait jamais, et la glose
/// garderait son double blanc.
fn merge(nodes: Vec<Node>) -> Vec<Node> {
    let mut output: Vec<Node> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let node = match node {
            Node::Gloss(children) => Node::Gloss(merge(children)),
            Node::Emphasis(children) => Node::Emphasis(merge(children)),
            Node::Em(children) => Node::Em(merge(children)),
            Node::Link { href, children } => Node::Link {
                href,
                children: merge(children),
            },
            other => other,
        };
        match (output.last_mut(), node) {
            (Some(Node::Text(previous)), Node::Text(next)) => previous.push_str(&next),
            (_, other) => output.push(other),
        }
    }
    output
}

/// Resserre les blancs qu'a laissés le retrait.
///
/// Deux règles, et la seconde est de la typographie française :
///
/// * une suite de blancs devient **une** espace ;
/// * l'espace disparaît devant `,` `.` `)` `]` `…`, jamais devant `:` `;` `!`
///   `?` `»`, qui en veulent une.
///
/// Le premier fragment perd son blanc de tête, le dernier son blanc de queue :
/// une glose en début de verset laissait la ligne commencer par un blanc.
fn tighten(nodes: Vec<Node>) -> Vec<Node> {
    let last = nodes.len().saturating_sub(1);
    nodes
        .into_iter()
        .enumerate()
        .map(|(rank, node)| match node {
            Node::Text(text) => Node::Text(tighten_text(
                &without_empty_parentheses(&text),
                rank == 0,
                rank == last,
            )),
            Node::Gloss(children) => Node::Gloss(tighten(children)),
            Node::Emphasis(children) => Node::Emphasis(tighten(children)),
            Node::Em(children) => Node::Em(tighten(children)),
            Node::Link { href, children } => Node::Link {
                href,
                children: tighten(children),
            },
            other => other,
        })
        // Un fragment devenu vide n'a plus rien à faire là : il ferait un nœud
        // de texte sans texte, que le rendu traduirait en balise vide.
        .filter(|node| !matches!(node, Node::Text(t) if t.is_empty()))
        .collect()
}

/// Les parenthèses qu'un niveau 3 éteint laisse vides, et le blanc qui les
/// précède : « basar () » redevient « basar ».
///
/// Le nœud hébreu part, mais quand ses parenthèses vivent dans le texte
/// voisin, elles restent — et la fusion des fragments les rapproche en
/// « () ». ONTBibleApp#751 : `\s*\(\s*\)` tombe après la fusion. Écrit à la
/// main : le domaine compile aussi en wasm, sans `regex`.
fn without_empty_parentheses(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        let after = &rest[open + 1..];
        let inner = after.len() - after.trim_start().len();
        if after[inner..].starts_with(')') {
            output.push_str(rest[..open].trim_end());
            rest = &after[inner + 1..];
        } else {
            output.push_str(&rest[..=open]);
            rest = after;
        }
    }
    output.push_str(rest);
    output
}

fn tighten_text(text: &str, first: bool, last: bool) -> String {
    let mut output = String::with_capacity(text.len());
    let mut pending_blank = false;

    for character in text.chars() {
        if character.is_whitespace() {
            pending_blank = true;
            continue;
        }
        if pending_blank {
            pending_blank = false;
            // L'espace ne survit pas devant la ponctuation qui n'en veut pas —
            // ni au tout début du verset.
            let is_closing = matches!(character, ',' | '.' | ')' | ']' | '…');
            if !is_closing && !(first && output.is_empty()) {
                output.push(' ');
            }
        }
        output.push(character);
    }

    // Le blanc de queue ne survit qu'au milieu : il sépare de ce qui suit.
    //
    // La condition porte sur `first`, **pas** sur « le fragment est vide ».
    // Un fragment qui ne contient qu'une espace est le cas le plus courant du
    // corpus : c'est celui qui sépare un intraduisible de sa translittération.
    // Le vider parce qu'il ne reste rien à sa gauche collait les deux mots —
    // et il l'aurait fait même quand on n'éteint rien du tout.
    if pending_blank && !last && !(first && output.is_empty()) {
        output.push(' ');
    }
    output
}

#[cfg(test)]
mod tests {

    /// What a reader without glosses sees, a line break shown as `/`.
    fn without_glosses(nodes: &[Node]) -> String {
        let bare = Preferences::bare();
        prepare(nodes, bare)
            .iter()
            .map(|node| match node {
                Node::Break => "/".to_owned(),
                other => edge_text(other).unwrap_or_default(),
            })
            .collect()
    }

    fn text(text: &str) -> Node {
        Node::Text(text.into())
    }

    fn note() -> Node {
        Node::Gloss(vec![text("note")])
    }

    /// Bereshit 1:27, shortened.
    #[test]
    fn a_cut_sentence_reads_in_one_go() {
        let nodes = [
            text("comme son représentant fonctionnel "),
            Node::Hebrew {
                transliteration: "bə-tsalmō".into(),
                hebrew: "בְּצַלְמוֹ".into(),
                target: None,
                trailing: Vec::new(),
            },
            text(" —"),
            Node::Break,
            text("comme représentant il l'orchestra —"),
            Node::Break,
            text("mâle et femelle "),
            note(),
            text(" il les orchestra."),
        ];
        assert_eq!(
            without_glosses(&nodes),
            "comme son représentant fonctionnel — comme représentant il l'orchestra — \
             mâle et femelle il les orchestra."
        );
        let with_glosses = prepare(&nodes, Preferences::default());
        let breaks = |nodes: &[Node]| nodes.iter().filter(|n| **n == Node::Break).count();
        assert_eq!(breaks(&with_glosses), 2, "the vault's lines stay");
    }

    #[test]
    fn the_ends_of_sentences_and_speech_stay_on_their_line() {
        for (before, breaks, after, expected) in [
            (
                "ʾĔlohīm formula :",
                1,
                "« Faisons »",
                "ʾĔlohīm formula :/« Faisons »",
            ),
            (
                "Lèmèkh dit :",
                2,
                "« Entendez »",
                "Lèmèkh dit :/« Entendez »",
            ),
            (
                "la Lumière. »",
                1,
                "Et la Lumière",
                "la Lumière. »/Et la Lumière",
            ),
            (
                "Où es-tu ?",
                1,
                "Et il répondit",
                "Où es-tu ?/Et il répondit",
            ),
            ("L'un.", 2, "L'autre", "L'un.//L'autre"),
            (
                "mangeras pas —",
                2,
                "frappé soit",
                "mangeras pas — frappé soit",
            ),
        ] {
            let mut nodes = vec![text(before)];
            nodes.extend(std::iter::repeat_n(Node::Break, breaks));
            nodes.extend([text(after), note()]);
            assert_eq!(without_glosses(&nodes), expected);
        }
    }

    /// Written in lines, without a note: the lines are the text's own.
    #[test]
    fn a_text_without_notes_keeps_its_lines() {
        let nodes = [text("un vers,"), Node::Break, text("puis l'autre")];
        assert_eq!(without_glosses(&nodes), "un vers,/puis l'autre");
        let hebrew = [
            Node::BareHebrew("אוֹר".into()),
            Node::Break,
            text("la lumière"),
            note(),
        ];
        let shown = prepare(
            &hebrew,
            Preferences {
                level_3: true,
                ..Preferences::bare()
            },
        );
        assert!(shown.contains(&Node::Break), "Hebrew holds its line");
    }

    /// Un niveau 3 éteint ne laisse pas « () » derrière lui.
    #[test]
    fn empty_parentheses_fall() {
        assert_eq!(without_empty_parentheses("basar () et"), "basar et");
        assert_eq!(without_empty_parentheses("basar ( )."), "basar.");
        assert_eq!(without_empty_parentheses("(texte) reste"), "(texte) reste");
        assert_eq!(without_empty_parentheses("rien"), "rien");
    }

    /// Le saut qui coud deux versets d'un paragraphe tombe ; celui qui coupe
    /// un parallélisme reste.
    #[test]
    fn edge_breaks_fall_inner_breaks_stay() {
        let nodes = vec![
            Node::Text("premier hémistiche,".into()),
            Node::Break,
            Node::Text("second.".into()),
            Node::Text(" ".into()),
            Node::Break,
        ];
        assert_eq!(
            without_edge_breaks(&nodes),
            &nodes[..3],
            "le saut final et son blanc tombent, le saut du milieu reste"
        );
        let leading = vec![Node::Break, Node::Text("mot".into())];
        assert_eq!(without_edge_breaks(&leading), &leading[1..]);
        let plain = vec![Node::Text(" mot ".into())];
        assert_eq!(without_edge_breaks(&plain), &plain[..]);
        assert!(without_edge_breaks(&[Node::Break]).is_empty());
        assert!(without_edge_breaks(&[]).is_empty());
    }
    /// Un lecteur qui n'a rien réglé laisse l'appareil décider.
    ///
    /// `Preferences::default()` posait `Application` quand le type dit `Auto`
    /// deux lignes sous sa définition. « Selon l'appareil » n'était donc jamais
    /// en vigueur : sur un grand écran, `/fr/liseuse/…` se faisait renvoyer
    /// vers la webapp, et la préférence se figeait au premier chargement.
    ///
    /// Trouvé le 2 octobre 2026 en vidant le profil d'un simulateur et en
    /// relevant ce que la page réécrit toute seule.
    #[test]
    fn new_reader_on_large_screen_sees_the_edition() {
        // La propriété est écrite par son **effet**, et non par l'égalité des
        // deux défauts : c'est ce qu'un lecteur obtient qui s'était inversé, et
        // une épreuve qui compare deux constantes ne dit pas ce qu'elle protège.
        assert_eq!(
            Preferences::default().layout.resolve(true),
            Tree::Reader,
            "sur un grand écran, un lecteur qui n'a rien réglé doit voir l'édition"
        );
        assert_eq!(
            Preferences::default().layout.resolve(false),
            Tree::Webapp,
            "sur un téléphone, le même lecteur doit voir l'app"
        );
    }

    /// Les deux chemins qui mènent à un habillage par défaut disent la même
    /// chose.
    ///
    /// Un `ont.lecture` **sans** la clé retombe sur `Layout::default()` ;
    /// **aucun** `ont.lecture` passe par `Preferences::default()`. Les deux
    /// valeurs ont divergé pendant tout le chantier des deux arbres, et le même
    /// lecteur voyait deux sites selon qu'il avait déjà réglé autre chose.
    ///
    /// ==Un défaut écrit deux fois est un défaut qu'on peut contredire.==
    #[test]
    fn both_layout_defaults_agree() {
        assert_eq!(
            Preferences::default().layout,
            Layout::default(),
            "le défaut des préférences doit être celui du type"
        );
    }

    /// La sérialisation d'un habillage **est** la clé que le script relit.
    ///
    /// Le script d'avant-rendu lit `ont.lecture` et compare `o.habillage` aux
    /// clés qu'il connaît : si `serde` rendait « Auto » là où le script attend
    /// « auto », le lecteur retomberait sur le défaut sans qu'aucune erreur ne
    /// le dise — et la préférence paraîtrait ne pas tenir d'une visite à
    /// l'autre. C'est la garde du thème, pour la même raison.
    #[test]
    fn layout_serialization_is_its_key() {
        for layout in Layout::ALL {
            let json = serde_json::to_string(&layout).expect("un habillage se sérialise");
            assert_eq!(
                json,
                format!("\"{}\"", layout.key()),
                "{layout:?} ne se sérialise pas comme sa clé"
            );
        }
    }

    /// Les trois habillages se distinguent, jusque dans leur note.
    ///
    /// Un sélecteur dont deux lignes disent la même chose ne choisit rien.
    #[test]
    fn three_layouts_are_distinct() {
        for (i, a) in Layout::ALL.into_iter().enumerate() {
            for b in Layout::ALL.into_iter().skip(i + 1) {
                assert_ne!(a.key(), b.key(), "{a:?} et {b:?} partagent leur clé");
                assert_ne!(
                    a.label(),
                    b.label(),
                    "{a:?} et {b:?} partagent leur libellé"
                );
                assert_ne!(a.note(), b.note(), "{a:?} et {b:?} partagent leur note");
            }
        }
    }

    /// `Auto` se résout par la largeur, les deux autres l'ignorent.
    ///
    /// C'est la **seule** traduction d'un souhait en fait, et le script de
    /// l'en-tête la rejoue en JavaScript. Les deux sens sont éprouvés : un
    /// habillage explicite ne doit pas se laisser fléchir par l'écran, sans quoi
    /// « l'application partout » ne voudrait rien dire.
    #[test]
    fn auto_resolves_by_width_and_the_others_do_not() {
        assert_eq!(Layout::Auto.resolve(true), Tree::Reader);
        assert_eq!(Layout::Auto.resolve(false), Tree::Webapp);
        for grand in [true, false] {
            assert_eq!(Layout::Edition.resolve(grand), Tree::Reader);
            assert_eq!(Layout::Application.resolve(grand), Tree::Webapp);
        }
    }

    /// Un arbre se reconnaît à son chemin, et le mot voisin ne le trompe pas.
    ///
    /// `/fr/webappnt-ils` n'est pas sous `/fr/webapp` — c'est le piège que
    /// `is_reader` a déjà payé, et `from_path` emploie la même forme.
    #[test]
    fn tree_is_recognized_without_overflow() {
        assert_eq!(Tree::from_path("/fr/reader"), Some(Tree::Reader));
        assert_eq!(Tree::from_path("/fr/reader/"), Some(Tree::Reader));
        assert_eq!(Tree::from_path("/fr/bible/bereshit"), Some(Tree::Webapp));
        assert_eq!(Tree::from_path("/fr/lexicon"), Some(Tree::Webapp));
        assert_eq!(Tree::from_path("/fr/bibles"), None);
        // The old segment is no tree any more: it is redirected (`main.rs`).
        assert_eq!(Tree::from_path("/fr/webapp/bible/bereshit"), None);
        assert_eq!(Tree::from_path("/fr/why"), None);
        assert_eq!(Tree::from_path("/fr/liseusement"), None);
        assert_eq!(Tree::from_path("/fr"), None);
        assert_eq!(Tree::from_path("/fr/app"), None);
    }

    /// Every prefix of a tree starts at its root, and the trees do not overlap.
    #[test]
    fn prefixes_start_at_the_root() {
        for tree in super::Tree::ALL {
            for prefix in tree.prefixes() {
                assert!(prefix.starts_with(&tree.root()), "{prefix}");
                assert_eq!(super::Tree::from_path(&prefix), Some(tree), "{prefix}");
            }
            assert_eq!(tree.other().other(), tree);
            assert_ne!(tree.other(), tree);
        }
    }

    use super::*;

    /// Un verset réel, dans la forme que le pipeline produit : le mot, sa
    /// translittération, sa glose, puis la suite de la phrase.
    fn verse() -> Vec<Node> {
        vec![
            Node::Text("Quand ".into()),
            Node::Untranslatable {
                word: "Elohim".into(),
                lemma: "elohim".into(),
            },
            Node::Text(" ".into()),
            Node::Hebrew {
                transliteration: "elohim".into(),
                hebrew: "אֱלֹהִים".into(),
                target: None,
                trailing: Vec::new(),
            },
            Node::Text(" ".into()),
            Node::Gloss(vec![Node::Text("nom divin laissé intact".into())]),
            Node::Text(" commença à orchestrer".into()),
        ]
    }

    #[test]
    fn by_default_nothing_is_removed() {
        assert_eq!(prepare(&verse(), Preferences::default()), verse());
    }

    /// Le fragment qui ne contient qu'une espace est le plus courant du
    /// corpus : celui qui sépare un intraduisible de sa translittération. Une
    /// version de `tighten` le vidait, et collait les deux mots — sans qu'on
    /// ait rien éteint.
    #[test]
    fn lone_space_between_two_nodes_survives() {
        let nodes = vec![
            Node::Untranslatable {
                word: "Elohim".into(),
                lemma: "elohim".into(),
            },
            Node::Text(" ".into()),
            Node::Emphasis(vec![Node::Text("Cieux".into())]),
        ];
        assert_eq!(prepare(&nodes, Preferences::default()), nodes);
    }

    #[test]
    fn turning_off_glosses_leaves_level_3_alone() {
        let p = Preferences {
            glosses: false,
            ..Default::default()
        };
        let result = prepare(&verse(), p);
        assert!(!result.iter().any(|n| matches!(n, Node::Gloss(_))));
        assert!(result.iter().any(|n| matches!(n, Node::Hebrew { .. })));
    }

    #[test]
    fn turning_off_level_3_leaves_glosses_alone() {
        let p = Preferences {
            level_3: false,
            ..Default::default()
        };
        let result = prepare(&verse(), p);
        assert!(!result.iter().any(|n| matches!(n, Node::Hebrew { .. })));
        assert!(result.iter().any(|n| matches!(n, Node::Gloss(_))));
    }

    /// Le point de tout ce module : le corps reste **une phrase**, pas une
    /// phrase trouée de blancs.
    #[test]
    fn removal_leaves_no_blank_behind() {
        let result = prepare(&verse(), Preferences::bare());
        assert_eq!(
            result,
            vec![
                Node::Text("Quand ".into()),
                Node::Untranslatable {
                    word: "Elohim".into(),
                    lemma: "elohim".into(),
                },
                Node::Text(" commença à orchestrer".into()),
            ]
        );
    }

    /// Le cas qui a mordu sur les aperçus de messagerie : la glose se pose
    /// avant la virgule.
    #[test]
    fn punctuation_closes_up_on_the_word() {
        let nodes = vec![
            Node::Text("ni habitant ".into()),
            Node::Gloss(vec![Node::Text("tohu wa-bohu".into())]),
            Node::Text(", et la face".into()),
        ];
        assert_eq!(
            prepare(&nodes, Preferences::bare()),
            vec![Node::Text("ni habitant, et la face".into())]
        );
    }

    /// Et le français garde l'espace qu'il exige devant les autres signes.
    #[test]
    fn colon_keeps_its_space() {
        let nodes = vec![
            Node::Text("Il dit ".into()),
            Node::Gloss(vec![Node::Text("wayomer".into())]),
            Node::Text(" : que".into()),
        ];
        assert_eq!(
            prepare(&nodes, Preferences::bare()),
            vec![Node::Text("Il dit : que".into())]
        );
    }

    /// Une glose en tête de verset laissait la ligne commencer par un blanc.
    #[test]
    fn verse_does_not_start_with_blank() {
        let nodes = vec![
            Node::Gloss(vec![Node::Text("incise".into())]),
            Node::Text(" Et la Terre".into()),
        ];
        assert_eq!(
            prepare(&nodes, Preferences::bare()),
            vec![Node::Text("Et la Terre".into())]
        );
    }

    /// Une accentuation **survit** à l'extinction des niveaux — c'est la
    /// règle de l'app, et elle tient au sens : il appartient au corps.
    /// Mais ses enfants sont nettoyés.
    #[test]
    fn emphasis_survives_but_its_content_is_cleaned() {
        let nodes = vec![Node::Emphasis(vec![
            Node::Text("Cieux".into()),
            Node::Hebrew {
                transliteration: "shamayim".into(),
                hebrew: "שָׁמַיִם".into(),
                target: None,
                trailing: Vec::new(),
            },
        ])];
        assert_eq!(
            prepare(&nodes, Preferences::bare()),
            vec![Node::Emphasis(vec![Node::Text("Cieux".into())])]
        );
    }

    /// Un intraduisible ne s'éteint jamais : il est le texte, pas son
    /// commentaire.
    #[test]
    fn untranslatable_is_never_turned_off() {
        let result = prepare(&verse(), Preferences::bare());
        assert!(result
            .iter()
            .any(|n| matches!(n, Node::Untranslatable { .. })));
    }

    /// Une glose qui en contient une autre est retirée en entier, et une glose
    /// conservée voit ses enfants nettoyés.
    #[test]
    fn cleanup_descends_into_children() {
        let nodes = vec![Node::Gloss(vec![
            Node::Text("forme de ".into()),
            Node::Hebrew {
                transliteration: "eloah".into(),
                hebrew: "אֱלוֹהַּ".into(),
                target: None,
                trailing: Vec::new(),
            },
            Node::Text(" au pluriel".into()),
        ])];
        let p = Preferences {
            level_3: false,
            ..Default::default()
        };
        assert_eq!(
            prepare(&nodes, p),
            vec![Node::Gloss(vec![Node::Text("forme de au pluriel".into())])]
        );
    }
}

/// Le corps d'une suite de nœuds, en texte plat.
///
/// C'est [`Preferences::bare`] suivi d'un aplatissement : ce qu'on cite hors de
/// la liseuse — un aperçu de messagerie, une carte de partage.
///
/// Il vit ici et non dans [`crate::domain::text`] pour que la règle de
/// nettoyage n'existe **qu'une fois**. Elle y était écrite une seconde fois, et
/// deux copies d'une règle typographique finissent toujours par diverger d'un
/// signe que personne ne remarque.
pub fn body(nodes: &[Node]) -> String {
    fn flatten(nodes: &[Node], output: &mut String) {
        for node in nodes {
            match node {
                Node::Text(t) => output.push_str(t),
                // Le libellé du renvoi **est** du corps de texte : « déjà posé
                // en ((la-chuqqah|cette disposition)) » se lit d'une traite, et
                // l'omettre trouerait la phrase.
                // La référence biblique aussi : « comme il est dit en
                // *Genèse* 9:27 » est une phrase, et retirer la référence la
                // couperait en deux.
                Node::Untranslatable { word, .. }
                | Node::Shem { word, .. }
                | Node::CrossReference { label: word, .. }
                | Node::Reference { label: word, .. } => output.push_str(word),
                Node::Emphasis(children) | Node::Em(children) | Node::Link { children, .. } => {
                    flatten(children, output)
                }
                Node::Break => output.push(' '),
                // `prepare` les a déjà retirés ; le cas reste pour que le
                // compilateur signale un nouveau niveau qu'on oublierait.
                Node::Gloss(_) | Node::Hebrew { .. } | Node::BareHebrew(_) => {}
            }
        }
    }

    let mut output = String::new();
    flatten(&prepare(nodes, Preferences::bare()), &mut output);
    output
}

#[cfg(test)]
mod reader_tests {
    use super::is_reader;

    #[test]
    fn three_corpus_pages_carry_the_skin() {
        // La peau vaut sous **les deux arbres** : un lecteur qui a choisi le
        // parchemin le garde qu'il lise dans l'édition ou dans l'app.
        for tree in super::Tree::ALL {
            for path in [
                crate::domain::paths::bible(tree),
                crate::domain::paths::book(tree, "bereshit"),
                crate::domain::paths::unit(tree, "bereshit", "bereshit-1"),
                crate::domain::paths::lexicon(tree),
                crate::domain::paths::entry(tree, "bara"),
                crate::domain::paths::account(tree),
                crate::domain::paths::search(tree),
            ] {
                assert!(is_reader(&path), "{path} devrait porter la peau du lecteur");
            }
        }
    }

    #[test]
    fn edition_keeps_the_aubergine_night() {
        for path in [
            "/fr",
            "/fr/why",
            "/fr/l-auteur",
            "/fr/app",
            "/fr/what-ont-is-not",
            "/fr/privacy",
            "/fr/terms",
            "/",
        ] {
            assert!(!is_reader(path), "{path} est l'édition");
        }
    }

    /// Un préfixe n'est pas une frontière.
    ///
    /// `/fr/webappnt-ils` commence par `/fr/webapp`. Aucune de ces adresses
    /// n'existe aujourd'hui — et c'est justement pourquoi l'épreuve compte :
    /// le jour où l'une d'elles naîtra, personne ne pensera à revenir ici.
    #[test]
    fn prefix_does_not_overflow_into_neighbor_word() {
        for path in ["/fr/biblement", "/fr/lexiconnes", "/fr/searching"] {
            assert!(!is_reader(path), "{path} n'est pas la liseuse");
        }
    }

    /// La barre finale ne change rien — un routeur peut la poser ou non.
    #[test]
    fn trailing_slash_has_no_effect() {
        assert!(is_reader("/fr/bible/"));
        assert!(!is_reader("/fr/"));
    }
}

#[cfg(all(test, feature = "ssr"))]
mod body_tests {
    use super::{HebrewFont, Preferences, Theme};

    /// ## Les bornes du curseur sont celles de l'app, et c'est mesuré
    ///
    /// L'app les écrit une fois, dans `TaillesAuClavier.corps`, avec sa raison :
    ///
    /// > Les bornes du corps du texte — **les mêmes que le curseur des
    /// > réglages**, `Slider(in: 11...28, step: 1)`. Écrites une fois ici,
    /// > employées par les deux, pour qu'un raccourci ne puisse pas atteindre
    /// > une valeur que le curseur refuse.
    ///
    /// Le site fait la même chose d'un cran plus loin : il ne les recopie pas,
    /// il les **relit chez elle**. Le jour où l'auteur élargit son curseur, ce
    /// test rougit ici — et l'écart se voit avant qu'un lecteur ne trouve deux
    /// amplitudes différentes sur ses deux appareils.
    ///
    /// C'est la même forme que le témoin des couleurs, et pour la même raison :
    /// **une valeur copropriétaire de deux parties se garde par une mesure**,
    /// jamais par une transcription.
    ///
    /// Le défaut, lui, n'est pas dans ce fichier-là — il vit dans
    /// `ReadingPreferences.default`. On le relève à part.
    #[test]
    fn bounds_are_those_of_the_apps_slider() {
        let path = "../ONTBibleApp/app/MacSources/TaillesAuClavier.swift";
        let source = std::fs::read_to_string(path).unwrap_or_else(|error| {
            panic!(
                "  {path} est illisible : {error}\n\
                 \n\
                 Les trois dépôts se rangent côte à côte sous `~/ONTBible/`, et\n\
                 la CI les clone ainsi. Sans le voisin, cette garde ne peut pas\n\
                 mesurer — et elle refuse plutôt que de se taire."
            )
        });

        let line = source
            .lines()
            .find(|l| l.contains("static let corps"))
            .unwrap_or_else(|| {
                panic!(
                    "  `static let corps` a disparu de TaillesAuClavier.swift.\n\
                     Les bornes ont changé de nom ou de place : les relever et\n\
                     remettre ce test d'accord avec elles."
                )
            });

        // `static let corps: ClosedRange<Double> = 11...28`
        let range = line.split('=').nth(1).expect("une affectation").trim();
        let (lower, upper) = range.split_once("...").unwrap_or_else(|| {
            panic!("  les bornes ne s'écrivent plus `bas...haut` : « {range} »")
        });

        assert_eq!(
            (lower.trim(), upper.trim()),
            (
                Theme::MIN_BODY_SIZE.to_string().as_str(),
                Theme::MAX_BODY_SIZE.to_string().as_str()
            ),
            "le curseur de l'app va de {lower} à {upper} ; le site dit {} à {}",
            Theme::MIN_BODY_SIZE,
            Theme::MAX_BODY_SIZE
        );
    }

    /// ## Les sept fontes sont celles de l'app, libellés et notes compris
    ///
    /// Relues dans `ReadingFont`, jamais recopiées. Trois choses y sont
    /// vérifiées, et la troisième est la moins évidente :
    ///
    /// - **le nombre**, pour qu'une fonte ajoutée là-bas rougisse ici plutôt
    ///   que de manquer en silence dans un menu ;
    /// - **les libellés**, parce qu'un lecteur qui passe du téléphone au site
    ///   cherche le même mot ;
    /// - **les notes**, pour la même raison, et parce qu'elles ont été écrites
    ///   pour un usage précis — « de quoi choisir sans être typographe ».
    ///
    /// C'est le témoin des couleurs, transposé au texte : une valeur
    /// copropriétaire de deux parties se garde par une mesure.
    #[test]
    fn an_unknown_hebrew_font_falls_back_without_losing_the_rest() {
        let stored = r#"{"gloses":false,"hebreu_texte":"open-sans","hebreu_interface":"comic"}"#;
        let read: Preferences = serde_json::from_str(stored).expect("lenient");
        assert!(!read.glosses, "the other settings survive");
        assert_eq!(read.corpus_hebrew_font, HebrewFont::EzraSil);
        assert_eq!(read.interface_hebrew_font, HebrewFont::EzraSil);
    }

    #[test]
    fn the_corpus_only_takes_faces_that_hold_the_teamim() {
        let stored = r#"{"hebreu_texte":"alef","hebreu_interface":"alef"}"#;
        let read: Preferences = serde_json::from_str(stored).expect("lenient");
        assert_eq!(
            read.corpus_hebrew_font,
            HebrewFont::EzraSil,
            "Alef has no taʿam"
        );
        assert_eq!(read.interface_hebrew_font, HebrewFont::Alef);

        let stored = r#"{"hebreu_texte":"cardo"}"#;
        let read: Preferences = serde_json::from_str(stored).expect("lenient");
        assert_eq!(read.corpus_hebrew_font, HebrewFont::Cardo);
    }

    #[test]
    fn hebrew_fonts_round_trip_through_storage() {
        for font in HebrewFont::ALL {
            let prefs = Preferences {
                interface_hebrew_font: font,
                ..Preferences::default()
            };
            let json = serde_json::to_string(&prefs).expect("serialisable");
            assert!(json.contains(&format!(r#""hebreu_interface":"{}""#, font.attribute())));
            let back: Preferences = serde_json::from_str(&json).expect("readable");
            assert_eq!(back, prefs);
        }
    }

    /// Each face's `size-adjust` in the sheet is `0.705 / bet height`: a face
    /// changed in one place and not the other would make the Hebrew shrink or
    /// swell, and nothing else would say so.
    #[test]
    fn size_adjust_matches_the_bet_heights() {
        let sheet = std::fs::read_to_string("style/main.css").expect("the sheet");
        for font in HebrewFont::ALL.into_iter().skip(1) {
            let family = format!("font-family: \"{}\";", font.family());
            let block = sheet
                .split("@font-face")
                .find(|block| block.contains(&family))
                .unwrap_or_else(|| panic!("no @font-face for {}", font.family()));
            let declared: f64 = block
                .split("size-adjust:")
                .nth(1)
                .and_then(|rest| rest.split('%').next())
                .and_then(|n| n.trim().parse().ok())
                .unwrap_or_else(|| panic!("no size-adjust for {}", font.family()));
            let expected = 100.0 * HebrewFont::EzraSil.bet_height() / font.bet_height();
            assert!(
                (declared - expected).abs() < 0.05,
                "{}: size-adjust {declared}% instead of {expected:.2}%",
                font.family()
            );
        }
    }

    #[test]
    fn fonts_are_the_apps() {
        let path = "../ONTBibleApp/app/Packages/ONTKit/Sources/ONTKit/Reader/Reader.swift";
        let source = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("  {path} est illisible : {error}"));

        // **Borner au bon type avant de relever.** Le premier jet prenait le
        // premier `public var label` du fichier — c'était celui des cinq
        // couleurs de surlignage, et l'épreuve a rendu « Or, Olive, Ciel, Rose,
        // Violet ». Elle a rougi, donc elle a fait son travail ; mais un relevé
        // qui n'est pas borné mesure ce qu'il croise, pas ce qu'il cherche.
        let source = source
            .split("public enum ReadingFont")
            .nth(1)
            .unwrap_or_else(|| panic!("  `ReadingFont` a disparu de Reader.swift"))
            .split("\n}")
            .next()
            .expect("un bloc non vide rend au moins un fragment");

        /// Relève les membres droits d'un `switch` de `ReadingFont`.
        ///
        /// Le `switch` s'écrit `case .literata: "Literata"` — une ligne par
        /// entrée, la valeur entre guillemets. On les prend dans l'ordre, qui
        /// est celui du menu des deux côtés.
        fn members(source: &str, after: &str) -> Vec<String> {
            source
                .split(after)
                .nth(1)
                .unwrap_or_else(|| panic!("  `{after}` a disparu de ReadingFont"))
                .lines()
                .take_while(|l| !l.trim_start().starts_with('}'))
                .filter_map(|l| l.split_once(": \""))
                .filter_map(|(_, remainder)| remainder.split_once('"'))
                .map(|(value, _)| value.to_string())
                .collect()
        }

        let labels = members(source, "public var label: String {");
        let notes = members(source, "public var note: String {");

        assert_eq!(
            labels.len(),
            super::Font::ALL.len(),
            "l'app offre {} fontes, le site {} — {labels:?}",
            labels.len(),
            super::Font::ALL.len()
        );

        for (i, font) in super::Font::ALL.into_iter().enumerate() {
            assert_eq!(
                font.label(),
                labels[i],
                "le libellé {i} diverge : le site dit « {} », l'app « {} »",
                font.label(),
                labels[i]
            );
            assert_eq!(
                font.note(),
                notes[i],
                "la note de {} diverge :\n  site : {}\n  app  : {}",
                font.label(),
                font.note(),
                notes[i]
            );
        }
    }

    /// ## Les quatre rayons sont ceux d'`ONTRadius`
    ///
    /// Relus dans l'app, en points, et comparés aux jetons de la feuille, en
    /// `rem`. La conversion est à `16 px = 1 rem` — la taille de base d'un
    /// navigateur, que le site ne change jamais (c'est ce qui fait que le zoom
    /// du lecteur commande, §5).
    ///
    /// **Le rayon de la feuille est celui qui valait l'épreuve.** Il est mesuré
    /// et non choisi : « à 22, la carte du Mac se lisait comme une boîte de
    /// dialogue, pas comme une feuille ». Le panneau « aA » du site était
    /// précisément à 22.
    #[test]
    fn radii_are_the_apps() {
        let path =
            "../ONTBibleApp/app/Packages/ONTDesignSystem/Sources/ONTDesignSystem/Tokens/ONTMetrics.swift";
        let source = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("  {path} est illisible : {error}"));
        let sheet = include_str!("../../style/main.css");

        for (there, here) in [
            ("highlight", "--radius-highlight"),
            ("block", "--radius-block"),
            ("card", "--radius-card"),
            ("feuille", "--radius-sheet"),
        ] {
            let points: f64 = source
                .lines()
                .find(|l| l.contains(&format!("static let {there}:")))
                .and_then(|l| l.split('=').nth(1))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or_else(|| panic!("  `ONTRadius.{there}` est illisible"));

            let rem: f64 = sheet
                .lines()
                .find(|l| l.trim_start().starts_with(&format!("{here}:")))
                .and_then(|l| l.split(':').nth(1))
                .and_then(|v| {
                    v.trim()
                        .trim_end_matches(';')
                        .trim_end_matches("rem")
                        .parse()
                        .ok()
                })
                .unwrap_or_else(|| panic!("  `{here}` est illisible dans style/main.css"));

            assert!(
                (rem * 16.0 - points).abs() < 0.01,
                "{here} vaut {rem} rem soit {} px ; `ONTRadius.{there}` vaut {points} pt",
                rem * 16.0
            );
        }
    }

    /// Le défaut laisse le site **exactement** tel qu'il était.
    ///
    /// `--reading` vaut `corps / 19`. Au défaut il vaut 1, donc `calc(x * 1)`
    /// rend `x` : pas un pixel ne bouge tant que le lecteur n'a pas touché au
    /// réglage. C'est la même sûreté que le portage des couleurs, et c'est
    /// elle qui rend le changement sans risque.
    #[test]
    fn default_is_neutral() {
        let p = super::Preferences::default();
        assert_eq!(p.body, Theme::DEFAULT_BODY_SIZE);
        assert!(
            (f64::from(p.body) / f64::from(Theme::DEFAULT_BODY_SIZE) - 1.0).abs() < f64::EPSILON
        );
    }

    /// Le défaut de l'app, relevé chez elle aussi.
    #[test]
    fn default_is_the_apps() {
        let path = "../ONTBibleApp/app/Packages/ONTKit/Sources/ONTKit/Reader/Reader.swift";
        let source = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("  {path} est illisible : {error}"));
        let line = source
            .lines()
            .find(|l| l.contains("textSize: Double ="))
            .unwrap_or_else(|| {
                panic!("  le défaut de `textSize` a changé de forme dans Reader.swift")
            });
        let value: u8 = line
            .split('=')
            .nth(1)
            .and_then(|v| v.trim().trim_end_matches(',').parse().ok())
            .unwrap_or_else(|| panic!("  défaut illisible : « {line} »"));
        assert_eq!(
            value,
            Theme::DEFAULT_BODY_SIZE,
            "l'app ouvre à {value}, le site dit {}",
            Theme::DEFAULT_BODY_SIZE
        );
    }
}
