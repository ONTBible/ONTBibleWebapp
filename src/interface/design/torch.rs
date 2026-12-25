use leptos::prelude::*;

/// The torch the reader carries through the showcase (Gloire, 24 December
/// 2026: a torch whose fire really burns, and moves when the hand moves).
///
/// ## The point that clicks is not the torch
///
/// The torch is drawn by the page, so it can lag the hand by a frame, and a
/// frame is enough to miss a link. The point that clicks stays a **system
/// cursor** — a small bright dot, drawn by the operating system with no lag —
/// set in the heart of the fire. The torch is held around it: the flame rises
/// above, the burning head and the handle hang below. Aim with the fire.
///
/// ## Where it lives
///
/// Rendered once by `App`, like `TempleAir`, and always; the canvas stays
/// empty until the browser runs. It lights only on the showcase (`html.showcase`
/// or `html.temple`, set by its neighbours), only for a mouse, and not over a
/// text field, where the text cursor is the one that tells something. Under
/// `prefers-reduced-motion`, or without WebGL, it never starts, and the oil
/// lamp of the stylesheet stays the cursor.
///
/// ## The mouse selects no text there
///
/// A torch in the hand, and the text turning blue under it as one drags: the
/// two do not go together (Gloire, 25 December 2026). So on the showcase a
/// selection that a mouse or a trackpad starts — a drag, a double or triple
/// click — is refused. One that a finger or a pen starts is not: on a phone,
/// an iPad, or a Mac with a touch screen, the finger selects as it always has,
/// and only the cursor does not. What decides is the hand at work, not the
/// device, so a trackpad paired to an iPad gets the cursor's rule and the
/// finger on the same iPad keeps its own. Text fields keep their selection,
/// and so does the keyboard (⌘A).
#[component]
pub fn Torch() -> impl IntoView {
    let canvas = NodeRef::<leptos::html::Canvas>::new();

    #[cfg(feature = "hydrate")]
    {
        let installed = std::rc::Rc::new(std::cell::Cell::new(false));
        Effect::new(move |_| {
            if let Some(element) = canvas.get() {
                if !installed.replace(true) {
                    super::torch_gl::install(element);
                    mouse_selection::refuse();
                }
            }
        });
    }

    view! { <canvas node_ref=canvas aria-hidden="true" class="torch"></canvas> }
}

#[cfg(feature = "hydrate")]
mod mouse_selection {
    use std::cell::Cell;

    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;

    thread_local! {
        /// A mouse button is down: what starts to be selected now, the mouse
        /// is selecting.
        static MOUSE_DOWN: Cell<bool> = const { Cell::new(false) };
    }

    pub fn refuse() {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        let options = web_sys::AddEventListenerOptions::new();
        options.set_capture(true);

        let down = Closure::<dyn Fn(web_sys::PointerEvent)>::new(|e: web_sys::PointerEvent| {
            MOUSE_DOWN.with(|m| m.set(e.pointer_type() == "mouse"));
        });
        let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
            "pointerdown",
            down.as_ref().unchecked_ref(),
            &options,
        );
        down.forget();

        let up = Closure::<dyn Fn()>::new(|| MOUSE_DOWN.with(|m| m.set(false)));
        for kind in ["pointerup", "pointercancel", "blur"] {
            let _ = window.add_event_listener_with_callback_and_add_event_listener_options(
                kind,
                up.as_ref().unchecked_ref(),
                &options,
            );
        }
        up.forget();

        let start = Closure::<dyn Fn(web_sys::Event)>::new(|e: web_sys::Event| {
            if !MOUSE_DOWN.with(Cell::get) || !on_the_showcase() {
                return;
            }
            // `selectstart` may come from a text node, which has no `closest`.
            let field = e
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                .and_then(|node| match node.dyn_ref::<web_sys::Element>() {
                    Some(element) => Some(element.clone()),
                    None => node.parent_element(),
                })
                .and_then(|element| {
                    element
                        .closest("input, textarea, select, [contenteditable='true']")
                        .ok()
                        .flatten()
                })
                .is_some();
            if !field {
                e.prevent_default();
            }
        });
        let _ = document.add_event_listener_with_callback_and_add_event_listener_options(
            "selectstart",
            start.as_ref().unchecked_ref(),
            &options,
        );
        start.forget();
    }

    /// Where the torch is the cursor: the showcase, the temple behind it.
    fn on_the_showcase() -> bool {
        web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
            .is_some_and(|root| {
                let classes = root.class_list();
                classes.contains("showcase") || classes.contains("temple")
            })
    }
}
