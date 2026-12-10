//! Les gardes de `symbols.rs` — **hors** de `symbols.rs`.
//!
//! ## Pourquoi un fichier à part
//!
//! `symbols.rs` est **engendré** par `scripts/porter-les-symbols.py`, qui le
//! réécrit en entier. La garde ci-dessous y avait été posée à la main, au bas
//! du fichier ; la régénération du 10 décembre 2026 — pour ajouter le seul
//! symbole `fermer` — l'a effacée, et personne ne l'a vu : **les épreuves sont
//! restées vertes**, 239 au lieu de 240.
//!
//! ==Une garde écrite dans un fichier engendré vit jusqu'à la prochaine
//! génération.== Et sa disparition ne rougit rien : elle rend les épreuves
//! *plus* vertes, ce qui est la seule direction qu'on ne vérifie jamais.
//!
//! Trouvé parce que le décompte du commit annonçait **98 lignes retirées** pour
//! un symbole ajouté.

use crate::interface::design::symbols::*;

/// Chaque symbole posé par une page existe vraiment.
///
/// ## Le repli ne se voit pas comme une absence
///
/// `trace` retombe sur le contour du compte quand il ne connaît pas un
/// nom. C'est un repli **plausible** : la page s'affiche, un dessin
/// paraît, et rien ne dit qu'il n'est pas celui qu'on a demandé.
///
/// ==Un repli qui ressemble à un symbole valide ne se lit pas comme une
/// absence : il se lit comme un mauvais choix de dessin.== On va alors
/// chercher l'erreur dans la table des correspondances, où elle n'est pas.
///
/// Signalé par la session iOS le 10 décembre 2026, en comparant les
/// quarante-quatre symboles de l'app aux onze que porte cette table.
///
/// ## Pourquoi un test, et pas un repli bruyant
///
/// Un repli qui dessinerait une croix se verrait — mais seulement par qui
/// visite la page. Le test, lui, parle à la compilation, avant que
/// quiconque regarde. C'est le patron de
/// `every_lemma_cited_by_a_page_has_its_entry`, qui garde la promesse de
/// l'or par le même raisonnement.
#[test]
fn every_symbol_used_by_a_page_exists() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut names: Vec<(String, String)> = Vec::new();

    fn walk(directory: &std::path::Path, names: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(directory).expect("un dossier") {
            let path = entry.expect("une entrée").path();
            if path.is_dir() {
                walk(&path, names);
                continue;
            }
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let Some(name) = path.file_name() else {
                continue;
            };
            let file = name.to_string_lossy().to_string();
            // **Les deux fichiers du symbole s'excluent.** La table, qui
            // définit les noms ; et cette garde-ci, dont les commentaires
            // citent le motif qu'elle cherche. Déplacée hors de `symbols.rs`,
            // elle s'est d'abord lue elle-même et a signalé un symbole nommé
            // « ` et non `nom= » — une garde qui se mesure ne mesure qu'elle.
            if file == "symbols.rs" || file == "symbol_guards.rs" {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("un fichier");

            // Les deux façons de nommer un symbole : le prop d'un
            // `Icon`, et le champ `symbol` d'une destination de la barre.
            //
            // **`Icon name="` et non `name="`.** Le premier jet cherchait
            // le prop seul, et attrapait `name="first_name"`, `name="Toutes"`,
            // un libellé de formulaire — quatre faux positifs qui
            // ressemblaient à des symboles manquants.
            //
            // ==Un motif trop large rend un résultat propre et faux, et
            // c'est plus coûteux qu'un motif qui ne rend rien== : on part
            // corriger ce qu'il nomme.
            for marker in ["Icon name=\"", "symbol: \""] {
                for piece in source.split(marker).skip(1) {
                    if let Some(name) = piece.split('"').next() {
                        names.push((file.clone(), name.to_string()));
                    }
                }
            }
        }
    }

    walk(&root, &mut names);

    // Sans ce plancher, un dossier déplacé rendrait le test vert en ne
    // regardant rien — la faute du §8 terdecies.
    assert!(
        names.len() >= 8,
        "trop peu de symboles relevés : {}",
        names.len()
    );

    let fallback = (trace("compte", false), trace("compte", true));
    let mut unknown: Vec<String> = names
        .iter()
        .filter(|(_, name)| name != "compte")
        .filter(|(_, name)| (trace(name, false), trace(name, true)) == fallback)
        .map(|(file, name)| format!("{file} : « {name} »"))
        .collect();
    unknown.sort();
    unknown.dedup();

    assert!(
        unknown.is_empty(),
        "ces symboles retombent sur le repli, donc ils n'existent pas :\n  {}",
        unknown.join("\n  ")
    );
}
