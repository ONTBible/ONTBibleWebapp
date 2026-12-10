//! Le corpus — sa structure, telle que la liseuse doit la montrer.
//!
//! Ces types sont le **portage** de ce que produit le pipeline. Ils lui sont
//! délibérément fidèles : ce qui s'imbrique dans le `.md` s'imbrique ici, et
//! une structure inventée pour le site aurait fini par diverger de la sienne.
//!
//! Mais fidèle n'est pas identique. Le pipeline sort du JSON à champs
//! optionnels, où « pas de sous-titre » et « sous-titre vide » se ressemblent.
//! Ici, un `Option` dit lequel des deux, et un `enum` interdit un type de bloc
//! qui n'existe pas. C'est l'analyse qui porte le doute, une fois, à la
//! frontière — pas chaque composant d'affichage.
//!
//! Ces types portent `Serialize` : ce sont eux qui voyagent du serveur au
//! navigateur, sans transport intermédiaire. La raison est écrite dans
//! [`crate::domaine::texte`] — c'est le même arbitrage.
//!
//! Aucune dépendance de données : ce module compile aussi bien pour le
//! navigateur que pour le serveur.

use serde::{Deserialize, Serialize};

use crate::domaine::texte::{Noeud, Verset};

/// L'état d'un chapitre dans le vault.
///
/// Le pipeline n'en connaît que deux — `locked` et `brouillon` — et le vault
/// en compte aujourd'hui 33 contre 6.
///
/// Le site montre **les deux**. Un brouillon caché donnerait un corpus plus
/// petit qu'il n'est, et le lecteur qui suit un lien vers un chapitre en cours
/// tomberait sur un 404 sans comprendre pourquoi. Il porte donc une mention :
/// le texte est là, et il est annoncé pour ce qu'il est.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Statut {
    /// `locked` — la traduction est arrêtée.
    Acheve,
    /// `brouillon` — elle peut encore bouger. Une mention l'accompagne.
    Brouillon,
}

impl Statut {
    /// Vrai si le chapitre doit porter une mention de brouillon.
    pub fn est_provisoire(self) -> bool {
        matches!(self, Statut::Brouillon)
    }
}

/// Un bloc de chapitre — le niveau au-dessus du verset.
///
/// Cinq formes, et c'est tout ce que le pipeline produit : versets, titres
/// intercalaires, listes, paragraphes de commentaire, filets de séparation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bloc {
    /// Une suite de versets. C'est la forme dominante — 613 blocs sur 806.
    Versets(Vec<Verset>),
    /// Un titre intercalaire. `niveau` vient du nombre de `#` du Markdown.
    Titre { niveau: u8, noeuds: Vec<Noeud> },
    /// Une liste. Chaque entrée est une suite de nœuds, donc un intraduisible
    /// dans une puce reste un intraduisible.
    Liste {
        ordonnee: bool,
        items: Vec<Vec<Noeud>>,
    },
    /// Un paragraphe de prose — une note, une remarque de traduction.
    Paragraphe(Vec<Noeud>),
    /// Une citation détachée — une question posée, une source rapportée.
    Citation(Vec<Noeud>),
    /// Un tableau. Chaque cellule est une suite de nœuds, donc un
    /// intraduisible reste cliquable dans une colonne.
    Tableau {
        entetes: Vec<Vec<Noeud>>,
        lignes: Vec<Vec<Vec<Noeud>>>,
    },
    /// Un filet de séparation.
    Filet,
}

/// La feuille qui explique **comment se prononce ce qui est écrit**.
///
/// ## Pourquoi elle existe
///
/// Le corpus écrit `chokhmah`, `malʾakh`, `Chanokh` — et rien dans la graphie
/// n'avertit le lecteur quand il se trompe. L'auteur lui-même prononçait
/// *Chanokh* « cha-no-q » : les deux consonnes fausses, aucun signe pour le
/// lui dire. Une translittération sans diacritiques est faite pour **remonter
/// à la lettre**, jamais pour guider la bouche.
///
/// ## Elle ne se compose pas ici
///
/// Son titre et ses blocs viennent de `lexique/prononciation.md`, par le
/// pipeline. Le site les affiche et s'arrête là — c'est la règle que l'app
/// s'est donnée, mot pour mot : *« écrire ici une explication de la
/// prononciation en ferait une seconde source, qui divergerait du vault à la
/// première correction »*.
///
/// Et elle arrive en **blocs**, pas en markdown : le rendu pose alors l'or des
/// intraduisibles et la terre brûlée des noms propres sans une ligne de code
/// de plus, avec leurs liens vers les fiches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prononciation {
    pub titre: String,
    pub blocs: Vec<Bloc>,
}

