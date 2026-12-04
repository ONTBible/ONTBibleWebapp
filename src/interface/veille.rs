//! Faire revenir du serveur ce qu'un autre appareil a changé.
//!
//! ## Le problème, et il n'y en a qu'un
//!
//! HTTP est asymétrique : seul le client peut ouvrir la bouche. Quand le
//! lecteur modifie son profil sur son iPhone, le serveur le sait — et n'a
//! aucun moyen de le dire à l'onglet resté ouvert sur `ontbible.com`.
//!
//! ## Pourquoi du *polling* et non du SSE ou un WebSocket
//!
//! Trois raisons, mesurées le 3 décembre 2026, et la première suffirait.
//!
//! **Le site est une Lambda derrière API Gateway v2.** Ce produit coupe toute
//! intégration à **30 secondes**. Un flux SSE y mourrait et se reconnecterait
//! toutes les demi-minutes — c'est du polling, avec plus de code et une
//! latence pire.
//!
//! **Lambda se facture au temps d'exécution.** Une connexion ouverte n'y
//! « dort » pas : elle est facturée pleine. Un sondage de 50 ms toutes les 4 s
//! paie 1,25 % du temps ; une connexion tenue en paie 100 %.
//!
//! **Et DynamoDB ne prévient personne.** Pour qu'un serveur pousse, il lui
//! faudrait d'abord apprendre l'écriture — Streams, un bus, une connexion par
//! lecteur. Trois couches avant d'arriver à SSE, qui n'est que la quatrième.
//!
//!   Sur du serverless, ce qui coûte est le temps où le code est vivant, et
//!   non le nombre de fois qu'on l'appelle. L'intuition du serveur loué s'y
//!   inverse.

use std::time::Duration;

/// L'intervalle entre deux sondages.
///
/// Quatre secondes : assez court pour qu'un changement fait sur le téléphone
/// paraisse immédiat à qui regarde l'écran, assez long pour que l'onglet ne
/// batte pas inutilement. À une heure d'onglet ouvert, 900 appels — une
/// fraction de centime.
pub const INTERVALLE: Duration = Duration::from_secs(4);

/// Rappelle `action` tant que l'onglet est **regardé**.
///
/// ## Un `set_timeout` qui se replante, et non un `setInterval`
///
/// `setInterval` tire à heure fixe, que le tour précédent soit fini ou non :
/// un serveur lent y produit des appels qui s'empilent. On replante donc le
/// minuteur **après** chaque tour, ce qui borne la charge à un appel en vol.
///
/// ## La visibilité, qui n'est pas une finition
///
/// Un onglet en arrière-plan qui interroge toutes les quatre secondes vide la
/// batterie pour une page que personne ne regarde. On saute donc le tour quand
/// `visibilityState` vaut `hidden` — sans arrêter le minuteur, pour qu'il
/// reprenne seul.
///
/// Et l'on sonde **une fois de plus au retour**, sur `visibilitychange` :
/// c'est ce qui donne l'impression que la page était déjà à jour quand on y
/// revient, au lieu de la voir se corriger quatre secondes plus tard.
#[cfg(feature = "hydrate")]
pub fn veiller(action: impl Fn() + Clone + 'static) {
    use wasm_bindgen::prelude::Closure;
    use wasm_bindgen::JsCast;

    fn regarde() -> bool {
        leptos::prelude::window()
            .document()
            .map(|d| d.visibility_state() != web_sys::VisibilityState::Hidden)
            .unwrap_or(false)
    }

    // Le tour, qui se replante lui-même.
    fn planter(action: impl Fn() + Clone + 'static) {
        let suite = action.clone();
        leptos::prelude::set_timeout(
            move || {
                if regarde() {
                    suite();
                }
                planter(suite);
            },
            INTERVALLE,
        );
    }
    planter(action.clone());

    // **Le tour supplémentaire au retour.** Sans lui, revenir sur l'onglet
    // montre l'état d'avant pendant quatre secondes — le défaut le plus
    // visible de tout ce mécanisme, puisqu'il se produit pile au moment où
    // l'on regarde.
    let au_retour = Closure::<dyn FnMut()>::new(move || {
        if regarde() {
            action();
        }
    });
    if let Some(document) = leptos::prelude::window().document() {
        let _ = document.add_event_listener_with_callback(
            "visibilitychange",
            au_retour.as_ref().unchecked_ref(),
        );
    }
    // La fermeture doit survivre à cette fonction : le navigateur la rappellera
    // longtemps après. Même raisonnement que `suivre_la_lecture` dans
    // `passage.rs` — une fuite bornée, une par page qui veille.
    au_retour.forget();
}

