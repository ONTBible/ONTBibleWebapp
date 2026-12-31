//! Ce que le site sait à la compilation.
//!
//! Deux choses y sont figées, et pour la même raison : elles ne changent qu'au
//! déploiement, et les lire à l'exécution coûterait un accès au disque à
//! chaque requête pour un résultat identique.
//!
//! ## L'année, pour la mention de droit d'auteur
//!
//! Le pied de page est rendu par le serveur **et** par le navigateur : il ne
//! peut donc pas lire l'horloge, qui n'existe que d'un côté. Et une année
//! écrite en dur se périme sans que personne ne s'en aperçoive.
//!
//! ## L'état du corpus
//!
//! Les chiffres viennent du `manifest.json` que produit le pipeline de
//! `ONTBibleApp` — **jamais recopiés**. Un site qui annonce « trois livres »
//! alors que le vault en a cinq ment sans que personne ne le remarque, parce
//! que rien ne compare les deux.
//!
//! Si le dépôt voisin manque, la compilation échoue avec le chemin en clair.
//! C'est voulu : mieux vaut un build qui refuse qu'un site qui invente.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// The pipeline gains `trailing` on a transliteration (ONTBibleApp#1129), and
/// the site must build before and after its `webapp` branch carries it: its
/// `match` names every field. To be removed, with the `cfg` of `corpus.rs`,
/// once it does.
fn pipeline_shape() {
    let schema =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ONTBibleApp/pipeline/src/schema.rs");
    println!("cargo:rerun-if-changed={}", schema.display());
    println!("cargo:rustc-check-cfg=cfg(pipeline_trailing)");
    let source = fs::read_to_string(&schema).expect("le schéma du pipeline");
    if source.contains("trailing: Option<Vec<Inline>>") {
        println!("cargo:rustc-cfg=pipeline_trailing");
    }
}

fn main() {
    println!("cargo:rustc-env=ANNEE_DE_COMPILATION={}", year());
    pipeline_shape();
    corpus_status();
    shelve_the_text();
    image_fingerprints();
    bridge_table();
    spelling_renames();
    latin_fold_table();
    release_history();
}

/// L'empreinte de chaque image, en code.
///
/// ## Le défaut que ça corrige
///
/// Les feuilles et le WASM portent une empreinte dans leur **nom** :
/// `ontbible.<empreinte>.css`. Un contenu nouveau a donc une adresse nouvelle,
/// et ne peut pas être servi depuis un cache. Voir le §8 ter.
///
/// Les images n'ont jamais eu ce traitement. `wordmark.svg` reste
/// `wordmark.svg` quand son dessin change, et il est servi avec un cache d'une
/// journée : **une image corrigée reste invisible jusqu'à vingt-quatre heures**
/// pour qui a déjà visité le site.
///
/// Ce n'est pas théorique. Le ® a été retiré de la marque le 13 août 2026, et
/// le lendemain on en débattait encore en regardant deux versions différentes
/// du même fichier — l'une servie par la production, l'autre par un cache de
/// navigateur.
///
/// ## Pourquoi un paramètre et non un nom
///
/// Renommer les fichiers demanderait de les recopier au build, et `public/` est
/// posé tel quel sur le seau. Le paramètre `?v=` change l'adresse sans toucher
/// au fichier : le navigateur y voit une autre ressource, S3 l'ignore, et
/// l'invalidation CloudFront du déploiement s'occupe du bord.
///
/// ## Pourquoi une empreinte maison
///
/// Ce qu'on demande à cette valeur, c'est de **changer quand le contenu
/// change** — rien de plus. Une collision ne serait pas une faille, seulement
/// une image périmée de plus, ce qu'on a déjà aujourd'hui sur toutes. FNV-1a
/// tient en huit lignes et n'ajoute aucune dépendance à un site qui n'en a que
/// ce qu'il lui faut.
/// ## Le `rerun-if-changed` porte sur **chaque fichier**, pas seulement sur le
/// dossier
///
/// Corrigé le 15 août 2026, et le défaut annulait tout ce qui précède.
///
/// La première version ne déclarait que le dossier. Cargo en regarde alors la
/// date de modification — qui bouge quand une image apparaît ou disparaît, et
/// **pas** quand on en réécrit une existante. Or c'est exactement le cas qu'on
/// veut couvrir : une image *corrigée*, sous le même nom.
///
/// La table gardait donc l'ancienne empreinte, l'adresse ne changeait pas, et
/// le navigateur resservait son cache. Le mécanisme entier — un `?v=` par
/// contenu, une invalidation CloudFront au déploiement — ne protégeait que du
/// cas qui n'arrive jamais.
///
/// Trouvé en régénérant le QR : le fichier changeait sur le disque, la page
/// continuait d'afficher `?v=2m516j8kqleko`. Le même piège qu'au §8 quater bis,
/// rejoué un cran plus bas.
///
/// `corpus_books` n'en souffre pas, et son commentaire dit pourquoi : ses
/// fichiers sont suivis par `rustc` du fait de l'`include_str!`. Ici rien ne les
/// suit — on les lit, on les résume, et on jette. Il faut donc le dire.
fn image_fingerprints() {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("public/images");

    // Le dossier pour les apparitions et les disparitions.
    println!("cargo:rerun-if-changed={}", directory.display());

    let mut entries: Vec<(String, String)> = fs::read_dir(&directory)
        .expect("public/images illisible")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter_map(|path| {
            // Et chaque fichier pour les corrections, qui ne touchent pas à la
            // date du dossier.
            println!("cargo:rerun-if-changed={}", path.display());
            let name = path.file_name()?.to_str()?.to_string();
            let bytes = fs::read(&path).ok()?;
            Some((name, digest(&bytes)))
        })
        .collect();

    // Trié : un tableau dont l'ordre change à chaque build ferait recompiler
    // tout ce qui en dépend sans qu'une seule image ait bougé.
    entries.sort();

    let mut code = String::from("pub static FINGERPRINTS: &[(&str, &str)] = &[\n");
    for (name, digest) in &entries {
        code.push_str(&format!("    ({name:?}, {digest:?}),\n"));
    }
    code.push_str("];\n");

    fs::write(
        PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("images.rs"),
        code,
    )
    .expect("écriture de images.rs");
}

