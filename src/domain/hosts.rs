//! Which host serves which address — decided once, for the server, the
//! browser, the canonical link and the sitemap.
//!
//! Since 23 December 2026 the site is two sites under one binary: the
//! showcase on `ontbible.com`, the webapp on `app.ontbible.com` (Gloire:
//! « bah go », the same evening). Four places need the answer — the redirect
//! layer, the click guard in the browser, `<link rel="canonical">` and
//! `/sitemap.xml` — and four copies of a rule end up saying four things.

use super::reading::Tree;

/// The showcase's origin — the project's address.
pub const SHOWCASE_ORIGIN: &str = "https://ontbible.com";
/// The webapp's origin.
pub const APP_ORIGIN: &str = "https://app.ontbible.com";
/// The two hosts, as the edge names them in `x-ont-host`.
pub const SHOWCASE_HOST: &str = "ontbible.com";
pub const APP_HOST: &str = "app.ontbible.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Host {
    Showcase,
    App,
}

impl Host {
    pub fn origin(self) -> &'static str {
        match self {
            Host::Showcase => SHOWCASE_ORIGIN,
            Host::App => APP_ORIGIN,
        }
    }

    pub fn from_name(name: &str) -> Option<Host> {
        match name {
            SHOWCASE_HOST => Some(Host::Showcase),
            APP_HOST => Some(Host::App),
            // Browsers send every `*.localhost` to this machine: the only way
            // to see locally what happens on the two hosts.
            #[cfg(debug_assertions)]
            "ontbible.localhost" => Some(Host::Showcase),
            #[cfg(debug_assertions)]
            "app.ontbible.localhost" => Some(Host::App),
            _ => None,
        }
    }
}

/// The routes that act — OAuth and the passkey — and answer on both hosts.
/// `/fr/compte/retour` is the address registered with the providers, and the
/// passkey is posted to the host the reader is on.
const ACCOUNT_ROUTES: [&str; 4] = [
    "/fr/compte/aller",
    "/fr/compte/retour",
    "/fr/compte/partir",
    "/fr/compte/passkey",
];

fn under(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The host a page belongs on, or `None` when either host serves it: the
/// account routes, and everything outside `/fr` — the association file, the
/// manifest, `/api/`, `/corpus/`.
pub fn host_for(path: &str) -> Option<Host> {
    let path = path.split(['?', '#']).next().unwrap_or(path);
    if Tree::from_path(path) == Some(Tree::Webapp) {
        return Some(Host::App);
    }
    if ACCOUNT_ROUTES.iter().any(|route| under(path, route)) {
        return None;
    }
    // Every language prefix, not only `/fr`: `/en/why` is a showcase page as
    // much as `/fr/why`, and a cross-host redirect keeps the prefix since it
    // keeps the path (24 December 2026).
    crate::domain::lang::Lang::from_path(path)
        .is_some()
        .then_some(Host::Showcase)
}

/// The address of `path` on the host it belongs on.
pub fn absolute(path: &str) -> String {
    format!(
        "{}{path}",
        host_for(path).unwrap_or(Host::Showcase).origin()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_webapp_belongs_on_the_app_host() {
        for path in [
            "/fr/bible",
            "/fr/bible/bereshit/bereshit-1?v=1-3",
            "/fr/lexicon/ruaḥ",
            "/fr/search",
            "/fr/qahal",
            "/fr/chuqqot",
            "/fr/account",
            "/fr/account/profile",
        ] {
            assert_eq!(host_for(path), Some(Host::App), "{path}");
        }
    }

    #[test]
    fn the_showcase_belongs_on_its_own_host() {
        for path in [
            "/fr",
            "/fr/",
            "/fr/why",
            "/fr/app",
            "/fr/privacy",
            "/fr/bibles",
        ] {
            assert_eq!(host_for(path), Some(Host::Showcase), "{path}");
        }
    }

    #[test]
    fn what_acts_or_is_not_a_page_answers_on_both() {
        for path in [
            "/fr/compte/retour",
            "/fr/compte/aller/google",
            "/fr/compte/partir",
            "/fr/compte/passkey",
            "/.well-known/apple-app-site-association",
            "/api/x",
            "/corpus/manifeste.json",
            "/",
            "/franc",
        ] {
            assert_eq!(host_for(path), None, "{path}");
        }
    }

    #[test]
    fn an_address_is_written_on_its_host() {
        assert_eq!(absolute("/fr/bible"), "https://app.ontbible.com/fr/bible");
        assert_eq!(absolute("/fr/why"), "https://ontbible.com/fr/why");
        assert_eq!(
            absolute("/fr/compte/retour"),
            "https://ontbible.com/fr/compte/retour"
        );
    }

    #[test]
    fn every_language_prefix_splits_the_same_way() {
        assert_eq!(host_for("/en/bible"), Some(Host::App));
        assert_eq!(host_for("/he/lexicon/bara"), Some(Host::App));
        assert_eq!(host_for("/zh/why"), Some(Host::Showcase));
        assert_eq!(host_for("/ja"), Some(Host::Showcase));
        assert_eq!(host_for("/english"), None);
        assert_eq!(absolute("/de/bible"), "https://app.ontbible.com/de/bible");
    }

    #[test]
    fn host_names_are_read_exactly() {
        assert_eq!(Host::from_name("ontbible.com"), Some(Host::Showcase));
        assert_eq!(Host::from_name("app.ontbible.com"), Some(Host::App));
        assert_eq!(Host::from_name("d1158mwsz5tj2z.cloudfront.net"), None);
    }
}
