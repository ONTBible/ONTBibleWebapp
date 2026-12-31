use leptos::prelude::*;

use crate::domain::lang::{localize, Lang};
use crate::interface::design::verse::composer;
use leptos_meta::{Link, Meta, Title};

use crate::interface::design::image;

/// L'origine publique du site.
///
/// Les adresses canoniques et Open Graph doivent être **absolues** : une
/// messagerie qui prépare un aperçu ne connaît pas le chemin d'où vient la
/// page, elle ne connaît que ce qu'on lui donne.
pub const ORIGIN: &str = "https://ontbible.com";

/// Les pages du site, pour le plan de site.
///
/// Cette liste est **la** source des pages **fixes** : `main.rs` la lit pour
/// composer `/sitemap.xml`. Quand une route s'ajoute dans `app.rs`, elle
/// s'ajoute ici — sinon un moteur ne la trouvera jamais, et rien ne le
/// signalera.
///
/// Les pages du corpus et du lexique n'y sont pas, et ne doivent pas y être :
/// elles sont calculées depuis le pipeline au démarrage du serveur. Les écrire
/// ici les figerait au premier livre traduit.
///
/// La page d'erreur n'y figure pas : elle porte un `noindex`. Celle de l'auteur
/// non plus : sa route est retirée jusqu'à sa relecture.
pub const PAGES: &[&str] = &[
    // ── Hors des arbres ──────────────────────────────────────────────────
    //
    // Ces pages n'ont pas de jumelle : elles ne montrent pas de corpus, et
    // aucun habillage ne les regarde.
    "/fr",
    "/fr/why",
    "/fr/what-ont-is-not",
    "/fr/app",
    "/fr/updates",
    "/fr/accessibility",
    "/fr/support",
    "/fr/privacy",
    "/fr/terms",
];

/// Les pages fixes d'un arbre — celles que le plan du site déclare.
///
/// **Seul l'arbre canonique est déclaré**, et c'est la raison d'être du
/// canonique : deux adresses pour un même texte font du contenu dupliqué, les
/// moteurs choisissent eux-mêmes laquelle montrer, et la réputation des liens
/// entrants se coupe en deux.
///
/// Les pages de l'autre arbre restent servies et navigables — elles ne sont
/// simplement pas annoncées. ==Ne pas déclarer une page n'est pas la cacher :
/// c'est dire laquelle de ses deux adresses fait foi.==
///
/// Le compte n'y est pas : on n'indexe pas une page qui ne montre rien à qui
/// n'est pas connecté.
pub fn tree_pages(tree: crate::domain::reading::Tree) -> Vec<String> {
    use crate::domain::paths as c;
    vec![
        c::bible(tree),
        c::qahal(tree),
        c::chuqqot(tree),
        c::lexicon(tree),
        c::pronunciation(tree),
        c::search(tree),
    ]
}

