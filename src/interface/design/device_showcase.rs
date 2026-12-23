use leptos::prelude::*;

use crate::interface::design::AppScreen;

/// The app in its frame beside what is said of it — « Sur chaque écran ».
///
/// The capture on the left from `md`, above the text on a phone: there the
/// picture comes first, since it is what the text describes.
#[component]
pub fn DeviceShowcase(children: Children) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-10 md:flex-row md:items-center md:gap-14">
            <AppScreen />
            <div class="flex-1">{children()}</div>
        </div>
    }
}
