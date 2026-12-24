//! Ce que l'écran d'administration montre — et rien de plus.
//!
//! # Pourquoi ce module est si petit
//!
//! Il ne porte **que la forme de la réponse** du backend. Pas de règle, pas de
//! calcul : le site n'a aucune autorité sur les droits, il les affiche. Toute
//! la logique vit dans `backend/src/domain/droits.rs`, et la redoubler ici
//! produirait deux vérités dont l'une vieillirait en silence.
//!
//! > ==Une liste recopiée d'un dépôt voisin ne se périme pas bruyamment : elle
//! > se relit comme une mesure.==
//!
//! D'où un parti pris qui se voit dans les types ci-dessous : `nature` et
//! `rights` sont des **chaînes**, non des énumérations. Une énumération
//! obligerait ce dépôt à connaître la liste des droits du backend, donc à la
//! recopier, donc à la laisser diverger le jour où un droit s'ajoute là-bas.
//! Le site affiche ce que le serveur a répondu.

use serde::{Deserialize, Serialize};

/// Un sujet déclaré dans `ONT_DROITS`, tel que le backend le rend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistrySubject {
    /// Ce que la déclaration portait, **sans l'arobase** — c'est `nature` qui
    /// dit laquelle des deux formes c'était.
    #[serde(rename = "sujet")]
    pub subject: String,

    /// `"nom"` ou `"identifiant"`. Chaîne libre à dessein : voir l'en-tête.
    pub nature: String,

    /// Les clés des droits portés, dans l'ordre du backend.
    #[serde(rename = "droits", deserialize_with = "read_rights")]
    pub rights: Vec<String>,

    /// Ce sujet désigne-t-il un compte réel ?
    ///
    /// `None` veut dire **« on n'a pas pu vérifier »**, pas « non ». La
    /// distinction porte tout le sens de cette colonne : afficher « ne désigne
    /// personne » parce que la table n'a pas répondu transformerait une panne
    /// en accusation, et enverrait chercher une faute de frappe qui n'existe
    /// pas.
    #[serde(rename = "designe")]
    pub designated: Option<bool>,

    /// Le nom d'usage que porte **aujourd'hui** le compte que ce sujet désigne.
    ///
    /// C'est ce qui rend le renommage visible : le sujet est figé dans
    /// `ONT_DROITS`, le nom du compte ne l'est pas. Le backend le remplit pour
    /// une ligne `id` ; pour une ligne `name`, il vaut toujours `None`,
    /// puisque la réponse serait le sujet lui-même.
    ///
    /// `None` ne veut donc pas dire « pas de nom » mais **« rien à montrer
    /// ici »** — compte sans nom, ligne `name`, ou table muette. `designated` porte
    /// déjà la nuance pour ce qui en a besoin.
    ///
    /// `default`, parce que le champ arrive après la page : un backend qui ne le
    /// sert pas encore doit continuer de rendre le registre, pas une erreur.
    #[serde(default)]
    #[serde(rename = "nom_actuel")]
    pub current_name: Option<String>,

    /// The rights this subject holds from `ONT_DROITS` — the base no screen can
    /// remove. Shown locked, never as a switch: the route would refuse to take
    /// them away, and a switch would show a removal that did not happen.
    ///
    /// **`None` when the backend does not say** — « we do not know » is not
    /// « none », and the card stays read-only rather than offer switches over
    /// an unknown base.
    #[serde(default, deserialize_with = "read_some_rights")]
    #[serde(rename = "socle")]
    pub base: Option<Vec<String>>,

    /// The rights granted from a screen, on top of the base. This is what a
    /// `PUT` replaces.
    #[serde(default, deserialize_with = "read_some_rights")]
    #[serde(rename = "accordes")]
    pub granted: Option<Vec<String>>,
}

impl RegistrySubject {
    /// Both halves known: only then can the card offer switches.
    pub fn editable(&self) -> Option<(&[String], &[String])> {
        Some((self.base.as_deref()?, self.granted.as_deref()?))
    }

    /// Is this the subject a person typed? `@Gloiiire_` and `gloiiire_` are
    /// the same name — the backend normalises it the same way.
    pub fn is_typed(&self, typed: &str) -> bool {
        let typed = typed.trim();
        match self.nature.as_str() {
            "nom" => typed
                .strip_prefix('@')
                .is_some_and(|name| name.eq_ignore_ascii_case(&self.subject)),
            _ => typed.eq_ignore_ascii_case(&self.subject),
        }
    }
}

