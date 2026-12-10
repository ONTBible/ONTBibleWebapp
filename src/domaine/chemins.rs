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
//! compte, la recherche. Chacun prend l'[`Arbre`] en premier argument — le module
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

use crate::domaine::lecture::Arbre;

/// L'entrée du corpus — le sommaire des livres.
pub fn bible(arbre: Arbre) -> String {
    format!("{}/bible", arbre.racine())
}

/// Une partie du corpus — la Torah, les Nevi'im.
pub fn partie(arbre: Arbre, id: &str) -> String {
    format!("{}/bible/part/{id}", arbre.racine())
}

/// Un livre, et la liste de ses unités.
pub fn livre(arbre: Arbre, id: &str) -> String {
    format!("{}/bible/{id}", arbre.racine())
}

/// Une unité — un chapitre, une parashah.
pub fn unite(arbre: Arbre, livre: &str, unite: &str) -> String {
    format!("{}/bible/{livre}/{unite}", arbre.racine())
}

/// Une unité, un verset désigné.
///
/// **Le paramètre reste `?v=`**, et il ne bouge pas : c'est la forme que portent
/// les liens déjà partagés, que l'app reconnaît, et que les métadonnées d'aperçu
/// lisent pour composer leur extrait.
pub fn unite_au_verset(arbre: Arbre, livre: &str, unite: &str, versets: &str) -> String {
    format!("{}?v={versets}", self::unite(arbre, livre, unite))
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
pub fn a_partager(livre: &str, unite: &str) -> String {
    format!("/fr/lire/{livre}/{unite}")
}

/// Le lexique des intraduisibles.
pub fn lexique(arbre: Arbre) -> String {
    format!("{}/lexicon", arbre.racine())
}

/// La fiche d'un lemme.
pub fn fiche(arbre: Arbre, lemme: &str) -> String {
    format!("{}/lexicon/{lemme}", arbre.racine())
}

/// La feuille de prononciation.
///
/// **Sous le lexique et non à côté**, comme chez l'app : elle explique comment
/// lire ce que les fiches écrivent, elle n'est pas une sixième destination.
pub fn prononciation(arbre: Arbre) -> String {
    format!("{}/lexicon/pronunciation", arbre.racine())
}

/// Le Qahal — le rassemblement des lecteurs.
pub fn qahal(arbre: Arbre) -> String {
    format!("{}/qahal", arbre.racine())
}

/// Les chuqqot.
pub fn chuqqot(arbre: Arbre) -> String {
    format!("{}/chuqqot", arbre.racine())
}

/// « Vous » — le compte, et ce qui s'y règle.
pub fn compte(arbre: Arbre) -> String {
    format!("{}/account", arbre.racine())
}

/// Les réglages de lecture, sous le compte.
pub fn reglages(arbre: Arbre) -> String {
    format!("{}/account/reading", arbre.racine())
}

/// Les surlignages du lecteur, sous le compte.
pub fn surlignages(arbre: Arbre) -> String {
    format!("{}/account/highlights", arbre.racine())
}

/// Le profil du lecteur, sous le compte.
pub fn profil(arbre: Arbre) -> String {
    format!("{}/account/profile", arbre.racine())
}

/// L'écran d'administration — **hors des arbres**, sans préfixe de langue :
/// il ne porte aucun contenu traduit (voir `app.rs`).
pub fn administration() -> String {
    "/admin".to_string()
}

/// La recherche, vide.
pub fn rechercher(arbre: Arbre) -> String {
    format!("{}/search", arbre.racine())
}

/// Le même chemin, dans l'autre arbre.
///
/// C'est ce qui rend la bascule possible sans table : on ne cherche pas la page
/// jumelle, on **remplace la racine**. Un chemin qui n'appartient à aucun arbre
/// — `/fr/l-app`, `/fr` — se rend inchangé : il n'a pas de jumelle, et lui en
/// inventer une mènerait à une adresse que rien ne sert.
pub fn dans(arbre: Arbre, chemin: &str) -> String {
    match Arbre::du_chemin(chemin) {
        Some(actuel) if actuel != arbre => {
            let suite = &chemin[actuel.racine().len()..];
            format!("{}{suite}", arbre.racine())
        }
        _ => chemin.to_string(),
    }
}

/// Le même chemin dans l'arbre **canonique**.
///
/// Une page servie sous `/fr/webapp/…` déclare son canonique sous
/// `/fr/liseuse/…`. Sans quoi les moteurs voient deux adresses pour le même
/// texte, choisissent eux-mêmes laquelle montrer, et la réputation des liens
/// entrants se coupe en deux — le facteur qui décide vraiment du référencement,
/// et le seul qu'aucune ligne de Rust ne fabrique.
pub fn canonique(chemin: &str) -> String {
    dans(Arbre::CANONIQUE, chemin)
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
/// Chaque mot de gauche a été servi, donc copié, partagé, indexé. [`en_anglais`]
/// les renvoie en 308 **pour toujours** — c'est la règle de `main.rs` : *une
/// adresse qu'on a servie une heure doit être renvoyée pour toujours.*
pub const MOTS_FRANCAIS: [(&str, &str); 16] = [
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
/// **Par segment, jamais par sous-chaîne** : `lecture` est un mot de la table,
/// et une unité qui s'appellerait `lecture-publique` ne doit pas devenir
/// `reading-publique`. Seuls les segments **structurels** sont regardés — ceux
/// qui précèdent un identifiant du corpus —, pour la même raison : un lemme
/// pourrait un jour s'écrire comme un mot de la table.
pub fn en_anglais(chemin: &str) -> Option<String> {
    let mut segments: Vec<&str> = chemin.split('/').collect();
    // `["", "fr", …]` — un chemin du site commence par sa langue.
    if !matches!(segments.get(1), Some(&"fr") | Some(&"en")) {
        return None;
    }
    let traduire = |mot: &str| {
        MOTS_FRANCAIS
            .iter()
            .find(|(francais, _)| *francais == mot)
            .map(|(_, anglais)| *anglais)
    };
    let mut change = false;
    let mut remplacer = |segments: &mut Vec<&str>, rang: usize| {
        if let Some(anglais) = segments.get(rang).and_then(|mot| traduire(mot)) {
            segments[rang] = anglais;
            change = true;
        }
    };
    // Le segment 2 : un arbre, ou une page hors arbre.
    remplacer(&mut segments, 2);
    // Le segment 3 : l'onglet — **seulement sous un arbre**.
    if matches!(segments.get(2), Some(&"reader") | Some(&"webapp")) {
        remplacer(&mut segments, 3);
        // Le segment 4 : une page nommée d'un onglet, et **seulement** les
        // paires connues. Sous `bible/<livre>`, le segment 4 est une unité du
        // corpus, et une unité ne se traduit pas même si elle s'écrit
        // `lecture`.
        let page_nommee = matches!(
            (segments.get(3).copied(), segments.get(4).copied()),
            (Some("bible"), Some("partie"))
                | (Some("lexicon"), Some("prononciation"))
                | (Some("account"), Some("lecture" | "surlignages" | "profil"))
        );
        if page_nommee {
            remplacer(&mut segments, 4);
        }
    }
    change.then(|| segments.join("/"))
}

#[cfg(test)]
mod tests {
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
    fn le_lien_partage_est_celui_que_les_liseuses_lisent() {
        let partage = a_partager("bereshit", "bereshit-1");
        let segments: Vec<&str> = partage.split('/').filter(|s| !s.is_empty()).collect();

        assert_eq!(
            segments.get(1),
            Some(&"lire"),
            "les deux liseuses exigent « lire » en second segment \
             (Router.swift:469). « {partage} » ouvrirait l'app sur rien."
        );
        assert!(
            segments.len() >= 4,
            "le livre et l'unité doivent suivre : « {partage} »"
        );
        assert_eq!(segments.get(2), Some(&"bereshit"));
        assert_eq!(segments.get(3), Some(&"bereshit-1"));

        // **Le témoin négatif.** Sans lui, la garde passerait aussi sur une
        // forme canonique dont le second segment serait « lire » par accident
        // — et surtout, elle ne dirait pas ce qu'elle refuse.
        for arbre in Arbre::TOUS {
            let canonique = unite(arbre, "bereshit", "bereshit-1");
            assert_ne!(
                partage,
                canonique,
                "le partage est retombé sur la forme canonique de « {} » : \
                 c'est celle qu'aucune des deux liseuses ne sait lire",
                arbre.segment()
            );
        }
    }

    use super::*;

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
    fn aucune_adresse_d_arbre_n_est_ecrite_a_la_main() {
        use crate::domaine::lecture::Arbre;

        let exemptes = ["app.rs", "association.rs", "chemins.rs", "arbre.rs"];
        let mut fautes = Vec::new();

        for dossier in [
            "src/interface",
            "src/interface/design",
            "src/interface/pages",
        ] {
            let Ok(entrees) = std::fs::read_dir(dossier) else {
                continue;
            };
            for entree in entrees.flatten() {
                let chemin = entree.path();
                if chemin.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let nom = chemin
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if exemptes.contains(&nom.as_str()) {
                    continue;
                }
                let Ok(source) = std::fs::read_to_string(&chemin) else {
                    continue;
                };
                // **Le relevé s'arrête au module d'épreuves.** Un test nomme
                // une adresse pour éprouver une règle — `on_y_est` déborde-t-il
                // sur le mot voisin ? — et non pour poser un lien. Lui
                // interdire les littéraux le forcerait à mesurer ce qu'il
                // mesure avec l'outil qu'il mesure, ce qui ne mesure rien.
                let vivant = source
                    .find("\nmod tests {")
                    .or_else(|| source.find("\nmod epreuves {"))
                    .map_or(source.as_str(), |i| &source[..i]);

                for (rang, ligne) in vivant.lines().enumerate() {
                    let nu = ligne.trim_start();
                    // Les commentaires et la doc racontent, ils ne commettent pas.
                    if nu.starts_with("//") {
                        continue;
                    }
                    for arbre in Arbre::TOUS {
                        let motif = format!("\"{}", arbre.racine());
                        if ligne.contains(&motif) {
                            fautes.push(format!("{nom}:{} — {}", rang + 1, nu.trim()));
                        }
                    }
                }
            }
        }

        assert!(
            fautes.is_empty(),
            "des adresses d'arbre sont écrites à la main, au lieu de passer par \
             `domaine::chemins` :\n  {}",
            fautes.join("\n  ")
        );
    }

    /// Chaque composeur rend un chemin sous la racine qu'on lui donne.
    ///
    /// L'épreuve ne compare pas à des littéraux : elle vérifie la **propriété**,
    /// de sorte qu'un renommage de segment la laisse verte. Un test qui répète
    /// la table qu'il contrôle ne contrôle que lui-même.
    #[test]
    fn tout_chemin_tombe_sous_la_racine_de_son_arbre() {
        for arbre in Arbre::TOUS {
            let racine = arbre.racine();
            for chemin in [
                bible(arbre),
                partie(arbre, "torah"),
                livre(arbre, "bereshit"),
                unite(arbre, "bereshit", "bereshit-1"),
                unite_au_verset(arbre, "bereshit", "bereshit-1", "1-3"),
                lexique(arbre),
                fiche(arbre, "bara"),
                prononciation(arbre),
                qahal(arbre),
                chuqqot(arbre),
                compte(arbre),
                reglages(arbre),
                rechercher(arbre),
            ] {
                assert!(
                    chemin.starts_with(&format!("{racine}/")),
                    "« {chemin} » ne tombe pas sous « {racine} »"
                );
                assert_eq!(
                    Arbre::du_chemin(&chemin),
                    Some(arbre),
                    "« {chemin} » ne se relit pas comme {arbre:?}"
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
    fn le_corpus_vit_sous_bible() {
        let a = Arbre::Liseuse;
        assert_eq!(livre(a, "bereshit"), "/fr/reader/bible/bereshit");
        assert_eq!(
            unite(a, "bereshit", "bereshit-1"),
            "/fr/reader/bible/bereshit/bereshit-1"
        );
        assert_eq!(partie(a, "torah"), "/fr/reader/bible/part/torah");
    }

    /// `dans` remplace la racine, et laisse tranquille ce qui n'en a pas.
    #[test]
    fn basculer_d_arbre_remplace_la_racine() {
        let sous_webapp = unite(Arbre::Webapp, "bereshit", "bereshit-3");
        assert_eq!(
            dans(Arbre::Liseuse, &sous_webapp),
            unite(Arbre::Liseuse, "bereshit", "bereshit-3")
        );
        // Aller-retour : la bascule est involutive.
        assert_eq!(
            dans(Arbre::Webapp, &dans(Arbre::Liseuse, &sous_webapp)),
            sous_webapp
        );
        // Ce qui n'appartient à aucun arbre ne bouge pas.
        for hors in ["/fr", "/fr/app", "/fr/why", "/fr/terms"] {
            assert_eq!(dans(Arbre::Webapp, hors), hors);
            assert_eq!(dans(Arbre::Liseuse, hors), hors);
        }
    }

    /// Le canonique ramène toujours au même arbre, d'où qu'on parte.
    #[test]
    fn le_canonique_est_un_point_fixe() {
        let webapp = unite(Arbre::Webapp, "bereshit", "bereshit-1");
        let liseuse = unite(Arbre::Liseuse, "bereshit", "bereshit-1");
        assert_eq!(canonique(&webapp), canonique(&liseuse));
        assert_eq!(canonique(&canonique(&webapp)), canonique(&webapp));
        assert_eq!(
            Arbre::du_chemin(&canonique(&webapp)),
            Some(Arbre::CANONIQUE)
        );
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
    fn toute_page_d_arbre_a_son_canonique_dans_l_arbre_canonique() {
        for arbre in Arbre::TOUS {
            for chemin in [
                bible(arbre),
                livre(arbre, "bereshit"),
                unite(arbre, "bereshit", "bereshit-1"),
                partie(arbre, "torah"),
                lexique(arbre),
                fiche(arbre, "bara"),
                prononciation(arbre),
                qahal(arbre),
                chuqqot(arbre),
                compte(arbre),
                reglages(arbre),
                rechercher(arbre),
            ] {
                let officiel = canonique(&chemin);
                assert_eq!(
                    Arbre::du_chemin(&officiel),
                    Some(Arbre::CANONIQUE),
                    "le canonique de {chemin} n'est pas dans l'arbre officiel"
                );
                // Et il désigne **la même page**, pas seulement le même arbre :
                // une suite tronquée renverrait les moteurs vers l'accueil.
                assert_eq!(
                    officiel.strip_prefix(&Arbre::CANONIQUE.racine()),
                    chemin.strip_prefix(&arbre.racine()),
                    "le canonique de {chemin} ne désigne pas la même page"
                );
            }
        }
    }

    /// La chaîne de requête survit à la bascule.
    ///
    /// Perdre `?v=1-3` rendrait le passage entier là où le lien désignait trois
    /// lignes — le défaut que la redirection de `/fr/lire` avait déjà eu à tenir.
    #[test]
    fn le_verset_designe_survit_a_la_bascule() {
        let depart = unite_au_verset(Arbre::Webapp, "bereshit", "bereshit-1", "1-3");
        assert!(dans(Arbre::Liseuse, &depart).ends_with("?v=1-3"));
    }
}
