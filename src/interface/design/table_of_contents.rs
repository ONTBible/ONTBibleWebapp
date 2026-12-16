use leptos::prelude::*;

use crate::domain::corpus::{BookEntry, Collection, Container, Section};
use crate::interface::design::reading_settings::register;
use crate::interface::design::{ExpandableRow, Group, Row, SectionHeader};

/// Le sommaire du corpus — les 70 livres, écrits ou non.
///
/// ## Pourquoi les livres non écrits restent
///
/// Trois livres sur soixante-dix sont traduits. Un sommaire qui ne montrerait
/// que ces trois-là serait plus flatteur et moins vrai : il laisserait croire
/// que le corpus tient en trois livres, et il effacerait ce que le projet est
/// réellement — un chantier dont on voit le plan entier dès la première visite.
///
/// L'ampleur **est** le propos. Elle se lit d'un coup d'œil : quelques titres
/// en or au milieu de soixante-sept en encre atténuée.
///
/// Ils ne sont donc ni cachés, ni grisés jusqu'à l'illisible — l'encre douce
/// tient 6,5:1, au-delà du seuil AA. Ce qui les distingue est qu'ils ne sont
/// pas cliquables : un lien qui ne mène nulle part est la seule chose qu'un
/// sommaire ne doit pas faire.
/// ## Pourquoi les conteneurs apparaissent
///
/// Chaque livre portait déjà son conteneur — `eduyot`, `trei-asar`, les deux
/// `igerot` — et **rien ne l'affichait**. Les vingt-et-une *Igerot* se lisaient
/// comme une liste plate, alors que leur ordre porte un argument.
///
/// L'une de ces coupures n'est pas un rangement. `corpus-order.md` la nomme
/// *pivot herméneutique* : le **Ḥurban**, la destruction du Second Temple en
/// 70. Les lettres d'avant parlent du Temple au présent — *Igeret HaIvrim* est
/// « le dernier mot du *Bayit* vivant » ; trois numéros plus loin, il n'existe
/// plus.
///
/// D'où deux traitements distincts, et c'est délibéré : un simple intertitre
/// pour ce qui **regroupe**, une césure marquée pour ce qui **fracture**. Une
/// césure partout ne marquerait plus rien.
/// ## Le gabarit est celui de l'app depuis le 29 septembre 2026
///
/// Le sommaire composait une **édition** : un grand titre d'ensemble avec le
/// signe de la montagne, un intertitre de section, puis des lignes à plat avec
/// le nom hébreu à droite. L'app compose une **liste** : un en-tête de section
/// sur deux lignes, puis une carte arrondie où chaque ligne porte son chevron.
///
/// L'auteur a comparé les deux écrans et tranché : « je veux aussi une copie de
/// l'UI ». Ce qui suit emploie donc `grouped_list`, et ce qui a disparu est
/// une décision, pas un oubli :
///
/// - **le paragraphe d'introduction** — une liste s'ouvre, elle ne s'introduit
///   pas. Il vivait sur la page, pas dans ce composant ;
/// - **le signe de la montagne** devant chaque ensemble — il faisait de
///   l'en-tête un titre d'affiche, là où l'app en fait un repère ;
/// - **le nom hébreu à droite de chaque ligne** — il tenait la place de la
///   valeur, qui chez l'app porte l'avancement. Il passe sous le titre, avec le
///   second nom.
/// ## Il liste des **parties**, pas des livres — depuis le 29 septembre 2026
///
/// L'app navigue en quatre temps : la Bible, une section, un livre, une unité.
/// Le site en avait trois — soixante-dix livres posés d'un coup, groupés par
/// intertitres.
///
/// La différence n'est pas de mise en page, c'est de **nature**. L'app présente
/// les sections comme des destinations, avec leur avancement en regard :
/// « Torah 1/6 », « Nevi'im 0/20 ». On choisit un rayon, puis un livre. Le site
/// demandait de balayer soixante-dix entrées pour trouver les six qui ont du
/// texte — et il le demandait sur la **première page** de la liseuse.
///
/// Cet écart ne se voyait dans aucune comparaison de jetons. Il a fallu mettre
/// les deux écrans côte à côte, ce que l'auteur avait demandé : *« passe ton
/// temps à faire des comparaisons des screens »*.
/// ## Et l'édition déplie tout — le 2 octobre 2026
///
/// L'auteur a tranché une seconde fois, après avoir vu le sommaire restylé :
/// *« et du coup finalement liste tous les livres comme sur la prod »*.
///
/// Les deux arbres ne listent donc pas la même chose, et c'est cohérent avec ce
/// qui les sépare :
///
/// - **l'app navigue en quatre temps** — la Bible, une partie, un livre, une
///   unité. C'est la forme d'un écran qu'on parcourt au pouce : une liste courte
///   où l'avancement se lit en regard, « Torah 1/6 » ;
/// - **l'édition est une table des matières.** Elle tient sur une page qu'on
///   déroule, montre les soixante-dix livres d'un coup, et c'est **l'ampleur qui
///   est le propos** — quelques titres en or au milieu de soixante-sept en encre
///   atténuée disent l'état du chantier sans une phrase.
///
/// ==Un sommaire d'application cache pour qu'on choisisse vite ; un sommaire
/// d'édition montre pour qu'on mesure.== Le même contenu, et deux gestes
/// différents.
///
/// La page d'une partie reste servie sous les deux arbres : plus rien n'y mène
/// depuis l'édition, mais un lien déjà partagé continue d'ouvrir quelque chose.
#[component]
pub fn TableOfContents(collections: Vec<Collection>) -> impl IntoView {
    let edition = crate::interface::tree::under_edition();

    collections
        .into_iter()
        .map(|collection| {
            let heading = title_of(collection.title.clone(), None, collection.french.clone());
            let (ont, french, gloss) = (collection.title, collection.french, collection.gloss);
            let sections = collection.sections;
            view! {
                <section class="corpus-collection mb-8 last:mb-0">
                    <SectionHeader collection=true gloss=Box::new(move || {
                        second_name(ont, None, french, gloss, "").into_any()
                    })>{heading}</SectionHeader>
                    {if edition {
                        sections
                            .into_iter()
                            .map(expanded_shelf)
                            .collect_view()
                            .into_any()
                    } else {
                        view! {
                            <Group>
                                {sections.into_iter().map(part_row).collect_view()}
                            </Group>
                        }
                            .into_any()
                    }}
                </section>
            }
        })
        .collect_view()
}

