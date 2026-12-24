//! L'interface — ce que le lecteur voit.
//!
//! Elle dépend du domaine et de l'application, jamais l'inverse.
//!
//! `design` porte les composants de forme — un par fichier — et ils ignorent
//! ce qu'ils affichent. `pages` porte le propos, et n'écrit aucune valeur de
//! style. La séparation tient tant qu'une page ne contient ni couleur, ni
//! espacement, ni taille.

#[cfg(feature = "ssr")]
pub mod account;
pub mod app;
pub mod association;
pub mod catalogue;
pub mod defilement;
pub mod design;
pub mod fallback;
pub mod head;
pub mod history;
pub mod host_guard;
pub mod lang;
pub mod opening;
pub mod pages;
pub mod position;
pub mod public_account;
pub mod sample;
pub mod sheet_history;
pub mod shortcuts;
pub mod tree;
pub mod watch;
pub mod webauthn;