/// Le sous-titre d'un chapitre : ce que la tradition en dit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SousTitre {
    /// Le nom français du livre — « Genèse ».
    pub francais: String,
    /// Son nom hébreu — « בְּרֵאשִׁית ».
    pub hebreu: String,
    /// Le renvoi classique — « 1:1 — 2:3 ».
    ///
    /// Il compte : les unités de l'ONT ne coïncident pas avec les chapitres
    /// reçus, et sans ce renvoi personne ne saurait où il se trouve.
    ///
    /// Absent sur une **introduction**, qui ne recouvre aucun verset. D'où
    /// l'`Option` : une chaîne vide se serait affichée comme un tiret orphelin.
    pub reference: Option<String>,
}

/// Un chapitre — l'unité de lecture, et l'unité de partage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapitre {
    /// Son identifiant — « bereshit-1 ». C'est lui qui est dans l'adresse.
    pub id: String,
    /// L'identifiant du livre auquel il appartient.
    pub livre: String,
    /// Son rang dans le livre.
    pub numero: u32,
    /// Son titre — « Bereshit 1 ».
    pub titre: String,
    pub sous_titre: Option<SousTitre>,
    pub statut: Statut,
    pub blocs: Vec<Bloc>,
    /// Les notes de bas de chapitre, si le vault en porte.
    pub notes: Vec<Bloc>,
    pub nombre_de_versets: u32,
}

impl Chapitre {
    /// Un verset par son numéro.
    ///
    /// Il faut traverser les blocs : le pipeline découpe un chapitre en
    /// plusieurs blocs de versets séparés par des titres intercalaires, donc la
    /// position d'un verset dans le chapitre n'est pas son numéro.
    pub fn verset(&self, numero: u32) -> Option<&Verset> {
        self.blocs.iter().find_map(|bloc| match bloc {
            Bloc::Versets(versets) => versets.iter().find(|v| v.numero == numero),
            _ => None,
        })
    }

    /// Tous les versets du chapitre, dans l'ordre, blocs confondus.
    pub fn versets(&self) -> impl Iterator<Item = &Verset> {
        self.blocs.iter().flat_map(|bloc| match bloc {
            Bloc::Versets(versets) => versets.as_slice(),
            _ => &[],
        })
    }
}

/// Un livre, avec ses chapitres.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Livre {
    pub id: String,
    /// Le titre translittéré — « Bereshit ».
    pub titre: String,
    /// Le nom reçu en français — « Genèse ».
    pub francais: String,
    pub hebreu: String,
    /// L'introduction, quand le livre en a une. Deux en portent aujourd'hui.
    pub intro: Option<Chapitre>,
    pub chapitres: Vec<Chapitre>,
}

impl Livre {
    /// Un chapitre par son identifiant — l'introduction comprise.
    ///
    /// L'introduction est rangée à part dans le pipeline mais elle est servie
    /// par la même adresse : pour un lecteur, c'est une unité comme une autre.
    pub fn chapitre(&self, id: &str) -> Option<&Chapitre> {
        self.chapitres
            .iter()
            .chain(self.intro.iter())
            .find(|c| c.id == id)
    }

    /// Le nombre de versets du livre.
    pub fn nombre_de_versets(&self) -> u32 {
        self.chapitres.iter().map(|c| c.nombre_de_versets).sum()
    }
}

/// L'entrée d'un livre au sommaire — sans son texte.
///
/// Le sommaire cite les 70 livres ; trois seulement sont écrits. Charger leur
/// contenu pour dresser une liste coûterait le corpus entier à chaque visite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntreeDeLivre {
    pub id: String,
    pub titre: String,
    pub francais: String,
    pub hebreu: String,
    /// Faux tant que le livre n'a pas une ligne. Il reste au sommaire :
    /// l'ampleur du chantier fait partie de ce que le site dit.
    pub ecrit: bool,
    /// Le nombre d'unités déjà traduites.
    pub unites: u32,
    /// Sa place dans le canon — le « 1 » de Bereshit. L'app l'affiche devant
    /// le titre d'un livre déplié (`BookRow`), et le pipeline le donne : on le
    /// gardait, on le jetait.
    pub rang: u32,
    /// Le nombre de versets déjà traduits, toutes unités confondues — le
    /// « 495 v. » de l'app.
    pub versets: u32,
    /// Le conteneur auquel il appartient, s'il y en a un.
    pub conteneur: Option<String>,
    /// Ce que le nom ONT veut dire — absent quand il n'a rien à dire de plus
    /// que son pont. *Marqus* est un nom d'homme.
    pub glose: Option<String>,
}

