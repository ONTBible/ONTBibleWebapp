use leptos::prelude::*;

use crate::domain::corpus::{continuous_reading_blocks, Block as TextBlock};
use crate::domain::reading::{prepare, Preferences};
use crate::domain::text::Node;
use crate::interface::design::verse::render_nodes;
use crate::interface::design::{marks, preferences, selection, toggle, Marks, Selection, Verse};

/// Le corps d'un chapitre ou d'une fiche — tous les blocs que le pipeline sait
/// produire.
///
/// C'est le pendant de [`Verse`] un cran au-dessus : celui-ci rend un fragment
/// de texte, celui-là rend la structure qui le porte. Les deux ensemble
/// couvrent tout le corpus, et ils sont les seuls à le faire — une page qui
/// composerait des versets elle-même finirait par les composer autrement.
///
/// ## Les versets désignés par un lien
///
/// `spotlight` porte les numéros que l'adresse a désignés — le `?v=1-3` d'un
/// lien partagé. Ils reçoivent un filet d'or dans la marge et une surface à
/// peine relevée. Rien de plus : c'est un **repère**, pas une mise en
/// évidence. Quelqu'un qui reçoit le lien doit trouver le passage sans que le
/// reste du chapitre cesse d'être lisible — sinon on lui envoie un surligneur
/// au lieu d'un texte.
///
/// Le filet est dans la marge et non autour du verset : un cadre ferait une
/// boîte, et une boîte se voit plus que ce qu'elle contient. C'est la leçon
/// déjà tirée sur le portrait de la page de l'auteur.
/// ## Il se recompose quand les réglages changent
///
/// Le chapitre entier est reconstruit à chaque bascule, et c'est **voulu** :
/// éteindre un niveau ne masque pas des nœuds, il les **retire** de l'arbre,
/// puis referme les blancs qu'ils laissaient (voir
/// [`crate::domain::reading`]). Un simple `display: none` aurait donné
/// « habitant , et la face » et des mots collés — exactement le défaut qu'on
/// vient de corriger ailleurs.
///
/// Le coût est celui d'un chapitre : quarante-six versets au plus, dans le
/// navigateur, sur un geste du lecteur.
#[component]
pub fn Blocks(
    blocks: Vec<TextBlock>,
    /// Les numéros de versets que l'adresse a désignés.
    #[prop(optional)]
    spotlight: Vec<u32>,
    /// Les gloses et l'hébreu restent visibles quels que soient les réglages.
    ///
    /// **Les réglages de niveaux ne valent que pour le corpus.** Une fiche du
    /// lexique et l'introduction d'un livre les montrent toujours : « je ne
    /// veux pas que ce paramètre impacte les intros et les ḥuqqot », a dit
    /// Gloire le 16 décembre 2026 (ONTBibleApp#751).
    #[prop(optional)]
    all_levels: bool,
) -> impl IntoView {
    // `StoredValue` et non une capture : la vue est recalculée à chaque
    // changement de réglage, donc elle a besoin de retrouver le texte d'origine
    // — celui d'avant tout retrait. Recomposer depuis un arbre déjà élagué
    // rendrait l'extinction irréversible.
    let blocks = StoredValue::new(blocks);
    let spotlight = StoredValue::new(spotlight);
    let preferences = preferences();
    // Absente hors de la liseuse — sur l'accueil, dans une fiche. Le texte s'y
    // rend alors exactement comme avant : pas de curseur, pas de rôle, pas de
    // clic. Un verset qui aurait l'air cliquable sans l'être serait pire que
    // pas de sélection du tout.
    let choice = selection();
    // Les marques du serveur, quand il y a un compte. L'unité vient d'elles :
    // tous les surlignages d'une page portent le même `chapter_id`, donc le
    // relever évite de le faire descendre en prop à travers quatre étages.
    let marking = marks();

    move || {
        let mut p = preferences.get();
        if all_levels {
            p.glosses = true;
            p.level_3 = true;
        }
        blocks.with_value(|blocks| {
            spotlight.with_value(|spotlight| {
                // Continuous reading follows the text's paragraphs when the
                // vault has drawn them, and fuses the verses otherwise — the
                // rule of the app (ONTBibleApp#659), ported in the domain.
                let laid_out = if p.continuous {
                    continuous_reading_blocks(blocks)
                } else {
                    blocks.clone()
                };
                laid_out
                    .into_iter()
                    .map(|block| render_block(block, spotlight, p, choice, marking))
                    .collect_view()
            })
        })
    }
}

