//! Extended context by an existing corpus position, based on the observed
//! SIMTHO widectx response. No document-boundary assertion or link following.
use crate::bonito::{DecodeError, Segment};
use crate::corpus::CorpusId;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const CONTEXT_URL: &str = "https://simtho.bethmardutho.org/bonito-free/run.cgi/widectx";
pub const MAX_CONTEXT_BYTES: usize = 64 * 1024;
const MAX_CONTEXT_TOKENS: u32 = 50;
const MAX_HIT_LENGTH: u32 = 12;
const MAX_SEGMENTS: usize = 512;
const MAX_CONTEXT_CHARS: usize = 8192;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextRequest {
    corpus: CorpusId,
    token_position: u64,
    hit_length: u32,
    left_tokens: u32,
    right_tokens: u32,
}

impl ContextRequest {
    pub fn new(
        token_position: u64,
        hit_length: u32,
        left_tokens: u32,
        right_tokens: u32,
    ) -> Result<Self, &'static str> {
        if !(1..=MAX_HIT_LENGTH).contains(&hit_length)
            || left_tokens > MAX_CONTEXT_TOKENS
            || right_tokens > MAX_CONTEXT_TOKENS
            || left_tokens + right_tokens == 0
            || token_position.checked_add(u64::from(hit_length)).is_none()
        {
            return Err(
                "Context requires hit_length 1–12, 0–50 tokens per side and at least one context token.",
            );
        }
        Ok(Self {
            corpus: CorpusId::V4,
            token_position,
            hit_length,
            left_tokens,
            right_tokens,
        })
    }

    pub fn corpus(&self) -> CorpusId {
        self.corpus
    }

    pub fn with_corpus(mut self, corpus: CorpusId) -> Result<Self, &'static str> {
        self.corpus = corpus;
        Ok(self)
    }

    pub fn query_parameters(&self) -> Vec<(&'static str, String)> {
        vec![
            ("corpname", self.corpus.name().into()),
            ("pos", self.token_position.to_string()),
            ("hitlen", self.hit_length.to_string()),
            ("detail_left_ctx", self.left_tokens.to_string()),
            ("detail_right_ctx", self.right_tokens.to_string()),
            ("structs", "s,g".into()),
        ]
    }
}