/// L'identifiant App Store de l'app iOS, quand elle en a un.
///
/// ## À quoi il sert
///
/// Il allume la **bannière d'app** de Safari sur iPhone et iPad : le bandeau
/// qui se pose en haut de la page avec l'icône, le nom, et un bouton
/// « OUVRIR » — « VOIR » si l'app n'est pas installée, auquel cas il mène à
/// l'App Store. C'est Safari qui la dessine ; le site ne fait que la déclarer.
///
/// ## D'où il vient
///
/// De la page « Informations sur l'app » d'App Store Connect, champ `Apple ID`.
/// Il est attribué à la **création de la fiche**, bien avant toute publication —
/// c'est pourquoi la bannière peut exister avant que l'app ne soit sur l'App
/// Store : elle mènera alors à une page « bientôt disponible ».
///
/// Tant qu'il vaut `None`, la balise n'est pas écrite. Une bannière déclarée
/// avec un identifiant faux ne produit rien de visible, mais elle laisse croire
/// que le travail est fait.
///
/// ## Pourquoi il est resté `None` pendant toute la bêta
///
/// L'identifiant existait depuis le premier jour — il naît avec la fiche — et
/// la bannière fonctionnait donc déjà. C'était le problème : elle menait à une
/// fiche App Store qui ne répondait pas, en haut de **toutes** les pages du
/// site, sur le seul appareil où l'app compte.
///
/// Et elle ne sait pas mener ailleurs. `apple-itunes-app` ne prend qu'un
/// `app-id` d'App Store ; TestFlight n'a aucune balise équivalente, aucun
/// bandeau que Safari saurait dessiner. La bêta se rejoignait par un lien ou
/// par un QR, sur `/fr/l-app`, et par rien d'autre.
///
/// Elle est allumée depuis le 18 août 2026, jour où Apple a approuvé la 1.0, et
/// en même temps que `pages::application::PUBLISHED` : les deux disent la même
/// chose, et laisser l'une en arrière rendrait le site incohérent avec
/// lui-même.
///
/// ## Ce qu'elle ne fait pas
///
/// Elle ne remplace pas les **liens universels** — voir
/// [`crate::interface::association`]. Ceux-là ouvrent l'app *directement*, sans
/// bandeau, sur les seuls chemins `/fr/webapp/*`. La bannière, elle, s'adresse
/// surtout à qui n'a pas encore l'app : c'est le chemin d'acquisition, pas
/// celui du lien partagé.
///
/// Et elle n'existe que dans Safari sur iOS et iPadOS. Sur macOS, le bandeau
/// « Ouvrir dans la web app » que propose Safari relève d'une autre mécanique —
/// le lecteur a lui-même ajouté le site au Dock, et aucune balise ne la
/// déclenche.
pub const APP_STORE_ID: Option<&str> = Some("6801192372");

