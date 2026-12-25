//! Synthetic rows with the columns SEDRA's release README documents. No SEDRA data.
use flate2::{Compression, write::GzEncoder};
use sha2::{Digest, Sha256};
use simtho_mcp::sedra_local::{LocalIndex, MatchMode, RecordKind, open_release};
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

const LEXEMES: &str = r#"{"id":7,"syriac":"ܒ","syriac_vocalized":"ܒܰ","root_id":null,"transliteration_cal":"b"}
{"id":8,"syriac":null}
{"id":9,"syriac":"ܓ ","syriac_vocalized":"\u00a0ܓܵ","transliteration_cal":"g "}
"#;
const WORDS: &str = r#"{"id":20,"lexeme_id":7,"syriac":"ܒ","syr_key":"ܒ","syriac_vocalized_east":"ܒܵ","syriac_vocalized_west":"ܒܰ","transliteration_cal":"b"}
{"id":10,"lexeme_id":8,"syriac":"ܒ","syr_key":"ܒ","syriac_vocalized_east":"ܒܵ"}
{"id":30,"lexeme_id":7,"syriac":null,"syr_key":null}
"#;

fn load(words: &str, lexemes: &str) -> anyhow::Result<LocalIndex> {
    LocalIndex::load(
        Cursor::new(words.to_owned()),
        Cursor::new(lexemes.to_owned()),
    )
}

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "simtho-sedra-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, body: &[u8]) {
        std::fs::write(self.0.join(name), body).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn gzip(text: &str) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(text.as_bytes()).unwrap();
    encoder.finish().unwrap()
}

