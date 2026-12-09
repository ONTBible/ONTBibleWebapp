use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};

use crate::api::passage;
use crate::domaine::selection;
use crate::interface::design::{
    fournir_marques, fournir_preferences, fournir_selection, nom_d_unite, BarreDeLecture,
    BarreDeSelection, Blocs, MentionBrouillon, PageDeLecture, ReglagesDeLecture,
};
use crate::interface::tete::Tete;

/// `/fr/webapp/{livre}/{unité}` — un passage.
///
/// ## La route la plus sensible du site
///
/// C'est celle qu'ouvrent les liens partagés depuis l'app, et celle que
/// l'association d'app réserve à iOS (voir [`crate::interface::association`]).
/// Elle est aujourd'hui servie par la Lambda de l'API ; le jour où le site
/// prend la racine du domaine, c'est cette page qui répond à sa place. Si elle
/// tombe, les liens déjà partagés tombent avec elle — et rien ne le signale.
///
/// ## Ce qu'elle montre, et ce que l'ancienne page ne montrait pas
///
/// La page de repli du backend affichait le renvoi et proposait l'app : le
/// corpus vivait dans le bundle de l'app, pas dans la Lambda, et l'y dupliquer
/// aurait créé une seconde source de vérité. Ici le corpus est embarqué à la
/// compilation depuis `dist/` — la **même** source que l'app — donc la page
/// peut enfin montrer le texte.
#[component]
pub fn Passage() -> impl IntoView {
    let parametres = use_params_map();
    let requete = use_query_map();

    let cle = move || {
        let p = parametres.read();
        (
            p.get("livre").unwrap_or_default(),
            p.get("unite").unwrap_or_default(),
        )
    };

    // Le `?v=` d'un lien partagé. Il ne participe pas au chargement — c'est le
    // même chapitre avec ou sans lui — donc il est lu à part de la ressource :
    // changer la sélection ne doit pas relancer une requête.
    let designes = move || {
        requete
            .read()
            .get("v")
            .map(|v| selection::versets(&v))
            .unwrap_or_default()
    };

    let contenu =
        Resource::new_blocking(
            cle,
            |(livre, unite)| async move { passage(livre, unite).await },
        );

    // Les réglages sont installés **ici** et non dans un composant plus bas :
    // c'est la page qui décide qu'on lit du corpus, donc c'est elle qui ouvre
    // la possibilité d'en éteindre les niveaux. Le lexique n'en a pas — une
    // fiche est un commentaire, elle n'a pas d'appareil critique à retirer.
    let preferences = fournir_preferences();

    let edition = crate::interface::arbre::sous_l_edition();

    // La sélection est installée **par la page**, comme les réglages, et pour
    // la même raison : c'est elle qui décide qu'on lit du corpus, donc c'est
    // elle qui ouvre la possibilité d'en désigner des versets. Une fiche du
    // lexique n'en a pas — on n'y partage pas un extrait de définition.
    let choix = fournir_selection();

    // Les surlignages du lecteur, s'il a un compte.
    //
    // Chargés **à part** du passage et non avec lui : le chapitre est le même
    // pour tout le monde et se met en cache au bord ; les marques sont propres
    // à une personne et ne doivent jamais y entrer. Les mêler dans une seule
    // ressource ferait servir les marques d'un lecteur à un autre.
    //
    // `Resource::new` et non `new_blocking` : la page ne doit pas attendre le
    // backend pour s'afficher. Sans compte, ou si le service ne répond pas, le
    // texte arrive quand même — c'est exactement l'état d'un lecteur sans
    // compte, et c'est le comportement juste.
    let marquage = fournir_marques(Vec::new());
    {
        let cle = cle;
        Effect::new(move |_| {
            let (_livre, unite) = cle();
            let pour_marques = unite.clone();
            leptos::task::spawn_local(async move {
                if let Ok(liste) = crate::api::mes_surlignages(pour_marques).await {
                    marquage.set(liste);
                }
            });
        });
    }

    // ── Retenir où l'on est, **une fois par unité ouverte** ──────────────────
    //
    // L'app suit la visibilité de chaque ligne et enregistre en continu. Ici
    // chaque écriture est une requête réseau : la faire au défilement
    // produirait des dizaines d'appels par chapitre, dont un seul compterait.
    // On vise donc le chapitre et non le verset — plus grossier, et assumé :
    // un signet qui vise juste vaut mieux qu'un signet précis qui coûte
    // cinquante requêtes.
    //
    // ## Pourquoi cet effet attend le chapitre au lieu de partir avec l'adresse
    //
    // Il partait avec elle, et passait l'**identifiant** d'unité là où le
    // backend attend un titre :
    //
    //     retenir_la_position(livre, unite.clone(), unite, 1)
    //                                                ↑ « bereshit-1 »
    //
    // `chapter_title` traverse la synchronisation et s'affiche : la page de
    // compte annonçait « Vous lisiez bereshit-1 », et l'app aurait mis le même
    // slug dans sa carte de reprise. Un identifiant n'est pas un titre, même
    // quand il lui ressemble — et il ne lui ressemble qu'en français.
    //
    // Le titre n'est connu qu'une fois le chapitre chargé. L'effet dépend donc
    // de la ressource, et ne part qu'avec elle.
    Effect::new(move |_| {
        let Some(Ok(Some(p))) = contenu.get() else {
            return;
        };
        let livre = p.livre_id.clone();
        let unite = p.chapitre.id.clone();
        let titre = p.chapitre.titre.clone();

        // Une première écriture à l'ouverture : elle vaut le signet de qui
        // ouvre et referme sans rien lire, et elle est le seul écrit d'un
        // navigateur qui n'exécute pas notre wasm.
        {
            // **Les deux écritures vont de pair.** Celle du compte transporte la
            // place d'un appareil à l'autre ; celle du navigateur la garde ici,
            // et c'est la seule qui existe pour un lecteur sans compte —
            // c'est-à-dire le cas normal du site.
            crate::interface::position::retenir(&livre, &unite, &titre, 1);
            let (livre, unite, titre) = (livre.clone(), unite.clone(), titre.clone());
            leptos::task::spawn_local(async move {
                let _ = crate::api::retenir_la_position(livre, unite, titre, 1).await;
            });
        }

        #[cfg(feature = "hydrate")]
        suivre_la_lecture(livre, unite, titre);
        #[cfg(not(feature = "hydrate"))]
        let _ = (livre, unite, titre);
    });

    view! {
        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                let en_avant = designes();
                match contenu.await {
                    Ok(Some(p)) => {
                        let chapitre = p.chapitre;
                        let brouillon = chapitre.statut.est_provisoire();
                        // La description d'aperçu est le **texte** des versets
                        // désignés quand le lien en désigne : c'est ce que la
                        // personne a partagé, et c'est donc ce qu'une messagerie
                        // doit montrer. À défaut, le renvoi et le livre.
                        let description = apercu(
                            &chapitre,
                            &en_avant,
                            &p.livre_titre,
                            &p.livre_francais,
                        );

                        // Ce que la barre de sélection a besoin de savoir.
                        //
                        // `textes` est bâti **avant** tout retrait de niveau :
                        // c'est le verset entier qu'on copie, gloses et hébreu
                        // compris. Un lecteur qui a éteint la translittération
                        // l'a éteinte *pour lire*, pas pour amputer ce qu'il
                        // partage — et celui qui reçoit n'a pas ses réglages.
                        let textes: std::collections::BTreeMap<u32, String> = chapitre
                            .versets()
                            .map(|v| (v.numero, v.corps()))
                            .collect();
                        // Le renvoi porte le titre du livre seul — « Bereshit »
                        // et non « Bereshit 1 », que `chapitre.titre` contient
                        // déjà. Les recoller donnerait « Bereshit 1 1:4 ».
                        let livre_pour_renvoi = p.livre_titre.clone();
                        let rang = chapitre.numero;
                        let chapitre_id = chapitre.id.clone();

                        // **La pastille de renvoi, composée comme l'app la
                        // compose** — `ChapterView::pastille` : le titre du
                        // livre, un point médian, et le **rang nu**.
                        //
                        // Nu, et c'est une correction que l'app a déjà payée :
                        // sa pastille disait « Bereshit · Parashah 1 », deux
                        // fois plus long pour une information que le lecteur a
                        // lui-même réglée — et la place manquant, iOS tronquait
                        // le texte à *rien*. Le rang, lui, change à chaque
                        // unité.
                        //
                        // Une introduction n'a pas de rang : elle garde son
                        // titre, comme le `guard chapter.n > 0` de l'app.
                        let pastille = if rang == 0 {
                            chapitre.titre.clone()
                        } else {
                            format!("{} · {rang}", p.livre_titre)
                        };
                        let chemin_du_livre = crate::domaine::chemins::livre(crate::interface::arbre::arbre_maintenant(), &p.livre_id);

                        // Relevé **avant** le rendu : le `view!` consomme le
                        // chapitre, et le banc en a besoin.
                        #[cfg(debug_assertions)]
                        let banc = (
                            chapitre
                                .versets()
                                .take(3)
                                .map(|v| v.corps())
                                .collect::<Vec<_>>()
                                .join(" "),
                            format!("{} 1-3", chapitre.titre),
                        );

                        // **Le pont de navigation, et il en manquait les deux
                        // tiers.**
                        //
                        // `ChapterView::header` en pose trois pièces sur une
                        // ligne : le nom **français** en italique, le nom
                        // **hébreu**, et le renvoi reçu en chiffres de chasse
                        // fixe. Le site n'en portait qu'une, et il l'avait
                        // fausse — il écrivait « Bereshit 1:1 — 2:3 », c'est-à-
                        // dire la désignation ONT, que le titre juste au-dessus
                        // venait de donner. Le commentaire de l'app dit
                        // exactement ce qu'il ne faut pas faire : *« le nom
                        // français et le renvoi biblique, jamais la
                        // désignation principale »* (§2.6 du vault).
                        //
                        // Ce pont sert à **retrouver un passage qu'on connaît
                        // sous un autre nom**. Le redire sous le nom qu'on
                        // vient de lire ne le construit pas.
                        let sous_titre = chapitre.sous_titre.clone();
                        let chapeau = Box::new(move || {
                            view! {
                                {sous_titre
                                    .map(|st| {
                                        view! {
                                            <p class="mb-5 flex flex-wrap items-baseline gap-x-2.5 gap-y-1 text-encre-douce">
                                                <span class="italic">{st.francais}</span>
                                                // L'hébreu s'isole : sans
                                                // `dir`, le renvoi latin qui le
                                                // suit se réordonne autour de
                                                // lui. Sur un `span` en ligne,
                                                // et non sur le bloc — sinon
                                                // toute la ligne s'aligne à
                                                // droite (§8 bis).
                                                <span
                                                    dir="rtl"
                                                    lang="he"
                                                    class="font-hebreu not-italic"
                                                >
                                                    {st.hebreu}
                                                </span>
                                                {st
                                                    .reference
                                                    .map(|r| {
                                                        view! {
                                                            <span class="chiffres-tableau">{r}</span>
                                                        }
                                                    })}
                                            </p>
                                        }
                                    })}
                                {brouillon.then(|| view! { <MentionBrouillon /> })}
                                // **Le filet d'or**, que l'app pose sous son
                                // en-tête — `GoldRule()`, juste après le
                                // sous-titre et avant le premier bloc. C'est
                                // lui qui fait de ces trois lignes un en-tête
                                // et non le début du texte.
                                <hr class="mt-6 border-0 border-t border-accent/40" />
                            }
                                .into_any()
                        });

                        // ── Les outils de l'écran, construits une fois ───────
                        //
                        // Le « aA », et le banc de la carte de partage en
                        // développement.
                        //
                        // **Le banc est au niveau de la page** et non dans la
                        // barre de sélection, où il avait le défaut de ce qu'il
                        // mesure : cette barre n'apparaît qu'après un clic, donc
                        // un banc posé dedans demande la main qu'on n'a pas.
                        //
                        // Il compose sur les trois premiers versets, ce qui donne
                        // un passage de longueur crédible — un verset seul
                        // tomberait toujours dans le premier palier de taille, et
                        // on ne verrait jamais les quatre autres.
                        let outils: leptos::children::Children = Box::new(move || {
                            view! {
                                {
                                    #[cfg(debug_assertions)]
                                    {
                                        let (apercu, ou) = banc;
                                        view! {
                                            <crate::interface::design::image_de_partage::BancDeLaCarte
                                                texte=apercu
                                                renvoi=ou
                                            />
                                        }
                                            .into_any()
                                    }
                                    #[cfg(not(debug_assertions))]
                                    {
                                        ().into_any()
                                    }
                                }
                                <ReglagesDeLecture preferences />
                            }
                                .into_any()
                        });

        // **Un seul des deux logements, et sous l'édition c'est la page.**
                        //
                        // *Sous l'app* : la barre du haut, où le « aA » est une
                        // capsule à droite d'une pastille de renvoi — le dessin
                        // d'iOS 26.
                        //
                        // *Sous l'édition* : rien de tout ça. `ReglagesDeLecture`
                        // se pose lui-même en `fixed` au coin bas-droit, et c'est
                        // ainsi que `main` le rendait — **dans le corps de la
                        // page**, pas dans une rangée d'outils.
                        //
                        // Le passer par `action` paraissait plus propre et ne
                        // l'était pas : cette rangée porte `pointer-events-none`
                        // pour que sa largeur vide ne vole pas les clics de la
                        // colonne, et l'annulation descend. Le bouton n'y
                        // répondait ni au survol ni au clic.
                        //
                        // ==Un élément qui se positionne lui-même n'a rien à
                        // gagner dans un conteneur de mise en page, et il y hérite
                        // de tout ce que ce conteneur décide.==
                        let (barre, outils_de_la_page): (
                            Option<leptos::children::Children>,
                            Option<leptos::children::Children>,
                        ) = if edition {
                            (None, Some(outils))
                        } else {
                            (
                                Some(Box::new(move || {
                                    view! {
                                        <BarreDeLecture
                                            chemin=chemin_du_livre
                                            pastille=pastille
                                        >
                                            {outils()}
                                        </BarreDeLecture>
                                    }
                                        .into_any()
                                })),
                                None,
                            )
                        };

                        view! {
                            <Tete
                                titre=titre_indexable(&chapitre, &p.livre_francais, &en_avant)
                                description=description
                                // La forme que le routeur de l'app sait lire —
                                // le canonique y serait refusé.
                                argument_de_l_app=format!(
                                    "{}{}",
                                    crate::interface::tete::ORIGINE,
                                    crate::domaine::chemins::a_partager(&p.livre_id, &chapitre_id),
                                )
                                chemin=crate::domaine::chemins::unite(crate::interface::arbre::arbre_maintenant(), &p.livre_id, &chapitre.id)
                            />

                            <PageDeLecture
                                corpus=true
                                fil=vec![
                                    crate::interface::arbre::maillon_de_la_bible(),
                                    (
                                        crate::domaine::chemins::livre(crate::interface::arbre::arbre_maintenant(), &p.livre_id),
                                        p.livre_titre.clone(),
                                    ),
                                ]
                                // **Le nom de l'unité, et non son rang dans le
                                // registre du lecteur.** Ce prop portait
                                // `nom_d_unite` — « Chapitre 3 » —, et
                                // l'argument était l'accord avec le sommaire :
                                // *on touche « Chapitre 2 » au sommaire, on ne
                                // doit pas arriver sur « Bereshit 2 ».*
                                //
                                // **L'app tranche l'inverse, et elle le tranche
                                // deux fois.** Sa liste emploie bien le
                                // registre — `stub.label(french:)` dans
                                // `BibleTab` — mais son en-tête de lecture pose
                                // `chapter.title` tel quel. Les deux écrans ne
                                // disent donc pas la même chose **parce qu'ils
                                // ne répondent pas à la même question** : une
                                // liste dit *lequel*, un en-tête dit *lequel
                                // c'est*. « Chapitre 3 » est un rang, et un
                                // rang seul ne nomme rien une fois qu'on est
                                // dedans — le livre a disparu de l'écran.
                                //
                                // La pastille le répète juste au-dessus, et
                                // l'app le répète aussi : c'est la redite d'une
                                // adresse, celle qu'on relit sans la lire.
                                //
                                // La balise `<title>` portait déjà le nom ONT,
                                // et les deux concordent enfin.
                                //
                                // **Et c'est l'app qui tranche ainsi, donc son
                                // arbre seul.** Sous l'édition, le titre reprend
                                // `nom_d_unite` : il n'y a pas de pastille
                                // au-dessus pour redire le livre, le fil le dit
                                // — et le registre choisi doit se retrouver là
                                // où le lecteur vient de le toucher.
                                titre=if edition {
                                    nom_d_unite(chapitre.titre.clone(), chapitre.numero)
                                } else {
                                    Signal::derive({
                                        let titre = chapitre.titre.clone();
                                        move || titre.clone()
                                    })
                                }
                                chapeau=Some(chapeau)
                                // **Deux logements pour les mêmes outils.**
                                //
                                // Sous l'app, le « aA » vit dans la barre du
                                // haut, à droite d'une pastille de renvoi — le
                                // dessin d'iOS 26, deux capsules qui flottent.
                                // La barre prend alors la place du fil, que
                                // `PageDeLecture` tait.
                                //
                                // Sous l'édition, il n'y a pas de pastille à
                                // porter : le fil dit le livre, et c'est sa
                                // fonction. Le « aA » passe donc dans `action`,
                                // la place d'un seul objet en haut à droite — la
                                // même que le bouton de recherche de la Bible.
                                //
                                // ==Les outils sont construits une fois et
                                // rangés ailleurs ; ils ne sont pas écrits deux
                                // fois.== Le banc de la carte de partage ne se
                                // consomme qu'une fois — c'est un `FnOnce` —,
                                // donc deux branches qui le rendraient chacune
                                // ne compileraient pas. C'est le compilateur qui
                                // tient la règle ici.
                                barre=barre
                            >
                                // Sous l'édition, les outils se rendent ici —
                                // ils se placent en `fixed`, donc leur place
                                // dans le document ne décide de rien d'autre
                                // que de ce dont ils héritent.
                                {outils_de_la_page.map(|outils| outils())}
                                <BarreDeSelection
                                    selection=choix
                                    livre=livre_pour_renvoi
                                    chapitre=rang
                                    textes=textes
                                    livre_id=p.livre_id.clone()
                                    unite_id=chapitre_id.clone()
                                />
                                // Elle se tait dès que le lecteur a répondu, et
                                // sur tout ce qui n'est pas tactile.
                                <crate::interface::design::ouvrir_dans_l_app::OuvrirDansLApp
                                    livre_id=p.livre_id.clone()
                                    unite_id=chapitre_id.clone()
                                />

                                <Blocs blocs=chapitre.blocs en_avant=en_avant />

                                // Les notes de bas d'unité : les décisions de
                                // traduction que le vault consigne. Elles sont
                                // sous un filet et en retrait — ce n'est plus le
                                // texte, c'est ce qui l'explique.
                                {(!chapitre.notes.is_empty())
                                    .then(|| {
                                        view! {
                                            <aside class="mt-20 border-t border-filet pt-10 text-[0.92em] text-encre-douce">
                                                <h2 class="mb-6 text-sm uppercase tracking-capitales text-accent">
                                                    "Notes de traduction"
                                                </h2>
                                                <Blocs blocs=chapitre.notes />
                                            </aside>
                                        }
                                    })}

                                <Voisins precedent=p.precedent suivant=p.suivant />
                            </PageDeLecture>
                        }
                            .into_any()
                    }
                    _ => view! { <Absent /> }.into_any(),
                }
            })}
        </Suspense>
    }
}

