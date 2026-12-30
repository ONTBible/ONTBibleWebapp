//! A button to hold down: while it is held, the page scrolls by itself, and
//! the temple goes by at the pace the scroll gives it (Gloire, 25 December
//! 2026: « dès que tu appuies sur le bouton, le scroll doit être maintenu »).
//!
//! **Half « Entrer »'s pace.** The camera is driven by the scroll, so the
//! scroll's speed is the walk's. « Entrer » covers two screens in 4.2 s
//! (`door.rs`) — a click that takes one somewhere; holding the button is a
//! walk, and at « Entrer »'s pace it was too fast (Gloire, 25 December 2026:
//! « trop rapide le scroll »). One screen in 4.2 s, then, and steadily — any
//! change of speed would be a change in the walk.
//! It sets off over a third of a second, and stops over as long: a jolt of the
//! scroll is a jolt of the camera.
//!
//! Under the menu's two strokes on a phone or a tablet; on a wide screen,
//! under the navigation that stands in the margin.
//! Only where the temple is (`html.temple`), and not while it walks between
//! two pages: there, nothing is the reader's to scroll.

use leptos::prelude::*;

#[component]
pub fn HoldToScroll() -> impl IntoView {
    let held = RwSignal::new(false);
    let press = move |on: bool| {
        held.set(on);
        #[cfg(feature = "hydrate")]
        browser::hold(on);
    };
    view! {
        <button
            type="button"
            class="hold-to-scroll"
            aria-label=crate::interface::lang::t("Maintenir pour défiler")
            aria-pressed=move || if held.get() { "true" } else { "false" }
            on:pointerdown=move |event| {
                #[cfg(feature = "hydrate")]
                browser::capture(&event);
                let _ = &event;
                press(true);
            }
            on:pointerup=move |_| press(false)
            on:pointercancel=move |_| press(false)
            on:lostpointercapture=move |_| press(false)
            // A long press on a phone would open the callout, and a right
            // click a menu: neither is what holding the button asks for.
            on:contextmenu=move |event| event.prevent_default()
            on:keydown=move |event| {
                if matches!(event.key().as_str(), " " | "Enter") {
                    event.prevent_default();
                    if !event.repeat() {
                        press(true);
                    }
                }
            }
            on:keyup=move |event| {
                if matches!(event.key().as_str(), " " | "Enter") {
                    press(false);
                }
            }
            on:blur=move |_| press(false)
        >
            <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor"
                stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M7 7l5 5 5-5" />
                <path d="M7 13l5 5 5-5" />
            </svg>
        </button>
    }
}

/// Screens a second: one screen in « Entrer »'s 4.2 s.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
const SCREENS_PER_SECOND: f64 = 1.0 / 4.2;
/// Seconds to reach that pace, and to come to a stop.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
const RAMP: f64 = 0.35;

/// The speed, in screens a second, one frame of `dt` seconds after `speed`,
/// held or let go: towards the pace or towards rest, never past either.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
fn next_speed(speed: f64, held: bool, dt: f64) -> f64 {
    let step = SCREENS_PER_SECOND * dt / RAMP;
    if held {
        (speed + step).min(SCREENS_PER_SECOND)
    } else {
        (speed - step).max(0.0)
    }
}

#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::Cell;

    use leptos::prelude::*;
    use wasm_bindgen::JsCast;

    thread_local! {
        static HELD: Cell<bool> = const { Cell::new(false) };
        static RUNNING: Cell<bool> = const { Cell::new(false) };
        /// The speed now, in screens a second.
        static SPEED: Cell<f64> = const { Cell::new(0.0) };
        /// Where the scroll should be, to the fraction of a pixel: a browser
        /// that rounds `scrollY` would otherwise lose a different fraction on
        /// every frame, and the walk would shiver.
        static AT: Cell<f64> = const { Cell::new(0.0) };
        static LAST: Cell<f64> = const { Cell::new(0.0) };
    }

    /// Keeps the pointer's release for the button, even once the finger has
    /// slid off it.
    pub fn capture(event: &web_sys::PointerEvent) {
        if let Some(target) = event
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            let _ = target.set_pointer_capture(event.pointer_id());
        }
    }

    pub fn hold(on: bool) {
        HELD.with(|h| h.set(on));
        if on && !RUNNING.with(|r| r.replace(true)) {
            let Some(window) = web_sys::window() else {
                RUNNING.with(|r| r.set(false));
                return;
            };
            AT.with(|a| a.set(window.scroll_y().unwrap_or(0.0)));
            LAST.with(|l| l.set(now(&window)));
            request_animation_frame(frame);
        }
    }

    fn now(window: &web_sys::Window) -> f64 {
        window
            .performance()
            .map(|clock| clock.now() / 1000.0)
            .unwrap_or(0.0)
    }

    fn frame() {
        let Some(window) = web_sys::window() else {
            RUNNING.with(|r| r.set(false));
            return;
        };
        let t = now(&window);
        let dt = (t - LAST.with(|l| l.replace(t))).clamp(0.0, 0.1);
        let held = HELD.with(Cell::get);
        let speed = super::next_speed(SPEED.with(Cell::get), held, dt);
        SPEED.with(|s| s.set(speed));

        let viewport = window
            .inner_height()
            .ok()
            .and_then(|h| h.as_f64())
            .unwrap_or(800.0);
        let bottom = document()
            .document_element()
            .map(|e| e.scroll_height() as f64)
            .unwrap_or(viewport)
            - viewport;
        let scrolled = window.scroll_y().unwrap_or(0.0);
        // The reader scrolled meanwhile, or the page moved under the scroll:
        // go on from where it is.
        let mut at = AT.with(Cell::get);
        if (scrolled - at).abs() > 2.0 {
            at = scrolled;
        }
        at = (at + speed * viewport * dt).min(bottom.max(0.0));
        AT.with(|a| a.set(at));
        // `html` scrolls smoothly: a plain `scrollTo` would start a smooth
        // scroll of its own on every frame, and the two would fight (`door.rs`).
        let options = web_sys::ScrollToOptions::new();
        options.set_top(at);
        options.set_behavior(web_sys::ScrollBehavior::Instant);
        window.scroll_to_with_scroll_to_options(&options);

        let walking = document()
            .document_element()
            .is_some_and(|e| e.class_list().contains("temple-walking"));
        if (speed > 0.0 || held) && at < bottom - 0.5 && !walking {
            request_animation_frame(frame);
        } else {
            SPEED.with(|s| s.set(0.0));
            RUNNING.with(|r| r.set(false));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_sets_off_and_stops_over_the_ramp_and_holds_half_entrer_s_pace_between() {
        let frame = 1.0 / 120.0;
        let mut speed = 0.0;
        let mut seconds = 0.0;
        while speed < SCREENS_PER_SECOND {
            speed = next_speed(speed, true, frame);
            seconds += frame;
        }
        assert!(
            (seconds - RAMP).abs() < 2.0 * frame,
            "set off in {seconds} s"
        );
        // Held, it stays at the pace: no frame goes past it.
        for _ in 0..600 {
            speed = next_speed(speed, true, frame);
            assert_eq!(speed, SCREENS_PER_SECOND);
        }
        let mut seconds = 0.0;
        while speed > 0.0 {
            speed = next_speed(speed, false, frame);
            seconds += frame;
            assert!(speed >= 0.0);
        }
        assert!(
            (seconds - RAMP).abs() < 2.0 * frame,
            "stopped in {seconds} s"
        );
        // Half « Entrer »'s two screens in 4.2 s.
        assert!((SCREENS_PER_SECOND * 4.2 - 1.0).abs() < 1e-9);
    }
}
