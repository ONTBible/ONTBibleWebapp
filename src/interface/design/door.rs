use leptos::prelude::*;

/// Le seuil de l'accueil — deux vantaux qui s'écartent, et l'on passe.
///
/// L'ouverture dit « Entrer » depuis le premier jour, et le bouton sautait à
/// une ancre. Le mot promettait un seuil ; la page n'en franchissait aucun.
///
/// ## Derrière la porte, il y a le contenu — pas un décor
///
/// Le premier montage posait la scène **avant** le bloc du verset et lui
/// donnait un décor à elle. On ouvrait donc sur une image, puis on arrivait sur
/// le verset : deux temps là où il n'en fallait qu'un, et la porte ne donnait
/// sur rien.
///
/// Elle **enveloppe** maintenant ce qu'elle cache. Ce qu'on voit à travers la
/// fente est le bloc lui-même, à sa vraie place dans le document — dans le HTML
/// du serveur, lisible par un moteur, lisible par un lecteur d'écran, et
/// simplement là quand la porte n'existe pas. C'est ce qui rend l'ornement
/// acceptable : il ne s'interpose devant rien qu'il n'ait d'abord porté.
///
/// ## Le clic et le défilement jouent la même chose
///
/// La scène est pilotée par la position de défilement. Le clic sur « Entrer »
/// ne fait donc rien d'autre que **déplacer le défilement** — il n'y a pas une
/// seconde animation à tenir d'accord avec la première.
///
/// Le saut d'ancre du navigateur y suffisait presque, `scroll-behavior: smooth`
/// étant déjà posé sur `html`. Presque : sa durée est fixe et courte — trois à
/// cinq dixièmes de seconde quelle que soit la distance — et la porte s'ouvrait
/// d'un claquement. Un seuil se franchit, il ne se traverse pas au pas de
/// course. D'où [`traverse`], qui n'existe que pour donner sa durée à un
/// mouvement que le navigateur ne sait pas ralentir.
///
/// La forme est dans `style/main.css`, sous « Le seuil », y compris le repli et
/// la garde de mouvement réduit. Ce fichier ne pose que la structure.
/// The scanned materials, in `public/images/`: colour then relief for the
/// wall, the wood and the floor. Preloaded by the page, bound by the renderer
/// in this order.
pub(super) const TEXTURES: [&str; 6] = [
    "temple-wall-color.webp",
    "temple-wall-relief.webp",
    "temple-wood-color.webp",
    "temple-wood-relief.webp",
    "temple-floor-color.webp",
    "temple-floor-relief.webp",
];

/// The anchor of what stands behind the door: the homepage's, and « Entrer »'s
/// from every other page.
pub const INSIDE: &str = "aujourd-hui";

#[component]
pub fn Door(
    /// L'ancre du bloc enveloppé — c'est vers elle que pointe « Entrer ».
    #[prop(into)]
    id: String,
    children: Children,
) -> impl IntoView {
    // The door's six textures are asked for with the HTML, not when the wasm
    // wakes up: by the time the reader scrolls to the door it already has its
    // stone and its wood (Gloire, 24 December 2026: « charge les éléments dès
    // l'arrivée sur la page, pas à leur apparition »). Only where the door can
    // run — a reader who asked for less motion never sees it.
    let preloads = TEXTURES
        .iter()
        .map(|name| {
            view! {
                <leptos_meta::Link
                    rel="preload"
                    href=super::image(name)
                    as_="image"
                    media="(prefers-reduced-motion: no-preference)"
                />
            }
        })
        .collect_view();

    view! {
        {preloads}
        // The temple itself is drawn behind every page of the showcase by
        // `Temple`, mounted by `App`: this threshold is where its door
        // stands. Where it does not run, the CSS door below is the door.
        <div id=id class="threshold">
            <div class="threshold-stage">
                // Le fond, c'est-à-dire le contenu. Il n'y a pas de décor ici :
                // ce qu'on voit par la fente est ce qu'on est venu chercher.
                <div class="threshold-backdrop">{children()}</div>

                // Et la porte par-dessus, qui ne cache rien de durable : elle
                // ne porte aucun contenu, aucun élément focalisable, et ne
                // prend pas le clic. Un lecteur d'écran traverse le bloc sans
                // jamais la rencontrer.
                <div aria-hidden="true" class="threshold-glow"></div>

                // Le portique — tout ce qui est bâti, et qui avance d'un bloc.
                //
                // Le mur grandit avec la caméra ; si les battants ne
                // grandissaient pas avec lui, une bande de fond s'ouvrirait
                // entre le linteau et eux dès le premier dixième de course. Ce
                // qui se tient doit avancer ensemble, donc être enveloppé
                // ensemble.
                <div aria-hidden="true" class="threshold-portal">
                    <div class="threshold-leaf threshold-leaf--l"></div>
                    <div class="threshold-leaf threshold-leaf--r"></div>

                    // Le mur percé d'une arche. Il se pose **au-dessus** des
                    // battants et non autour : c'est son ombre portée qui peint
                    // la nuit, et un battant qui s'ouvre disparaît derrière lui,
                    // comme une porte dans son tableau. Il porte aussi le tympan
                    // et le linteau, calés sur l'arche sans rien à accorder.
                    <div class="threshold-reveal"></div>
                </div>
            </div>
        </div>
    }
}

