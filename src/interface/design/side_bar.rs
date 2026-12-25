//! The navigation, upright at the side of the screen.
//!
//! Gloire, 25 December 2026: once the page is scrolled, the navigation bar
//! moves and stands upright — on the right, or on the left if the reader
//! prefers — so that one can change page from anywhere, with the same walk
//! through the temple.
//!
//! The header's row leaves with the page; as it goes, each of its entries
//! flies to its place in the bar, and back when the page returns to its top.
//!
//! **Three screens, one list.** From 1180 px, the bar itself, in the margin.
//! Under that there is no margin to hold it and it would cover the text: two
//! strokes in the top corner open the list over the whole page, in large
//! lines that come one after the other — Apple's own menu, which Gloire
//! recorded as the model. A phone has these two strokes from the start, in
//! place of the header's row; a tablet gets them once the row has gone.
//!
//! Always in the markup, shown by the style sheet: `html.nav-aside` says the
//! row has gone, `html.menu-open` that the list covers the page. The side is
//! kept (`ont.barre`) and written on the root (`data-nav-side`), because the
//! temple's two buttons and the search take the other one.

use leptos::prelude::*;

use leptos_router::components::A;

use super::header::NavLinks;

#[cfg(feature = "hydrate")]
const KEY: &str = "ont.barre";

/// Where the reader stands, for « Accueil » and « Entrer »: the homepage is
/// two places, before the temple and in it (Gloire, 25 December 2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// Before the door, where the hero's own button says « Entrer ».
    Outside,
    /// Past the door: « Entrer » is where one is.
    Inside,
    /// Another page.
    Elsewhere,
}

impl Place {
    pub(super) fn of(path: &str, past_the_door: bool) -> Place {
        let homepage = crate::domain::lang::as_french(path).trim_end_matches('/') == "/fr";
        match (homepage, past_the_door) {
            (false, _) => Place::Elsewhere,
            (true, false) => Place::Outside,
            (true, true) => Place::Inside,
        }
    }
}

const ENTRY: &str = "side-bar-entry lamp-text";

#[component]
pub fn SideBar() -> impl IntoView {
    let left = RwSignal::new(false);
    let open = RwSignal::new(false);
    let bar = NodeRef::<leptos::html::Nav>::new();
    // Past the homepage's door. The server cannot know, and starts outside.
    let past_the_door = RwSignal::new(false);

    #[cfg(feature = "hydrate")]
    browser::follow(bar, left, open, past_the_door);

    let path = leptos_router::hooks::use_location().pathname;
    let place = Signal::derive(move || Place::of(&path.get(), past_the_door.get()));

    let tree = crate::interface::tree::current_tree();
    let cross = move |_| {
        #[cfg(feature = "hydrate")]
        browser::cross(bar, left);
    };

    view! {
        <nav
            node_ref=bar
            class="side-bar"
            aria-label=crate::interface::lang::t("Navigation latérale")
        >
            <div id="side-bar-list" class="side-bar-list">
                // The header has its mark for this.
                // A plain anchor: the router's `A` would still call it the
                // current page once one is inside.
                <a
                    href=crate::interface::lang::href("/fr")
                    aria-current=move || (place.get() == Place::Outside).then_some("page")
                    class="side-bar-entry side-bar-more lamp-text"
                >
                    {crate::interface::lang::t("Accueil")}
                </a>
                <NavLinks class=ENTRY place=place />
                // What the header holds in its two corners, out of reach once
                // the list covers it or the page is scrolled.
                <A
                    href=crate::interface::lang::href(&crate::domain::paths::search(tree))
                    attr:class="side-bar-entry side-bar-more side-bar-tool lamp-text"
                >
                    <svg viewBox="0 0 24 24" class="size-5 shrink-0" fill="none" stroke="currentColor"
                        stroke-width="1.6" stroke-linecap="round" aria-hidden="true">
                        <circle cx="11" cy="11" r="6.5" />
                        <path d="M16 16l4.500 4.500" />
                    </svg>
                    {crate::interface::lang::t("Chercher")}
                </A>
                <A
                    href=crate::interface::lang::href(&crate::domain::paths::account(tree))
                    attr:class="side-bar-entry side-bar-more side-bar-tool lamp-text"
                >
                    <svg viewBox="0 0 24 24" class="size-5 shrink-0" fill="none" stroke="currentColor"
                        stroke-width="1.6" stroke-linecap="round" aria-hidden="true">
                        <circle cx="12" cy="8" r="3.500" />
                        <path d="M5 20c0-3.600 3.100-6 7-6s7 2.400 7 6" />
                    </svg>
                    {crate::interface::lang::t("Compte")}
                </A>
                <button type="button" class="side-bar-entry side-bar-tool side-bar-cross lamp-text" on:click=cross>
                    <svg viewBox="0 0 24 24" class="size-5 shrink-0" fill="none" stroke="currentColor"
                        stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d=move || if left.get() { "M5 12h14M13 6l6 6-6 6" } else { "M19 12H5M11 6l-6 6 6 6" } />
                    </svg>
                    <span>
                        {move || {
                            if left.get() {
                                crate::interface::lang::t("Menu à droite")
                            } else {
                                crate::interface::lang::t("Menu à gauche")
                            }
                        }}
                    </span>
                </button>
            </div>
            // Two strokes, that cross when it is open.
            <button
                type="button"
                class="side-bar-open"
                aria-label=crate::interface::lang::t("Menu")
                aria-controls="side-bar-list"
                aria-expanded=move || if open.get() { "true" } else { "false" }
                on:click=move |_| open.update(|open| *open = !*open)
            >
                <span class="side-bar-strokes" aria-hidden="true"></span>
            </button>
        </nav>
    }
}

