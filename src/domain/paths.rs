//! Les adresses du site, composées — jamais écrites à la main.
//!
//! ## Pourquoi un module pour ça
//!
//! Le site sert deux arbres, `/fr/liseuse/…` et `/fr/webapp/…`, et **un lien doit
//! rester dans l'arbre où l'on est** : cliquer un verset depuis l'édition ne doit
//! pas jeter le lecteur dans l'app. Avant ce module, douze fichiers écrivaient
//! `format!("/fr/webapp/{livre}/{unite}")` chacun de son côté ; il aurait fallu
//! les tenir d'accord à la main, et le premier oublié aurait fait changer d'arbre
//! en silence — une navigation qui marche, mais qui ne ramène pas où l'on était.
//!
//! ## Ce qui est ici et ce qui n'y est pas
//!
//! Les chemins **des deux arbres** : le corpus, le lexique, les onglets, le
//! compte, la recherche. Chacun prend l'[`Tree`] en premier argument — le module
//! ne devine pas où l'on est, il compose ce qu'on lui demande.
//!
//! Les pages qui n'appartiennent à aucun arbre n'y sont pas : `/fr`, `/fr/l-app`,
//! `/fr/le-pourquoi`, `/fr/ce-que-l-ont-n-est-pas` et les légales sont des
//! adresses fixes, sans jumelle, et les écrire en clair est juste.
//!
//! ## Le domaine, et pas l'interface
//!
//! `domaine/vivier.rs` compose déjà le chemin du verset du jour, et `api.rs` celui
//! d'une unité : ce sont des données qui voyagent, pas des vues. Le domaine est
//! donc le bon étage — il n'a besoin ni de Leptos ni d'un contexte, et il
//! s'éprouve sans navigateur.

use crate::domain::lang::t_key;
use crate::domain::reading::Tree;

/// L'entrée du corpus — le sommaire des livres.
pub fn bible(tree: Tree) -> String {
    format!("{}/bible", tree.root())
}

/// Une partie du corpus — la Torah, les Nevi'im.
pub fn part(tree: Tree, id: &str) -> String {
    format!("{}/bible/part/{id}", tree.root())
}

/// Un livre, et la liste de ses unités.
pub fn book(tree: Tree, id: &str) -> String {
    format!("{}/bible/{id}", tree.root())
}

/// Une unité — un chapitre, une parashah.
pub fn unit(tree: Tree, book: &str, unit: &str) -> String {
    format!("{}/bible/{book}/{unit}", tree.root())
}

/// Une unité, un verset désigné.
///
/// **Le paramètre reste `?v=`**, et il ne bouge pas : c'est la forme que portent
/// les liens déjà partagés, que l'app reconnaît, et que les métadonnées d'aperçu
/// lisent pour composer leur extrait.
pub fn unit_path_with_verses(tree: Tree, book: &str, unit: &str, verses: &str) -> String {
    format!("{}?v={verses}", self::unit(tree, book, unit))
}

/// Le chemin **à partager** — et ce n'est pas le canonique.
///
/// ## Pourquoi on partage une forme que le site ne déclare plus
///
/// Les deux liseuses ne savent lire qu'**une** forme de lien public, et ce
/// n'est pas celle que le site annonce depuis le 29 septembre 2026 :
///
/// ```text
/// le site annonce   og:url = /fr/liseuse/bible/<livre>/<unité>
/// l'app sait lire   Router.swift:469 — parts[1] == "lire"
/// l'app construit   Router.swift:511 — "fr/lire/<livre>/<unité>"
/// ```
///
/// Un lien partagé sous la forme canonique ouvre donc l'app **sur rien** chez
/// qui l'a installée : le lien universel la met au premier plan, son routeur
/// refuse le chemin, et plus rien n'arrive.
///
/// ==Réclamer un chemin qu'on ne sait pas lire transforme un lien qui
/// marchait en interruption.==
///
/// `/fr/lire/…` est la seule forme qui marche partout, et elle marche vraiment
/// partout — mesuré en production :
///
/// ```text
/// /fr/lire/bereshit/bereshit-1?v=1-3  308 → /fr/liseuse/bible/…?v=1-3
/// ```
///
/// Un navigateur suit la redirection, paramètre compris ; une liseuse la lit
/// directement. Le canonique, lui, reste dans la page — c'est exactement son
/// rôle : dire quelle adresse fait foi quand plusieurs mènent au même texte.
///
/// ## Le segment de langue est en dur, et c'est voulu
///
/// Les deux liseuses ignorent *laquelle* — elles vérifient le second segment,
/// pas le premier. Mais `/en/lire/` est déjà déclaré chez Android, et le jour
/// d'une édition anglaise ce chemin devra suivre la langue de la page plutôt
/// que de rester français.
pub fn to_share(book: &str, unit: &str) -> String {
    format!("/fr/lire/{book}/{unit}")
}