/// Une partie, dépliée — son intertitre, puis tous ses livres.
///
/// L'intertitre est un `<h3>` en capitales espacées et en or, comme `main` :
/// c'est la forme que le site réserve à ce qui **range** sans être une
/// destination. Il n'est pas cliquable, et c'est juste — la partie n'a plus de
/// page à ouvrir depuis ici, puisque ses livres sont déjà là.
///
/// Les livres passent par [`summary_row`], la même fonction que la page
/// d'une partie : les en-têtes de conteneur et la césure du *Ḥurban* viennent
/// avec, sans qu'on ait à les redire.
fn expanded_shelf(section: Section) -> AnyView {
    let heading = title_of(section.title.clone(), None, section.french.clone());
    let second = second_name(
        section.title.clone(),
        None,
        section.french.clone(),
        section.gloss.clone(),
        "mb-5",
    );

    view! {
        <div class="mb-12 last:mb-0">
            <h3 class="mb-1 text-sm uppercase tracking-caps text-accent">{heading}</h3>
            {second}
            <Group>
                {lay_out(section).into_iter().map(summary_row).collect_view()}
            </Group>
        </div>
    }
    .into_any()
}

/// Une partie du corpus, en une ligne.
///
/// **L'avancement est la valeur de droite**, comme chez l'app — « 1/6 ». C'est
/// ce que le chapeau du sommaire disait en prose (« les titres se lisent, les
/// autres attendent ») et que la forme dit mieux : un lecteur voit d'un coup
/// où il y a du texte, sans lire une ligne.
/// Une partie du corpus, qui se déplie sur ses livres — comme l'app.
///
/// Elle menait à `/partie/<id>`, en croyant suivre une app qui « navigue en
/// quatre temps ». L'app ne navigue pas : son `DisclosureGroup` déplie sur
/// place (`BibleTab.swift`, branche iOS). Relevé dans son code le 10 décembre
/// 2026 et arbitré par l'auteur. La page de partie reste servie pour les liens
/// déjà partagés.
///
/// Une partie sans aucun livre écrit se déplie quand même : son plan est le
/// propos — « l'ampleur *est* le propos ».
fn part_row(section: Section) -> AnyView {
    let heading = title_of(section.title.clone(), None, section.french.clone());
    let written = section.books.iter().filter(|l| l.written).count();
    let total = section.books.len();
    let second = second_name(
        section.title.clone(),
        None,
        section.french.clone(),
        section.gloss.clone(),
        "",
    );
    let books = lay_out(section);

    view! {
        <ExpandableRow
            names=true
            title=Box::new(move || view! { {heading} }.into_any())
            subtitle=Box::new(move || second.into_any())
            value=Box::new(move || {
                view! { <span class="tabular-figures">{written} "/" {total}</span> }.into_any()
            })
        >
            {books.into_iter().map(summary_row).collect_view()}
        </ExpandableRow>
    }
    .into_any()
}