/// FNV-1a sur 64 bits, rendue en base 36.
fn digest(bytes: &[u8]) -> String {
    let mut checksum: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        checksum ^= *byte as u64;
        checksum = checksum.wrapping_mul(0x1000_0000_01b3);
    }

    let alphabet = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut output = Vec::new();
    let mut remainder = checksum;
    while remainder > 0 {
        output.push(alphabet[(remainder % 36) as usize]);
        remainder /= 36;
    }
    output.reverse();
    String::from_utf8(output).expect("base 36 est de l'ASCII")
}

/// The text leaves the program: one file per piece, read on demand.
///
/// ## What stays, what goes
///
/// What every page needs stays in the program: the plan, the names of the books
/// and of their units, the names of the lexicon. The text itself — a unit, a
/// lexicon entry, the search index — is read by a few visits each time, and it
/// is what grows. It goes on *shelves*: a folder here, S3 in production
/// (`infrastructure::shelves`).
///
/// ## A piece is named by its content
///
/// The name is a digest, so a piece never changes: a corrected chapter is a
/// **new** piece beside the old one. The program carries the names it was built
/// with, therefore the text and the code can never disagree — a program still
/// running during a deployment, or put back after one, reads its own text.
///
/// ## Two outputs, and why the second is dated in the past
///
/// `OUT_DIR/index.json` is embedded. `target/shelves/` is read by the tests and
/// by the local server, and pushed to S3 by the deployment. A cache may bring
/// back `OUT_DIR` without that folder; the index is copied there, and watched,
/// so that its absence runs this script again. Cargo compares dates: a watched
/// file written *during* the script would run it at every build, hence the date.
fn shelve_the_text() {
    use serde_json::{json, Value};

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dist = root.join("../ONTBibleApp/dist");
    let shelves = root.join("target/shelves");
    fs::create_dir_all(&shelves).expect("target/shelves");

    let read = |path: PathBuf| -> Value {
        println!("cargo:rerun-if-changed={}", path.display());
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{} illisible : {error}", path.display()));
        serde_json::from_str(&source).unwrap_or_else(|error| panic!("{} : {error}", path.display()))
    };

    // ── The books: names in the index, units on the shelves ──
    let folder = dist.join("books");
    // The folder, to see a book appear; each file is watched by `read`.
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut paths: Vec<PathBuf> = fs::read_dir(&folder)
        .expect("dist/books introuvable — le dépôt ONTBibleApp doit être à côté")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect();
    // The order of a file system is not the same on two machines.
    paths.sort();

    let books: Vec<Value> = paths
        .into_iter()
        .map(|path| {
            let book = read(path);
            let mut outline = only(&book, &["id", "title", "short", "french", "hebrew"]);
            let intro = book.get("intro").filter(|intro| !intro.is_null());
            outline.insert(
                "intro".into(),
                intro.map_or(Value::Null, |intro| shelve_unit(&shelves, intro)),
            );
            let chapters = array(&book, "chapters")
                .iter()
                .map(|chapter| shelve_unit(&shelves, chapter))
                .collect();
            outline.insert("chapters".into(), Value::Array(chapters));
            Value::Object(outline)
        })
        .collect();

    // ── The lexicon: the names in the index, the definitions on the shelves ──
    //
    // The glossary goes first, and a lemma present in both files keeps the
    // glossary's entry: the pipeline's own rule (`niveau_trois.rs`), so that the
    // same word opens the same entry in the app and here.
    let occurrences = read(dist.join("occurrences.json"));
    let mut lemmas = std::collections::BTreeSet::new();
    let mut entries = |file: &str, names: &[&str]| -> Vec<Value> {
        array(&read(dist.join(file)), "entries")
            .iter()
            .filter(|entry| lemmas.insert(entry["lemma"].to_string()))
            .map(|entry| {
                let lemma = entry["lemma"].as_str().expect("un lemme");
                let text = json!({
                    "definition": entry.get("definition").filter(|d| !d.is_null())
                        .cloned().unwrap_or_else(|| json!([])),
                    "occurrences": occurrences["byLemma"].get(lemma)
                        .cloned().unwrap_or_else(|| json!([])),
                });
                let mut summary = only(entry, names);
                summary.insert("piece".into(), shelve(&shelves, &text).into());
                Value::Object(summary)
            })
            .collect()
    };
    let glossary = entries(
        "glossary.json",
        &[
            "lemma",
            "title",
            "tagged",
            "forms",
            "hebrew",
            "rendering",
            "count",
            "sourceSection",
            "nature",
            "language",
        ],
    );
    let shemot = entries(
        "shemot.json",
        &["lemma", "title", "hebrew", "language", "greek", "bodyCount"],
    );
    // Every address an entry answers to, to tell a kept promise from a dead link.
    let cited: std::collections::BTreeSet<String> = glossary
        .iter()
        .chain(&shemot)
        .filter_map(|entry| entry["lemma"].as_str().map(str::to_owned))
        .collect();
    let source_words = shelve_source_lexicons(&shelves, &dist, &read, &cited);

    // ── The figures of the home page: counted on what the site serves ──
    //
    // Not on the manifest, whose `glossaryEntries` leaves the names out. The
    // Greek words are counted apart; until the vault has written them, there is
    // no folder and the figure is zero, which the page does not show.
    let greek = dist.join("lexiques").join("grc").join("index.json");
    let greek_count = if greek.is_file() {
        println!("cargo:rerun-if-changed={}", greek.display());
        array(&read(greek), "entries").len()
    } else {
        println!("cargo:rerun-if-changed={}", dist.display());
        0
    };
    println!(
        "cargo:rustc-env=CORPUS_FICHES={}",
        grouped(glossary.len() + shemot.len() + source_words.len())
    );
    println!(
        "cargo:rustc-env=CORPUS_FICHES_HEBRAIQUES={}",
        grouped(glossary.len() + shemot.len())
    );
    println!(
        "cargo:rustc-env=CORPUS_FICHES_GRECQUES={}",
        grouped(greek_count)
    );

    let index = json!({
        "books": books,
        "glossary": glossary,
        "shemot": shemot,
        "source_words": source_words,
        "search": shelve(&shelves, &read(dist.join("search.json"))),
    })
    .to_string();

    let output = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(output.join("index.json"), &index).expect("écriture de l'index");
    let copy = shelves.join("index.json");
    fs::write(&copy, &index).expect("écriture de l'index");
    fs::File::options()
        .write(true)
        .open(&copy)
        .and_then(|file| file.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(1)))
        .expect("date de l'index");
    println!("cargo:rerun-if-changed={}", copy.display());
}

