use std::collections::BTreeSet;

use leptos::prelude::*;

/// Les versets que le lecteur a désignés à l'écran.
///
/// ## Pourquoi un contexte plutôt qu'un prop
///
/// C'est le même raisonnement que pour les réglages de lecture : un verset est
/// rendu au bout d'une chaîne de composition — page, blocs, bloc, verset — et
/// faire descendre un signal de main en main à travers ces étages obligerait
/// chacun à le connaître, y compris ceux qui n'en font rien.
///
/// ## Un `BTreeSet`, et les trois propriétés comptent
///
/// **Ensemble** : toucher deux fois le même verset ne le compte pas deux fois.
/// **Trié** : `selection::parametre` trie déjà, mais l'affichage lit cet
/// ensemble directement — « 4, 5, 6 » et non l'ordre où l'on a tapé.
/// **Ordonné à la lecture** : le repliement en `1-3,7` dépend de l'ordre, et le
/// faire ici plutôt qu'à chaque appel évite deux tris.
pub type Selection = RwSignal<BTreeSet<u32>>;

/// Les surlignages de l'unité, tels que le serveur les connaît.
///
/// Fournis par la page, comme la sélection. **Absents quand il n'y a pas de
/// compte** — et la rangée de couleurs ne s'affiche alors pas du tout :
/// proposer de surligner sans pouvoir le retenir serait une promesse qu'on ne
/// tient pas.
pub type Marques = RwSignal<Vec<crate::domaine::surlignage::Surlignage>>;

/// Installe les surlignages pour la page.
pub fn fournir_marques(depart: Vec<crate::domaine::surlignage::Surlignage>) -> Marques {
    let marques = RwSignal::new(depart);
    provide_context(marques);
    marques
}

/// Les surlignages de la page, ou rien.
pub fn marques() -> Option<Marques> {
    use_context::<Marques>()
}

/// La couleur posée sur ce verset, s'il y en a une **visible**.
///
/// Une pierre tombale n'en rend pas : elle traverse la synchronisation pour
/// propager une suppression, mais elle ne se dessine pas. C'est la distinction
/// que l'app a payée cher — écarter trop tôt fait perdre des suppressions,
/// écarter trop tard dessine des marques effacées ailleurs.
pub fn couleur_du_verset(
    marques: Option<Marques>,
    unite: &str,
    verset: u32,
) -> Option<crate::domaine::surlignage::Couleur> {
    marques?.with(|liste| {
        liste
            .iter()
            .find(|m| m.chapter_id == unite && m.verse == verset && m.visible())
            .and_then(|m| m.couleur())
    })
}

/// Installe la sélection pour la page.
///
/// À appeler **une fois**, dans la page qui porte un passage. Comme pour les
/// réglages, le contexte est la seule voie : un composant de texte qui ne le
/// trouve pas doit se comporter comme s'il n'y avait pas de sélection possible,
/// et non planter — le même `Verset` sert sur l'accueil et dans une fiche du
/// lexique, où l'on ne sélectionne rien.
pub fn fournir_selection() -> Selection {
    let selection = RwSignal::new(BTreeSet::new());
    provide_context(selection);
    selection
}

/// La sélection de la page, ou un ensemble vide et **inerte**.
///
/// Le repli diffère de celui des réglages, et c'est délibéré. Là-bas, un signal
/// constant était une panne muette : les bascules ne faisaient rien alors
/// qu'elles étaient à l'écran. Ici, l'absence de contexte signifie qu'il n'y a
/// **pas d'interface de sélection** — sur l'accueil, dans une fiche — donc rien
/// ne promet quoi que ce soit au lecteur. Un signal vide est le comportement
/// juste, pas un défaut déguisé.
///
/// C'est la règle qui distingue les deux : un repli est acceptable quand il
/// rend une page **cohérente**, et pas seulement quand il l'empêche de tomber.
pub fn selection() -> Option<Selection> {
    use_context::<Selection>()
}

/// Bascule un verset dans la sélection.
///
/// Rend `true` s'il y entre, `false` s'il en sort — l'appelant s'en sert pour
/// annoncer le changement à un lecteur d'écran, qui ne voit pas la surbrillance.
pub fn basculer(selection: Selection, numero: u32) -> bool {
    selection
        .try_update(|s| {
            if s.contains(&numero) {
                s.remove(&numero);
                false
            } else {
                s.insert(numero);
                true
            }
        })
        .unwrap_or(false)
}

