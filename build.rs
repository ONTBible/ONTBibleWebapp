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

fn main() {
    println!("cargo:rustc-env=ANNEE_DE_COMPILATION={}", year());
    corpus_status();
    corpus_books();
    image_fingerprints();
    bridge_table();
    spelling_renames();
    latin_fold_table();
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

/// La liste des livres écrits, en code.
///
/// Le site embarque le corpus à la compilation — c'est ce qui lui évite de
/// déployer un dossier de données à côté du binaire, et de tomber le jour où
/// ce dossier manque. Mais `include_str!` veut un chemin **littéral** : on ne
/// peut pas écrire une boucle qui en embarque une liste variable.
///
/// D'où ce générateur. Il lit `dist/books/`, et écrit un fichier de code qui
/// contient un `include_str!` par livre. Le jour où le vault en compte cinq, le
/// tableau en compte cinq — sans que personne n'ait à y penser.
///
/// Le `rerun-if-changed` porte sur le **dossier** : c'est ce qui fait
/// recompiler quand un livre apparaît ou disparaît. Le contenu de chaque
/// fichier, lui, est déjà suivi par `rustc` du fait de l'`include_str!`.
fn corpus_books() {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../ONTBibleApp/dist/books")
        .canonicalize()
        .expect("dist/books introuvable — le dépôt ONTBibleApp doit être à côté");

    println!("cargo:rerun-if-changed={}", directory.display());

    let mut books: Vec<(String, PathBuf)> = fs::read_dir(&directory)
        .expect("dist/books illisible")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .map(|path| {
            let id = path
                .file_stem()
                .expect("un fichier .json a un nom")
                .to_string_lossy()
                .into_owned();
            (id, path)
        })
        .collect();

    // L'ordre du système de fichiers n'est pas garanti d'une machine à
    // l'autre. Sans ce tri, deux compilations du même code produiraient deux
    // binaires différents — et un diff de build illisible.
    books.sort();

    let entries: String = books
        .iter()
        .map(|(id, path)| format!("    (\"{id}\", include_str!(r\"{}\")),\n", path.display()))
        .collect();

    let code = format!(
        "/// Les livres écrits, embarqués à la compilation. Généré par `build.rs`.\n\
         pub static BOOKS: &[(&str, &str)] = &[\n{entries}];\n"
    );

    let output = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("livres.rs");
    fs::write(&output, code).expect("écriture de livres.rs");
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
