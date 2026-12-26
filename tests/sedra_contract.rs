//! Synthetic contract tests adapted from Agora's MIT SEDRA runtime tests.
use serde_json::json;
use simtho_mcp::bonito::DecodeError;
use simtho_mcp::sedra::{MAX_SEDRA_BYTES, SedraRequest, decode_sedra};

#[test]
fn preserves_spelling_and_encodes_one_path_segment() {
    let request = SedraRequest::word(" ܐܒܪܐ ").unwrap();
    assert_eq!(
        request.source_url().unwrap().as_str(),
        "https://sedra.bethmardutho.org/api/word/%DC%90%DC%92%DC%AA%DC%90.json"
    );
    let marked = SedraRequest::word("ܐܰܒܳܪܳܐ").unwrap();
    assert_eq!(
        marked.source_url().unwrap().as_str(),
        "https://sedra.bethmardutho.org/api/word/%DC%90%DC%B0%DC%92%DC%B3%DC%AA%DC%B3%DC%90.json"
    );
    assert_eq!(
        SedraRequest::word("30862")
            .unwrap()
            .source_url()
            .unwrap()
            .as_str(),
        "https://sedra.bethmardutho.org/api/word/30862.json"
    );
    assert_eq!(
        SedraRequest::lexeme(42)
            .unwrap()
            .source_url()
            .unwrap()
            .as_str(),
        "https://sedra.bethmardutho.org/api/lexeme/42.json"
    );
}

#[test]
fn rejects_empty_unsafe_and_invalid_ids() {
    for invalid in [
        "",
        " ",
        "0",
        "-1",
        "abc",
        "ܐ/ܒ",
        "ܐ?x",
        "ܐ#x",
        "..",
        "ܰ",
        "ܐ ܒ",
        "18446744073709551616",
    ] {
        assert!(SedraRequest::word(invalid).is_err(), "{invalid:?}");
    }
    assert!(SedraRequest::lexeme(0).is_err());
    assert!(SedraRequest::word(&"ܐ".repeat(257)).is_err());
}

#[test]
fn keeps_raw_candidates_and_unknown_fields() {
    let request = SedraRequest::word("ܐܒܪܐ").unwrap();
    let payload = json!([
        {"word": {"id": 42}, "lexeme": {"id": 1}, "syriac": "ܐܰܒܪܐ", "extra": {"x": null}},
        {"word": {"id": 43}, "lexeme": {"id": 2}, "syriac": "ܐܒܪܐ"}
    ]);
    assert_eq!(
        decode_sedra(&request, payload.to_string().as_bytes()).unwrap(),
        payload
    );
    let request = SedraRequest::lexeme(42).unwrap();
    // Observed container and nested ID shape; values are synthetic.
    let lexeme = json!([{
        "lexeme": {"id": 42}, "syriac": "ܐܒܪܐ",
        "root": {"id": 7}, "glosses": {"English": ["SYNTHETIC"]},
        "words": [], "category": "noun", "etymologies": {}, "unknown": [1, null]
    }]);
    assert_eq!(
        decode_sedra(&request, lexeme.to_string().as_bytes()).unwrap(),
        lexeme
    );
    assert_eq!(decode_sedra(&request, b"[]").unwrap(), json!([]));
}

#[test]
fn rejects_mismatched_ids_and_duplicate_id_records() {
    let word = SedraRequest::word("100").unwrap();
    let lexeme = SedraRequest::lexeme(42).unwrap();
    let record = json!({"word": {"id": 101}, "lexeme": {"id": 43}, "syriac": "ܐܒܪܐ"});
    let payload = json!([record]);
    for request in [&word, &lexeme] {
        assert_eq!(
            decode_sedra(request, payload.to_string().as_bytes()),
            Err(DecodeError::Contradictory)
        );
    }
    let record = json!({"word": {"id": 100}, "lexeme": {"id": 42}, "syriac": "ܐܒܪܐ"});
    let single = json!([record]);
    for request in [&word, &lexeme] {
        assert_eq!(
            decode_sedra(request, single.to_string().as_bytes()).unwrap(),
            single
        );
    }
    let payload = json!([record, record]);
    for request in [&word, &lexeme] {
        assert_eq!(
            decode_sedra(request, payload.to_string().as_bytes()),
            Err(DecodeError::Contradictory)
        );
    }
}