/// Un conteneur de livres — les *Eduyot*, les *Trei Asar*, les deux *Igerot*.
///
/// Il existait déjà dans les données, sous forme d'un identifiant porté par
/// chaque livre, et **aucune interface ne l'affichait**. Les vingt-et-une
/// *Igerot* se lisaient comme une liste plate, alors que leur ordre encode un
/// argument.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conteneur {
    pub id: String,
    pub titre: String,
    pub francais: String,
    /// Ce que le nom dit, quand ça n'est pas déjà le français.
    pub glose: Option<String>,
    /// La ligne de sens qui **précède** ce conteneur, quand la coupure est une
    /// rupture et non un rangement.
    ///
    /// Le *Ḥurban* est le seul à en porter une. Une césure marquée partout ne
    /// marquerait plus rien.
    pub rupture: Option<String>,
}

/// Une section du sommaire — Torah, Nevi'im, Ketouvim, Nistarot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub id: String,
    pub titre: String,
    /// Le pont — « la Loi », « Écrits apocalyptiques ».
    pub francais: String,
    /// Ce que le nom dit — « la Fondation », « les Réalités voilées ».
    /// Absent quand il redirait le pont.
    pub glose: Option<String>,
    /// Dans l'ordre où leurs livres paraissent. Vide pour la plupart.
    pub conteneurs: Vec<Conteneur>,
    pub livres: Vec<EntreeDeLivre>,
}

/// L'un des deux ensembles — Kenesset, Berit Hadashah.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ensemble {
    pub id: String,
    pub titre: String,
    pub francais: String,
    pub glose: Option<String>,
    pub sections: Vec<Section>,
}

impl Ensemble {
    /// Les livres qui ont du texte, toutes sections confondues.
    pub fn livres_ecrits(&self) -> impl Iterator<Item = &EntreeDeLivre> {
        self.sections
            .iter()
            .flat_map(|s| s.livres.iter())
            .filter(|l| l.ecrit)
    }
}

/// Une fiche de lexique.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entree {
    /// Combien de fois le corpus emploie ce terme.
    ///
    /// **Il vient du glossaire, pas des occurrences.** Le pipeline le compte
    /// et l'écrit dans `glossary.json`, analysé au démarrage ; le fichier des
    /// occurrences fait 472 Ko et n'est lu qu'à la première fiche. Afficher ce
    /// nombre dans l'index ne coûte donc rien.
    ///
    /// ==Un compte qu'on a déjà ne se recalcule pas à partir de ce qu'il
    /// résume.==
    ///
    /// Zéro pour un Shem : le pipeline ne compte pas les noms propres, et
    /// l'app n'affiche rien quand le compte est nul.
    pub occurrences: u32,
    pub lemme: String,
    pub titre: String,
    pub hebreu: String,
    /// Comment le terme est rendu, et où — « l'Être façonné du sol
    /// (Bereshit 1-7) ».
    pub rendu: String,
    /// Les formes attestées, quand elles diffèrent du lemme.
    pub formes: Vec<String>,
    /// Vrai quand le corpus **marque** ce mot — `**mot**`, rendu en or.
    ///
    /// C'est le `tagged` du pipeline, et il sépare les deux espèces que le
    /// lexique réunit : cent cinq mots laissés debout dans le texte, et
    /// cinquante-cinq **traduits dans le corps** mais dont le rendu est fixé
    /// une fois pour toutes.
    ///
    /// Le site le jetait. Il n'en avait pas l'usage tant que son lexique était
    /// une liste ; il en a un depuis qu'il offre les segments de l'app —
    /// « Intraduisibles », « Vocabulaire fixé », « Tout », « Shemot ».
    ///
    /// **Faux sur un Shem**, qui n'est ni l'un ni l'autre : un nom propre n'est
    /// pas un mot qu'on a renoncé à traduire, c'est un mot qui n'en demande
    /// pas.
    pub marque: bool,
    /// Vrai quand la fiche nomme un **Shem** — un porteur — et non un
    /// intraduisible.
    ///
    /// Les deux vivent dans le même lexique et à la même adresse : c'est ce que
    /// le corpus suppose, `Noeud::Shem` et `Noeud::Intraduisible` pointant la
    /// même route. Mais ils ne se disent pas pareil, et le titre le dit.
    ///
    /// **Un champ plutôt qu'une déduction.** On pourrait deviner — un Shem n'a
    /// ni rendu, ni formes, ni hébreu à citer. Mais le §8 bis note que ces
    /// champs sont nuls sur plusieurs fiches du glossaire lui-même : la
    /// déduction se tromperait sur celles-là, et se tromperait en silence.
    #[serde(default)]
    pub est_un_nom: bool,
    pub definition: Vec<Bloc>,
}