/// What « Ajouter une personne » sends for `typed` with the rights `chosen`.
///
/// **The union with what the subject already holds by grant**, when it is
/// already in the registry: the route sets a state, so sending only the
/// chosen rights would *remove* the others — « add administration » would
/// take the workshop away.
pub fn rights_to_add(subjects: &[RegistrySubject], typed: &str, chosen: &[String]) -> Vec<String> {
    let mut rights: Vec<String> = chosen.to_vec();
    if let Some(existing) = subjects.iter().find(|s| s.is_typed(typed)) {
        if let Some(granted) = &existing.granted {
            rights.extend(granted.iter().cloned());
        }
    }
    rights.sort();
    rights.dedup();
    rights
}

/// Who made a change, as the journal shows it.
///
/// The registry's current name for that identifier when it knows one — an
/// identifier does not read —, otherwise its first eight characters.
pub fn journal_author(by: &str, subjects: &[RegistrySubject]) -> String {
    subjects
        .iter()
        .find(|s| s.nature == "identifiant" && s.subject == by)
        .and_then(|s| s.current_name.as_ref())
        .map(|name| format!("@{name}"))
        .unwrap_or_else(|| format!("{}…", by.chars().take(8).collect::<String>()))
}

impl RegistrySubject {
    /// La forme telle qu'on l'écrirait dans `ONT_DROITS` — avec l'arobase pour
    /// un nom.
    ///
    /// Sert à l'affichage : montrer `gloiiire_` sans arobase obligerait le
    /// lecteur à se rappeler laquelle des deux colonnes dit la nature. Montrer
    /// `@gloiiire_` se recopie tel quel dans la configuration.
    pub fn as_written(&self) -> String {
        if self.nature == "nom" {
            format!("@{}", self.subject)
        } else {
            self.subject.clone()
        }
    }
}

/// La clé du droit qui ouvre l'écran d'administration, telle que le backend
/// la sert dans `GET /droits`.
///
/// **Une clé et non une liste** : l'en-tête de ce module refuse de recopier
/// l'énumération du backend. Une clé est le contrat — `Droit::key()` le dit
/// là-bas, « on ne renomme pas une clé sans casser les apps déjà
/// installées » —, et c'est la seule dont la page « Vous » a besoin.
/// The names a right goes by on the wire, old and new, and the one this
/// screen uses for it. ONTBibleApp renames « atelier » to « workshop »
/// (#929, #933, #936): the backend already **accepts** both and still
/// **emits** the old names. Read either, write the old ones, and the day the
/// emission switches nothing here moves.
const RENAMED_RIGHTS: [(&str, &str); 2] = [
    ("workshop", "atelier"),
    ("workshop-preview", "atelier-essai"),
];

/// A right key as this screen knows it, whichever name the backend gave it.
pub fn known_name(key: &str) -> String {
    RENAMED_RIGHTS
        .iter()
        .find(|(new, _)| *new == key)
        .map_or(key, |(_, old)| old)
        .to_owned()
}

fn known_names(keys: Vec<String>) -> Vec<String> {
    let mut names: Vec<String> = Vec::with_capacity(keys.len());
    for key in keys {
        let name = known_name(&key);
        // Both names of one right, sent together, are one right.
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// Reads a list of right keys under the names this screen uses.
pub fn read_rights<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    Vec::<String>::deserialize(d).map(known_names)
}

/// The same, for a list the backend may leave out.
pub fn read_some_rights<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<String>>, D::Error> {
    Option::<Vec<String>>::deserialize(d).map(|keys| keys.map(known_names))
}

pub const ADMINISTRATION_KEY: &str = "administration";

/// The rights a screen can grant, with the label it shows.
///
/// **A list, against this module's rule of copying nothing from the backend —
/// and the exception is safe in one direction only.** A screen must offer
/// something to switch on; the backend has no route that lists its keys. If
/// the backend gains a key, the screen simply does not offer it yet. If it
/// loses one, a `PUT` carrying it is refused whole (422) and the screen says
/// so: a stale list fails loudly, never silently.
pub const KNOWN_RIGHTS: [(&str, &str); 2] = [
    ("atelier", "Atelier — le texte non relu"),
    (ADMINISTRATION_KEY, "Administration — cet écran"),
];

/// Rights the screen names but does not offer to grant.
///
/// `atelier-essai` (the backend's `PreviewWorkshop`) is held by accounts
/// today; whether this screen grants it is Gloire's call, not yet made. Until
/// then it is shown — labelled, locked — wherever an account holds it: a right
/// the screen cannot switch is still a right the account has. Label taken from
/// the app's registry (ONTBibleApp#623), so both screens say the same words.
pub const NAMED_ONLY_RIGHTS: [(&str, &str); 1] =
    [("atelier-essai", "Essai — l'atelier avant les testeurs")];

/// What a subject holds that the screen does not offer, in the server's order.
pub fn held_but_not_offered(base: &[String], granted: &[String]) -> Vec<String> {
    let mut held: Vec<String> = Vec::new();
    for key in base.iter().chain(granted) {
        if !KNOWN_RIGHTS.iter().any(|(k, _)| k == key) && !held.contains(key) {
            held.push(key.clone());
        }
    }
    held
}

/// What a subject must hold **by grant** once a right is switched on or off.
///
/// The `PUT` carries a desired state, not a change: the whole granted list.
/// Built from the granted list the server last returned — never from what the
/// screen shows — so a click cannot send a state the server never had.
pub fn granted_with(granted: &[String], key: &str, on: bool) -> Vec<String> {
    let mut next: Vec<String> = granted
        .iter()
        .filter(|k| k.as_str() != key)
        .cloned()
        .collect();
    if on {
        next.push(key.to_string());
    }
    next.sort();
    next
}

/// The server's answer to a `PUT /administration/droits`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RightsChange {
    #[serde(rename = "sujet")]
    pub subject: String,
    pub nature: String,
    #[serde(rename = "avant", deserialize_with = "read_rights")]
    pub before: Vec<String>,
    #[serde(rename = "accordes", deserialize_with = "read_rights")]
    pub granted: Vec<String>,
    #[serde(rename = "socle", deserialize_with = "read_rights")]
    pub base: Vec<String>,
}

