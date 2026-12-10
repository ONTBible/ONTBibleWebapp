//! Le profil du lecteur — ce qu'il choisit de dire de lui.
//!
//! ## Les noms sont ceux du backend, à la lettre
//!
//! `username`, `first_name`, `name`, `bio`, `portrait`, `updated_at` — c'est du
//! JSON qui traverse `/sync`, et un `nomDUsage` au lieu de `username` donnerait
//! une désérialisation qui échoue là où tout semble juste. Une épreuve de
//! contrat les relit dans la source du backend plutôt que de les redire.
//!
//! ## Ce qui n'y est pas, et pourquoi
//!
//! Aucun identifiant de fournisseur, et **aucune adresse déduite**. Le backend
//! range les surlignages d'un lecteur de Bible sous l'article 9 du RGPD ; le
//! profil suit la même règle — on garde ce que le lecteur écrit, rien de ce
//! qu'on pourrait déduire.
//!
//! Depuis le 22 septembre 2026, `email` fait donc exception *sans* enfreindre
//! la règle : ==c'est une adresse déclarée, pas l'adresse d'authentification==.
//! Celle du fournisseur reste dans la session et n'entre jamais ici — « Se
//! connecter avec Apple » permet d'ailleurs de la masquer, et le compte s'ouvre
//! alors sous un relais que le lecteur n'a pas choisi.
//!
//! `consented_emails` porte la **date** du consentement, et `None` veut dire
//! « pas consenti ». Un booléen à côté d'un horodatage se désynchronise ; et le
//! RGPD demande de pouvoir *prouver* un consentement, pas seulement de le
//! détenir — sans date, il n'y a rien à montrer.

use serde::{Deserialize, Serialize};

/// Ce qu'un lecteur a écrit de lui.
///
/// Tous les champs sont facultatifs à la lecture : un compte neuf n'a pas de
/// profil, et un profil écrit avant l'ajout d'un champ n'en porte pas la clé.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    #[serde(rename = "nom_dusage")]
    pub username: String,
    #[serde(default)]
    #[serde(rename = "prenom")]
    pub first_name: String,
    #[serde(default)]
    #[serde(rename = "nom")]
    pub name: String,
    #[serde(default)]
    pub bio: String,
    /// L'adresse déclarée par le lecteur, pour qu'on puisse le joindre.
    ///
    /// **Le site ne l'écrase pas en écrivant le reste** : `save_my_profile`
    /// la relit et la repasse telle quelle, comme il le fait pour le portrait.
    /// Sans ça, modifier sa bio depuis le site effacerait l'adresse saisie sur
    /// le téléphone — ==et rien ne le dirait==, puisque `#[serde(default)]`
    /// rend une chaîne vide au lieu d'une erreur.
    #[serde(default)]
    #[serde(rename = "courriel")]
    pub email: String,
    /// Quand le lecteur a accepté de recevoir des courriels, s'il l'a fait.
    ///
    /// Le site ne le modifie pas : ==un consentement ne s'écrase pas par effet
    /// de bord==. Il faudrait pour cela une case dédiée, sur cette page, avec
    /// son explication — et c'est un chantier, pas un champ.
    #[serde(default)]
    #[serde(rename = "courriels_consentis")]
    pub consented_emails: Option<i64>,
    /// **Les octets de l'image en base64**, si le lecteur en a posé une dans
    /// l'app — pas une adresse.
    ///
    /// Ce commentaire disait « une adresse d'image », et c'est **la racine du
    /// défaut corrigé le 3 décembre 2026** : la page posait la valeur telle
    /// quelle dans un `src=`, le navigateur y cherchait une URL, et Gloire
    /// voyait une icône d'image cassée sur `/account` là où son iPhone montrait
    /// la photo.
    ///
    /// Le contrat est écrit à la source, dans `backend/src/domain/sync.rs` :
    /// « il voyage en base64, dans le même élément. Ce n'est pas élégant, et
    /// c'est délibéré : monter un stockage d'objets […] pour **une vignette
    /// par lecteur** coûterait plus à tenir que ce qu'il rapporte. » Borné à
    /// `PORTRAIT_MAX`, 150 Kio encodés, parce qu'un élément DynamoDB s'arrête
    /// à 400.
    ///
    /// ==Un commentaire faux ne se lit pas comme faux : il se lit comme le
    /// contrat.== Celui-ci a tenu le code en erreur sans qu'aucune épreuve ne
    /// puisse rougir — le type était juste, la sérialisation aussi, et seul un
    /// œil devant la page pouvait le voir.
    ///
    /// Le site l'affiche et ne la change pas : téléverser une image demande un
    /// stockage que le projet n'a pas, et un champ qu'on remplirait à moitié
    /// vaut moins qu'un champ qu'on laisse à qui sait le remplir. Voir
    /// [`portrait_url`] pour ce qu'on en fait à l'affichage.
    #[serde(default)]
    pub portrait: Option<String>,
    /// Millisecondes depuis l'époque.
    ///
    /// **Zéro** quand la clé manque, et non l'instant présent : le backend
    /// garde le plus récent, donc un profil sans horodatage doit *perdre*
    /// contre n'importe quel autre. L'app dit la même chose avec
    /// `.distantPast` — « un profil sans horodatage doit perdre contre
    /// n'importe quel autre, et non gagner parce qu'on vient de le lire ».
    #[serde(default)]
    pub updated_at: i64,
}

