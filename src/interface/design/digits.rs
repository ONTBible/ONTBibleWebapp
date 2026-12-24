use leptos::prelude::*;

/// L'état du corpus, en chiffres.
///
/// Ils viennent du `manifest.json` du pipeline, figés à la compilation par
/// `build.rs` — **jamais recopiés**. Un site qui annonce « trois livres » alors
/// que le vault en a cinq ment sans que personne ne s'en aperçoive, parce que
/// rien ne compare les deux.
///
/// Le premier chiffre est **3 sur 70**, et c'est volontaire qu'il soit le
/// premier : un projet en cours qui cache son avancement se fait démasquer par
/// le premier lecteur qui cherche un livre absent. L'annoncer d'emblée en fait
/// une promesse au lieu d'un manque.
#[component]
pub fn Stats() -> impl IntoView {
    view! {
        <dl class="stats grid grid-cols-2 gap-px overflow-hidden rounded-card border border-hairline bg-hairline sm:grid-cols-4">
            <Stat
                // Une espace insécable fine autour de la barre : le nombre est
                // une seule valeur, il ne se coupe pas en deux lignes.
                value=format!("{} / {}", env!("CORPUS_LIVRES_ECRITS"), env!("CORPUS_LIVRES"))
                label="livres"
            />
            <Stat value=env!("CORPUS_UNITES") label="unités" />
            <Stat value=env!("CORPUS_VERSETS") label="versets" />
            <Stat value=env!("CORPUS_LEXIQUE") label="entrées de lexique" />
        </dl>
    }
}

#[component]
fn Stat(#[prop(into)] value: String, #[prop(into)] label: String) -> impl IntoView {
    view! {
        <div class="bg-surface px-4 py-6 text-center">
            <dd class="tabular-figures font-heading text-2xl whitespace-nowrap text-accent">{value}</dd>
            <dt class="mt-1 text-sm text-ink-soft">{label}</dt>
        </div>
    }
}
