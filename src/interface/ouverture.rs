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
//! C'est pour ça que `CHEMINS` est vide dans `association.rs`. Les deux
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
pub enum Ouverture {
    /// Il n'a pas encore choisi — c'est le défaut, et la bande se montre.
    #[default]
    Demande,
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
const CLE: &str = "ont.ouverture";

#[cfg(feature = "hydrate")]
fn stockage() -> Option<web_sys::Storage> {
    // Même garde que `position` : un stockage refusé n'est pas une panne. Sans
    // lui, la bande se reproposera à chaque visite — désagréable, pas cassé.
    web_sys::window()?.local_storage().ok().flatten()
}

/// Ce que le lecteur a déjà répondu sur cet appareil.
pub fn lire() -> Ouverture {
    #[cfg(feature = "hydrate")]
    {
        let Some(brut) = stockage().and_then(|s| s.get_item(CLE).ok().flatten()) else {
            return Ouverture::Demande;
        };
        // Une valeur illisible vaut « pas encore répondu ». C'est le seul repli
        // qui ne décide à la place de personne : rendre `Site` tairait la
        // question sans qu'on l'ait posée, rendre `App` enverrait ailleurs.
        serde_json::from_str(&brut).unwrap_or_default()
    }
    #[cfg(not(feature = "hydrate"))]
    Ouverture::Demande
}

/// Retient la réponse.
#[allow(unused_variables)]
pub fn retenir(choix: Ouverture) {
    #[cfg(feature = "hydrate")]
    {
        let Some(stockage) = stockage() else { return };
        if let Ok(json) = serde_json::to_string(&choix) {
            let _ = stockage.set_item(CLE, &json);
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
pub fn adresse_dans_l_app(livre: &str, unite: &str, versets: &str) -> String {
    let base = format!("ont://read/{livre}/{unite}");
    if versets.is_empty() {
        base
    } else {
        format!("{base}?v={versets}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le défaut est **la question**, et il le reste quoi qu'on lise.
    ///
    /// Les trois cas qui rendent `Demande` sont distincts et se confondent
    /// facilement : rien d'écrit, une valeur d'une version d'avant, un stockage
    /// refusé. ==Un défaut qui dépend de la façon dont la lecture a échoué
    /// finit par décider à la place du lecteur.==
    #[test]
    fn une_valeur_illisible_vaut_la_question() {
        assert_eq!(Ouverture::default(), Ouverture::Demande);
        assert_eq!(
            serde_json::from_str::<Ouverture>("\"autre-chose\"").unwrap_or_default(),
            Ouverture::Demande
        );
        assert_eq!(
            serde_json::from_str::<Ouverture>("").unwrap_or_default(),
            Ouverture::Demande
        );
    }

    /// Les trois valeurs se relisent telles qu'elles s'écrivent.
    ///
    /// Elles traversent `localStorage`, donc une version qui renommerait une
    /// variante ferait retomber tous les lecteurs sur la question — sans
    /// erreur, et sans que personne ne le remarque avant les plaintes.
    #[test]
    fn les_trois_reponses_font_l_aller_retour() {
        for choix in [Ouverture::Demande, Ouverture::Site, Ouverture::App] {
            let json = serde_json::to_string(&choix).expect("sérialisable");
            assert_eq!(serde_json::from_str::<Ouverture>(&json).unwrap(), choix);
        }
        // La forme écrite, nommée : c'est elle qui est dans le stockage des
        // lecteurs, et la renommer les renvoie tous à la question.
        assert_eq!(serde_json::to_string(&Ouverture::App).unwrap(), "\"app\"");
        assert_eq!(serde_json::to_string(&Ouverture::Site).unwrap(), "\"site\"");
    }

    /// L'adresse est celle que les deux liseuses savent recevoir.
    ///
    /// `Router.swift:385` lit `parts.first` comme livre et `parts[1]` comme
    /// unité, sous l'hôte `read`. Une adresse qui s'en écarterait n'ouvrirait
    /// rien — et **rien ne le dirait**, un schéma privé inconnu échouant en
    /// silence sur iOS.
    #[test]
    fn l_adresse_de_l_app_a_la_forme_que_son_routeur_lit() {
        let sans = adresse_dans_l_app("bereshit", "bereshit-1", "");
        assert_eq!(sans, "ont://read/bereshit/bereshit-1");

        let avec = adresse_dans_l_app("bereshit", "bereshit-1", "1-3");
        assert_eq!(avec, "ont://read/bereshit/bereshit-1?v=1-3");

        // Le schéma, l'hôte, puis livre et unité dans cet ordre — c'est ce que
        // le routeur découpe, et rien d'autre ne l'intéresse.
        assert!(avec.starts_with("ont://read/"), "l'hôte doit être « read »");
    }
}