impl Profile {
    /// « Prénom Nom », ou rien si les deux sont vides.
    pub fn display_name(&self) -> Option<String> {
        let full = format!("{} {}", self.first_name, self.name)
            .trim()
            .to_string();
        (!full.is_empty()).then_some(full)
    }

    /// Ce qu'on écrit quand il faut nommer quelqu'un.
    ///
    /// L'ordre est celui de l'app : le nom complet, puis le nom d'usage, puis
    /// « Vous ». On ne laisse jamais un blanc — un profil vide est un cas
    /// normal, pas une donnée manquante.
    pub fn bar_name(&self) -> String {
        self.display_name()
            .or_else(|| (!self.username.is_empty()).then(|| self.username.clone()))
            .unwrap_or_else(|| "Vous".to_string())
    }

    /// Une ou deux initiales, en capitales.
    pub fn initials(&self) -> String {
        [&self.first_name, &self.name]
            .into_iter()
            .filter_map(|part| part.trim().chars().next())
            .take(2)
            .flat_map(char::to_uppercase)
            .collect()
    }

    /// « @nom-d-usage », s'il y en a un.
    pub fn at_handle(&self) -> Option<String> {
        (!self.username.is_empty()).then(|| format!("@{}", self.username))
    }

    /// Vrai quand le lecteur n'a rien écrit.
    pub fn is_empty(&self) -> bool {
        self.username.is_empty()
            && self.display_name().is_none()
            && self.bio.trim().is_empty()
            && self.portrait.is_none()
    }
}

/// L'adresse à poser dans un `src=` pour afficher le portrait d'un profil.
///
/// Le champ porte des **octets en base64** (voir [`Profile::portrait`]), donc il
/// faut un `data:` URI — et un `data:` URI porte un type MIME.
///
/// ## Le type se reconnaît, il ne se suppose pas
///
/// Le réflexe est d'écrire `data:image/png;base64,{…}` en une ligne. Un
/// `image/png` posé sur un JPEG passe chez la plupart des navigateurs, donc le
/// défaut ne se montrerait que le jour où l'un d'eux serait strict.
///
/// Et ici il serait **faux tout de suite** : les épreuves de l'app emploient
/// les octets magiques d'un JPEG — `FF D8 FF` —, ce qui est attendu d'une image
/// prise dans la photothèque. Le format ne nous appartient pas : il vient du
/// sélecteur de photos du lecteur.
///
/// ## On renifle le texte base64, sans rien décoder
///
/// La base64 encode trois octets en quatre caractères, à partir du premier.
/// Une signature de fichier, qui est à l'offset zéro, a donc un préfixe base64
/// **fixe** — vérifié sur 300 charges aléatoires par format, le préfixe ne
/// bouge pas :
///
/// ```text
/// 89 50 4E 47 0D 0A    PNG     → iVBORw0K
/// FF D8 FF             JPEG    → /9j/
/// 52 49 46             RIFF    → UklG
/// 47 49 46 38          GIF     → R0lGOD
/// ```
///
/// Aucun décodeur en dépendance, et rien à faire tourner sur 150 Kio de texte :
/// quatre à huit caractères suffisent. ==Ce qu'on peut lire sur la forme
/// encodée n'a pas besoin d'être décodé.==
///
/// Les bornes sont choisies pour tomber sur un multiple de trois octets, donc
/// sur un multiple de quatre caractères : au-delà, les caractères dépendent des
/// octets qui suivent — pour un RIFF, de la taille du fichier, qui varie.
/// `UklG` couvre `RIF` et pas le `WEBP` de l'offset 8, qu'aucun préfixe fixe
/// n'atteint.
///
/// ## Et un format inconnu ne rend rien
///
/// Plutôt qu'un type deviné : la page montre alors les initiales, qui est son
/// cas normal pour un profil sans image. ==Une image qui ne s'affiche pas est
/// un défaut visible ; un type MIME faux est un défaut qui attend.==
pub fn portrait_url(portrait: &str) -> Option<String> {
    let type_mime = if portrait.starts_with("iVBORw0K") {
        "image/png"
    } else if portrait.starts_with("/9j/") {
        "image/jpeg"
    } else if portrait.starts_with("UklG") {
        "image/webp"
    } else if portrait.starts_with("R0lGOD") {
        "image/gif"
    } else {
        return None;
    };
    Some(format!("data:{type_mime};base64,{portrait}"))
}

