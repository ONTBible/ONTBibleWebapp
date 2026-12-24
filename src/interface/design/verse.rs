use leptos::prelude::*;

use crate::domain::text::{LevelThreeTarget, Node, Verse as DomainVerse};

/// Un verset de l'ONT, avec ses trois niveaux.
///
/// C'est le composant le plus important du site : il est la seule chose qui
/// montre ce que la traduction fait. Le décrire ne suffit pas — il faut le
/// voir sur un vrai verset.
///
/// Deux marquages, deux promesses, et il ne faut jamais les confondre :
/// **l'or promet une fiche** et le lien la tient ; le bordeaux clair marque un
/// une accentuation et ne promet rien, donc il n'est pas cliquable. Un bordeaux
/// cliquable mentirait ; un or inerte trahirait.
#[component]
pub fn Verse(verse: DomainVerse) -> impl IntoView {
    view! {
        // **L'interligne est celui du site, et il l'était déjà sur le papier.**
        //
        // Ce paragraphe portait `leading-loose` — 2 —, là où le §5 mesure 1,68
        // et dit pourquoi : *plus le corps grandit, moins il a besoin d'air
        // proportionnel pour que l'œil retrouve la ligne suivante.* Le verset
        // compose à `--text-lg`, donc **au-dessus** du corps : il en demandait
        // moins, pas plus.
        //
        // La lecture suivie avait déjà été corrigée pour cette raison exacte,
        // et le mode d'étude était resté — si bien que le site était plus aéré
        // là où il prétend serrer.
        //
        // Ce qui sépare deux versets en mode d'étude est leur **marge**, pas
        // l'air entre leurs lignes.
        <p class="font-body reading-body text-pretty">
            <span
                aria-hidden="true"
                class="me-[0.35em] align-[0.55em] text-[0.62em] text-accent"
            >
                {verse.number}
            </span>
            {render(crate::domain::reading::without_edge_breaks(&verse.nodes))}
        </p>
    }
}

/// Une suite de nœuds, composée.
///
/// Publique parce que le corpus en porte **hors** des versets : dans un titre
/// intercalaire, une puce de liste, une cellule de tableau, une définition de
/// lexique. Les composer ailleurs avec un autre code ferait deux ors — celui
/// d'un verset et celui d'une liste — qui finiraient par diverger, et l'un des
/// deux cesserait de mener à sa fiche.
pub fn render_nodes(nodes: &[Node]) -> Vec<AnyView> {
    merge_adjacent(nodes).iter().map(render_one).collect()
}

/// Le premier signe que ce nœud fera paraître, s'il en fait paraître un.
///
/// On regarde le **texte rendu**, pas la forme du nœud : un `Em` qui ne porte
/// qu'un point-virgule commence par un point-virgule, quel que soit le balisage
/// qui l'enveloppe.
fn first_char(node: &Node) -> Option<char> {
    crate::domain::reading::body(std::slice::from_ref(node))
        .chars()
        .next()
}

/// Rend insécable une espace que la ponctuation double suit **dans le nœud
/// d'après**.
///
/// ## Le défaut, et pourquoi `composer` ne pouvait pas le voir
///
/// `composer` travaille sur une chaîne. Il rend donc insécable l'espace de
/// « mot ; » quand les deux vivent dans le même fragment — ce qui est le cas des
/// 2124 relevés dans le corpus.
///
/// Il en existe un autre, et il échappe par construction : l'espace finit un
/// fragment, et la ponctuation commence **l'élément suivant**. Relevé dans les
/// notes de *Bereshit* 1 :
///
/// ```text
/// Texte(" lehaʾir ")   Emphase([Texte(";")])
/// ```
///
/// Rendu, cela donne `… lehaʾir <em>;</em>` — une espace ordinaire suivie d'une
/// balise, donc un point de coupure que rien dans les deux chaînes ne révèle.
/// C'est la famille des « littéraux coupés en deux » du §8 bis, déplacée d'un
/// cran : cette fois la coupure n'est pas dans le source, elle est dans l'arbre.
///
/// ## Pourquoi ici plutôt que dans `composer`
///
/// Parce que la question n'est pas de la même nature. `composer` répond
/// « qu'est-ce qui suit cette espace **dans cette chaîne** » ; celle-ci répond
/// « qu'est-ce qui suit ce nœud **dans cette suite** ». Un seul passage ne peut
/// pas répondre aux deux : le second a besoin du voisin, que le premier n'a pas.
///
/// Elle est posée dans `render_nodes`, l'entonnoir unique par lequel tout
/// passe — versets, notes, gloses, fiches. Une correction posée plus bas ne
/// couvrirait qu'un chemin, et c'est exactement ce qui a laissé les notes de
/// côté : elles ne traversent pas `prepare`, donc pas la fusion des fragments.
fn merge_adjacent(nodes: &[Node]) -> Vec<Node> {
    const FINE: char = '\u{202F}';
    const NON_BREAKING_SPACE: char = '\u{00A0}';

    let mut output: Vec<Node> = nodes.to_vec();
    for i in 0..output.len().saturating_sub(1) {
        let Some(symbol) = first_char(&output[i + 1]) else {
            continue;
        };
        let replacement = match symbol {
            ';' | '!' | '?' | '»' => FINE,
            ':' => NON_BREAKING_SPACE,
            _ => continue,
        };
        if let Node::Text(text) = &mut output[i] {
            if text.ends_with(' ') {
                text.pop();
                text.push(replacement);
            }
        }
    }
    output
}

fn render(nodes: &[Node]) -> Vec<AnyView> {
    render_nodes(nodes)
}

