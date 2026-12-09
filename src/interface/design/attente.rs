//! Ce qui occupe la place avant que le contenu n'arrive.
//!
//! ## Pourquoi une forme, et pas trois points
//!
//! Les zones du compte attendaient derrière un `…` d'une ligne, là où le
//! contenu en fait cinq ou dix. Quand la réponse arrivait, **tout ce qui était
//! en dessous descendait d'un coup** — mesuré sur un enregistrement d'écran à
//! 120 images par seconde le 9 décembre 2026 : le saut dure soixante-dix
//! millisecondes, assez pour qu'un lecteur le voie et pas assez pour qu'il
//! comprenne ce qui a bougé.
//!
//! > ==Un indicateur d'attente qui n'occupe pas la place du contenu ne retarde
//! > pas le saut, il le fabrique.== Sans lui, la page serait simplement vide à
//! > cet endroit puis remplie ; avec lui, elle est remplie deux fois, à deux
//! > hauteurs.
//!
//! ## Ce qu'on réserve, et ce qu'on ne promet pas
//!
//! On ne dessine pas le contenu futur — on n'en connaît ni le nom, ni la
//! longueur de la bio, ni le nombre de surlignages. On réserve une **hauteur
//! plausible**, construite dans les mêmes unités que le texte : des barres
//! d'une hauteur de ligne (`1lh`), espacées comme des lignes.
//!
//! C'est ce qui le rend juste quand le lecteur agrandit le corps du texte —
//! ==une réserve en pixels serait fausse exactement pour qui en a le plus
//! besoin.==
//!
//! ## Et il ne s'adresse à personne
//!
//! `aria-hidden` : un lecteur d'écran n'a rien à faire de barres grises, et
//! `Suspense` annonce déjà l'arrivée du contenu. Le mouvement se retire sous
//! `prefers-reduced-motion`, comme partout ailleurs dans ce dépôt.

use leptos::prelude::*;

/// Une zone qui attend, à la hauteur de ce qui viendra.
#[component]
pub fn Attente(
    /// Combien de lignes de texte la zone portera une fois remplie.
    #[prop(default = 2)]
    lignes: usize,
    /// Une pastille ronde et deux lignes en tête — un portrait et son nom.
    #[prop(optional)]
    portrait: bool,
    /// Une forme de bouton sous le texte.
    #[prop(optional)]
    bouton: bool,
) -> impl IntoView {
    // La dernière barre est plus courte : une ligne pleine jusqu'au bord se lit
    // comme un bloc, pas comme du texte en train d'arriver.
    let largeur = move |rang: usize| {
        if rang + 1 == lignes {
            "w-3/5"
        } else {
            "w-full"
        }
    };

    view! {
        <div class="attente" aria-hidden="true">
            {portrait
                .then(|| {
                    view! {
                        <div class="mb-4 flex items-center gap-4">
                            <div class="size-14 shrink-0 rounded-full bg-surface-haute"></div>
                            <div class="flex-1 space-y-2">
                                <div class="h-[1lh] w-2/5 rounded bg-surface-haute"></div>
                                <div class="h-[1lh] w-1/4 rounded bg-surface-haute"></div>
                            </div>
                        </div>
                    }
                })}
            <div class="space-y-2">
                {(0..lignes)
                    .map(|rang| {
                        view! {
                            <div class=format!(
                                "h-[1lh] rounded bg-surface-haute {}",
                                largeur(rang),
                            )></div>
                        }
                    })
                    .collect_view()}
            </div>
            {bouton
                .then(|| {
                    view! { <div class="mt-4 h-11 w-40 rounded-full bg-surface-haute"></div> }
                })}
        </div>
    }
}