/// Un endroit du corpus où le terme paraît.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Occurrence {
    pub livre: String,
    pub chapitre: String,
    /// Le verset, quand le terme y tombe.
    ///
    /// `None` pour les 319 occurrences qui vivent dans un titre intercalaire ou
    /// une note de chapitre : elles sont réelles, mais elles ne pointent aucun
    /// numéro. Le lien mène alors au chapitre.
    pub verset: Option<u32>,
    /// La forme employée là — elle peut différer du lemme.
    pub forme: String,
    /// Le contexte, tel que le pipeline le coupe.
    pub extrait: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verset(numero: u32) -> Verset {
        Verset {
            numero,
            noeuds: vec![Noeud::Texte(format!("verset {numero}"))],
        }
    }

    fn chapitre() -> Chapitre {
        Chapitre {
            id: "bereshit-1".into(),
            livre: "bereshit".into(),
            numero: 1,
            titre: "Bereshit 1".into(),
            sous_titre: None,
            statut: Statut::Brouillon,
            // Deux blocs de versets séparés par un titre : c'est la forme
            // réelle d'un chapitre du vault, et celle qui piège une recherche
            // naïve par indice.
            blocs: vec![
                Bloc::Versets(vec![verset(1), verset(2)]),
                Bloc::Titre {
                    niveau: 2,
                    noeuds: vec![Noeud::Texte("L'état sans ordre".into())],
                },
                Bloc::Versets(vec![verset(3)]),
            ],
            notes: vec![],
            nombre_de_versets: 3,
        }
    }

    #[test]
    fn un_verset_se_trouve_par_dela_les_blocs() {
        // Le troisième verset vit dans le second bloc. Le chercher à l'indice 2
        // du premier échouerait.
        assert_eq!(chapitre().verset(3), Some(&verset(3)));
        assert_eq!(chapitre().verset(9), None);
    }

    #[test]
    fn les_versets_sortent_dans_l_ordre_du_chapitre() {
        let c = chapitre();
        let numeros: Vec<u32> = c.versets().map(|v| v.numero).collect();
        assert_eq!(numeros, [1, 2, 3]);
    }

    #[test]
    fn l_introduction_est_un_chapitre_comme_un_autre() {
        let mut intro = chapitre();
        intro.id = "bereshit-intro".into();
        let livre = Livre {
            id: "bereshit".into(),
            titre: "Bereshit".into(),
            francais: "Genèse".into(),
            hebreu: "בְּרֵאשִׁית".into(),
            intro: Some(intro),
            chapitres: vec![chapitre()],
        };
        // Rangée à part par le pipeline, elle se trouve par la même adresse.
        assert!(livre.chapitre("bereshit-intro").is_some());
        assert!(livre.chapitre("bereshit-1").is_some());
    }
}

/// Les deux demi-anneaux que la translittération emploie — l'alef et le ayin.
///
/// `ʾ` est U+02BE, `ʿ` est U+02BF. **Ce sont des consonnes, pas des ornements.**
const DEMI_ANNEAUX: [char; 2] = ['\u{02BE}', '\u{02BF}'];

/// La forme qu'un lemme avait avant que les demi-anneaux ne comptent.
///
/// Une fonction pure, pour qu'elle s'éprouve sans glossaire.
pub fn depouiller(lemme: &str) -> String {
    lemme
        .chars()
        .filter(|c| !DEMI_ANNEAUX.contains(c))
        .collect()
}

