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
//! ## Swiped back, as in iPadOS
//!
//! Asked by Gloire on 10 December 2026: drag the screen to the right to go back
//! to the root. iPadOS 26 takes that swipe from anywhere on the screen, not
//! only from its edge, and so does this one:
//!
//! - it becomes the gesture only past 10 px, and only if it goes **right and
//!   mostly sideways** — a vertical move stays a scroll;
//! - never from a field, a slider, or a row that scrolls sideways: those need
//!   the gesture for themselves;
//! - released past half the width, or thrown, it goes back — the same way as
//!   the ‹, through the history, so the address follows; otherwise the screen
//!   settles back;
//! - the root beneath is dimmed, and lightens as the screen leaves, and the
//!   screen's left edge casts a shadow: the depth UIKit gives the gesture.

//! ## Over the root, not instead of it
//!
//! The screen covers the whole card, grabber excepted. The root stays mounted
//! beneath with its scroll position, the way a `NavigationStack` keeps it: back
//! is where you left, not at the top.

use leptos::prelude::*;

/// A pointer that went down on the screen, until it says what it is.
#[cfg(feature = "hydrate")]
#[derive(Clone, Copy)]
struct Drag {
    pointer: i32,
    x0: f64,
    y0: f64,
    /// `None` while undecided, `Some(true)` once the gesture is ours.
    ours: Option<bool>,
    dx: f64,
    last_x: f64,
    last_t: f64,
    /// Pixels per millisecond, smoothed over the last moves.
    velocity: f64,
}

