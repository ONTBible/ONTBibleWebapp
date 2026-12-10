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
pub mod domaine;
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
    leptos::mount::hydrate_body(App);
}
