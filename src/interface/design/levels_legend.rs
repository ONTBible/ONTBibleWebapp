use leptos::prelude::*;

/// La légende des trois niveaux du texte.
///
/// Elle appartient au design system et non à une page, parce que **c'est le
/// design system qu'elle explique** : chaque échantillon y est composé avec la
/// règle réelle. Le jour où l'or change de valeur, cette légende change avec
/// lui, sans qu'on ait à y penser.
///
/// Les deux échantillons colorés sont volontairement **inertes** : dans une
/// légende, un intraduisible cliquable mènerait à la fiche d'un mot qui n'est
/// pas un mot du corpus.
#[component]
pub fn LevelsLegend() -> impl IntoView {
    view! {
        <dl class="mt-10">
            <Level>
                <Term slot>{"Le corps"}</Term>
                {crate::interface::lang::t("Ce que l'hébreu dit directement. Rien d'ajouté.")}
            </Level>

            <Level>
                <Term slot>
                    <span class="font-semibold text-accent">{crate::interface::lang::t("L'intraduisible")}</span>
                </Term>
                {crate::interface::lang::t("Un mot qu'aucun mot français ne rend sans perte. Il reste en hébreu, en or — et il mène à sa fiche. L'or promet une explication, et il la tient.")}
            </Level>

            <Level>
                <Term slot>
                    <span class="font-semibold text-emphasis">{crate::interface::lang::t("L'accentuation")}</span>
                </Term>
                {crate::interface::lang::t("Un mot qui porte le poids de la phrase, mais qui se traduit. Il est marqué, et il ne promet rien : il ne mène nulle part.")}
            </Level>

            <Level>
                <Term slot>
                    <span class="italic text-ink-soft">{crate::interface::lang::t("[La glose]")}</span>
                </Term>
                {crate::interface::lang::t("Ce que le champ sémantique hébreu portait pour son lecteur, et que le français perd. Elle explicite l'implicite ; elle n'invente pas.")}
            </Level>

            <Level>
                <Term slot>
                    <span class="text-ink-soft">
                        "("<i>{crate::interface::lang::t("la source")}</i>" / "
                        <span dir="rtl" lang="he" class="font-hebrew not-italic">"הָעִבְרִית"</span>
                        ")"
                    </span>
                </Term>
                {crate::interface::lang::t("La translittération et l'hébreu, toujours les deux. Pour qu'on puisse vérifier au lieu de croire.")}
            </Level>
        </dl>
    }
}

/// Une entrée de la légende — un terme, sa définition, un filet entre les deux.
#[component]
fn Level(term: Term, children: Children) -> impl IntoView {
    view! {
        <div class="border-t border-hairline py-4 first:border-t-0">
            <dt class="text-sm">{(term.children)()}</dt>
            <dd class="mt-1 ml-0 text-sm text-ink-soft">{children()}</dd>
        </div>
    }
}

/// Le terme d'une entrée, composé avec la règle qu'il illustre.
#[slot]
struct Term {
    children: ChildrenFn,
}
