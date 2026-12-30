//! The alphabetical rail of an index — `ONTRailDeLettres` in the app.

use leptos::prelude::*;

use crate::interface::design::extent;

/// The letters of a list, on its right edge: a thumb slides over them and the
/// list follows.
///
/// ## One gesture, not twenty-three buttons
///
/// A letter is fifteen points high: too small to aim at while walking. So the
/// letter is read from **where the finger is** on the rail, from the first
/// contact on, and `on_letter` is called each time it changes.
///
/// Each letter is a link all the same: without JavaScript it leads to the
/// page that starts there, and with a keyboard it is reached like any link.
#[component]
pub fn LetterRail(
    letters: Vec<char>,
    /// Where a letter leads without JavaScript.
    href: impl Fn(char) -> String,
    #[prop(into)] on_letter: Callback<char>,
    /// The letter the finger was lifted on.
    #[prop(into)]
    on_settled: Callback<char>,
) -> impl IntoView {
    let under_finger = RwSignal::new(None::<char>);
    let rail = NodeRef::<leptos::html::Nav>::new();

    let follow = {
        let letters = letters.clone();
        move |event: &leptos::ev::PointerEvent| {
            let Some(rail) = rail.get_untracked() else {
                return;
            };
            let bounds = extent(&rail);
            let letter = letter_at(
                &letters,
                f64::from(event.client_y()) - bounds.top,
                bounds.height,
            );
            if letter.is_some() && letter != under_finger.get_untracked() {
                under_finger.set(letter);
                letter.into_iter().for_each(|letter| on_letter.run(letter));
            }
        }
    };
    let start = follow.clone();
    let release = move || {
        if let Some(letter) = under_finger.get_untracked() {
            under_finger.set(None);
            on_settled.run(letter);
        }
    };
    let size = format!("--letters: {}", letters.len());

    view! {
        <nav
            node_ref=rail
            style=size
            aria-label=crate::interface::lang::t("Aller à une lettre")
            // `touch-none`: the finger drives the rail, not the page.
            class="letter-rail fixed end-0 top-1/2 z-30 flex w-[1.375rem] -translate-y-1/2 touch-none select-none flex-col sm:end-1"
            on:pointerdown=move |event| {
                #[cfg(feature = "hydrate")]
                if let Some(rail) = rail.get_untracked() {
                    // The gesture stays with the rail when the thumb drifts off it.
                    let _ = rail.set_pointer_capture(event.pointer_id());
                }
                start(&event);
            }
            on:pointermove=move |event| {
                if under_finger.get_untracked().is_some() {
                    follow(&event);
                }
            }
            on:pointerup=move |_| release()
            on:pointercancel=move |_| release()
        >
            {letters
                .into_iter()
                .map(|letter| {
                    view! {
                        <a
                            href=href(letter)
                            draggable="false"
                            class="flex min-h-0 flex-1 items-center justify-center font-heading font-semibold leading-none text-accent no-underline"
                            class=("letter-rail__held", move || under_finger.get() == Some(letter))
                            on:click=move |event| {
                                event.prevent_default();
                                // A pointer has already been followed; the
                                // keyboard has not (`detail` counts its clicks).
                                if event.detail() == 0 {
                                    on_letter.run(letter);
                                    on_settled.run(letter);
                                }
                            }
                        >
                            {letter.to_string()}
                        </a>
                    }
                })
                .collect_view()}
        </nav>
    }
}

/// The letter at a height of the rail; above and below, the first and the last.
fn letter_at(letters: &[char], y: f64, height: f64) -> Option<char> {
    let step = height / letters.len().max(1) as f64;
    let rank = (y / step.max(1.0)).max(0.0) as usize;
    letters.get(rank).or(letters.last()).copied()
}

#[cfg(test)]
mod tests {
    use super::letter_at;

    #[test]
    fn the_finger_finds_its_letter() {
        let letters = ['A', 'B', 'C'];
        assert_eq!(letter_at(&letters, 0.0, 45.0), Some('A'));
        assert_eq!(letter_at(&letters, 16.0, 45.0), Some('B'));
        assert_eq!(letter_at(&letters, -20.0, 45.0), Some('A'));
        assert_eq!(letter_at(&letters, 400.0, 45.0), Some('C'));
        assert_eq!(letter_at(&[], 10.0, 0.0), None);
    }
}
