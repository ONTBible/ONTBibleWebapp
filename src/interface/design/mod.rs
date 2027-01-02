//! Le design system — la forme, sans le propos.
//!
//! Un composant par fichier, et un fichier par composant. Chacun ignore ce
//! qu'il affiche : `Block` ne sait pas ce qu'il contient, `Portrait` ne sait pas
//! qui il montre. C'est ce qui permet de les composer sans les modifier — et
//! c'est la seule discipline qui empêche un design system de devenir une
//! collection de cas particuliers.
//!
//! ## Rien ne reste ici qui ne serve
//!
//! Un composant que plus aucune page n'emploie est retiré, pas conservé « au
//! cas où ». Sinon quelqu'un le retrouve six mois plus tard, le croit partie du
//! système, et bâtit dessus. `TitreDePage`, `Rule` et `Mention` sont sortis
//! comme ça, chacun après une refonte qui les avait rendus inutiles.
//!
//! Depuis Tailwind, la forme d'un composant vit **dans son fichier**, à côté de
//! son balisage : il n'y a plus de feuille parallèle qui puisse diverger. Les
//! valeurs, elles, ne s'écrivent jamais ici — couleurs, fontes, échelle et
//! mesure viennent des jetons de `style/main.css`.
//!
//! ## La mise en page
//!
//! `Hero` ouvre, `Block` fait tout le reste. Une seule primitive de mise en
//! page : deux finissent toujours par diverger sur un espacement, et personne
//! ne sait plus laquelle fait foi.

pub mod animated_navigation;
pub mod avatar;
mod block;
mod blocks;
mod button;
mod citation;
mod comparison;
mod correspondences;
mod daily_card;
#[cfg(feature = "hydrate")]
mod device_gl;
pub mod device_model;
mod device_scene;
mod device_showcase;
mod release_card;
pub use release_card::ReleaseCard;
#[cfg(any(test, feature = "hydrate"))]
mod devir_scene;
mod digits;
mod door;
#[cfg(feature = "hydrate")]
pub mod door_gl;
#[cfg(any(test, feature = "hydrate"))]
mod door_scene;
mod draft_notice;
mod entry_headings;
mod entry_origin;
mod exergue;
mod extent;
mod feature_cards;
mod fire_sound;
#[cfg(feature = "hydrate")]
mod fire_sound_audio;
mod footer;
mod grouped_list;
mod header;
mod hero;
mod hold_to_scroll;
mod image;
mod language_menu;
mod legal_page;
mod letter_rail;
mod levels_legend;
mod lexicon_filter;
mod link;
mod marks;
mod occurrences;
pub mod open_in_app;
#[cfg(any(test, feature = "hydrate"))]
mod pace;
#[cfg(any(test, feature = "hydrate"))]
mod parvis_scene;
mod portrait;
mod principle;
mod pronunciation_card;
mod reader_navigation;
mod reading_bar;
mod reading_page;
mod reading_settings;
mod resume_card;
mod rich_text;
#[cfg(any(test, feature = "hydrate"))]
mod sanctuary_scene;
mod section_title;
pub mod share_image;
pub mod sheet;
pub mod sheet_page;
mod side_bar;
mod statements_list;
#[cfg(test)]
mod symbol_guards;
pub mod symbols;
mod table_of_contents;
mod temple;
mod temple_air;
#[cfg(feature = "hydrate")]
mod temple_air_gl;
mod temple_controls;
#[cfg(any(test, feature = "hydrate"))]
mod temple_path;
pub mod term_sheet;
mod timeline;
mod torch;
#[cfg(feature = "hydrate")]
mod torch_gl;
mod unit_list;
mod unreadable;
pub mod verse;
mod verse_card;
pub mod verse_selection;
pub mod waiting;

