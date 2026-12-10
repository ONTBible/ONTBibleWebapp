use leptos::prelude::*;

/// Un énoncé qui porte la thèse.
///
/// Plus grand que le corps, mais ce n'est pas un titre : ça se lit comme du
/// texte et ça doit pouvoir enchaîner sur le paragraphe suivant.
#[component]
pub fn Principle(
    /// La chute d'un enchaînement — la phrase sur laquelle il se referme.
    #[prop(optional)]
    punchline: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <p class="text-lg leading-relaxed text-pretty" class=("text-accent", punchline)>
            {children()}
        </p>
    }
}
