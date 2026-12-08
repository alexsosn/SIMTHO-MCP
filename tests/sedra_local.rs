use simtho_mcp::sedra_local::{LocalIndex, MatchMode};
use std::io::Cursor;

const LEXEMES: &str = r#"{"id":7,"syriac":"ܒ","root_id":null}
{"id":8,"syriac":null}
"#;
const WORDS: &str = r#"{"id":20,"lexeme_id":7,"syriac":"ܒ","syr_key":"ܒ","syriac_vocalized_east":"ܒܵ","syriac_vocalized_west":"ܒܰ"}
{"id":10,"lexeme_id":8,"syriac":"ܒ","syr_key":"ܒ","syriac_vocalized_east":"ܒܵ"}
{"id":30,"lexeme_id":7,"syriac":null,"syr_key":null}
"#;

fn load(words: &str, lexemes: &str) -> anyhow::Result<LocalIndex> {
    LocalIndex::load(Cursor::new(words), Cursor::new(lexemes))
}

#[test]
fn lookup_preserves_raw_rows_and_orders_ambiguous_ids() {
    let index = load(WORDS, LEXEMES).unwrap();
    assert_eq!(index.word(30).unwrap()["syriac"], serde_json::Value::Null);
    assert_eq!(index.lexeme(7).unwrap()["root_id"], serde_json::Value::Null);
    assert!(index.word(999).is_none());
    let page = index.search("ܒܵ", MatchMode::Exact, 0, 1).unwrap();
    assert_eq!(page.total, 2);
    assert_eq!(page.ids, vec![10]);
    assert_eq!(index.search("ܒܵ", MatchMode::Exact, 1, 1).unwrap().ids, vec![20]);
    assert_eq!(index.search("ܒ", MatchMode::ProviderKey, 0, 20).unwrap().ids, vec![10, 20]);
    assert_eq!(index.search("ܒܵ", MatchMode::ProviderKey, 0, 20).unwrap().total, 0);
    assert!(index.search("", MatchMode::Exact, 0, 20).is_err());
    assert!(index.search("ܒ", MatchMode::Exact, 0, 0).is_err());
    assert!(index.search("ܒ", MatchMode::Exact, 0, 51).is_err());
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
