//! A screen pushed inside a sheet — the app's `NavigationStack` destination,
//! with its inline bar.
//!
//! ## What was measured
//!
//! On the app's « Profil », pushed in the « Vous » sheet (iPad, 2 px per pt,
//! 10 December 2026):
//!
//! ```text
//! bar            63.5 pt from the sheet's top to its hairline
//! back  ‹        a 44 pt glass circle, centred 32 pt from the top-left corner
//!                its fill: 13 % white over the bar — `glass--capsule` gives 14
//! chevron        white, 11 × 18.5 pt, 1 pt left of the circle's centre
//!                — a stroke of 3: at 2.5 it measured 10 × 17.5
//! title          white, semibold, centred on the sheet, level with the circle
//! bar, scrolled  #29141A — the surface, plus 1.6 % of the label
//! hairline       one device pixel, #3B2B2E — 9 % of the label
//! ```
//!
//! The capture was scrolled. At rest the bar has neither fill nor hairline —
//! the system's scroll-edge appearance — and both arrive when content slides
//! under it.
//!
//! ## Over the root, not instead of it
//!
//! The screen covers the whole card, grabber excepted. The root stays mounted
//! beneath with its scroll position, the way a `NavigationStack` keeps it: back
//! is where you left, not at the top.

use leptos::prelude::*;

#[component]
pub fn SheetPage(
    /// The centred title — the app's `navigationTitle`.
    #[prop(into)]
    title: String,
    /// The ‹: one screen up.
    on_back: Callback<()>,
    /// Playing its way out: the slide to the right, then `on_left`.
    #[prop(into)]
    leaving: Signal<bool>,
    /// The way out is over; the host unmounts it.
    on_left: Callback<()>,
    /// Already there when the page arrived — a reload, a shared link: no slide.
    #[prop(optional)]
    instant: bool,
    children: Children,
) -> impl IntoView {
    let scrolled = RwSignal::new(false);
    let back = NodeRef::<leptos::html::Button>::new();

    // **Focus follows the push**, as VoiceOver follows it in the app: the
    // keyboard lands on the ‹ of the new screen, not on a row of the screen
    // now hidden beneath it. Not on arrival — the sheet places it then.
    #[cfg(feature = "hydrate")]
    if !instant {
        request_animation_frame(move || {
            if let Some(button) = back.get_untracked() {
                let _ = button.focus();
            }
        });
    }

    let label = title.clone();
    view! {
        <section
            aria-label=label
            class="sheet-page absolute inset-0 z-[5] overflow-hidden bg-night"
            class=("sheet-page--enter", move || !instant)
            class=("sheet-page--leaving", move || leaving.get())
            on:animationend=move |event| {
                // Its own animation only: those of its rows bubble up here too.
                if event.target() == event.current_target() && leaving.get_untracked() {
                    on_left.run(());
                }
            }
        >
            // **Over the content, not above it**: the body scrolls *under* the
            // bar, which lets it show through, blurred — on the app's capture,
            // a line of the profile's header is still legible behind « Profil ».
            <div
                class="sheet-page__bar absolute inset-x-0 top-0 z-10 flex h-[3.96875rem] items-center \
                       justify-center border-b-[0.5px] border-transparent"
                class=("sheet-page__bar--scrolled", move || scrolled.get())
            >
                <button
                    type="button"
                    node_ref=back
                    aria-label="Retour"
                    // `glass--capsule` without `glass`: the latter's
                    // `saturate(180%)` turned the bar's red up beneath the
                    // circle — #422831 where the app measures #463237.
                    class="glass--capsule pressed absolute start-2.5 top-2.5 grid size-11 \
                           place-items-center rounded-full label-ink \
                           focus-visible:outline focus-visible:outline-2 \
                           focus-visible:outline-offset-2 focus-visible:outline-accent"
                    on:click=move |_| on_back.run(())
                >
                    // `chevron.backward`: 11 × 18.5 pt, one point left of
                    // centre — the optical centre of an arrow is its point.
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 11 18.5"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="3"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        class="h-[1.15625rem] w-[0.6875rem] -translate-x-px"
                    >
                        <path d="M9.5 1.5 1.75 9.25 9.5 17" />
                    </svg>
                </button>
                <h2 class="system-font m-0 max-w-[calc(100%-7.5rem)] truncate \
                           text-[length:var(--ont-ui-headline-size)] font-semibold \
                           leading-[1.375rem] label-ink">
                    {title}
                </h2>
            </div>
            <div
                class="app-screen absolute inset-0 overflow-y-auto px-4 pt-[3.96875rem] pb-6"
                on:scroll=move |event| {
                    let now = event_target::<leptos::web_sys::Element>(&event).scroll_top() > 0;
                    if scrolled.get_untracked() != now {
                        scrolled.set(now);
                    }
                }
            >
                {children()}
            </div>
        </section>
    }
}