/// Les attributs qui rendent un verset sélectionnable.
///
/// ## Pourquoi un `<span>` ou un `<div>` et non un `<button>`
///
/// Un bouton ne peut pas contenir de contenu de flux — or un verset porte des
/// liens vers les fiches du lexique, et un lien **dans** un bouton est du HTML
/// invalide que les lecteurs d'écran annoncent de travers.
///
/// D'où `role="button"` et `tabindex="0"`, qui donnent le comportement sans la
/// balise. Le prix est qu'il faut alors gérer **Entrée et Espace** à la main :
/// un vrai bouton les traite, un `role` ne les traite pas. Les oublier ferait
/// une sélection accessible à la souris et à rien d'autre.
///
/// ## Le clic ne doit pas voler celui d'un lien
///
/// Un verset contient des mots d'or qui mènent au lexique. Sans précaution, le
/// clic sur *bara* sélectionnerait le verset **et** suivrait le lien. On ignore
/// donc les clics dont la cible est un `<a>` — c'est le lien qui gagne, parce
/// que c'est le geste le plus précis des deux.
#[cfg(feature = "hydrate")]
fn target_is_link(event: &leptos::ev::MouseEvent) -> bool {
    use wasm_bindgen::JsCast;
    event
        .target()
        .and_then(|c| c.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|e| e.closest("a").ok().flatten().is_some())
}

/// Les trois choses qu'un verset sélectionnable doit savoir faire.
///
/// Rendues ensemble parce qu'elles partagent le même état et qu'on les pose au
/// même endroit — les séparer ferait trois fermetures capturant chacune le
/// signal, et trois occasions d'en oublier une.
///
/// Sans sélection dans le contexte, les trois sont inertes : `selected` rend
/// toujours `false`, et les gestes ne font rien. Le texte se rend alors comme
/// avant, ce qui est le comportement juste sur l'accueil et dans une fiche.
#[allow(clippy::type_complexity)]
fn gestures(
    choice: Option<Selection>,
    number: u32,
) -> (
    impl Fn() -> bool + Copy + Send + Sync + 'static,
    impl Fn(leptos::ev::MouseEvent) + Clone + 'static,
    impl Fn(leptos::ev::KeyboardEvent) + Clone + 'static,
) {
    let selected = move || {
        choice
            .map(|s| s.with(|s| s.contains(&number)))
            .unwrap_or(false)
    };

    let on_click = move |_event: leptos::ev::MouseEvent| {
        let Some(s) = choice else { return };
        // Un verset porte des mots d'or qui mènent au lexique. Sans ce garde,
        // cliquer sur *bara* sélectionnerait le verset **et** suivrait le
        // lien : le lecteur partirait sur la fiche en laissant derrière lui une
        // sélection qu'il n'a pas voulue.
        #[cfg(feature = "hydrate")]
        if target_is_link(&_event) {
            return;
        }
        toggle(s, number);
    };

    let on_keyboard = move |event: leptos::ev::KeyboardEvent| {
        let Some(s) = choice else { return };
        // `role="button"` donne l'apparence d'un bouton à un lecteur d'écran,
        // pas son comportement : un vrai `<button>` traite Entrée et Espace, un
        // rôle ne traite rien. Les omettre ferait une sélection accessible à la
        // souris et à rien d'autre — exactement le genre de manque qu'aucun
        // test de rendu ne voit.
        let key = event.key();
        if key == "Enter" || key == " " {
            // Espace sur un élément focalisé fait défiler la page. Ici, le
            // geste est la sélection, donc le défilement serait un effet de
            // bord — et il déplacerait le verset qu'on vient de désigner.
            event.prevent_default();
            toggle(s, number);
        }
    };

    (selected, on_click, on_keyboard)
}

