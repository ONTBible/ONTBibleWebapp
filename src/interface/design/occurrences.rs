use leptos::prelude::*;

use crate::domain::corpus::Occurrence;
use crate::interface::design::verse::composer;

/// Où un terme paraît dans le corpus.
///
/// C'est la moitié qui manque à une définition. Une fiche qui explique ce que
/// *neshamah* porte, sans montrer les endroits où le mot est employé, demande
/// au lecteur de la croire sur parole — alors que le corpus est là, à un clic,
/// et que c'est lui qui prouve.
///
/// L'extrait vient du pipeline, coupé par lui : il porte le mot dans sa phrase.
/// Il n'est **pas** composé avec les trois niveaux, et c'est délibéré — c'est
/// une chaîne plate, dont les gloses ont déjà été retirées. Y remettre de l'or
/// donnerait deux ors dans la même page, l'un menant à cette fiche-ci.
///
/// Le lien mène au verset quand il y en a un, au chapitre sinon : 319 des 2033
/// occurrences vivent dans un titre intercalaire ou une note, où aucun numéro
/// ne s'applique.
#[component]
pub fn Occurrences(occurrences: Vec<Occurrence>) -> impl IntoView {
    let total = occurrences.len();

    view! {
        <section class="mt-16">
            <h2 class="mb-2 flex items-center gap-4 text-ink-strong">
                <span class="massif w-7 shrink-0 text-accent"></span>
                {crate::interface::lang::t("Dans le corpus")}
            </h2>
            <p class="mb-8 text-sm text-ink-soft">
                {if total > 1 {
                    format!("{total} occurrences")
                } else {
                    format!("{total} occurrence")
                }}
            </p>

            <ul class="m-0 list-none p-0">
                {occurrences
                    .into_iter()
                    .map(|occurrence| {
                        let path = match occurrence.verse {
                            Some(number) => {
                                // **L'ancre en plus du paramètre.** `?v=`
                                // désigne le verset pour la page — elle le
                                // met en avant —, `#v` l'amène sous les yeux.
                                // Les deux ne font pas double emploi : l'un
                                // est lu par le serveur, l'autre par le
                                // navigateur.
                                format!(
                                    "{}#v{number}",
                                    crate::domain::paths::unit_path_with_verses(
                                        crate::interface::tree::current_tree(),
                                        &occurrence.book,
                                        &occurrence.chapter,
                                        &number.to_string(),
                                    ),
                                )
                            }
                            None => crate::domain::paths::unit(crate::interface::tree::current_tree(), &occurrence.book, &occurrence.chapter),
                        };
                        // Le renvoi lisible se compose depuis l'identifiant de
                        // chapitre, qui porte déjà le livre — « bereshit-10 »
                        // devient « Bereshit 10 ». Le pipeline n'écrit pas de
                        // renvoi tout fait pour une occurrence.
                        let cross_reference = readable_cross_reference(&occurrence.chapter, occurrence.verse);
                        view! {
                            <li class="border-b border-hairline/40 last:border-0">
                                <a href=crate::interface::lang::href(&path) class="block py-4 no-underline">
                                    // Composed from the identifier, so always
                                    // the ONT name: a transliteration, in
                                    // Literata italic — never spaced capitals.
                                    <span class="hebrew-latin mb-1.5 block text-sm text-accent">
                                        {cross_reference}
                                    </span>
                                    // L'extrait vient du corpus en chaîne nue,
                                    // pas en nœuds : il lui faut la même
                                    // composition française qu'à un verset,
                                    // sinon son deux-points tombe à la ligne.
                                    <span class="block text-[0.92em] leading-relaxed text-ink-soft">
                                        {composer(&occurrence.excerpt)}
                                    </span>
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}

/// « bereshit-10 » et le verset 6 donnent « Bereshit 10:6 ».
///
/// Le dernier segment de l'identifiant est le numéro d'unité quand c'en est un.
/// Une introduction — « toledot-adam-ve-chavah-0-intro » — n'en a pas : on rend
/// alors le nom du livre suivi de « intro », plutôt qu'un numéro inventé.
fn readable_cross_reference(chapter: &str, verse: Option<u32>) -> String {
    let mut segments: Vec<&str> = chapter.split('-').collect();
    let last = segments.pop().unwrap_or_default();

    let (name, suffix) = match last.parse::<u32>() {
        Ok(number) => (segments.join(" "), number.to_string()),
        // Pas un nombre : c'est une introduction, et le segment porte son nom.
        Err(_) => (segments.join(" "), last.to_string()),
    };

    let name = capitalize(&name);
    match verse {
        Some(number) => format!("{name} {suffix}:{number}"),
        None => format!("{name} {suffix}"),
    }
}

/// « bereshit » devient « Bereshit », « toledot adam ve chavah » devient
/// « Toledot adam ve chavah ».
fn capitalize(text: &str) -> String {
    let mut characters = text.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapter_and_verse_cross_reference() {
        assert_eq!(
            readable_cross_reference("bereshit-10", Some(6)),
            "Bereshit 10:6"
        );
    }

    #[test]
    fn cross_reference_without_verse() {
        assert_eq!(readable_cross_reference("bereshit-10", None), "Bereshit 10");
    }

    /// Le cas qui casse une découpe naïve : le nom du livre porte lui-même des
    /// tirets, et l'unité n'est pas un nombre.
    #[test]
    fn introduction_gets_no_invented_number() {
        assert_eq!(
            readable_cross_reference("toledot-adam-ve-chavah-0-intro", None),
            "Toledot adam ve chavah 0 intro"
        );
    }

    #[test]
    fn book_with_compound_name() {
        assert_eq!(
            readable_cross_reference("sefar-gibbaraya-3", Some(2)),
            "Sefar gibbaraya 3:2"
        );
    }
}
