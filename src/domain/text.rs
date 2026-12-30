//! Les trois niveaux du texte ONT.
//!
//! C'est la raison d'être de tout le pipeline, et donc le cœur de ce que le
//! site doit rendre. Un affichage qui les confond détruit ce que la traduction
//! a construit.
//!
//! | dans le `.md` | niveau | rendu |
//! |---|---|---|
//! | texte nu | 1 — le corps | encre |
//! | `**mot**` | intraduisible | or, et **cliquable** vers sa fiche |
//! | `==mot==` | accentuation | bordeaux clair, et **inerte** |
//! | `*[glose]*` | 2 | plus petit, encre atténuée |
//! | `(*translit* / hébreu)` | 3 | italique + Ezra SIL |
//!
//! La distinction entre l'or et le bordeaux n'est pas décorative : **l'or
//! promet une fiche et la tient**, le bordeaux marque sans rien promettre. Les
//! confondre ferait mentir l'un des deux.
//!
//! ## Pourquoi ces types portent `Serialize`
//!
//! `api.rs` pose une règle : ce qui voyage sur le fil est un **transport**, pas
//! un type du domaine — et la conversion protège le domaine des exigences du
//! fil. Elle vaut, et elle est tenue pour le verset du jour, qui est plat.
//!
//! Elle est **écartée ici**, et c'est un arbitrage, pas un oubli. Recopier cet
//! arbre en transport ferait deux énumérations récursives à tenir d'accord, et
//! surtout **trois** endroits à modifier au prochain type de nœud que le
//! pipeline inventera : le domaine, le transport, et la conversion. Le coût est
//! certain, le bénéfice nul — un `Node` n'a pas d'invariant que la
//! sérialisation pourrait violer, c'est une forme, pas une règle.
//!
//! Et `derive` ne fait entrer aucun type étranger dans la couche : la règle du
//! domaine — ne dépendre que de soi et de la bibliothèque standard — reste
//! vraie de ses **types**, qui sont ce qu'elle protège.

use serde::{Deserialize, Serialize};

/// Ce qu'une translittération de niveau 3 ouvre.
///
/// **Deux destinations qui ne se confondent pas.** Le site les mène toutes deux
/// vers `/fr/lexique/{lemme}` — l'adresse est la même —, mais la couleur les
/// sépare : l'accent pour un intraduisible, la teinte des Shemot pour un nom
/// propre. C'est déjà la règle du corps du texte, et le niveau 3 la reprend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LevelThreeTarget {
    /// Une entrée du glossaire.
    #[serde(rename = "Terme")]
    Term(String),
    /// Une fiche de Shem.
    Shem(String),
}

/// Ce qu'une référence biblique désigne, quand le corpus porte le passage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceTarget {
    /// Le livre qui porte l'unité — `bereshit`.
    #[serde(rename = "livre")]
    pub book: String,
    /// L'unité à ouvrir — `bereshit-7`.
    #[serde(rename = "unite")]
    pub unit: String,
    /// Le verset à désigner en arrivant, dans la numérotation de l'unité.
    ///
    /// Nul quand la référence vise un chapitre entier, et nul aussi quand le
    /// pipeline n'a pas pu confirmer son calcul. **Mieux vaut ouvrir la bonne
    /// unité sans rien désigner que d'en désigner un faux** — c'est sa règle,
    /// et le site n'a pas à la rejouer.
    #[serde(rename = "verset")]
    pub verse: Option<u32>,
}

/// L'étendue que la référence nomme — ce que le lecteur lit dans le libellé.
///
/// Conservée jusqu'ici alors que la navigation n'emploie que `target`, pour une
/// raison de garde : le `match` qui la traduit est **exhaustif**, donc une
/// quatrième étendue ajoutée au pipeline casserait la compilation du site au
/// lieu de s'y perdre. C'est la règle déjà appliquée à `LevelThreeTarget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReferenceScope {
    /// `Genèse 3` — l'unité entière.
    #[serde(rename = "Chapitre")]
    Chapter,
    /// `Genèse 3:24` — un verset.
    #[serde(rename = "Verset")]
    Verse { n: u32 },
    /// `Genèse 1:11-12` — une plage. La navigation vise son ouverture.
    #[serde(rename = "Plage")]
    Range { first: u32, last: u32 },
}