/// Les métadonnées d'une page.
///
/// Un seul endroit pour le titre, la description, le lien canonique et les
/// balises d'aperçu. Écrites page par page, elles finiraient dépareillées —
/// et une page sans aperçu partagée dans une conversation ne montre rien.
///
/// Le `hreflang` annonce le français et le désigne comme défaut. Le jour d'une
/// édition anglaise, c'est ici qu'une seconde ligne apparaîtra, et nulle part
/// ailleurs.
#[component]
pub fn Head(
    /// Le titre de la page, sans le nom du site — il est ajouté ici.
    #[prop(into)]
    title: String,
    /// Ce que montrent un moteur de recherche et l'aperçu d'une messagerie.
    #[prop(into)]
    description: String,
    /// Le chemin de la page, à partir de la racine — « /fr/l-auteur ».
    #[prop(into)]
    path: String,
    /// Ce que le bandeau Safari passe à l'app quand on touche « OUVRIR ».
    ///
    /// **Le canonique ne convient pas**, et c'est le troisième endroit où ce
    /// défaut s'est logé le 9 décembre 2026. `app-argument` est remis tel quel
    /// au routeur de l'app, qui exige « lire » en second segment
    /// (`Router.swift:469`) : une adresse canonique y est refusée, et le
    /// lecteur obtient l'app ouverte **sur rien**.
    ///
    /// ==Un bouton d'Apple qui ne mène nulle part se lit comme une app
    /// cassée, pas comme un lien mal formé== — et il est dessiné par Safari,
    /// donc on ne peut ni l'expliquer ni l'éteindre à cet endroit.
    ///
    /// Les pages de passage y posent la forme partageable ; les autres n'ont
    /// rien à offrir de précis, et le canonique leur suffit — l'app s'ouvrira
    /// là où elle en était, ce qui est exact pour une page qui n'est pas un
    /// passage.
    #[prop(into, optional)]
    app_argument: Option<String>,
    /// La page se retire des index — et c'est **ici** que ça se décide.
    ///
    /// ## Deux balises qui se contredisent, pendant douze jours
    ///
    /// Sept pages posaient leur propre `<Meta name="robots">` juste après ce
    /// composant, qui en émettait déjà une. Le document servi en portait donc
    /// **deux**, dont l'une disait `index` et l'autre `noindex` — mesuré le
    /// 10 décembre 2026 sur `/admin` et sur « Livre introuvable ».
    ///
    /// Google tranche en faveur de la plus restrictive, donc le référencement
    /// était couvert. Ce qui ne l'était pas est tout le reste : un robot qui
    /// lit la première et s'arrête, un outil d'audit, un relevé à la main.
    ///
    /// ==Une garde qui tient par une règle d'arbitrage plutôt que par
    /// construction tient jusqu'au jour où quelqu'un lit la première valeur.==
    ///
    /// Le défaut datait du 28 novembre, où trois pages d'absence ont reçu leur
    /// `noindex` — et il a été trouvé par une session voisine qui regardait
    /// `/admin`, c'est-à-dire la huitième. Elle l'a relevé sur sa page ; il
    /// était partout.
    #[prop(optional)]
    no_index: bool,
) -> impl IntoView {
    // Le suffixe n'est ajouté qu'aux pages qui ne portent pas déjà le nom.
    //
    // L'accueil le porte, parce que son titre est une **phrase** et non une
    // étiquette : « La Bible ONT » seul faisait douze caractères sur les
    // soixante qu'un moteur affiche, et aucun des mots qu'on tape pour trouver
    // ce projet. Un titre qui ne contient pas la requête ne dit pas au lecteur
    // que le résultat est pour lui, même quand il l'est.
    //
    // Le test porte sur le **début** et non sur l'égalité : une page qui
    // s'annonce déjà comme La Bible ONT n'a pas à le redire, quelle que soit
    // la suite de sa phrase.
    // The interface language decides the site's name in the title (« ONT
    // Bible » under `/en/`), the locale and the alternates — 24 December 2026.
    let lang = crate::interface::lang::current_lang();
    let site_name = lang.app_name();
    let full = if title.starts_with(site_name) {
        title.clone()
    } else {
        format!("{title} — {site_name}")
    };

    // Le titre et la description sont du **français**, donc ils prennent la
    // composition du site.
    //
    // Le §8 bis pose la règle pour le corpus, et le §8 octies l'a apprise à ses
    // dépens : le titre d'une fiche est devenu « bara (hébreu) : orchestrer »,
    // avec une espace ordinaire devant le deux-points. `verifier-composition.py`
    // l'a refusé, et il avait raison — une espace ordinaire est un point de
    // coupure, donc un navigateur peut renvoyer le deux-points à la ligne
    // suivante dans un onglet étroit, et un moteur peut le faire dans un
    // résultat.
    //
    // La règle est posée **ici** plutôt que dans chaque page, pour la même
    // raison qu'elle l'est dans `Verse` plutôt que dans chaque appelant :
    // une règle typographique qu'il faut penser à appliquer est une règle qui
    // manquera quelque part. `composer` est la seule qui existe, et c'est ce
    // qui la garde vraie.
    let full = composer(&full);
    let description = composer(&description);
    // **Le canonique ramène à l'arbre officiel.** Une page servie sous
    // `/fr/webapp/…` déclare `/fr/liseuse/…` : sans quoi les moteurs voient
    // deux adresses pour un même texte et tranchent eux-mêmes.
    //
    // **On the page's own host** since 23 December 2026: the webapp's pages
    // declare `app.ontbible.com`, the showcase's `ontbible.com`
    // (`domain::hosts`). A canonical that names an address answering 308 is
    // one the engines must second-guess.
    //
    // **In the page's language**: `/en/why` is its own page, with its own
    // canonical, and the alternates below tie the seven together. Pages pass
    // their path under `/fr` (`domain::lang`); it is moved here.
    let french_canonical = crate::domain::paths::canonical(&path);
    let canonical = crate::domain::hosts::absolute(&localize(&french_canonical, lang));
    // One alternate per **published** language, and `x-default` on French —
    // the corpus's language. A language not yet translated is no alternate of
    // anything: it would send a Spanish reader to a page in French.
    let alternates = Lang::ALL
        .into_iter()
        .filter(|other| other.published())
        .map(|other| {
            let href = crate::domain::hosts::absolute(&localize(&french_canonical, other));
            view! { <Link rel="alternate" hreflang=other.tag() href=href /> }
        })
        .collect_view();
    let default_alternate = crate::domain::hosts::absolute(&french_canonical);
    let other_locales = Lang::ALL
        .into_iter()
        .filter(|other| other.published() && *other != lang)
        .map(|other| view! { <Meta property="og:locale:alternate" content=other.og_locale() /> })
        .collect_view();
    // An unpublished language is never indexed, whatever the page says.
    let no_index = no_index || !lang.published();

    // La bannière d'app, quand l'identifiant est connu.
    //
    // `app-argument` porte l'adresse de la page **courante**, pas la racine :
    // c'est elle que l'app reçoit à l'ouverture. Sans elle, quelqu'un qui lit
    // un passage et tape « OUVRIR » se retrouve sur l'écran d'accueil de l'app,
    // et doit retrouver seul l'endroit d'où il vient.
    let banner = APP_STORE_ID.map(|id| {
        view! {
            <Meta
                name="apple-itunes-app"
                content=format!(
                    "app-id={id}, app-argument={}",
                    app_argument.clone().unwrap_or_else(|| canonical.clone())
                )
            />
        }
    });

    view! {
        <Title text=full.clone() />
        <Meta name="description" content=description.clone() />
        <Link rel="canonical" href=canonical.clone() />
        {banner}

        {alternates}
        <Link rel="alternate" hreflang="x-default" href=default_alternate />

        // **Une seule balise, et c'est la raison d'être de `no_index`.**
        //
        // `follow` dans les deux cas : une page retirée des index garde des
        // liens qui mènent ailleurs, et `nofollow` dirait quelque chose de faux
        // à leur sujet.
        {if no_index {
            view! { <Meta name="robots" content="noindex, follow" /> }
        } else {
            view! { <Meta name="robots" content="index, follow, max-image-preview:large" /> }
        }}

        <Meta property="og:type" content="website" />
        <Meta property="og:site_name" content=site_name />
        <Meta property="og:locale" content=lang.og_locale() />
        {other_locales}
        <Meta property="og:url" content=canonical />
        <Meta property="og:title" content=full.clone() />
        <Meta property="og:description" content=description.clone() />
        // 1200 × 630, le format qu'attendent les messageries, et jamais un
        // SVG : aucune ne rend un vecteur. Le temple vu de loin, tel que
        // l'accueil s'ouvre, sans ses boutons (Gloire, 25 décembre 2026) —
        // une image du site lui-même, `scripts/temple-preview.py`. En JPEG :
        // 70 Ko là où le même cadre pèse 870 Ko en PNG, et certaines
        // messageries laissent tomber un aperçu trop lourd.
        <Meta property="og:image" content=format!("{ORIGIN}{}", image("temple-preview.jpg")) />
        <Meta property="og:image:type" content="image/jpeg" />
        <Meta property="og:image:width" content="1200" />
        <Meta property="og:image:height" content="630" />
        <Meta
            property="og:image:alt"
            content="Le Temple de nuit, le feu de l'autel allumé devant sa porte. Le cosmos hébreu n'est pas une usine. C'est un Temple."
        />

        <Meta name="twitter:card" content="summary_large_image" />
        <Meta name="twitter:image" content=format!("{ORIGIN}{}", image("temple-preview.jpg")) />
        <Meta name="twitter:title" content=full />
        <Meta name="twitter:description" content=description />
    }
}