#[derive(Debug, Deserialize)]
struct Wire {
    content: Vec<Segment>,
    pos: u64,
    request: Value,
    maxcontext: Option<u64>,
    righttoleft: Option<bool>,
    api_version: Option<String>,
    manatee_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ExtendedContext {
    pub corpus: &'static str,
    pub token_position: u64,
    pub hit_length: u32,
    pub requested_left_tokens: u32,
    pub requested_right_tokens: u32,
    pub segments: Vec<Segment>,
    pub reported_maxcontext: Option<u64>,
    pub right_to_left: Option<bool>,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    pub document_boundary_verified: bool,
    pub scope: &'static str,
}

pub fn decode_context(
    request: &ContextRequest,
    bytes: &[u8],
) -> Result<ExtendedContext, DecodeError> {
    if bytes.len() > MAX_CONTEXT_BYTES {
        return Err(DecodeError::Oversized);
    }
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if raw.get("error").is_some_and(|value| !value.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let wire: Wire = serde_json::from_value(raw).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if wire.pos != request.token_position
        || !request.query_parameters().iter().all(|(key, value)| {
            wire.request.get(*key).is_some_and(|actual| {
                actual.as_str() == Some(value.as_str())
                    || actual.as_u64().is_some_and(|n| n.to_string() == *value)
            })
        })
    {
        return Err(DecodeError::Contradictory);
    }
    if wire.content.len() > MAX_SEGMENTS
        || wire
            .content
            .iter()
            .map(|segment| segment.text.chars().count())
            .sum::<usize>()
            > MAX_CONTEXT_CHARS
    {
        return Err(DecodeError::Oversized);
    }
    if !wire
        .content
        .iter()
        .any(|segment| segment.class.as_deref() == Some("coll") && !segment.text.trim().is_empty())
    {
        return Err(DecodeError::Contradictory);
    }
    Ok(ExtendedContext {
        corpus: request.corpus().name(),
        token_position: wire.pos,
        hit_length: request.hit_length,
        requested_left_tokens: request.left_tokens,
        requested_right_tokens: request.right_tokens,
        segments: wire.content,
        reported_maxcontext: wire.maxcontext,
        right_to_left: wire.righttoleft,
        api_version: wire.api_version,
        manatee_version: wire.manatee_version,
        document_boundary_verified: false,
        scope: "Position-anchored context from SIMTHO; coll marks the highlighted hit. Requested token widths are not independently counted. Document identity and surrounding document boundaries are not established by widectx; use concordance and fullref for source attribution. Do not cite the whole window as a single verified passage.",
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn request() -> ContextRequest {
        ContextRequest::new(42, 1, 25, 25).unwrap()
    }

    fn fixture() -> Value {
        serde_json::from_slice(include_bytes!("../tests/fixtures/synthetic_context.json")).unwrap()
    }

    fn decode(value: &Value) -> Result<ExtendedContext, DecodeError> {
        decode_context(&request(), &serde_json::to_vec(value).unwrap())
    }

    #[test]
    fn preserves_highlight_and_exact_segments_without_attribution() {
        let response = decode(&fixture()).unwrap();
        assert_eq!(response.token_position, 42);
        assert_eq!(response.requested_left_tokens, 25);
        assert_eq!(response.segments[0].text, " ܐ ");
        assert_eq!(response.segments[1].text, "ܡܠܟ̈ܐ");
        assert_eq!(response.segments[1].class.as_deref(), Some("coll"));
        assert_eq!(response.segments[2].text, " ܒ ");
        assert!(!response.document_boundary_verified);
        assert_eq!(response.right_to_left, Some(true));
        let serialized = serde_json::to_value(response).unwrap();
        assert!(serialized.get("leftlink").is_none());
        assert!(serialized.get("rightlink").is_none());
        assert!(serialized.get("wrapdetail").is_none());
        assert!(serialized.get("document_id").is_none());
    }

    #[test]
    fn rejects_wrong_anchor_or_width() {
        for (field, value) in [
            ("corpname", json!("other")),
            ("pos", json!("43")),
            ("hitlen", json!("2")),
            ("detail_left_ctx", json!("50")),
            ("detail_right_ctx", json!("50")),
            ("structs", json!("doc")),
        ] {
            let mut body = fixture();
            body["request"][field] = value;
            assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        }
        let mut body = fixture();
        body["pos"] = json!(43);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
    }

    #[test]
    fn missing_highlight_and_errors_fail_closed() {
        let mut body = fixture();
        body["content"][1]["class"] = json!("");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        assert_eq!(
            decode(&json!({"error": "unavailable"})).unwrap_err(),
            DecodeError::UpstreamError
        );
    }

    #[test]
    fn bounds_requests_and_response() {
        assert!(ContextRequest::new(42, 0, 25, 25).is_err());
        assert!(ContextRequest::new(42, 13, 25, 25).is_err());
        assert!(ContextRequest::new(42, 1, 51, 25).is_err());
        assert!(ContextRequest::new(42, 1, 0, 0).is_err());
        assert!(ContextRequest::new(u64::MAX, 1, 25, 25).is_err());
        assert!(ContextRequest::new(0, 1, 0, 50).is_ok());
        assert_eq!(
            decode_context(&request(), &vec![0; MAX_CONTEXT_BYTES + 1]).unwrap_err(),
            DecodeError::Oversized
        );
        let mut body = fixture();
        body["content"][0]["str"] = json!("x".repeat(MAX_CONTEXT_CHARS + 1));
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Oversized);
    }
}