/// `4952` reads better as `4 952`, with a narrow no-break space.
fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (rank, digit) in digits.chars().enumerate() {
        if rank > 0 && (digits.len() - rank) % 3 == 0 {
            text.push('\u{202f}');
        }
        text.push(digit);
    }
    text
}

/// The words of the other source languages: one folder a language, with an
/// index and the parts that hold the definitions (ONTBibleApp#1063).
///
/// A `dist/` without that folder is a legitimate one: the lexicon then has no
/// such word. An entry whose definition is missing is not: the build stops,
/// rather than putting an empty page on line.
fn shelve_source_lexicons(
    shelves: &std::path::Path,
    dist: &std::path::Path,
    read: &impl Fn(PathBuf) -> serde_json::Value,
    cited: &std::collections::BTreeSet<String>,
) -> Vec<serde_json::Value> {
    // The final slash matters: the pipeline looks for this very name in our sources
    // before it lets that folder out (`emissions.rs`).
    let folder = dist.join("lexiques/");
    let Ok(languages) = fs::read_dir(&folder) else {
        // Watched, to see the folder appear.
        println!("cargo:rerun-if-changed={}", dist.display());
        return Vec::new();
    };
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut languages: Vec<PathBuf> = languages
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join("index.json").is_file())
        .collect();
    languages.sort();

    let indexes: Vec<(PathBuf, serde_json::Value)> = languages
        .into_iter()
        .map(|language| {
            let index = read(language.join("index.json"));
            (language, index)
        })
        .collect();
    let mut known = cited.clone();
    for (_, index) in &indexes {
        known.extend(
            array(index, "entries")
                .iter()
                .filter_map(|entry| entry["key"].as_str().map(str::to_owned)),
        );
    }

    let mut words = Vec::new();
    for (language, index) in indexes {
        let mut parts = std::collections::HashMap::new();
        for entry in array(&index, "entries") {
            let field = |name: &str| {
                entry[name]
                    .as_str()
                    .unwrap_or_else(|| panic!("{} : fiche sans « {name} »", language.display()))
            };
            let (key, part) = (field("key"), field("part"));
            let definition = &parts
                .entry(part.to_owned())
                .or_insert_with(|| read(language.join(format!("{part}.json"))))["definitions"][key];
            assert!(
                definition.is_array(),
                "« {key} » n'a pas de texte dans « {part} »"
            );
            let mut definition = definition.clone();
            unlink_missing_entries(&mut definition, &known);
            let text = serde_json::json!({ "definition": definition, "occurrences": [] });

            let mut names = only(
                entry,
                &[
                    "key",
                    "title",
                    "greek",
                    "language",
                    "nature",
                    "strong",
                    "forms",
                    "greekForms",
                ],
            );
            names.insert("piece".into(), shelve(shelves, &text).into());
            words.push(names.into());
        }
    }
    words
}

