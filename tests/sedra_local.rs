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