/// La navigation d'une unité à la suivante.
///
/// Elle est en bas et non en haut : quelqu'un qui arrive ici vient lire, et lui
/// proposer de partir avant qu'il n'ait commencé serait absurde. En bas, il a
/// fini — et c'est le seul moment où « la suite » veut dire quelque chose.
#[component]
fn Voisins(
    precedent: Option<crate::api::VoisinDto>,
    suivant: Option<crate::api::VoisinDto>,
) -> impl IntoView {
    if precedent.is_none() && suivant.is_none() {
        return ().into_any();
    }

    view! {
        <nav class="mt-20 flex flex-wrap justify-between gap-6 border-t border-filet pt-10 text-sm uppercase tracking-capitales">
            {precedent
                .map(|v| {
                    let nom = nom_d_unite(v.titre, v.numero);
                    view! {
                        <a href=v.chemin class="text-accent no-underline">
                            <span aria-hidden="true">"← "</span>
                            {move || nom.get()}
                        </a>
                    }
                })}
            // La marge automatique pousse le suivant à droite même quand le
            // précédent manque — sur la première unité d'un livre.
            {suivant
                .map(|v| {
                    let nom = nom_d_unite(v.titre, v.numero);
                    view! {
                        <a href=v.chemin class="ms-auto text-accent no-underline">
                            {move || nom.get()}
                            <span aria-hidden="true">" →"</span>
                        </a>
                    }
                })}
        </nav>
    }
    .into_any()
}