/// Le lexique des intraduisibles.
pub fn lexicon(tree: Tree) -> String {
    format!("{}/lexicon", tree.root())
}

/// La fiche d'un lemme.
pub fn entry(tree: Tree, lemma: &str) -> String {
    format!("{}/lexicon/{lemma}", tree.root())
}

/// La feuille de prononciation.
///
/// **Sous le lexique et non à côté**, comme chez l'app : elle explique comment
/// lire ce que les fiches écrivent, elle n'est pas une sixième destination.
pub fn pronunciation(tree: Tree) -> String {
    format!("{}/lexicon/pronunciation", tree.root())
}

/// Le Qahal — le rassemblement des lecteurs.
pub fn qahal(tree: Tree) -> String {
    format!("{}/qahal", tree.root())
}

/// Les chuqqot.
pub fn chuqqot(tree: Tree) -> String {
    format!("{}/chuqqot", tree.root())
}

/// « Vous » — le compte, et ce qui s'y règle.
pub fn account(tree: Tree) -> String {
    format!("{}/account", tree.root())
}

/// Les réglages de lecture, sous le compte.
pub fn settings(tree: Tree) -> String {
    format!("{}/account/reading", tree.root())
}

/// Les surlignages du lecteur, sous le compte.
pub fn highlights(tree: Tree) -> String {
    format!("{}/account/highlights", tree.root())
}

/// Le profil du lecteur, sous le compte.
pub fn profile(tree: Tree) -> String {
    format!("{}/account/profile", tree.root())
}

/// **A screen pushed inside the account sheet** — the app's `NavigationStack`
/// in the « Vous » sheet, where every row pushes and nothing leaves.
///
/// Three, because the site has three: the app also pushes « Comptes liés » and
/// the daily-verse and sharing options, which the site does not have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountScreen {
    Profile,
    Reading,
    Highlights,
}

impl AccountScreen {
    pub const ALL: [Self; 3] = [Self::Profile, Self::Reading, Self::Highlights];

    /// Its address — the same as the edition's full page of the same name, so
    /// a link written once serves both trees.
    pub fn path(self, tree: Tree) -> String {
        match self {
            Self::Profile => profile(tree),
            Self::Reading => settings(tree),
            Self::Highlights => highlights(tree),
        }
    }

    /// The centred title of its bar — the app's `navigationTitle`, word for
    /// word: `ProfilDuLecteur.swift`, `ChapterView.swift`, `MesSurlignages.swift`.
    pub fn title(self) -> &'static str {
        match self {
            Self::Profile => t_key("Profil"),
            Self::Reading => t_key("Lecture"),
            Self::Highlights => t_key("Surlignages"),
        }
    }
}