/// Sur le serveur, il n'y a personne à prévenir et rien à rafraîchir.
#[cfg(not(feature = "hydrate"))]
pub fn veiller(_action: impl Fn() + Clone + 'static) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    /// ## L'intervalle est un arbitrage, pas une valeur libre
    ///
    /// Il décide à lui seul du coût et de la vivacité, et les deux tirent en
    /// sens contraire :
    ///
    /// | intervalle | appels / h / onglet | ressenti |
    /// |---|---|---|
    /// | 1 s | 3 600 | instantané, et coûteux |
    /// | **4 s** | **900** | on ne voit pas le délai |
    /// | 30 s | 120 | on voit le délai |
    ///
    /// Le coût est réel : chaque appel réveille une Lambda et lit DynamoDB.
    /// Passer à 1 s le quadruple sans que personne ne le remarque ; passer à
    /// 30 s rend le site moins réactif qu'une SPA, qui était la demande.
    ///
    /// Cette épreuve ne vérifie pas que 4 est le bon chiffre — elle empêche
    /// qu'il change **sans qu'on s'en aperçoive**. Une borne qui se fait
    /// franchir est une décision qu'on reprend ; une constante qu'on retouche
    /// est une facture qu'on découvre.
    #[test]
    fn l_intervalle_reste_dans_sa_bande() {
        let s = INTERVALLE.as_secs();
        assert!(
            (2..=10).contains(&s),
            "l'intervalle est à {s} s — hors de la bande 2..10. \
             Si c'est voulu, relire le tableau de coût au-dessus et déplacer \
             la borne en connaissance de cause."
        );
    }

    /// Le nombre d'appels par heure et par onglet, pour que le chiffre soit
    /// écrit quelque part plutôt que recalculé de mémoire.
    ///
    /// La veille **s'arrête quand l'onglet est caché** — c'est ce qui sépare
    /// ce chiffre d'un plafond réel. Un lecteur qui laisse le site ouvert
    /// dans un onglet de fond ne coûte rien.
    #[test]
    fn le_compte_horaire_est_celui_qu_on_croit() {
        let par_heure = 3600 / INTERVALLE.as_secs();
        assert_eq!(
            par_heure, 900,
            "l'intervalle donne {par_heure} appels/h/onglet au lieu de 900"
        );
    }

    /// ## Sur le serveur, la veille ne fait rien — et il faut le prouver
    ///
    /// `veiller` existe en deux versions : celle du navigateur, qui replante
    /// un `set_timeout`, et celle-ci, vide. La séparation tient à un seul
    /// `#[cfg(feature = "hydrate")]`.
    ///
    /// **Si ce garde-fou disparaissait**, le rendu serveur exécuterait la
    /// fermeture de rafraîchissement à chaque page servie : chaque visite
    /// déclencherait un appel au backend depuis le serveur lui-même, et le
    /// site se mettrait à se marteler sans qu'aucune page ne change
    /// d'apparence.
    ///
    ///   Un no-op qui n'est pas éprouvé n'est pas un no-op, c'est une
    ///   intention.
    ///
    /// Le défaut serait invisible : la page s'afficherait normalement.
    #[test]
    fn la_veille_du_serveur_n_appelle_rien() {
        // `Rc` et non un `Cell` emprunté : la signature de `veiller` exige
        // `'static`, parce que la version du navigateur confie sa fermeture à
        // `set_timeout` et qu'elle doit survivre à l'appel. Le témoin doit
        // donc être possédé des deux côtés.
        let appele = Rc::new(Cell::new(false));
        let temoin = Rc::clone(&appele);
        veiller(move || temoin.set(true));
        assert!(
            !appele.get(),
            "la veille a appelé son action hors du navigateur — le garde \
             #[cfg(feature = \"hydrate\")] a sauté, et chaque page servie \
             déclenchera un appel au backend"
        );
    }
}