/// Le libellé d'un renvoi, tel qu'on l'écrit en français.
///
/// « Bereshit 1:4-6 » et non « Bereshit 1:4,5,6 ». C'est ce qui accompagne le
/// texte copié, et c'est ce qu'un lecteur reconnaîtra : la forme classique des
/// renvois bibliques, celle que le sous-titre du chapitre porte déjà.
///
/// Elle passe par `selection::libelle`, qui **cite `parametre`** : le
/// groupement est donc le même dans le renvoi et dans l'adresse, à l'espace
/// française près. Deux repliements distincts feraient dire au renvoi autre
/// chose qu'au lien qu'il accompagne.
pub fn renvoi(livre: &str, chapitre: u32, numeros: &BTreeSet<u32>) -> String {
    let versets: Vec<u32> = numeros.iter().copied().collect();
    if versets.is_empty() {
        return format!("{livre} {chapitre}");
    }
    format!(
        "{livre} {chapitre}:{}",
        crate::domaine::selection::libelle(&versets)
    )
}

/// La barre qui monte quand des versets sont désignés.
///
/// ## Elle recopie `VerseActionBar` de l'app, elle ne la réinvente pas
///
/// Même dessin — une carte arrondie **détachée des quatre bords**, dont le
/// commentaire Swift donne la raison : « le texte continue de courir derrière
/// elle, et la carte se lit comme un objet qu'on peut écarter, pas comme un
/// morceau de l'écran ».
///
/// Mêmes actions, dans le même ordre : **Copier**, **Partager**, **Tout**.
/// L'app en a deux de plus — *Noter* et les couleurs de surlignage — qui
/// demandent un compte et une synchronisation ; elles viendront avec lui. Et
/// *Image*, qui rend un carré de 1080 px, demande un rendu que le navigateur ne
/// fait pas gratuitement.
///
/// ## Ce que le web change, et rien d'autre
///
/// **Le glissement vers le bas n'existe pas** : c'est un geste tactile, et la
/// webapp se lit aussi à la souris. Le bouton *Effacer* fait le même travail
/// pour les deux, ce que la poignée de l'app ne pourrait pas faire sur un
/// ordinateur.
///
/// **Le partage passe par `navigator.share` quand il existe**, et retombe sur
/// une copie sinon — un ordinateur de bureau n'a pas de feuille de partage
/// système. C'est le seul endroit où la webapp ne peut pas faire ce que fait
/// l'app, et elle le remplace au lieu de le taire.
///
/// ## Elle reste montée, comme la feuille de réglages
///
/// Un `<Show>` l'arracherait du document, et rien ne peut transiter sur ce qui
/// n'existe plus : la fermeture serait sèche là où l'ouverture est douce. Elle
/// est donc toujours là, et **inerte** quand la sélection est vide.
///
/// `inert` est rendu **absent** et non « faux » : c'est un attribut booléen,
/// donc `inert="false"` rendrait la barre inerte tout autant. Sans lui, ses
/// boutons resteraient dans l'ordre de tabulation et dans l'arbre
/// d'accessibilité — invisibles et pourtant atteignables.
#[component]
pub fn BarreDeSelection(
    /// La sélection courante, celle que la page a fournie.
    selection: Selection,
    /// Le nom du livre tel qu'on l'écrit dans un renvoi — « Bereshit ».
    #[prop(into)]
    livre: String,
    /// Le rang de l'unité. Zéro pour une introduction, qui n'en porte pas.
    chapitre: u32,
    /// Le texte de chaque verset, par numéro. Sert à ce qu'on copie.
    textes: std::collections::BTreeMap<u32, String>,
    /// L'identifiant du livre — « bereshit ». Sert à poser une marque.
    #[prop(into)]
    livre_id: String,
    /// L'identifiant de l'unité — « bereshit-1 ».
    #[prop(into)]
    unite_id: String,
) -> impl IntoView {
    let livre_id = StoredValue::new(livre_id);
    let unite_id = StoredValue::new(unite_id);
    // Absentes sans compte : la rangée de couleurs ne s'affiche alors pas.
    let marquage = marques();
    let livre = StoredValue::new(livre);
    let tous: Vec<u32> = textes.keys().copied().collect();
    let tous = StoredValue::new(tous);
    let textes = StoredValue::new(textes);

    let vide = move || selection.with(|s| s.is_empty());
    let note_ouverte = RwSignal::new(false);

    let renvoi_courant = move || selection.with(|s| livre.with_value(|l| renvoi(l, chapitre, s)));

    // L'adresse partagée, avec le domaine en entier : un lien relatif ne se
    // colle pas dans une messagerie, et c'est le domaine qui déclenche
    // l'ouverture de l'app sur les deux plateformes.
    let adresse = move || {
        let numeros: Vec<u32> = selection.with(|s| s.iter().copied().collect());
        let parametre = crate::domaine::selection::parametre(&numeros);
        // **Pas le chemin de la page.** Voir `chemins::a_partager` : les deux
        // liseuses ne savent lire que `/fr/lire/…`, et un lien canonique
        // ouvrirait l'app sur rien chez qui l'a installée.
        let chemin = livre_id
            .with_value(|l| unite_id.with_value(|u| crate::domaine::chemins::a_partager(l, u)));
        let base = format!("{}{chemin}", crate::interface::tete::ORIGINE);
        if parametre.is_empty() {
            base
        } else {
            format!("{base}?v={parametre}")
        }
    };

    // Le texte partagé, **au format de l'app** — `shareText` dans
    // `ChapterView.swift` : les versets joints par une espace, sans leurs
    // numéros, puis le renvoi.
    //
    // Sans numéros parce qu'une citation n'en porte pas : « 1. Quand Elohim »
    // se colle dans un message comme une capture d'écran de logiciel. Et le
    // lien n'y est **pas** — l'app le passe comme un second objet de partage,
    // pour que la messagerie en tire un aperçu au lieu de l'afficher en clair.
    let texte_partage = move || {
        let numeros: Vec<u32> = selection.with(|s| s.iter().copied().collect());
        let corps = textes.with_value(|t| {
            numeros
                .iter()
                .filter_map(|n| t.get(n).map(String::as_str))
                .collect::<Vec<_>>()
                .join(" ")
        });
        format!("{corps}\n\n— {}, La Bible ONT", renvoi_courant())
    };

    view! {
        <div
            class="pointer-events-none fixed inset-x-0 bottom-0 z-40 flex justify-center px-3.5 pb-[calc(0.625rem+env(safe-area-inset-bottom))] transition-all duration-150 ease-out motion-reduce:transition-none"
            class=("translate-y-4", vide)
            class=("opacity-0", vide)
            class=("pointer-events-auto", move || !vide())
            inert=move || vide().then_some("")
            aria-label="Versets sélectionnés"
        >
            // 26 points de rayon, une ombre portée, un filet — les valeurs de
            // `VerseActionBar`. La carte ne touche aucun bord : c'est ce qui la
            // fait lire comme un objet posé sur la page.
            <div class="w-full max-w-mesure rounded-[1.625rem] border border-filet bg-surface-haute px-[1.125rem] pb-3.5 pt-2.5 shadow-2xl">
                // Le renvoi tient la place du titre de navigation, que l'app
                // remplit pendant une sélection — « comme dans Bible Strong ».
                // Sur un site il n'y a pas de barre de navigation à emprunter,
                // donc il vit ici, au-dessus des actions.
                <p class="chiffres-tableau mb-3 text-center text-sm text-encre-douce">
                    {renvoi_courant}
                </p>

                // Les cinq teintes, réparties sur la largeur — la rangée de
                // `VerseActionBar`. Son commentaire donne le choix de forme :
                // « Des carrés arrondis plutôt que des ronds : à cette taille un
                // carré montre plus de couleur, et la distingue mieux d'une
                // pastille de statut. »
                //
                // Elle n'existe que si un compte est ouvert. Sans lui, un
                // surlignage ne serait retenu nulle part — et une couleur qu'on
                // pose et qui disparaît au rechargement est pire qu'une couleur
                // absente.
                {marquage
                    .map(|_| {
                        view! {
                            <div class="mb-3 flex items-stretch border-b border-filet pb-3">
                                {crate::domaine::surlignage::Couleur::toutes()
                                    .into_iter()
                                    .map(|couleur| {
                                        view! {
                                            <Pastille
                                                couleur
                                                selection
                                                livre=livre_id
                                                unite=unite_id
                                            />
                                        }
                                    })
                                    .collect_view()}
                                <Gomme selection livre=livre_id unite=unite_id />
                            </div>
                        }
                    })}

                // **Ce qui ne tient pas défile, plutôt que de se tronquer.**
                //
                // Six libellés en capitales espacées ne tiennent pas sur une
                // ligne de 402 points : `PARTAGER` était coupé en plein mot, et
                // `TOUT` comme `EFFACER` tombaient hors du cadre.
                //
                // ==Une rangée d'actions qui déborde ne perd pas de la place :
                // elle perd des actions.== Celles qui sortaient du cadre étaient
                // injoignables, sans que rien ne le dise.
                //
                // C'est la forme d'`ONTSegments`, et son commentaire nomme le
                // cas : *« au premier cran d'accessibilité — celui où Gloire
                // lit — "Intraduisibles" prenait toute la largeur et les trois
                // autres tombaient à V, T, S. Trois portes devenues illisibles :
                // ce n'est plus une troncature, c'est une disparition. »*
                //
                // Là-bas c'est `ViewThatFits` : la rangée entière d'abord, la
                // même qui défile quand elle ne tient plus. **Ici le navigateur
                // le fait seul** — `overflow-x-auto` avec des tuiles qui ne
                // descendent pas sous leur contenu ne défile que si c'est
                // nécessaire. ==Aucune mesure, aucun seuil deviné== : c'est la
                // même propriété, obtenue par la disposition plutôt que par une
                // branche.
                //
                // Un premier jet repliait la rangée sur deux lignes. Ça marchait
                // et ce n'était pas la forme de l'app, que l'auteur a demandée :
                // *« j'aurais plutôt voulu une rangée scrollable à
                // l'horizontale, comme ce qu'il y a dans l'app dans l'onglet
                // Lexique ».*
                <div class="rail-horizontal flex items-stretch overflow-x-auto">
                    // « Noter » n'apparaît que sur **un seul** verset, et l'app
                    // dit pourquoi : « Une note se rattache à un verset : le
                    // domaine ne sait pas en porter une sur un intervalle, et
                    // faire semblant en écrivant le même texte partout
                    // produirait cinq notes à corriger une à une. »
                    {marquage
                        .map(|_| {
                            view! {
                                <button
                                    type="button"
                                    class="flex-1 min-w-max rounded-xl px-2 py-2 text-sm uppercase tracking-capitales text-accent transition-colors hover:bg-aubergine/40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                                    class=("invisible", move || selection.with(|s| s.len() != 1))
                                    on:click=move |_| note_ouverte.set(true)
                                >
                                    "Noter"
                                </button>
                            }
                        })}
                    <ActionDeSelection
                        libelle="Copier"
                        texte=Callback::new(move |()| texte_partage())
                        efface_apres=true
                        selection
                    />
                    // **L'image**, que ce module disait impossible.
                    //
                    // Son propre commentaire écrivait « Image demande un rendu
                    // que le navigateur ne fait pas gratuitement ». Un
                    // `<canvas>` le fait, sans bibliothèque et sans requête :
                    // la phrase avait le tort d'avoir l'air d'une mesure.
                    //
                    // Le texte est celui du partage — donc **le corps seul**,
                    // déjà dépouillé de ses niveaux. C'est la règle de l'app et
                    // c'est la meilleure raison de tout ce portage : sorti de
                    // la liseuse, l'appareil critique devient une affirmation
                    // sans recours.
                    <crate::interface::design::ImageDePartage
                        texte=Signal::derive(move || texte_partage())
                        renvoi=Signal::derive(move || renvoi_courant())
                    />
                    <ActionDePartage
                        texte=Callback::new(move |()| texte_partage())
                        lien=Callback::new(move |()| adresse())
                    />
                    <ActionSimple
                        libelle="Tout"
                        au_clic=Callback::new(move |()| {
                            tous.with_value(|t| selection.set(t.iter().copied().collect()));
                        })
                    />
                    <ActionSimple
                        libelle="Effacer"
                        au_clic=Callback::new(move |()| selection.update(|s| s.clear()))
                    />
                </div>
            </div>
        </div>

        <FeuilleDeNote
            ouverte=note_ouverte
            selection
            livre=livre_id
            unite=unite_id
            renvoi=Callback::new(move |()| renvoi_courant())
        />
    }
}