/// Les espaces que le français exige autour de la ponctuation double.
///
/// ## Le défaut qu'elle répare
///
/// Le corpus porte **2124** espaces ordinaires devant `;` `:` `!` `?` `»`, et
/// pas une seule insécable — le vault écrit des mots, pas de la composition.
/// Or une espace ordinaire est un point de coupure : le navigateur y renvoie
/// volontiers la ponctuation à la ligne suivante, et l'on obtient une ligne qui
/// commence par « ; ». C'est arrivé dès la première capture d'écran de la
/// liseuse, sur une phrase de quinze mots.
///
/// ## Deux espaces, et ce n'est pas la même
///
/// L'usage de l'Imprimerie nationale distingue :
///
/// * une **fine insécable** (U+202F) devant `;` `!` `?` `»` et après `«` ;
/// * une **insécable pleine** (U+00A0) devant `:`, plus large.
///
/// Les deux sont insécables, ce qui est le point : la ponctuation ne peut plus
/// se détacher de son mot. La différence de chasse est ce qui distingue une
/// page composée d'une page tapée.
///
/// ## Pourquoi ici et pas dans le pipeline
///
/// Le vault est la source du **texte**. La composition française est une
/// affaire de rendu : la corriger ici la corrige pour tout le corpus, y compris
/// les livres qui n'existent pas encore, et sans toucher à une ligne de la
/// traduction. L'app, elle, applique sa propre composition — c'est le même
/// partage.
///
/// Une limite connue : la correction ne voit que l'intérieur d'un fragment. Si
/// le pipeline coupait entre l'espace et sa ponctuation — un intraduisible
/// suivi d'un deux-points — la paire lui échapperait. Les 2124 relevées sont
/// toutes internes.
///
/// ## Publique, parce que le corpus ne voyage pas qu'en nœuds
///
/// Elle ne s'appliquait qu'à `Node::Text`, donc à ce qui traverse l'arbre.
/// Or le pipeline livre aussi des **chaînes nues** : le rendu d'un
/// intraduisible, l'extrait d'une occurrence. Elles sortaient droit du JSON,
/// non composées — vingt-trois coupures possibles sur la seule fiche d'`adam`,
/// et personne pour les voir puisque la page ne casse pas.
///
/// Toute chaîne du corpus posée dans une page passe donc par ici. La règle
/// n'existe qu'une fois, et c'est la condition pour qu'elle reste vraie.
pub fn composer(text: &str) -> String {
    const FINE: char = '\u{202F}';
    const NON_BREAKING_SPACE: char = '\u{00A0}';

    let mut output = String::with_capacity(text.len() + 8);
    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        if character == ' ' {
            match characters.peek() {
                Some(';' | '!' | '?' | '»') => {
                    output.push(FINE);
                    continue;
                }
                Some(':') => {
                    output.push(NON_BREAKING_SPACE);
                    continue;
                }
                _ => {}
            }
        }
        output.push(character);
        // Le guillemet ouvrant appelle sa fine **après** lui.
        if character == '«' && characters.peek() == Some(&' ') {
            characters.next();
            output.push(FINE);
        }
    }
    output
}

/// La part latine du niveau 3 — un lien quand elle ouvre une fiche, du texte
/// sinon.
///
/// **Seule la part latine devient cliquable.** L'hébreu reste hors du lien : il
/// se compose en RTL, et une zone cliquable à cheval sur la barre oblique
/// traverserait deux directions d'écriture.
///
/// **La couleur dit d'avance ce qui répond.** Sur 2086 translittérations, 829
/// ouvrent une fiche et 1257 non ; laissées toutes grises, elles obligeraient
/// le lecteur à essayer sur chacune pour savoir sur laquelle essayer. Les
/// teintes sont celles du corps du texte — l'accent pour un intraduisible, la
/// teinte des Shemot pour un nom propre —, et elles disent la même chose :
/// ceci ouvre, et voilà quoi.
///
/// L'italique reste dans les trois cas : c'est la marque du niveau 3, et elle
/// ne dépend pas de ce que le mot ouvre.
/// L'hébreu en lettres latines — Literata italique, à la taille apparente de
/// la fonte de lecture (`.hebrew-latin`, `.hebrew-text`). Décision de Gloire
/// du 16 décembre 2026, « vraiment PARTOUT » : un intraduisible, un Shem et une
/// translittération portent le même jeton, ONTBibleApp#705.
pub const HEBREW: &str = "hebrew-latin hebrew-text";

fn render_transliteration(word: &str, target: Option<&LevelThreeTarget>) -> AnyView {
    let (lemma, tint) = match target {
        Some(LevelThreeTarget::Term(l)) => (l, "text-accent decoration-accent/40"),
        Some(LevelThreeTarget::Shem(l)) => (l, "text-shem decoration-shem/40"),
        None => return view! { <i class=HEBREW>{word.to_string()}</i> }.into_any(),
    };
    let word = word.to_string();
    view! {
        <a href=crate::interface::lang::href(&crate::domain::paths::entry(crate::interface::tree::current_tree(), lemma)) class=tint>
            <i class=HEBREW>{word}</i>
        </a>
    }
    .into_any()
}

