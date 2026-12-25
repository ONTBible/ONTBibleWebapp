//! The shelves: where the text waits until someone reads it.
//!
//! `build.rs` cuts the corpus into pieces — a unit, a lexicon entry, the search
//! index — and gives each one the digest of its content as a name. The program
//! carries the names; the text is fetched here, when a page asks for it.
//!
//! ## Two shelves
//!
//! S3 in production, a folder everywhere else — the local server, the tests,
//! the CI. `ONT_SHELVES` decides: set, it is the address of the S3 folder.
//!
//! ## What a name that is a digest buys
//!
//! A piece never changes, so what has been read once is kept for as long as the
//! process lives, without ever asking again whether it is still true.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::{OnceCell, Semaphore};

use crate::application::ports::TextUnavailable;

/// A place where the pieces of the text are kept.
#[async_trait::async_trait]
pub trait Shelves: Send + Sync {
    async fn fetch(&self, piece: &str) -> Result<Vec<u8>, TextUnavailable>;
}

/// The shelves of this environment.
pub fn open() -> Result<Arc<dyn Shelves>, String> {
    match std::env::var("ONT_SHELVES") {
        Ok(address) => Ok(Arc::new(S3Shelves::at(&address)?)),
        Err(_) => Ok(Arc::new(FolderShelves::of_this_build())),
    }
}

// ───────────────────────────── the reader ─────────────────────────────────────

/// How many pieces a process keeps before it starts over.
///
/// A unit takes about 100 KB once read, so a thousand of them stay far under
/// the gigabyte of the Lambda. The corpus of today never reaches it; the one of
/// seventy books will.
const KEPT: usize = 1024;

type Slot<T> = Arc<OnceCell<Arc<T>>>;

/// Reads pieces of one kind, and remembers them.
pub struct Reader<T> {
    shelves: Arc<dyn Shelves>,
    slots: Mutex<HashMap<String, Slot<T>>>,
}

impl<T> Reader<T> {
    pub fn new(shelves: Arc<dyn Shelves>) -> Self {
        Self {
            shelves,
            slots: Mutex::new(HashMap::new()),
        }
    }

    /// The piece, read once however many visitors ask for it together.
    ///
    /// A failure is not remembered: the next visitor tries again.
    pub async fn read(
        &self,
        piece: &str,
        parse: impl FnOnce(&[u8]) -> Result<T, serde_json::Error>,
    ) -> Result<Arc<T>, TextUnavailable> {
        self.slot(piece)
            .get_or_try_init(|| async {
                let bytes = self.shelves.fetch(piece).await?;
                parse(&bytes)
                    .map(Arc::new)
                    .map_err(|error| TextUnavailable(format!("{piece} : {error}")))
            })
            .await
            .cloned()
    }

    fn slot(&self, piece: &str) -> Slot<T> {
        let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        if slots.len() >= KEPT && !slots.contains_key(piece) {
            slots.clear();
        }
        slots.entry(piece.to_owned()).or_default().clone()
    }
}

// ───────────────────────────── the folder ─────────────────────────────────────

struct FolderShelves(PathBuf);

impl FolderShelves {
    fn of_this_build() -> Self {
        Self(PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/target/shelves"
        )))
    }
}

#[async_trait::async_trait]
impl Shelves for FolderShelves {
    async fn fetch(&self, piece: &str) -> Result<Vec<u8>, TextUnavailable> {
        let path = self.0.join(format!("{piece}.json"));
        tokio::fs::read(&path)
            .await
            .map_err(|error| TextUnavailable(format!("{} : {error}", path.display())))
    }
}

// ───────────────────────────── S3 ─────────────────────────────────────────────

/// One attempt, connection included. Two of them fit well within the ten
/// seconds the Lambda has to answer.
const PATIENCE: Duration = Duration::from_secs(3);

/// The reads in flight at once. « Mes versets » may ask for a hundred units.
const HANDS: usize = 16;

struct S3Shelves {
    client: reqwest::Client,
    host: String,
    /// `/shelves` — the folder in the bucket, with no final slash.
    folder: String,
    signer: Signer,
    hands: Semaphore,
}

/// What a failed attempt says about the next one.
enum Miss {
    /// The network, or S3 out of breath: asking again may answer.
    Passing(String),
    /// Refused or absent: asking again gives the same answer.
    Settled(String),
}

