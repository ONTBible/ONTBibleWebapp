//! The two histories of the updates page: the app's versions, with what Apple
//! has on sale, and the days the public corpus changed.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::domain::release::{Channel, Date, Platform, StoreVersion};

pub struct Highlight {
    pub title: &'static str,
    pub text: &'static str,
    /// en, es, de, he, ja, zh-Hans — `None` until translated: French is shown.
    pub titles: [Option<&'static str>; 6],
    pub texts: [Option<&'static str>; 6],
}

impl Highlight {
    /// Title and text exist in all six languages besides French.
    pub fn translated(&self) -> bool {
        self.titles.iter().chain(&self.texts).all(Option::is_some)
    }
}

/// An entry is shown only when the page can show it in every language: until
/// then it waits, in French too (Gloire, 31 December 2026).
pub fn ready(highlights: &[Highlight]) -> bool {
    highlights.iter().all(Highlight::translated)
}

pub struct Release {
    pub channel: Channel,
    pub version: &'static str,
    pub date: Option<Date>,
    pub platforms: &'static [Platform],
    pub highlights: &'static [Highlight],
}

/// One day of changes to the public corpus.
pub struct CorpusUpdate {
    pub date: Date,
    pub highlights: &'static [Highlight],
}

// `RELEASES`, written by `build.rs` from `app/AppStore/updates.json`.
include!(concat!(env!("OUT_DIR"), "/releases.rs"));
// `CORPUS_UPDATES`, from the vault's `context/mises-a-jour-du-corpus.json`.
include!(concat!(env!("OUT_DIR"), "/corpus_updates.rs"));

/// The public lookup of the app's App Store record. One record covers iPhone,
/// iPad and Mac.
const LOOKUP: &str = "https://itunes.apple.com/lookup?id=6801192372";

/// An answer is kept an hour, a failure one minute.
const KEPT: Duration = Duration::from_secs(3600);
const RETRY_AFTER: Duration = Duration::from_secs(60);

static CACHE: Mutex<Option<(Instant, Option<StoreVersion>)>> = Mutex::new(None);

/// The version on sale, or `None` when Apple does not answer in time.
pub async fn store_version() -> Option<StoreVersion> {
    if let Ok(cache) = CACHE.lock() {
        if let Some((at, answer)) = cache.as_ref() {
            let kept = if answer.is_some() { KEPT } else { RETRY_AFTER };
            if at.elapsed() < kept {
                return answer.clone();
            }
        }
    }

    let answer = ask_apple().await;
    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some((Instant::now(), answer.clone()));
    }
    answer
}

async fn ask_apple() -> Option<StoreVersion> {
    // Short: a reader waits on this page while the question is asked.
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()
        .ok()?;
    // Apple's edge keeps the bare address up to ten hours: an address that
    // changes every hour gets a release the hour it happens.
    let hour = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() / 3600);
    let address = format!("{LOOKUP}&hour={hour}");
    let body = client.get(address).send().await.ok()?.bytes().await.ok()?;
    read_lookup(&body)
}

fn read_lookup(body: &[u8]) -> Option<StoreVersion> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    let record = value.get("results")?.get(0)?;
    Some(StoreVersion {
        version: record.get("version")?.as_str()?.to_string(),
        date: day(record.get("currentVersionReleaseDate")?.as_str()?)?,
    })
}

/// The day of an ISO 8601 instant, `2026-12-10T20:34:53Z`.
fn day(instant: &str) -> Option<Date> {
    let mut parts = instant.get(..10)?.split('-');
    Some((
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_waits_for_its_six_languages() {
        let complete = Highlight {
            title: "Titre",
            text: "Texte",
            titles: [Some("x"); 6],
            texts: [Some("x"); 6],
        };
        let mut texts = [Some("x"); 6];
        texts[3] = None;
        let partial = Highlight { texts, ..complete };
        assert!(ready(&[]) && complete.translated());
        assert!(!partial.translated());
    }

    /// The answer Apple gave on 31 December 2026, cut to the fields read.
    #[test]
    fn apples_answer_is_read() {
        let body = br#"{"resultCount":1,"results":[{"version":"1.0.10",
            "currentVersionReleaseDate":"2026-12-10T20:34:53Z"}]}"#;
        assert_eq!(
            read_lookup(body),
            Some(StoreVersion {
                version: "1.0.10".to_string(),
                date: (2026, 12, 10),
            })
        );
    }

    #[test]
    fn an_empty_or_broken_answer_says_nothing() {
        assert_eq!(read_lookup(br#"{"resultCount":0,"results":[]}"#), None);
        assert_eq!(read_lookup(b"<html>"), None);
    }
}