/// Un titre et une description tiennent dans ce qu'un moteur affiche.
///
/// ## Pourquoi c'est un test et non une consigne
///
/// Un dépassement ne casse rien. La page s'affiche, se partage, s'indexe — elle
/// est seulement **coupée** dans les résultats, au milieu d'un mot, et ce qui
/// tombe est toujours la fin : c'est-à-dire l'argument, puisqu'on écrit
/// l'essentiel en dernier.
///
/// La page « Le pourquoi » portait trois cent soixante-sept signes de
/// description. La Septante et l'hellénisation — ce que la page démontre — ne
/// sont jamais arrivées à l'écran de personne. Rien ne le signalait, et
/// personne ne relit une balise qu'aucun écran ne montre.
///
/// ## Les bornes, et d'où elles viennent
///
/// Google coupe autour de **six cents pixels**, pas à un nombre de signes — la
/// mesure exacte dépend de la fonte et des lettres. Soixante signes de titre et
/// cent soixante de description sont les seuils que la profession retient, et
/// ils sont pris ici comme des **maxima** : on ne cherche pas à les atteindre.
///
/// Le titre est mesuré **suffixe compris**, puisque c'est la chaîne entière qui
/// s'affiche. C'est ce qui a fait retirer « et pourquoi elle change tout » d'un
/// titre qui, seul, paraissait court.
///
/// Le test ne voit que les littéraux. Les descriptions composées — celles d'un
/// passage, d'un livre, d'une fiche — passent par `truncate`, qui borne à deux
/// cents signes ; c'est leur garde à elles, et elle vit dans leur code.
#[cfg(all(test, feature = "ssr"))]
mod tests {
    /// **`/fr/accessibilite` ne peut plus être renommée.**
    ///
    /// Son adresse est écrite **hors de ce dépôt** : la chaîne de publication de
    /// l'app la porte en constante — `ADRESSE` dans
    /// `.github/scripts/accessibilite.py` — et la pose dans le champ
    /// *Accessibility URL* de la fiche App Store, qu'Apple affiche
    /// publiquement.
    ///
    /// ## Pourquoi une épreuve et pas une ligne de journal
    ///
    /// Parce que cette rupture **ne casse rien ici**. Renommer la route
    /// laisserait la CI verte, le site servir, les gardes passer — et la fiche
    /// d'Apple pointer une page qui n'existe plus. Le seul à le voir serait un
    /// visiteur de la fiche, c'est-à-dire exactement quelqu'un qui cherche à
    /// savoir si l'app lui est utilisable.
    ///
    /// ==Une adresse publiée hors du dépôt qui la sert devient un contrat :
    /// la renommer est un changement d'API, pas de routage.==
    ///
    /// La formule est de la manageuse, qui a vu l'obligation naître en câblant
    /// la pose de l'URL (PR #406 de `ONTBibleApp`, branche
    /// `dire-les-names-des-attributs`, où la constante a été relue avant d'être
    /// citée ici — elle n'est pas encore sur `dev`).
    ///
    /// ## Ce que cette épreuve peut, et ce qu'elle ne peut pas
    ///
    /// Elle **ne vérifie pas** qu'Apple pointe la bonne adresse : le site ne
    /// peut pas interroger la fiche. Elle fait la seule chose qui soit de son
    /// côté — rendre le renommage **bruyant**. Qui déplacera cette page devra
    /// supprimer cette épreuve, et son commentaire lui dira alors quoi prévenir.
    ///
    /// C'est la réciproque de l'entrée du 8 décembre au journal commun : l'app
    /// doit prévenir le site quand une mesure publiée change, et le site doit
    /// prévenir l'app quand l'adresse publiée change. ==Les deux dépôts se
    /// tiennent par une promesse que ni l'un ni l'autre ne peut vérifier seul.==
    #[test]
    fn accessibility_path_is_a_public_contract() {
        assert!(
            super::PAGES.contains(&"/fr/accessibility"),
            "la fiche App Store pointe cette adresse : la renommer casse un lien \
             chez Apple, et rien ici ne le dirait"
        );
    }