pub use animated_navigation::{direction, DirectionTracker};
pub use avatar::Avatar;
pub use block::Block;
pub use blocks::Blocks;
pub use button::Button;
pub use citation::Quote;
pub use comparison::Comparison;
pub use correspondences::{Correspondence, Correspondences};
pub use daily_card::DailyCard;
pub use device_model::DeviceModel;
pub use device_showcase::DeviceShowcase;
pub use digits::Stats;
pub use door::{traverse, Door, INSIDE};
pub use draft_notice::DraftNotice;
pub use entry_headings::localize_headings;
pub use entry_origin::{origin_label, OriginalScript};
pub use exergue::Epigraph;
pub use extent::extent;
pub use feature_cards::{FeatureCard, FeatureCards};
pub use fire_sound::FireSound;
pub use footer::Footer;
pub use grouped_list::{
    Badge, Chevron, ExpandableRow, Group, ListTitle, Row, SectionFooter, SectionHeader,
};
pub use header::Header;
pub use hero::Hero;
pub use hold_to_scroll::HoldToScroll;
pub use image::image;
pub use language_menu::LanguageMenu;
pub use legal_page::LegalPage;
pub use letter_rail::LetterRail;
pub use levels_legend::LevelsLegend;
pub use lexicon_filter::LexiconFilter;
pub use link::Link;
pub use marks::{ProperName, Term};
pub use occurrences::Occurrences;
mod passage_row;
pub use open_in_app::OpenInApp;
pub use passage_row::PassageRow;
pub use portrait::Portrait;
pub use principle::Principle;
pub use pronunciation_card::PronunciationCard;
pub use reader_navigation::{Opening, ReaderNavigation};
pub use reading_bar::{ReadingBar, SearchButton};
pub use reading_page::{ReadingPage, UnitHeading};
pub use reading_settings::{
    bridge_name, preferences, provide_preferences, register, ReaderSkin, ReadingSettings,
    SettingsControls,
};
pub use resume_card::ResumeCard;
pub use rich_text::{rich, transcribed};
pub use section_title::SectionTitle;
pub use share_image::ShareImage;
#[cfg(feature = "hydrate")]
pub use side_bar::close_menu;
pub use side_bar::SideBar;
pub use statements_list::AffirmationList;
pub use table_of_contents::{PartTableOfContents, TableOfContents};
pub use temple::Temple;
pub use temple_air::TempleAir;
pub use temple_controls::TempleControls;
pub use timeline::{Milestone, Timeline, Title};
pub use torch::Torch;
pub use unit_list::{unit_name, UnitList};
pub use unreadable::{Unreadable, UnreadablePage};
pub use verse::Verse;
pub use verse_card::VerseOfTheDayCard;
pub use verse_selection::{
    cross_reference, marks, provide_marks, provide_selection, selection, toggle, verse_color,
    Marks, Selection, SelectionBar,
};
pub use waiting::Loading;