/// Ce que montre une messagerie quand le lien y est collé.
///
/// Les versets désignés d'abord : un lien vers `?v=1-3` a été partagé **pour**
/// ces trois versets, et l'aperçu qui montrerait autre chose trahirait
/// l'intention de qui l'a envoyé.
///
/// Le corps seul, sans gloses ni translittérations — c'est déjà la règle du
/// verset du jour, et pour la même raison : sortie de son appareil critique, où
/// elle est consultable et attribuée, une glose devient une affirmation sans
/// recours.
/// Le titre d'onglet et de résultat — le nom hébreu, puis le renvoi reçu.
///
/// ## Pourquoi le nom français y entre, alors que la page ne le porte pas
///
/// Le site nomme les livres par leur titre hébreu, et c'est une décision : le
/// corpus s'appelle *Bereshit*, pas Genèse. Elle tient dans la page, où le
/// lecteur est déjà arrivé.
///
/// Elle ne tient pas dans un moteur. **Personne ne cherche « Bereshit 1 » sans
/// connaître déjà le projet** — et ce sont exactement ceux qui ne le
/// connaissent pas qu'un moteur amène. Les cent soixante-trois pages du corpus
/// étaient donc introuvables par la seule requête qui les désigne pour un
/// lecteur français.
///
/// Le renvoi reçu est entre parenthèses, et dans cet ordre : le nom du corpus
/// d'abord, celui qu'on connaît ensuite. C'est ce que fait le fil d'Ariane de
/// la page, et c'est le sens du projet — on ne remplace pas le nom, on le
/// traduit à côté.
///
/// **Une introduction ne prend pas de numéro.** Son rang vaut zéro, et
/// « Genèse 0 » désignerait un chapitre qui n'existe pas — le genre d'entrée
/// qu'un moteur affiche telle quelle pendant des mois.
fn titre_indexable(
    chapitre: &crate::domaine::corpus::Chapitre,
    francais: &str,
    en_avant: &[u32],
) -> String {
    // Le renvoi des versets désignés, quand le lien en désigne.
    //
    // ## Ce que l'aperçu d'une messagerie montrait, et qui mentait
    //
    // Relevé par la session Android sur un partage réel : Gloire envoie
    // *Bereshit* 19:1 depuis l'app, et iMessage annonce « Bereshit 19 ». Le
    // destinataire voit une carte qui promet un chapitre entier, touche, et
    // arrive sur un verset. La promesse et l'arrivée ne coïncidaient pas.
    //
    // La description, elle, suivait déjà le paramètre — c'est le titre seul qui
    // l'ignorait. Le défaut était donc **invisible sur la page** : l'onglet dit
    // « Bereshit 19 », ce qui est juste pour qui lit le chapitre. Il ne se voyait
    // que dans un aperçu, c'est-à-dire chez quelqu'un d'autre.
    //
    // Et il pèse au-delà d'une bulle : messageries et moteurs mettent ces titres
    // en cache. Sans renvoi, toutes les citations d'un même chapitre portaient
    // **le même titre**.
    //
    // Le renvoi passe par `selection::libelle`, celui du corpus — « 1, 4-6 » avec
    // son espace française. C'est ce que l'app affiche, et ce que le renvoi du
    // chapeau affiche déjà : trois écritures d'un même ensemble feraient douter
    // laquelle fait foi.
    let renvoi = if en_avant.is_empty() {
        String::new()
    } else {
        format!(":{}", crate::domaine::selection::libelle(en_avant))
    };

    let seul = format!("{}{renvoi}", chapitre.titre);
    if francais.is_empty() || chapitre.titre.contains(francais) {
        return seul;
    }

    // Le renvoi paraît **deux fois** — « Bereshit 19:1 (Genèse 19:1) ». Un
    // lecteur qui cherche « Genèse 19:1 » doit trouver la chaîne entière ;
    // « Bereshit 19:1 (Genèse 19) » désignerait deux passages dans le même titre.
    let avec_pont = match chapitre.numero {
        0 => format!("{} ({francais}){renvoi}", chapitre.titre),
        n => format!("{seul} ({francais} {n}{renvoi})"),
    };

    // ## Le pont tombe quand il ne tient plus
    //
    // Mesuré : « Toledot Adam ve-Chavah 5:1, 3, 5, 7, 9, 11 (Vie d'Adam et Ève
    // 5:1, 3, 5, 7, 9, 11) » fait **97 signes**, contre les soixante qu'un moteur
    // affiche — suffixe compris. Ce qui tombe est la fin, donc le nom du site,
    // puis le pont, puis le renvoi français.
    //
    // Plutôt que de laisser couper au hasard, on choisit ce qu'on garde : le nom
    // du corpus et son renvoi. **C'est ce qui identifie le passage** ; le pont
    // français aide à le trouver, il ne le désigne pas.
    //
    // Le seuil compte le suffixe « — La Bible ONT » que `Tete` ajoutera, faute de
    // quoi on borne une chaîne qui n'est pas celle qui s'affiche.
    const AFFICHABLE: usize = 60;
    let suffixe = " — La Bible ONT".chars().count();
    if avec_pont.chars().count() + suffixe <= AFFICHABLE {
        avec_pont
    } else {
        seul
    }
}