impl S3Shelves {
    /// `address` is `https://<bucket>.s3.<region>.amazonaws.com/<folder>`.
    ///
    /// The credentials are those of the Lambda's role, which AWS places in the
    /// environment. They last as long as the process does.
    fn at(address: &str) -> Result<Self, String> {
        let (host, folder) = address
            .strip_prefix("https://")
            .and_then(|rest| rest.split_once('/'))
            .ok_or_else(|| format!("ONT_SHELVES n'est pas une adresse S3 : {address}"))?;
        let variable = |name: &str| {
            std::env::var(name).map_err(|_| format!("{name} manque à l'environnement"))
        };
        Ok(Self {
            client: reqwest::Client::builder()
                .timeout(PATIENCE)
                .build()
                .map_err(|error| error.to_string())?,
            host: host.to_owned(),
            folder: format!("/{}", folder.trim_end_matches('/')),
            signer: Signer {
                region: variable("AWS_REGION")?,
                key: variable("AWS_ACCESS_KEY_ID")?,
                secret: variable("AWS_SECRET_ACCESS_KEY")?,
                token: std::env::var("AWS_SESSION_TOKEN").ok(),
            },
            hands: Semaphore::new(HANDS),
        })
    }

    async fn attempt(&self, path: &str) -> Result<Vec<u8>, Miss> {
        let now = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
        let mut request = self.client.get(format!("https://{}{path}", self.host));
        for (name, value) in self.signer.headers(&self.host, path, &[], &now) {
            request = request.header(name, value);
        }
        let passing = |error: reqwest::Error| Miss::Passing(error.to_string());
        let response = request.send().await.map_err(passing)?;
        let status = response.status();
        if status.is_success() {
            return Ok(response.bytes().await.map_err(passing)?.to_vec());
        }
        let said = format!("S3 répond {status}");
        Err(
            if status.is_server_error() || status == reqwest::StatusCode::TOO_MANY_REQUESTS {
                Miss::Passing(said)
            } else {
                Miss::Settled(said)
            },
        )
    }
}

#[async_trait::async_trait]
impl Shelves for S3Shelves {
    /// Two attempts, and the second has an ordinary reason: AWS freezes the
    /// Lambda between two visits, and S3 closes the idle connection meanwhile.
    /// The first read after the thaw may leave on a dead connection.
    async fn fetch(&self, piece: &str) -> Result<Vec<u8>, TextUnavailable> {
        let _hand = self
            .hands
            .acquire()
            .await
            .map_err(|error| TextUnavailable(error.to_string()))?;
        let path = format!("{}/{piece}.json", self.folder);
        let first = match self.attempt(&path).await {
            Ok(bytes) => return Ok(bytes),
            Err(Miss::Settled(why)) => return Err(TextUnavailable(format!("{piece} : {why}"))),
            Err(Miss::Passing(why)) => why,
        };
        tokio::time::sleep(Duration::from_millis(100)).await;
        self.attempt(&path).await.map_err(|miss| {
            let (Miss::Settled(second) | Miss::Passing(second)) = miss;
            TextUnavailable(format!("{piece} : {first}, puis {second}"))
        })
    }
}

/// Signature Version 4, for a `GET` on S3.
///
/// Written here rather than taken from the AWS SDK: one signed read needs none
/// of its forty crates, and the rule has not moved since 2012. What makes that
/// reasonable is the test below, which is Amazon's own example.
struct Signer {
    region: String,
    key: String,
    secret: String,
    token: Option<String>,
}

/// The digest of an empty body — a `GET` has none, and S3 wants it said.
const NOTHING: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

