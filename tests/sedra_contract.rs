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
    let payload = json!([{"id": 42, "syriac": "ܐܰ", "extra": {"x": null}}, {"id": 43}]);
    assert_eq!(
        decode_sedra(payload.to_string().as_bytes()).unwrap(),
        payload
    );
    let lexeme = json!({"id": 42, "unknown": [1, null]});
    assert_eq!(decode_sedra(lexeme.to_string().as_bytes()).unwrap(), lexeme);
    assert_eq!(decode_sedra(b"[]").unwrap(), json!([]));
}

#[test]
fn malformed_or_error_payload_is_not_an_empty_result() {
    for invalid in [
        b"not-json".as_slice(),
        b"null",
        b"42",
        b"true",
        b"[] trailing",
    ] {
        assert_eq!(decode_sedra(invalid), Err(DecodeError::InvalidJsonOrShape));
    }
    assert_eq!(
        decode_sedra(br#"{"error":"synthetic"}"#),
        Err(DecodeError::UpstreamError)
    );
}

#[test]
fn oversized_response_is_rejected_not_truncated() {
    assert_eq!(
        decode_sedra(&vec![b' '; MAX_SEDRA_BYTES + 1]),
        Err(DecodeError::Oversized)
    );
}
