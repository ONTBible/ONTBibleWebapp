//! The language of the page being drawn — read from the address, once.
//!
//! Same shape as `tree.rs`: the router's location is read in one place and
//! handed down as a context, so a component that needs the language does not
//! depend on the router itself.

use std::borrow::Cow;

use leptos::prelude::*;
use leptos_router::{ParamSegment, PartialPathMatch, PathSegment, PossibleRouteMatch};

use crate::domain::lang::{localize, Lang};

/// The first segment of every page route: one of the seven language prefixes,
/// and nothing else.
///
/// A plain `ParamSegment` would accept `/xx/why` and leave each page to refuse
/// it. This one does not match an unknown prefix at all, so the router falls
/// through to `NotFound` — the 404 is decided where the route is.
///
/// Leptos matches routes **in the order they are declared** (`tuples.rs`,
/// `match_nested`): `/admin`, declared first, is never mistaken for a
/// language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LangSegment;

impl PossibleRouteMatch for LangSegment {
    fn optional(&self) -> bool {
        false
    }

    fn test<'a>(&self, path: &'a str) -> Option<PartialPathMatch<'a>> {
        let segment = path.strip_prefix('/').unwrap_or(path);
        let segment = &segment[..segment.find('/').unwrap_or(segment.len())];
        Lang::from_prefix(segment)?;
        ParamSegment("lang").test(path)
    }

    fn generate_path(&self, path: &mut Vec<PathSegment>) {
        path.push(PathSegment::Param(Cow::Borrowed("lang")));
    }
}

#[derive(Clone, Copy)]
struct CurrentLang(Signal<Lang>);

/// Puts the language of the address in the context. Called once, in `App`,
/// inside the router.
pub fn provide_lang() {
    let path = leptos_router::hooks::use_location().pathname;
    let current =
        Signal::derive(move || path.with(|path| Lang::from_path(path).unwrap_or_default()));
    provide_context(CurrentLang(current));
}

/// The language, as a signal — for what must follow a navigation.
pub fn lang() -> Signal<Lang> {
    match use_context::<CurrentLang>() {
        Some(CurrentLang(current)) => current,
        None => Signal::derive(Lang::default),
    }
}

/// The language now, without subscribing.
pub fn current_lang() -> Lang {
    match use_context::<CurrentLang>() {
        Some(CurrentLang(current)) => current.get_untracked(),
        None => Lang::default(),
    }
}

/// An `href` in the language of the page.
///
/// The domain's paths are written under `/fr` (`domain::lang`); every link the
/// interface draws goes through here, so a reader on `/en/…` stays on `/en/…`.
/// Anchors and external addresses come back untouched.
pub fn href(path: &str) -> String {
    localize(path, current_lang())
}
