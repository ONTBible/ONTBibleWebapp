//! What the reader decides about the temple: its fire heard or not, and the
//! walks from room to room taken or not.
//!
//! The walks go at a walker's pace, and the longest lasts half a minute: one
//! who comes to read must be able to do without (Gloire, 25 December 2026:
//! « mets aussi un bouton qui permet de couper les transitions à côté de
//! celui qui coupe le son »). Off, the next page's room is simply there, out
//! of a short night; pressed in the middle of a walk, the walk is over. The
//! choice is kept (`ont.marche`).
//!
//! Shown only where the temple runs (`html.temple`).

use leptos::prelude::*;

#[cfg(feature = "hydrate")]
const KEY: &str = "ont.marche";

/// The shape of both buttons.
pub(super) const PILL: &str = "flex items-center gap-2 rounded-full border border-hairline bg-night/70 px-3 py-1.5 text-[0.7rem] uppercase tracking-[0.09em] text-ink-soft backdrop-blur-sm lamp-hover hover:border-gold/50 hover:text-accent sm:text-xs";

#[component]
pub fn TempleControls() -> impl IntoView {
    view! {
        <div class="temple-controls fixed bottom-6 start-4 z-30 flex-wrap items-center gap-2 sm:start-6">
            <super::FireSound />
            <WalkToggle />
        </div>
    }
}

#[component]
fn WalkToggle() -> impl IntoView {
    let on = RwSignal::new(true);

    // The reader's choice, restored after hydration, like the sound's.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        let kept_off = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(KEY).ok().flatten())
            .is_some_and(|v| v == "0");
        if kept_off {
            on.set(false);
            super::door_gl::set_walks(false);
        }
    });

    let toggle = move |_| {
        let now = !on.get_untracked();
        on.set(now);
        #[cfg(feature = "hydrate")]
        {
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
            {
                let _ = storage.set_item(KEY, if now { "1" } else { "0" });
            }
            super::door_gl::set_walks(now);
        }
    };

    view! {
        <button
            type="button"
            class=PILL
            aria-pressed=move || if on.get() { "true" } else { "false" }
            aria-label=crate::interface::lang::t("Les transitions entre les pages")
            on:click=toggle
        >
            // Two footprints, one ahead of the other; struck through when off.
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
                <path d="M8.5 12.5c-2 0-3-2.2-3-4.7S6.700 3.500 8.200 3.500s2.800 1.800 2.800 4.300-.6 4.700-2.500 4.700zM7 15h3.200" />
                <path d="M15.700 17c-2 0-2.700-2.200-2.700-4.700s1.300-4.300 2.800-4.300 2.700 1.800 2.700 4.300-1 4.700-2.800 4.700zM14.200 19.700h3.100" />
                <Show when=move || !on.get()>
                    <path d="M3.500 20.500l17-17" />
                </Show>
            </svg>
            <span>
                {move || {
                    if on.get() {
                        crate::interface::lang::t("Transitions")
                    } else {
                        crate::interface::lang::t("Transitions coupées")
                    }
                }}
            </span>
        </button>
    }
}