/// Un fragment de texte ONT.
///
/// L'arbre est volontairement fidèle à ce que produit le pipeline : ce qui
/// s'imbrique dans le `.md` s'imbrique ici. Aplatir ferait perdre les gloses
/// qui contiennent elles-mêmes un intraduisible — et il y en a.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Node {
    /// Niveau 1 — ce que l'hébreu dit directement.
    #[serde(rename = "Texte")]
    Text(String),
    /// Un intraduisible. `lemma` désigne sa fiche de lexique.
    #[serde(rename = "Intraduisible")]
    Untranslatable { word: String, lemma: String },
    /// Un **Shem** — un nom propre hébreu qui porte une fiche.
    ///
    /// Distinct de [`Node::Emphasis`], qui marque un nom propre sans rien
    /// promettre. Le Shem promet une fiche et la tient, comme l'intraduisible :
    /// ce sont les deux marques du corpus sur lesquelles on peut cliquer.
    ///
    /// Il porte un `word` et non des enfants, pour la même raison que
    /// l'intraduisible : c'est un nom, pas un conteneur.
    Shem { word: String, lemma: String },
    /// Une accentuation — marquée, mais sans fiche.
    ///
    /// Il porte des enfants et non une chaîne, parce que le pipeline en met :
    /// un `==…==` peut contenir un intraduisible. L'aplatir ici perdrait le
    /// lien vers la fiche, en silence.
    #[serde(rename = "Accentuation")]
    Emphasis(Vec<Node>),
    /// Niveau 2 — ce que le champ sémantique hébreu porte implicitement.
    #[serde(rename = "Glose")]
    Gloss(Vec<Node>),
    /// Niveau 3 — la translittération et l'hébreu, toujours les deux.
    #[serde(rename = "Hebreu")]
    Hebrew {
        transliteration: String,
        hebrew: String,
        /// La fiche que la translittération ouvre, **quand elle en ouvre une**.
        ///
        /// Le lecteur est sur le mot hébreu : c'est le moment où il veut sa
        /// fiche, et l'appareil s'arrêtait au corps du texte.
        ///
        /// **`None` est le cas ordinaire**, et il est honnête. Le pipeline ne
        /// résout que l'exact — un lemme, une forme déclarée au §2.5, un Shem
        /// publié — et laisse inerte le reste : une règle morphologique qui se
        /// trompe ne rend pas le mot inerte, elle le rend cliquable **vers la
        /// mauvaise fiche**, ce que le lecteur ne peut pas voir.
        target: Option<LevelThreeTarget>,
        /// Ce que la parenthèse porte après l'hébreu, séparateur compris : un
        /// renvoi, la forme grecque, une seconde forme (ONTBibleApp#1129). Vide
        /// le plus souvent.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        trailing: Vec<Node>,
    },
    /// Un renvoi d'une **chuqqah** vers une autre — `((target|libellé))`.
    ///
    /// ## Il ne mène nulle part, et c'est délibéré
    ///
    /// Le site n'a pas de section chuqqot : son espace d'adresses va de
    /// `/fr/webapp` à `/fr/lexique`, et rien entre les deux. Fabriquer un
    /// `<a href="/fr/chuqqot/…">` donnerait un lien vers un 404 — un mot
    /// coloré qui n'ouvre rien, exactement le défaut que le pipeline refuse
    /// partout ailleurs en laissant une translittération inerte plutôt que de
    /// la renvoyer vers une fiche absente.
    ///
    /// Le libellé garde donc sa teinte — le lecteur voit qu'il désigne autre
    /// chose — et ne se clique pas.
    ///
    /// **La condition pour le lever tient en une ligne** : le jour où le site
    /// publie les chuqqot, ce nœud devient un lien vers `target`. C'est le seul
    /// changement à faire, et il est ici.
    #[serde(rename = "Renvoi")]
    CrossReference { label: String, target: String },
    /// Une **référence biblique** — `*Genèse* 9:27` dans le corps d'un texte.
    ///
    /// Distincte de [`Node::CrossReference`], et la distinction n'est pas de forme mais
    /// de destination : un `CrossReference` vise une *chuqqah*, une `Reference` vise un
    /// *passage du corpus*. L'une attend que le site publie les chuqqot, l'autre
    /// peut aboutir dès aujourd'hui.
    ///
    /// `target` est nulle quand le livre cité **n'est pas traduit** — 208 des 915
    /// références. Le pipeline le dit explicitement plutôt que de laisser le
    /// client chercher un livre qu'il ne trouvera pas.
    ///
    /// **Les deux cas portent la même apparence**, décidé par l'auteur le
    /// 11 septembre 2026 : une référence qui n'aboutit pas reste une référence,
    /// et la farder autrement apprendrait au lecteur à ne plus les voir.
    Reference {
        label: String,
        /// Le livre tel que la référence le nomme — `Genèse`. Sert à dire
        /// *lequel* manque quand la cible est nulle : « Ésaïe n'est pas encore
        /// traduit » est une réponse, « ce lien ne mène nulle part » n'en est
        /// pas une.
        cited_book: String,
        scope: ReferenceScope,
        target: Option<ReferenceTarget>,
    },
    /// De l'hébreu **seul**, sans translittération.
    ///
    /// Il sert dans les fiches de lexique, où l'on cite parfois un fragment
    /// isolé — un suffixe, une racine — qui n'a pas de translittération propre.
    /// Un cas distinct de [`Node::Hebrew`] : composer un suffixe entre
    /// parenthèses avec une barre oblique et rien à sa gauche donnerait une
    /// forme absurde.
    #[serde(rename = "HebreuNu")]
    BareHebrew(String),
    /// Un lien vers l'extérieur — une source, un manuscrit en ligne.
    #[serde(rename = "Lien")]
    Link { href: String, children: Vec<Node> },
    /// Une emphase ordinaire, dans une glose.
    #[serde(rename = "Emphase")]
    Em(Vec<Node>),
    /// Un retour à la ligne **dans** un verset.
    ///
    /// Rare — quatre dans tout le vault — mais il porte du sens : c'est la
    /// coupe d'un parallélisme poétique. L'écraser en espace ferait d'un
    /// distique une phrase.
    #[serde(rename = "Saut")]
    Break,
}