/// Le clic qui ouvre la fiche **par-dessus** la lecture, quand quelqu'un
/// écoute — et qui laisse le lien naviguer sinon.
///
/// ## Trois gestes qu'il ne faut surtout pas prendre
///
/// `preventDefault` est appelé **en dernier**, et seulement si la feuille a
/// bien pris la demande. Avant cela, on rend la main à chaque fois que le
/// lecteur a demandé autre chose qu'un clic simple :
///
/// * un **clic du milieu** ou un bouton secondaire — `button != 0` ;
/// * ⌘, Ctrl, Maj ou Alt enfoncés — « ouvrir dans un nouvel onglet », « dans
///   une nouvelle fenêtre », « télécharger la cible ».
///
/// ==Un gestionnaire qui annule le défaut avant de savoir s'il peut faire le
/// travail casse les gestes qu'il ne connaît pas.== Et il les casse en
/// silence : le lecteur voit un lien qui ne fait rien, pas une
/// fonctionnalité manquante.
fn open_over(lemma: String) -> impl Fn(leptos::ev::MouseEvent) + 'static {
    move |event| {
        if event.button() != 0
            || event.meta_key()
            || event.ctrl_key()
            || event.shift_key()
            || event.alt_key()
        {
            return;
        }
        if crate::interface::design::term_sheet::open_entry(&lemma) {
            event.prevent_default();
        }
    }
}

fn render_one(node: &Node) -> AnyView {
    match node {
        Node::Text(t) => composer(t).into_any(),

        Node::Untranslatable { word, lemma } => view! {
            <a
                href=crate::interface::lang::href(&crate::domain::paths::entry(crate::interface::tree::current_tree(), lemma))
                class="hebrew-latin hebrew-text text-accent decoration-accent/40"
                on:click=open_over(lemma.clone())
            >
                {word.clone()}
            </a>
        }
        .into_any(),

        // Un Shem se rend comme un intraduisible — même graisse, même
        // soulignement au survol — et change de couleur seulement. Les deux
        // promettent une fiche ; leur forme doit dire la même promesse, faute
        // de quoi le lecteur apprendrait deux gestes pour un seul.
        Node::Shem { word, lemma } => view! {
            <a
                href=crate::interface::lang::href(&crate::domain::paths::entry(crate::interface::tree::current_tree(), lemma))
                class="hebrew-latin hebrew-text text-shem decoration-shem/40"
                on:click=open_over(lemma.clone())
            >
                {word.clone()}
            </a>
        }
        .into_any(),

        // **Coloré, pas cliquable — et ce n'est pas un oubli.**
        //
        // Le site n'a pas de section chuqqot : son espace d'adresses va de
        // `/fr/webapp` à `/fr/lexique`, et rien entre les deux. Un
        // `<a href="/fr/chuqqot/…">` mènerait à un 404 — un mot coloré qui
        // n'ouvre rien, exactement ce que le pipeline refuse en laissant une
        // translittération inerte plutôt que de l'envoyer vers une fiche
        // absente.
        //
        // La teinte suffit à dire « ceci désigne autre chose ». Le jour où le
        // site publie les chuqqot, ce `<span>` devient un `<a>` vers `target` —
        // c'est le seul geste, et `target` est déjà là pour le recevoir.
        Node::CrossReference { label, .. } => view! {
            <span class="text-cross-ref">{label.clone()}</span>
        }
        .into_any(),

        // Une référence biblique. **La même apparence dans les deux cas** —
        // teinte du renvoi, soulignement pointillé —, décidé par l'auteur le
        // 11 septembre 2026 : une référence qui n'aboutit pas reste une
        // référence, et la farder autrement apprendrait au lecteur à ne plus
        // les voir.
        //
        // Le pointillé, et non le trait plein de `Link` : il dit « ceci désigne
        // un passage » là où le trait plein dit « ceci ouvre une page ». Les
        // deux ouvrent une page, et seul le second le promet sans réserve.
        //
        // Ce qui diffère est le **geste**, pas la couleur : résolue, elle
        // s'ouvre ; non résolue, elle nomme le livre qui manque. Dire « Ésaïe
        // n'est pas encore traduit » est une réponse ; un lien mort n'en est
        // pas une.
        Node::Reference {
            label,
            cited_book,
            target,
            ..
        } => match target {
            Some(c) => {
                // `?v=` est la route des liens partagés, et elle désigne déjà le
                // verset à l'arrivée. Rien à inventer : la page sait le faire
                // depuis le premier jour, pour les liens venus de l'app.
                let target = match c.verse {
                    Some(n) => crate::domain::paths::unit_path_with_verses(
                        crate::interface::tree::current_tree(),
                        &c.book,
                        &c.unit,
                        &n.to_string(),
                    ),
                    None => crate::domain::paths::unit(
                        crate::interface::tree::current_tree(),
                        &c.book,
                        &c.unit,
                    ),
                };
                view! {
                    <a href=crate::interface::lang::href(&target) class="text-cross-ref underline decoration-dotted">
                        {label.clone()}
                    </a>
                }
                .into_any()
            }
            // Pas un `<a>` : une ancre sans destination est un lien mort, et un
            // lien mort s'essaie. Le `title` dit ce qui manque et nomme le
            // livre — c'est peu, et c'est honnête. Le jour où le livre est
            // traduit, le pipeline posera `target` et la branche du dessus
            // prendra le relais sans qu'on touche à ce fichier.
            None => view! {
                <span
                    class="text-cross-ref underline decoration-dotted"
                    title=format!("{cited_book} n'est pas encore traduit")
                >
                    {label.clone()}
                </span>
            }
            .into_any(),
        },

        Node::Emphasis(children) => view! {
            <b class="font-semibold text-emphasis">{render(children)}</b>
        }
        .into_any(),

        // La taille, la coupe et l'encre viennent de `ONTTypography.gloss`,
        // engendrées dans `style/jetons.css` — voir `.niveau-glose`. Elles
        // étaient écrites ici à la main, avec un commentaire qui disait les
        // tenir de l'app ; la glose y était en italique, et l'app la compose
        // droite. Une valeur recopiée garde l'air de sa source après l'avoir
        // quittée.
        Node::Gloss(children) => view! {
            <span class="gloss-level">
                "["{render(children)}"]"
            </span>
        }
        .into_any(),

        // L'hébreu s'écrit de droite à gauche au milieu d'une phrase française.
        // Sans isolation, la ponctuation qui le suit part du mauvais côté — un
        // point de fin de phrase se retrouve devant le mot. `dir="rtl"` sur
        // l'élément suffit à isoler la séquence.
        Node::Hebrew {
            transliteration,
            hebrew,
            target,
        } => view! {
            <span class="text-[0.86em] text-ink-soft">
                "("{render_transliteration(transliteration, target.as_ref())}
                " / "
                // 1,08 — `ONTFonts.hebrewScale`. L'hébreu compose plus petit
                // que le latin à taille égale : sans cette correction, les deux
                // écritures ne s'accordent pas sur une même ligne.
                <span dir="rtl" lang="he" class="font-hebrew text-[1.08em] not-italic">
                    {hebrew.clone()}
                </span>")"
            </span>
        }
        .into_any(),

        // De l'hébreu seul, sans translittération — un suffixe, une racine
        // citée dans une fiche. Même fonte et même correction d'échelle que
        // ci-dessus, mais sans les parenthèses : elles n'encadreraient rien.
        Node::BareHebrew(hebrew) => view! {
            <span dir="rtl" lang="he" class="font-hebrew text-[1.08em] not-italic">
                {hebrew.clone()}
            </span>
        }
        .into_any(),

        // Un lien vers une source extérieure. `noopener` parce que `_blank`
        // donne sinon à la page ouverte une prise sur celle-ci.
        Node::Link { href, children } => {
            // **Un renvoi interne n'ouvre pas d'onglet.**
            //
            // Le pipeline lie « Bereshit 9:5 » vers l'unité qui le contient —
            // service que seule la machine peut rendre, puisque les unités ONT
            // ne coïncident pas avec les chapitres reçus. Mais il l'écrit en
            // adresse **absolue**, pour qu'une liseuse installée qui ne sait
            // pas intercepter ouvre quand même quelque chose d'utile.
            //
            // Ici, on est déjà sur le site : on rend le chemin relatif et on
            // navigue en place. Envoyer le lecteur dans un onglet neuf pour
            // aller trois écrans plus loin dans le même livre serait absurde.
            let (target, externe) = match classify(href) {
                Destination::Internal(path) => (path, false),
                Destination::External(url) => (url, true),
                // Un schéma qu'on ne sert pas ne devient pas un lien : le
                // libellé reste, et il reste lisible.
                Destination::Refused => {
                    return view! { <span>{render(children)}</span> }.into_any();
                }
            };
            // **Une ancre ne s'imbrique pas dans une ancre.** « Rashi sur
            // Genèse 15:10 » lie la source, et le renvoi qu'il contient lie le
            // verset (vault #295, 23 décembre 2026). Un `<a>` dans un `<a>`,
            // le navigateur ferme le premier au second : son arbre n'est plus
            // celui du serveur, et l'hydratation meurt sur toute la page.
            //
            // Le lien se coupe donc autour de chaque ancre intérieure — la
            // règle d'une chaîne attribuée de l'app, où le lien intérieur
            // l'emporte sur son étendue et l'extérieur couvre le reste.
            let merged = merge_adjacent(children);
            link_runs(&merged)
                .into_iter()
                .map(|run| match run {
                    LinkRun::Covered(nodes) => view! {
                        <a
                            href=crate::interface::lang::href(&target.clone())
                            target=externe.then_some("_blank")
                            rel=externe.then_some("noopener noreferrer")
                            class="underline decoration-hairline underline-offset-4 hover:decoration-accent"
                        >
                            {nodes.into_iter().map(render_one).collect::<Vec<_>>()}
                        </a>
                    }
                    .into_any(),
                    LinkRun::Own(node) => render_one(node),
                })
                .collect::<Vec<_>>()
                .into_any()
        }

        Node::Em(children) => view! { <em>{render(children)}</em> }.into_any(),

        // La coupe d'un parallélisme. Elle est dans le texte, pas dans la mise
        // en page : le second hémistiche commence une ligne, où qu'on soit.
        Node::Break => view! { <br /> }.into_any(),
    }
}

