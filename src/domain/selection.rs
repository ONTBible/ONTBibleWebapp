//! La sélection de versets d'un lien partagé — le `?v=` des adresses.
//!
//! Un lien partagé depuis l'app ressemble à ceci :
//!
//! ```text
//! /fr/webapp/bereshit/bereshit-1?v=1-3
//! ```
//!
//! Le paramètre dit **ce que la personne a partagé** : elle n'a pas envoyé un
//! chapitre, elle a envoyé trois versets, et la page doit les montrer comme
//! tels. Sans lui, quelqu'un qui reçoit le lien arrive en haut d'un chapitre de
//! trente-quatre versets et doit deviner lequel on lui montrait.
//!
//! C'est du calcul, pas de l'affichage : il vit donc dans le domaine, et il est
//! éprouvé sans navigateur.

/// Les numéros de versets désignés par un paramètre `v`.
///
/// Trois formes, et elles se combinent — c'est ce que produit une sélection
/// dans l'app, où l'on peut cocher des versets qui ne se suivent pas :
///
/// | paramètre | désigne |
/// |---|---|
/// | `6` | le verset 6 |
/// | `1-3` | les versets 1, 2 et 3 |
/// | `1,4-6` | les versets 1, 4, 5 et 6 |
///
/// ## Ce qui est refusé, et pourquoi en silence
///
/// Un paramètre illisible rend une sélection **vide**, jamais une erreur. Ce
/// paramètre vient d'une adresse, donc de l'extérieur : il est recopié à la
/// main, tronqué par une messagerie, bricolé. Le chapitre, lui, existe. Répondre
/// par une page d'erreur parce qu'un fragment d'adresse est abîmé priverait le
/// lecteur d'un texte parfaitement disponible.
///
/// Les bornes inversées — `9-3` — sont lues à l'endroit : c'est une faute de
/// frappe évidente, et l'intention ne fait aucun doute.
///
/// L'étendue est **bornée**. `1-999999999` demanderait au serveur de construire
/// un milliard d'entiers pour un chapitre qui en compte trente-quatre : c'est
/// une manière de le mettre à genoux avec une seule adresse.
pub fn verses(param: &str) -> Vec<u32> {
    /// Aucun chapitre du corpus n'approche ce nombre — le plus long en compte
    /// 46. La borne n'existe que pour qu'une adresse ne puisse pas demander une
    /// allocation démesurée.
    const MAXIMUM: u32 = 1_000;

    let mut numbers: Vec<u32> = param
        .split(',')
        .filter_map(|fragment| {
            let fragment = fragment.trim();
            match fragment.split_once('-') {
                Some((start, end)) => {
                    let start: u32 = start.trim().parse().ok()?;
                    let end: u32 = end.trim().parse().ok()?;
                    let (start, end) = if start <= end {
                        (start, end)
                    } else {
                        (end, start)
                    };
                    Some((start..=end.min(start.saturating_add(MAXIMUM))).collect::<Vec<_>>())
                }
                None => fragment.parse().ok().map(|n| vec![n]),
            }
        })
        .flatten()
        .filter(|n| *n > 0)
        .collect();

    // Un même verset peut être désigné deux fois — « 1,1-3 ». La page en fait
    // un ensemble, pas une liste : le trier et le dédoublonner ici évite que
    // chaque appelant y pense.
    numbers.sort_unstable();
    numbers.dedup();
    numbers
}

/// Le paramètre `v` qui désigne exactement ces versets.
///
/// C'est l'inverse de [`verses`], et les deux doivent le rester : ce qu'on
/// écrit ici est relu là-bas — par ce site, par l'app iOS et par l'app Android,
/// qui ont chacune leur analyseur. La forme est donc un **contrat entre trois
/// dépôts**, et non un détail d'affichage.
///
/// ## Les suites se replient
///
/// `1,2,3,7` s'écrit `1-3,7`. Ce n'est pas de la cosmétique : une sélection
/// d'un chapitre entier ferait sinon une adresse de plusieurs centaines de
/// signes, que les messageries tronquent — et un lien tronqué ne désigne plus
/// le bon passage, il désigne un passage **plausible**. C'est le pire des deux :
/// il s'ouvre, il montre du texte, et ce n'est pas celui qu'on a partagé.
///
/// **Une paire s'écrit `4-5`**, comme le reste — et c'est l'app qui décide, pas
/// nous. `VerseRange.label` fait `start == end ? "\(start)" : "\(start)-\(end)"`,
/// donc deux versets consécutifs forment un intervalle au même titre que dix.
///
/// On avait d'abord écrit `4,5`, au motif que « un intervalle de deux se lit
/// moins bien qu'une paire ». C'était une invention, et elle aurait produit deux
/// adresses différentes pour la même sélection selon qu'on partage depuis le
/// site ou depuis le téléphone. Le format est un contrat : la règle vient de
/// celui qui l'a écrite en premier.
///
/// ## L'ordre et les doublons
///
/// La sortie est **triée et dédoublonnée**, quel que soit l'ordre d'entrée. Une
/// sélection se fait dans l'ordre où l'on touche les versets, pas dans celui du
/// chapitre : sans ce tri, deux personnes qui désignent les mêmes versets
/// produiraient deux adresses différentes, donc deux entrées de cache et deux
/// aperçus.
///
/// Une sélection vide rend une chaîne vide, à l'appelant de ne pas poser de `?v=`.
pub fn param(numbers: &[u32]) -> String {
    let mut sorted: Vec<u32> = numbers.to_vec();
    sorted.sort_unstable();
    sorted.dedup();

    let mut pieces: Vec<String> = Vec::new();
    let mut i = 0;
    while i < sorted.len() {
        let start = sorted[i];
        let mut end = start;
        while i + 1 < sorted.len() && sorted[i + 1] == end + 1 {
            i += 1;
            end = sorted[i];
        }
        // `borne` de l'app, à l'identique : deux bornes égales donnent un
        // nombre, sinon un intervalle. Aucun cas particulier pour la paire.
        pieces.push(if end == start {
            start.to_string()
        } else {
            format!("{start}-{end}")
        });
        i += 1;
    }
    pieces.join(",")
}

