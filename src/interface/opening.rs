//! Où le lecteur veut lire — ici, ou dans l'application.
//!
//! ## Pourquoi une question, et plus un enlèvement
//!
//! Jusqu'au 9 décembre 2026, le fichier d'association donnait les chemins de
//! lecture à l'app : le système l'ouvrait **avant** que la page n'existe. Trois
//! défauts en sont sortis dans la même journée — une connexion volée, des liens
//! qui ouvraient l'app sur rien, et un partage qui fabriquait lui-même la forme
//! illisible.
//!
//! L'auteur a tranché autrement, sur le modèle de Notion : la page se charge
//! toujours, et **elle propose**.
//!
//! > ==Le dialogue et le lien universel s'excluent sur une même adresse : le
//! > premier suppose que la page existe, le second l'empêche d'exister.==
//!
//! C'est pour ça que `PATHS` est vide dans `association.rs`. Les deux
//! moitiés ne veulent rien dire séparément.
//!
//! ## Ce que le choix engage, et ce qu'il n'engage pas
//!
//! Il ne quitte **pas** l'appareil. Ce n'est pas un réglage de lecture — ceux-là
//! vivent dans `ont.lecture` et voyagent avec le compte ; celui-ci dit par quel
//! logiciel on ouvre un lien, ce qui n'a aucun sens sur un autre appareil.
//!
//! Il est rangé à côté de `ont.position` et séparé d'elle, pour la même raison
//! qui les sépare l'une de l'autre : ==des choses qui se perdent sans la même
//! conséquence ne se rangent pas ensemble==.

use serde::{Deserialize, Serialize};

/// Ce que le lecteur a répondu, s'il a répondu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Opening {
    /// Il n'a pas encore choisi — c'est le défaut, et la bande se montre.
    #[default]
    #[serde(rename = "demande")]
    Ask,
    /// Il lit ici. La bande ne revient pas.
    Site,
    /// Il lit dans l'application.
    App,
}

/// La clé du stockage, **nommée dans les deux compilations**.
///
/// Elle n'est lue que par le navigateur, donc morte sous `ssr`. On la garde
/// visible quand même : ==le nom d'une clé de stockage est un contrat avec les
/// lecteurs — la renommer renvoie tout le monde à la question —, et un
/// contrat caché derrière un `cfg` se relit moins souvent qu'il ne le
/// faudrait.==
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
const KEY: &str = "ont.ouverture";

#[cfg(feature = "hydrate")]
fn storage() -> Option<web_sys::Storage> {
    // Même garde que `position` : un stockage refusé n'est pas une panne. Sans
    // lui, la bande se reproposera à chaque visite — désagréable, pas cassé.
    web_sys::window()?.local_storage().ok().flatten()
}

/// Ce que le lecteur a déjà répondu sur cet appareil.
pub fn read() -> Opening {
    #[cfg(feature = "hydrate")]
    {
        let Some(raw) = storage().and_then(|s| s.get_item(KEY).ok().flatten()) else {
            return Opening::Ask;
        };
        // Une valeur illisible vaut « pas encore répondu ». C'est le seul repli
        // qui ne décide à la place de personne : rendre `Site` tairait la
        // question sans qu'on l'ait posée, rendre `App` enverrait ailleurs.
        serde_json::from_str(&raw).unwrap_or_default()
    }
    #[cfg(not(feature = "hydrate"))]
    Opening::Ask
}

/// Retient la réponse.
#[allow(unused_variables)]
pub fn remember(choice: Opening) {
    #[cfg(feature = "hydrate")]
    {
        let Some(storage) = storage() else { return };
        if let Ok(json) = serde_json::to_string(&choice) {
            let _ = storage.set_item(KEY, &json);
        }
    }
}

/// L'adresse qui ouvre un passage dans l'application.
///
/// **Un schéma privé, pas un lien universel** — c'est tout l'objet du
/// changement. `ont://read/<livre>/<unité>?v=…` est traité par
/// `Router.swift:385` et son équivalent Android, et il existe **sur toutes les
/// versions déjà installées** : ce dessin ne demande rien à un magasin.
///
/// Le `?v=` est la même forme que partout — celle des liens partagés, celle
/// que le widget emploie. L'app arrive alors sur le passage **avec le verset
/// désigné**, carte d'actions ouverte.
pub fn app_path(book: &str, unit: &str, verses: &str) -> String {
    let base = format!("ont://read/{book}/{unit}");
    if verses.is_empty() {
        base
    } else {
        format!("{base}?v={verses}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le défaut est **la question**, et il le reste quoi qu'on lise.
    ///
    /// Les trois cas qui rendent `Ask` sont distincts et se confondent
    /// facilement : rien d'écrit, une valeur d'une version d'avant, un stockage
    /// refusé. ==Un défaut qui dépend de la façon dont la lecture a échoué
    /// finit par décider à la place du lecteur.==
    #[test]
    fn unreadable_value_is_the_question() {
        assert_eq!(Opening::default(), Opening::Ask);
        assert_eq!(
            serde_json::from_str::<Opening>("\"autre-chose\"").unwrap_or_default(),
            Opening::Ask
        );
        assert_eq!(
            serde_json::from_str::<Opening>("").unwrap_or_default(),
            Opening::Ask
        );
    }

    /// Les trois valeurs se relisent telles qu'elles s'écrivent.
    ///
    /// Elles traversent `localStorage`, donc une version qui renommerait une
    /// variante ferait retomber tous les lecteurs sur la question — sans
    /// erreur, et sans que personne ne le remarque avant les plaintes.
    #[test]
    fn three_responses_round_trip() {
        for choice in [Opening::Ask, Opening::Site, Opening::App] {
            let json = serde_json::to_string(&choice).expect("sérialisable");
            assert_eq!(serde_json::from_str::<Opening>(&json).unwrap(), choice);
        }
        // La forme écrite, nommée : c'est elle qui est dans le stockage des
        // lecteurs, et la renommer les renvoie tous à la question.
        assert_eq!(serde_json::to_string(&Opening::App).unwrap(), "\"app\"");
        assert_eq!(serde_json::to_string(&Opening::Site).unwrap(), "\"site\"");
    }

    /// L'adresse est celle que les deux liseuses savent recevoir.
    ///
    /// `Router.swift:385` lit `parts.first` comme livre et `parts[1]` comme
    /// unité, sous l'hôte `read`. Une adresse qui s'en écarterait n'ouvrirait
    /// rien — et **rien ne le dirait**, un schéma privé inconnu échouant en
    /// silence sur iOS.
    #[test]
    fn app_path_has_the_shape_its_router_reads() {
        let without = app_path("bereshit", "bereshit-1", "");
        assert_eq!(without, "ont://read/bereshit/bereshit-1");

        let with = app_path("bereshit", "bereshit-1", "1-3");
        assert_eq!(with, "ont://read/bereshit/bereshit-1?v=1-3");

        // Le schéma, l'hôte, puis livre et unité dans cet ordre — c'est ce que
        // le routeur découpe, et rien d'autre ne l'intéresse.
        assert!(with.starts_with("ont://read/"), "l'hôte doit être « read »");
    }
}
