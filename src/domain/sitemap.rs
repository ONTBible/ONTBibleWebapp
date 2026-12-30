//! The site's plan, in one file per language.
//!
//! ## Why it is cut
//!
//! A sitemap holds fifty thousand addresses at most. With the Greek lexicon,
//! nearly nine thousand entries in seven languages make sixty-two thousand: a
//! single file would be refused whole. `/sitemap.xml` keeps its address and
//! names the files of the languages.

use super::hosts::{absolute, SHOWCASE_ORIGIN};
use super::lang::{localize, Lang};

const NAMESPACE: &str = "http://www.sitemaps.org/schemas/sitemap/0.9";

/// Where the plan of a language is served — `/sitemap-en.xml`.
pub fn path_of(lang: Lang) -> String {
    format!("/sitemap-{}.xml", lang.prefix())
}

/// `/sitemap.xml`: the plans of the published languages. A language enters the
/// day its interface is translated, not before (`Lang::published`).
pub fn index() -> String {
    let plans: String = published()
        .map(|lang| {
            format!(
                "<sitemap><loc>{SHOWCASE_ORIGIN}{}</loc></sitemap>",
                path_of(lang)
            )
        })
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><sitemapindex xmlns="{NAMESPACE}">{plans}</sitemapindex>"#
    )
}

/// The plan of one language. `paths` are the domain's, written under `/fr`.
///
/// Each address is on its host (`domain::hosts`), like the canonical: both sit
/// under the one domain property of the Search Console, which accepts a
/// sitemap that names its subdomains.
pub fn of(paths: &[String], lang: Lang) -> String {
    let entries: String = paths
        .iter()
        .map(|path| format!("<url><loc>{}</loc></url>", absolute(&localize(path, lang))))
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="{NAMESPACE}">{entries}</urlset>"#
    )
}

pub fn published() -> impl Iterator<Item = Lang> {
    Lang::ALL.into_iter().filter(|lang| lang.published())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_names_every_published_language() {
        let index = index();
        for lang in published() {
            assert!(index.contains(&format!("https://ontbible.com{}", path_of(lang))));
        }
        assert_eq!(index.matches("<loc>").count(), published().count());
    }

    #[test]
    fn a_plan_speaks_one_language_and_names_the_right_host() {
        let paths = ["/fr/why".to_owned(), "/fr/lexicon/grc-genos".to_owned()];
        let plan = of(&paths, Lang::English);
        assert!(plan.contains("<loc>https://ontbible.com/en/why</loc>"));
        assert!(plan.contains("<loc>https://app.ontbible.com/en/lexicon/grc-genos</loc>"));
        assert!(!plan.contains("/fr/"));
    }
}
