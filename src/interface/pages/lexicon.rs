use leptos::prelude::*;

use crate::api::lexicon;
use crate::interface::design::{PronunciationCard, ReadingPage, SearchButton};
use crate::interface::head::Head;

/// `/fr/lexique` — l'index des intraduisibles.
///
/// La liste de ce que la traduction a décidé de **ne pas** traduire. C'est
/// peut-être la page qui dit le mieux ce qu'est l'ONT : cent cinq mots qu'une
/// traduction ordinaire aurait rendus, et qui sont restés debout parce que les
/// rendre aurait coûté ce qu'ils portent.
///
/// Chaque entrée montre son **rendu** — « l'Être façonné du sol
/// (Bereshit 1-7) » — et non sa définition. Le rendu est la décision ; la
/// définition est ce qui la justifie, et elle a sa page.
#[component]
pub fn Lexicon() -> impl IntoView {
    let entries = Resource::new_blocking(|| (), |_| async { lexicon().await });

    let edition = crate::interface::tree::under_edition();

    view! {
        <Head
            // Le titre indexable dit ce que la page contient ; le titre
            // visible reste « Lexique », qui suffit à qui est arrivé.
            // « Lexique » seul ne répond à aucune recherche : c'est un mot
            // de sommaire, pas un mot de question.
            title="Intraduisibles et noms propres hébreux"
            description="Les intraduisibles et les noms propres hébreux de La Bible ONT — \
                         les mots laissés debout, et pourquoi."
            path=crate::domain::paths::lexicon(crate::interface::tree::current_tree())
        />

        // **Deux registres**, comme la Bible. L'app ouvre son lexique sur
        // « Lexique » et rien d'autre : une liste ne s'introduit pas, et ce que
        // le chapeau disait — « chaque mot d'or et chaque nom du corpus mène
        // ici » — se lit dans la forme, chaque ligne portant son chevron.
        //
        // L'édition, elle, **présente** : le chevron n'y est pas, donc la phrase
        // reprend le travail qu'il faisait.
        <ReadingPage
            // **La loupe, comme sur la Bible.** L'app porte ici un champ de
            // recherche entier — `.searchable`, qui **filtre la liste sur
            // place**. Le site n'a pas ce geste : sa recherche est une page,
            // qui cherche dans le corpus autant que dans le lexique.
            //
            // ==Un champ qui filtre et une page qui cherche ne sont pas deux
            // formes du même geste== : l'un réduit ce qu'on voit, l'autre va
            // chercher ailleurs. Poser un champ ici qui mènerait à la page
            // mentirait sur ce qu'il fait.
            //
            // D'où la loupe, qui est déjà la porte de la recherche sur la
            // Bible, et qui ne promet rien d'autre. Le champ qui filtre reste
            // une fonctionnalité à décider.
            action=Some(Box::new(|| view! { <SearchButton /> }.into_any()) as leptos::children::Children)
            list=true
            kicker=if edition { "Les mots laissés debout" } else { "" }
            title="Lexique"
            lede=edition
                .then(|| {
                    Box::new(|| {
                        view! {
                            <p class="text-ink-soft text-pretty">
                                "Ce que la restitution a choisi de ne pas traduire, et comment elle \
                                 le rend. Et les noms propres, qu'elle garde dans leur forme hébraïque. \
                                 Chaque mot d'or et chaque nom du corpus mène ici."
                            </p>
                        }
                            .into_any()
                    }) as leptos::children::Children
                })
        >
            // **Avant la première fiche, et c'est tout son propos.** La
            // translittération donne les lettres, pas les sons — et rien dans
            // sa graphie n'avertit quand on se trompe. Lue après coup, cette
            // feuille ne répare rien.
            <PronunciationCard />
            <Suspense fallback=|| ()>
                {move || Suspend::new(async move {
                    match entries.await {
                        Ok(entries) => view! { <ByLetter entries /> }.into_any(),
                        Err(_) => ().into_any(),
                    }
                })}
            </Suspense>
        </ReadingPage>
    }
}

/// Les quatre segments de l'app — `LexiconModel.Scope`.
///
/// « Tout » avait été retiré chez elle, puis rendu sur demande de l'auteur : il
/// montre tout le vocabulaire du glossaire, pas les Shemot. **Shemot passe en
/// troisième depuis le 16 décembre 2026** — « ce n'est pas logique de le mettre
/// après Tout », a dit Gloire (ONTBibleApp#733). Les trois premiers sont les
/// trois espèces ; « Tout » ferme la rangée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Segment {
    Marks,
    Fixed,
    Shemot,
    All,
}

