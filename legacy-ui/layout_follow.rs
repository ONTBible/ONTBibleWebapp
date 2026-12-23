// Retired 23 December 2026 with the edition — was in src/interface/design/reading_settings.rs.

        // **Changer d'habillage change d'adresse.** Le réglage vit dans
        // `ont.lecture` ; le cookie et le serveur s'en chargent aux chargements
        // suivants, mais celui qui vient de cliquer doit voir l'effet tout de
        // suite — et sur **la même page**, pas à l'accueil de l'autre arbre.
        //
        // > Un réglage qui fait perdre sa place n'est pas un réglage, c'est une
        // > sortie.
        //
        // On recharge plutôt qu'on ne navigue : le chrome est rendu par le
        // serveur, donc une navigation du routeur laisserait l'ancien en place.
        Effect::new(move |_| {
            let target = preferences.get().layout.resolve(large_screen());
            let here = leptos_router::hooks::use_location().pathname.get();
            if crate::domain::reading::Tree::from_path(&here).is_some_and(|a| a != target) {
                set_layout_cookie(target);
                let target = crate::domain::paths::path_in(target, &here);
                if let Some(window) = web_sys::window() {
                    let _ = window.location().replace(&target);
                }
            }
        });

/// Pose le cookie que le serveur lira au prochain chargement.
///
/// Un an, `samesite=lax` : il ne voyage pas sur une requête d'un autre site, et
/// il n'a rien de sensible — c'est un choix d'affichage, pas une identité.
#[cfg(feature = "hydrate")]
fn set_layout_cookie(tree: crate::domain::reading::Tree) {
    if let Some(document) = web_sys::window()
        .and_then(|f| f.document())
        .and_then(|d| d.dyn_into::<web_sys::HtmlDocument>().ok())
    {
        let _ = document.set_cookie(&format!(
            "ont.habillage={};path=/;max-age=31536000;samesite=lax",
            tree.segment()
        ));
    }
}

/// Sommes-nous sur un grand écran ? La même borne que le script de l'en-tête.
///
/// **64 rem et non une largeur en pixels** : la borne suit la taille de police
/// du lecteur, comme tout le reste de la feuille. Quelqu'un qui grossit son
/// texte a un écran proportionnellement plus petit, et c'est exactement le
/// lecteur pour qui la barre latérale devient un couloir.
#[cfg(feature = "hydrate")]
fn large_screen() -> bool {
    web_sys::window()
        .and_then(|f| f.match_media("(min-width: 64rem)").ok().flatten())
        .is_some_and(|m| m.matches())
}