/// **Where an address falls in the account sheet**: `None` outside it,
/// `Some(None)` on the account itself, `Some(Some(screen))` on a pushed screen.
///
/// The address is the whole state of the sheet — Gloire, 10 December 2026:
/// « je voulais vraiment que l'URL déclenche l'event ». Opening it, pushing a
/// screen, going back: each is an address, and each address is one of these.
pub fn account_location(path: &str, tree: Tree) -> Option<Option<AccountScreen>> {
    // The sheet's links carry the page's language (`/ja/account/reading`);
    // the screens are named by their French address.
    let path = crate::domain::lang::localize(path, crate::domain::lang::Lang::French);
    let path = path.trim_end_matches('/');
    if path == account(tree) {
        return Some(None);
    }
    AccountScreen::ALL
        .into_iter()
        .find(|screen| screen.path(tree) == path)
        .map(Some)
}

/// L'écran d'administration — **hors des arbres**, sans préfixe de langue :
/// il ne porte aucun contenu traduit (voir `app.rs`).
pub fn administration() -> String {
    "/admin".to_string()
}

/// La recherche, vide.
pub fn search(tree: Tree) -> String {
    format!("{}/search", tree.root())
}

/// Le même chemin, dans l'autre arbre.
///
/// C'est ce qui rend la bascule possible sans table : on ne cherche pas la page
/// jumelle, on **remplace la racine**. Un chemin qui n'appartient à aucun arbre
/// — `/fr/l-app`, `/fr` — se rend inchangé : il n'a pas de jumelle, et lui en
/// inventer une mènerait à une adresse que rien ne sert.
pub fn path_in(tree: Tree, path: &str) -> String {
    match Tree::from_path(path) {
        Some(current) if current != tree => {
            let next = &path[current.root().len()..];
            // The webapp has no page at its bare root — `/fr` is the showcase.
            if next.is_empty() || next == "/" {
                return bible(tree);
            }
            format!("{}{next}", tree.root())
        }
        _ => path.to_string(),
    }
}

/// Le même chemin dans l'arbre **canonique**.
///
/// Une page servie sous `/fr/webapp/…` déclare son canonique sous
/// `/fr/liseuse/…`. Sans quoi les moteurs voient deux adresses pour le même
/// texte, choisissent eux-mêmes laquelle montrer, et la réputation des liens
/// entrants se coupe en deux — le facteur qui décide vraiment du référencement,
/// et le seul qu'aucune ligne de Rust ne fabrique.
pub fn canonical(path: &str) -> String {
    path_in(Tree::CANONICAL, path)
}

/// Les mots français des adresses, et leur forme anglaise.
///
/// ## Pourquoi les adresses ont changé de langue
///
/// Décidé par l'auteur le 10 décembre 2026 : une adresse est du code, et le code
/// s'écrit en anglais. Le préfixe porte la langue de l'**interface** — `/fr/` ou
/// `/en/` —, les mots qui suivent sont les mêmes sous les deux.
///
/// ## Ce que la table ne traduit pas
///
/// Les identifiants du corpus — `bereshit`, `bereshit-1`, un lemme — et les noms
/// hébreux des onglets, `qahal` et `chuqqot` : ce sont des noms propres, ils ne
/// se traduisent pas plus dans une adresse que dans le texte.
///
/// ## Les anciennes ne meurent pas
///
/// Chaque mot de gauche a été servi, donc copié, partagé, indexé. [`to_english`]
/// les renvoie en 308 **pour toujours** — c'est la règle de `main.rs` : *une
/// adresse qu'on a servie une heure doit être renvoyée pour toujours.*
pub const FRENCH_WORDS: [(&str, &str); 16] = [
    // Les deux arbres. `webapp` est déjà anglais.
    ("liseuse", "reader"),
    // Les onglets et leurs pages.
    ("lexique", "lexicon"),
    ("prononciation", "pronunciation"),
    ("compte", "account"),
    ("lecture", "reading"),
    ("surlignages", "highlights"),
    ("profil", "profile"),
    ("rechercher", "search"),
    ("partie", "part"),
    // Les pages hors des arbres.
    ("le-pourquoi", "why"),
    ("ce-que-l-ont-n-est-pas", "what-ont-is-not"),
    ("l-app", "app"),
    ("confidentialite", "privacy"),
    ("conditions", "terms"),
    ("assistance", "support"),
    ("accessibilite", "accessibility"),
];

