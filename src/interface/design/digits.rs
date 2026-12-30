use leptos::prelude::*;

use crate::interface::lang::t;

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
    let greek = env!("CORPUS_FICHES_GRECQUES");
    // Five figures make two rows: the text above, the two lexicons below.
    let has_greek = greek != "0";
    let third = if has_greek { "sm:col-span-2" } else { "" };
    let versets = if has_greek {
        "col-span-2 sm:col-span-2"
    } else {
        ""
    };
    let half = if has_greek { "sm:col-span-3" } else { "" };

    view! {
        <dl
            class="stats grid grid-cols-2 gap-px overflow-hidden rounded-card border border-hairline bg-hairline"
            class=("sm:grid-cols-4", !has_greek)
            class=("sm:grid-cols-6", has_greek)
        >
            <Stat
                // Une espace insécable fine autour de la barre : le nombre est
                // une seule valeur, il ne se coupe pas en deux lignes.
                value=format!("{} / {}", env!("CORPUS_LIVRES_ECRITS"), env!("CORPUS_LIVRES"))
                label=t("livres")
                span=third
            />
            <Stat value=env!("CORPUS_UNITES") label=t("unités") span=third />
            <Stat value=env!("CORPUS_VERSETS") label=t("versets") span=versets />
            <Stat value=env!("CORPUS_FICHES_HEBRAIQUES") label=t("fiches hébraïques") span=half />
            {has_greek
                .then(|| view! { <Stat value=greek label=t("fiches grecques") span=half /> })}
        </dl>
    }
}

#[component]
fn Stat(
    #[prop(into)] value: String,
    #[prop(into)] label: String,
    span: &'static str,
) -> impl IntoView {
    view! {
        <div class=format!("bg-surface px-4 py-6 text-center {span}")>
            <dd class="tabular-figures font-heading text-2xl whitespace-nowrap text-accent">{value}</dd>
            <dt class="mt-1 text-sm text-ink-soft">{label}</dt>
        </div>
    }
}