/// A word of a source language may cite a name, or a gold word, whose entry is
/// not written yet. It then reads as a name in the text does when it has no
/// entry: accented, and not a link to a page that does not exist.
fn unlink_missing_entries(
    node: &mut serde_json::Value,
    known: &std::collections::BTreeSet<String>,
) {
    if let serde_json::Value::Array(nodes) = node {
        for node in nodes {
            unlink_missing_entries(node, known);
        }
        return;
    }
    let missing = matches!(node["t"].as_str(), Some("shem" | "term"))
        && node["lemma"]
            .as_str()
            .is_some_and(|lemma| !known.contains(lemma));
    if missing {
        *node = serde_json::json!({
            "t": "accentuation",
            "children": [{ "t": "text", "v": node["v"].clone() }],
        });
    } else if let serde_json::Value::Object(fields) = node {
        for child in fields.values_mut() {
            unlink_missing_entries(child, known);
        }
    }
}

/// Puts a unit on the shelf, and gives what the index keeps of it.
fn shelve_unit(shelves: &std::path::Path, unit: &serde_json::Value) -> serde_json::Value {
    let mut names = only(
        unit,
        &["id", "n", "title", "subtitle", "status", "verseCount"],
    );
    names.insert("piece".into(), shelve(shelves, unit).into());
    names.into()
}

/// The named fields of an object, and nothing else. An absent one stays absent.
fn only(source: &serde_json::Value, names: &[&str]) -> serde_json::Map<String, serde_json::Value> {
    names
        .iter()
        .filter_map(|name| Some((name.to_string(), source.get(name)?.clone())))
        .collect()
}