/// Le même chemin, ses mots français remplacés — ou `None` s'il n'en portait
/// aucun.
///
/// **Par segment, jamais par sous-chaîne** : `reading` est un mot de la table,
/// et une unité qui s'appellerait `reading-publique` ne doit pas devenir
/// `reading-publique`. Seuls les segments **structurels** sont regardés — ceux
/// qui précèdent un identifiant du corpus —, pour la même raison : un lemme
/// pourrait un jour s'écrire comme un mot de la table.
pub fn to_english(path: &str) -> Option<String> {
    let mut segments: Vec<&str> = path.split('/').collect();
    // `["", "fr", …]` — un chemin du site commence par sa langue.
    if !matches!(segments.get(1), Some(&"fr") | Some(&"en")) {
        return None;
    }
    let translate = |word: &str| {
        FRENCH_WORDS
            .iter()
            .find(|(french, _)| *french == word)
            .map(|(_, english)| *english)
    };
    let mut change = false;
    let mut replace = |segments: &mut Vec<&str>, rank: usize| {
        if let Some(english) = segments.get(rank).and_then(|word| translate(word)) {
            segments[rank] = english;
            change = true;
        }
    };
    // Le segment 2 : un arbre, une section de la webapp, ou une page hors arbre.
    replace(&mut segments, 2);
    // L'onglet : le segment 3 sous un arbre nommé, le segment 2 sous la webapp
    // sans segment (23 décembre 2026).
    let tab = if matches!(segments.get(2), Some(&"reader") | Some(&"webapp")) {
        replace(&mut segments, 3);
        Some(3)
    } else if segments
        .get(2)
        .is_some_and(|word| Tree::WEBAPP_SECTIONS.contains(word))
    {
        Some(2)
    } else {
        None
    };
    if let Some(tab) = tab {
        // Le segment 4 : une page nommée d'un onglet, et **seulement** les
        // paires connues. Sous `bible/<livre>`, le segment 4 est une unité du
        // corpus, et une unité ne se traduit pas même si elle s'écrit
        // `reading`.
        let named_page = matches!(
            (segments.get(tab).copied(), segments.get(tab + 1).copied()),
            (Some("bible"), Some("partie"))
                | (Some("lexicon"), Some("prononciation"))
                | (Some("account"), Some("lecture" | "surlignages" | "profil"))
        );
        if named_page {
            replace(&mut segments, tab + 1);
        }
    }
    change.then(|| segments.join("/"))
}

#[cfg(test)]
mod tests {

    #[test]
    fn an_account_address_in_another_language_names_the_same_screen() {
        for tree in [Tree::Reader, Tree::Webapp] {
            let french = account(tree);
            let japanese =
                crate::domain::lang::localize(&french, crate::domain::lang::Lang::Japanese);
            assert_ne!(french, japanese);
            assert_eq!(account_location(&japanese, tree), Some(None));
            for screen in AccountScreen::ALL {
                let there = crate::domain::lang::localize(
                    &screen.path(tree),
                    crate::domain::lang::Lang::Hebrew,
                );
                assert_eq!(account_location(&there, tree), Some(Some(screen)));
            }
        }
    }