impl Signer {
    /// The headers to send with `GET path`, `extra` ones included and signed.
    fn headers(
        &self,
        host: &str,
        path: &str,
        extra: &[(&'static str, &str)],
        now: &str,
    ) -> Vec<(&'static str, String)> {
        let mut signed: Vec<(&'static str, String)> = vec![
            ("host", host.to_owned()),
            ("x-amz-content-sha256", NOTHING.to_owned()),
            ("x-amz-date", now.to_owned()),
        ];
        signed.extend(
            extra
                .iter()
                .map(|(name, value)| (*name, (*value).to_owned())),
        );
        if let Some(token) = &self.token {
            signed.push(("x-amz-security-token", token.clone()));
        }
        // The rule wants the names in order, both in the list and in the text.
        signed.sort();

        let names: Vec<&str> = signed.iter().map(|(name, _)| *name).collect();
        let names = names.join(";");
        let lines: String = signed
            .iter()
            .map(|(name, value)| format!("{name}:{value}\n"))
            .collect();
        let request = format!("GET\n{path}\n\n{lines}\n{names}\n{NOTHING}");

        let day = &now[..8];
        let scope = format!("{day}/{}/s3/aws4_request", self.region);
        let statement = format!("AWS4-HMAC-SHA256\n{now}\n{scope}\n{}", digest(&request));
        let key = [day, &self.region, "s3", "aws4_request"]
            .iter()
            .fold(format!("AWS4{}", self.secret).into_bytes(), |key, step| {
                seal(&key, step)
            });
        let signature = hex(&seal(&key, &statement));

        signed.push((
            "authorization",
            format!(
                "AWS4-HMAC-SHA256 Credential={}/{scope},SignedHeaders={names},Signature={signature}",
                self.key
            ),
        ));
        signed
    }
}

fn seal(key: &[u8], message: &str) -> Vec<u8> {
    use hmac::{Hmac, Mac};
    let mut seal =
        Hmac::<sha2::Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    seal.update(message.as_bytes());
    seal.finalize().into_bytes().to_vec()
}

fn digest(text: &str) -> String {
    use sha2::Digest;
    hex(&sha2::Sha256::digest(text.as_bytes()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

// ───────────────────────────── for the tests ──────────────────────────────────

/// Waits for an answer, in a test that is not itself asynchronous.
#[cfg(test)]
pub fn wait<F: std::future::Future>(answer: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime")
        .block_on(answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Amazon's example, « GET Object », in the documentation of S3's signature:
    /// the only case whose answer is known without asking S3.
    #[test]
    fn the_signature_is_the_one_amazon_publishes() {
        let signer = Signer {
            region: "us-east-1".into(),
            key: "AKIAIOSFODNN7EXAMPLE".into(),
            secret: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into(),
            token: None,
        };
        let headers = signer.headers(
            "examplebucket.s3.amazonaws.com",
            "/test.txt",
            &[("range", "bytes=0-9")],
            "20130524T000000Z",
        );
        let (_, authorization) = headers.last().expect("a signature");
        assert_eq!(
            authorization,
            "AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request,\
             SignedHeaders=host;range;x-amz-content-sha256;x-amz-date,\
             Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
        );
    }

    /// The real S3, read with the credentials of the environment. By hand:
    ///
    /// ```text
    /// eval "$(aws --profile ont configure export-credentials --format env)"
    /// AWS_REGION=eu-west-3 ONT_SHELVES=https://<bucket>.s3.eu-west-3.amazonaws.com/corpus \
    ///   cargo test --features ssr -- --ignored s3_answers --nocapture
    /// ```
    ///
    /// `/corpus/manifeste.json` is there whatever the version of the site.
    #[test]
    #[ignore = "reads the real S3"]
    fn s3_answers_a_signed_read_and_refuses_the_rest() {
        let shelves = open().expect("ONT_SHELVES et des droits");
        wait(async {
            for _ in 0..3 {
                let start = std::time::Instant::now();
                let bytes = shelves.fetch("manifeste").await.expect("le manifeste");
                println!("  {} octets en {:?}", bytes.len(), start.elapsed());
                assert!(bytes.starts_with(b"{"));
            }
            let refusal = shelves.fetch("absent").await.expect_err("rien là");
            println!("  {refusal}");
        });
    }

    /// Fails the first `failures` times, then answers.
    struct Shaky {
        failures: usize,
        asked: AtomicUsize,
    }

    #[async_trait::async_trait]
    impl Shelves for Shaky {
        async fn fetch(&self, _: &str) -> Result<Vec<u8>, TextUnavailable> {
            let rank = self.asked.fetch_add(1, Ordering::SeqCst);
            tokio::task::yield_now().await;
            if rank < self.failures {
                return Err(TextUnavailable("coupure".into()));
            }
            Ok(b"7".to_vec())
        }
    }

    fn reader(failures: usize) -> (Arc<Shaky>, Reader<u32>) {
        let shelves = Arc::new(Shaky {
            failures,
            asked: AtomicUsize::new(0),
        });
        (shelves.clone(), Reader::new(shelves))
    }

    #[test]
    fn a_piece_is_fetched_once_for_everyone() {
        let (shelves, reader) = reader(0);
        let read = || reader.read("a", |bytes| serde_json::from_slice(bytes));
        wait(async {
            let (one, two) = tokio::join!(read(), read());
            assert_eq!((*one.expect("lu"), *two.expect("lu")), (7, 7));
            assert_eq!(*read().await.expect("lu"), 7);
        });
        assert_eq!(shelves.asked.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_failure_is_not_remembered() {
        let (_, reader) = reader(1);
        let read = || reader.read("a", |bytes| serde_json::from_slice(bytes));
        assert!(wait(read()).is_err());
        assert_eq!(*wait(read()).expect("le second essai lit"), 7);
    }
}
