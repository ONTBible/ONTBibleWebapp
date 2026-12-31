//! Les pages — le propos.
//!
//! Une page assemble des composants du design system et n'écrit aucune valeur
//! de style : ni couleur, ni espacement, ni taille. Si une page a besoin d'une
//! forme qui n'existe pas, la forme se crée dans `design`, pas ici.
//!
//! Les pages légales font exception, et c'est assumé : un texte juridique est
//! écrit en balises ordinaires, et exiger un composant par paragraphe le
//! rendrait illisible à écrire comme à relire. `LegalPage` porte leur forme.

mod accessibility;
mod assistance;
mod home;
// Compilé mais non routé : sa page attend une relecture. Voir `app.rs`.
pub mod account;
pub mod account_passkeys;
pub mod administration;
pub mod application;
#[allow(dead_code)]
mod author;
mod book;
mod chuqqot;
mod entry;
mod lexicon;
mod negations;
mod part;
mod passage;
pub mod privacy;
mod pronunciation;
mod qahal;
mod read;
mod reason;
pub mod search;
mod settings;
mod terms;
mod updates;

pub use accessibility::Accessibility;
pub use account::{
    open_account, provide_account, Account, AccountBody, AccountOpen, AccountSheet, Highlights,
    Profile,
};
pub use administration::Administration;
pub use application::Application;
pub use assistance::Support;
pub use book::Book;
pub use chuqqot::Chuqqot;
pub use entry::Entry;
pub use home::Home;
pub use lexicon::Lexicon;
pub use negations::Negations;
pub use part::Part;
pub use passage::Passage;
pub use privacy::Privacy;
pub use pronunciation::Pronunciation;
pub use qahal::Qahal;
pub use read::Read;
pub use reason::Why;
pub use search::Search;
pub use settings::Settings;
pub use terms::Terms;
pub use updates::Updates;