    /// Le lien partagé reste celui que les deux liseuses savent lire.
    ///
    /// ## Ce que cette garde empêche, et pourquoi il le faut
    ///
    /// Elle rejoue **le `guard` des deux liseuses** plutôt que de comparer une
    /// chaîne : `parts[1] == "lire"`, relevé dans `Router.swift:469`. Une
    /// comparaison littérale casserait au premier renommage de livre et ne
    /// dirait rien de ce qui compte.
    ///
    /// Le jour où quelqu'un trouvera bizarre que le site partage une adresse
    /// qu'il ne déclare pas canonique — c'est une bizarrerie, et elle est
    /// voulue —, il la « corrigera » vers la forme canonique. Le site
    /// continuera de marcher, les liens aussi dans un navigateur, et ==seuls
    /// les lecteurs ayant l'app verraient leur lien ouvrir l'app sur rien==.
    ///
    /// Aucune autre épreuve ne peut l'attraper : le rendu est juste, la
    /// composition est juste, et l'adresse mène bien au bon texte.
    #[test]
    fn shared_link_is_the_one_readers_read() {
        let share = to_share("bereshit", "bereshit-1");
        let segments: Vec<&str> = share.split('/').filter(|s| !s.is_empty()).collect();

        assert_eq!(
            segments.get(1),
            Some(&"lire"),
            "les deux liseuses exigent « lire » en second segment \
             (Router.swift:469). « {share} » ouvrirait l'app sur rien."
        );
        assert!(
            segments.len() >= 4,
            "le livre et l'unité doivent suivre : « {share} »"
        );
        assert_eq!(segments.get(2), Some(&"bereshit"));
        assert_eq!(segments.get(3), Some(&"bereshit-1"));

        // **Le témoin négatif.** Sans lui, la garde passerait aussi sur une
        // forme canonique dont le second segment serait « lire » par accident
        // — et surtout, elle ne dirait pas ce qu'elle refuse.
        for tree in Tree::ALL {
            let canonical = unit(tree, "bereshit", "bereshit-1");
            assert_ne!(
                share,
                canonical,
                "le partage est retombé sur la forme canonique de « {} » : \
                 c'est celle qu'aucune des deux liseuses ne sait lire",
                tree.segment()
            );
        }
    }

    use super::*;

    /// Both directions, for every screen: the address a screen writes is the
    /// address that brings it back — otherwise a reload or a shared link would
    /// land on another screen than the one it was copied from.
    #[test]
    fn every_account_screen_finds_itself_from_its_own_address() {
        for tree in [Tree::Webapp, Tree::Reader] {
            assert_eq!(account_location(&account(tree), tree), Some(None));
            assert_eq!(
                account_location(&format!("{}/", account(tree)), tree),
                Some(None),
                "a trailing slash is the same address"
            );
            for screen in AccountScreen::ALL {
                assert_eq!(
                    account_location(&screen.path(tree), tree),
                    Some(Some(screen)),
                    "{screen:?} under {tree:?}"
                );
            }
        }
    }

    /// And nothing else is the account: neither the Bible, nor an unknown
    /// sub-address, nor the other tree's account.
    #[test]
    fn other_addresses_are_not_the_account() {
        let tree = Tree::Webapp;
        assert_eq!(account_location(&bible(tree), tree), None);
        assert_eq!(
            account_location(&format!("{}/xyz", account(tree)), tree),
            None
        );
        assert_eq!(account_location(&account(Tree::Reader), tree), None);
        assert_eq!(account_location(&format!("{}s", account(tree)), tree), None);
    }

