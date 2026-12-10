use leptos::prelude::*;

use crate::interface::design::{provide_preferences, ReadingPage, SettingsControls};
use crate::interface::head::Head;

/// `/fr/account/reading` — les réglages de lecture, en page.
///
/// ## Le chemin qui manquait
///
/// Ils ne vivaient que dans la feuille « aA », montée sur un **passage**
/// seulement. Depuis la Bible, le Lexique, Qahal ou Chuqqot, il n'y avait
/// aucun moyen d'y arriver — et la ligne « Réglages de lecture » de l'onglet
/// « Vous » menait à la Bible, c'est-à-dire à un écran sans ce bouton.
///
/// L'auteur l'a trouvé, et sa question disait le soupçon naturel : *« est-ce
/// que c'est parce que je ne suis pas connecté ? »* Non — tout vit dans
/// `localStorage` depuis toujours. Ce qui manquait était un **chemin**, pas un
/// droit, et c'est le pire des deux : un réglage qu'on croit réservé se cherche
/// une fois, puis plus jamais.
///
/// ## Deux chemins, un seul écran
///
/// C'est ce que fait l'app : `YouTab` pousse `ReadingSettingsSheet` comme une
/// destination, **en plus** de la barre d'outils du chapitre. Le site a donc la
/// feuille dans un chapitre — où l'on décide au milieu d'une lecture, sans la
/// quitter — et cette page ailleurs.
///
/// Un seul jeu de bascules les alimente : les dupliquer aurait fait deux
/// vérités à tenir d'accord.
#[component]
pub fn Settings() -> impl IntoView {
    // **Sous la webapp, l'adresse n'a pas de page** : elle ouvre la feuille du
    // compte sur « Lecture », par-dessus la Bible — comme `/account`. Même
    // route, même vue dans les deux arbres ; c'est la vue qui se départage.
    if !crate::interface::tree::under_edition() {
        return view! { <super::read::Read /> }.into_any();
    }
    let preferences = provide_preferences();

    view! {
        // Ce n'est pas une page qu'un moteur doit servir : elle ne porte aucun
        // contenu, seulement des interrupteurs, et elle est vide sans
        // JavaScript.
        <Head
            title="Réglages de lecture"
            description="Thème, fonte, taille, interligne et niveaux du texte — la liseuse \
                         de La Bible ONT se règle sans compte."
            path=crate::domain::paths::settings(crate::interface::tree::current_tree())
            no_index=true
        />

        // **Sous « Vous », et non sous la Bible.**
        //
        // Elle était à `/fr/webapp/settings`, donc l'onglet **Bible**
        // s'allumait en y arrivant — on partait de « Vous » et l'on se
        // retrouvait ailleurs. Et la mémoire de l'onglet Bible retenait cette
        // page comme sa dernière place : y revenir ramenait aux réglages au
        // lieu du corpus.
        //
        // C'est la structure de l'app : `YouTab` pousse `ReadingSettingsSheet`
        // comme une destination **de son onglet**. L'adresse le dit maintenant.
        <ReadingPage
            list=true
            fil=vec![(crate::domain::paths::account(crate::interface::tree::current_tree()), "Compte".to_string())]
            title="Lecture"
        >
            <div class="max-w-measure">
                <SettingsControls preferences />
            </div>
        </ReadingPage>
    }
    .into_any()
}
