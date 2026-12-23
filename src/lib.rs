// **La limite de récursion, relevée le 10 décembre 2026 à 3 h du matin.**
//
// `main` est devenue rouge en fusionnant deux PR qui passaient **chacune**
// au vert — la typographie (#186) et le dialogue d'ouverture (#187) :
//
// ```text
// error: queries overflow the depth limit!
//   query depth increased by 130 when computing layout of …
//   page_de_lecture.rs:413 … ouvrir_dans_l_app.rs:65
// ```
//
// Leptos construit la vue d'une page comme **un seul type**, imbriqué aussi
// profondément que le balisage. Chaque composant ajouté enfonce ce type d'un
// cran, et `rustc` abandonne au-delà d'une profondeur de requêtes qui vaut 128
// par défaut. Ce n'est donc pas une récursion de notre code : c'est la taille
// d'un type que personne n'écrit à la main.
//
// ==Deux branches vertes ne font pas une fusion verte quand ce qui déborde est
// une ressource partagée et non une règle.== Un conflit se voit ; un budget qui
// s'épuise à deux, non — et chaque moitié a raison de dire qu'elle passe.
//
// Le signe qu'on était **à la limite exacte** : `eprouver` a passé sur la
// branche rebasée, et l'étape « Les tests » du déploiement a échoué sur le même
// contenu, avec la même commande. À cette profondeur-là, l'ordre de
// monomorphisation suffit à faire basculer.
// **Relevée une seconde fois le 10 décembre 2026**, de 256 à 1024.
//
// 256 avait tenu une heure. Le dialogue d'ouverture, la capsule d'onglets et
// le compteur du lexique ont remangé la marge — chaque composant ajouté
// enfonce d'un cran le type unique dont Leptos fait la vue d'une page.
//
// ==Une limite relevée au plus juste se remange au prochain composant.== On
// ne gagne rien à la serrer : ce n'est pas un budget qu'on dépense, c'est une
// borne que `rustc` applique à la profondeur de ses propres requêtes, et elle
// ne coûte rien tant qu'on ne l'atteint pas.
//
// 1024 donne de la marge pour un chantier entier plutôt que pour une heure.
#![recursion_limit = "1024"]

//! Le site de La Bible ONT.
//!
//! ## Les couches, et le sens de leurs dépendances
//!
//! ```text
//!   domaine          ──▶  rien
//!   application      ──▶  domaine                  (déclare des ports)
//!   infrastructure   ──▶  application, domaine     (les réalise)
//!   interface        ──▶  application, domaine     (les affiche)
//!   main             ──▶  tout                     (assemble)
//! ```
//!
//! Une flèche ne remonte jamais. Le domaine ignore qu'un serveur existe ;
//! l'application ignore d'où vient l'heure ; l'interface ignore que le vivier
//! est un fichier JSON. C'est ce qui rend chaque couche éprouvable seule.
//!
//! `infrastructure` n'existe que sous le drapeau `ssr` : elle touche au
//! système de fichiers et à l'horloge, deux choses qu'un navigateur n'a pas.

pub mod api;
pub mod application;
pub mod domain;
pub mod interface;

#[cfg(feature = "ssr")]
pub mod infrastructure;

/// Le point d'entrée du navigateur.
///
/// Le serveur a déjà rendu le HTML ; cette fonction ne le reconstruit pas, elle
/// rattache les gestionnaires d'événements au DOM existant. C'est tout
/// l'intérêt du SSR : la page est lisible avant que ce code n'arrive — et elle
/// le reste s'il n'arrive jamais.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::interface::app::App;
    console_error_panic_hook::set_once();
    // **Before the router**: the gate must be the first `popstate` listener on
    // the window, or it would stop the event after the router had acted on it.
    crate::interface::sheet_history::install();
    // Before the router too: a link to the other host must leave for it, not
    // be drawn here.
    crate::interface::host_guard::install();
    leptos::mount::hydrate_body(App);
}