/// Franchir le seuil à la vitesse d'un seuil.
///
/// Rend le gestionnaire de clic à poser sur le bouton qui pointe `#<anchor>`.
///
/// ## Ce qu'il corrige, et rien d'autre
///
/// Le saut d'ancre natif marche déjà, et il glisse — `scroll-behavior: smooth`
/// est posé sur `html`. Mais sa durée est **fixe et courte**, indépendante de
/// la distance : la scène du seuil se traversait en quatre dixièmes de seconde
/// et la porte claquait. Aucun réglage CSS ne la gouverne.
///
/// Il ne fait donc que déplacer le défilement, sur une durée choisie. La scène
/// reste pilotée par la position, comme au doigt — il n'y a pas deux animations
/// à tenir d'accord.
///
/// ## Il se désiste quand il n'y a pas de seuil
///
/// Si la scène ne dépasse pas la fenêtre, c'est qu'il n'y a pas de porte :
/// navigateur sans animations au défilement, ou lecteur qui a demandé moins de
/// mouvement. Il rend alors la main **sans empêcher le comportement par
/// défaut**, et le navigateur fait son saut d'ancre.
///
/// C'est une mesure et non une requête média, et c'est ce qui la rend juste :
/// elle constate l'état réel de la page au lieu de rejouer le raisonnement de
/// la feuille de style. Le jour où la garde du CSS change, ceci suit sans qu'on
/// y touche — deux endroits qui décident la même chose finissent toujours par
/// en décider deux différentes.
pub fn traverse(anchor: &'static str) -> impl Fn(leptos::ev::MouseEvent) + Clone + 'static {
    move |event: leptos::ev::MouseEvent| {
        let _ = (&event, anchor);
        #[cfg(feature = "hydrate")]
        crossing::launch(&event, anchor);
    }
}

/// La durée d'un seuil.
///
/// Quatre dixièmes de seconde — ce que donne le navigateur — se lisent comme un
/// claquement. Un seuil se franchit posément : on voit la fente s'ouvrir, la
/// lumière venir, et l'on est dedans.
///
/// 1,6 s tenait pour la porte CSS. Depuis que le clic emmène dans un temple —
/// la façade qui s'approche, les battants, le rai, la salle —, c'était trop
/// rapide (Gloire, 24 décembre 2026) : 4,2 s.
#[cfg(feature = "hydrate")]
const DURATION: f64 = 4200.0;

#[cfg(feature = "hydrate")]
mod crossing {
    use leptos::prelude::*;

    pub fn launch(event: &leptos::ev::MouseEvent, anchor: &'static str) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(element) = document().get_element_by_id(anchor) else {
            return;
        };

        // La scène ne dépasse pas la fenêtre : il n'y a pas de porte à
        // traverser, donc rien à ralentir. On laisse le navigateur sauter.
        if arrival(&window, &element).is_none() {
            return;
        }

        event.prevent_default();

        // Transitions cut (`temple_controls.rs`): inside at once.
        if !crate::interface::design::door_gl::walks() {
            if let Some(y) = arrival(&window, &element) {
                apply(&window, y);
            }
            return;
        }

        let origin = window.scroll_y().unwrap_or(0.0);
        // From farther in, the page would roll back and the eye with it:
        // walk there instead, facing the way.
        let past = arrival(&window, &element).is_some_and(|y| origin > y + 40.0);
        if past && crate::interface::design::door_gl::walk_back_inside() {
            return;
        }
        let Some(clock) = window.performance() else {
            return;
        };
        step(anchor, origin, clock.now());
    }

    /// Où il faut être quand la porte est grande ouverte.
    ///
    /// `contain 100%` : le bas de la scène contre le bas de la fenêtre. Rend
    /// `None` quand la scène ne dépasse pas la fenêtre — il n'y a alors pas de
    /// porte, et rien à traverser.
    fn arrival(window: &web_sys::Window, element: &web_sys::Element) -> Option<f64> {
        let bounds = element.get_bounding_client_rect();
        let height = window.inner_height().ok()?.as_f64()?;
        let travel = bounds.height() - height;
        (travel > 1.0).then(|| window.scroll_y().unwrap_or(0.0) + bounds.top() + travel)
    }

    /// La cible est **recalculée à chaque image**, et c'est ce qui rend la
    /// traversée solide sur un téléphone.
    ///
    /// Safari rétracte sa barre d'adresse dès qu'on défile. Le Hero est mesuré
    /// en `dvh` — la règle du site — donc il **grandit** à ce moment-là, et
    /// tout ce qui est en dessous descend d'une centaine de points. Une cible
    /// calculée une fois au clic devient alors fausse en plein vol : la fin du
    /// mouvement tombe cent points trop haut, et la porte s'arrête avant
    /// d'être ouverte.
    ///
    /// Relue à chaque image, elle suit la mise en page. Le mouvement reste
    /// linéaire — c'est la destination qui bouge, pas la vitesse — et il se
    /// corrige tout seul au lieu de se casser.
    fn step(anchor: &'static str, origin: f64, start: f64) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(clock) = window.performance() else {
            return;
        };
        let Some(element) = document().get_element_by_id(anchor) else {
            return;
        };
        let Some(arrival) = arrival(&window, &element) else {
            return;
        };

        // **Linéaire, et il faut qu'il le soit.**
        //
        // Une cubique en S était en place, au motif qu'un mouvement à vitesse
        // constante « se lit comme un mécanisme ». C'est vrai d'une animation
        // qu'on regarde. Ça ne l'est pas ici : la porte n'est pas animée, elle
        // est **pilotée par la position**. Toute inflexion de la vitesse du
        // défilement devient donc une inflexion de l'ouverture — la porte ne
        // bougeait presque pas au départ, se précipitait au milieu, et rampait
        // à la fin.
        //
        // L'adoucissement d'un défilement et l'adoucissement d'une porte sont
        // deux décisions distinctes, et les superposer revient à composer deux
        // courbes dont on n'a choisi ni l'une ni l'autre. La courbe de la porte
        // est déjà dans `style/main.css` — la rotation, l'échelle à la
        // puissance quatre, les rais en parabole. Le défilement, lui, ne fait
        // que dérouler le temps.
        let progress = ((clock.now() - start) / super::DURATION).clamp(0.0, 1.0);
        apply(&window, origin + (arrival - origin) * progress);

        if progress < 1.0 {
            request_animation_frame(move || step(anchor, origin, start));
        }
    }

    /// Poser le défilement à une position, **sèchement**.
    ///
    /// `window.scrollTo(x, y)` hérite du `scroll-behavior` de la feuille — et
    /// `html` porte `smooth`. Chaque appel relançait donc un défilement doux du
    /// navigateur vers la position demandée, soixante fois par seconde : deux
    /// animations sur la même page, chacune corrigeant l'autre.
    ///
    /// Ça ne se lit pas comme un ralenti, ça se lit comme des à-coups. Mesuré
    /// sur son enregistrement : pendant la traversée, des images perdues et des
    /// sauts où l'écran change presque entièrement d'une image à l'autre. On
    /// cherche alors la latence du côté du rendu — et le rendu n'y était pour
    /// rien.
    ///
    /// `behavior: instant` coupe la seconde animation. La position demandée est
    /// la position obtenue.
    fn apply(window: &web_sys::Window, y: f64) {
        let options = web_sys::ScrollToOptions::new();
        options.set_left(0.0);
        options.set_top(y);
        options.set_behavior(web_sys::ScrollBehavior::Instant);
        window.scroll_to_with_scroll_to_options(&options);
    }
}
