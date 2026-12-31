//! The versions of the app, and whether each one is really on sale.
//!
//! The list is written by the app (`app/AppStore/updates.json`). One rule
//! matters above the others (issue #524): **a version still in testing must
//! never pass for a released one.** An App Store entry may be written before
//! the release, without a date: the store then says when it is out.

use serde::{Deserialize, Serialize};

/// Who received a version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Channel {
    AppStore,
    Beta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Platform {
    Ios,
    Macos,
}

/// Year, month, day.
pub type Date = (u16, u8, u8);

/// What Apple says is on sale today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreVersion {
    pub version: String,
    pub date: Date,
}

/// The part of an entry that decides whether it is published.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delivery<'a> {
    pub channel: Channel,
    pub version: &'a str,
    pub date: Option<Date>,
    pub platforms: &'a [Platform],
}

/// An entry as the page may show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// On the App Store. The date is unknown for a version the store has
    /// since replaced and the file never dated.
    Released(Option<Date>),
    /// Sent to beta testers, and on the App Store since.
    TestedThenReleased(Date),
    /// Sent to beta testers, on the App Store since for iPhone and iPad, with
    /// the Mac still to come.
    TestedThenReleasedExceptMac(Date),
    /// With the testers only.
    InTesting(Date),
    /// Written in advance: the page does not show it.
    NotYetOnSale,
}

/// `1.0.10` comes after `1.0.9`: numbers compare as numbers.
pub fn version_key(version: &str) -> Vec<u32> {
    let mut key: Vec<u32> = version
        .split('.')
        .map(|part| part.parse().unwrap_or(0))
        .collect();
    while key.last() == Some(&0) {
        key.pop();
    }
    key
}

fn store_has_reached(store: Option<&StoreVersion>, version: &str) -> bool {
    store.is_some_and(|s| version_key(&s.version) >= version_key(version))
}

/// Apple's public record says nothing of the Mac: the app's file does, by
/// leaving `macos` out of the version's App Store entry until it is out there.
fn mac_still_to_come(entry: Delivery<'_>, all: &[Delivery<'_>]) -> bool {
    entry.platforms.contains(&Platform::Macos)
        && all.iter().any(|other| {
            other.channel == Channel::AppStore
                && version_key(other.version) == version_key(entry.version)
                && !other.platforms.contains(&Platform::Macos)
        })
}

/// Where an entry stands. `store` is `None` when Apple did not answer: nothing
/// undated is then announced as released.
pub fn standing(
    entry: Delivery<'_>,
    all: &[Delivery<'_>],
    store: Option<&StoreVersion>,
) -> Standing {
    match entry.channel {
        Channel::AppStore => match entry.date {
            Some(date) => Standing::Released(Some(date)),
            None if store_has_reached(store, entry.version) => Standing::Released(
                store
                    .filter(|s| version_key(&s.version) == version_key(entry.version))
                    .map(|s| s.date),
            ),
            None => Standing::NotYetOnSale,
        },
        Channel::Beta => {
            // A beta entry always carries a date: `build.rs` refuses it otherwise.
            let sent = entry.date.unwrap_or_default();
            let released = store_has_reached(store, entry.version)
                || all.iter().any(|other| {
                    other.channel == Channel::AppStore
                        && other.date.is_some()
                        && version_key(other.version) == version_key(entry.version)
                });
            if !released {
                Standing::InTesting(sent)
            } else if mac_still_to_come(entry, all) {
                Standing::TestedThenReleasedExceptMac(sent)
            } else {
                Standing::TestedThenReleased(sent)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn delivery(channel: Channel, version: &str, date: Option<Date>) -> Delivery<'_> {
        Delivery {
            channel,
            version,
            date,
            platforms: &[Platform::Ios, Platform::Macos],
        }
    }

    fn on_sale(version: &str) -> StoreVersion {
        StoreVersion {
            version: version.to_string(),
            date: (2027, 1, 4),
        }
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(version_key("1.0.10") > version_key("1.0.9"));
        assert!(version_key("1.1.0") > version_key("1.0.10"));
        assert_eq!(version_key("1.1"), version_key("1.1.0"));
    }

    #[test]
    fn an_undated_store_entry_waits_for_apple() {
        let entry = delivery(Channel::AppStore, "1.1.0", None);
        let before = on_sale("1.0.10");
        assert_eq!(
            standing(entry, &[entry], Some(&before)),
            Standing::NotYetOnSale
        );
        assert_eq!(standing(entry, &[entry], None), Standing::NotYetOnSale);
    }

    #[test]
    fn apple_dates_the_version_it_puts_on_sale() {
        let entry = delivery(Channel::AppStore, "1.1.0", None);
        assert_eq!(
            standing(entry, &[entry], Some(&on_sale("1.1.0"))),
            Standing::Released(Some((2027, 1, 4)))
        );
        // A later version carries its own date, not this one's.
        assert_eq!(
            standing(entry, &[entry], Some(&on_sale("1.2.0"))),
            Standing::Released(None)
        );
    }

    #[test]
    fn a_version_in_testing_is_never_announced_as_released() {
        let beta = delivery(Channel::Beta, "1.1.0", Some((2026, 12, 30)));
        let store = delivery(Channel::AppStore, "1.1.0", None);
        for apple in [None, Some(on_sale("1.0.10"))] {
            assert_eq!(
                standing(beta, &[beta, store], apple.as_ref()),
                Standing::InTesting((2026, 12, 30))
            );
        }
    }

    #[test]
    fn a_released_version_is_no_longer_in_testing() {
        let beta = delivery(Channel::Beta, "1.0.10", Some((2026, 12, 1)));
        let dated = delivery(Channel::AppStore, "1.0.10", Some((2026, 12, 10)));
        assert_eq!(
            standing(beta, &[beta, dated], None),
            Standing::TestedThenReleased((2026, 12, 1))
        );
        assert_eq!(
            standing(beta, &[beta], Some(&on_sale("1.1.0"))),
            Standing::TestedThenReleased((2026, 12, 1))
        );
    }

    #[test]
    fn a_beta_for_the_mac_waits_for_the_mac() {
        let beta = delivery(Channel::Beta, "1.1.0", Some((2026, 12, 31)));
        let store = Delivery {
            platforms: &[Platform::Ios],
            ..delivery(Channel::AppStore, "1.1.0", None)
        };
        assert_eq!(
            standing(beta, &[beta, store], Some(&on_sale("1.1.0"))),
            Standing::TestedThenReleasedExceptMac((2026, 12, 31))
        );
    }
}
