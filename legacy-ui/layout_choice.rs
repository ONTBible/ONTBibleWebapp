// Retired 23 December 2026 with the edition — was in src/interface/pages/account.rs.

/// Le choix de l'habillage — **l'application, ou l'édition**.
///
/// ## Pourquoi il est ici et pas dans la feuille « aA »
///
/// La feuille porte ce qui change **le texte** : ses niveaux, son corps, sa
/// fonte, sa peau. L'habillage ne touche pas au texte — les deux rendent la
/// même mesure, la même fonte, la même composition, et c'est ce fait mesuré qui
/// a permis de garder les deux sans les faire diverger.
///
/// Il change ce qu'il y a **autour**, c'est-à-dire la façon dont on circule. Et
/// une façon de circuler se décide une fois, là où l'on décide — pas au milieu
/// d'un chapitre. C'est la même raison qui a sorti le registre des réglages de
/// lecture : il y était rangé avec la typographie alors qu'il change ce que les
/// livres sont appelés.
///
/// ## Deux lignes nommées, et non un interrupteur
///
/// Un interrupteur dirait « habillage de l'application » avec un rond à
/// basculer, et le lecteur ne saurait pas ce que l'autre état lui donne. Deux
/// lignes disent chacune **ce qu'on y voit** — les onglets en bas, ou l'en-tête
/// du site — et le choix se fait sur la conséquence, pas sur le nom.
#[component]
fn LayoutChoice() -> impl IntoView {
    use crate::domain::reading::Layout;

    let prefs = provide_preferences();

    view! {
        <SectionHeader subdued=true>"L'habillage"</SectionHeader>
        <Group>
            {Layout::ALL
                .into_iter()
                .map(|layout| {
                    let selected = Signal::derive(move || prefs.get().layout == layout);
                    view! {
                        <li>
                            <label class="pressed--row hover-lift flex cursor-pointer items-start justify-between gap-5 px-4 py-3.5">
                                <span class="min-w-0">
                                    <span class="block text-ink">{layout.label()}</span>
                                    <span class="choice-note mt-1 block text-sm text-ink-soft text-pretty">
                                        {layout.note()}
                                    </span>
                                </span>
                                <input
                                    type="radio"
                                    name="habillage"
                                    class="peer sr-only"
                                    prop:checked=move || selected.get()
                                    on:change=move |_| prefs.update(|p| p.layout = layout)
                                />
                                // Le témoin est **plein quand il est choisi**, et
                                // c'est la seule marque : deux ronds cerclés dont
                                // l'un porte un point se distinguent mal quand on
                                // voit mal.
                                <span
                                    aria-hidden="true"
                                    class="mt-1 flex size-5 shrink-0 items-center justify-center rounded-full border border-ink-soft/50 peer-checked:border-accent peer-focus-visible:outline peer-focus-visible:outline-2 peer-focus-visible:outline-accent"
                                >
                                    <span
                                        class="size-2.5 rounded-full bg-accent transition-opacity motion-reduce:transition-none"
                                        class=("opacity-0", move || !selected.get())
                                    ></span>
                                </span>
                            </label>
                        </li>
                    }
                })
                .collect_view()}
        </Group>
        <SectionFooter>
            "Le texte ne bouge pas d'un habillage à l'autre\u{a0}: même largeur de "
            "colonne, même fonte, même composition. Ce qui change est ce qu'il y a "
            "autour — la façon d'aller d'un livre à l'autre."
            <br /><br />
            "L'adresse suit\u{a0}: l'application vit sous "
            // **Composées, pas écrites.** La garde de `domain::paths` a rougi
            // sur ce texte, et elle avait raison : une adresse nommée à la main
            // dans une explication se périme comme une adresse nommée à la main
            // dans un lien. Elle mentirait au lecteur au lieu de le perdre, ce
            // qui est pire.
            <code>{Layout::Application.resolve(false).root()}</code>
            ", l'édition sous "
            <code>{Layout::Edition.resolve(false).root()}</code>
            ". Changer d'habillage vous laisse "
            <b>"sur la même page"</b> ", dans l'autre arbre — jamais à son accueil."
            <br /><br />
            "Votre choix est retenu dans ce navigateur, avec les autres réglages de "
            "lecture. Il ne demande aucun compte."
        </SectionFooter>
    }
}