/// Le même ensemble, écrit **pour être lu** — « 1, 4-6 ».
///
/// ## Pourquoi ce n'est pas [`param`]
///
/// Une virgule française prend une espace après elle ; une adresse n'en veut
/// pas. `?v=1, 4-6` obligerait à encoder l'espace en `%20`, ce qui donne un lien
/// que les messageries coupent au mauvais endroit et qu'un lecteur ne reconnaît
/// plus comme le sien.
///
/// Les deux grammaires vivent donc côte à côte, et **ce fichier est le seul
/// endroit où leur différence est décidée**. Écrire le libellé ailleurs, à
/// partir de `param`, ferait apparaître « 1,4-6 » sous un texte français —
/// ou pire, deux écritures différentes du même ensemble selon la page.
///
/// C'est aussi la grammaire qu'affiche l'app iOS — `VerseRange.label` rend
/// « 1, 4-6 » pour le même ensemble. Le lecteur qui partage depuis son
/// téléphone et retrouve le lien sur le site doit lire la même chose des deux
/// côtés ; sinon il croit avoir partagé autre chose.
///
/// Le **groupement est identique** à celui de l'adresse, puisqu'il en vient :
/// une paire reste énumérée, une suite de trois se replie. Deux repliements
/// distincts feraient dire au libellé autre chose qu'au lien qu'il accompagne.
pub fn label(numbers: &[u32]) -> String {
    param(numbers).replace(',', ", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_verse() {
        assert_eq!(verses("6"), [6]);
    }

    #[test]
    fn range() {
        assert_eq!(verses("1-3"), [1, 2, 3]);
    }

    #[test]
    fn fragments_that_combine() {
        assert_eq!(verses("1,4-6"), [1, 4, 5, 6]);
    }

    #[test]
    fn duplicates_vanish_and_order_is_restored() {
        assert_eq!(verses("3,1-2,1"), [1, 2, 3]);
    }

    #[test]
    fn reversed_bounds_are_read_the_right_way_round() {
        assert_eq!(verses("5-3"), [3, 4, 5]);
    }

    /// Le point qui compte : un paramètre abîmé n'empêche pas de lire.
    #[test]
    fn unreadable_parameter_designates_nothing() {
        for cassé in ["", "abc", "-", "1-", "-3", "0", "1;3"] {
            assert!(
                verses(cassé).is_empty(),
                "« {cassé} » devrait ne rien désigner"
            );
        }
    }

    /// Un fragment valide survit à un fragment cassé — une messagerie qui coupe
    /// la fin d'une adresse ne doit pas emporter le début.
    #[test]
    fn broken_fragment_does_not_take_the_others_down() {
        assert_eq!(verses("2,abc,4"), [2, 4]);
    }

    /// Une étendue démesurée est coupée, pas honorée.
    #[test]
    fn excessive_range_is_bounded() {
        let chosen = verses("1-999999999");
        assert_eq!(chosen.len(), 1_001);
        assert_eq!(chosen[0], 1);
    }

    /// Ce que `param` écrit, `verses` le relit à l'identique.
    ///
    /// C'est **la** propriété qui compte, et elle vaut plus que n'importe quel
    /// cas particulier : les deux fonctions sont l'une l'inverse de l'autre, et
    /// le jour où l'une évolue sans l'autre, ce test le dit avant que trois
    /// dépôts ne se retrouvent en désaccord sur ce qu'une adresse désigne.
    ///
    /// Les cas couvrent ce qu'une sélection réelle produit : un verset seul,
    /// une suite, une paire, des îlots séparés, un chapitre entier, et un ordre
    /// de saisie quelconque avec doublons.
    #[test]
    fn what_is_written_reads_back_identically() {
        let case: Vec<Vec<u32>> = vec![
            vec![6],
            vec![1, 2, 3],
            vec![4, 5],
            vec![1, 4, 5, 6],
            vec![1, 3, 5, 7, 9],
            (1..=31).collect(),
            vec![7, 2, 2, 9, 3, 7],
        ];
        for entry in case {
            let written = param(&entry);
            let reread = verses(&written);
            let mut expected = entry.clone();
            expected.sort_unstable();
            expected.dedup();
            assert_eq!(
                reread, expected,
                "« {written} » ne se relit pas comme {expected:?} mais comme {reread:?}"
            );
        }
    }

    /// Une suite longue se replie, une paire non.
    ///
    /// Le repliement n'est pas cosmétique : une sélection de chapitre entier
    /// ferait sinon une adresse de plusieurs centaines de signes, que les
    /// messageries tronquent. Et un lien tronqué ne désigne plus le bon
    /// passage — il en désigne un **plausible**, ce qui est pire, parce qu'il
    /// s'ouvre et montre du texte.
    #[test]
    fn runs_collapse_without_lying() {
        assert_eq!(param(&[1, 2, 3]), "1-3");
        assert_eq!(
            param(&[4, 5]),
            "4-5",
            "une paire s'écrit comme le reste — c'est `borne` de l'app"
        );
        assert_eq!(param(&[1, 4, 5, 6]), "1,4-6");
        assert_eq!(param(&[6]), "6");
        assert_eq!(param(&[]), "");

        let full: Vec<u32> = (1..=31).collect();
        assert_eq!(param(&full), "1-31");
        assert!(
            param(&full).len() < 8,
            "un chapitre entier doit tenir en quelques signes, pas en centaines"
        );
    }

    /// L'ordre de saisie ne change pas l'adresse produite.
    ///
    /// On sélectionne dans l'ordre où l'on touche les versets, pas dans celui du
    /// chapitre. Sans tri, deux personnes qui désignent le même passage
    /// produiraient deux adresses différentes — donc deux entrées de cache, deux
    /// aperçus, et deux liens qu'on croirait distincts.
    #[test]
    fn input_order_changes_nothing() {
        assert_eq!(param(&[3, 1, 2]), param(&[1, 2, 3]));
        assert_eq!(param(&[6, 4, 5, 1]), "1,4-6");
        assert_eq!(param(&[2, 2, 2]), "2");
    }

    /// Le libellé et l'adresse disent le même ensemble, dans deux grammaires.
    ///
    /// La propriété qui les lie : ôter les espaces du libellé rend exactement
    /// l'adresse. C'est ce qui garantit qu'ils ne peuvent pas grouper
    /// différemment — un lecteur qui lit « 1, 4-6 » sous un lien `?v=1,4-6`
    /// voit deux écritures du même ensemble, pas deux ensembles.
    #[test]
    fn label_and_path_name_the_same_set() {
        let case: Vec<Vec<u32>> = vec![
            vec![6],
            vec![4, 5],
            vec![1, 2, 3],
            vec![1, 4, 5, 6],
            vec![1, 3, 5, 7],
            (1..=31).collect(),
        ];
        for entry in case {
            let url = param(&entry);
            let readable = label(&entry);
            assert_eq!(
                readable.replace(' ', ""),
                url,
                "« {readable} » et « {url} » ne groupent pas pareil"
            );
            assert_eq!(verses(&url), verses(&readable.replace(' ', "")));
        }
    }

    /// La virgule française prend son espace, l'adresse non.
    ///
    /// `?v=1, 4-6` obligerait à encoder l'espace en `%20` : un lien que les
    /// messageries coupent au mauvais endroit et qu'un lecteur ne reconnaît plus
    /// comme le sien.
    #[test]
    fn comma_takes_its_space_in_the_label_only() {
        assert_eq!(label(&[1, 4, 5, 6]), "1, 4-6");
        assert_eq!(param(&[1, 4, 5, 6]), "1,4-6");
        assert_eq!(label(&[4, 5]), "4-5", "une paire n'a pas de virgule");
        assert_eq!(label(&[6]), "6", "un verset seul n'a pas de virgule");
        assert!(
            !param(&[1, 4, 5, 6]).contains(' '),
            "une adresse ne porte jamais d'espace"
        );
    }

    /// Imprime ce que le site produit, pour l'éprouver hors du site.
    ///
    /// Sert à donner à une session voisine un lien **réellement produit** plutôt
    /// qu'un lien écrit à la main — c'est la seule façon d'éprouver la chaîne
    /// bout en bout, chacun n'ayant jusque-là vérifié que sa moitié.
    #[test]
    fn print_a_real_link() {
        for case in [
            vec![1u32, 2, 3, 7],
            vec![6],
            vec![4, 5],
            vec![7, 2, 1, 3, 7],
        ] {
            println!(
                "  {:?} → https://ontbible.com/fr/webapp/bereshit/bereshit-1?v={}  ({})",
                case,
                param(&case),
                label(&case)
            );
        }
    }
}
