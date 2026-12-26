//! SEDRA IV-compatible JSON API (currently backed by SEDRA V).
//! Port of the lookup contract from Agora's MIT SEDRA client.
//! Copyright (c) 2026 Alex Sosnovshchenko; see the repository MIT license.
use crate::bonito::DecodeError;
use reqwest::Url;
use serde_json::Value;

pub const SEDRA_BASE: &str = "https://sedra.bethmardutho.org/api/";
pub const MAX_SEDRA_BYTES: usize = 1024 * 1024;

#[derive(Debug)]
pub struct SedraRequest {
    kind: &'static str,
    identifier: String,
}

impl SedraRequest {
    pub fn word(query: &str) -> Result<Self, &'static str> {
        let query = query.trim();
        if query.is_empty() || query.chars().count() > 256 {
            return Err(
                "Supply a nonempty Syriac spelling or positive decimal word ID (max 256 characters).",
            );
        }
        if query.bytes().all(|b| b.is_ascii_digit()) {
            if !query.parse::<u64>().is_ok_and(|id| id > 0) {
                return Err("SEDRA word ID must be a positive integer.");
            }
        } else if !query.chars().any(is_syriac_letter)
            || !query.chars().all(|c| {
                is_syriac_letter(c)
                    || matches!(c, '\u{0711}' | '\u{0730}'..='\u{074a}' | '\u{0300}'..='\u{036f}')
            })
        {
            return Err(
                "Supply one Syriac spelling (letters and combining marks) or a positive decimal word ID.",
            );
        }
        Ok(Self {
            kind: "word",
            identifier: query.to_owned(),
        })
    }

    pub fn lexeme(id: u64) -> Result<Self, &'static str> {
        if id == 0 {
            return Err("SEDRA lexeme ID must be a positive integer.");
        }
        Ok(Self {
            kind: "lexeme",
            identifier: id.to_string(),
        })
    }

    pub fn root(id: u64) -> Result<Self, &'static str> {
        if id == 0 {
            return Err("SEDRA root ID must be a positive integer.");
        }
        Ok(Self {
            kind: "root",
            identifier: id.to_string(),
        })
    }

    pub fn source_url(&self) -> Result<Url, &'static str> {
        self.url(SEDRA_BASE)
    }

    pub(crate) fn url(&self, base: &str) -> Result<Url, &'static str> {
        let mut url = Url::parse(base).map_err(|_| "Invalid SEDRA endpoint configuration.")?;
        url.path_segments_mut()
            .map_err(|_| "Invalid SEDRA endpoint configuration.")?
            .pop_if_empty()
            .push(self.kind)
            .push(&format!("{}.json", self.identifier));
        Ok(url)
    }
}

fn is_syriac_letter(c: char) -> bool {
    matches!(
        c,
        '\u{0710}' | '\u{0712}'..='\u{072f}' | '\u{074d}'..='\u{074f}' | '\u{0860}'..='\u{086a}'
    )
}

/// Validate the observed array envelope and core identity before exposing
/// unchanged JSON. An explicit empty array stays empty; it is not evidence
/// of absence from the lexicon or corpus. No spelling normalization.
pub fn decode_sedra(request: &SedraRequest, bytes: &[u8]) -> Result<Value, DecodeError> {
    if bytes.len() > MAX_SEDRA_BYTES {
        return Err(DecodeError::Oversized);
    }
    let payload: Value =
        serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if payload.get("error").is_some_and(|value| !value.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let records = payload.as_array().ok_or(DecodeError::InvalidJsonOrShape)?;
    let requested_id = request.identifier.parse::<u64>().ok();
    for record in records {
        if record.get("error").is_some_and(|value| !value.is_null()) {
            return Err(DecodeError::UpstreamError);
        }
        if !record
            .get("syriac")
            .and_then(Value::as_str)
            .is_some_and(|text| text.chars().any(is_syriac_letter))
        {
            return Err(DecodeError::InvalidJsonOrShape);
        }
        let identity = if request.kind == "root" {
            // A root has its own `id` and links to its lexemes.
            if !record.get("lexemes").is_some_and(Value::is_array) {
                return Err(DecodeError::InvalidJsonOrShape);
            }
            positive_id(record)?
        } else {
            let lexeme_id = reference_id(record, "lexeme")?;
            if request.kind == "word" {
                reference_id(record, "word")?
            } else {
                lexeme_id
            }
        };
        if requested_id.is_some_and(|id| id != identity) {
            return Err(DecodeError::Contradictory);
        }
    }
    if requested_id.is_some() && records.len() > 1 {
        return Err(DecodeError::Contradictory);
    }
    Ok(payload)
}

fn reference_id(record: &Value, key: &str) -> Result<u64, DecodeError> {
    positive_id(record.get(key).ok_or(DecodeError::InvalidJsonOrShape)?)
}

fn positive_id(object: &Value) -> Result<u64, DecodeError> {
    object
        .get("id")
        .and_then(Value::as_u64)
        .filter(|id| *id > 0)
        .ok_or(DecodeError::InvalidJsonOrShape)
}