    /// Ce qu'un moteur affiche d'un titre, suffixe du site compris.
    const TITLE_MAX: usize = 60;
    /// Ce qu'un moteur affiche d'une description.
    const DESCRIPTION_MAX: usize = 160;
    /// En deçà, une description ne dit rien qu'un moteur puisse préférer au
    /// texte de la page — il la remplace alors par un extrait pris au hasard.
    const DESCRIPTION_MIN: usize = 70;

    /// Relève la valeur d'un attribut littéral, continuations de ligne comprises.
    ///
    /// Un littéral Rust coupé par un `\` en fin de ligne reprend après
    /// l'indentation : recoller les morceaux sans replier ces blancs donnerait
    /// une longueur fausse — plus grande que la vraie, donc un test qui échoue
    /// sur des pages correctes.
    fn value(source: &str, attribute: &str) -> Option<String> {
        let remainder = match source.find(&format!("{attribute}=\"")) {
            Some(start) => &source[start + attribute.len() + 2..],
            // Translated: `title=t("…")`, possibly wrapped by rustfmt.
            None => {
                let start = source.find(&format!("{attribute}=t("))? + attribute.len() + 3;
                let after = source[start..].trim_start();
                after.strip_prefix('"')?
            }
        };

        let mut value = String::new();
        let mut characters = remainder.chars().peekable();
        while let Some(c) = characters.next() {
            match c {
                '"' => return Some(value),
                '\\' => {
                    // Une continuation : on saute le retour et l'indentation.
                    if characters.peek() == Some(&'\n') {
                        characters.next();
                        while characters.peek().is_some_and(|c| *c == ' ') {
                            characters.next();
                        }
                    } else if let Some(escaped) = characters.next() {
                        value.push(escaped);
                    }
                }
                _ => value.push(c),
            }
        }
        None
    }