fn sha(body: &[u8]) -> String {
    Sha256::digest(body)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn files(prefix: &str, words: &[u8], lexemes: &[u8]) -> serde_json::Value {
    serde_json::json!([
        {"path": format!("{prefix}/words.jsonl.gz"), "rows": 3, "bytes": words.len(), "sha256": sha(words)},
        {"path": format!("{prefix}/lexemes.jsonl.gz"), "rows": 3, "bytes": lexemes.len(), "sha256": sha(lexemes)},
        {"path": format!("{prefix}/sedra4/words.jsonl.gz"), "rows": 9, "bytes": 1, "sha256": "00"},
    ])
}

fn release() -> (Folder, Vec<u8>, Vec<u8>) {
    let (folder, words, lexemes) = (Folder::new(), gzip(WORDS), gzip(LEXEMES));
    folder.write("words.jsonl.gz", &words);
    folder.write("lexemes.jsonl.gz", &lexemes);
    (folder, words, lexemes)
}

fn failure(folder: &Path) -> String {
    format!(
        "{:#}",
        open_release(folder).err().expect("must be rejected")
    )
}

#[test]
fn lookup_preserves_raw_rows_and_orders_ambiguous_ids() {
    use MatchMode::{CalCode, Exact, ProviderKey};
    use RecordKind::{Lexeme, Word};
    let index = load(WORDS, LEXEMES).unwrap();
    assert!(index.record(Word, 30).unwrap()["syriac"].is_null());
    assert!(index.record(Lexeme, 7).unwrap()["root_id"].is_null());
    assert!(index.record(Word, 999).is_none());
    let ids = |kind, query, mode| index.search(kind, query, mode, 0, 20).unwrap().ids;
    let page = index.search(Word, "ܒܵ", Exact, 0, 1).unwrap();
    assert_eq!((page.total, page.ids), (2, vec![10]));
    assert_eq!(index.search(Word, "ܒܵ", Exact, 1, 1).unwrap().ids, [20]);
    assert_eq!(ids(Word, "ܒܰ", Exact), [20]);
    assert_eq!(ids(Word, "ܒ", ProviderKey), [10, 20]);
    assert!(ids(Word, "ܒܵ", ProviderKey).is_empty());
    assert_eq!(ids(Word, "b", CalCode), [20]);
    assert_eq!(ids(Lexeme, "b", CalCode), [7]);
    assert_eq!(ids(Lexeme, "ܒܰ", Exact), [7]);
    // SEDRA 5.0 has spellings with stray spaces at the edges; the row keeps them.
    for (query, mode) in [
        ("ܓ", Exact),
        (" ܓ ", Exact),
        ("g", CalCode),
        ("g ", CalCode),
    ] {
        assert_eq!(ids(Lexeme, query, mode), [9], "{query:?}");
    }
    assert_eq!(index.record(Lexeme, 9).unwrap()["syriac"], "ܓ ");
    // A query the column can never hold is an error, not a misleading zero.
    for (kind, query, mode) in [
        (Lexeme, "ܒ", CalCode),
        (Word, "malkA)", CalCode),
        (Word, "mlk N", CalCode),
        (Lexeme, "ܒ", ProviderKey),
    ] {
        assert!(index.search(kind, query, mode, 0, 20).is_err(), "{query}");
    }
    assert!(ids(Word, "mlk) mlk)", CalCode).is_empty());
    assert!(index.search(Word, "", Exact, 0, 20).is_err());
    assert!(index.search(Word, "ܒ", Exact, 0, 0).is_err());
    assert!(index.search(Word, "ܒ", Exact, 0, 51).is_err());
}

#[test]
fn rejects_corruption_and_dangling_links() {
    assert!(load(&format!("{WORDS}{WORDS}"), LEXEMES).is_err());
    assert!(load(WORDS, &format!("{LEXEMES}{LEXEMES}")).is_err());
    assert!(load(WORDS, "{}\n").is_err());
    assert!(load("{\"id\":1,\"lexeme_id\":999}\n", LEXEMES).is_err());
    assert!(load("{\"id\":0,\"lexeme_id\":7}\n", LEXEMES).is_err());
    assert!(load("{\"id\":1,\"lexeme_id\":7,\"syriac\":3}\n", LEXEMES).is_err());
    assert!(load(&"x".repeat(65_537), LEXEMES).is_err());
    assert!(load("", LEXEMES).is_err());
}

#[test]
fn opens_a_release_with_each_kind_of_manifest() {
    let (folder, words, lexemes) = release();
    let list = files("/downloads/2026-12-20", &words, &lexemes);
    let table: String = list.as_array().unwrap().iter().fold(
        "| File | Rows | Size | SHA-256 |\n|---|---:|---:|---|\n".to_owned(),
        |text, file| {
            let cell = |key: &str| file[key].to_string().replace('"', "");
            let (path, sha) = (cell("path"), cell("sha256"));
            text + &format!(
                "| `{path}` | {} | {} | `{sha}` |\n",
                cell("rows"),
                cell("bytes")
            )
        },
    );
    folder.write(
        "README.md",
        format!("# Sedra data release\n\n{table}").as_bytes(),
    );
    let opened = open_release(&folder.0).unwrap();
    assert_eq!(opened.release, "2026-12-20");
    assert_eq!(
        opened.source_url,
        "https://sedra.bethmardutho.org/downloads/2026-12-20/"
    );
    assert_eq!(opened.index.count(RecordKind::Word), 3);

    let list = files("/releases/v5.0", &words, &lexemes);
    folder.write(
        "release.json",
        serde_json::json!({"files": list}).to_string().as_bytes(),
    );
    assert_eq!(open_release(&folder.0).unwrap().release, "v5.0");
}

#[test]
fn refuses_a_release_that_differs_from_its_manifest() {
    let (folder, words, lexemes) = release();
    assert!(failure(&folder.0).contains("no SEDRA manifest"));
    let good = files("/releases/v5.0", &words, &lexemes);
    let check = |change: &dyn Fn(&mut serde_json::Value), expected: &str| {
        let mut list = good.clone();
        change(&mut list);
        folder.write(
            "release.json",
            serde_json::json!({"files": list}).to_string().as_bytes(),
        );
        let message = failure(&folder.0);
        assert!(message.contains(expected), "{message}");
    };
    check(&|list| list[0]["sha256"] = "00".into(), "SHA-256");
    check(&|list| list[0]["bytes"] = 1.into(), "the manifest says 1");
    check(&|list| list[0]["rows"] = 4.into(), "number of rows");
    check(
        &|list| list[1]["path"] = "/releases/v5.1/lexemes.jsonl.gz".into(),
        "two releases",
    );
    check(
        &|list| list[0]["path"] = "/releases/v5.0/roots.jsonl.gz".into(),
        "does not list words",
    );
    check(&|list| list[2] = list[0].clone(), "twice");
    // The path goes into the citation, so it must stay on SEDRA's site.
    for folder in [
        "https://example.org/v1",
        "v1",
        "@example.org/v1",
        "//example.org/v1",
        "/a b",
    ] {
        check(
            &|list| {
                list[0]["path"] = format!("{folder}/words.jsonl.gz").into();
                list[1]["path"] = format!("{folder}/lexemes.jsonl.gz").into();
            },
            "unexpected path",
        );
    }
    folder.write("release.json", b"{\"files\": [");
    let message = failure(&folder.0);
    assert!(
        message.contains("release.json") && message.contains("JSON"),
        "{message}"
    );
    let good = format!("\u{feff}{}", serde_json::json!({"files": good}));
    folder.write("release.json", good.as_bytes());
    assert_eq!(open_release(&folder.0).unwrap().release, "v5.0");

    // A manifest that matches a truncated gzip file still cannot load it.
    let cut = &words[..words.len() - 6];
    folder.write("words.jsonl.gz", cut);
    let list = files("/releases/v5.0", cut, &lexemes);
    folder.write(
        "release.json",
        serde_json::json!({"files": list}).to_string().as_bytes(),
    );
    assert!(open_release(&folder.0).is_err());
}

const GLOSSES: &str = r#"{"id":1,"lexeme_id":7,"language_id":10,"meaning":"town, <i>City</i>","prefix":"the","source_id":2}
{"id":2,"lexeme_id":7,"language_id":5,"meaning":null,"source_id":99}
{"id":3,"lexeme_id":9,"language_id":10,"meaning":"cityscape"}
"#;

fn detailed() -> LocalIndex {
    let lexemes = LEXEMES.replace(r#""root_id":null"#, r#""root_id":3,"category_type_id":4"#);
    let mut index = load(WORDS, &lexemes).unwrap();
    for (table, body) in [
        ("glosses", GLOSSES),
        (
            "roots",
            "{\"id\":3,\"syriac\":\"ܒܒ\",\"transliteration_cal\":\"bb\"}\n",
        ),
        (
            "etymologies",
            "{\"id\":1,\"lexeme_id\":7,\"language_id\":5,\"source_word\":\"b\",\"meaning\":\"\"}\n",
        ),
        ("languages", "{\"id\":10,\"name\":\"English\"}\n"),
        ("category_types", "{\"id\":4,\"name\":\"noun\"}\n"),
        (
            "sources",
            "{\"id\":2,\"abbreviation\":\"Src\",\"full_name\":\"A source\"}\n",
        ),
    ] {
        assert_eq!(
            index.load_optional(table, Cursor::new(body)).unwrap(),
            body.lines().count()
        );
    }
    index
}

#[test]
fn optional_tables_add_meanings_roots_and_names() {
    use MatchMode::{CalCode, Exact, Meaning};
    use RecordKind::{Lexeme, Root, Word};
    let index = detailed();
    let lexeme = index.details(Lexeme, 7).unwrap();
    assert_eq!(lexeme["labels"]["category_type"], "noun");
    assert_eq!(lexeme["root"], serde_json::json!({"id": 3, "syriac": "ܒܒ"}));
    // The meaning is SEDRA's text; an ID without a name stays an ID.
    assert_eq!(
        lexeme["meanings"],
        serde_json::json!([
            {"language": "English", "prefix": "the", "meaning": "town, <i>City</i>", "source": "Src"},
            {"language_id": 5, "meaning": null, "source_id": 99},
        ])
    );
    assert_eq!(lexeme["etymologies"][0]["source_word"], "b");
    assert_eq!(index.details(Word, 20).unwrap()["lexeme"], lexeme);
    assert_eq!(
        index.details(Root, 3).unwrap()["lexemes"],
        serde_json::json!([{"id": 7, "syriac": "ܒ"}])
    );
    assert!(index.details(Lexeme, 999).is_none());
    // No meanings recorded is an empty list, not a missing table.
    assert_eq!(
        index.details(Lexeme, 8).unwrap()["meanings"],
        serde_json::json!([])
    );
    let ids = |kind, query, mode| index.search(kind, query, mode, 0, 20).unwrap().ids;
    for (query, found) in [
        ("city", &[7][..]),
        ("TOWN city", &[7]),
        ("city town", &[]),
        ("i", &[]),
        ("cityscape", &[9]),
    ] {
        assert_eq!(ids(Lexeme, query, Meaning), found, "{query}");
    }
    assert_eq!(ids(Root, "ܒܒ", Exact), [3]);
    assert_eq!(ids(Root, "bb", CalCode), [3]);
    assert!(index.search(Lexeme, ", ", Meaning, 0, 20).is_err());
    assert!(index.search(Word, "city", Meaning, 0, 20).is_err());
    assert!(!index.missing_tables().contains(&"glosses"));
    assert!(index.missing_tables().contains(&"stems"));
}

#[test]
fn missing_optional_tables_are_errors_not_empty_results() {
    let index = load(WORDS, LEXEMES).unwrap();
    for (kind, query, mode) in [
        (RecordKind::Lexeme, "city", MatchMode::Meaning),
        (RecordKind::Root, "bb", MatchMode::CalCode),
    ] {
        let message = index.search(kind, query, mode, 0, 5).unwrap_err();
        assert!(message.to_string().contains(".jsonl.gz"), "{message}");
    }
    assert!(
        index
            .details(RecordKind::Lexeme, 7)
            .unwrap()
            .get("meanings")
            .is_none()
    );
    let dangling = "{\"id\":1,\"lexeme_id\":99,\"meaning\":\"x\"}\n";
    for table in ["glosses", "etymologies"] {
        let mut index = load(WORDS, LEXEMES).unwrap();
        assert!(index.load_optional(table, Cursor::new(dangling)).is_err());
    }
    let mut index = load(
        WORDS,
        &LEXEMES.replace(r#""root_id":null"#, r#""root_id":3"#),
    )
    .unwrap();
    assert!(
        index
            .load_optional("roots", Cursor::new("{\"id\":4}\n"))
            .is_err()
    );
}

#[test]
fn optional_tables_are_checked_against_the_manifest() {
    let (folder, words, lexemes) = release();
    let glosses = gzip(GLOSSES);
    folder.write("glosses.jsonl.gz", &glosses);
    let mut listed = files("/releases/v0.0", &words, &lexemes);
    let write = |listed: &serde_json::Value| {
        folder.write(
            "release.json",
            serde_json::json!({ "files": listed })
                .to_string()
                .as_bytes(),
        )
    };
    write(&listed);
    assert!(failure(&folder.0).contains("does not list glosses.jsonl.gz"));
    let entry = |rows, sha: String| serde_json::json!({"path": "/releases/v0.0/glosses.jsonl.gz", "rows": rows, "bytes": glosses.len(), "sha256": sha});
    listed.as_array_mut().unwrap().push(entry(3, "00".into()));
    write(&listed);
    assert!(failure(&folder.0).contains("SHA-256"));
    *listed.as_array_mut().unwrap().last_mut().unwrap() = entry(4, sha(&glosses));
    write(&listed);
    assert!(failure(&folder.0).contains("number of rows"));
    *listed.as_array_mut().unwrap().last_mut().unwrap() = entry(3, sha(&glosses));
    write(&listed);
    let release = open_release(&folder.0).unwrap();
    assert_eq!(
        release
            .index
            .search(RecordKind::Lexeme, "town", MatchMode::Meaning, 0, 5)
            .unwrap()
            .ids,
        [7]
    );
}

#[test]
fn links_name_their_evidence_and_stay_candidates() {
    use simtho_mcp::sedra_match::{CalEntry, links};
    let lexemes = r#"{"id":1,"syriac":"ܡܕܝܢܬܐ","transliteration_cal":"mdynt)","category_type_id":4}
{"id":2,"syriac":"ܡܕܝܢܬܐ","transliteration_cal":"mdynt)","category_type_id":5}
{"id":3,"syriac":"ܡܕܝܢܬܜܐ","transliteration_cal":"mdynt)"}
{"id":4,"syriac":"ܟܬܒ","transliteration_cal":"ktb"}
{"id":5,"syriac":"ܡܕܝܢܬܐ","transliteration_cal":"mdynt)"}
{"id":6,"syriac":"ܡܕܝܢܬܐ","transliteration_cal":"mdynt)"}
"#;
    let mut index = load("{\"id\":9,\"lexeme_id\":1}\n", lexemes).unwrap();
    for (table, body) in [
        (
            "glosses",
            r#"{"id":1,"lexeme_id":1,"language_id":10,"meaning":"town, <i>cities</i>"}
{"id":2,"lexeme_id":2,"language_id":10,"meaning":"towns"}
{"id":3,"lexeme_id":4,"language_id":10,"meaning":"writing"}
{"id":4,"lexeme_id":5,"language_id":5,"meaning":"town"}
{"id":5,"lexeme_id":6,"language_id":10,"meaning":"a kind of town"}
"#,
        ),
        ("languages", "{\"id\":10,\"name\":\"English\"}\n"),
        (
            "category_types",
            "{\"id\":4,\"name\":\"noun\"}\n{\"id\":5,\"name\":\"verb\"}\n",
        ),
    ] {
        index.load_optional(table, Cursor::new(body)).unwrap();
    }
    let find = |key, headwords: &[&str], part_of_speech, gloss| {
        let headwords: Vec<_> = headwords.iter().map(|h| h.to_string()).collect();
        let entry = CalEntry {
            lemma_key: key,
            headwords: &headwords,
            part_of_speech,
            gloss,
        };
        links(&index, &entry).map(|found| found.links)
    };
    let brief = |found: &[serde_json::Value]| -> Vec<(String, String)> {
        let text = |v: &serde_json::Value| v.as_str().unwrap().to_owned();
        found
            .iter()
            .map(|link| (text(&link["to"]["id"]), text(&link["strength"])))
            .collect()
    };
    let expect = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    };
    let found = find(
        "mdynh N",
        &["mdynh", "mdyntˀ"],
        Some("n.f."),
        Some("a kind of town"),
    )
    .unwrap();
    // 3 has a letter its code leaves out; 5 has no English meaning; 2 is another part of speech.
    assert_eq!(
        brief(&found),
        expect(&[
            ("1", "strong"),
            ("6", "strong"),
            ("2", "weak"),
            ("5", "weak")
        ])
    );
    assert_eq!(found[0]["shared_words"], serde_json::json!(["town"]));
    assert_eq!(found[0]["evidence"].as_array().unwrap().len(), 3);
    assert_eq!(found[2]["conflicts"], serde_json::json!(["part_of_speech"]));
    assert!(found.iter().all(|link| link["status"] == "candidate"));
    // Without a gloss nothing can be strong. A verb's root is in capitals.
    let verb = find("ktb V", &["KTB"], Some("vb. a/u"), None).unwrap();
    assert_eq!(brief(&verb), expect(&[("4", "weak")]));
    assert!(find("gmr V", &["GMR"], None, None).unwrap().is_empty());
    // One readable headword is enough; the others are reported.
    let headwords = ["mdynh".to_owned(), "mdynh/mdyntˀ".to_owned()];
    let entry = CalEntry {
        lemma_key: "mdynh N",
        headwords: &headwords,
        part_of_speech: None,
        gloss: None,
    };
    let found = links(&index, &entry).unwrap();
    assert_eq!(found.ignored_headwords, headwords[1..]);
    // A vocalized form or a lemma key is an error, not an empty result.
    for bad in ["malkā", "mdynh N", ""] {
        assert!(find("x N", &[bad], None, None).is_err(), "{bad}");
    }
}
