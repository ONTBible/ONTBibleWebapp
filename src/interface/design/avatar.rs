//! A reader's avatar — their photo, else their initials, else the account
//! glyph.
//!
//! ## One component, two places
//!
//! The sidebar's account row drew it, and the identity card at the top of the
//! account sheet draws it too (10 December 2026). Two copies of the same three
//! cases end up deciding them differently — a reader with initials but no photo
//! would get a disc in one place and a glyph in the other.
//!
//! The app does the same: `Portrait(profil:octets:taille:)` serves its sidebar
//! row at 26 pt and its tab header at 56 pt, from one view.
//!
//! Not to be confused with `Portrait`, next door: that one is the author's
//! cut-out photograph with its glow, on the edition's pages.

use leptos::prelude::*;

/// The three faces of an avatar, decided once.
#[component]
pub fn Avatar(
    profile: crate::domain::profile::Profile,
    /// The disc's size, as a Tailwind size class: `size-[1.6em]` in the sidebar
    /// row, `size-14` — 56 pt, the app's default — on the identity card.
    #[prop(into)]
    size: String,
    /// The initials' type size. Relative in the sidebar, where the row's font
    /// sets the scale; absolute on the card, where the disc is fixed.
    #[prop(into, default = "text-[0.62em]".to_string())]
    initials_text: String,
) -> impl IntoView {
    let image = profile
        .portrait
        .as_deref()
        .and_then(crate::domain::profile::portrait_url);
    let initials = profile.initials();

    match (image, initials.is_empty()) {
        (Some(url), _) => view! {
            <img
                src=url
                alt=""
                aria-hidden="true"
                class=format!("{size} shrink-0 rounded-full object-cover")
            />
        }
        .into_any(),
        (None, false) => view! {
            <span
                aria-hidden="true"
                class=format!(
                    "{size} flex shrink-0 items-center justify-center rounded-full \
                     bg-brand-ink font-medium text-on-brand {initials_text}",
                )
            >
                {initials}
            </span>
        }
        .into_any(),
        // Neither photo nor name: the account glyph, filled.
        (None, true) => view! {
            <svg
                aria-hidden="true"
                viewBox="0 0 256 256"
                fill="currentColor"
                class=format!("{size} shrink-0")
            >
                <path d=crate::interface::design::symbols::trace("compte", true) />
            </svg>
        }
        .into_any(),
    }
}
