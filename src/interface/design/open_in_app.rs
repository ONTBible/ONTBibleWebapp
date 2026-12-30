//! La bande qui demande où lire — ici, ou dans l'application.
//!
//! Le modèle est celui de Notion, demandé par l'auteur le 9 décembre 2026 : la
//! page se charge **toujours**, puis elle propose. Le raisonnement qui l'impose
//! vit dans [`crate::interface::opening`] ; ce fichier-ci n'en porte que la
//! forme.
//!
//! ## Une bande, pas une fenêtre modale
//!
//! Un lecteur qui l'ignore doit pouvoir lire. Une modale demanderait une
//! réponse avant le texte, c'est-à-dire exactement ce qu'on vient de retirer au
//! système : ==remplacer un enlèvement par un barrage ne rend pas le choix au
//! lecteur, ça change qui le lui prend==.
//!
//! ## Elle n'est pas dans le HTML du serveur
//!
//! Le choix vit dans `localStorage`, que le serveur ne voit pas. Rendre la
//! bande côté serveur la montrerait une fraction de seconde à qui a déjà
//! répondu. Elle monte donc après l'hydratation, avec le mouvement de
//! `se-apply` — c'est le patron du bouton « aA », et sans ce mouvement une
//! apparition tardive se lit comme un défaut de chargement.
//!
//! ## Et elle ne sera pas toujours vue
//!
//! Relevé par la session Android : son filtre d'intention ne change que par
//! une version du Play Store, donc une partie du parc continuera longtemps
//! d'intercepter `/fr/lire/…` sans jamais afficher cette bande. **Ce n'est pas
//! un défaut, c'est l'ancien comportement qui survit** — mais rien ici ne doit
//! supposer d'avoir été vu.

use leptos::prelude::*;

use crate::interface::opening::{app_path, read, remember, Opening};