fn array<'a>(source: &'a serde_json::Value, name: &str) -> &'a Vec<serde_json::Value> {
    source[name]
        .as_array()
        .unwrap_or_else(|| panic!("« {name} » n'est pas une liste"))
}

/// Writes a piece under the digest of its content, and gives that name.
fn shelve(shelves: &std::path::Path, piece: &serde_json::Value) -> String {
    use sha2::{Digest, Sha256};
    let bytes = piece.to_string();
    // Sixteen bytes: a wrong text served for another is not an accident one
    // can leave to a short digest.
    let name: String = Sha256::digest(&bytes)[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let path = shelves.join(format!("{name}.json"));
    if !path.exists() {
        // Written aside, then renamed: the front and the server are built at
        // the same time, and a reader must never find half a piece.
        let draft = shelves.join(format!(".{name}.{}", std::process::id()));
        fs::write(&draft, bytes).expect("écriture d'un morceau");
        fs::rename(&draft, &path).expect("dépôt d'un morceau");
    }
    name
}

fn corpus_status() {
    let manifest_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../ONTBibleApp/dist/manifest.json")
        .canonicalize()
        .expect("dist/manifest.json introuvable — le dépôt ONTBibleApp doit être à côté");

    println!("cargo:rerun-if-changed={}", manifest_path.display());
    let source = fs::read_to_string(&manifest_path).expect("manifest.json illisible");

    // Une lecture au motif plutôt qu'un analyseur JSON : `build.rs` n'a pas
    // accès aux dépendances du paquet, et faire entrer `serde_json` en
    // dépendance de compilation pour cinq entiers serait cher payé.
    for (key, variable) in [
        ("books", "CORPUS_LIVRES"),
        ("booksWritten", "CORPUS_LIVRES_ECRITS"),
        ("chapters", "CORPUS_UNITES"),
        ("verses", "CORPUS_VERSETS"),
        // Words only: « Le pourquoi » counts the untranslatables with it.
        ("glossaryEntries", "CORPUS_LEXIQUE"),
    ] {
        let value =
            full(&source, key).unwrap_or_else(|| panic!("clé « {key} » absente de manifest.json"));
        println!("cargo:rustc-env={variable}={value}");
    }
}

/// Le premier entier qui suit `"cle":` dans le document.
fn full(source: &str, key: &str) -> Option<u32> {
    let start = source.find(&format!("\"{key}\""))? + key.len() + 2;
    let remainder = &source[start..];
    let after_colon = remainder.find(':')? + 1;
    remainder[after_colon..]
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .ok()
}

/// L'année grégorienne, calculée sans dépendance.
///
/// Le calcul passe par le nombre de jours depuis 1970 et la règle des
/// bissextiles. Une approximation en « 365,25 jours » dériverait d'un jour tous
/// les siècles, et se tromperait donc d'année un 31 décembre.
fn year() -> i32 {
    let jours = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("horloge antérieure à 1970")
        .as_secs()
        / 86_400;

    let mut year = 1970;
    let mut restant = jours as i64;
    loop {
        let length = if is_leap_year(year) { 366 } else { 365 };
        if restant < length {
            return year;
        }
        restant -= length;
        year += 1;
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Les ponts traduits, lus dans le catalogue de l'app — **jamais recopiés**.
///
/// « Le nom reçu » peut se lire dans une autre langue que l'interface : « la
/// Loi », *the Law*, 律法 (ONTBibleApp#587). La table vit chez l'app,
/// `app/Resources/Ponts.xcstrings`, clé = le pont français du corpus. Le mot
/// qui nomme une unité est un pont lui aussi — « Chapitre 7 » —, et vit dans
/// son catalogue d'interface : on n'en prend que ces deux clés.
///
/// Engendrée en constantes Rust, et non lue au démarrage : le choix se fait
/// dans le navigateur, et le wasm n'a ni fichier ni analyseur JSON à porter.
fn bridge_table() {
    let resources = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ONTBibleApp/app/Resources");
    let read = |name: &str| -> serde_json::Value {
        let path = resources.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        let text = std::fs::read_to_string(&path).unwrap_or_else(|_| {
            panic!(
                "{} introuvable — le dépôt ONTBibleApp doit être à côté, sur une branche \
                 qui porte ONTBibleApp#587 (`webapp` pour la CI)",
                path.display()
            )
        });
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} illisible : {e}"))
    };
    let translations = |entry: &serde_json::Value| -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = entry["localizations"]
            .as_object()
            .map(|m| {
                m.iter()
                    .filter_map(|(lang, v)| {
                        v["stringUnit"]["value"]
                            .as_str()
                            .map(|t| (lang.clone(), t.to_string()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.sort();
        out
    };
    let literal = |pairs: &[(String, String)]| -> String {
        let items: Vec<String> = pairs
            .iter()
            .map(|(l, t)| format!("({l:?}, {t:?})"))
            .collect();
        format!("&[{}]", items.join(", "))
    };

    let ponts = read("Ponts.xcstrings");
    let strings = ponts["strings"]
        .as_object()
        .expect("Ponts.xcstrings sans « strings »");
    let mut keys: Vec<&String> = strings.keys().collect();
    keys.sort();
    let mut code =
        String::from("/// Engendré par `build.rs` depuis `Ponts.xcstrings` — ne pas modifier.\n");
    code.push_str("pub const BRIDGES: &[(&str, &[(&str, &str)])] = &[\n");
    for key in keys {
        code.push_str(&format!(
            "    ({key:?}, {}),\n",
            literal(&translations(&strings[key.as_str()]))
        ));
    }
    code.push_str("];\n");

    let interface = read("Localizable.xcstrings");
    for (constant, key) in [("UNIT_WORD", "Chapitre %lld"), ("UNITS_WORD", "Chapitres")] {
        let entry = &interface["strings"][key];
        assert!(
            !entry.is_null(),
            "Localizable.xcstrings ne porte plus « {key} »"
        );
        code.push_str(&format!(
            "pub const {constant}: &[(&str, &str)] = {};\n",
            literal(&translations(entry))
        ));
    }

    // **Les gloses traduites** — ONTBibleApp#710, décision de Gloire du
    // 16 décembre 2026, qui lève la règle « la glose ne se traduit jamais ».
    // `Gloses.xcstrings`, clé = la glose française du corpus. **Facultative** :
    // elle est née sur `device`, et une branche de l'app qui ne la porte pas
    // encore est légitime — la table vaut alors vide, et la glose reste en
    // français.
    let gloses_path = resources.join("Gloses.xcstrings");
    println!("cargo:rerun-if-changed={}", gloses_path.display());
    code.push_str("pub const GLOSSES: &[(&str, &[(&str, &str)])] = &[\n");
    if let Ok(text) = std::fs::read_to_string(&gloses_path) {
        let gloses: serde_json::Value = serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("Gloses.xcstrings illisible : {e}"));
        if let Some(strings) = gloses["strings"].as_object() {
            let mut keys: Vec<&String> = strings.keys().collect();
            keys.sort();
            for key in keys {
                code.push_str(&format!(
                    "    ({key:?}, {}),\n",
                    literal(&translations(&strings[key.as_str()]))
                ));
            }
        }
    }
    code.push_str("];\n");

    std::fs::write(
        PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("bridges.rs"),
        code,
    )
    .expect("écriture de bridges.rs");
}

/// La table des renommages de la graphie, recopiée dans `OUT_DIR`.
///
/// **Facultative**, comme la feuille de prononciation : le pipeline ne l'émet
/// qu'à partir de l'étape 2 de la réforme (ONTBibleTranslation#195), et un
/// `dist/` produit avant elle est un `dist/` légitime. Absente, elle vaut une
/// table vide — et `include_str!` ne peut pas viser un fichier qui manque,
/// d'où ce détour par `OUT_DIR`.
fn spelling_renames() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dist = root.join("../ONTBibleApp/dist");
    let vault = root.join("../ONTBibleTranslation/context");
    // **Deux sources, dans cet ordre.** La voie prévue est `dist/`, que le
    // pipeline remplit en recopiant la table du vault telle quelle. Mais cette
    // copie passe par la promotion de l'app vers `webapp`, qui a son propre
    // calendrier, alors que la réforme se fusionne au vault d'un coup — et que
    // le site se redéploie à chaque fusion du vault. Attendre la promotion,
    // c'est servir le corpus renommé sans ses 301.
    //
    // Le vault est déjà cloné à côté du site, en local comme en CI (`dist/` en
    // sort). Lire le même fichier à sa source ne crée pas de second original :
    // c'est le même octet, et `dist/` l'emporte dès qu'il le porte.
    let candidates = [
        dist.join("renames.json"),
        vault.join("renommages-de-la-graphie.json"),
    ];
    // Les dossiers, pour voir un fichier **apparaître** ; les fichiers, pour
    // les voir changer — la leçon des empreintes d'images (§8 quinquies).
    println!("cargo:rerun-if-changed={}", dist.display());
    println!("cargo:rerun-if-changed={}", vault.display());
    for candidate in &candidates {
        println!("cargo:rerun-if-changed={}", candidate.display());
    }
    let table = candidates
        .iter()
        .find_map(|candidate| fs::read_to_string(candidate).ok())
        .unwrap_or_else(|| r#"{"schema":1,"lexicon":[]}"#.to_string());
    let output = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("renames.json");
    fs::write(&output, table).expect("écriture de renames.json");
}

/// The accented Latin letters and their bare form, for `register::fold`.
///
/// `ont::search::fold` folds by decomposing (NFD) and dropping the marks. The
/// domain also runs in the browser, where `unicode-normalization` and its
/// tables would weigh on the wasm for a handful of letters. So the same rule is
/// applied here, once, to the Latin blocks the transliteration draws on —
/// Latin-1, Extended-A and B, Extended Additional — and only the result ships.
fn latin_fold_table() {
    use unicode_normalization::UnicodeNormalization;
    let ranges = [0x00C0..=0x024F, 0x1E00..=0x1EFF];
    let mut pairs = Vec::new();
    for range in ranges {
        for code in range {
            let Some(c) = char::from_u32(code) else {
                continue;
            };
            let bare: String = c
                .to_string()
                .nfd()
                .filter(|d| !unicode_normalization::char::is_combining_mark(*d))
                .collect();
            let mut chars = bare.chars();
            if let (Some(b), None) = (chars.next(), chars.next()) {
                if b != c && b.is_ascii_alphabetic() {
                    pairs.push(format!("({c:?}, {b:?})"));
                }
            }
        }
    }
    let source = format!(
        "/// Accented Latin letter → bare letter, derived by NFD in `build.rs`.\n\
         const LATIN_FOLD: &[(char, char)] = &[{}];\n",
        pairs.join(", ")
    );
    let output = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("latin_fold.rs");
    std::fs::write(output, source).expect("écrire latin_fold.rs");
}

/// The app's update history (#524): `app/AppStore/updates.json`, with the
/// site's translations from `i18n/releases.json`.
///
/// The file is optional — it reaches the site when the app's `webapp` branch
/// carries it. A file that is there and wrong stops the build: an entry read
/// wrongly could announce as released a version still in testing.
fn release_history() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("../ONTBibleApp/app/AppStore");
    let source = folder.join("updates.json");
    let translations = root.join("i18n/releases.json");
    println!("cargo:rerun-if-changed={}", folder.display());
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed={}", translations.display());

    let entries: Vec<serde_json::Value> = match std::fs::read_to_string(&source) {
        Ok(text) => serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("updates.json : une liste JSON est attendue ({e})")),
        Err(_) => Vec::new(),
    };
    let known: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&translations).expect("i18n/releases.json introuvable"),
    )
    .expect("i18n/releases.json illisible");

    corpus_history(&known);

    let mut code = String::from("pub static RELEASES: &[Release] = &[\n");
    for (rank, entry) in entries.iter().enumerate() {
        let here = format!("updates.json, entrée {}", rank + 1);
        let text = |value: &serde_json::Value, field: &str| -> String {
            value[field]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| panic!("{here} : « {field} » manque"))
                .to_string()
        };
        let channel = match text(entry, "channel").as_str() {
            "app-store" => "Channel::AppStore",
            "beta" => "Channel::Beta",
            other => panic!("{here} : canal inconnu « {other} »"),
        };
        let version = text(entry, "version");
        assert!(
            version.split('.').all(|part| part.parse::<u32>().is_ok()),
            "{here} : version illisible « {version} »"
        );
        let date = if entry["date"].is_null() {
            assert!(
                channel == "Channel::AppStore",
                "{here} : un envoi aux testeurs porte une date"
            );
            "None".to_string()
        } else {
            let date = history_date(&entry["date"])
                .unwrap_or_else(|| panic!("{here} : date « AAAA-MM-JJ » attendue"));
            format!("Some({date})")
        };
        let platforms: Vec<&str> = entry["platforms"]
            .as_array()
            .unwrap_or_else(|| panic!("{here} : « platforms » manque"))
            .iter()
            .map(|p| match p.as_str() {
                Some("ios") => "Platform::Ios",
                Some("macos") => "Platform::Macos",
                _ => panic!("{here} : plateforme inconnue {p}"),
            })
            .collect();
        code.push_str(&format!(
            "    Release {{ channel: {channel}, version: {version:?}, date: {date}, platforms: &[{}], highlights: &[{}] }},\n",
            platforms.join(", "),
            history_highlights(entry, &here, &known)
        ));
    }
    code.push_str("];\n");

    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out.join("releases.rs"), code).expect("écriture de releases.rs");
}

