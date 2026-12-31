//! Le domaine — ce que le site sait de La Bible ONT, indépendamment de tout.
//!
//! Cette couche ne dépend de **rien** : ni du serveur, ni du navigateur, ni
//! d'une bibliothèque de dates, ni du format des fichiers que produit le
//! pipeline. Elle compile aussi bien vers `wasm32` que vers Lambda, et c'est
//! la condition pour qu'un même calcul donne le même résultat des deux côtés.
//!
//! La règle qui la tient : elle ne fait entrer que des types qu'elle définit
//! elle-même ou que la bibliothèque standard fournit. Tout ce qui touche à
//! l'extérieur — lire un fichier, connaître l'heure — appartient aux couches
//! au-dessus, qui lui passent le résultat.

pub mod account;
pub mod administration;
pub mod corpus;
pub mod device;
pub mod highlight;
pub mod hosts;
pub mod lang;
pub mod lexicon;
pub mod numbers;
pub mod paths;
pub mod pool;
pub mod profile;
pub mod reading;
pub mod register;
pub mod release;
pub mod rich_text;
pub mod search;
pub mod selection;
pub mod sitemap;
pub mod text;
pub mod transcription;
pub mod verse_of_the_day;