#[test]
fn malformed_or_error_payload_is_not_an_empty_result() {
    let request = SedraRequest::word("ܐܒܪܐ").unwrap();
    for invalid in [
        b"not-json".as_slice(),
        b"null",
        b"42",
        b"true",
        b"[] trailing",
        b"{}",
        b"[{}]",
        br#"[{"word":{"id":100},"lexeme":{"id":0},"syriac":"x"}]"#,
        br#"[{"word":{"id":100},"lexeme":{"id":1},"syriac":null}]"#,
        r#"[{"word":{"id":100},"syriac":"ܐ"}]"#.as_bytes(),
        r#"[{"word":{"id":100},"lexeme":{"id":0},"syriac":"ܐ"}]"#.as_bytes(),
    ] {
        assert_eq!(
            decode_sedra(&request, invalid),
            Err(DecodeError::InvalidJsonOrShape)
        );
    }
    for invalid in [
        br#"{"error":"synthetic"}"#.as_slice(),
        br#"[{"error":"synthetic"}]"#,
    ] {
        assert_eq!(
            decode_sedra(&request, invalid),
            Err(DecodeError::UpstreamError)
        );
    }
}

#[test]
fn oversized_response_is_rejected_not_truncated() {
    let request = SedraRequest::lexeme(42).unwrap();
    assert_eq!(
        decode_sedra(&request, &vec![b' '; MAX_SEDRA_BYTES + 1]),
        Err(DecodeError::Oversized)
    );
}

#[test]
fn rejects_records_without_a_syriac_letter_on_both_routes() {
    for invalid in ["N/A", "123", "ܰ", "   "] {
        let payload = json!([{"word":{"id":100},"lexeme":{"id":1},"syriac":invalid}]);
        for request in [
            SedraRequest::word("100").unwrap(),
            SedraRequest::lexeme(1).unwrap(),
        ] {
            assert_eq!(
                decode_sedra(&request, payload.to_string().as_bytes()),
                Err(DecodeError::InvalidJsonOrShape)
            );
        }
    }
}

#[test]
fn a_root_has_its_own_id_and_a_list_of_lexemes() {
    let request = SedraRequest::root(5).unwrap();
    assert_eq!(
        request.source_url().unwrap().as_str(),
        "https://sedra.bethmardutho.org/api/root/5.json"
    );
    assert!(SedraRequest::root(0).is_err());
    // Shape observed on 2026-12-26; values are synthetic.
    let root = json!([{"id": 5, "syriac": "ܐܒ", "lexemes": ["https://example.invalid/7.json"]}]);
    assert_eq!(
        decode_sedra(&request, root.to_string().as_bytes()).unwrap(),
        root
    );
    assert_eq!(decode_sedra(&request, b"[]").unwrap(), json!([]));
    let other = json!([{"id": 6, "syriac": "ܐܒ", "lexemes": []}]);
    assert_eq!(
        decode_sedra(&request, other.to_string().as_bytes()),
        Err(DecodeError::Contradictory)
    );
    for invalid in [
        json!([{"syriac": "ܐܒ", "lexemes": []}]),
        json!([{"id": 5, "lexemes": []}]),
        json!([{"id": 5, "syriac": "ܐܒ"}]),
        json!([{"lexeme": {"id": 5}, "syriac": "ܐܒ"}]),
    ] {
        assert_eq!(
            decode_sedra(&request, invalid.to_string().as_bytes()),
            Err(DecodeError::InvalidJsonOrShape)
        );
    }
}