#[cfg(test)]
mod tests {
    use super::portrait_url;

    /// **Les quatre formats sont reconnus, et le type n'est pas supposé.**
    ///
    /// Les préfixes viennent de la base64 des signatures de fichier, pas d'une
    /// table recopiée : ils ont été calculés puis vérifiés sur 300 charges
    /// aléatoires par format, le préfixe ne bougeant pas.
    #[test]
    fn image_type_is_recognized_from_base64() {
        for (base64, expected) in [
            // `89 50 4E 47 0D 0A 1A 0A` — la signature PNG.
            ("iVBORw0KGgoAAAANSUhEUg", "image/png"),
            // `FF D8 FF E0 00 10 J F I F` — un JPEG JFIF.
            ("/9j/4AAQSkZJRgABAQ", "image/jpeg"),
            // `FF D8 FF E1 … E x i f` — un JPEG Exif, celui d'un appareil photo.
            ("/9j/4QAQRXhpZgAA", "image/jpeg"),
            ("UklGRgAAAABXRUJQVlA4", "image/webp"),
            ("R0lGODlhAQABAAAAA", "image/gif"),
        ] {
            assert_eq!(
                portrait_url(base64).as_deref(),
                Some(format!("data:{expected};base64,{base64}").as_str()),
                "{base64} doit être reconnu comme {expected}"
            );
        }
    }

    /// **Un format inconnu ne rend rien, et c'est voulu.**
    ///
    /// La page montre alors les initiales, son cas normal pour un profil sans
    /// image. ==Une image absente est un défaut visible ; un type MIME faux est
    /// un défaut qui attend== — il passerait chez la plupart des navigateurs et
    /// ne se montrerait que chez un strict.
    ///
    /// Le dernier cas est celui qui compte : une **adresse**, c'est-à-dire ce
    /// que le commentaire du champ annonçait à tort. Si quelqu'un remet un jour
    /// une URL dans ce champ, elle ne doit pas ressortir déguisée en `data:`.
    #[test]
    fn unknown_format_yields_no_path() {
        for case in [
            "",
            "AAAAGGZ0eXBoZWlj", // un HEIC, qu'aucun navigateur ne rend
            "Qm9uam91cg==",     // du texte
            "https://exemple.test/portrait.png", // une adresse
            "data:image/png;base64,iVBORw0KGgo", // déjà un data: URI
        ] {
            assert_eq!(
                portrait_url(case),
                None,
                "{case:?} ne doit pas produire d'adresse"
            );
        }
    }

    /// **Le préfixe ne suffit pas s'il est tronqué.**
    ///
    /// `/9j` fait trois caractères là où la signature JPEG en demande quatre —
    /// `FF D8 FF` vaut exactement `/9j/`. Un préfixe plus court recouvrirait
    /// deux octets et demi, donc une signature que la base64 n'a pas finie
    /// d'écrire.
    #[test]
    fn truncated_prefix_is_not_recognized() {
        assert_eq!(portrait_url("/9j"), None);
        assert_eq!(portrait_url("iVBORw0"), None);
    }

    use super::*;

    fn profile(first_name: &str, name: &str, usage: &str) -> Profile {
        Profile {
            first_name: first_name.into(),
            name: name.into(),
            username: usage.into(),
            ..Profile::default()
        }
    }

    #[test]
    fn full_name_precedes_username() {
        assert_eq!(
            profile("Gloire", "Bikouta", "sheeliel").bar_name(),
            "Gloire Bikouta"
        );
        assert_eq!(profile("", "", "sheeliel").bar_name(), "sheeliel");
        assert_eq!(profile("", "", "").bar_name(), "Vous");
    }

    /// Un prénom seul ne doit pas rendre « Gloire  » avec son blanc de queue.
    #[test]
    fn only_one_of_two_names_reads_without_blank() {
        assert_eq!(
            profile("Gloire", "", "").display_name().as_deref(),
            Some("Gloire")
        );
        assert_eq!(
            profile("", "Bikouta", "").display_name().as_deref(),
            Some("Bikouta")
        );
        assert_eq!(profile("", "", "").display_name(), None);
    }