/// One line of `GET /administration/journal`: who changed what, and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    /// RFC 3339, as the backend writes it.
    #[serde(rename = "quand")]
    pub when: String,
    /// The account that made the change — an identifier.
    #[serde(rename = "par")]
    pub by: String,
    #[serde(rename = "sujet")]
    pub subject: String,
    pub nature: String,
    #[serde(rename = "avant", deserialize_with = "read_rights")]
    pub before: Vec<String>,
    #[serde(rename = "apres", deserialize_with = "read_rights")]
    pub after: Vec<String>,
}

/// The label of a right key, or the key itself when the screen does not know
/// it — a key the backend added since is shown as it is, not hidden.
pub fn right_label(key: &str) -> &str {
    KNOWN_RIGHTS
        .iter()
        .chain(NAMED_ONLY_RIGHTS.iter())
        .find(|(k, _)| *k == key)
        .map(|(_, label)| *label)
        .unwrap_or(key)
}

/// Ces droits ouvrent-ils l'écran d'administration ?
pub fn can_administer(rights: &[String]) -> bool {
    rights.iter().any(|d| d == ADMINISTRATION_KEY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_a_right_sends_the_whole_granted_list() {
        let granted = vec!["atelier".to_string()];
        assert_eq!(
            granted_with(&granted, "administration", true),
            vec!["administration", "atelier"]
        );
        assert_eq!(
            granted_with(&granted, "atelier", false),
            Vec::<String>::new()
        );
        // Idempotent, like the route: switching on what is on changes nothing.
        assert_eq!(granted_with(&granted, "atelier", true), vec!["atelier"]);
    }

    #[test]
    fn base_and_granted_are_read_when_served_and_default_to_empty() {
        let before = r#"{"sujet":"x","nature":"nom","droits":["atelier"],"designe":true}"#;
        let subject: RegistrySubject = serde_json::from_str(before).expect("réponse d'avant #453");
        assert!(subject.base.is_none() && subject.granted.is_none());
        assert!(
            subject.editable().is_none(),
            "absent n'est pas vide : lecture seule"
        );
        let after = r#"{"sujet":"x","nature":"nom","droits":["atelier","administration"],"designe":true,"socle":["administration"],"accordes":["atelier"]}"#;
        let subject: RegistrySubject = serde_json::from_str(after).expect("réponse de #453");
        assert_eq!(
            subject.base.as_deref(),
            Some(&["administration".to_string()][..])
        );
        assert_eq!(
            subject.granted.as_deref(),
            Some(&["atelier".to_string()][..])
        );
    }

    #[test]
    fn change_and_journal_read_the_backend_names() {
        let change: RightsChange = serde_json::from_str(
            r#"{"sujet":"gloiiire_","nature":"nom","avant":[],"accordes":["atelier"],"socle":[]}"#,
        )
        .expect("réponse du PUT");
        assert_eq!(change.granted, vec!["atelier"]);
        let entry: JournalEntry = serde_json::from_str(
            r#"{"quand":"2026-12-10T16:00:00Z","par":"edcd","sujet":"x","nature":"nom","avant":[],"apres":["atelier"]}"#,
        )
        .expect("entrée du journal");
        assert_eq!(entry.after, vec!["atelier"]);
    }

    fn subject(
        name: &str,
        nature: &str,
        granted: &[&str],
        current: Option<&str>,
    ) -> RegistrySubject {
        RegistrySubject {
            subject: name.into(),
            nature: nature.into(),
            rights: vec![],
            designated: Some(true),
            current_name: current.map(Into::into),
            base: Some(vec![]),
            granted: Some(granted.iter().map(|s| s.to_string()).collect()),
        }
    }

    #[test]
    fn adding_someone_already_there_keeps_what_they_hold() {
        let registry = [subject("gloiiire_", "nom", &["atelier"], None)];
        let chosen = vec!["administration".to_string()];
        // Case and arobase do not make another person.
        assert_eq!(
            rights_to_add(&registry, "@Gloiiire_", &chosen),
            vec!["administration", "atelier"]
        );
        assert_eq!(
            rights_to_add(&registry, "@quelquun", &chosen),
            vec!["administration"]
        );
    }

    #[test]
    fn journal_names_an_author_the_registry_knows() {
        let registry = [subject(
            "edcd7cb1-c715-4007",
            "identifiant",
            &[],
            Some("gloiiire_"),
        )];
        assert_eq!(
            journal_author("edcd7cb1-c715-4007", &registry),
            "@gloiiire_"
        );
        assert_eq!(journal_author("0123456789abcdef", &registry), "01234567…");
    }

    #[test]
    fn unknown_key_is_shown_as_it_is() {
        assert_eq!(right_label("archives"), "archives");
        assert!(right_label("atelier").starts_with("Atelier"));
        assert!(right_label("atelier-essai").starts_with("Essai"));
        assert_eq!(right_label("inconnu"), "inconnu");
    }

    #[test]
    fn only_admin_right_opens_screen() {
        let workshop = vec!["atelier".to_string()];
        let both = vec!["atelier".to_string(), "administration".to_string()];
        assert!(!can_administer(&[]));
        assert!(!can_administer(&workshop));
        assert!(can_administer(&both));
    }

    #[test]
    fn response_without_current_name_still_reads() {
        let raw = r#"{"sujet":"gloiiire_","nature":"nom","droits":["atelier"],"designe":true}"#;
        let subject: RegistrySubject = serde_json::from_str(raw).expect("réponse d'avant le champ");
        assert_eq!(subject.current_name, None);
    }

    #[test]
    fn current_name_is_read_when_backend_serves_it() {
        let raw = r#"{"sujet":"edcd7cb1","nature":"identifiant","droits":["administration"],"designe":true,"nom_actuel":"gloiiire_"}"#;
        let subject: RegistrySubject = serde_json::from_str(raw).expect("réponse avec le champ");
        assert_eq!(subject.current_name.as_deref(), Some("gloiiire_"));
    }

    #[test]
    fn a_held_right_the_screen_does_not_offer_is_still_listed() {
        let base = vec!["administration".to_string(), "atelier-essai".to_string()];
        let granted = vec![
            "atelier".to_string(),
            "atelier-essai".to_string(),
            "futur".to_string(),
        ];
        assert_eq!(
            held_but_not_offered(&base, &granted),
            vec!["atelier-essai", "futur"]
        );
        assert!(held_but_not_offered(&[], &["atelier".to_string()]).is_empty());
    }

    #[test]
    fn the_workshop_names_read_as_the_atelier_ones() {
        assert_eq!(known_name("workshop"), "atelier");
        assert_eq!(known_name("workshop-preview"), "atelier-essai");
        assert_eq!(known_name("administration"), "administration");
        let read: RegistrySubject = serde_json::from_str(
            r#"{"sujet":"x","nature":"nom","droits":["workshop","atelier","workshop-preview"],"socle":["workshop"],"accordes":["workshop-preview"]}"#,
        )
        .expect("a registry line with the new names");
        assert_eq!(read.rights, vec!["atelier", "atelier-essai"]);
        assert_eq!(read.base.as_deref(), Some(&["atelier".to_string()][..]));
        assert_eq!(
            read.granted.as_deref(),
            Some(&["atelier-essai".to_string()][..])
        );
        let entry: JournalEntry = serde_json::from_str(
            r#"{"quand":"2026-12-24T06:00:00Z","par":"x","sujet":"x","nature":"nom","avant":["workshop"],"apres":[]}"#,
        )
        .expect("a journal line with the new names");
        assert_eq!(entry.before, vec!["atelier"]);
        // And what goes back out keeps the old name.
        let json = serde_json::to_string(&read).expect("serialise");
        assert!(
            json.contains(r#""droits":["atelier","atelier-essai"]"#),
            "{json}"
        );
    }
}