/// Les livres d'une partie — l'étage que `Part` rend.
///
/// Il reprend les en-têtes de conteneur du sommaire d'origine : c'est ici
/// qu'ils comptent, puisque c'est ici que les livres se lisent. Le *Ḥurban* et
/// sa césure vivent dans une partie, pas sur la première page.
#[component]
pub fn PartTableOfContents(section: Section) -> impl IntoView {
    view! {
        <Group>
            {lay_out(section).into_iter().map(summary_row).collect_view()}
        </Group>
    }
}

/// Une entrée du sommaire — un livre, ou l'en-tête du conteneur qui s'ouvre.
fn summary_row(element: Element) -> AnyView {
    let book = match element {
        Element::Header(c) => return header(c).into_any(),
        Element::Book(l) => l,
    };

    // **Sous l'app, la rangée de `BookRow`.** Le rang, le titre en italique,
    // « 495 v. » ou « à venir » — et pas de nom hébreu : l'app n'en met pas
    // dans ses listes. Arbitré par l'auteur le 10 décembre 2026, devant les
    // deux iPad côte à côte. L'édition garde sa ligne, hébreu compris.
    if !crate::interface::tree::under_edition() {
        return app_book_row(book);
    }

    let name = title_of(book.title.clone(), book.short.clone(), book.french.clone());
    let hebrew = book.hebrew.clone();
    let second = second_name(
        book.title.clone(),
        book.short.clone(),
        book.french.clone(),
        book.gloss.clone(),
        "",
    );

    view! {
        <Row
            names=true
            path=book.written.then(|| crate::domain::paths::book(crate::interface::tree::current_tree(), &book.id))
            title=Box::new(move || {
                view! {
                    {name}
                    // Le nom hébreu double le titre latin : un lecteur d'écran
                    // le prononcerait deux fois.
                    //
                    // **`ml-` et non `ms-`, et c'est le piège du `dir`.** Une
                    // marge logique se résout dans la direction de **l'élément
                    // qui la porte** : sur un `span` en `rtl`, `margin-inline-
                    // start` est à **droite**. L'écart se posait donc après le
                    // mot hébreu, et le titre latin s'y soudait —
                    // « Bereshitבְּרֵאשִׁית », exactement le défaut que le §8 bis
                    // raconte pour le lexique.
                    //
                    // ==Une propriété logique dans un îlot bidirectionnel
                    // s'inverse par rapport à la ligne qui le contient.== Ici on
                    // veut un écart du côté du texte latin, donc du côté
                    // physique gauche, donc une propriété physique.
                    <span
                        aria-hidden="true"
                        dir="rtl"
                        lang="he"
                        class="ml-2.5 font-hebrew text-[0.9em] font-normal text-ink-soft"
                    >
                        {hebrew}
                    </span>
                }
                    .into_any()
            })
            subtitle=Box::new(move || second.into_any())
        />
    }
    .into_any()
}

/// Ce que le sommaire pose l'un après l'autre : un livre, ou l'en-tête du
/// conteneur qui s'ouvre.
enum Element {
    Header(Container),
    Book(BookEntry),
}

/// Intercale les en-têtes de conteneur dans la suite des livres.
///
/// L'ordre vient des **livres**, jamais de la liste des conteneurs : c'est le
/// corpus qui décide où tombe une coupure. Un conteneur déclaré mais dont
/// aucun livre ne se réclame n'apparaît donc pas, et un identifiant porté par
/// un livre sans déclaration ne fait qu'être ignoré — un sommaire qui refuse
/// de se rendre pour un ornement coûterait plus au lecteur qu'il ne lui donne.
fn lay_out(section: Section) -> Vec<Element> {
    let containers = section.containers;
    let mut items = Vec::new();
    let mut current: Option<String> = None;
    for book in section.books {
        if book.container != current {
            current = book.container.clone();
            if let Some(id) = &current {
                if let Some(c) = containers.iter().find(|c| &c.id == id) {
                    items.push(Element::Header(c.clone()));
                }
            }
        }
        items.push(Element::Book(book));
    }
    items
}

