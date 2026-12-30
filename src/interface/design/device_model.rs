use leptos::prelude::*;

use super::image;
use crate::domain::device::Device;
use crate::interface::lang::t;

/// The device the visitor holds, in 3D, with the app on its screen.
///
/// The server already knows the device from the request's user agent, so the
/// page arrives with the right box — a phone's portrait, a laptop's
/// landscape — and the screen's capture laid flat inside it. Once WebGL has
/// drawn its first frame with the screen, the flat picture fades and the
/// model takes its place. Without WebGL, the flat picture simply stays.
///
/// The browser then refines the guess with what the server cannot see: the
/// touch points. An iPad's Safari announces itself as a Mac.
#[component]
pub fn DeviceModel(
    device: RwSignal<Device>,
    /// Show only devices the app runs on (`Device::that_runs_the_app`).
    #[prop(optional)]
    app_only: bool,
) -> impl IntoView {
    let canvas = NodeRef::<leptos::html::Canvas>::new();
    let live = RwSignal::new(false);

    #[cfg(feature = "hydrate")]
    {
        let renderer = StoredValue::new_local(None);
        Effect::new(move |_| {
            if let Some(canvas) = canvas.get() {
                let mut refined = in_this_browser();
                if app_only {
                    refined = refined.that_runs_the_app();
                }
                device.set(refined);
                renderer.set_value(super::device_gl::install(canvas, refined, live));
            }
        });
        // The canvas leaves the page with its component: so does its renderer.
        on_cleanup(move || {
            renderer.try_update_value(Option::take);
        });
    }

    #[cfg(not(feature = "hydrate"))]
    let _ = app_only;

    view! {
        <div class=move || {
            let kind = match device.get() {
                Device::IPhone | Device::Pixel => "phone",
                Device::IPad => "tablet",
                Device::MacBook | Device::Pc => "laptop",
                Device::Browser => "browser",
            };
            format!("device-model device-model--{kind}{}", if live.get() { " device-model--live" } else { "" })
        }>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute inset-[12%] -z-10 rounded-full bg-aubergine/45 blur-3xl"
            ></span>
            <img
                class="device-model-flat"
                src=move || image(device.get().screen())
                alt=""
                aria-hidden="true"
                loading="lazy"
            />
            <canvas node_ref=canvas class="device-model-canvas" role="img" aria-label=move || label(device.get())></canvas>
        </div>
    }
}

fn label(device: Device) -> &'static str {
    match device {
        Device::IPhone => t("L'application La Bible ONT sur un iPhone, ouverte sur Genèse 3."),
        Device::Pixel => {
            t("L'application La Bible ONT sur un téléphone Android, ouverte sur Genèse 1.")
        }
        Device::IPad => t("L'application La Bible ONT sur un iPad, ouverte sur Genèse 3."),
        Device::MacBook => t("L'application La Bible ONT sur un MacBook, ouverte sur Genèse 3."),
        Device::Pc => t("La webapp La Bible ONT dans un navigateur, sur un ordinateur portable."),
        Device::Browser => {
            t("Le site La Bible ONT dans une fenêtre de navigateur, une souris à côté.")
        }
    }
}

/// The device as the page is first rendered — identical on both sides, so
/// hydration finds what the server wrote: the user agent alone, with no touch
/// points, which the server cannot know.
pub fn first_guess() -> Device {
    named_in_address().unwrap_or_else(|| Device::detect(&user_agent(), 0))
}

/// `?device=pixel` and its siblings, in a development build only: a bench
/// for looking at each model. A production build never reads it, so no
/// shared link can show a visitor someone else's device.
#[cfg(all(debug_assertions, feature = "ssr"))]
fn named_in_address() -> Option<Device> {
    use_context::<axum::http::request::Parts>()
        .and_then(|p| Device::from_query(p.uri.query().unwrap_or("")))
}

#[cfg(all(debug_assertions, not(feature = "ssr")))]
fn named_in_address() -> Option<Device> {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .and_then(|q| Device::from_query(&q))
}

#[cfg(not(debug_assertions))]
fn named_in_address() -> Option<Device> {
    None
}

#[cfg(feature = "ssr")]
fn user_agent() -> String {
    use_context::<axum::http::request::Parts>()
        .and_then(|parts| {
            parts
                .headers
                .get(axum::http::header::USER_AGENT)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

#[cfg(not(feature = "ssr"))]
fn user_agent() -> String {
    web_sys::window()
        .and_then(|w| w.navigator().user_agent().ok())
        .unwrap_or_default()
}

#[cfg(feature = "hydrate")]
fn in_this_browser() -> Device {
    let touch = web_sys::window()
        .map(|w| w.navigator().max_touch_points())
        .unwrap_or(0);
    named_in_address().unwrap_or_else(|| Device::detect(&user_agent(), touch.max(0) as u32))
}
