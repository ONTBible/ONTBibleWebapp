//! « Son » — the button that lets the altar's fire be heard.
//!
//! On by default — Gloire's call, 24 December 2026. A browser still refuses
//! any sound a gesture did not start, so the fire waits for the first touch
//! of the page (a click, a key) and sounds from there; until then the button
//! already says « Son ». Turned off, it stays off: the choice is kept
//! (`ont.son`).
//!
//! Shown only where the temple runs (`html.temple`): without the scene there
//! is no fire to hear.
//!
//! **Mounted once, by `App`, not by the homepage** — Gloire, 24 December
//! 2026: « le bruit de feu il faut qu'il reste sur toutes les pages ». Mounted
//! by the door, it lived and died with the homepage: the button vanished on
//! « Le pourquoi » while the fire kept burning, with nothing left to stop it.
//! It now follows the path the way the temple does: it sounds on every page
//! of the showcase, falls silent in the webapp — without touching the
//! reader's choice — and comes back with the showcase.

use leptos::prelude::*;

#[cfg(feature = "hydrate")]
const KEY: &str = "ont.son";

#[cfg(feature = "hydrate")]
fn storage() -> Option<web_sys::Storage> {
    // Refused in private browsing on some browsers: then nothing is kept.
    web_sys::window()?.local_storage().ok().flatten()
}

#[component]
pub fn FireSound() -> impl IntoView {
    let on = RwSignal::new(false);
    // A gesture has happened: until then the browser would refuse the sound.
    #[cfg(feature = "hydrate")]
    let unlocked = RwSignal::new(false);

    #[cfg(feature = "hydrate")]
    {
        let location = leptos_router::hooks::use_location();
        Effect::new(move |_| {
            let path = location.pathname.get();
            // The temple's own test (`temple.rs`): where it draws, it burns.
            let showcase = !crate::domain::reading::is_reader(&path) && !path.starts_with("/admin");
            if unlocked.get_untracked() {
                super::fire_sound_audio::set(showcase && on.get_untracked());
            }
        });
    }

    // The reader's choice, restored after hydration: set during it, the
    // signal would change without the page — rendered off by the server —
    // being told, and the button would say « Son coupé » over a burning fire.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        use wasm_bindgen::JsCast;

        let kept_off = storage()
            .and_then(|s| s.get_item(KEY).ok().flatten())
            .is_some_and(|v| v == "0");
        if kept_off {
            return;
        }
        // On, by default or by choice: sound at the first gesture anywhere in
        // the page — the gesture the browser waits for.
        on.set(true);
        let first = wasm_bindgen::closure::Closure::once_into_js(move || {
            unlocked.set(true);
            if on.get_untracked() {
                super::fire_sound_audio::set(true);
            }
        });
        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            let options = web_sys::AddEventListenerOptions::new();
            options.set_once(true);
            for kind in ["pointerdown", "keydown"] {
                let _ = document.add_event_listener_with_callback_and_add_event_listener_options(
                    kind,
                    first.unchecked_ref(),
                    &options,
                );
            }
        }
    });

    // Only a click changes the choice, and only a click writes it down.
    let toggle = move |_| {
        let now = !on.get_untracked();
        on.set(now);
        #[cfg(feature = "hydrate")]
        {
            if let Some(storage) = storage() {
                let _ = storage.set_item(KEY, if now { "1" } else { "0" });
            }
            unlocked.set(true);
            super::fire_sound_audio::set(now);
        }
    };

    view! {
        <button
            type="button"
            class="fire-sound fixed bottom-6 start-4 z-30 items-center gap-2 rounded-full border border-hairline bg-night/70 px-3 py-1.5 text-[0.7rem] uppercase tracking-[0.09em] text-ink-soft backdrop-blur-sm lamp-hover hover:border-gold/50 hover:text-accent sm:start-6 sm:text-xs"
            aria-pressed=move || if on.get() { "true" } else { "false" }
            aria-label=crate::interface::lang::t("Le son du feu")
            on:click=toggle
        >
            <svg
                viewBox="0 0 24 24"
                class="size-4 shrink-0"
                fill="none"
                stroke="currentColor"
                stroke-width="1.6"
                stroke-linejoin="round"
                stroke-linecap="round"
                aria-hidden="true"
            >
                <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
                <Show
                    when=move || on.get()
                    fallback=|| view! { <path d="M16 9.5l5 5M21 9.5l-5 5" /> }
                >
                    <path d="M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11" />
                </Show>
            </svg>
            <span>{move || if on.get() { crate::interface::lang::t("Son") } else { crate::interface::lang::t("Son coupé") }}</span>
        </button>
    }
}