/// Les redirections du lexique — **déduites, jamais écrites**.
///
/// ## Ce qu'elles réparent
///
/// Le 13 septembre 2026, le pipeline a cessé de jeter `ʾ` et `ʿ` en fabriquant
/// les clés du glossaire : ce sont des consonnes, et `malʾakh` l'envoyé tombait
/// sur la même clé que `malakh` régner — de sorte que la fiche du verbe, 347
/// emplois, ne pouvait pas être écrite.
///
/// Quarante-quatre clés changent donc. Les anciennes sont dans `sitemap.xml`,
/// donc déclarées aux moteurs ; sans redirection elles rendent 404. L'auteur a
/// tranché pour du **301**.
///
/// ## Pourquoi aucune table n'est écrite
///
/// L'ancienne clé est exactement la nouvelle **privée de ses demi-anneaux**. La
/// table se déduit donc, et trois choses en découlent :
///
/// - **zéro ligne à la main** — quarante-quatre lignes recopiées seraient
///   quarante-quatre occasions de se tromper ;
/// - **elle ne se périme pas** : la prochaine fiche à demi-anneau est couverte
///   sans que personne n'y pense ;
/// - **et elle ne fait rien avant l'heure.** Tant que le glossaire ne porte
///   aucun demi-anneau, elle est vide. Une table écrite à la main aujourd'hui
///   casserait quarante-quatre adresses qui fonctionnent.
///
/// ## La règle qui évite de se retourner contre son but
///
/// **Une redirection ne capte jamais un chemin qui est lui-même un lemme
/// vivant.** La fiche existante gagne, toujours.
///
/// Sans cette exclusion, `malʾakh` engendrerait une redirection depuis `malakh`
/// — qui est le lemme du verbe, avec sa propre fiche. L'adresse naturelle du
/// verbe deviendrait une redirection permanente vers l'envoyé, et un `301` se
/// met en cache sans expiration : le lecteur qui l'a suivie une fois ne
/// retrouverait plus jamais le verbe. On aurait reprise d'une main ce que le
/// changement de clé venait de rendre possible.
pub fn redirections_du_lexique(lemmes: &[String]) -> Vec<(String, String)> {
    let vivants: std::collections::HashSet<&str> = lemmes.iter().map(String::as_str).collect();
    let mut table: Vec<(String, String)> = lemmes
        .iter()
        .filter(|l| l.chars().any(|c| DEMI_ANNEAUX.contains(&c)))
        .filter_map(|l| {
            let ancien = depouiller(l);
            // L'exclusion, et c'est tout le sujet.
            (!vivants.contains(ancien.as_str())).then(|| (ancien, l.clone()))
        })
        .collect();
    table.sort();
    table.dedup_by(|a, b| a.0 == b.0);
    table
}

#[cfg(test)]
mod redirections {
    use super::*;

    fn table(lemmes: &[&str]) -> Vec<(String, String)> {
        let v: Vec<String> = lemmes.iter().map(|s| s.to_string()).collect();
        redirections_du_lexique(&v)
    }

    #[test]
    fn un_glossaire_sans_demi_anneau_ne_redirige_rien() {
        assert!(table(&["adam", "bara", "malakh"]).is_empty());
    }

    #[test]
    fn le_demi_anneau_engendre_sa_forme_depouillee() {
        assert_eq!(
            table(&["ʾadam", "baraʾ", "raqiaʿ"]),
            vec![
                ("adam".into(), "ʾadam".into()),
                ("bara".into(), "baraʾ".into()),
                ("raqia".into(), "raqiaʿ".into()),
            ]
        );
    }

    /// Le cas qui a motivé l'exclusion, et le seul des quarante-quatre.
    #[test]
    fn un_lemme_vivant_n_est_jamais_capte() {
        let t = table(&["malakh", "malʾakh"]);
        assert!(
            t.is_empty(),
            "`malakh` est un lemme vivant — le rediriger vers `malʾakh` rendrait \
             la fiche du verbe injoignable, et un 301 ne se reprend pas : {t:?}"
        );
    }

    /// Le seul des quarante-quatre où le tiret pouvait piéger — la session de
    /// l'app y a trouvé un défaut dans son premier jet, qui rendait
    /// `basarʾechad`.
    #[test]
    fn le_tiret_survit_au_depouillement() {
        assert_eq!(
            table(&["basar-ʾechad"]),
            vec![("basar-echad".into(), "basar-ʾechad".into())]
        );
    }

    #[test]
    fn deux_lemmes_de_meme_forme_depouillee_ne_rendent_qu_une_entree() {
        // `ʿani` pauvre et `ʾani` moi dépouillent tous deux en `ani` : l'ancienne
        // adresse était ambiguë, et aucune redirection ne peut la désambiguïser.
        // On en garde une seule, la première par ordre, plutôt que d'en écrire
        // deux dont la seconde ne servirait jamais.
        let t = table(&["ʿani", "ʾani"]);
        assert_eq!(t.len(), 1, "{t:?}");
        assert_eq!(t[0].0, "ani");
    }
}