    /// Personne d'autre que `Head` n'écrit de balise `robots`.
    ///
    /// C'est la garde qui manquait, et son absence a coûté douze jours de
    /// documents portant **deux** balises contradictoires. Elle ne mesure pas
    /// le rendu — elle mesure les sources, c'est-à-dire ce qui peut en émettre
    /// une — et c'est ce qui la rend juste : une page qui n'existe pas encore
    /// ne peut pas être oubliée par un relevé qui lit tout le dossier.
    ///
    /// ==Une règle qu'on énonce à un endroit ne vaut pas aux sept autres.==
    #[test]
    fn only_head_writes_the_robots_tag() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut offenders = Vec::new();
        let mut seen = 0;

        fn walk(directory: &std::path::Path, seen: &mut usize, offenders: &mut Vec<String>) {
            for entry in std::fs::read_dir(directory).expect("un dossier") {
                let path = entry.expect("une entrée").path();
                if path.is_dir() {
                    walk(&path, seen, offenders);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let name = path.file_name().unwrap().to_string_lossy().to_string();
                if name == "head.rs" {
                    continue;
                }
                *seen += 1;
                let source = std::fs::read_to_string(&path).expect("un fichier");
                // La chaîne telle qu'elle s'écrit dans une vue Leptos : on
                // cherche l'**émission**, pas la mention dans un commentaire.
                if source.contains(r#"Meta name="robots""#) {
                    offenders.push(name);
                }
            }
        }

        walk(&root, &mut seen, &mut offenders);

        // Sans ce plancher, un dossier déplacé rendrait le test vert en ne
        // regardant rien — la faute du §8 terdecies, un étage plus bas.
        assert!(seen > 30, "trop peu de fichiers parcourus : {seen}");
        assert!(
            offenders.is_empty(),
            "ces fichiers écrivent une balise robots hors de `Tete` : {offenders:?}"
        );
    }