/// Les trois états qu'un verset porte à l'écran, pour les deux dispositions.
///
/// Ils vivaient dans la branche « versets séparés », en trois fermetures
/// écrites sur place. La lecture suivie ne les avait pas — **et c'est tout le
/// défaut** : son `<span>` ne portait ni geste, ni état, donc aucun verset ne
/// s'y sélectionnait et le curseur ne changeait pas.
///
/// ==Deux dispositions du même texte sont deux façons de le poser, pas deux
/// façons de s'en servir.== Un réglage de mise en page qui retire une
/// fonctionnalité n'est plus un réglage de mise en page.
///
/// Rendus ensemble et non recopiés : deux exemplaires d'une même règle finissent
/// par en dire deux différentes, et celui qu'on ne regarde pas est celui qui
/// dérive.
#[allow(clippy::type_complexity)]
fn states(
    choice: Option<Selection>,
    marking: Option<Marks>,
    number: u32,
    selected: impl Fn() -> bool + Copy + Send + Sync + 'static,
) -> (
    impl Fn() -> bool + Copy + Send + Sync + 'static,
    impl Fn() -> Option<&'static str> + Copy + Send + Sync + 'static,
    impl Fn() -> bool + Copy + Send + Sync + 'static,
) {
    // Vraie quand une sélection existe **et que ce verset n'en est pas**. C'est
    // elle qui estompe : le verset choisi garde sa pleine opacité, ses voisins
    // reculent.
    let selection_elsewhere =
        move || choice.is_some_and(|s| s.with(|s| !s.is_empty())) && !selected();
    // Le surlignage — une marque durable, donc un **fond**, là où la sélection
    // n'a qu'un pointillé. L'app tient cette distinction et dit pourquoi : un
    // fond ferait croire qu'on vient de surligner.
    let tint = move || {
        marking.and_then(|m| {
            m.with(|list| {
                list.iter()
                    .find(|s| s.verse == number && s.visible())
                    .and_then(|s| s.color())
                    .map(|c| c.tint())
            })
        })
    };
    let highlighted = move || tint().is_some();
    (selection_elsewhere, tint, highlighted)
}