/// Propose l'application, une fois, sur n'importe quel appareil.
///
/// ## Pourquoi plus de restriction au tactile
///
/// Le premier jet la bornait à `pointer: coarse` — « ouvrir dans l'app, c'est
/// un téléphone ». **C'était faux ici : il existe une app macOS**, et Gloire
/// l'a constaté en cherchant la bande sur son Mac.
///
/// ==Une restriction tirée de l'usage général d'un motif se trompe dès que le
/// projet qui l'emploie n'est pas le cas général.== Notion l'affiche sur
/// bureau pour exactement cette raison.
///
/// ## Elle lit la vue, elle ne la reçoit pas
///
/// Montée par `ReadingPage`, elle est donc sur **toutes** les pages du
/// lecteur et nulle part ailleurs — par construction, sans table de chemins à
/// tenir d'accord.
///
/// Le chemin ne sert qu'à **choisir la destination**, jamais à décider de
/// l'affichage : un passage ouvre ce passage, le reste ouvre l'app là où elle
/// en était. C'est la nuance que le §8 undecies avait payée — décider une
/// visibilité sur l'URL s'est fait prendre en défaut, dériver une destination
/// ne le peut pas.
#[component]
pub fn OpenInApp() -> impl IntoView {
    // `None` des deux côtés au premier rendu : le serveur ne connaît pas le
    // stockage, et prétendre le contraire ferait un désaccord d'hydratation.
    let choice = RwSignal::new(None::<Opening>);
    Effect::new(move |_| choice.set(Some(read())));

    let to_show = move || matches!(choice.get(), Some(Opening::Ask));

    let answer = move |response: Opening| {
        remember(response);
        choice.set(Some(response));
    };

    // Un passage est `/fr/bible/<livre>/<unité>` sous la webapp depuis le
    // 23 décembre 2026 (#361), `/fr/reader/bible/<livre>/<unité>` sous
    // l'édition : on lit les trois derniers segments. Toute autre page du lecteur ouvre l'app sans
    // destination — elle revient là où elle en était, ce qu'on demande d'un
    // bouton « ouvrir dans l'application » sur un écran qui n'est pas du texte.
    let location = leptos_router::hooks::use_location();
    let url = move || {
        let path = location.pathname.get();
        let segments: Vec<String> = path
            .split('/')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        match segments.as_slice() {
            [.., bible, book, unit] if bible == "bible" && book != "part" => {
                app_path(book, unit, "")
            }
            _ => "ont://".to_string(),
        }
    };

    // La case « toujours », qui n'est cochée par personne au départ.
    let toujours = RwSignal::new(false);

    view! {
        <Show when=to_show>
            {move || {
                let url = url();
                view! {
                    // **Un dialogue, pas un bandeau** — la forme de Notion,
                    // relevée image par image le 10 décembre 2026 sur un
                    // enregistrement de l'auteur.
                    //
                    // Les deux premiers jets étaient des bandeaux : l'un en
                    // bas, l'autre en haut, à la place exacte de celui de
                    // Safari. ==J'ai pris « dans ce style » pour « à cette
                    // place », puis « à cette place » pour « à la place de ».==
                    // Le modèle était sous mes yeux dans la même vidéo, en
                    // bas de l'écran, et je n'avais regardé que le haut.
                    //
                    // Trois choses qu'il porte et qu'un bandeau ne peut pas :
                    //
                    // * une **question**, pas une affirmation ;
                    // * une **case à cocher**, donc une mémoire choisie plutôt
                    //   que subie — on ne décide pas pour le lecteur qu'il ne
                    //   veut plus être interrogé ;
                    // * un **repli** vers l'installation, qui répond au seul
                    //   cas désagréable du dessin : un `ont://` chez qui n'a
                    //   pas l'app ne fait rien de visible sur iOS, et rend une
                    //   page d'erreur sur Chrome Android.
                    <div
                        // **Le fond de la barre latérale, demandé par Gloire le
                        // 10 décembre 2026.** Il était `surface-haute` à 95 %,
                        // c'est-à-dire l'aubergine des cartes, flouté.
                        //
                        // « Le même fond » demande la même **pile**, pas la même
                        // classe. La barre est un voile translucide posé sur la
                        // page, **puis** le grain de `grain-page` par-dessus — un
                        // calque fixe à `z-50`. La popup, à `z-50` et plus loin
                        // dans le document, passait au-dessus du grain : même
                        // voile, elle serait restée plus lisse et plus sombre.
                        //
                        // D'où `z-[45]` : au-dessus des barres (40), **sous** le
                        // grain (50). Et un voile composé sur la nuit plutôt que
                        // translucide — opaque, parce que la popup flotte
                        // au-dessus de texte : un voile à 15 % laisserait lire
                        // les versets au travers.
                        // **Le texte en blanc**, demandé par Gloire le 10 décembre
                        // 2026 une fois le fond passé à celui de la barre. Le
                        // libellé du système et non un blanc écrit en dur : il
                        // vaut blanc sur les peaux sombres, noir sur les claires,
                        // comme la barre dont la popup porte maintenant la matière.
                        // La croix reste au gris secondaire — un bouton de
                        // fermeture d'iOS ne crie pas.
                        //
                        // **Et la police du système**, demandée le même jour :
                        // « la typo de la popup n'est pas cohérente avec le
                        // reste ». Elle était en Literata, à 21 px — le corps
                        // de l'édition, au milieu d'une interface passée en SF
                        // Pro. Les tailles sont celles d'une alerte d'iOS :
                        // `headline` pour la question, `subheadline` pour le
                        // reste.
                        class="rise fixed inset-x-0 bottom-24 z-[45] mx-auto lg:bottom-4 \
                               w-[min(22rem,calc(100vw-32px))] \
                               max-h-[calc(100svh-136px-env(safe-area-inset-bottom))] overflow-y-auto \
                               rounded-2xl border border-hairline bar-background system-font p-4 \
                               shadow-2xl shadow-night/60 \
                               mb-[env(safe-area-inset-bottom)]"
                        // ## Centrée, et par `mx-auto` plutôt qu'une translation
                        //
                        // Le réflexe est `left-1/2 -translate-x-1/2`. Il
                        // casserait l'entrée : les images-clés de `monter`
                        // animent `transform`, donc elles **écrasent** la
                        // translation de centrage pendant toute la course — la
                        // carte partirait du bord gauche pour rejoindre le
                        // centre, ce que personne n'a demandé.
                        //
                        // ==Deux règles qui écrivent la même propriété ne se
                        // composent pas : la dernière gagne, et une animation
                        // gagne toujours.== `inset-x-0` plus `mx-auto` centre
                        // par la mise en page, et laisse `transform` entier à
                        // l'animation.
                        // ## Au-dessus de la barre d'onglets, pas par-dessus
                        //
                        // Le dialogue est en `z-50` et la barre en `z-40` :
                        // posé à `bottom-4`, il la **recouvre**, et tant qu'il
                        // est là ses cinq onglets sont injoignables. Le banc du
                        // pointeur l'a nommé — « premier lien : /fr/webapp/qahal
                        // ✗ VOLÉ ».
                        //
                        // ==Une proposition qu'on peut refuser ne doit pas
                        // désactiver ce qu'on refuserait pour.== Le lecteur à
                        // qui l'on demande s'il veut partir doit pouvoir faire
                        // autre chose que répondre.
                        //
                        // `bottom-24` est le retrait que le contenu s'accorde
                        // déjà sous la barre (`pb-24`), et il retombe à
                        // `bottom-4` au-delà de `lg`, où la barre devient
                        // latérale.
                        role="dialog"
                        // Mounted inside the corpus, which stays left to right:
                        // the dialog speaks the interface's language and takes
                        // its direction back.
                        dir=crate::interface::lang::current_lang().direction().attribute()
                        aria-label=crate::interface::lang::t("Ouvrir dans l'application")
                    >
                        <div class="flex items-start gap-3">
                            <p class="mb-0 flex-1 text-[length:var(--ont-ui-headline-size)] font-semibold leading-snug label-ink">
                                {crate::interface::lang::t("Ouvrir dans l’application La Bible ONT ?")}
                            </p>
                            // Le refus se donne d'un geste, et il est le
                            // premier chemin de sortie qu'un lecteur cherche.
                            <button
                                type="button"
                                class="-me-1 -mt-1 flex size-7 shrink-0 items-center \
                                       justify-center rounded-full label-ink-2"
                                aria-label=crate::interface::lang::t("Continuer sur le site")
                                on:click=move |_| answer(Opening::Site)
                            >
                                <span aria-hidden="true" class="text-lg leading-none">"×"</span>
                            </button>
                        </div>

                        // **Le repli, et il n'est pas décoratif.** Sans lui, qui
                        // n'a pas l'app touche « Ouvrir » et n'obtient rien.
                        <p class="mt-1 mb-0 text-[length:var(--ont-ui-subheadline-size)] label-ink">
                            {crate::interface::lang::t("Vous ne l’avez pas ? ")}
                            <crate::interface::design::Link href=crate::interface::lang::href("/fr/app")>
                                {crate::interface::lang::t("L’installer")}
                            </crate::interface::design::Link>
                        </p>

                        // `flex-wrap`: at the largest text sizes the button goes under
                        // the choice, which would otherwise break inside its words.
                        <div class="mt-4 flex flex-wrap items-center justify-between gap-3">
                            <label class="flex items-center gap-2 text-[length:var(--ont-ui-subheadline-size)] label-ink">
                                // ## La case est dessinée, pas accentuée
                                //
                                // `accent-color` ne colore une case que là où
                                // le navigateur veut bien : **Safari sur iOS
                                // l'ignore** et rend sa case native, qui est
                                // un carré sombre plein — illisible sur
                                // parchemin, et qui se lit comme déjà cochée
                                // alors qu'elle ne l'est pas.
                                //
                                // ==Une propriété qui ne fait qu'« influencer »
                                // un rendu natif n'est pas un style : c'est une
                                // suggestion, et un navigateur a le droit de ne
                                // pas l'entendre.==
                                //
                                // `appearance-none` retire le rendu natif, donc
                                // il n'y a plus rien à suggérer : la boîte est
                                // une bordure et un fond, tous deux du thème.
                                //
                                // La coche est un **frère**, pas un
                                // pseudo-élément : un `<input>` est un élément
                                // remplacé, et `::after` n'y est pas garanti.
                                // `peer-checked` la révèle, et elle ne prend
                                // pas le clic.
                                <span class="relative inline-flex size-4 shrink-0 \
                                             items-center justify-center">
                                    <input
                                        type="checkbox"
                                        class="peer size-4 appearance-none rounded-[0.25rem] \
                                               border border-hairline bg-transparent \
                                               checked:border-brand-ink \
                                               checked:bg-brand-ink"
                                        prop:checked=move || toujours.get()
                                        on:change=move |_| toujours.update(|v| *v = !*v)
                                    />
                                    <span
                                        class="pointer-events-none absolute text-[0.6rem] \
                                               font-semibold text-on-brand-accent opacity-0 \
                                               peer-checked:opacity-100"
                                        aria-hidden="true"
                                    >
                                        "\u{2713}"
                                    </span>
                                </span>
                                {crate::interface::lang::t("Toujours ouvrir dans l’app")}
                            </label>
                            <a
                                href=url
                                class="shrink-0 rounded-full bg-brand-ink px-4 py-1.5 \
                                       text-[length:var(--ont-ui-subheadline-size)] font-semibold text-on-brand-accent"
                                on:click=move |_| {
                                    // **La case gouverne la mémoire, pas le
                                    // geste.** Cochée, le choix vaut pour la
                                    // suite ; décochée, on ouvre cette fois et
                                    // la question reviendra.
                                    if toujours.get() {
                                        answer(Opening::App);
                                    } else {
                                        choice.set(Some(Opening::App));
                                    }
                                }
                            >
                                {crate::interface::lang::t("Ouvrir")}
                            </a>
                        </div>
                    </div>
                }
            }}
        </Show>
    }
}
