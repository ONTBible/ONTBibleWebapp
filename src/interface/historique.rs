//! Combien d'écrans du site se trouvent derrière celui-ci.
//!
//! ## Pourquoi le savoir
//!
//! La flèche de retour de l'app **dépile** : elle ramène à l'écran d'où l'on
//! vient. Sur le web, c'est `history.back()` — à une condition : que l'écran
//! précédent soit **du site**. Un lecteur arrivé par un lien partagé n'a
//! derrière lui qu'une messagerie ; reculer l'y renverrait, ce qui n'est pas un
//! retour mais une sortie.
//!
//! `history.length` ne le dit pas : il compte aussi les pages des autres
//! sites. On compte donc nous-mêmes les navigations du routeur.
//!
//! ## Pourquoi un compte approximatif suffit
//!
//! Un `popstate` décrémente, qu'il vienne du bouton « reculer » ou du bouton
//! « avancer ». Le compte peut donc tomber trop bas — jamais trop haut. Trop bas,
//! la flèche mène au livre au lieu de reculer : un retour moins fin, pas une
//! sortie du site. C'est le seul sens d'erreur qu'on accepte.

use std::cell::Cell;

thread_local! {
    static PROFONDEUR: Cell<u32> = const { Cell::new(0) };
}

/// Une navigation vers un nouvel écran du site.
pub fn avancer() {
    PROFONDEUR.with(|p| p.set(p.get().saturating_add(1)));
}

/// Un déplacement dans l'historique.
pub fn reculer() {
    PROFONDEUR.with(|p| p.set(p.get().saturating_sub(1)));
}

/// Vrai s'il y a un écran du site derrière celui-ci.
pub fn ecran_precedent_du_site() -> bool {
    PROFONDEUR.with(Cell::get) > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_retour_ne_descend_jamais_sous_zero() {
        reculer();
        assert!(!ecran_precedent_du_site());
        avancer();
        assert!(ecran_precedent_du_site());
        reculer();
        reculer();
        assert!(!ecran_precedent_du_site());
    }
}
