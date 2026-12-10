//! Les pages — le propos.
//!
//! Une page assemble des composants du design system et n'écrit aucune valeur
//! de style : ni couleur, ni espacement, ni taille. Si une page a besoin d'une
//! forme qui n'existe pas, la forme se crée dans `design`, pas ici.
//!
//! Les pages légales font exception, et c'est assumé : un texte juridique est
//! écrit en balises ordinaires, et exiger un composant par paragraphe le
//! rendrait illisible à écrire comme à relire. `PageLegale` porte leur forme.

mod accessibilite;
mod accueil;
mod assistance;
// Compilé mais non routé : sa page attend une relecture. Voir `app.rs`.
pub mod administration;
pub mod application;
#[allow(dead_code)]
mod auteur;
mod chuqqot;
pub mod compte;
mod conditions;
pub mod confidentialite;
mod fiche;
mod lexique;
mod lire;
mod livre;
mod negations;
mod partie;
mod passage;
mod pourquoi;
mod prononciation;
mod qahal;
pub mod recherche;
mod reglages;

pub use accessibilite::Accessibilite;
pub use accueil::Accueil;
pub use administration::Administration;
pub use application::Application;
pub use assistance::Assistance;
pub use chuqqot::Chuqqot;
pub use compte::{
    fournir_le_compte, ouvrir_le_compte, Compte, CompteOuvert, CorpsDuCompte, FeuilleDuCompte,
    Profil, Surlignages,
};
pub use conditions::Conditions;
pub use confidentialite::Confidentialite;
pub use fiche::Fiche;
pub use lexique::Lexique;
pub use lire::Lire;
pub use livre::Livre;
pub use negations::Negations;
pub use partie::Partie;
pub use passage::Passage;
pub use pourquoi::Pourquoi;
pub use prononciation::Prononciation;
pub use qahal::Qahal;
pub use recherche::Recherche;
pub use reglages::Reglages;