#[cfg(feature = "hydrate")]
pub use browser::close as close_menu;

#[cfg(feature = "hydrate")]
mod browser {
    use std::time::Duration;

    use leptos::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Element, HtmlElement};

    use super::KEY;

    type Bar = NodeRef<leptos::html::Nav>;

    /// How long the entries take to fly back into the header (`main.css`).
    const BACK: Duration = Duration::from_millis(320);

    fn root() -> Option<HtmlElement> {
        web_sys::window()?
            .document()?
            .document_element()?
            .dyn_into()
            .ok()
    }

    fn set_class(name: &str, on: bool) {
        if let Some(root) = root() {
            let _ = root.class_list().toggle_with_force(name, on);
        }
    }

    fn has_class(name: &str) -> bool {
        root().is_some_and(|root| root.class_list().contains(name))
    }

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    fn header_row() -> Option<Element> {
        web_sys::window()?
            .document()?
            .query_selector(".site-header .header-row")
            .ok()
            .flatten()
    }

    fn all(within: &Element, selector: &str) -> Vec<HtmlElement> {
        let Ok(found) = within.query_selector_all(selector) else {
            return Vec::new();
        };
        (0..found.length())
            .filter_map(|k| found.item(k)?.dyn_into().ok())
            .collect()
    }

    /// Tells an element where it comes from: the way from its place to there.
    fn fly_from(element: &HtmlElement, from: &Element) {
        let (a, b) = (
            element.get_bounding_client_rect(),
            from.get_bounding_client_rect(),
        );
        // A jump down the page leaves the header a screen or ten above: the
        // entries then come from just over the top edge, not from up there.
        let height = a.height();
        let x = b.left() + b.width() / 2.0 - a.left() - a.width() / 2.0;
        let y = (b.top() + b.height() / 2.0).max(-height) - a.top() - height / 2.0;
        let style = element.style();
        let _ = style.set_property("--fly-x", &format!("{x:.0}px"));
        let _ = style.set_property("--fly-y", &format!("{y:.0}px"));
    }

    fn measure(bar: &Element, row: &Element) {
        // By address, not by rank: « Entrer » is not in every row.
        let places = all(row, "a");
        for entry in all(bar, "a:not(.side-bar-more)") {
            let address = entry.get_attribute("href");
            if let Some(place) = places
                .iter()
                .find(|place| place.get_attribute("href") == address)
            {
                fly_from(&entry, place);
            }
        }
        for button in all(bar, ".side-bar-open") {
            fly_from(&button, row);
        }
    }

    /// Upright or not, by where the header's row is.
    fn settle(bar: Bar) {
        let Some(bar) = bar.get_untracked() else {
            return;
        };
        let aside = has_class("nav-aside");
        let row = header_row();
        // Two thresholds, so that a page resting on one does not flicker.
        let gone = row.as_ref().is_some_and(|row| {
            row.get_bounding_client_rect().top() < if aside { 20.0 } else { 4.0 }
        });
        if gone == aside {
            return;
        }
        if let Some(row) = &row {
            measure(&bar, row);
        }
        set_class("nav-aside", gone);
        if gone {
            set_class("nav-returning", false);
        } else {
            // To another page there is nowhere to fly back to; and kept away by
            // the approach, there is nothing to fly.
            if row.is_some() && !(has_class("temple") && has_class("nav-away")) {
                set_class("nav-returning", true);
                set_timeout(|| set_class("nav-returning", false), BACK);
            }
        }
    }

    fn write_side(left: bool) {
        if let Some(root) = root() {
            let _ = root.set_attribute("data-nav-side", if left { "left" } else { "right" });
        }
    }

    thread_local! {
        static OPEN: std::cell::Cell<Option<RwSignal<bool>>> = const { std::cell::Cell::new(None) };
    }

    /// Closes the list, for whoever takes a click before the bar hears it.
    pub fn close() {
        if let Some(open) = OPEN.get() {
            open.set(false);
        }
    }

    /// What is left of the way in, in screens: nothing once the first section
    /// has taken the view.
    fn way_left() -> f64 {
        let Some(window) = web_sys::window() else {
            return f64::INFINITY;
        };
        let height = window
            .inner_height()
            .ok()
            .and_then(|h| h.as_f64())
            .unwrap_or(1.0);
        window
            .document()
            .and_then(|d| d.get_element_by_id(crate::interface::design::INSIDE))
            .map_or(f64::INFINITY, |door| {
                door.get_bounding_client_rect().bottom() / height - 1.0
            })
    }

    /// On the homepage, off its first view: on the way to the door, or back
    /// from it. That stretch is a walk too, though it is the scroll that takes
    /// it, and the bar came in over it (Gloire, 25 December 2026).
    fn approaching() -> bool {
        let Some(window) = web_sys::window() else {
            return false;
        };
        window.scroll_y().unwrap_or(0.0) > 4.0
            && window
                .location()
                .pathname()
                .is_ok_and(|path| super::Place::of(&path, false) == super::Place::Outside)
    }

    pub fn follow(bar: Bar, left: RwSignal<bool>, open: RwSignal<bool>, inside: RwSignal<bool>) {
        let look = move || {
            let left = way_left();
            // The door is as good as open a third of a screen before the end;
            // the walk itself is over only at the end.
            let now = left <= 0.35;
            set_class("nav-away", left > 0.04 && approaching());
            if inside.get_untracked() != now {
                inside.set(now);
            }
        };
        // `App` mounts the bar once: the signal outlives every caller.
        OPEN.set(Some(open));
        Effect::new(move |_| {
            if storage()
                .and_then(|s| s.get_item(KEY).ok().flatten())
                .is_some_and(|side| side == "left")
            {
                left.set(true);
            }
            write_side(left.get_untracked());
            settle(bar);
            look();
        });

        let path = leptos_router::hooks::use_location().pathname;
        Effect::new(move |_| {
            path.track();
            open.set(false);
            request_animation_frame(move || {
                settle(bar);
                look();
            });
        });

        // Under the open list the page neither scrolls nor takes the keyboard.
        Effect::new(move |_| {
            let open = open.get();
            set_class("menu-open", open);
            let Some(document) = web_sys::window().and_then(|w| w.document()) else {
                return;
            };
            for under in ["main#contenu", ".site-footer", ".temple-controls"] {
                if let Ok(Some(under)) = document.query_selector(under) {
                    let _ = under.toggle_attribute_with_force("inert", open);
                }
            }
        });

        // `App` mounts the bar once: these live as long as the page.
        let _ = window_event_listener(leptos::ev::scroll, move |_| {
            settle(bar);
            look();
        });
        // A tablet turned may gain the margin, where nothing opens or closes.
        let _ = window_event_listener(leptos::ev::resize, move |_| {
            let wide = web_sys::window()
                .and_then(|w| w.inner_width().ok()?.as_f64())
                .is_some_and(|width| width >= 1180.0);
            if wide {
                open.set(false);
            }
            settle(bar);
        });
        let _ = window_event_listener(leptos::ev::keydown, move |event| {
            if event.key() == "Escape" {
                open.set(false);
            }
        });
        // The choice of a page closes it — « Entrer » leads to the page one
        // may already be on.
        let _ = window_event_listener(leptos::ev::click, move |event| {
            if !open.get_untracked() {
                return;
            }
            let target = event.target().and_then(|t| t.dyn_into::<Element>().ok());
            if target.is_some_and(|target| matches!(target.closest(".side-bar a"), Ok(Some(_)))) {
                open.set(false);
            }
        });
    }

    /// To the other side of the screen, sliding there.
    pub fn cross(bar: Bar, left: RwSignal<bool>) {
        let Some(bar) = bar.get_untracked() else {
            return;
        };
        let before = bar.get_bounding_client_rect().left();
        let now = !left.get_untracked();
        left.set(now);
        write_side(now);
        if let Some(storage) = storage() {
            let _ = storage.set_item(KEY, if now { "left" } else { "right" });
        }
        let way = before - bar.get_bounding_client_rect().left();
        let _ = HtmlElement::style(&bar).set_property("--cross", &format!("{way:.0}px"));
    }
}

#[cfg(test)]
mod tests {
    use super::Place;

    #[test]
    fn the_homepage_is_two_places_in_every_language() {
        for home in ["/fr", "/fr/", "/en", "/he"] {
            assert_eq!(Place::of(home, false), Place::Outside, "{home}");
            assert_eq!(Place::of(home, true), Place::Inside, "{home}");
        }
        for other in ["/fr/why", "/en/app", "/fr/bible"] {
            assert_eq!(Place::of(other, false), Place::Elsewhere, "{other}");
            assert_eq!(Place::of(other, true), Place::Elsewhere, "{other}");
        }
    }
}