    #[test]
    fn titles_and_descriptions_fit_in_a_result() {
        let pages = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/interface/pages");
        let mut seen = 0;

        for entry in std::fs::read_dir(&pages).expect("le dossier des pages") {
            let path = entry.expect("une entrée").path();
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("une page");
            let name = path.file_name().unwrap().to_string_lossy().to_string();

            for piece in source
                .split("<Head")
                .skip(1)
                .filter(|p| !p.starts_with(|c: char| c.is_alphanumeric()))
            {
                let block = piece.split("/>").next().unwrap_or(piece);

                // Une page qui se retire des index n'a rien à calibrer.
                //
                // Les pages d'absence — « Fiche introuvable », « Passage
                // introuvable » — portent `noindex` : leur description ne
                // paraîtra devant personne, et lui imposer soixante-dix signes
                // reviendrait à étoffer une phrase que le test seul lira. Le
                // `noindex` se pose juste après le `<Head>`, d'où le regard sur
                // ce qui suit plutôt que sur le bloc lui-même.
                // Le `noindex` ne se pose plus **après** le composant mais
                // **dedans**, depuis que les deux balises ont été fondues en
                // une. Le témoin suit : il lit le prop au lieu de regarder la
                // suite du fichier.
                if block.contains("no_index") {
                    continue;
                }

                // A translated title or description is measured in every
                // language, each with its own app name as the suffix.
                for lang in crate::domain::lang::Lang::ALL.into_iter().skip(1) {
                    if block.contains("title=t(") {
                        if let Some(title) = value(block, "title") {
                            let key: &'static str = Box::leak(title.into_boxed_str());
                            let shown = crate::interface::lang::translate(key, lang);
                            // As `Head` does: no suffix on a title that already
                            // begins with the app's name.
                            let full = if shown.starts_with(lang.app_name()) {
                                shown.chars().count()
                            } else {
                                shown.chars().count() + 3 + lang.app_name().chars().count()
                            };
                            assert!(
                                full <= TITLE_MAX,
                                "{name} : « {shown} » ({}) fait {full} signes une fois suffixé",
                                lang.tag()
                            );
                        }
                    }
                    if block.contains("description=t(") {
                        if let Some(description) = value(block, "description") {
                            let key: &'static str = Box::leak(description.into_boxed_str());
                            let shown = crate::interface::lang::translate(key, lang);
                            let long = shown.chars().count();
                            assert!(
                                long <= DESCRIPTION_MAX,
                                "{name} : la description {} fait {long} signes : « {shown} »",
                                lang.tag()
                            );
                            // The floor is a count of Latin letters: a Hebrew,
                            // Japanese or Chinese sentence says as much in fewer
                            // signs.
                            let alphabetic = matches!(
                                lang,
                                crate::domain::lang::Lang::English
                                    | crate::domain::lang::Lang::Spanish
                                    | crate::domain::lang::Lang::German
                            );
                            assert!(
                                !alphabetic || long >= DESCRIPTION_MIN,
                                "{name} : la description {} ne fait que {long} signes : « {shown} »",
                                lang.tag()
                            );
                        }
                    }
                }

                if let Some(title) = value(block, "title") {
                    seen += 1;
                    // Le suffixe n'est pas ajouté quand le titre porte déjà le nom.
                    let full = if title.starts_with("La Bible ONT") {
                        title.chars().count()
                    } else {
                        title.chars().count() + " — La Bible ONT".chars().count()
                    };
                    assert!(
                        full <= TITLE_MAX,
                        "{name} : le titre « {title} » fait {full} signes une fois suffixé, \
                         donc au-delà de {TITLE_MAX} — un moteur le coupera, et c'est la fin \
                         qui tombe"
                    );
                }

                if let Some(description) = value(block, "description") {
                    let long = description.chars().count();
                    assert!(
                        long <= DESCRIPTION_MAX,
                        "{name} : la description fait {long} signes, au-delà de \
                         {DESCRIPTION_MAX} — la fin sera coupée, et c'est là qu'on écrit \
                         l'argument"
                    );
                    assert!(
                        long >= DESCRIPTION_MIN,
                        "{name} : la description fait {long} signes, en deçà de \
                         {DESCRIPTION_MIN} — un moteur la jugera trop maigre et lui \
                         préférera un extrait pris dans la page"
                    );
                }
            }
        }

        assert!(
            seen >= 8,
            "seulement {seen} titres relevés — le relevé est cassé"
        );
    }
}
