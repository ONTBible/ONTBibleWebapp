use leptos::prelude::*;

use crate::interface::design::device_model::first_guess;
use crate::interface::design::DeviceModel;

/// The app on the visitor's own device, beside what is said of it — « Sur
/// chaque écran ».
///
/// A phone or a tablet stands on the left from `md`, above the text on a
/// phone: there the picture comes first, since it is what the text
/// describes. A laptop is wider than the column beside it could hold, so it
/// stands above the text at every width.
#[component]
pub fn DeviceShowcase(children: Children) -> impl IntoView {
    let device = RwSignal::new(first_guess());
    view! {
        <div class=move || {
            if device.get().is_laptop() {
                "flex flex-col items-center gap-10"
            } else {
                "flex flex-col items-center gap-10 md:flex-row md:items-center md:gap-14"
            }
        }>
            <DeviceModel device />
            <div class="flex-1">{children()}</div>
        </div>
    }
}