#[cfg(test)]
mod tests {
    /// La luminance relative d'une couleur, au sens de WCAG 2.
    fn luminance((r, g, b): (f64, f64, f64)) -> f64 {
        fn channel(c: f64) -> f64 {
            let c = c / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
    }

    fn contrast(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// Les quatre thèmes, tels que `scripts/porter-les-jetons.py` les écrit.
    ///
    /// Ces gardes lisaient `style/main.css`, où les treize couleurs du site
    /// étaient des littéraux. Elles n'y sont plus : depuis le portage du
    /// 21 septembre 2026 elles prennent leur valeur dans `jetons.css`, quatre
    /// fois — une par peau — et c'est `ONTColors` qui les décide.
    ///
    /// **La garde a refusé plutôt que de mesurer autre chose**, et c'est ce
    /// qu'on lui demandait : son relevé exigeait un littéral hexadécimal, il a
    /// trouvé `var(--ont-background)`, il s'est arrêté. Une garde qui aurait
    /// « suivi » la variable aurait mesuré la palette du défaut en croyant
    /// mesurer les quatre.
    ///
    /// Elle lit donc les quatre, **par le nom de rôle de l'app** — `ink` et
    /// non `encre`. C'est une table de moins à tenir : les noms du site ne
    /// servent qu'aux classes, et une seconde traduction ici n'aurait fait que
    /// donner une seconde occasion de se tromper.
    const TOKENS: &str = include_str!("../../../style/jetons.css");

    /// Les couleurs d'un thème, composées sur leur propre fond.
    ///
    /// **Les valeurs portent parfois huit chiffres**, et l'ignorer fausserait
    /// tout : `inkSoft` vaut `#E0DBD4AB` sur `sombre`, c'est-à-dire l'encre à
    /// 67 %. Prise pour `#E0DBD4`, elle mesurerait 13,3:1 là où le lecteur en
    /// voit 6,5. On compose donc chaque couche sur le fond du thème avant de
    /// mesurer — ce que fait l'écran.
    fn palette(theme: &str) -> std::collections::HashMap<String, (f64, f64, f64)> {
        let opening = format!("[data-theme='{theme}'] {{");
        let block = TOKENS
            .split(&opening)
            .nth(1)
            .unwrap_or_else(|| panic!("le thème {theme} n'est pas dans style/jetons.css"))
            .split("\n}")
            .next()
            .expect("un bloc non vide rend au moins un fragment");

        let raw: std::collections::HashMap<&str, &str> = block
            .lines()
            .filter_map(|line| line.trim().strip_prefix("--ont-"))
            .filter_map(|line| line.split_once(": "))
            .map(|(role, value)| (role, value.trim_end_matches(';')))
            .collect();

        let read = |value: &str| -> (f64, f64, f64, f64) {
            let hex = value.strip_prefix('#').expect("un jeton est hexadécimal");
            let c = |i: usize| i64::from_str_radix(&hex[i..i + 2], 16).expect("hexa") as f64;
            let alpha = if hex.len() == 8 { c(6) / 255.0 } else { 1.0 };
            (c(0), c(2), c(4), alpha)
        };

        // Le fond, lui, est toujours opaque : il n'a rien sous lui.
        let background = read(raw["background"]);
        let background = (background.0, background.1, background.2);

        raw.iter()
            .map(|(role, value)| {
                let (r, v, b, a) = read(value);
                // Une couche translucide se compose sur le fond de **son**
                // thème, jamais sur celui d'un autre.
                let m = |d: f64, s: f64| (d * a + s * (1.0 - a)).round();
                (
                    role.to_string(),
                    (m(r, background.0), m(v, background.1), m(b, background.2)),
                )
            })
            .collect()
    }

    /// ## Aucune couleur de texte ne descend sous le plancher de la rampe
    ///
    /// Le site tient **6,5:1** — c'est la valeur de `encre-douce` et celle de
    /// `accentuation`, et le commentaire de la feuille dit que la seconde a été
    /// « remontée en clarté à teinte constante » jusque-là. Ce n'est pas AA,
    /// qui s'arrête à 4,5 : c'est le plancher que ce site s'est donné.
    ///
    /// **Rien ne le tenait.** La couche des Shemot est arrivée avec la couleur
    /// du thème sombre de l'app, `#AA7550` : 4,68:1 sur *son* fond, où elle est
    /// juste, mais 4,95:1 sur cette nuit d'aubergine et 4,60:1 sur une
    /// `surface`. Une valeur qui traverse un dépôt se remesure sur le fond
    /// d'arrivée — un fond sombre n'est pas un autre fond sombre.
    ///
    /// Et elle est arrivée **deux fois**, la première étant `#A3704D`, une
    /// version périmée que l'app avait déjà écartée. Les deux échouaient ici,
    /// donc la mesure a tranché sans qu'on ait eu besoin de savoir laquelle
    /// était la bonne. C'est ce qu'on demande à une garde : rendre le même
    /// verdict que la valeur transmise soit à jour ou non.
    ///
    /// Les deux fonds comptent, et il faut les deux : la page se lit sur
    /// `nuit`, mais un verset **désigné** par un lien partagé prend `surface`.
    /// Une couleur qui ne tiendrait que sur le premier serait juste partout
    /// sauf sur la page qu'on partage.
    ///
    /// ## D'où vient 6,4, et pourquoi ce n'est pas 4,5
    ///
    /// AA demande 4,5 pour du texte courant. Le site en exige 6,4 depuis des
    /// semaines, et **la raison n'était écrite nulle part** — or un plancher
    /// sans raison est un plancher qu'on abaisse le jour où il gêne.
    ///
    /// Elle a un nom : le **kératocône** de l'auteur. La cornée déformée
    /// diffuse la lumière ; les bords se dédoublent, les contours proches se
    /// confondent. La marge au-dessus d'AA n'est pas du zèle, c'est ce qu'il
    /// faut pour que *lui* lise sa propre traduction.
    ///
    /// Ce qui en découle dépasse le chiffre, et vaut pour toute la feuille :
    /// **distinguer deux niveaux de texte par la pente est le pire choix
    /// possible.** Un italique se lit à l'inclinaison des jambages, exactement
    /// ce qu'un halo efface. Ce qui tient est la couleur, la taille, l'air
    /// autour — et c'est mesurable, donc c'est ici que ça se garde.
    ///
    /// Trouvé le 30 août 2026 par la session iOS en portant la liseuse sur
    /// Mac. La règle valait pour les trois dépôts et n'était écrite dans aucun.
    /// ## Et depuis le portage, il y a quatre palettes et non une
    ///
    /// `mystique` tient le plancher partout — c'est la peau de ce site, elle a
    /// été mesurée pour ça, et elle ne doit pas bouger. Les trois autres
    /// viennent de l'app et **ne le tiennent pas**. Relevé le 21 septembre
    /// 2026, sur le fond de page :
    ///
    /// | | parchemin | clair | sombre | mystique |
    /// |---|---|---|---|---|
    /// | `accent` | **3,12** | **3,39** | 9,83 | 10,42 |
    /// | `inkSoft` | **4,62** | **4,61** | 6,51 | 6,50 |
    /// | `accentuation` | 8,11 | 8,81 | **6,16** | 6,54 |
    /// | `shem` | 9,57 | 10,40 | **6,14** | 6,51 |
    ///
    /// **L'or sur du clair est le vrai sujet.** `#A6874F` sur du parchemin
    /// donne 3,12:1 — sous AA, qui demande 4,5, et loin des 6,4 d'ici. Sur le
    /// site il porte les titres de section en capitales espacées à 16 px,
    /// c'est-à-dire du texte courant. Ce n'est pas une dette d'ornement.
    ///
    /// Elle n'a pas été corrigée ici, et il faut dire pourquoi : ces valeurs
    /// sont celles de l'app, la corriger d'un côté ferait exactement la
    /// divergence que le portage existe pour empêcher. Elle a été **relevée**,
    /// puis portée à la session iOS.
    ///
    /// ## L'or a été soumis à l'auteur, et il l'a gardé
    ///
    /// **Le 21 septembre 2026**, la session iOS a construit trois versions
    /// réelles de l'app — même chapitre, même passage, une seule valeur
    /// changée — et les a mises sous son œil :
    ///
    /// ```text
    /// #A6874F   3,11:1   aujourd'hui
    /// #866D40   4,50:1   AA, à teinte et saturation constantes
    /// #6A5733   6,40:1   le plancher de ce site
    /// ```
    ///
    /// Il a gardé le premier. « On garde ce qu'il y a aujourd'hui mais
    /// note-le dans un coin si jamais je veux y revenir un jour. »
    ///
    /// C'est **son** œil qui tranche : c'est lui qui lit, et son kératocône
    /// est la raison pour laquelle la question a été posée au lieu d'être
    /// corrigée d'office. Le relevé est dans `ONTBibleApp` PR #327, avec les
    /// quatre emplois texte et la consigne de ne pas « réparer » la valeur en
    /// la trouvant basse.
    ///
    /// **Ces deux lignes-là sortent donc de la dette.** Une garde qui rougit
    /// tous les jours sur une valeur assumée est une garde qu'on apprend à
    /// ignorer — et le jour où elle rougira pour autre chose, personne ne la
    /// lira. Elles restent **mesurées** et tenues par le cliquet ; elles ne
    /// sont simplement plus présentées comme quelque chose à payer.
    ///
    /// Les trois autres lignes n'ont pas été soumises et restent dues.
    /// `inkSoft` est la plus sournoise : c'est la glose, donc le texte qu'on
    /// lit **quand on ne comprend pas**. Elle passe AA à 4,62 et rate le
    /// plancher d'ici.
    ///
    /// Le cliquet serre dans les deux sens, dans les deux cas : une valeur qui
    /// s'améliore fait échouer le test aussi, pour que la table descende avec
    /// le défaut — ou que l'on sache que l'auteur a changé d'avis.
    #[test]
    fn no_text_color_falls_below_the_ramp_floor() {
        const FLOOR: f64 = 6.4;
        const FLOOR_ON_SURFACE: f64 = 4.5;
        /// Ce qu'on tolère d'écart avant de demander la mise à jour de la table.
        const TOLERANCE: f64 = 0.05;

        /// Ce que l'auteur a **regardé et gardé** — thème, rôle, fond, mesure.
        ///
        /// Pas des dettes : des décisions. Trois versions réelles de l'app
        /// sous son œil le 21 septembre 2026, et il a gardé celle-ci.
        const ACCEPTED: [(&str, &str, &str, f64); 4] = [
            ("parchemin", "accent", "background", 3.12),
            ("parchemin", "accent", "surface", 3.31),
            ("clair", "accent", "background", 3.39),
            ("clair", "accent", "surface", 3.39),
        ];

        /// Ce qui n'a pas été soumis, et reste dû.
        ///
        /// Des manques relevés, pas des cibles — mais on ne les efface pas en
        /// les inscrivant : ils attendent la même méthode que l'or, c'est-à-
        /// dire l'œil de l'auteur sur un rendu réel.
        const DEBTS: [(&str, &str, &str, f64); 4] = [
            ("parchemin", "inkSoft", "background", 4.62),
            ("clair", "inkSoft", "background", 4.61),
            ("sombre", "emphasis", "background", 6.16),
            ("sombre", "shem", "background", 6.14),
        ];

        const MARKINGS: [&str; 7] = [
            "ink",
            "inkStrong",
            "inkSoft",
            "emphasis",
            "accent",
            "shem",
            "cross-ref",
        ];

        let mut faults = Vec::new();
        let mut views = Vec::new();

        for theme in ["parchemin", "clair", "sombre", "mystique"] {
            let palette = palette(theme);
            for name in MARKINGS {
                let tint = palette[name];
                for (background, floor) in [("background", FLOOR), ("surface", FLOOR_ON_SURFACE)] {
                    let measure = contrast(tint, palette[background]);
                    let recorded = ACCEPTED
                        .iter()
                        .map(|line| ("assumée", line))
                        .chain(DEBTS.iter().map(|line| ("dette", line)))
                        .find(|(_, (t, r, f, _))| *t == theme && *r == name && *f == background);

                    match recorded {
                        // Inscrite, dans l'une ou l'autre table : elle ne doit
                        // ni empirer, ni s'améliorer sans qu'on le sache.
                        Some((nature, (_, _, _, value))) => {
                            views.push((theme, name, background));
                            if (measure - value).abs() > TOLERANCE {
                                faults.push(format!(
                                    "  {theme}/{name} sur {background} : {measure:.2}:1, \
                                     la table ({nature}) en inscrit {value:.2} — \
                                     mettre la table à jour"
                                ));
                            }
                        }
                        None if measure < floor => faults.push(format!(
                            "  {theme}/{name} sur {background} : {measure:.2}:1, plancher {floor}"
                        )),
                        None => {}
                    }
                }
            }
        }

        // Une dette qui ne se rencontre plus est une dette payée — ou un rôle
        // renommé. Dans les deux cas la table ment, et le silence d'une ligne
        // morte est exactement ce qu'un cliquet ne doit pas permettre.
        for (theme, name, background, _) in ACCEPTED.into_iter().chain(DEBTS) {
            assert!(
                views.contains(&(theme, name, background)),
                "la ligne {theme}/{name} sur {background} ne correspond à rien de mesuré"
            );
        }

        assert!(
            faults.is_empty(),
            "des couleurs de texte passent sous le plancher :\n{}",
            faults.join("\n")
        );
    }

    /// Compose une couleur sur un fond, à une opacité donnée.
    fn apply(over: (f64, f64, f64), under: (f64, f64, f64), alpha: f64) -> (f64, f64, f64) {
        let m = |d: f64, s: f64| (d * alpha + s * (1.0 - alpha)).round();
        (m(over.0, under.0), m(over.1, under.1), m(over.2, under.2))
    }

    /// ## Le surlignage enfonce toutes les couleurs, et c'est une dette
    ///
    /// Un verset surligné reçoit une des cinq couleurs à `--highlight-opacity`,
    /// soit 0,38. Le fond devient alors clair, et **aucune** couleur de texte du
    /// site n'y tient : le corps tombe à 4,01:1, l'or à 3,67, et les trois
    /// marquages du corpus autour de 2,3.
    ///
    /// Ça date des surlignages et non de la couche des Shemot, qui n'a fait que
    /// l'éclairer. La correction n'est pas un jeton à retoucher — ce sont les
    /// six couleurs à la fois, donc soit l'opacité, soit un marquage qui
    /// s'ajusterait au fond réel sous lui. C'est un chantier, pas un correctif.
    ///
    /// **Ce test ne l'exige donc pas résolu ; il l'empêche d'empirer.** Les
    /// valeurs ci-dessous sont des dettes relevées, pas des cibles. Une garde
    /// qui poserait le plancher de la rampe échouerait dès aujourd'hui, et une
    /// garde rouge en permanence cesse d'être lue en une semaine.
    ///
    /// Il serre dans les deux sens : une valeur qui **s'améliore** le fait
    /// échouer aussi, pour que la dette inscrite descende avec le défaut. Sans
    /// ça un cliquet se desserre tout seul — on corrige à moitié, la table garde
    /// l'ancien chiffre, et la moitié gagnée peut être reperdue en silence.
    ///
    /// Le fond retenu est le **pire des deux** : la nuit, et la `surface` d'un
    /// verset désigné, qu'un lien partagé peut cumuler avec un surlignage.
    #[test]
    fn highlight_does_not_push_colors_further_than_today() {
        const STYLESHEET: &str = include_str!("../../../style/main.css");
        /// Ce qu'on tolère d'écart avant de demander la mise à jour de la table.
        const TOLERANCE: f64 = 0.05;

        // **La dette est payée, et elle ne l'a pas été ici.**
        //
        // Ces six valeurs étaient 4,01 · 5,38 · 2,29 · 2,30 · 3,67 · 2,29. Le
        // site portait les cinq pastels **de jour** de l'app — choisis pour du
        // parchemin — posés sur une nuit d'aubergine. L'app a corrigé ça de son
        // côté, avec une palette de nuit à teinte et saturation conservées, et
        // le site ne le savait pas.
        //
        // Le diagnostic inscrit ici était juste et le remède était hors de
        // portée : « ce sont les six couleurs à la fois, donc soit l'opacité,
        // soit un marquage qui s'ajusterait au fond réel — un chantier, pas un
        // correctif ». Le chantier était fait ailleurs, et le portage l'a
        // rapporté sans qu'on l'ait cherché.
        //
        // C'est le meilleur argument qu'on ait pour ce portage : il ne fait pas
        // que tenir les deux d'accord, il **rapporte les corrections du
        // voisin**. Un an de divergence, et chacun aurait réparé son côté.
        //
        // Ce qui reste : les trois marquages les plus faibles tiennent 4,43 à
        // 4,46 là où l'app vise 4,6 sur ses deux fonds sombres. L'écart tient à
        // nos `surface` qui ne sont pas les leurs. On l'inscrit plutôt que de
        // l'arrondir — le cliquet dira si ça bouge.
        let debts = [
            ("ink", 7.77),
            ("inkStrong", 10.42),
            ("inkSoft", 4.43),
            ("emphasis", 4.46),
            ("accent", 7.10),
            ("shem", 4.44),
        ];

        let opacity: f64 = STYLESHEET
            .lines()
            .find_map(|l| l.trim_start().strip_prefix("--highlight-opacity:"))
            .expect("--highlight-opacity doit exister")
            .split(';')
            .next()
            .expect("une ligne non vide rend au moins un fragment")
            .trim()
            .parse()
            .expect("l'opacité doit être un nombre");

        // Les dettes ci-dessus ont été relevées sur la nuit d'aubergine, et
        // c'est elle qu'on continue de mesurer : le surlignage est un chantier
        // à lui seul, et l'étendre aux quatre peaux le jour du portage aurait
        // mêlé deux questions. Les trois autres viendront avec la correction.
        let mystique = palette("mystique");
        let backgrounds = [mystique["background"], mystique["surface"]];
        // Les cinq viennent des jetons depuis le portage, comme le reste — et
        // comme le reste, la garde a **refusé** de les lire dans `main.css`
        // plutôt que de mesurer autre chose. C'est la seconde fois de la
        // journée, et c'est la seconde fois qu'elle a raison.
        let highlights =
            ["gold", "olive", "sky", "pink", "violet"].map(|n| mystique[&format!("highlight-{n}")]);

        let mut deviations = Vec::new();
        for (name, debt) in debts {
            let tint = mystique[name];
            let worst = highlights
                .iter()
                .flat_map(|s| {
                    backgrounds
                        .iter()
                        .map(|f| contrast(tint, apply(*s, *f, opacity)))
                })
                .fold(f64::INFINITY, f64::min);

            if worst < debt - TOLERANCE {
                deviations.push(format!(
                    "  {name} : {worst:.2}:1, alors que la dette inscrite est {debt:.2} — ça a empiré"
                ));
            } else if worst > debt + TOLERANCE {
                deviations.push(format!(
                    "  {name} : {worst:.2}:1, mieux que la dette inscrite ({debt:.2}) — \
                     descends-la à {worst:.2} pour que le cliquet tienne le gain"
                ));
            }
        }
        assert!(
            deviations.is_empty(),
            "le contraste sous un surlignage a bougé :\n{}",
            deviations.join("\n")
        );
    }
}
