use leptos::prelude::*;

/// Un bloc de page — la primitive de mise en page du site.
///
/// Il touche les deux bords de l'écran et rétablit la **mesure** à
/// l'intérieur : le fond respire, le texte reste lisible.
///
/// ## Un écran par bloc
///
/// Chaque bloc occupe au moins la hauteur de la fenêtre, et son contenu y est
/// centré. C'est ce qui transforme l'alternance des fonds en **rythme** : sans
/// cette hauteur, les bandes épousaient la longueur des textes et se lisaient
/// comme des rayures posées au hasard.
///
/// `min-h-dvh` et non `h-screen`, pour deux raisons distinctes :
///
/// - **minimale**, pas fixe : la comparaison ou une page légale dépassent un
///   écran, et une hauteur fixe les couperait ;
/// - **`dvh`** et non `vh` : sur un téléphone, `vh` compte la fenêtre sans la
///   barre d'adresse, qui se rétracte au défilement. Chaque bloc sauterait de
///   quelques dizaines de pixels au premier geste.
///
/// ## La lumière
///
/// Tous les blocs portent la voûte, mais **assourdie** : la même lumière que
/// l'ouverture, quatre fois plus basse. `light` la remonte à pleine force,
/// et c'est à réserver à deux ou trois moments — sur une page où tout est
/// éclairé, plus rien ne l'est.
#[component]
pub fn Block(
    /// Remonte la lumière à pleine force.
    #[prop(optional)]
    light: bool,
    /// Élargit la mesure — pour ce qui n'est pas du texte courant.
    #[prop(optional)]
    wide: bool,
    /// La mesure d'une **page** plutôt que celle d'une phrase.
    ///
    /// C'est `pageWidth` contre `readingWidth` chez l'app : une liste, une
    /// carte, un panneau de réglages. Ils ne se lisent pas d'un bout à
    /// l'autre — l'œil y saute d'un intitulé à sa valeur —, et les borner à la
    /// mesure d'un verset pose le compteur au milieu de la ligne au lieu du
    /// bord.
    ///
    /// **Exclusif de `wide`**, et il faut que ça le soit dans le balisage :
    /// c'est exactement le piège raconté plus bas, un cran plus loin. Le
    /// calcul se fait donc en amont, en une fois.
    #[prop(optional)]
    page: bool,
    /// **Sans la voûte ni le filet** — un écran d'app, pas une section de page.
    ///
    /// La voûte est l'éclairage de l'**édition** : une lueur d'aubergine en
    /// haut, la nuit qui reprend vers le bas, de sorte que la lumière semble
    /// venir d'au-dessus du texte. Elle est dessinée avec `--color-aubergine`,
    /// qui est **la marque** et ne suit donc aucun thème.
    ///
    /// Posée sur parchemin, elle devient une brume rose derrière le texte —
    /// c'est ce que l'auteur a vu, et c'est le défaut que le §8 undecies avait
    /// déjà relevé sur le massif de l'accueil, mot pour mot : *« posés sur du
    /// parchemin, le massif devient une forme violette sur de la crème »*.
    ///
    /// Le filet part avec : il dit « nouvelle section » dans une page qui en
    /// enchaîne plusieurs. Un écran de webapp n'en a qu'une.
    #[prop(optional)]
    bare: bool,
    /// L'ancre, pour qu'un lien de la page puisse y mener.
    #[prop(optional, into)]
    id: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <section
            id=id
            // **Trois états d'éclairage, donc une classe calculée.** À
            // spécificité égale, trois `class=(…)` se départagent par l'ordre
            // de la feuille — le piège de `max-w-measure`, et celui que ce
            // fichier raconte déjà dix lignes plus bas.
            // **Sous `bare`, l'écran commence en haut.** Un `Block` d'édition centre
            // son contenu et le borde de 96 px : il s'ouvre comme une affiche.
            // Un écran d'app ne s'ouvre pas, il **est là** — son titre se pose
            // sous la barre d'état. Comparé au simulateur le 10 décembre 2026,
            // le site laissait 85 pt de vide au-dessus de chaque écran de la
            // webapp, là où l'app n'en laisse aucun.
            class=if bare {
                "flex min-h-dvh flex-col"
            } else if light {
                "flex min-h-dvh flex-col justify-center border-t border-hairline/50 vault"
            } else {
                "flex min-h-dvh flex-col justify-center border-t border-hairline/50 low-vault"
            }
        >
            // Les deux largeurs sont **exclusives**, et il faut qu'elles le
            // soient dans le balisage, pas seulement dans l'intention.
            //
            // Ce composant portait `max-w-measure` en dur *plus* `max-w-wide`
            // en conditionnel. Les deux classes se retrouvaient sur l'élément,
            // à spécificité égale — et à spécificité égale, c'est l'ordre de la
            // **feuille de style** qui tranche, pas celui de l'attribut. Or
            // Tailwind range `max-w-measure` après `max-w-wide`. Le prop
            // `wide` ne faisait donc rien, nulle part, depuis le premier jour :
            // la comparaison de l'accueil — la pièce qui porte tout le site —
            // se composait sur 38 rem au lieu de 52, et ses deux colonnes
            // tombaient à 230 et 330 px, où le texte se césurait à chaque ligne.
            //
            // Un défaut de ce genre ne se voit pas : la page ne casse pas, elle
            // est juste étroite, et rien ne dit qu'elle devrait l'être moins.
            // Trois prétendants maintenant, donc la classe se **calcule** au
            // lieu de s'empiler : à trois `class=(…)`, deux peuvent être vrais
            // à la fois, et c'est encore l'ordre de la feuille qui trancherait.
            // `wide` l'emporte, étant la plus large — un appel qui demande les
            // deux demande de la place.
            // En haut, la barre d'état puis `spacing.m` (12 pt) : ce que
            // l'app laisse entre l'heure et sa barre de navigation. En bas, la
            // marge reste — la barre d'onglets flotte par-dessus.
            <div class=format!(
                "inner-block mx-auto w-full px-6 {} {}",
                if bare {
                    "pt-[calc(env(safe-area-inset-top)+0.75rem)] pb-24 lg:pt-8"
                } else {
                    "py-24"
                },
                if wide {
                    "max-w-large"
                } else if page {
                    "max-w-page"
                } else {
                    "max-w-measure"
                },
            )>
                {children()}
            </div>
        </section>
    }
}