/// Un verset, avec son numéro d'unité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verse {
    #[serde(rename = "numero")]
    pub number: u32,
    #[serde(rename = "noeuds")]
    pub nodes: Vec<Node>,
}

impl Verse {
    /// Le corps seul — ce qu'on cite hors de la liseuse.
    ///
    /// Ni gloses, ni translittérations. Sorti de son appareil critique, où il
    /// est consultable et attribué, le niveau 2 devient une affirmation sans
    /// recours pour qui ne connaît pas le projet.
    pub fn body(&self) -> String {
        crate::domain::reading::body(&self.nodes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verse() -> Verse {
        Verse {
            number: 1,
            nodes: vec![
                Node::Text("Quand ".into()),
                Node::Untranslatable {
                    word: "Elohim".into(),
                    lemma: "elohim".into(),
                },
                Node::Text(" ".into()),
                Node::Hebrew {
                    transliteration: "elohim".into(),
                    hebrew: "אֱלֹהִים".into(),
                    target: None,
                    trailing: Vec::new(),
                },
                Node::Text(" ".into()),
                Node::Gloss(vec![Node::Text("nom divin laissé intact".into())]),
                Node::Text(" commença à orchestrer".into()),
            ],
        }
    }

    #[test]
    fn body_discards_levels_2_and_3() {
        assert_eq!(verse().body(), "Quand Elohim commença à orchestrer");
    }

    /// Le cas réel : une glose posée entre un mot et sa virgule.
    #[test]
    fn body_closes_the_punctuation_the_gloss_left_open() {
        let verse = Verse {
            number: 2,
            nodes: vec![
                Node::Text("ni habitant ".into()),
                Node::Gloss(vec![Node::Text("tohu wa-bohu".into())]),
                Node::Text(", et la face des eaux.".into()),
            ],
        };
        assert_eq!(verse.body(), "ni habitant, et la face des eaux.");
    }

    /// Et le français garde l'espace qu'il exige devant les autres signes.
    #[test]
    fn body_keeps_space_before_colon_and_quotes() {
        let verse = Verse {
            number: 3,
            nodes: vec![Node::Text("Il dit : « que la lumière soit ! »".into())],
        };
        assert_eq!(verse.body(), "Il dit : « que la lumière soit ! »");
    }

    #[test]
    fn body_leaves_no_double_blanks() {
        // La disparition d'une glose laisse deux espaces autour d'elle. Sur
        // une carte de partage, ça se voit.
        assert!(!verse().body().contains("  "));
    }
}
