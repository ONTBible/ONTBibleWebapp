//! The interface languages — seven, and the prefix that names each one.
//!
//! Decided by Gloire on 10 December 2026, and handed to the webapp assistant on
//! 24 December: the site speaks French, English, Spanish, German, Hebrew,
//! Japanese and simplified Chinese. The **interface** changes language; the
//! corpus stays French, since no other translation of it exists.
//!
//! ## One prefix, the same words after it
//!
//! `/fr/why`, `/en/why`, `/he/why`: the prefix carries the language, and the
//! words that follow are the same under all seven — an address is code
//! (`paths::FRENCH_WORDS`). So a path changes language by its first segment
//! alone, and everything that reads a path — the tree, the host split, the
//! legacy redirects — reads it once brought back to `/fr` ([`as_french`]).
//!
//! ## Why the domain paths keep writing `/fr`
//!
//! `paths::*` build every address of the site, and they are called from forty
//! places. Giving each a language would touch every call site; instead they
//! keep writing the canonical `/fr/…`, and the interface moves the prefix at
//! the last moment ([`localize`]), from the language of the page being drawn.

/// One of the seven interface languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    #[default]
    French,
    English,
    Spanish,
    German,
    Hebrew,
    Japanese,
    /// Simplified only (Gloire, 10 December 2026): `zh-Hans`, at `/zh/`.
    Chinese,
}

/// The direction a language is written in — what `<html dir>` receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Ltr,
    Rtl,
}

impl Direction {
    pub fn attribute(self) -> &'static str {
        match self {
            Direction::Ltr => "ltr",
            Direction::Rtl => "rtl",
        }
    }
}

impl Lang {
    /// In the order of the language menu: French first, the corpus's language.
    pub const ALL: [Lang; 7] = [
        Lang::French,
        Lang::English,
        Lang::Spanish,
        Lang::German,
        Lang::Hebrew,
        Lang::Japanese,
        Lang::Chinese,
    ];

    /// The first segment of every address in this language.
    pub fn prefix(self) -> &'static str {
        match self {
            Lang::French => "fr",
            Lang::English => "en",
            Lang::Spanish => "es",
            Lang::German => "de",
            Lang::Hebrew => "he",
            Lang::Japanese => "ja",
            Lang::Chinese => "zh",
        }
    }

    /// The BCP 47 tag — `<html lang>`, `hreflang`. It differs from the prefix
    /// for Chinese only: the script is part of what the reader gets.
    pub fn tag(self) -> &'static str {
        match self {
            Lang::Chinese => "zh-Hans",
            other => other.prefix(),
        }
    }

    /// Open Graph's `language_TERRITORY` form.
    pub fn og_locale(self) -> &'static str {
        match self {
            Lang::French => "fr_FR",
            Lang::English => "en_US",
            Lang::Spanish => "es_ES",
            Lang::German => "de_DE",
            Lang::Hebrew => "he_IL",
            Lang::Japanese => "ja_JP",
            Lang::Chinese => "zh_CN",
        }
    }

    pub fn direction(self) -> Direction {
        match self {
            Lang::Hebrew => Direction::Rtl,
            _ => Direction::Ltr,
        }
    }

    /// The app's name in this language (Gloire, 10 December 2026).
    ///
    /// Not the signature of a shared verse: that one stays « La Bible ONT » in
    /// every language, because it names the translation, not the app.
    pub fn app_name(self) -> &'static str {
        match self {
            Lang::French => "La Bible ONT",
            Lang::English => "ONT Bible",
            Lang::Spanish => "La Biblia ONT",
            Lang::German => "ONT-Bibel",
            Lang::Hebrew => "התנ״ך ONT",
            Lang::Japanese => "ONT聖書",
            Lang::Chinese => "ONT圣经",
        }
    }

    /// The language's own name for itself — what the language menu shows.
    pub fn endonym(self) -> &'static str {
        match self {
            Lang::French => "Français",
            Lang::English => "English",
            Lang::Spanish => "Español",
            Lang::German => "Deutsch",
            Lang::Hebrew => "עברית",
            Lang::Japanese => "日本語",
            Lang::Chinese => "简体中文",
        }
    }

    /// A calendar date written the way this language writes it in prose —
    /// « 12 août 2026 », « August 12, 2026 », « 2026年8月12日 ».
    pub fn long_date(self, year: u16, month: u8, day: u8) -> String {
        const FRENCH: [&str; 12] = [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ];
        const ENGLISH: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        const SPANISH: [&str; 12] = [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ];
        const GERMAN: [&str; 12] = [
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ];
        const HEBREW: [&str; 12] = [
            "בינואר",
            "בפברואר",
            "במרץ",
            "באפריל",
            "במאי",
            "ביוני",
            "ביולי",
            "באוגוסט",
            "בספטמבר",
            "באוקטובר",
            "בנובמבר",
            "בדצמבר",
        ];
        let index = usize::from(month.clamp(1, 12) - 1);
        match self {
            Lang::French => format!("{day} {} {year}", FRENCH[index]),
            Lang::English => format!("{} {day}, {year}", ENGLISH[index]),
            Lang::Spanish => format!("{day} de {} de {year}", SPANISH[index]),
            Lang::German => format!("{day}. {} {year}", GERMAN[index]),
            Lang::Hebrew => format!("{day} {} {year}", HEBREW[index]),
            Lang::Japanese | Lang::Chinese => format!("{year}年{month}月{day}日"),
        }
    }

    /// Whether search engines are told about this language yet.
    ///
    /// A language enters `hreflang` and the sitemap, and loses its `noindex`,
    /// only once its interface is translated: until then its pages answer but
    /// say French under another flag, and no engine should list them as
    /// Spanish or Japanese (24 December 2026).
    ///
    /// All seven since the evening of 24 December 2026, on Gloire's word: the
    /// interface and the prose are translated, the corpus stays French, and
    /// the author's page keeps its own words.
    pub fn published(self) -> bool {
        true
    }

    pub fn from_prefix(prefix: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|lang| lang.prefix() == prefix)
    }

    /// The language a path is in — its first segment, if that names one.
    pub fn from_path(path: &str) -> Option<Lang> {
        first_segment(path).and_then(Lang::from_prefix)
    }
}