/// What changed in the public corpus (#527):
/// `context/mises-a-jour-du-corpus.json` in the **public** vault, read on the
/// branch the site is built from — what is there has been published.
///
/// Optional and strict, like `updates.json`.
fn corpus_history(known: &serde_json::Value) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("../ONTBibleTranslation/context");
    let source = folder.join("mises-a-jour-du-corpus.json");
    println!("cargo:rerun-if-changed={}", folder.display());
    println!("cargo:rerun-if-changed={}", source.display());

    let entries: Vec<serde_json::Value> = match std::fs::read_to_string(&source) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
            panic!("mises-a-jour-du-corpus.json : une liste JSON est attendue ({e})")
        }),
        Err(_) => Vec::new(),
    };

    let mut code = String::from("pub static CORPUS_UPDATES: &[CorpusUpdate] = &[\n");
    for (rank, entry) in entries.iter().enumerate() {
        let here = format!("mises-a-jour-du-corpus.json, entrée {}", rank + 1);
        let date = history_date(&entry["date"])
            .unwrap_or_else(|| panic!("{here} : date « AAAA-MM-JJ » attendue"));
        code.push_str(&format!(
            "    CorpusUpdate {{ date: {date}, highlights: &[{}] }},\n",
            history_highlights(entry, &here, known)
        ));
    }
    code.push_str("];\n");

    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out.join("corpus_updates.rs"), code).expect("écriture de corpus_updates.rs");
}

