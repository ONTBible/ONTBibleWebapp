use leptos::prelude::*;

/// The temple behind the showcase: one canvas for every page, so the scene
/// outlives the page and a change of page is a walk to another room
/// (Gloire, 24 December 2026: « un changement de pièce »). The rooms are in
/// `temple_path.rs`, the renderer in `door_gl.rs`.
///
/// Mounted once, by `App`, outside the routes: the router replaces the page
/// under it and tells it the new path. Hidden until the scene runs — where
/// WebGL2, scroll-driven animations and a wish for motion are all there — so
/// every page reads exactly as it did anywhere else. Google reads the same
/// HTML either way: the scene is drawn after, behind, and says nothing.
#[component]
pub fn Temple() -> impl IntoView {
    let canvas = NodeRef::<leptos::html::Canvas>::new();

    #[cfg(feature = "hydrate")]
    {
        use std::cell::RefCell;
        use std::rc::Rc;

        let renderer: Rc<RefCell<Option<Rc<super::door_gl::Renderer>>>> = Rc::default();
        let tried = Rc::new(std::cell::Cell::new(false));
        let location = leptos_router::hooks::use_location();
        Effect::new(move |_| {
            let path = location.pathname.get();
            let Some(element) = canvas.get() else {
                return;
            };
            let showcase = !crate::domain::reading::is_reader(&path) && !path.starts_with("/admin");
            // Not on the webapp's own host, nor before a page of the showcase
            // has been shown: the GL context is only made where it is drawn.
            if renderer.borrow().is_none() && showcase && !tried.replace(true) {
                *renderer.borrow_mut() = super::door_gl::install(element);
            }
            if let Some(r) = renderer.borrow().as_ref() {
                // « Entrer » leads past the homepage's door, from any page.
                let inside =
                    location.hash.get_untracked().trim_start_matches('#') == super::door::INSIDE;
                r.navigate(&path, inside);
            }
        });
    }

    view! { <canvas node_ref=canvas aria-hidden="true" class="temple-gl"></canvas> }
}