#[cfg(test)]
mod undeclared_file_is_not_code {
    //! **Un module que rien ne déclare n'est pas du code mort : c'est un
    //! fichier que le langage ne regarde pas.**
    //!
    //! `feuille.rs` est entré dans le dépôt le 10 décembre 2026 sans ligne
    //! `mod` — 6 021 octets, et une erreur de **syntaxe** dedans. Rien ne l'a
    //! signalé : ni `cargo build`, ni `cargo test`, ni la CI, ni l'œil. Rust
    //! ignore purement un fichier qu'aucun `mod` n'inclut, donc il n'y avait
    //! aucun compilateur pour le refuser.
    //!
    //! ==Le prochain qui l'ouvrira croira qu'il tourne.== C'est ce qui rend ce
    //! défaut plus coûteux qu'un code mort ordinaire : un code mort compile,
    //! donc il est au moins juste. Celui-ci n'était ni l'un ni l'autre, et
    //! rien ne le disait.
    //!
    //! La garde couvre **tout `src/`** et pas seulement `design/` : le défaut
    //! n'a rien de particulier à ce dossier, et une garde posée là où le défaut
    //! est arrivé ne voit pas celui d'à côté — c'est le §8 terdecies, où
    //! `fiche.rs` posait son 404 pendant que ses trois sœurs rendaient 200.

    use std::collections::HashSet;
    use std::path::Path;

    /// Les trois noms que Rust ouvre de lui-même, donc qu'aucun `mod` n'a à
    /// nommer.
    const ROOTS: [&str; 4] = ["lib.rs", "main.rs", "mod.rs", "build.rs"];

    fn declarations(directory: &Path) -> HashSet<String> {
        let Ok(text) = std::fs::read_to_string(directory.join("mod.rs"))
            .or_else(|_| std::fs::read_to_string(directory.join("lib.rs")))
        else {
            return HashSet::new();
        };
        text.lines()
            .filter_map(|l| {
                let l = l.trim().strip_suffix(';')?;
                // `pub mod x`, `mod x`, et les deux sous un `cfg` — on prend le
                // dernier mot, qui est le nom du module dans tous les cas.
                let l = l.strip_prefix("pub ").unwrap_or(l);
                l.strip_prefix("mod ").map(|n| n.trim().to_string())
            })
            .collect()
    }

    fn walk(directory: &Path, orphans: &mut Vec<String>) {
        let declared = declarations(directory);
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            if path.is_dir() {
                // Un sous-dossier est lui-même un module : s'il n'est pas
                // déclaré, tout ce qu'il contient est hors du langage.
                if !declared.contains(&name) {
                    orphans.push(format!("{}/ (le dossier entier)", path.display()));
                    continue;
                }
                walk(&path, orphans);
            } else if name.ends_with(".rs") && !ROOTS.contains(&name.as_str()) {
                let module = name.trim_end_matches(".rs");
                if !declared.contains(module) {
                    orphans.push(path.display().to_string());
                }
            }
        }
    }

    #[test]
    fn every_src_file_is_declared_by_a_mod() {
        let mut orphans = Vec::new();
        walk(Path::new("src"), &mut orphans);
        assert!(
            orphans.is_empty(),
            "Ces fichiers ne sont déclarés par aucun `mod` : Rust ne les \
             compile pas, et rien d'autre ne le dira.\n\n{}\n\nLes déclarer, \
             ou les supprimer — mais ne pas les laisser : un fichier qu'on \
             lit et que le langage ignore est pire qu'un fichier absent.",
            orphans.join("\n")
        );
    }

    /// **Et la garde doit pouvoir rougir.** Un arbre sans `mod.rs` rend un
    /// ensemble de déclarations vide, donc *tous* ses fichiers sont orphelins —
    /// c'est le cas qui prouve que le parcours voit bien les fichiers.
    #[test]
    fn guard_sees_an_orphan() {
        let sandbox = std::env::temp_dir().join("ont-epreuve-des-modules");
        let _ = std::fs::remove_dir_all(&sandbox);
        std::fs::create_dir_all(sandbox.join("sous")).expect("créer le bac");
        std::fs::write(sandbox.join("mod.rs"), "pub mod vu;\n").expect("le mod");
        std::fs::write(sandbox.join("vu.rs"), "").expect("le vu");
        std::fs::write(sandbox.join("orphelin.rs"), "").expect("l'orphelin");
        std::fs::write(sandbox.join("sous").join("dedans.rs"), "").expect("le caché");

        let mut orphans = Vec::new();
        walk(&sandbox, &mut orphans);
        let _ = std::fs::remove_dir_all(&sandbox);

        assert_eq!(
            orphans.len(),
            2,
            "attendu le fichier orphelin et le dossier non déclaré, obtenu : {orphans:?}"
        );
        assert!(orphans.iter().any(|o| o.ends_with("orphelin.rs")));
        // Le dossier est signalé **une fois**, et l'on ne descend pas dedans :
        // nommer ses dix fichiers quand c'est le dossier qui manque noierait
        // la cause sous ses conséquences.
        assert!(orphans.iter().any(|o| o.contains("le dossier entier")));
    }
}