/// `AAAA-MM-JJ` as the Rust tuple the tables hold.
fn history_date(value: &serde_json::Value) -> Option<String> {
    let date = value.as_str()?;
    let parts: Vec<u32> = date.split('-').filter_map(|p| p.parse().ok()).collect();
    let well_formed = date.len() == 10
        && parts.len() == 3
        && (1..=12).contains(&parts[1])
        && (1..=31).contains(&parts[2]);
    well_formed.then(|| format!("({}, {}, {})", parts[0], parts[1], parts[2]))
}

/// The highlights of one entry, each with the translations the site has.
fn history_highlights(entry: &serde_json::Value, here: &str, known: &serde_json::Value) -> String {
    let columns = |french: &str| -> String {
        let items: Vec<String> = ["en", "es", "de", "he", "ja", "zh-Hans"]
            .iter()
            .map(|lang| match known[french][lang].as_str() {
                Some(text) => format!("Some({text:?})"),
                None => "None".to_string(),
            })
            .collect();
        format!("[{}]", items.join(", "))
    };
    let text = |value: &serde_json::Value, field: &str| -> String {
        value[field]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| panic!("{here} : « {field} » manque"))
            .to_string()
    };
    entry["highlights"]
        .as_array()
        .filter(|list| !list.is_empty())
        .unwrap_or_else(|| panic!("{here} : au moins une nouveauté est attendue"))
        .iter()
        .map(|h| {
            let (title, body) = (text(h, "title"), text(h, "text"));
            for sentence in [&title, &body] {
                let missing = ["en", "es", "de", "he", "ja", "zh-Hans"]
                    .iter()
                    .any(|lang| known[sentence.as_str()][lang].as_str().is_none());
                if missing {
                    println!("cargo:warning={here} : attend sa traduction : {sentence}");
                }
            }
            format!(
                "Highlight {{ title: {title:?}, text: {body:?}, titles: {}, texts: {} }}",
                columns(&title),
                columns(&body)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}