/// Where a swipe must not start: what needs a sideways drag for itself.
#[cfg(feature = "hydrate")]
fn reserved(event: &leptos::ev::PointerEvent, stop: &web_sys::Element) -> bool {
    use leptos::wasm_bindgen::JsCast;
    let Some(target) = event
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return false;
    };
    if target
        .closest("input, textarea, select, [contenteditable], [role='slider'], [data-no-swipe]")
        .ok()
        .flatten()
        .is_some()
    {
        return true;
    }
    // A row that scrolls sideways — the selection bar, a segmented filter.
    let window = web_sys::window();
    let mut node = Some(target);
    while let Some(element) = node {
        if &element == stop {
            break;
        }
        if element.scroll_width() > element.client_width() + 1 {
            let overflow = window
                .as_ref()
                .and_then(|w| w.get_computed_style(&element).ok().flatten())
                .and_then(|style| style.get_property_value("overflow-x").ok())
                .unwrap_or_default();
            if overflow == "auto" || overflow == "scroll" {
                return true;
            }
        }
        node = element.parent_element();
    }
    false
}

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
    let page = NodeRef::<leptos::html::Section>::new();
    #[cfg(feature = "hydrate")]
    let drag = StoredValue::new(None::<Drag>);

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

    // **Released**: past half the width, or thrown — UIKit's two thresholds —
    // it goes back; otherwise it settles where it was. Going back keeps the
    // position the finger left: the way out (`sheet-pop-out`, which has no
    // `from`) starts from there instead of jumping.
    #[cfg(feature = "hydrate")]
    let release = move |event: &leptos::ev::PointerEvent, cancelled: bool| {
        let Some(d) = drag.get_value() else {
            return;
        };
        if event.pointer_id() != d.pointer {
            return;
        }
        drag.set_value(None);
        if d.ours != Some(true) {
            return;
        }
        let Some(element) = page.get_untracked() else {
            return;
        };
        let _ = element.class_list().remove_1("sheet-page--dragging");
        let width = element.offset_width() as f64;
        if !cancelled && (d.dx > width * 0.5 || (d.velocity > 0.5 && d.dx > 20.0)) {
            on_back.run(());
        } else {
            let style = element.style();
            let _ = style.set_property("transition", "transform 0.3s var(--ont-push)");
            let _ = style.set_property("transform", "translateX(0px)");
            let _ = style.set_property("--swipe", "0");
            set_timeout(
                move || {
                    if let Some(element) = page.get_untracked() {
                        let style = element.style();
                        let _ = style.remove_property("transition");
                        let _ = style.remove_property("transform");
                    }
                },
                std::time::Duration::from_millis(320),
            );
        }
    };

    let label = title.clone();
    view! {
        <section
            aria-label=label
            node_ref=page
            // `pan-y`: the browser keeps the vertical scroll, and hands the
            // sideways moves to the gesture below.
            class="sheet-page absolute inset-0 z-[5] touch-pan-y bg-night"
            class=("sheet-page--enter", move || !instant)
            class=("sheet-page--leaving", move || leaving.get())
            on:pointerdown=move |event: leptos::ev::PointerEvent| {
                #[cfg(feature = "hydrate")]
                {
                    if !event.is_primary() || event.button() != 0 || leaving.get_untracked() {
                        return;
                    }
                    let Some(element) = page.get_untracked() else {
                        return;
                    };
                    if reserved(&event, &element) {
                        return;
                    }
                    let (x, y) = (event.client_x() as f64, event.client_y() as f64);
                    drag.set_value(Some(Drag {
                        pointer: event.pointer_id(),
                        x0: x,
                        y0: y,
                        ours: None,
                        dx: 0.0,
                        last_x: x,
                        last_t: event.time_stamp(),
                        velocity: 0.0,
                    }));
                }
                #[cfg(not(feature = "hydrate"))]
                let _ = event;
            }
            on:pointermove=move |event: leptos::ev::PointerEvent| {
                #[cfg(feature = "hydrate")]
                {
                    let Some(mut d) = drag.get_value() else {
                        return;
                    };
                    if event.pointer_id() != d.pointer {
                        return;
                    }
                    let Some(element) = page.get_untracked() else {
                        return;
                    };
                    let (x, y) = (event.client_x() as f64, event.client_y() as f64);
                    let (dx, dy) = (x - d.x0, y - d.y0);
                    if d.ours.is_none() {
                        if dx.abs().max(dy.abs()) < 10.0 {
                            return;
                        }
                        if dx > 0.0 && dx > dy.abs() * 1.2 {
                            d.ours = Some(true);
                            let _ = element.set_pointer_capture(d.pointer);
                            let _ = element.style().set_property("transition", "none");
                            let _ = element.class_list().add_1("sheet-page--dragging");
                        } else {
                            // A scroll, or a move to the left: not ours.
                            drag.set_value(None);
                            return;
                        }
                    }
                    let t = event.time_stamp();
                    let dt = (t - d.last_t).max(1.0);
                    d.velocity = 0.7 * ((x - d.last_x) / dt) + 0.3 * d.velocity;
                    d.last_x = x;
                    d.last_t = t;
                    d.dx = dx.max(0.0);
                    let width = (element.offset_width() as f64).max(1.0);
                    let style = element.style();
                    let _ = style.set_property("transform", &format!("translateX({}px)", d.dx));
                    let _ = style.set_property("--swipe", &format!("{}", (d.dx / width).min(1.0)));
                    event.prevent_default();
                    drag.set_value(Some(d));
                }
                #[cfg(not(feature = "hydrate"))]
                let _ = event;
            }
            on:pointerup=move |event: leptos::ev::PointerEvent| {
                #[cfg(feature = "hydrate")]
                release(&event, false);
                #[cfg(not(feature = "hydrate"))]
                let _ = event;
            }
            on:pointercancel=move |event: leptos::ev::PointerEvent| {
                #[cfg(feature = "hydrate")]
                release(&event, true);
                #[cfg(not(feature = "hydrate"))]
                let _ = event;
            }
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
                // Below `lg` the sheet is a full screen under the floating
                // tab bar (see `Sheet`): the last row scrolls clear of it.
                class="app-screen absolute inset-0 overflow-y-auto px-4 pt-[3.96875rem] pb-6 \
                       max-lg:pb-[calc(var(--tab-bar)+env(safe-area-inset-bottom)+100lvh-100dvh+1.5rem)]"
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
