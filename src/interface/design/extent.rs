//! Where an element is on the screen.

/// Its top edge, measured from the top of the window, and its height.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Extent {
    pub top: f64,
    pub height: f64,
}

impl Extent {
    pub fn bottom(self) -> f64 {
        self.top + self.height
    }
}

/// Nothing is anywhere on the server: it has no screen.
#[cfg_attr(not(feature = "hydrate"), allow(unused_variables))]
pub fn extent(element: &leptos::web_sys::Element) -> Extent {
    #[cfg(feature = "hydrate")]
    {
        let bounds = element.get_bounding_client_rect();
        Extent {
            top: bounds.top(),
            height: bounds.height(),
        }
    }
    #[cfg(not(feature = "hydrate"))]
    Extent::default()
}