fn apercu(
    chapitre: &crate::domaine::corpus::Chapitre,
    en_avant: &[u32],
    livre: &str,
    francais: &str,
) -> String {
    let choisis: Vec<String> = en_avant
        .iter()
        .filter_map(|numero| chapitre.verset(*numero))
        .map(|v| v.corps())
        .collect();

    if !choisis.is_empty() {
        return tronquer(&choisis.join(" "), 200);
    }

    // Sans sélection, le début du chapitre — c'est ce qu'on verrait en
    // l'ouvrant — **précédé de ce que la page est**.
    //
    // Les deux cas ne s'adressent pas au même lecteur, et c'est pourquoi ils
    // diffèrent. Avec sélection, la page arrive par un lien partagé : ce qui
    // compte est le verset qu'on a voulu montrer, et un préfixe le repousserait
    // hors du cadre d'une messagerie. Sans sélection, la page arrive par un
    // moteur, devant quelqu'un qui ne sait pas encore ce qu'il regarde — le
    // premier verset seul ne le lui dit pas.
    //
    // Le premier verset de *Bereshit* 1 mesure cinquante-six signes : la
    // description tenait donc dans un tiers de ce qu'un moteur affiche, et le
    // reste était perdu.
    let ouverture = format!(
        "{} — La Bible ONT.",
        titre_indexable(chapitre, francais, en_avant)
    );

    match chapitre.versets().next() {
        Some(premier) => tronquer(&format!("{ouverture} {}", premier.corps()), 200),
        None => format!("{ouverture} {livre} — un passage restitué depuis l'hébreu."),
    }
}