/// Écrire une note sur un verset.
///
/// ## Une note implique une couleur
///
/// L'app le fait ainsi, et le site suit : si le verset n'est pas déjà surligné,
/// enregistrer une note pose une marque **or** pour la porter. Sans elle, la
/// note n'aurait aucun support visible — on l'écrirait, et rien à l'écran ne
/// dirait qu'elle existe.
///
/// ## Elle reste montée, comme la barre
///
/// Même raison qu'ailleurs : un `<Show>` arrache l'élément, et rien ne transite
/// sur ce qui n'existe plus. `inert` quand elle est fermée, faute de quoi son
/// champ resterait dans l'ordre de tabulation.
#[component]
fn FeuilleDeNote(
    ouverte: RwSignal<bool>,
    selection: Selection,
    livre: StoredValue<String>,
    unite: StoredValue<String>,
    renvoi: Callback<(), String>,
) -> impl IntoView {
    let texte = RwSignal::new(String::new());

    let enregistrer = move |_| {
        let versets: Vec<u32> = selection.with(|s| s.iter().copied().collect());
        let contenu = texte.get();
        if versets.len() != 1 {
            return;
        }
        let (l, u) = (livre.get_value(), unite.get_value());
        leptos::task::spawn_local(async move {
            // La couleur or par défaut : c'est ce que fait `ReadingModel.setNote`
            // côté app. Une note sans marque serait invisible.
            let _ = crate::api::poser_surlignage(
                l,
                u,
                versets,
                Some("gold".to_string()),
                Some(contenu),
            )
            .await;
        });
        texte.set(String::new());
        ouverte.set(false);
        selection.update(|s| s.clear());
    };

    view! {
        <div
            class="fixed inset-0 z-50 flex items-end justify-center bg-nuit/70 px-4 pb-[calc(1rem+env(safe-area-inset-bottom))] backdrop-blur-sm transition-opacity duration-200 motion-reduce:transition-none sm:items-center"
            class=("pointer-events-none", move || !ouverte.get())
            class=("opacity-0", move || !ouverte.get())
            inert=move || (!ouverte.get()).then_some("")
            on:click=move |_| ouverte.set(false)
        >
            <div
                role="dialog"
                aria-modal="true"
                aria-label="Écrire une note"
                class="w-full max-w-mesure rounded-carte border border-filet bg-surface-haute p-6 shadow-2xl"
                // Sans ça, un clic dans la feuille la fermerait : l'événement
                // remonterait jusqu'au voile qui l'entoure.
                on:click=|evenement| evenement.stop_propagation()
            >
                <p class="chiffres-tableau mb-4 text-sm text-encre-douce">{move || renvoi.run(())}</p>

                <textarea
                    class="mb-5 min-h-32 w-full rounded-carte border border-filet bg-nuit px-4 py-3 text-encre focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                    placeholder="Ce que ce verset vous dit…"
                    prop:value=move || texte.get()
                    on:input=move |e| texte.set(event_target_value(&e))
                ></textarea>

                <div class="flex justify-end gap-3">
                    <button
                        type="button"
                        class="rounded-full px-4 py-2 text-sm uppercase tracking-capitales text-encre-douce transition-colors hover:text-encre"
                        on:click=move |_| ouverte.set(false)
                    >
                        "Annuler"
                    </button>
                    <button
                        type="button"
                        class="rounded-full border border-or/50 px-5 py-2 text-sm uppercase tracking-capitales text-accent transition-colors hover:border-or hover:bg-aubergine/40"
                        on:click=enregistrer
                    >
                        "Enregistrer"
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Une tuile d'action — `ActionTile` de l'app.
///
/// Elles se partagent la largeur à parts égales (`flex-1`), comme le
/// `.frame(maxWidth: .infinity)` de chacune côté Swift. C'est ce qui fait que la
/// barre ne se réorganise pas quand une action apparaît ou disparaît.
///
/// **`min-w-max` en plus, et c'est lui qui fait défiler.** Sans lui, `flex-1`
/// vaut `flex-basis: 0 %` et autorise la tuile à descendre sous la largeur de
/// son texte : les libellés se tassent et débordent du cadre. Avec lui, une
/// tuile ne passe jamais sous son contenu — donc la rangée dépasse, donc elle
/// défile, et seulement quand il le faut.
///
/// ==Ce qui décide du défilement n'est pas le conteneur, c'est le plancher de ce
/// qu'il porte.==
#[component]
fn ActionSimple(libelle: &'static str, au_clic: Callback<(), ()>) -> impl IntoView {
    view! {
        <button
            type="button"
            class="flex-1 min-w-max rounded-xl px-2 py-2 text-sm uppercase tracking-capitales text-encre-douce transition-colors hover:bg-aubergine/40 hover:text-encre focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            on:click=move |_| au_clic.run(())
        >
            {libelle}
        </button>
    }
}

/// Copier, avec l'accusé de réception que l'app n'a pas besoin de donner.
///
/// Sur iOS, `UIPasteboard` est instantané et le geste est tactile : on sent
/// qu'il a eu lieu. Dans un navigateur, rien ne bouge — et un geste sans retour
/// se répète. Le libellé bascule donc en « Copié » deux secondes.
///
/// L'app **vide la sélection** après avoir copié (`selection.removeAll()`), et
/// on fait pareil : c'est ce qui dit que le geste est consommé.
// `selection` et `efface_apres` ne servent qu'au navigateur : côté serveur, le
// clic n'existe pas. Le `cfg_attr` vaut mieux qu'un préfixe `_`, qui les
// rendrait muettes des deux côtés et ferait perdre le nom au lecteur.
#[cfg_attr(not(feature = "hydrate"), allow(unused_variables))]
#[component]
fn ActionDeSelection(
    libelle: &'static str,
    texte: Callback<(), String>,
    efface_apres: bool,
    selection: Selection,
) -> impl IntoView {
    let copie = RwSignal::new(false);

    let au_clic = move |_| {
        let _contenu = texte.run(());
        #[cfg(feature = "hydrate")]
        if let Some(fenetre) = web_sys::window() {
            let _ = fenetre.navigator().clipboard().write_text(&_contenu);
        }
        copie.set(true);
        #[cfg(feature = "hydrate")]
        {
            let selection = selection;
            set_timeout(
                move || {
                    copie.set(false);
                    if efface_apres {
                        selection.update(|s| s.clear());
                    }
                },
                std::time::Duration::from_millis(900),
            );
        }
    };

    view! {
        <button
            type="button"
            class="flex-1 min-w-max rounded-xl px-2 py-2 text-sm uppercase tracking-capitales text-accent transition-colors hover:bg-aubergine/40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            aria-live="polite"
            on:click=au_clic
        >
            {move || if copie.get() { "Copié" } else { libelle }}
        </button>
    }
}

/// Partager — la feuille du système quand elle existe, une copie sinon.
///
/// `navigator.share` n'existe que sur mobile et dans quelques navigateurs de
/// bureau. **Le repli n'est pas une dégradation cachée** : le libellé dit
/// « Copié » quand c'est ce qui s'est passé, pour qu'on n'aille pas chercher une
/// feuille de partage qui ne viendra pas.
///
/// Le texte et le lien voyagent **séparés**, comme dans l'app : la messagerie
/// prend le texte, et ce qui sait lire une URL en tire un aperçu. Les coller
/// ensemble donnerait une adresse en clair au milieu d'une citation.
#[component]
fn ActionDePartage(texte: Callback<(), String>, lien: Callback<(), String>) -> impl IntoView {
    let etat = RwSignal::new("Partager");

    let au_clic = move |_| {
        let _t = texte.run(());
        let _l = lien.run(());
        #[cfg(feature = "hydrate")]
        {
            use wasm_bindgen::{JsCast, JsValue};
            let Some(fenetre) = web_sys::window() else {
                return;
            };
            let navigateur = fenetre.navigator();
            let donnees = js_sys::Object::new();
            let _ = js_sys::Reflect::set(&donnees, &"text".into(), &JsValue::from_str(&_t));
            let _ = js_sys::Reflect::set(&donnees, &"url".into(), &JsValue::from_str(&_l));

            // `share` n'est pas déclaré par web-sys sur toutes les cibles : on
            // le cherche sur l'objet plutôt que de le supposer. Absent, on
            // copie — et on le dit.
            let partage = js_sys::Reflect::get(&navigateur, &"share".into()).ok();
            let disponible = partage.as_ref().is_some_and(|p| p.is_function());

            if disponible {
                if let Some(f) = partage.and_then(|p| p.dyn_into::<js_sys::Function>().ok()) {
                    let _ = f.call1(&navigateur, &donnees);
                }
            } else {
                let _ = navigateur.clipboard().write_text(&format!("{_t}\n{_l}"));
                etat.set("Copié");
                set_timeout(
                    move || etat.set("Partager"),
                    std::time::Duration::from_millis(1200),
                );
            }
        }
    };

    view! {
        <button
            type="button"
            class="flex-1 min-w-max rounded-xl px-2 py-2 text-sm uppercase tracking-capitales text-accent transition-colors hover:bg-aubergine/40 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            aria-live="polite"
            on:click=au_clic
        >
            {move || etat.get()}
        </button>
    }
}

/// Une teinte à poser, et la cible tactile qui va avec.
///
/// Le carré fait **34 pixels**, comme l'app — mais la cible prend toute la
/// colonne. Le commentaire de l'app explique pourquoi, et ça vaut pour un doigt
/// sur un écran de téléphone autant que sur iOS : « La cible s'arrêtait au carré
/// dessiné — 34 points, sous le minimum d'Apple. Elle prend maintenant toute la
/// colonne, sans que le carré change de taille. »
#[component]
fn Pastille(
    couleur: crate::domaine::surlignage::Couleur,
    selection: Selection,
    livre: StoredValue<String>,
    unite: StoredValue<String>,
) -> impl IntoView {
    let poser = move |_| {
        let versets: Vec<u32> = selection.with(|s| s.iter().copied().collect());
        if versets.is_empty() {
            return;
        }
        let (l, u) = (livre.get_value(), unite.get_value());
        let cle = couleur.cle().to_string();
        leptos::task::spawn_local(async move {
            // Le résultat n'est pas attendu : la marque est déjà à l'écran, et
            // un échec réseau ne doit pas défaire ce que le lecteur vient de
            // faire. La prochaine synchronisation rétablira l'accord.
            let _ = crate::api::poser_surlignage(l, u, versets, Some(cle), None).await;
        });
        selection.update(|s| s.clear());
    };

    view! {
        <button
            type="button"
            class="flex flex-1 items-center justify-center rounded-xl py-1 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            aria-label=format!("Surligner en {}", couleur.nom())
            on:click=poser
        >
            <span
                class="block size-[34px] rounded-[9px] border border-encre/10"
                style=format!("background-color: {}", couleur.teinte())
            ></span>
        </button>
    }
}

/// Retirer la marque — et c'est une **pierre tombale** qu'on envoie.
///
/// L'app l'a appris à ses dépens : « Supprimer physiquement un surlignage ne se
/// synchronise pas : l'appareil qui efface n'a plus rien à envoyer, et celui qui
/// reçoit ne voit qu'un objet manquant — indistinguable d'un objet qu'il n'a pas
/// encore. Il le renvoie donc, et le surlignage ressuscite au prochain échange. »
#[component]
fn Gomme(
    selection: Selection,
    livre: StoredValue<String>,
    unite: StoredValue<String>,
) -> impl IntoView {
    let effacer = move |_| {
        let versets: Vec<u32> = selection.with(|s| s.iter().copied().collect());
        if versets.is_empty() {
            return;
        }
        let (l, u) = (livre.get_value(), unite.get_value());
        leptos::task::spawn_local(async move {
            let _ = crate::api::poser_surlignage(l, u, versets, None, None).await;
        });
        selection.update(|s| s.clear());
    };

    view! {
        <button
            type="button"
            class="flex flex-1 items-center justify-center rounded-xl py-1 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            aria-label="Retirer le surlignage"
            on:click=effacer
        >
            // Un cercle **tracé** et non rempli, comme l'app : il ne propose pas
            // une couleur, il en retire une.
            <span class="flex size-[34px] items-center justify-center rounded-full border border-encre/20 text-encre-douce">
                <svg
                    viewBox="0 0 24 24"
                    class="size-4"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.8"
                    aria-hidden="true"
                >
                    <path d="M4 20h16" stroke-linecap="round" />
                    <path
                        d="M14.5 4.5 20 10a1.5 1.5 0 0 1 0 2.1l-6 6H8l-3.5-3.5a1.5 1.5 0 0 1 0-2.1l8-8a1.5 1.5 0 0 1 2 0Z"
                        stroke-linejoin="round"
                    />
                </svg>
            </span>
        </button>
    }
}
