//! Which device the visitor holds — so the home page can show the app on it.
//!
//! Gloire, 24 December 2026: a visitor on an iPhone sees an iPhone, on
//! Android a Pixel, on a Mac a MacBook, on anything else a PC laptop; an
//! iPad sees an iPad.
//!
//! Decided from the browser's own description of itself, and the number of
//! touch points it reports. That second figure is needed: since iPadOS 13,
//! Safari on an iPad announces itself as a Mac, and only a touch screen tells
//! the two apart.

/// A device the home page can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    IPhone,
    Pixel,
    IPad,
    MacBook,
    Pc,
    /// Not a device a visitor holds: a browser window on the home page, with
    /// a mouse beside it — what the app page shows where no app can be
    /// installed (Gloire, 25 December 2026: « à défaut d'avoir une
    /// application qui est disponible sur Android dans le Play Store et
    /// d'une application pour desktop Windows »). `detect` never returns it.
    Browser,
}

impl Device {
    /// The device a browser runs on, from its user agent and the touch points
    /// it reports. Anything not recognised is a PC: the laptop is the honest
    /// default for a screen we know nothing about.
    pub fn detect(user_agent: &str, touch_points: u32) -> Self {
        let has = |needle: &str| user_agent.contains(needle);
        if has("iPhone") || has("iPod") {
            Device::IPhone
        } else if has("iPad") || (has("Macintosh") && touch_points > 1) {
            Device::IPad
        } else if has("Android") {
            Device::Pixel
        } else if has("Macintosh") || has("Mac OS X") {
            Device::MacBook
        } else {
            Device::Pc
        }
    }

    /// The device a `?device=` parameter names, for looking at each model
    /// without holding it. Read only by development builds.
    pub fn from_query(query: &str) -> Option<Self> {
        query
            .trim_start_matches('?')
            .split('&')
            .find_map(|pair| match pair {
                "device=iphone" => Some(Device::IPhone),
                "device=pixel" | "device=android" => Some(Device::Pixel),
                "device=ipad" => Some(Device::IPad),
                "device=macbook" => Some(Device::MacBook),
                "device=pc" | "device=windows" => Some(Device::Pc),
                "device=browser" => Some(Device::Browser),
                _ => None,
            })
    }

    /// The number the renderer knows the device by.
    pub fn index(self) -> u8 {
        match self {
            Device::IPhone => 0,
            Device::Pixel => 1,
            Device::IPad => 2,
            Device::MacBook => 3,
            Device::Pc => 4,
            Device::Browser => 5,
        }
    }

    /// The picture on its screen, in `public/images/`: the app as it runs on
    /// that device, taken from the app's own captures.
    ///
    /// They age without a word: nothing here turns red when the app's reading
    /// screen moves. They are retaken by hand — `ONTBibleApp/scripts/captures.sh`,
    /// then `scripts/device-screens.py` (last on 24 December 2026).
    pub fn screen(self) -> &'static str {
        match self {
            Device::IPhone => "app-lecture.webp",
            Device::Pixel => "device-pixel.webp",
            Device::IPad => "device-ipad.webp",
            Device::MacBook => "device-mac.webp",
            Device::Pc => "device-pc.webp",
            Device::Browser => "device-browser.webp",
        }
    }

    /// The device to show where the app itself is offered: the visitor's own if
    /// the app runs on it, a browser window otherwise. A page that installs
    /// the app must not picture it on a device that cannot have it — and an
    /// iPhone shown to someone holding an Android phone pictures what they
    /// cannot have. What they can have is the site, in their own browser.
    pub fn that_runs_the_app(self) -> Self {
        match self {
            Device::IPhone | Device::IPad | Device::MacBook | Device::Browser => self,
            Device::Pixel | Device::Pc => Device::Browser,
        }
    }

    /// Whether its picture is wider than tall — a laptop, a browser window —
    /// and so stands above the text rather than beside it.
    pub fn is_wide(self) -> bool {
        matches!(self, Device::MacBook | Device::Pc | Device::Browser)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.2 Mobile/15E148 Safari/604.1";
    const IPADOS: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.2 Safari/605.1.15";
    const PIXEL: &str = "Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";
    const WINDOWS: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    const LINUX: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0";

    #[test]
    fn each_visitor_sees_their_own_device() {
        assert_eq!(Device::detect(IPHONE, 5), Device::IPhone);
        assert_eq!(Device::detect(PIXEL, 5), Device::Pixel);
        assert_eq!(Device::detect(WINDOWS, 0), Device::Pc);
        assert_eq!(Device::detect(LINUX, 0), Device::Pc);
    }

    #[test]
    fn an_ipad_that_says_mac_is_told_by_its_touch_screen() {
        // The same string: only the touch points differ.
        assert_eq!(Device::detect(IPADOS, 5), Device::IPad);
        assert_eq!(Device::detect(IPADOS, 0), Device::MacBook);
        assert_eq!(
            Device::detect("Mozilla/5.0 (iPad; CPU OS 12_0 like Mac OS X)", 5),
            Device::IPad
        );
    }

    #[test]
    fn the_app_is_only_pictured_where_it_runs() {
        assert_eq!(Device::IPad.that_runs_the_app(), Device::IPad);
        assert_eq!(Device::MacBook.that_runs_the_app(), Device::MacBook);
        assert_eq!(Device::Pixel.that_runs_the_app(), Device::Browser);
        assert_eq!(Device::Pc.that_runs_the_app(), Device::Browser);
        assert_eq!(Device::Browser.that_runs_the_app(), Device::Browser);
    }

    #[test]
    fn a_query_names_a_device_and_nothing_else_does() {
        assert_eq!(Device::from_query("?device=pixel"), Some(Device::Pixel));
        assert_eq!(Device::from_query("v=1&device=pc"), Some(Device::Pc));
        assert_eq!(Device::from_query("?device=android"), Some(Device::Pixel));
        assert_eq!(Device::from_query("?device=windows"), Some(Device::Pc));
        assert_eq!(Device::from_query("?device=nokia"), None);
        assert_eq!(Device::from_query(""), None);
    }

    #[test]
    fn every_screen_is_an_image_of_the_site() {
        for device in [
            Device::IPhone,
            Device::Pixel,
            Device::IPad,
            Device::MacBook,
            Device::Pc,
            Device::Browser,
        ] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("public/images")
                .join(device.screen());
            assert!(path.exists(), "{} is not in public/images", device.screen());
        }
    }
}
