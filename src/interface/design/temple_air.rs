use leptos::prelude::*;

/// The air of the temple: light falling in shafts from a high window, and
/// dust that only shows where a shaft crosses it.
///
/// The door of the homepage opens on a room lit that way; this carries the
/// same light through every page of the showcase — Gloire's request of
/// 24 December 2026, « tout l'accueil », then « toute la vitrine ».
///
/// ## One canvas for the whole site, decided by the path
///
/// It is rendered once, by `App`, and always: a component that only exists on
/// some routes would be one more branch for hydration to agree on, and this
/// file's neighbours have paid that twice. The canvas itself is empty until
/// the browser runs; the **path** decides whether it lights up, and the
/// webapp never does — an app has its own surfaces, and light drifting over a
/// verse being read is noise.
///
/// ## Over the page, never under it
///
/// The sections paint their own backgrounds, so a layer underneath would be
/// hidden. It sits above, transparent to the pointer, and only **adds**
/// light. It adds less over the text column than in the margins: the reader
/// of this site reads with keratoconus, and contrast is not traded for mood.
///
/// Under `prefers-reduced-motion` it does not exist, in the stylesheet and in
/// the renderer alike.
#[component]
pub fn TempleAir() -> impl IntoView {
    let canvas = NodeRef::<leptos::html::Canvas>::new();

    #[cfg(feature = "hydrate")]
    {
        use std::cell::Cell;
        use std::rc::Rc;

        let active = Rc::new(Cell::new(false));
        let air: Rc<std::cell::RefCell<Option<Rc<super::temple_air_gl::Air>>>> = Rc::default();
        let location = leptos_router::hooks::use_location();

        let (on_mount, on_path) = (Rc::clone(&air), Rc::clone(&air));
        let mount_active = Rc::clone(&active);
        Effect::new(move |_| {
            if let Some(element) = canvas.get() {
                if on_mount.borrow().is_none() {
                    *on_mount.borrow_mut() =
                        super::temple_air_gl::install(element, Rc::clone(&mount_active));
                }
            }
        });
        Effect::new(move |_| {
            let path = location.pathname.get();
            active.set(lights_up(&path));
            // The cursor-lamp of the showcase (`html.showcase` in the
            // stylesheet): on the showcase's pages, never in the webapp.
            if let Some(root) = document().document_element() {
                let _ = root
                    .class_list()
                    .toggle_with_force("showcase", lights_up(&path));
            }
            if let Some(air) = on_path.borrow().as_ref() {
                air.wake();
            }
        });
    }

    view! { <canvas node_ref=canvas aria-hidden="true" class="temple-air"></canvas> }
}

/// The showcase lights up; the webapp and the dashboard do not.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
fn lights_up(path: &str) -> bool {
    !crate::domain::reading::is_reader(path) && !path.starts_with("/admin")
}

#[cfg(test)]
mod tests {
    use super::lights_up;

    #[test]
    fn the_showcase_lights_up_and_the_webapp_stays_dark() {
        for path in [
            "/fr",
            "/fr/why",
            "/fr/app",
            "/fr/what-ont-is-not",
            "/fr/privacy",
        ] {
            assert!(lights_up(path), "{path} should carry the air of the temple");
        }
        for path in ["/fr/bible", "/fr/bible/bereshit/bereshit-1", "/admin"] {
            assert!(!lights_up(path), "{path} should stay dark");
        }
    }
}
