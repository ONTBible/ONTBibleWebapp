//! Les gardes de `symboles.rs` — **hors** de `symboles.rs`.
//!
//! ## Pourquoi un fichier à part
//!
//! `symboles.rs` est **engendré** par `scripts/porter-les-symboles.py`, qui le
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

use crate::interface::design::symboles::*;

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
/// `chaque_lemme_cite_par_une_page_a_sa_fiche`, qui garde la promesse de
/// l'or par le même raisonnement.
#[test]
fn chaque_signe_pose_par_une_page_existe() {
    let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut noms: Vec<(String, String)> = Vec::new();

    fn parcourir(dossier: &std::path::Path, noms: &mut Vec<(String, String)>) {
        for entree in std::fs::read_dir(dossier).expect("un dossier") {
            let chemin = entree.expect("une entrée").path();
            if chemin.is_dir() {
                parcourir(&chemin, noms);
                continue;
            }
            if chemin.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let Some(nom) = chemin.file_name() else {
                continue;
            };
            let fichier = nom.to_string_lossy().to_string();
            // **Les deux fichiers du symbole s'excluent.** La table, qui
            // définit les noms ; et cette garde-ci, dont les commentaires
            // citent le motif qu'elle cherche. Déplacée hors de `symboles.rs`,
            // elle s'est d'abord lue elle-même et a signalé un symbole nommé
            // « ` et non `nom= » — une garde qui se mesure ne mesure qu'elle.
            if fichier == "symboles.rs" || fichier == "symboles_gardes.rs" {
                continue;
            }
            let source = std::fs::read_to_string(&chemin).expect("un fichier");

            // Les deux façons de nommer un symbole : le prop d'un
            // `Signe`, et le champ `signe` d'une destination de la barre.
            //
            // **`Signe nom="` et non `nom="`.** Le premier jet cherchait
            // le prop seul, et attrapait `nom="prenom"`, `nom="Toutes"`,
            // un libellé de formulaire — quatre faux positifs qui
            // ressemblaient à des symboles manquants.
            //
            // ==Un motif trop large rend un résultat propre et faux, et
            // c'est plus coûteux qu'un motif qui ne rend rien== : on part
            // corriger ce qu'il nomme.
            for marqueur in ["Signe nom=\"", "signe: \""] {
                for morceau in source.split(marqueur).skip(1) {
                    if let Some(nom) = morceau.split('"').next() {
                        noms.push((fichier.clone(), nom.to_string()));
                    }
                }
            }
        }
    }

    parcourir(&racine, &mut noms);

    // Sans ce plancher, un dossier déplacé rendrait le test vert en ne
    // regardant rien — la faute du §8 terdecies.
    assert!(
        noms.len() >= 8,
        "trop peu de symboles relevés : {}",
        noms.len()
    );

    let repli = (trace("compte", false), trace("compte", true));
    let mut inconnus: Vec<String> = noms
        .iter()
        .filter(|(_, nom)| nom != "compte")
        .filter(|(_, nom)| (trace(nom, false), trace(nom, true)) == repli)
        .map(|(fichier, nom)| format!("{fichier} : « {nom} »"))
        .collect();
    inconnus.sort();
    inconnus.dedup();

    assert!(
        inconnus.is_empty(),
        "ces symboles retombent sur le repli, donc ils n'existent pas :\n  {}",
        inconnus.join("\n  ")
    );
}