    /// **Aucune adresse d'arbre n'est écrite à la main dans l'interface.**
    ///
    /// C'est la garde qui rend ce module utile : sans elle, un composant écrit
    /// demain reprendrait `format!("/fr/webapp/…")` par habitude, et la barre de
    /// l'édition mènerait dans l'app — une navigation qui marche, et qui ne
    /// ramène pas où l'on était. Le défaut ne se voit qu'en basculant, c'est-à-
    /// dire au moment où personne ne regarde.
    ///
    /// Trois exceptions, et chacune a sa raison :
    ///
    /// - `app.rs` **déclare** les routes, donc il nomme les segments ;
    /// - `association.rs` porte les chemins que le fichier d'Apple annonce, qui
    ///   ne sont pas des liens mais un contrat de distribution ;
    /// - les blocs de commentaires et de doc, qui racontent sans commettre.
    ///
    /// La dernière exception est la même que celle de la garde des comptes de
    /// livres, et pour la même raison : sans elle, une garde accuse sa propre
    /// explication.
    #[test]
    fn no_tree_path_is_handwritten() {
        use crate::domain::reading::Tree;

        let exempt = ["app.rs", "association.rs", "chemins.rs", "arbre.rs"];
        let mut faults = Vec::new();

        for directory in [
            "src/interface",
            "src/interface/design",
            "src/interface/pages",
        ] {
            let Ok(entries) = std::fs::read_dir(directory) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if exempt.contains(&name.as_str()) {
                    continue;
                }
                let Ok(source) = std::fs::read_to_string(&path) else {
                    continue;
                };
                // **Le relevé s'arrête au module d'épreuves.** Un test nomme
                // une adresse pour éprouver une règle — `is_on_page` déborde-t-il
                // sur le mot voisin ? — et non pour poser un lien. Lui
                // interdire les littéraux le forcerait à mesurer ce qu'il
                // mesure avec l'outil qu'il mesure, ce qui ne mesure rien.
                let live = source
                    .find("\nmod tests {")
                    .or_else(|| source.find("\nmod epreuves {"))
                    .map_or(source.as_str(), |i| &source[..i]);

                for (rank, line) in live.lines().enumerate() {
                    let bare = line.trim_start();
                    // Les commentaires et la doc racontent, ils ne commettent pas.
                    if bare.starts_with("//") {
                        continue;
                    }
                    // Par préfixe et non par racine : celle de la webapp est
                    // `/fr`, que les pages de la vitrine partagent.
                    let handwritten = Tree::ALL
                        .iter()
                        .flat_map(|tree| tree.prefixes())
                        .any(|prefix| line.contains(&format!("\"{prefix}")));
                    if handwritten {
                        faults.push(format!("{name}:{} — {}", rank + 1, bare.trim()));
                    }
                }
            }
        }