/// `"/en/why?x"` → `Some("en")`; the segment ends at `/`, `?` or `#`.
fn first_segment(path: &str) -> Option<&str> {
    let rest = path.strip_prefix('/')?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    Some(&rest[..end])
}

/// The same path under `/fr` — what every path reader of the site expects.
///
/// A path with no language prefix is returned as it is: `/admin`, `/`,
/// `/sitemap.xml` have no language to remove.
pub fn as_french(path: &str) -> std::borrow::Cow<'_, str> {
    match Lang::from_path(path) {
        Some(Lang::French) | None => std::borrow::Cow::Borrowed(path),
        Some(lang) => std::borrow::Cow::Owned(format!("/fr{}", &path[1 + lang.prefix().len()..])),
    }
}

/// A site path moved to `lang` — `/fr/why` → `/en/why`.
///
/// Only a path that starts with a language prefix moves. An anchor, an
/// external address, `/admin` or `/images/…` are returned untouched, so this
/// can be applied to any `href` without sorting it first.
pub fn localize(path: &str, lang: Lang) -> String {
    match Lang::from_path(path) {
        Some(current) if current != lang => {
            format!("/{}{}", lang.prefix(), &path[1 + current.prefix().len()..])
        }
        _ => path.to_string(),
    }
}

/// **A key written now, translated at render.** A label returned by the domain
/// (`Theme::label`) or held in a `const` table keeps its French here; the
/// interface passes it to `interface::lang::t`. This identity marks the literal
/// so the catalogue's generator and its test still see it, the role of
/// gettext's `N_()`.
pub const fn t_key(french: &'static str) -> &'static str {
    french
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_written_in_each_language() {
        assert_eq!(Lang::French.long_date(2026, 8, 12), "12 août 2026");
        assert_eq!(Lang::English.long_date(2026, 8, 12), "August 12, 2026");
        assert_eq!(Lang::German.long_date(2026, 12, 8), "8. Dezember 2026");
        assert_eq!(Lang::Japanese.long_date(2026, 8, 12), "2026年8月12日");
    }

    #[test]
    fn every_language_has_a_distinct_prefix_and_tag() {
        for (i, a) in Lang::ALL.iter().enumerate() {
            for b in &Lang::ALL[i + 1..] {
                assert_ne!(a.prefix(), b.prefix());
                assert_ne!(a.tag(), b.tag());
                assert_ne!(a.app_name(), b.app_name());
            }
            assert_eq!(Lang::from_prefix(a.prefix()), Some(*a));
        }
    }

    #[test]
    fn chinese_is_simplified_at_zh() {
        assert_eq!(Lang::Chinese.prefix(), "zh");
        assert_eq!(Lang::Chinese.tag(), "zh-Hans");
    }

    #[test]
    fn only_hebrew_is_written_right_to_left() {
        for lang in Lang::ALL {
            assert_eq!(lang.direction() == Direction::Rtl, lang == Lang::Hebrew);
        }
    }

    #[test]
    fn the_language_is_read_from_the_first_segment_only() {
        assert_eq!(Lang::from_path("/en/why"), Some(Lang::English));
        assert_eq!(Lang::from_path("/zh"), Some(Lang::Chinese));
        assert_eq!(Lang::from_path("/he?x=1"), Some(Lang::Hebrew));
        assert_eq!(Lang::from_path("/fr/bible/en"), Some(Lang::French));
        // A neighbouring word is not a prefix.
        assert_eq!(Lang::from_path("/english"), None);
        assert_eq!(Lang::from_path("/admin"), None);
        assert_eq!(Lang::from_path("/"), None);
        assert_eq!(Lang::from_path(""), None);
    }

    #[test]
    fn a_path_is_brought_back_to_french_by_its_prefix_alone() {
        assert_eq!(as_french("/en/why"), "/fr/why");
        assert_eq!(as_french("/ja"), "/fr");
        assert_eq!(
            as_french("/zh/bible/bereshit/bereshit-1?v=1-3"),
            "/fr/bible/bereshit/bereshit-1?v=1-3"
        );
        assert_eq!(as_french("/fr/why"), "/fr/why");
        assert_eq!(as_french("/admin"), "/admin");
        assert_eq!(as_french("/sitemap.xml"), "/sitemap.xml");
    }

    #[test]
    fn localize_moves_site_paths_and_nothing_else() {
        assert_eq!(localize("/fr/why", Lang::English), "/en/why");
        assert_eq!(localize("/fr", Lang::Hebrew), "/he");
        assert_eq!(
            localize("/fr/lexicon/bara?x#y", Lang::German),
            "/de/lexicon/bara?x#y"
        );
        assert_eq!(localize("/en/why", Lang::French), "/fr/why");
        assert_eq!(localize("/fr/why", Lang::French), "/fr/why");
        for untouched in [
            "#installer",
            "/admin",
            "/images/logomark.svg",
            "https://apps.apple.com/fr/app/id1",
            "mailto:contact@ontbible.com",
            "/français",
        ] {
            assert_eq!(localize(untouched, Lang::Japanese), untouched);
        }
    }
}