/// L'en-tête d'un conteneur, et sa césure quand il en a une.
///
/// **Deux poids, deux traitements.** Un conteneur qui regroupe reçoit un
/// intertitre discret ; celui qui fracture reçoit d'abord un filet appuyé et
/// la ligne qui dit ce que la fracture change pour lire. C'est la seule chose
/// qui distingue *Trei Asar* — douze livres rangés ensemble — du *Ḥurban*, où
/// le monde du texte a cessé d'exister entre deux lignes.
fn header(c: Container) -> impl IntoView {
    let heading = title_of(c.title.clone(), None, c.french.clone());
    let divider = c.divider.map(|text| {
        view! {
            // **Le filet est en or, et c'est un revirement.**
            //
            // Il a d'abord été posé en accentuation, au motif que l'or dit
            // l'intraduisible partout ailleurs et qu'une règle horizontale n'en
            // est pas un. L'argument était juste sur le mot, faux sur la page :
            // l'accentuation est une couleur *de texte*, et un filet bordeaux
            // au milieu d'un sommaire se lit comme une alerte — quelque chose
            // ne va pas —, alors qu'il annonce une charnière.
            //
            // L'or est la couleur de direction artistique du projet, celle des
            // filets et des cadres. C'est ce que le lecteur y attend.
            <div class="mt-10 mb-8 flex flex-col gap-3 border-t-2 border-gold/70 pt-6">
                <p class="m-0 max-w-prose text-[0.92em] italic text-ink-soft">{text}</p>
            </div>
        }
    });

    view! {
        <li class="list-none border-0">
            {divider}
            <p class="m-0 mt-6 mb-1 text-xs uppercase tracking-caps text-ink-soft first:mt-0">
                {heading}
            </p>
            // Le registre vaut ici comme ailleurs.
            //
            // Cette ligne écrivait `{c.francais}` en dur, donc un lecteur qui
            // avait choisi la glose la voyait partout — sections, livres — sauf
            // sur *Trei Asar* et le *Ḥurban*. Un réglage qui s'applique presque
            // partout est pire qu'un réglage absent : on le croit cassé, et l'on
            // ne sait pas où.
            //
            // Relevé par la session Android, qui comparait les deux écrans pour
            // un défaut voisin de son côté. Elle ne s'est pas prononcée — « c'est
            // ton dépôt, je signale seulement » — et elle a bien fait : la glose
            // d'un conteneur est facultative, donc l'écart ne se voyait que sur
            // ceux qui en ont une.
            {second_name(c.title, None, c.french, c.gloss, "mb-2")}
        </li>
    }
}

/// Le titre d'un livre ou d'une section, dans le registre du lecteur — voir
/// [`Register::title`](crate::domain::register::Register::title).
///
/// `short` is the vault's short name of a **book**; a section has none, and
/// passes `None`.
fn title_of(
    ont: String,
    short: Option<String>,
    french: String,
) -> impl Fn() -> AnyView + Send + Sync + 'static {
    let register = register();
    move || {
        let register = register.get();
        let text = register.book_title(&ont, short.as_deref(), &french);
        // Le nom ONT est de l'hébreu : le jeton, partout (ONTBibleApp#705).
        // Un nom français reçu reste droit, dans la fonte de sa ligne.
        let hebrew = !register.french_is_title(&french);
        view! { <span class=("hebrew-latin", hebrew)>{text}</span> }.into_any()
    }
}

/// Le nom sous le titre, dans le registre du lecteur — voir
/// [`Register::subtitle`](crate::domain::register::Register::subtitle).
///
/// **Le français par défaut**, parce qu'un lecteur qui arrive doit pouvoir se
/// repérer avec les mots qu'il connaît. En glose, il lit ce que le nom ONT
/// veut dire — et l'écart entre les deux est ce que le projet montre : *torah*,
/// l'instruction qui vise, est devenue *nomos*, le code qui contraint.
///
/// Quand le français reçu est en titre, le second nom est le nom ONT — de
/// l'hébreu, donc le jeton, pour un livre comme pour une section ou un mode
/// (`ONTUI.nom(.legende, hebreu: francaisEnTitre)`, ONTBibleApp#705).
fn second_name(
    ont: String,
    short: Option<String>,
    french: String,
    gloss: Option<String>,
    margin: &'static str,
) -> impl IntoView {
    let register = register();
    move || {
        let register = register.get();
        let text = register.book_subtitle(&ont, short.as_deref(), &french, gloss.as_deref())?;
        let hebrew = register.french_is_title(&french);
        Some(view! {
            <p
                class=format!("secondary-name m-0 text-[0.82em] text-ink-soft/70 {margin}")
                class=("hebrew-latin", hebrew)
            >
                {text}
            </p>
        })
    }
}

