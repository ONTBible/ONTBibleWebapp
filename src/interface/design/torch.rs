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
                }
            }
        });
    }

    view! { <canvas node_ref=canvas aria-hidden="true" class="torch"></canvas> }
}