/// Ce nœud rend-il une ancre, lui ou l'un de ceux qu'il porte ?
///
/// La liste suit `render_one` : chaque bras qui écrit un `<a>` y figure. Une
/// référence sans cible et un renvoi de chuqqah sont des `<span>`.
fn renders_an_anchor(node: &Node) -> bool {
    match node {
        Node::Untranslatable { .. } | Node::Shem { .. } | Node::Link { .. } => true,
        Node::Reference { target, .. } => target.is_some(),
        Node::Hebrew { target, .. } => target.is_some(),
        Node::Emphasis(children) | Node::Gloss(children) | Node::Em(children) => {
            children.iter().any(renders_an_anchor)
        }
        Node::Text(_) | Node::CrossReference { .. } | Node::BareHebrew(_) | Node::Break => false,
    }
}

/// Une tranche des enfants d'un lien : couverte par lui, ou rendue à part
/// parce qu'elle porte sa propre ancre.
#[derive(Debug, PartialEq)]
enum LinkRun<'a> {
    Covered(Vec<&'a Node>),
    Own(&'a Node),
}

fn link_runs(children: &[Node]) -> Vec<LinkRun<'_>> {
    let mut runs: Vec<LinkRun<'_>> = Vec::new();
    for child in children {
        if renders_an_anchor(child) {
            runs.push(LinkRun::Own(child));
        } else if let Some(LinkRun::Covered(nodes)) = runs.last_mut() {
            nodes.push(child);
        } else {
            runs.push(LinkRun::Covered(vec![child]));
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::text::{ReferenceScope, ReferenceTarget};

    fn verse_reference() -> Node {
        Node::Reference {
            label: "Genèse 15:10".into(),
            cited_book: "Genèse".into(),
            scope: ReferenceScope::Verse { n: 10 },
            target: Some(ReferenceTarget {
                book: "bereshit".into(),
                unit: "bereshit-15".into(),
                verse: Some(10),
            }),
        }
    }

    /// Le cas de *berit* (vault #295) : la source couvre son texte, le renvoi
    /// garde le sien — et aucune ancre n'en contient une autre.
    #[test]
    fn a_link_splits_around_an_inner_anchor() {
        let children = vec![
            Node::Text("Rashi sur ".into()),
            verse_reference(),
            Node::Text(", onzième siècle".into()),
        ];
        assert_eq!(
            link_runs(&children),
            vec![
                LinkRun::Covered(vec![&children[0]]),
                LinkRun::Own(&children[1]),
                LinkRun::Covered(vec![&children[2]]),
            ]
        );
    }

    #[test]
    fn a_link_without_inner_anchor_stays_whole() {
        let children = vec![
            Node::Text("Brown, Driver et Briggs, ".into()),
            Node::Em(vec![Node::Text("A Hebrew and English Lexicon".into())]),
        ];
        assert_eq!(
            link_runs(&children),
            vec![LinkRun::Covered(vec![&children[0], &children[1]])]
        );
    }

    /// Une ancre enfouie dans une emphase compte aussi : l'emphase sort du lien
    /// plutôt que d'y loger un `<a>`.
    #[test]
    fn an_anchor_buried_in_an_emphasis_counts() {
        let buried = Node::Em(vec![Node::Untranslatable {
            word: "berit".into(),
            lemma: "berit".into(),
        }]);
        assert!(renders_an_anchor(&buried));
        assert!(!renders_an_anchor(&Node::CrossReference {
            label: "x".into(),
            target: "y".into()
        }));
    }

    /// Le cas des notes de *Bereshit* 1, qui a rougi en CI.
    #[test]
    fn space_binds_to_punctuation_of_next_node() {
        let nodes = vec![
            Node::Text(" lehaʾir ".into()),
            Node::Em(vec![Node::Text(";".into())]),
        ];
        let merged = merge_adjacent(&nodes);
        assert_eq!(
            merged[0],
            Node::Text(" lehaʾir\u{202F}".into()),
            "l'espace finit un nœud et le point-virgule commence le suivant : \
             `composer` ne peut pas les voir ensemble"
        );
    }

    #[test]
    fn colon_of_next_node_takes_the_full_non_breaking_space() {
        let nodes = vec![
            Node::Text("ainsi ".into()),
            Node::Em(vec![Node::Text(":".into())]),
        ];
        assert_eq!(
            merge_adjacent(&nodes)[0],
            Node::Text("ainsi\u{00A0}".into())
        );
    }

    /// Une espace suivie d'autre chose ne bouge pas — sans quoi la soudure
    /// rendrait insécable tout ce qu'elle touche.
    #[test]
    fn ordinary_space_stays_ordinary() {
        let nodes = vec![
            Node::Text("un mot ".into()),
            Node::Em(vec![Node::Text("autre".into())]),
        ];
        assert_eq!(merge_adjacent(&nodes)[0], Node::Text("un mot ".into()));
    }

    /// Un nœud vide ne fait paraître aucun signe, et ne doit rien souder.
    #[test]
    fn node_without_text_welds_nothing() {
        let nodes = vec![Node::Text("un mot ".into()), Node::Break];
        assert_eq!(merge_adjacent(&nodes)[0], Node::Text("un mot ".into()));
    }

    #[test]
    fn thin_nbsp_precedes_semicolon_and_exclamation() {
        assert_eq!(
            composer("se lisent ; les autres"),
            "se lisent\u{202F}; les autres"
        );
        assert_eq!(composer("lumière !"), "lumière\u{202F}!");
        assert_eq!(composer("vraiment ?"), "vraiment\u{202F}?");
    }

    /// Le deux-points reçoit l'insécable **pleine**, plus large que la fine.
    #[test]
    fn colon_gets_the_full_non_breaking_space() {
        assert_eq!(composer("Il dit : que"), "Il dit\u{A0}: que");
    }

    /// Les guillemets français prennent leur espace à l'intérieur.
    #[test]
    fn quotation_marks_enclose_their_spaces() {
        assert_eq!(
            composer("« que la lumière soit »"),
            "«\u{202F}que la lumière soit\u{202F}»"
        );
    }

    /// Ce qui n'appelle pas d'espace n'en reçoit pas — une virgule, un point.
    #[test]
    fn simple_punctuation_is_left_as_is() {
        assert_eq!(composer("un, deux. trois"), "un, deux. trois");
    }

    /// Et le texte sans ponctuation double traverse sans être touché — c'est la
    /// grande majorité des fragments.
    #[test]
    fn ordinary_text_passes_through_intact() {
        let text = "Quand Elohim commença à orchestrer les Cieux et la Terre";
        assert_eq!(composer(text), text);
    }
}

/// Aucun lien du corpus ne mène nulle part.
///
/// ## Le défaut qu'il attrape n'existe pas encore, et c'est le moment de le
/// poser
///
/// Le pipeline écrit ses renvois en adresse **absolue** — « Bereshit 9:5 » vers
/// l'unité qui le contient — et le rendu s'appuie là-dessus : ce qui ne commence
/// pas par le domaine est traité comme un lien **extérieur**, donc ouvert dans
/// un onglet neuf avec `noopener`.
///
/// Une couche de noms propres arrive, décidée le 29 août 2026 : les **Shemot**
/// deviendront touchables, avec une fiche chacun. Le pipeline les rend
/// aujourd'hui en `link` avec un `href` **relatif** — `"Qayin"`, `"Chavah"` —
/// en attendant un type propre.
///
/// Si cela arrivait dans `dist/` sans que le rendu ait bougé, chacun de ces noms
/// deviendrait **un lien souligné qui ouvre un onglet neuf vers une page qui
/// n'existe pas**. Mesuré sur le pilote : 131 occurrences dans *Bereshit* 4.
///
/// Et rien ne le signalerait. La construction du corpus reste verte — le
/// tokeniseur ne se plaint pas d'un lien qui ne mène nulle part, il n'a pas à
/// le savoir. C'est un contrôle exact sur une question qu'on n'avait pas posée.
///
/// ## Ce test **doit** rougir quand la couche arrive
///
/// C'est son objet. Tant que le rendu ne sait pas distinguer un **Shem** d'un
/// renvoi, un corpus qui en porte est un corpus que le site rendrait mal — et il
/// vaut mieux l'apprendre ici qu'en voyant 131 liens morts en ligne.
#[cfg(all(test, feature = "ssr"))]
mod liens {
    use crate::application::ports::Corpus;
    use crate::domain::text::Node;
    use crate::infrastructure::corpus::EmbeddedCorpus;

    /// Tout `href` du corpus est absolu.
    #[test]
    fn no_corpus_link_is_relative() {
        let corpus = EmbeddedCorpus::load().expect("le corpus s'ouvre");

        let mut relative_links: Vec<String> = Vec::new();
        for collection in corpus.table_of_contents() {
            for section in &collection.sections {
                for entry in &section.books {
                    let Some(book) = corpus.book(&entry.id) else {
                        continue;
                    };
                    for unit in book.intro.iter().chain(book.chapters.iter()) {
                        for verse in unit.verses() {
                            collect_relative(&verse.nodes, &mut relative_links);
                        }
                    }
                }
            }
        }

        relative_links.sort();
        relative_links.dedup();
        assert!(
            relative_links.is_empty(),
            "{} lien(s) du corpus portent un `href` relatif : {:?}\n\
             Le rendu les traite comme extérieurs — onglet neuf, `noopener` — et \
             ils mènent à une page qui n'existe pas.\n\
             Si c'est la couche des Shemot qui arrive, c'est le rendu qu'il faut \
             faire avant, pas ce test qu'il faut assouplir.",
            relative_links.len(),
            relative_links.iter().take(6).collect::<Vec<_>>()
        );
    }

    /// ## Chaque Shem du corpus a sa fiche
    ///
    /// `Node::Shem` est rendu **en or et cliquable**, vers
    /// `/fr/lexique/{lemme}`. La promesse est celle de l'intraduisible : un mot
    /// coloré ouvre quelque chose.
    ///
    /// Elle a été rompue dix jours. Le site publiait `shemot.json` pour les
    /// liseuses depuis l'audit A10 et **ne le consultait pas lui-même** : les
    /// 2 878 liens de Shem menaient tous à « Fiche introuvable ».
    ///
    /// **Rien ne pouvait le voir.** `every_lemma_cited_by_a_page_has_its_entry`
    /// couvre les lemmes que la *prose du site* cite — pas ceux que le corpus
    /// porte. `no_corpus_link_is_relative` vérifie la forme d'un `href`,
    /// pas l'existence de sa cible. Et la page « Fiche introuvable » répond
    /// **200**, donc un relevé par code de statut voyait tout en vert.
    ///
    /// Cette garde ferme le trou par le seul bout qui vaille : elle part du
    /// **corpus**, pas du lexique. C'est le corpus qui promet.
    /// Un lemme visé par un **niveau 3** a sa fiche, comme les mots d'or.
    ///
    /// ## Le chemin que rien ne gardait
    ///
    /// Un lemme s'atteint par **quatre** voies, et deux seulement étaient
    /// gardées :
    ///
    /// ```text
    /// shem            220 lemmes   gardé
    /// term            156 lemmes   gardé
    /// translit→shem   209 lemmes   ← personne
    /// translit→term   138 lemmes   ← personne
    /// ```
    ///
    /// Une translittération reçoit une `target` **si et seulement si** son lemme
    /// est déclaré au §2.5 — c'est le pipeline qui en décide, et le site n'a
    /// aucun moyen de savoir qu'une cible a été omise. Elle ne peut donc pas
    /// mentir par excès ; elle peut mentir par défaut, et une cible fausse
    /// n'éteint pas le mot : **elle l'envoie ailleurs sans le dire**.
    ///
    /// Trois cent quarante-sept lemmes passaient par là sans épreuve. La
    /// remarque vient de la session du vault, qui tenait le fait et pas le
    /// modèle : *« un même lemme peut être atteint par plusieurs sortes de
    /// nœuds — si ton compte agrège sans distinguer la sorte, ce n'est
    /// peut-être pas le seul cas de figure à prévoir. »*
    ///
    /// ## Posée verte, et c'est délibéré
    ///
    /// Elle passe au premier tour : les quatre voies aboutissent aujourd'hui.
    /// C'est exactement le moment de l'écrire — une garde posée rouge est une
    /// garde qu'on désactive, et celle-ci garde un chemin qui n'a encore jamais
    /// failli.
    #[test]
    fn every_level_three_target_has_its_entry() {
        use crate::application::ports::Lexicon;
        use crate::domain::text::LevelThreeTarget;
        use crate::infrastructure::corpus::EmbeddedLexicon;

        fn collect_lemmas(nodes: &[Node], output: &mut std::collections::BTreeSet<String>) {
            for node in nodes {
                match node {
                    Node::Hebrew {
                        target: Some(c), ..
                    } => {
                        // Les deux destinations mènent à une fiche ; seule la
                        // couleur les sépare au rendu, pas l'existence.
                        let (LevelThreeTarget::Term(l) | LevelThreeTarget::Shem(l)) = c;
                        output.insert(l.clone());
                    }
                    Node::Emphasis(children)
                    | Node::Em(children)
                    | Node::Gloss(children)
                    | Node::Link { children, .. } => collect_lemmas(children, output),
                    _ => {}
                }
            }
        }

        let corpus = EmbeddedCorpus::load().expect("le corpus doit se charger");
        let lexicon = EmbeddedLexicon::load().expect("le lexique doit se charger");

        let mut lemmas = std::collections::BTreeSet::new();
        for collection in corpus.table_of_contents() {
            for section in &collection.sections {
                for entry in &section.books {
                    let Some(book) = corpus.book(&entry.id) else {
                        continue;
                    };
                    for unit in book.intro.iter().chain(book.chapters.iter()) {
                        for verse in unit.verses() {
                            collect_lemmas(&verse.nodes, &mut lemmas);
                        }
                    }
                }
            }
        }

        // Le témoin positif : zéro cible relevée passerait aussi, et ce serait
        // un relevé cassé, pas un corpus sans niveau 3.
        assert!(
            lemmas.len() > 100,
            "seulement {} cible(s) relevée(s) — le parcours ne mesure rien",
            lemmas.len()
        );

        let orphaned_lemmas: Vec<&String> = lemmas
            .iter()
            .filter(|l| lexicon.entry(l).is_none())
            .collect();
        assert!(
            orphaned_lemmas.is_empty(),
            "{} lemme(s) visés par un niveau 3 sans fiche, sur {} : {:?}\n\
             Le mot hébreu est touchable et n'ouvre rien — le lecteur essaie, \
             et rien ne vient.",
            orphaned_lemmas.len(),
            lemmas.len(),
            orphaned_lemmas
        );
    }

    #[test]
    fn every_corpus_shem_has_its_entry() {
        use crate::application::ports::Lexicon;
        use crate::infrastructure::corpus::EmbeddedLexicon;

        let corpus = EmbeddedCorpus::load().expect("le corpus doit se charger");
        let lexicon = EmbeddedLexicon::load().expect("le lexique doit se charger");

        let mut lemmas = std::collections::BTreeSet::new();
        for collection in corpus.table_of_contents() {
            for section in &collection.sections {
                for entry in &section.books {
                    let Some(book) = corpus.book(&entry.id) else {
                        continue;
                    };
                    for unit in book.intro.iter().chain(book.chapters.iter()) {
                        for verse in unit.verses() {
                            collect_shemot(&verse.nodes, &mut lemmas);
                        }
                    }
                }
            }
        }

        // Sans témoin, un relevé vide passerait pour « aucun Shem sans fiche »
        // alors qu'il dirait « je n'ai relevé aucun Shem ». C'est le défaut qui
        // a coûté la semaine, et il se pose ici comme ailleurs.
        assert!(
            lemmas.len() > 50,
            "seulement {} Shem relevés — le parcours ne mesure rien",
            lemmas.len()
        );

        let orphans: Vec<&String> = lemmas
            .iter()
            .filter(|l| lexicon.entry(l).is_none())
            .collect();
        assert!(
            orphans.is_empty(),
            "{} Shem sans fiche, sur {} : {:?}\n\
             Un mot d'or qui n'ouvre rien est pire qu'un mot noir.",
            orphans.len(),
            lemmas.len(),
            orphans.iter().take(8).collect::<Vec<_>>()
        );
    }

    fn collect_shemot(nodes: &[Node], path_in: &mut std::collections::BTreeSet<String>) {
        for node in nodes {
            match node {
                Node::Shem { lemma, .. } => {
                    path_in.insert(lemma.clone());
                }
                Node::Emphasis(children)
                | Node::Gloss(children)
                | Node::Em(children)
                | Node::Link { children, .. } => collect_shemot(children, path_in),
                _ => {}
            }
        }
    }

    fn collect_relative(nodes: &[Node], relative_links: &mut Vec<String>) {
        for n in nodes {
            match n {
                Node::Link { href, children } => {
                    if !href.starts_with("http") {
                        relative_links.push(href.clone());
                    }
                    collect_relative(children, relative_links);
                }
                // `Untranslatable` porte un mot et un lemme, pas d'enfants :
                // il ne peut donc pas contenir de lien.
                Node::Emphasis(children) | Node::Gloss(children) | Node::Em(children) => {
                    collect_relative(children, relative_links)
                }
                _ => {}
            }
        }
    }
}

/// Où mène un lien du corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    /// Le site lui-même — on rend le chemin et on navigue en place.
    Internal(String),
    /// Ailleurs — onglet neuf, `noopener noreferrer`.
    External(String),
    /// Un schéma qu'on ne sert pas. Le lien n'est pas rendu.
    Refused,
}

/// L'origine du site, telle qu'elle s'écrit dans le corpus.
const SITE: &str = "https://ontbible.com";

/// Classe un lien du corpus par son **origine**, et non par son préfixe.
///
/// ## Ce que le préfixe laissait passer
///
/// La version d'avant faisait `href.strip_prefix("https://ontbible.com")`. Un
/// préfixe textuel n'est pas une origine :
///
/// * `https://ontbible.com.exemple.net/x` **commence** par la chaîne, sans être
///   le site. Il était classé interne, rendu en adresse relative, et privé du
///   `noopener` que tout lien étranger doit porter ;
/// * `javascript:` et `data:` ne commençaient par rien de connu, donc partaient
///   en lien **externe intact**. Le corpus est éditorial et rien de tel n'y
///   figure — l'audit le dit et je l'ai vérifié —, mais une garde qui dépend du
///   contenu n'en est pas une : le vault gagne des liens à chaque parashah, et
///   personne ne relit un `href` en écrivant de la prose.
///
/// ## Ce qui fait une origine
///
/// L'adresse est interne si elle vaut l'origine **exactement**, ou si le
/// caractère qui suit est `/`, `?` ou `#`. C'est ce que dit la norme d'URL, et
/// c'est ce qui distingue `ontbible.com/fr` de `ontbible.com.exemple.net`.
///
/// ## Les schémas servis
///
/// `http`, `https`, `mailto`, et les chemins relatifs. Tout le reste est refusé
/// — liste blanche et non liste noire : une liste noire oublie toujours le
/// schéma qu'on n'a pas imaginé, et il en naît.
pub fn classify(href: &str) -> Destination {
    let raw = href.trim();

    // Les blancs et les caractères de contrôle se glissent entre le schéma et
    // ses deux-points — `java\nscript:` — et certains analyseurs les ignorent.
    // On refuse plutôt que de deviner lequel le navigateur emploiera.
    if raw.chars().any(|c| c.is_control()) {
        return Destination::Refused;
    }

    if let Some(remainder) = raw.strip_prefix(SITE) {
        if remainder.is_empty() {
            return Destination::Internal("/".to_string());
        }
        if remainder.starts_with('/') || remainder.starts_with('?') || remainder.starts_with('#') {
            return Destination::Internal(remainder.to_string());
        }
        // `ontbible.com.exemple.net` — le préfixe est là, l'origine non.
        return Destination::External(raw.to_string());
    }

    // Un schéma se lit avant le premier `:`, et seulement s'il précède le
    // premier `/`, `?` ou `#` — sinon `bereshit-1?v=1:2` passerait pour un
    // schéma nommé « bereshit-1?v=1 ».
    let end = raw.find(['/', '?', '#']).unwrap_or(raw.len());
    match raw[..end].find(':') {
        None => {
            // Aucun schéma : un chemin. Relatif ou absolu, il reste chez nous.
            if raw.starts_with('/') {
                Destination::Internal(raw.to_string())
            } else {
                Destination::External(raw.to_string())
            }
        }
        Some(i) => {
            let schema = raw[..i].to_ascii_lowercase();
            match schema.as_str() {
                "http" | "https" | "mailto" => Destination::External(raw.to_string()),
                _ => Destination::Refused,
            }
        }
    }
}

#[cfg(test)]
mod origins {
    use super::*;

    #[test]
    fn site_is_internal_and_rendered_as_a_path() {
        assert_eq!(
            classify("https://ontbible.com/fr/webapp/bereshit/bereshit-1"),
            Destination::Internal("/fr/webapp/bereshit/bereshit-1".into())
        );
        assert_eq!(
            classify("https://ontbible.com"),
            Destination::Internal("/".into())
        );
        assert_eq!(
            classify("https://ontbible.com/fr?v=1"),
            Destination::Internal("/fr?v=1".into())
        );
    }

    /// **Le défaut que le préfixe laissait passer.**
    ///
    /// `ontbible.com.exemple.net` commence par notre origine sans en être une.
    /// Classé interne, il était rendu en adresse relative et perdait son
    /// `noopener`.
    #[test]
    fn domain_starting_like_ours_stays_foreign() {
        for url in [
            "https://ontbible.com.exemple.net/x",
            "https://ontbible.commerce.fr",
            "https://ontbible.com@exemple.net/",
        ] {
            assert_eq!(
                classify(url),
                Destination::External(url.into()),
                "« {url} » doit rester externe"
            );
        }
    }

    /// **Un schéma qu'on ne sert pas ne devient pas un lien.**
    ///
    /// Liste blanche et non liste noire : une liste noire oublie toujours le
    /// schéma qu'on n'a pas imaginé.
    #[test]
    fn unserved_schemes_are_refused() {
        for url in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            "data:text/html;base64,PHNjcmlwdD4=",
            "vbscript:msgbox",
            "file:///etc/passwd",
            "ont://read/bereshit",
        ] {
            assert_eq!(
                classify(url),
                Destination::Refused,
                "« {url} » ne doit pas devenir un lien"
            );
        }
    }

    /// Un caractère de contrôle sépare le schéma de ses deux-points chez
    /// certains analyseurs et pas chez d'autres. On refuse plutôt que de parier.
    #[test]
    fn control_character_causes_refusal() {
        assert_eq!(classify("java\nscript:alert(1)"), Destination::Refused);
        assert_eq!(classify("java\tscript:alert(1)"), Destination::Refused);
    }

    #[test]
    fn served_schemes_pass() {
        assert_eq!(
            classify("https://sefaria.org/x"),
            Destination::External("https://sefaria.org/x".into())
        );
        assert_eq!(
            classify("mailto:contact@ontbible.com"),
            Destination::External("mailto:contact@ontbible.com".into())
        );
    }

    /// Un chemin sans schéma reste chez nous — et `bereshit-1?v=1:2` n'est pas
    /// un schéma nommé « bereshit-1?v=1 ».
    #[test]
    fn a_path_is_not_a_scheme() {
        assert_eq!(
            classify("/fr/lexicon"),
            Destination::Internal("/fr/lexicon".into())
        );
        assert_eq!(
            classify("/fr/webapp/bereshit/bereshit-1?v=1:2"),
            Destination::Internal("/fr/webapp/bereshit/bereshit-1?v=1:2".into())
        );
    }
}