/// Tout nom de livre ou de section passe par le registre.
///
/// ## Pourquoi un test, et pas une relecture
///
/// Le défaut qu'il garde était invisible : l'en-tête d'un conteneur écrivait
/// `{c.francais}` en dur, si bien que le registre s'appliquait aux sections, aux
/// livres, aux unités — **et pas là**. Un réglage qui vaut presque partout est
/// pire qu'un réglage absent : on le croit cassé, et l'on ne sait pas où.
///
/// Il a fallu qu'une session voisine compare deux écrans pour un défaut voisin
/// de son côté. Personne ne l'aurait vu en relisant ce fichier — la ligne est
/// juste, elle affiche bien un nom français, et rien n'y manque *en apparence*.
///
/// Le test cherche donc la **forme** du défaut plutôt que le cas : un champ
/// `french` ou `title` interpolé dans une vue sans passer par les deux
/// fonctions qui décident, `title_of` et `second_name`.
///
/// ## Il ne pouvait plus rougir, du 10 au 10 décembre 2026
///
/// Le renommage en anglais a changé `.francais` en `.french` et `sous_titre`
/// en `subtitle` dans le code, pas dans les deux chaînes que ce test cherchait.
/// Il passait donc, et ne regardait plus rien. Relevé en portant le français
/// reçu en titre, quand le registre a reçu sa seconde moitié.
#[cfg(all(test, feature = "ssr"))]
mod tests {
    /// Les lignes qui peignent un nom sans passer par le registre.
    fn raw_names(source: &str) -> Vec<&str> {
        source
            .lines()
            .map(str::trim)
            .filter(|line| !line.starts_with("//"))
            .filter(|line| line.contains(".french}") || line.contains(".title}"))
            .collect()
    }

    /// Aucun `french` ni `title` n'est peint directement dans une vue de ce
    /// module.
    #[test]
    fn registry_cannot_be_bypassed() {
        // Le module de tests est écarté : il **cite** le défaut pour
        // l'expliquer, et un test qui se détecte lui-même n'échoue que sur sa
        // propre prose. C'est le piège de tout relevé qui lit sa propre source.
        let full = include_str!("table_of_contents.rs");
        let source = full
            .split_once("#[cfg(all(test")
            .map(|(before, _)| before)
            .unwrap_or(full);

        let faults = raw_names(source);
        assert!(
            faults.is_empty(),
            "un nom est peint sans passer par `title_of` ou `second_name`, donc \
             sans le registre — le lecteur verra à cet endroit un autre nom que \
             partout ailleurs :\n  {}",
            faults.join("\n  ")
        );
    }

    /// La garde rougit sur le défaut d'origine — sinon elle se tairait encore,
    /// comme elle s'est tue après le renommage.
    #[test]
    fn the_guard_catches_the_original_fault() {
        let fault = "            <p>\n                {c.french}\n            </p>";
        assert_eq!(raw_names(fault), vec!["{c.french}"]);
        assert_eq!(
            raw_names("// {c.title} cité dans un commentaire"),
            Vec::<&str>::new()
        );
    }
}

/// La rangée d'un livre, comme `BookRow` dans `BibleTab.swift`.
fn app_book_row(book: BookEntry) -> AnyView {
    let rank = book.rank;
    let name = title_of(book.title.clone(), book.short.clone(), book.french.clone());
    let upright = {
        let register = register();
        let french = book.french.clone();
        move || register.get().french_is_title(&french)
    };
    let verses = book.verses;
    let written = book.written;
    let second = second_name(
        book.title.clone(),
        book.short.clone(),
        book.french.clone(),
        book.gloss.clone(),
        "",
    );

    view! {
        <Row
            names=true
            wrap=true
            path=written.then(|| crate::domain::paths::book(crate::interface::tree::current_tree(), &book.id))
            title=Box::new(move || {
                view! {
                    // `book-empty` : le livre recule en entier, comme chez l'app
                    // (`book.empty ? .secondary : .primary`). Demandé par
                    // l'auteur : « les livres vides sont un peu grisés ».
                    <span class="book-row" class=("empty-book", !written)>{rank}</span>
                    // Un titre français passe en romain : l'italique est celui
                    // de la translittération (`BookRow`,
                    // `.italic(!frenchIsTitle)`).
                    <span class=("received-title", upright)>{name}</span>
                }
                    .into_any()
            })
            subtitle=Box::new(move || second.into_any())
            value=Box::new(move || {
                if written {
                    view! { <span class="tabular-figures">{verses} " v."</span> }.into_any()
                } else {
                    view! { <span class="upcoming">"à venir"</span> }.into_any()
                }
            })
        />
    }
    .into_any()
}
