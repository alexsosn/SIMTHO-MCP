//! Candidate fullref contract from Sketch Engine's published OpenAPI schema.
//! The SIMTHO deployment must be verified before wiring this into a live tool.
use crate::bonito::{DecodeError, REPORTED_CORPUS};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const FULLREF_URL: &str = "https://simtho.bethmardutho.org/bonito-free/run.cgi/fullref";
pub const MAX_METADATA_BYTES: usize = 64 * 1024;
const MAX_FIELDS: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataRequest {
    pub token_position: u64,
    pub expected_document_id: String,
}

impl MetadataRequest {
    pub fn new(token_position: u64, expected_document_id: String) -> Result<Self, &'static str> {
        if expected_document_id.trim().is_empty()
            || expected_document_id.chars().count() > 256
            || expected_document_id.chars().any(char::is_control)
        {
            return Err("Supply the unambiguous document ID returned by concordance.");
        }
        Ok(Self {
            token_position,
            expected_document_id,
        })
    }

    pub fn query_parameters(&self) -> Vec<(&'static str, String)> {
        vec![
            ("corpname", REPORTED_CORPUS.into()),
            ("pos", self.token_position.to_string()),
        ]
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ReferenceField {
    pub name: String,
    pub id: String,
    pub val: String,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Position {
    Number(u64),
    Text(String),
}

impl Position {
    fn number(&self) -> Option<u64> {
        match self {
            Self::Number(n) => Some(*n),
            Self::Text(s) => s.parse().ok(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct Echo {
    corpname: String,
    pos: Position,
}

#[derive(Debug, Deserialize)]
struct Wire {
    #[serde(rename = "Refs")]
    refs: Vec<ReferenceField>,
    request: Echo,
    api_version: Option<String>,
    manatee_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HitMetadata {
    pub corpus: &'static str,
    pub token_position: u64,
    pub document_id: String,
    pub fields: Vec<ReferenceField>,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    /// Corpus metadata is not an independently checked bibliography.
    pub bibliography_verified: bool,
}

pub fn decode_fullref(request: &MetadataRequest, bytes: &[u8]) -> Result<HitMetadata, DecodeError> {
    if bytes.len() > MAX_METADATA_BYTES {
        return Err(DecodeError::Oversized);
    }
    let json: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if json.get("error").is_some_and(|v| !v.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let wire: Wire = serde_json::from_value(json).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if wire.request.corpname != REPORTED_CORPUS
        || wire.request.pos.number() != Some(request.token_position)
    {
        return Err(DecodeError::Contradictory);
    }
    if wire.refs.len() > MAX_FIELDS {
        return Err(DecodeError::Oversized);
    }
    // A reference response may report many attributes. Require explicit
    // agreement with the source ID before attaching it to a search hit.
    let mut ids = wire.refs.iter().filter(|field| field.id == "doc.id");
    if ids.next().map(|field| field.val.as_str()) != Some(request.expected_document_id.as_str())
        || ids.next().is_some()
    {
        return Err(DecodeError::Contradictory);
    }
    if wire.refs.iter().any(|field| {
        field.id == "#" && field.val.parse::<u64>().ok() != Some(request.token_position)
    }) {
        return Err(DecodeError::Contradictory);
    }
    Ok(HitMetadata {
        corpus: REPORTED_CORPUS,
        token_position: request.token_position,
        document_id: request.expected_document_id.clone(),
        fields: wire.refs,
        api_version: wire.api_version,
        manatee_version: wire.manatee_version,
        bibliography_verified: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn request() -> MetadataRequest {
        MetadataRequest::new(42, "SYNTHETIC".into()).unwrap()
    }

    fn fixture() -> Value {
        json!({
            "Refs": [
                {"id": "#", "name": "Token number", "val": "42"},
                {"id": "doc.id", "name": "ID", "val": "SYNTHETIC"},
                {"id": "doc.Author", "name": "Author", "val": "Synthetic author"},
                {"id": "doc.Example", "name": "Unknown field", "val": "===NONE==="}
            ],
            "api_version": "synthetic",
            "request": {"corpname": "simthoV4", "pos": "42"}
        })
    }

    fn decode(value: &Value) -> Result<HitMetadata, DecodeError> {
        decode_fullref(&request(), &serde_json::to_vec(value).unwrap())
    }

    #[test]
    fn preserves_provider_fields_without_bibliographic_inference() {
        let response = decode(&fixture()).unwrap();
        assert_eq!(response.document_id, "SYNTHETIC");
        assert_eq!(response.token_position, 42);
        assert_eq!(response.fields[2].val, "Synthetic author");
        assert_eq!(response.fields[3].val, "===NONE===");
        assert!(!response.bibliography_verified);
    }

    #[test]
    fn rejects_wrong_corpus_position_or_document() {
        for (field, value) in [("corpname", json!("other")), ("pos", json!(43))] {
            let mut body = fixture();
            body["request"][field] = value;
            assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        }
        let mut body = fixture();
        body["Refs"][1]["val"] = json!("OTHER");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        body["Refs"].as_array_mut().unwrap().remove(1);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        let duplicate = body["Refs"][1].clone();
        body["Refs"].as_array_mut().unwrap().push(duplicate);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
    }

    #[test]
    fn errors_and_oversized_data_are_not_metadata() {
        assert_eq!(
            decode(&json!({"error": "unavailable"})).unwrap_err(),
            DecodeError::UpstreamError
        );
        assert_eq!(
            decode_fullref(&request(), &vec![0; MAX_METADATA_BYTES + 1]).unwrap_err(),
            DecodeError::Oversized
        );
        let mut body = fixture();
        body["Refs"][0]["val"] = json!("43");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
    }

    #[test]
    fn request_is_position_scoped() {
        assert_eq!(
            request().query_parameters(),
            vec![("corpname", "simthoV4".into()), ("pos", "42".into())]
        );
        assert!(MetadataRequest::new(42, "".into()).is_err());
        assert!(MetadataRequest::new(42, "x\n".into()).is_err());
    }
}