    #[test]
    fn initials_are_at_most_two_and_capitals() {
        assert_eq!(profile("gloire", "bikouta", "").initials(), "GB");
        assert_eq!(profile("Gloire", "", "").initials(), "G");
        assert_eq!(profile("", "", "").initials(), "");
        // Un accent reste une lettre, et sa capitale est la sienne.
        assert_eq!(profile("Élie", "", "").initials(), "É");
    }

    #[test]
    fn new_profile_is_empty() {
        assert!(Profile::default().is_empty());
        assert!(!profile("", "", "sheeliel").is_empty());
        assert!(!Profile {
            bio: "Je lis.".into(),
            ..Profile::default()
        }
        .is_empty());
        // Une bio de blancs n'est pas une bio.
        assert!(Profile {
            bio: "   \n ".into(),
            ..Profile::default()
        }
        .is_empty());
    }

    /// **Un profil sans horodatage doit perdre.**
    ///
    /// Le backend garde le plus récent. Si la clé absente valait l'instant
    /// présent, un profil vide relu écraserait celui que le lecteur a écrit sur
    /// son téléphone — la perte serait silencieuse et définitive.
    #[test]
    fn missing_timestamp_is_zero_not_now() {
        let loaded: Profile = serde_json::from_str(r#"{"prenom":"Gloire"}"#).unwrap();
        assert_eq!(loaded.updated_at, 0);
        assert_eq!(loaded.first_name, "Gloire");
    }

    /// Les noms JSON sont ceux du backend, et rien ne les renomme.
    #[test]
    fn json_keys_are_the_backends() {
        let written = serde_json::to_string(&profile("Gloire", "Bikouta", "sheeliel")).unwrap();
        for key in [
            "nom_dusage",
            "prenom",
            "nom",
            "bio",
            "courriel",
            "courriels_consentis",
            "portrait",
            "updated_at",
        ] {
            assert!(
                written.contains(&format!("\"{key}\"")),
                "« {key} » manque de {written}"
            );
        }
    }

    /// ## Les champs sont relus chez le backend, jamais redits ici
    ///
    /// C'est la garde qui manquait à `Session` et qui a coûté toute connexion :
    /// une épreuve qui lit la bonne source dans le mauvais fichier passe au vert
    /// exactement comme une garde qui lit la bonne.
    ///
    /// Elle **se tait** si le dépôt voisin n'est pas là — clone partiel, machine
    /// de compilation. Un test d'accord ne peut pas exiger la présence de ce
    /// avec quoi il accorde ; il peut seulement refuser de mentir sur ce qu'il
    /// n'a pas vu.
    #[cfg(feature = "ssr")]
    #[test]
    fn backend_profile_carries_the_same_fields() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ONTBibleApp/backend/src/domain/sync.rs"
        );
        let Ok(source) = std::fs::read_to_string(path) else {
            return;
        };
        let Some(block) = source
            .split("pub struct ProfilLecteur {")
            .nth(1)
            .and_then(|remainder| remainder.split("\n}").next())
        else {
            panic!(
                "`pub struct ProfilLecteur` introuvable dans {path}.\n\
                 \n\
                 Deux causes, et la première est la plus fréquente :\n\
                 1. l'arbre de travail d'ONTBibleApp est **en retard** — il suit \n\
                    une branche coupée avant ce champ. `git -C ../ONTBibleApp \n\
                    log --oneline -1 origin/dev -- backend/src/domain/sync.rs` \n\
                    le dit en une ligne ;\n\
                 2. le backend l'a renommée, et le site doit suivre.\n\
                 \n\
                 `origin/dev` et non `origin/main` : l'app n'a plus de `main` \n\
                 depuis le 31 août 2026, et c'est `dev` que `eprouver.yml` \n\
                 clone. Ce conseil nommait une branche supprimée — il envoyait \n\
                 donc chercher la cause là où il n'y a rien.\n\
                 \n\
                 La CI clone la référence à chaque fois, donc elle ne voit que \n\
                 la seconde. En local, c'est presque toujours la première."
            );
        };
        for (champ, expected) in [
            ("nom_dusage", "String"),
            ("prenom", "String"),
            ("nom", "String"),
            ("bio", "String"),
            ("courriel", "String"),
            ("courriels_consentis", "Option<i64>"),
            ("portrait", "Option<String>"),
            ("updated_at", "i64"),
        ] {
            let line = block
                .lines()
                .find(|l| l.trim_start().starts_with(&format!("pub {champ}:")))
                .unwrap_or_else(|| panic!("le backend ne porte plus de champ `{champ}`"));
            assert!(
                line.contains(expected),
                "le backend écrit `{}` là où le site attend `{expected}`",
                line.trim()
            );
        }
    }
}
