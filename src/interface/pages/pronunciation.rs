use leptos::prelude::*;

use crate::api::pronunciation;
use crate::interface::design::{provide_preferences, Blocks, ReadingPage};
use crate::interface::head::Head;

/// `/fr/lexique/prononciation` — comment se prononce ce qui est écrit.
///
/// ## Ce qu'elle répare
///
/// Le corpus écrit `chokhmah`, `malʾakh`, `Chanokh`, et la graphie ne prévient
/// personne. L'auteur lui-même prononçait *Chanokh* « cha-no-q » : les deux
/// consonnes fausses, et rien pour le lui dire.
///
/// ## Une page, là où l'app a une feuille
///
/// C'est la seule chose qui change, et elle change pour une raison. Une
/// `.sheet` est modale : elle couvre le lexique, on la referme, elle n'a pas
/// d'adresse. Sur le web, une page a une adresse — donc elle se partage, se
/// met en signet, s'indexe, et le retour du navigateur la referme.
///
/// La question que la session iOS avait posée était la bonne : *ce qui doit
/// rester modal*, et non comment le faire. Celle-ci n'a aucune raison de
/// l'être — elle ne demande rien, elle explique.
///
/// ## Elle ne compose rien
///
/// Le titre et les blocs viennent de `lexique/prononciation.md`, par le
/// pipeline. Écrire ici une explication de la prononciation en ferait une
/// seconde source, qui divergerait du vault à la première correction — c'est
/// mot pour mot la règle que l'app s'est donnée.
#[component]
pub fn Pronunciation() -> impl IntoView {
    // **`Blocks` lit les réglages de lecture**, et cette feuille en porte : ses
    // exemples citent des intraduisibles et de l'hébreu, donc les niveaux 2 et
    // 3 y valent quelque chose. Sans cet appel, le réglage n'aurait aucun
    // effet ici — et en `--release` rien ne le dirait, la page rendant `200`.
    // La garde de `reading_settings` l'a refusée avant qu'elle ne parte.
    let _preferences = provide_preferences();
    let sheet = Resource::new_blocking(|| (), |_| async { pronunciation().await });

    view! {
        <Head
            title=crate::interface::lang::t("Prononcer l'hébreu translittéré")
            description=crate::interface::lang::t("Les cinq sons que le français n'a pas, et comment lire ḥokhmah, malʾakh ou Chanokh sans se tromper.")
            path=crate::domain::paths::pronunciation(crate::interface::tree::current_tree())
        />

        <Suspense fallback=|| ()>
            {move || Suspend::new(async move {
                match sheet.await {
                    Ok(Some(sheet)) => {
                        view! {
                            <ReadingPage
                                corpus=true
                                fil=vec![(crate::domain::paths::lexicon(crate::interface::tree::current_tree()), "Lexique".to_string())]
                                title=sheet.title
                            >
                                <Blocks blocks=sheet.blocks />
                            </ReadingPage>
                        }
                            .into_any()
                    }
                    // **Le pipeline ne l'émet pas encore.** Ce n'est pas une
                    // erreur du lecteur, et ce n'est pas une panne : c'est un
                    // `dist/` antérieur à cette feuille. La carte du lexique ne
                    // se pose pas dans ce cas, donc on n'arrive ici qu'en
                    // tapant l'adresse.
                    _ => view! { <Absent /> }.into_any(),
                }
            })}
        </Suspense>
    }
}

/// Ce que voit quelqu'un dont le `dist/` est antérieur à la feuille.
#[component]
fn Absent() -> impl IntoView {
    view! {
        <ReadingPage
                                corpus=true
            fil=vec![(crate::domain::paths::lexicon(crate::interface::tree::current_tree()), "Lexique".to_string())]
            title=crate::interface::lang::t("Comment se prononce ce qui est écrit")
        >
            <p>
                {crate::interface::lang::t("Cette feuille expliquera comment se prononce ce qui est écrit. Elle n'est pas encore publiée.")}
            </p>
        </ReadingPage>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use crate::application::ports::Lexicon;
    use crate::infrastructure::corpus::EmbeddedLexicon;

    /// ## La route statique ne doit masquer aucune fiche
    ///
    /// `/fr/lexique/prononciation` passe **avant** `/fr/lexique/{lemme}` : sans
    /// cet ordre, le routeur prendrait la seconde et la page ne répondrait
    /// jamais. Le prix de cet ordre est qu'un lemme portant ce nom deviendrait
    /// injoignable — et il le deviendrait **en silence**, sa fiche existant
    /// toujours et chaque mot d'or du corpus continuant d'y pointer.
    ///
    /// Aucun lemme ne s'appelle ainsi aujourd'hui : ce sont des
    /// translittérations de l'hébreu. Mais c'est une propriété du vault, pas
    /// du site, et le vault n'a aucune raison de la connaître.
    #[test]
    fn no_entry_bears_the_sheet_name() {
        let lexicon = EmbeddedLexicon::load().expect("le lexique s'ouvre");
        assert!(
            lexicon.entry("prononciation").is_none(),
            "une fiche s'appelle « prononciation » : elle est masquée par la route de la feuille, qui passe avant celle des fiches dans `app.rs`. Renommer l'une des deux — la feuille est la moins coûteuse à déplacer."
        );
    }

    /// La feuille est bien là, et elle porte quelque chose.
    ///
    /// Elle **se tait** si le `dist/` est antérieur à son émission : la page
    /// rend alors `Absent`, ce qui est le comportement voulu. Ce qu'on refuse
    /// est une feuille présente et vide, qui mènerait à une page blanche
    /// derrière une carte qui promet.
    #[test]
    fn published_sheet_is_not_empty() {
        let lexicon = EmbeddedLexicon::load().expect("le lexique s'ouvre");
        let Some(sheet) = lexicon.pronunciation() else {
            return;
        };
        assert!(!sheet.title.trim().is_empty(), "un titre");
        assert!(!sheet.blocks.is_empty(), "des blocs");
    }
}
