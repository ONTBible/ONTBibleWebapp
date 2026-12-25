//! A link to the other host leaves for it.
//!
//! The router draws every page of the site from either host: left alone, a
//! click on « Lire » from the showcase would draw the webapp on
//! `ontbible.com`, and the footer's home link would draw the showcase on
//! `app.ontbible.com` — right content, wrong address, and a reload away from a
//! redirect. Since 23 December 2026 each page belongs on one host
//! (`domain::hosts`); this listener sends the click there with a full load.
//!
//! **On the window, in the capture phase**: before the router's listener on
//! the document, and before a sheet's on its dialog — both would take the
//! click otherwise. On an unknown host (`127.0.0.1`) it stands aside, so what
//! it does shows locally only on `ontbible.localhost:3000` (`Host::from_name`).

#[cfg(feature = "hydrate")]
pub fn install() {
    use crate::domain::hosts::{host_for, Host};
    use leptos::wasm_bindgen::{closure::Closure, JsCast};

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(current) = window
        .location()
        .hostname()
        .ok()
        .and_then(|name| Host::from_name(&name))
    else {
        return;
    };
    let on_click =
        Closure::<dyn Fn(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
            if event.button() != 0
                || event.meta_key()
                || event.ctrl_key()
                || event.shift_key()
                || event.alt_key()
            {
                return;
            }
            let Some(link) = event
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|e| e.closest("a[href]").ok().flatten())
            else {
                return;
            };
            if link.has_attribute("download")
                || link.get_attribute("target").is_some_and(|t| t != "_self")
            {
                return;
            }
            let Some(href) = link.get_attribute("href") else {
                return;
            };
            if !href.starts_with('/') || href.starts_with("//") {
                return;
            }
            let Some(wanted) = host_for(&href) else {
                return;
            };
            if wanted == current {
                return;
            }
            event.prevent_default();
            event.stop_immediate_propagation();
            // Nor does the menu see it: it stayed open over the whole walk to
            // the ark, and an iPhone showed a list frozen for half a minute
            // (Gloire, 25 December 2026).
            crate::interface::design::close_menu();
            let address = format!("{}{href}", wanted.origin());
            // The temple's own listener comes after this one and never sees
            // the click: from the showcase, « Lire » opened the webapp at once,
            // without the walk to the ark (24 December 2026).
            if wanted == Host::App && crate::interface::design::door_gl::walk_out(address.clone()) {
                return;
            }
            if let Some(window) = web_sys::window() {
                let _ = window.location().assign(&address);
            }
        });
    let _ = window.add_event_listener_with_callback_and_bool(
        "click",
        on_click.as_ref().unchecked_ref(),
        true,
    );
    // Installed once for the life of the page: nothing to remove.
    on_click.forget();
}
