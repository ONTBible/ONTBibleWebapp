//! « Son » — the button that lets the altar's fire be heard.
//!
//! Off by default, and it has to be: a browser refuses any sound a gesture
//! did not start, and a page that speaks unbidden is one a reader closes. The
//! choice is kept (`ont.son`); kept on, the fire waits for the first touch of
//! the page to sound, since that touch is the gesture the browser asks for.
//!
//! Shown only where the temple runs (`html.temple`): without the scene there
//! is no fire to hear.

use leptos::prelude::*;

#[cfg(feature = "hydrate")]
const KEY: &str = "ont.son";

#[component]
pub fn FireSound() -> impl IntoView {
    let on = RwSignal::new(false);

    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::JsCast;

        let storage = || web_sys::window()?.local_storage().ok().flatten();
        if storage()
            .and_then(|s| s.get_item(KEY).ok().flatten())
            .is_some_and(|v| v == "1")
        {
            // Kept on: sound at the first gesture anywhere in the page.
            on.set(true);
            let first = wasm_bindgen::closure::Closure::once_into_js(move || {
                if on.get_untracked() {
                    super::fire_sound_audio::set(true);
                }
            });
            if let Some(document) = web_sys::window().and_then(|w| w.document()) {
                let options = web_sys::AddEventListenerOptions::new();
                options.set_once(true);
                for kind in ["pointerdown", "keydown"] {
                    let _ = document
                        .add_event_listener_with_callback_and_add_event_listener_options(
                            kind,
                            first.unchecked_ref(),
                            &options,
                        );
                }
            }
        }
        Effect::new(move |previous: Option<bool>| {
            let now = on.get();
            if let Some(storage) = storage() {
                let _ = storage.set_item(KEY, if now { "1" } else { "0" });
            }
            // On load the effect runs once with the kept value: that is not a
            // gesture, and the listener above handles it.
            if previous.is_some() {
                super::fire_sound_audio::set(now);
            }
            now
        });
    }

    view! {
        <button
            type="button"
            class="fire-sound fixed bottom-6 start-4 z-30 items-center gap-2 rounded-full border border-hairline bg-night/70 px-3 py-1.5 text-[0.7rem] uppercase tracking-[0.09em] text-ink-soft backdrop-blur-sm lamp-hover hover:border-gold/50 hover:text-accent sm:start-6 sm:text-xs"
            aria-pressed=move || if on.get() { "true" } else { "false" }
            aria-label="Le son du feu"
            on:click=move |_| on.update(|v| *v = !*v)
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
            <span>{move || if on.get() { "Son" } else { "Son coupé" }}</span>
        </button>
    }
}