fn render_block(
    block: TextBlock,
    spotlight: &[u32],
    p: Preferences,
    choice: Option<Selection>,
    marking: Option<Marks>,
) -> AnyView {
    match block {
        // ── Les versets à la suite ────────────────────────────────────────
        //
        // Un seul paragraphe, les numéros en exposant : c'est la lecture
        // suivie. Les ancres restent posées sur chaque verset — un lien
        // partagé vers `#v6` doit tomber juste dans les deux dispositions.
        TextBlock::Verses(verses) if p.continuous => view! {
            // **Le corps du site, sans le grossir ni l'aérer.**
            //
            // Ce paragraphe portait `text-lg leading-loose` : une taille au
            // dessus du corps et un interligne de 2, là où le site tient 1,68
            // — mesuré au §5 pour que l'œil retrouve la ligne suivante à 21 px.
            //
            // La lecture suivie s'en trouvait **plus aérée que le mode
            // d'étude**, c'est-à-dire l'inverse de ce qu'elle promet : le texte
            // flottait au lieu de couler, et chaque verset semblait détaché de
            // celui d'avant alors qu'ils sont dans le même paragraphe.
            //
            // Rien de spécifique ici, donc : le paragraphe hérite du corps, et
            // c'est la disposition — un seul bloc, les numéros en exposant —
            // qui fait la différence entre les deux modes.
            <p class="mb-8 text-pretty">
                {verses
                    .into_iter()
                    .map(|verse| {
                        let designated = spotlight.contains(&verse.number);
                        let anchor = format!("v{}", verse.number);
                        let number = verse.number;
                        let nodes = prepare(&verse.nodes, p);
                        // **La lecture suivie se sélectionne aussi. Corrigé le
                        // 2 octobre 2026.**
                        //
                        // Ce `<span>` ne portait ni geste ni état : en « Versets
                        // à la suite », aucun verset n'était sélectionnable, le
                        // curseur ne passait pas en pointeur, et la barre ne
                        // montait jamais. Le lecteur qui avait allumé ce réglage
                        // perdait le surlignage, la note, la copie et l'image —
                        // sans qu'aucun écran ne le dise.
                        //
                        // ==Deux dispositions du même texte sont deux façons de
                        // le poser, pas deux façons de s'en servir.== Un réglage
                        // de mise en page qui retire une fonctionnalité n'est
                        // plus un réglage de mise en page.
                        //
                        // Le pointillé de sélection est d'ailleurs **mieux** ici
                        // que là-bas : posé sur la décoration de texte, il
                        // épouse les retours à la ligne, donc un verset qui
                        // commence au milieu d'une ligne n'entraîne pas un trait
                        // sur toute la largeur. C'est ce que dit le moteur de
                        // rendu de l'app, et c'est en flux qu'on le vérifie.
                        let (selected, on_click, on_keyboard) = gestures(choice, number);
                        let (selection_elsewhere, tint, highlighted) =
                            states(choice, marking, number, selected);
                        view! {
                            <span
                                id=anchor
                                // Le numéro, lisible depuis le navigateur : c'est
                                // ce que `track_reading` relève au défilement
                                // pour savoir où l'on en est. L'ancre `v12` le
                                // porte aussi, mais un sélecteur sur `id` ramasse
                                // tout ce qui commence par « v » ; un attribut
                                // nommé ne ramasse que les versets.
                                // **`data-verse`, et le préfixe `attr:` n'a rien à faire ici.**
                                //
                                // `attr:` est la syntaxe des *composants* — il dit « passe ceci à
                                // l'élément que tu rends ». Sur un élément natif, Leptos n'a rien à
                                // transmettre : il écrit le nom tel quel, et le document se retrouve
                                // avec un attribut dont le préfixe fait partie du nom.
                                //
                                // Rien ne s'en plaint. Le HTML est valide, la page s'affiche, et seul
                                // `query_selector_all("[data-verset]")` rend une liste vide — donc
                                // `track_reading` ne relevait **jamais** la position, et
                                // « Reprendre » ne pouvait pas se mettre à jour.
                                //
                                // ==Une faute de syntaxe qui se compile devient une donnée fausse, et
                                // une donnée fausse ne lève rien.==
                                data-verse=number
                                class="scroll-mt-24"
                                class=("rounded-sm", designated)
                                class=("bg-surface", designated)
                                // `box-decoration-clone` vaut pour **tout ce qui
                                // se peint** sur un élément en flux — le fond du
                                // verset désigné comme celui d'un surlignage.
                                // Sans lui, un verset qui court sur trois lignes
                                // reçoit un seul rectangle à cheval sur les
                                // trois au lieu d'un fond par ligne.
                                class=(
                                    "box-decoration-clone",
                                    move || designated || highlighted(),
                                )
                                class=("px-1.5", designated)
                                class=("opacity-[0.32]", selection_elsewhere)
                                class=("underline", selected)
                                class=("decoration-dotted", selected)
                                class=("decoration-accent/70", selected)
                                class=("underline-offset-[0.3em]", selected)
                                class=("decoration-2", selected)
                                class=("highlighted", highlighted)
                                style=move || tint().map(|t| format!("--tint: {t}"))
                                class=("cursor-pointer", move || choice.is_some())
                                role=move || choice.is_some().then_some("button")
                                tabindex=move || choice.is_some().then_some("0")
                                aria-pressed=move || choice.is_some().then(|| selected().to_string())
                                on:click=on_click
                                on:keydown=on_keyboard
                            >
                                <span
                                    aria-hidden="true"
                                    class="me-[0.3em] align-[0.55em] text-[0.62em] text-accent"
                                >
                                    {number}
                                </span>
                                {render_nodes(&nodes)}
                                " "
                            </span>
                        }
                    })
                    .collect_view()}
            </p>
        }
        .into_any(),

        TextBlock::Verses(verses) => verses
            .into_iter()
            .map(|verse| {
                let designated = spotlight.contains(&verse.number);
                let anchor = format!("v{}", verse.number);
                let number = verse.number;
                let (selected, on_click, on_keyboard) = gestures(choice, number);
                let (selection_elsewhere, tint, highlighted) =
                    states(choice, marking, number, selected);
                // La note du lecteur, sous le verset qu'elle commente. Elle vit
                // **dans** le fond surligné, comme dans l'app : c'est la même
                // marque, écrite en deux fois.
                let note = move || {
                    marking.and_then(|m| {
                        m.with(|list| {
                            list
                                .iter()
                                .find(|s| s.verse == number && s.visible())
                                .and_then(|s| s.note.clone())
                        })
                    })
                };
                let verse = crate::domain::text::Verse {
                    number: verse.number,
                    nodes: prepare(&verse.nodes, p),
                };
                view! {
                    // Le retrait de tête est **exclusif**, pas cumulé :
                    // `px-4` et `ps-5` sur le même élément se départageraient
                    // par l'ordre de la feuille de style, pas par celui de
                    // l'attribut. Ça marche aujourd'hui et ça marchera jusqu'au
                    // jour où Tailwind rangera ses utilitaires autrement. C'est
                    // ce piège qui a fait rendre toute la comparaison de
                    // l'accueil à la mauvaise largeur — voir `bloc.rs`.
                    <div
                        id=anchor
                        // **`data-verse`, et le préfixe `attr:` n'a rien à faire ici.**
                        //
                        // `attr:` est la syntaxe des *composants* — il dit « passe ceci à
                        // l'élément que tu rends ». Sur un élément natif, Leptos n'a rien à
                        // transmettre : il écrit le nom tel quel, et le document se retrouve
                        // avec un attribut dont le préfixe fait partie du nom.
                        //
                        // Rien ne s'en plaint. Le HTML est valide, la page s'affiche, et seul
                        // `query_selector_all("[data-verset]")` rend une liste vide — donc
                        // `track_reading` ne relevait **jamais** la position, et
                        // « Reprendre » ne pouvait pas se mettre à jour.
                        //
                        // ==Une faute de syntaxe qui se compile devient une donnée fausse, et
                        // une donnée fausse ne lève rien.==
                        data-verse=number
                        class="-mx-4 rounded-sm pe-4 scroll-mt-24 transition-colors"
                        class=("ps-4", move || !designated)
                        class=("ps-5", designated)
                        class=("border-s-2", designated)
                        class=("border-accent", designated)
                        class=("bg-surface/60", designated)
                        // ── La sélection, telle que l'app la dessine ──────────
                        //
                        // Recopiée de `ChapterView.swift`, et son commentaire
                        // donne la raison : « on ne marque pas le verset
                        // désigné, on efface le reste ». C'est le procédé de
                        // Bible Strong, et il tient en deux gestes.
                        //
                        // **Un** : tout ce qui n'est pas choisi tombe à
                        // `ONTColors.dimmedOpacity`, soit 0,32. Le verset
                        // désigné ne gagne rien ; ce sont ses voisins qui
                        // reculent.
                        //
                        // **Deux** : un soulignement **pointillé**, jamais un
                        // fond. L'app le dit et c'est décisif : un fond est la
                        // marque durable d'un surlignage que le lecteur a posé,
                        // la sélection n'est qu'un état passager de son doigt.
                        // Les confondre ferait croire qu'on vient de surligner.
                        //
                        // Le pointillé passe par la décoration de texte et non
                        // par une bordure : il épouse alors les retours à la
                        // ligne, donc le dernier mot d'un verset n'entraîne pas
                        // un trait sur toute la largeur — c'est mot pour mot ce
                        // que dit le moteur de rendu de l'app.
                        class=("opacity-[0.32]", move || selection_elsewhere())
                        class=("underline", selected)
                        class=("decoration-dotted", selected)
                        class=("decoration-accent/70", selected)
                        class=("underline-offset-[0.3em]", selected)
                        class=("decoration-2", selected)
                        class=("highlighted", highlighted)
                        style=move || tint().map(|t| format!("--tint: {t}"))
                        class=("cursor-pointer", move || choice.is_some())
                        role=move || choice.is_some().then_some("button")
                        tabindex=move || choice.is_some().then_some("0")
                        aria-pressed=move || choice.is_some().then(|| selected().to_string())
                        on:click=on_click
                        on:keydown=on_keyboard
                    >
                        <Verse verse />
                        {move || {
                            note()
                                .map(|text| {
                                    view! {
                                        <p class="mt-1 flex gap-2 ps-1 text-sm text-ink-soft">
                                            <span aria-hidden="true" class="text-accent">
                                                "❞"
                                            </span>
                                            <span>{text}</span>
                                        </p>
                                    }
                                })
                        }}
                    </div>
                }
                .into_any()
            })
            .collect_view()
            .into_any(),

        // Le niveau vient du nombre de « # » du Markdown. On le décale d'un
        // cran : le `h1` de la page est le titre du chapitre, donc un `##` du
        // vault est un `h2` ici et la hiérarchie du document reste juste —
        // c'est elle que suit un lecteur d'écran pour parcourir la page.
        TextBlock::Title { level, nodes } => {
            let content = render(&prepare(&nodes, p));
            // **Les métriques de l'intertitre sont celles de l'app**, relevées
            // dans `ONTTypography.heading` — et elles sont beaucoup plus
            // serrées que ce que le site posait.
            //
            // | | app | site, avant |
            // |---|---|---|
            // | taille | corps **× 1,25** | l'échelle de l'édition |
            // | fonte | Jost SemiBold | celle du corps, héritée |
            // | couleur | **`brandInk`** | `inkStrong` |
            //
            // Le site prenait son `h2` d'édition, c'est-à-dire un palier
            // calculé pour ouvrir une section de page d'essai. Dans un
            // chapitre, un intertitre ne **commence** rien : il découpe. L'app
            // le dit — *« ce sont eux qui font d'un chapitre une suite de
            // scènes plutôt qu'un mur »* — et un mur ne se découpe pas avec
            // des titres d'affiche.
            //
            // `1.25em` et non une valeur du barème : l'unité se mesure sur la
            // taille **héritée**, donc sur `.liseuse`, donc sur le réglage du
            // lecteur. Le rapport de l'app se tient alors à tous les crans,
            // sans que rien ne le recalcule.
            //
            // La couleur est la **marque**, et ce n'est pas un détail de
            // teinte : elle vaut l'aubergine sur les peaux claires et l'or sur
            // les sombres — l'app a mesuré qu'un bordeaux posé en dur y tombait
            // à 1,23:1. `--color-marked-encre` porte déjà le jeton porté.
            let class = "mt-14 mb-5 font-names text-[1.125em] font-semibold leading-snug text-brand-ink first:mt-0";
            // **`###` se resserre sous `##`**, comme chez l'app en pleine page
            // (`BlocDeFiche`, `titresPleins`) : `title3` puis `headline`, un
            // rapport de 0,85. Les introductions et dix fiches du vault portent
            // désormais les deux niveaux (vault #251, Gloire, 17 décembre 2026) :
            // de même taille, une sous-section se lisait comme une section.
            let minor = "mt-10 mb-3 font-names text-[0.956em] font-semibold leading-snug text-brand-ink first:mt-0";
            match level {
                0..=2 => view! { <h2 class=class>{content}</h2> }.into_any(),
                3 => view! { <h3 class=minor>{content}</h3> }.into_any(),
                _ => view! { <h4 class=minor>{content}</h4> }.into_any(),
            }
        }

        TextBlock::List { ordered, items } => {
            let entries = items
                .into_iter()
                .map(|nodes| view! { <li class="mb-2">{render(&prepare(&nodes, p))}</li> })
                .collect_view();
            if ordered {
                view! { <ol class="mb-8 list-decimal ps-6 text-ink">{entries}</ol> }.into_any()
            } else {
                view! { <ul class="mb-8 list-disc ps-6 text-ink">{entries}</ul> }.into_any()
            }
        }

        TextBlock::Paragraph(nodes) => {
            view! { <p class="mb-6 text-pretty">{render(&prepare(&nodes, p))}</p> }.into_any()
        }

        // Une citation détachée : un filet d'or dans la marge, du retrait, et
        // rien d'autre. Pas de guillemets dessinés — la ponctuation suspendue
        // du site les jetterait dans la marge par-dessus le filet.
        //
        // **Sous la webapp, plus de filet** : `.corpus-quote` dans la feuille,
        // depuis ONTBibleApp#479.
        TextBlock::Quote(nodes) => {
            // Une citation de fiche se pose entre « », sauf si elle s'ouvre
            // déjà sur un guillemet (`BlocDeFiche.entreGuillemets`,
            // ONTBibleApp#745). La feuille ne les pose que dans une fiche.
            let quoted = crate::domain::reading::body(&nodes)
                .trim_start()
                .starts_with('«');
            view! {
                <blockquote
                    class="corpus-quote my-10 border-s-2 border-gold/30 ps-6 italic text-ink-soft"
                    class=("needs-guillemets", !quoted)
                >
                    {render(&prepare(&nodes, p))}
                </blockquote>
            }
            .into_any()
        }

        // Le tableau déborde par le bas plutôt que d'élargir la page : sur un
        // téléphone, trois colonnes de prose ne tiennent pas dans la mesure, et
        // c'est le corps de la page qui partirait en défilement horizontal.
        TextBlock::Table { headers, rows } => view! {
            <div class="my-10 -mx-6 overflow-x-auto px-6">
                <table class="tabular-figures w-full min-w-lg border-collapse text-[0.94em]">
                    <thead>
                        <tr>
                            {headers
                                .into_iter()
                                .map(|cell| {
                                    view! {
                                        <th class="border-b border-hairline pb-3 pe-6 text-start text-sm font-normal uppercase tracking-caps text-accent last:pe-0">
                                            {render(&prepare(&cell, p))}
                                        </th>
                                    }
                                })
                                .collect_view()}
                        </tr>
                    </thead>
                    <tbody>
                        {rows
                            .into_iter()
                            .map(|line| {
                                view! {
                                    <tr class="align-baseline">
                                        {line
                                            .into_iter()
                                            .map(|cell| {
                                                view! {
                                                    <td class="border-b border-hairline/40 py-4 pe-6 last:pe-0">
                                                        {render(&prepare(&cell, p))}
                                                    </td>
                                                }
                                            })
                                            .collect_view()}
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
        }
        .into_any(),

        // Un filet centré et court, pas une règle d'un bord à l'autre : c'est
        // le signe d'une pause dans un livre, pas la fin d'une section.
        TextBlock::Rule => view! {
            <hr
                aria-hidden="true"
                class="mx-auto my-14 h-px w-16 border-0 bg-accent opacity-30"
            />
        }
        .into_any(),
    }
}

/// Une suite de nœuds hors d'un verset — dans un titre, une liste, un tableau.
///
/// Elle passe par la fonction de [`crate::interface::design::verse`], et non
/// par un rendu propre à ce fichier : c'est ce qui garantit qu'un intraduisible
/// se compose **partout** de la même façon, et que l'or d'une puce de liste
/// mène à la même fiche que celui d'un verset.
fn render(nodes: &[Node]) -> Vec<AnyView> {
    render_nodes(nodes)
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::domain::text::Verse as DomainVerse;

    fn chapter() -> Vec<TextBlock> {
        vec![TextBlock::Verses(vec![DomainVerse {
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
                Node::Text(" commença.".into()),
            ],
        }])]
    }

    /// Rend le composant en HTML sous des réglages donnés.
    ///
    /// Le test passe par le **composant**, et non par `prepare` seul : c'est
    /// précisément le câblage — contexte, signal, recomposition — qui n'est
    /// éprouvé nulle part ailleurs, et c'est lui qu'un clic exerce.
    fn render_with(preferences: Preferences) -> String {
        let owner = Owner::new();
        owner.with(|| {
            provide_context(RwSignal::new(preferences));
            view! { <Blocks blocks=chapter() /> }.to_html()
        })
    }

    #[test]
    fn by_default_the_three_levels_are_present() {
        let html = render_with(Preferences::default());
        assert!(html.contains("Elohim"), "le corps");
        assert!(html.contains("font-hebrew"), "le niveau 3");
        assert!(html.contains("nom divin"), "la glose");
    }

    #[test]
    fn turning_off_glosses_removes_only_the_gloss() {
        let html = render_with(Preferences {
            glosses: false,
            ..Default::default()
        });
        assert!(!html.contains("nom divin"), "la glose doit disparaître");
        assert!(html.contains("font-hebrew"), "le niveau 3 doit rester");
        assert!(html.contains("Elohim"), "le corps doit rester");
    }

    #[test]
    fn turning_off_level_3_removes_hebrew_and_only_hebrew() {
        let html = render_with(Preferences {
            level_3: false,
            ..Default::default()
        });
        assert!(
            !html.contains("font-hebrew"),
            "le niveau 3 doit disparaître"
        );
        assert!(html.contains("nom divin"), "la glose doit rester");
    }

    /// Le point qui justifie de retirer les nœuds au lieu de les masquer.
    #[test]
    fn turning_everything_off_leaves_no_orphan_blank() {
        let html = render_with(Preferences::bare());
        assert!(
            html.contains("Quand ") && html.contains(" commença."),
            "le corps reste une phrase : {html}"
        );
        // Un `display: none` aurait laissé « Elohim   commença. » — deux
        // fragments d'espace de part et d'autre du niveau 3 retiré.
        assert!(!html.contains("  "), "blancs doublés : {html}");
    }

    /// L'intraduisible ne s'éteint jamais, et son lien tient toujours.
    #[test]
    fn gold_promises_its_entry_whatever_the_settings() {
        for p in [Preferences::default(), Preferences::bare()] {
            let html = render_with(p);
            assert!(
                html.contains(&crate::domain::paths::entry(
                    crate::domain::reading::Tree::CANONICAL,
                    "elohim"
                )),
                "le lien de la fiche doit survivre à {p:?}"
            );
        }
    }

    /// À la suite, les versets tiennent dans un seul paragraphe — et gardent
    /// leur ancre, pour qu'un lien partagé vers `#v1` tombe juste.
    #[test]
    fn continuous_verses_flow_but_keep_their_anchor() {
        let html = render_with(Preferences {
            continuous: true,
            ..Default::default()
        });
        assert_eq!(
            html.matches("<p ").count(),
            1,
            "un seul paragraphe : {html}"
        );
        assert!(html.contains(r#"id="v1""#), "l'ancre doit rester");
    }
}