impl Segment {
    fn guard(self, entry: &crate::api::SummaryDto) -> bool {
        match self {
            Segment::Marks => entry.marked,
            Segment::Fixed => !entry.marked && !entry.is_name,
            Segment::All => !entry.is_name,
            Segment::Shemot => entry.is_name,
        }
    }
}

/// Le lexique groupé par initiale, comme chez l'app.
///
/// ## Ce que le groupement fait, et que la liste plate ne faisait pas
///
/// Trois cent quatre-vingts entrées à plat se parcourent en défilant. Groupées
/// par lettre, elles se **parcourent par sauts** : l'œil cherche « C », pas la
/// centième ligne. C'est ce que l'app fait, et c'est ce qui rend un lexique de
/// cette taille utilisable sans recherche.
///
/// ## Le segment par défaut n'est pas celui de l'app, et c'est une règle du site
///
/// L'app ouvre sur « Intraduisibles ». Le site ouvre sur « Tout », et le §8 bis
/// dit pourquoi :
///
/// > Le serveur rend toujours tout : c'est le rendu honnête pour qui n'a pas de
/// > JavaScript, et c'est ce qu'un moteur doit indexer.
///
/// Un filtre appliqué au rendu du serveur retirerait cinquante-cinq entrées de
/// vocabulaire fixé et tous les Shemot de la page servie. Le lecteur sans
/// JavaScript ne les verrait jamais, et aucun bouton ne les lui rendrait.
///
/// C'est le seul écart assumé avec l'app sur cet écran, et il tient à ce qui
/// les distingue : l'app est un **lecteur**, le site est aussi un **index**.
///
/// ## L'initiale se prend sur le lemme, pas sur le titre
///
/// Le titre est capitalisé — « Ahyah » —, le lemme ne l'est pas. Prendre l'un
/// ou l'autre donne la même lettre ici, mais le lemme est ce qui **ordonne**
/// la liste côté serveur : grouper sur autre chose que la clé de tri
/// produirait des sections dans le désordre dès la première divergence.
#[component]
fn ByLetter(entries: Vec<crate::api::SummaryDto>) -> impl IntoView {
    use crate::interface::design::{Group, LetterRail, Row, SectionHeader, Segments};

    let segment = RwSignal::new(Segment::All);

    let sections = Signal::derive(move || {
        // **Une table ordonnée, et non des suites consécutives.**
        //
        // Le premier jet groupait les entrées voisines de même initiale. Ça
        // suppose que la liste soit triée *sur cette initiale* — et elle ne
        // l'est pas : `ʾelohim` et `ʿolam` portent un diacritique qui les
        // range après Z, alors que `initial` les rend sous E et O.
        //
        // Le rail affichait donc « … T Y Z A E I L A E I O » — les mêmes
        // lettres deux et trois fois, chacune ouvrant une section de deux
        // entrées. Un index qui répète ses lettres n'est plus un index.
        //
        // Une `BTreeMap` range par lettre, quel que soit l'ordre d'arrivée.
        let selected = segment.get();
        let mut by_letter: std::collections::BTreeMap<char, Vec<crate::api::SummaryDto>> =
            std::collections::BTreeMap::new();
        for entry in entries.iter().filter(|e| selected.guard(e)) {
            by_letter
                .entry(initial(&entry.lemma))
                .or_default()
                .push(entry.clone());
        }
        by_letter.into_iter().collect::<Vec<_>>()
    });

    view! {
        <Segments
            name="Ce que le lexique montre"
            selected=segment
            parts=vec![
                (Segment::Marks, "Intraduisibles"),
                (Segment::Fixed, "Vocabulaire fixé"),
                (Segment::Shemot, "Shemot"),
                (Segment::All, "Tout"),
            ]
        />

        // Le rail suit le segment : filtrer ne doit pas laisser des lettres qui
        // ne mènent plus nulle part.
        {move || {
            let letters = sections.get().into_iter().map(|(l, _)| l).collect::<Vec<_>>();
            view! { <LetterRail letters /> }
        }}

        {move || {
            sections
                .get()
                .into_iter()
                .map(|(letter, entries)| {
                    view! {
                        <div id=format!("lettre-{letter}") class="mb-6 scroll-mt-6 last:mb-0">
                            <SectionHeader>{letter.to_string()}</SectionHeader>
                            // **Pas de chevron ici, et c'est une décision de
                            // liste et non de chrome.** L'app garde le chevron
                            // sur la Bible et le retire du lexique : une ligne
                            // de livre mène à un texte, une entrée de lexique
                            // ouvre une fiche *et* porte son compte.
                            //
                            // ==Le même habillage peut vouloir deux choses
                            // différentes sur deux listes ; c'est la liste qui
                            // sait, pas l'écran qui la porte.==
                            <div class="list-without-chevron">
                            <Group>
                                {entries
                                    .into_iter()
                                    .map(|entry| {
                                        let title = entry.title.clone();
                                        let hebrew = entry.hebrew.clone();
                                        let rendering = entry.rendering.clone();
                                        let name = entry.is_name;
                                        let occurrences = entry.occurrences;
                                        view! {
                                            <Row
                                                path=Some(
                                                    crate::domain::paths::entry(crate::interface::tree::current_tree(), &entry.lemma),
                                                )
                                                title=Box::new(move || {
                                                    // La teinte suit l'**espèce**, et ce
                                                    // n'est pas une décoration : c'est le
                                                    // contrat de couleurs du corpus. L'or
                                                    // promet un intraduisible, la teinte
                                                    // du Shem promet un nom propre.
                                                    //
                                                    // C'est la seule liste du site où le
                                                    // titre garde sa couleur : ici elle
                                                    // **enseigne** au lieu de signaler
                                                    // qu'on peut toucher.
                                                    view! {
                                                        // Le terme est de l'hébreu : le
                                                        // jeton (ONTBibleApp#705).
                                                        <span class=if name {
                                                            "hebrew-latin text-shem"
                                                        } else {
                                                            "hebrew-latin text-accent"
                                                        }>{title}</span>
                                                    }
                                                        .into_any()
                                                })
                                                subtitle=Box::new(move || {
                                                    (!rendering.is_empty())
                                                        .then(|| view! { <span>{rendering}</span> })
                                                        .into_any()
                                                })
                                                // **L'hébreu est la valeur, pas une suite
                                                // du titre.** Collé au lemme il s'y
                                                // soudait — « badalבְּדַל » —, et deux
                                                // écritures de sens opposés qui se
                                                // touchent ne se lisent ni l'une ni
                                                // l'autre.
                                                // **L'hébreu et le compte, dans la
                                                // même fente.** `Row` n'en a qu'une à
                                                // droite, et l'app y met les deux —
                                                // `LexiconTab.swift` les pose dans le
                                                // même `HStack`.
                                                value=Box::new(move || {
                                                    view! {
                                                        <span class="flex items-baseline gap-3">
                                                            <span
                                                                aria-hidden="true"
                                                                dir="rtl"
                                                                lang="he"
                                                                class="font-hebrew text-[1.05em]"
                                                            >
                                                                {hebrew}
                                                            </span>
                                                            // **Rien quand il vaut zéro** —
                                                            // un nom propre n'est pas compté,
                                                            // et l'app n'affiche alors rien.
                                                            // Un « 0 » dirait « jamais
                                                            // employé », ce qui est faux.
                                                            {(occurrences > 0)
                                                                .then(|| {
                                                                    view! {
                                                                        <span class="tabular-figures min-w-7 \
                                                                                     text-end text-[0.78em] \
                                                                                     text-ink-soft/70">
                                                                            {occurrences}
                                                                        </span>
                                                                    }
                                                                })}
                                                        </span>
                                                    }
                                                        .into_any()
                                                })
                                            />
                                        }
                                    })
                                    .collect_view()}
                            </Group>
                            </div>
                        </div>
                    }
                })
                .collect_view()
        }}
    }
}

/// L'initiale d'un lemme, diacritiques écartés.
///
/// Les lemmes translittérés portent des signes que l'hébreu demande et qu'un
/// index ne connaît pas — `ʾelohim`, `ʿolam`. Les laisser produirait des
/// sections d'une seule entrée, rangées après Z.
fn initial(lemma: &str) -> char {
    lemma
        .chars()
        .find(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .unwrap_or('—')
}