/// Coupe à la limite d'un mot, et pose une ellipse.
///
/// Une coupe brutale au caractère près tomberait au milieu d'un mot, et sur du
/// texte multi-octets elle tomberait au milieu d'un caractère — ce qui n'est
/// même pas une chaîne valide.
fn tronquer(texte: &str, limite: usize) -> String {
    if texte.chars().count() <= limite {
        return texte.to_string();
    }
    let coupe: String = texte.chars().take(limite).collect();
    match coupe.rfind(' ') {
        Some(espace) => format!("{}…", &coupe[..espace]),
        None => format!("{coupe}…"),
    }
}

/// Le passage qui n'existe pas.
#[component]
fn Absent() -> impl IntoView {
    // **Et elle répond 404.**
    //
    // C'est la correction de `fiche.rs`, portée à ses trois sœurs le
    // 28 novembre 2026. Là-bas le commentaire dit ce que son absence a coûté :
    // dix jours à ne pas voir que 2 878 liens menaient à des fiches vides,
    // « parce qu'un relevé par code voyait `200` sur chaque fiche et concluait
    // qu'elles existaient toutes ». Il a fallu comparer les **octets**.
    //
    // Le `noindex` ci-dessous suffit au référencement. Il ne suffit pas à la
    // **mesure** : un relevé par code HTTP est le premier instrument qu'on sort
    // pour savoir ce qu'un site sert, et c'est le seul que personne ne pense à
    // vérifier.
    //
    // Mesuré en production le 28 novembre : `/fr/lire/henoch` et
    // `/fr/lire/bereshit/bereshit-99` rendaient `200`.
    //
    // ==Une page introuvable qui répond « tout va bien » est une garde
    // retournée contre celui qui mesure.==
    #[cfg(feature = "ssr")]
    if let Some(reponse) = use_context::<leptos_axum::ResponseOptions>() {
        reponse.set_status(axum::http::StatusCode::NOT_FOUND);
    }

    view! {
        <Tete
            titre="Passage introuvable"
            description="Ce passage n'a pas encore été restitué."
            chemin=crate::domaine::chemins::bible(crate::interface::arbre::arbre_maintenant())
        />
        <leptos_meta::Meta name="robots" content="noindex, follow" />

        <PageDeLecture
                                corpus=true
            fil=vec![crate::interface::arbre::maillon_de_la_bible()]
            rappel="Le corpus"
            titre="Ce passage n'est pas encore là"
        >
            <p class="text-encre-douce text-pretty">
                "Le lien est peut-être ancien, ou l'unité n'a pas encore été traduite. \
                 Le sommaire dit ce qui se lit aujourd'hui."
            </p>
        </PageDeLecture>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_coupe_tombe_sur_un_blanc() {
        assert_eq!(tronquer("un deux trois quatre", 12), "un deux…");
    }

    #[test]
    fn un_texte_court_n_est_pas_coupe() {
        assert_eq!(tronquer("court", 200), "court");
    }

    /// La coupe compte des **caractères**, pas des octets : une limite en
    /// octets tomberait au milieu d'un « é » et produirait une chaîne invalide.
    #[test]
    fn une_coupe_ne_casse_pas_un_caractere_multioctet() {
        let texte = "éééééééééé ééééé";
        let coupe = tronquer(texte, 12);
        assert!(texte.starts_with(coupe.trim_end_matches('…')));
    }
}

/// Suit le verset qu'on lit, et l'écrit en partant.
///
/// ## Ce qu'il répare
///
/// Le site écrivait la position **une fois par unité ouverte, au verset 1**. Qui
/// lit un chapitre de quarante-six versets et revient le lendemain retombait
/// donc au début, quel qu'ait été son arrêt. C'est le défaut exact que l'app a
/// corrigé de son côté — « qui lit en faisant défiler, sans jamais rien
/// désigner, ne déplaçait jamais sa reprise ; c'était l'usage principal, pas un
/// cas limite ».
///
/// ## Une écriture par séance, et non par défilement
///
/// L'app suit la visibilité de chaque ligne et enregistre en continu : chez elle
/// c'est un écrit local. Ici chaque écriture est une **requête réseau**. On
/// retient donc le verset dans une variable au fil du défilement — ce qui ne
/// coûte rien — et l'on n'écrit qu'en **quittant** : onglet changé, application
/// mise en fond, ou navigation vers une autre page.
///
/// `visibilitychange` est le bon moment et non `beforeunload` : sur mobile, une
/// page mise en fond n'émet souvent jamais le second, et c'est précisément là
/// qu'on ferme une lecture.
///
/// ## Le verset retenu est celui qu'on lit, pas celui qui affleure
///
/// On prend le **dernier** verset dont le haut est passé au-dessus du tiers
/// supérieur de la fenêtre. Prendre le premier visible ramènerait au verset
/// qu'on vient de finir de faire disparaître ; prendre celui du milieu de
/// l'écran donnerait, sur un verset long, un numéro qu'on n'a pas encore lu.
#[cfg(feature = "hydrate")]
fn suivre_la_lecture(livre: String, unite: String, titre: String) {
    use wasm_bindgen::prelude::Closure;
    use wasm_bindgen::JsCast;

    let vu = std::rc::Rc::new(std::cell::Cell::new(0u32));

    // ── Au défilement : on regarde, on ne réseaute pas ───────────────────────
    let au_defilement = {
        let vu = vu.clone();
        Closure::<dyn FnMut()>::new(move || {
            let Some(fenetre) = leptos::prelude::window().document() else {
                return;
            };
            let Ok(noeuds) = fenetre.query_selector_all("[data-verset]") else {
                return;
            };
            let seuil = leptos::prelude::window()
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
                / 3.0;

            let mut dernier = 0u32;
            for i in 0..noeuds.length() {
                let Some(noeud) = noeuds.item(i) else {
                    continue;
                };
                let Ok(element) = noeud.dyn_into::<web_sys::Element>() else {
                    continue;
                };
                if element.get_bounding_client_rect().top() > seuil {
                    break;
                }
                if let Some(n) = element
                    .get_attribute("data-verset")
                    .and_then(|v| v.parse::<u32>().ok())
                {
                    dernier = n;
                }
            }
            if dernier > 0 {
                vu.set(dernier);
            }
        })
    };

    // ── En partant : on écrit, une fois ──────────────────────────────────────
    let en_partant = {
        let vu = vu.clone();
        Closure::<dyn FnMut()>::new(move || {
            let cache = leptos::prelude::window()
                .document()
                .map(|d| d.visibility_state() == web_sys::VisibilityState::Hidden)
                .unwrap_or(false);
            if !cache {
                return;
            }
            let verset = vu.get();
            if verset == 0 {
                return;
            }
            crate::interface::position::retenir(&livre, &unite, &titre, verset);
            let (livre, unite, titre) = (livre.clone(), unite.clone(), titre.clone());
            leptos::task::spawn_local(async move {
                let _ = crate::api::retenir_la_position(livre, unite, titre, verset).await;
            });
        })
    };

    let fenetre = leptos::prelude::window();
    let _ =
        fenetre.add_event_listener_with_callback("scroll", au_defilement.as_ref().unchecked_ref());
    if let Some(document) = fenetre.document() {
        let _ = document.add_event_listener_with_callback(
            "visibilitychange",
            en_partant.as_ref().unchecked_ref(),
        );
    }

    // Les fermetures doivent survivre à cette fonction : le navigateur les
    // rappellera longtemps après. `forget` les confie au moteur — c'est une
    // fuite bornée, une paire par unité ouverte, et l'alternative serait de
    // tenir un registre pour un gain nul.
    au_defilement.forget();
    en_partant.forget();
}