        assert!(
            faults.is_empty(),
            "des adresses d'arbre sont écrites à la main, au lieu de passer par \
             `domaine::chemins` :\n  {}",
            faults.join("\n  ")
        );
    }

    /// Chaque composeur rend un chemin sous la racine qu'on lui donne.
    ///
    /// L'épreuve ne compare pas à des littéraux : elle vérifie la **propriété**,
    /// de sorte qu'un renommage de segment la laisse verte. Un test qui répète
    /// la table qu'il contrôle ne contrôle que lui-même.
    #[test]
    fn every_path_falls_under_its_trees_root() {
        for tree in Tree::ALL {
            let root = tree.root();
            for path in [
                bible(tree),
                part(tree, "torah"),
                book(tree, "bereshit"),
                unit(tree, "bereshit", "bereshit-1"),
                unit_path_with_verses(tree, "bereshit", "bereshit-1", "1-3"),
                lexicon(tree),
                entry(tree, "bara"),
                pronunciation(tree),
                qahal(tree),
                chuqqot(tree),
                account(tree),
                settings(tree),
                search(tree),
            ] {
                assert!(
                    path.starts_with(&format!("{root}/")),
                    "« {path} » ne tombe pas sous « {root} »"
                );
                assert_eq!(
                    Tree::from_path(&path),
                    Some(tree),
                    "« {path} » ne se relit pas comme {tree:?}"
                );
            }
        }
    }

    /// Le corpus passe par `bible`, et pas directement sous la racine.
    ///
    /// C'est la demande du 30 septembre — `/fr/webapp/bible/{livre}` et non
    /// `/fr/webapp/{livre}` — et elle a une conséquence mécanique : sans ce
    /// segment, un livre nommé « compte » ou « lexique » entrerait en collision
    /// avec un onglet. ==Un paramètre à la racine d'un arbre rend tout segment
    /// statique ambigu.==
    #[test]
    fn corpus_lives_under_bible() {
        let a = Tree::Reader;
        assert_eq!(book(a, "bereshit"), "/fr/reader/bible/bereshit");
        assert_eq!(
            unit(a, "bereshit", "bereshit-1"),
            "/fr/reader/bible/bereshit/bereshit-1"
        );
        assert_eq!(part(a, "torah"), "/fr/reader/bible/part/torah");
    }

    /// `path_in` remplace la racine, et laisse tranquille ce qui n'en a pas.
    #[test]
    fn switching_tree_replaces_the_root() {
        let under_webapp = unit(Tree::Webapp, "bereshit", "bereshit-3");
        assert_eq!(
            path_in(Tree::Reader, &under_webapp),
            unit(Tree::Reader, "bereshit", "bereshit-3")
        );
        // Aller-retour : la bascule est involutive.
        assert_eq!(
            path_in(Tree::Webapp, &path_in(Tree::Reader, &under_webapp)),
            under_webapp
        );
        // Ce qui n'appartient à aucun arbre ne bouge pas.
        for outside in ["/fr", "/fr/app", "/fr/why", "/fr/terms"] {
            assert_eq!(path_in(Tree::Webapp, outside), outside);
            assert_eq!(path_in(Tree::Reader, outside), outside);
        }
    }

    /// Le canonique ramène toujours au même arbre, d'où qu'on parte.
    #[test]
    fn canonical_is_a_fixed_point() {
        let webapp = unit(Tree::Webapp, "bereshit", "bereshit-1");
        let reader = unit(Tree::Reader, "bereshit", "bereshit-1");
        assert_eq!(canonical(&webapp), canonical(&reader));
        assert_eq!(canonical(&canonical(&webapp)), canonical(&webapp));
        assert_eq!(Tree::from_path(&canonical(&webapp)), Some(Tree::CANONICAL));
    }

    /// **Toute page d'arbre déclare son canonique dans l'arbre canonique.**
    ///
    /// Mesuré en ligne le 1er octobre 2026 sur le serveur local — une page de
    /// `/fr/webapp/…` porte bien `<link href="…/fr/liseuse/…" rel="canonical">`
    /// — mais une mesure faite une fois ne garde rien. Celle-ci parcourt les
    /// treize adresses des deux arbres.
    ///
    /// Ce qu'elle protège n'est pas visible : deux adresses pour un même texte
    /// font du contenu dupliqué, les moteurs choisissent eux-mêmes laquelle
    /// montrer, et la réputation des liens entrants se coupe en deux — le
    /// facteur qui décide vraiment du référencement, et le seul qu'aucune ligne
    /// de Rust ne fabrique.
    #[test]
    fn every_tree_page_has_its_canonical_in_the_canonical_tree() {
        for tree in Tree::ALL {
            for path in [
                bible(tree),
                book(tree, "bereshit"),
                unit(tree, "bereshit", "bereshit-1"),
                part(tree, "torah"),
                lexicon(tree),
                entry(tree, "bara"),
                pronunciation(tree),
                qahal(tree),
                chuqqot(tree),
                account(tree),
                settings(tree),
                search(tree),
            ] {
                let official = canonical(&path);
                assert_eq!(
                    Tree::from_path(&official),
                    Some(Tree::CANONICAL),
                    "le canonique de {path} n'est pas dans l'arbre officiel"
                );
                // Et il désigne **la même page**, pas seulement le même arbre :
                // une suite tronquée renverrait les moteurs vers l'accueil.
                assert_eq!(
                    official.strip_prefix(&Tree::CANONICAL.root()),
                    path.strip_prefix(&tree.root()),
                    "le canonique de {path} ne désigne pas la même page"
                );
            }
        }
    }

    /// La chaîne de requête survit à la bascule.
    ///
    /// Perdre `?v=1-3` rendrait le passage entier là où le lien désignait trois
    /// lignes — le défaut que la redirection de `/fr/lire` avait déjà eu à tenir.
    #[test]
    fn designated_verse_survives_the_switch() {
        let origin = unit_path_with_verses(Tree::Webapp, "bereshit", "bereshit-1", "1-3");
        assert!(path_in(Tree::Reader, &origin).ends_with("?v=1-3"));
    }
}
