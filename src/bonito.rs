//! Candidate Bonito view contract based on public API documentation.
//! Not a live client. The SIMTHO deployment has not been verified.
use crate::query::{QueryInput, QueryKind, preview};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MAX_RESPONSE_BYTES: usize = 512 * 1024;
pub const MAX_PAGE_SIZE: u32 = 20;
pub const MAX_PAGE: u32 = 100;
pub const REPORTED_CORPUS: &str = "simthoV4";
pub const REPORTED_VERSION: &str = "1.0";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewRequest {
    cql: String,
    page: u32,
    page_size: u32,
}

impl ViewRequest {
    pub fn new(cql: String, page: u32, page_size: u32) -> Result<Self, &'static str> {
        if !(1..=MAX_PAGE).contains(&page) || !(1..=MAX_PAGE_SIZE).contains(&page_size) {
            return Err("Page or page size outside offline contract bounds.");
        }
        let cql = preview(&QueryInput {
            kind: QueryKind::Cql,
            text: cql,
        })?;
        Ok(Self {
            cql,
            page,
            page_size,
        })
    }

    /// Unencoded parameter pairs for the documented generic view method.
    /// A future HTTP client must URL-encode them and verify the endpoint first.
    pub fn parameters(&self) -> Vec<(&'static str, String)> {
        vec![
            ("corpname", REPORTED_CORPUS.into()),
            ("q", format!("q{}", self.cql)),
            ("format", "json".into()),
            ("asyn", "0".into()),
            ("fromp", self.page.to_string()),
            ("pagesize", self.page_size.to_string()),
            ("attrs", "word".into()),
            ("ctxattrs", "word".into()),
            ("kwicleftctx", "-8".into()),
            ("kwicrightctx", "8".into()),
            ("viewmode", "kwic".into()),
            ("refs", "doc.id,doc.Author,doc.Period".into()),
        ]
    }
}

#[derive(Deserialize)]
struct WireSegment {
    #[serde(rename = "str")]
    text: Option<String>,
    strc: Option<String>,
    class: Option<String>,
    coll: Option<u64>,
    attr: Option<String>,
}

impl TryFrom<WireSegment> for Segment {
    type Error = &'static str;

    fn try_from(wire: WireSegment) -> Result<Self, Self::Error> {
        if wire.text.is_none() && wire.strc.is_none() {
            return Err("a segment has neither text nor a structure mark");
        }
        Ok(Self {
            text: wire.text.unwrap_or_default(),
            structure: wire.strc,
            class: wire.class,
            coll: wire.coll,
            attr: wire.attr,
        })
    }
}

/// A piece of text, or a structure mark such as `</s><s>` between two sentences.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(try_from = "WireSegment")]
pub struct Segment {
    #[serde(rename = "str")]
    pub text: String,
    #[serde(rename = "strc", skip_serializing_if = "Option::is_none")]
    pub structure: Option<String>,
    pub class: Option<String>,
    pub coll: Option<u64>,
    /// Raw provider-rendered lexical attributes, not a parsed morphological analysis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attr: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Hit {
    /// Text before the match in reading order. Absent when the provider reports no direction.
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// The matched text.
    #[serde(
        rename = "match",
        skip_deserializing,
        skip_serializing_if = "Option::is_none"
    )]
    pub matched: Option<String>,
    /// Text after the match in reading order.
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// The provider's own fields name sides of the page: in right-to-left text `Left` follows
    /// the match and `Right` precedes it.
    #[serde(rename = "Left")]
    pub left: Vec<Segment>,
    #[serde(rename = "Kwic")]
    pub kwic: Vec<Segment>,
    #[serde(rename = "Right")]
    pub right: Vec<Segment>,
    #[serde(rename = "ref")]
    pub reference: Option<Value>,
    #[serde(rename = "Refs")]
    pub references: Option<Value>,
    pub toknum: Option<u64>,
    pub hitlen: Option<u64>,
    #[serde(rename = "Tbl_refs")]
    pub table_references: Option<Value>,
    #[serde(rename = "Links")]
    pub links: Option<Vec<MediaLink>>,
    pub linegroup: Option<String>,
    pub linegroup_id: Option<u64>,
}

/// Words separated by single spaces. Structure marks carry no text and are left out.
fn plain_text(segments: &[Segment]) -> String {
    segments
        .iter()
        .flat_map(|segment| segment.text.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ")
}

impl Hit {
    /// Fill the reading-order text from the sides the provider reported.
    pub(crate) fn set_reading_order(&mut self, right_to_left: bool) {
        let (before, after) = if right_to_left {
            (&self.right, &self.left)
        } else {
            (&self.left, &self.right)
        };
        let (before, after) = (plain_text(before), plain_text(after));
        self.matched = Some(plain_text(&self.kwic));
        self.before = Some(before);
        self.after = Some(after);
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct MediaLink {
    pub url: String,
    pub mediatype: String,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum Finished {
    Bool(bool),
    Number(u8),
}

#[derive(Debug, Deserialize)]
struct WireView {
    #[serde(rename = "Lines")]
    lines: Vec<Hit>,
    concsize: Option<u64>,
    numofpages: Option<u64>,
    fromp: Option<u32>,
    finished: Option<Finished>,
    error: Option<Value>,
}

/// Completion is separate from pagination and occurrence count.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Completion {
    ReportedFinished,
    ReportedUnfinished,
    Unknown,
}

/// Offline decoded evidence. The provenance labels refer to the request,
/// not an independent assertion of the response's origin.
#[derive(Debug, Serialize)]
pub struct Concordance {
    pub requested_corpus: &'static str,
    pub reported_version: &'static str,
    pub cql: String,
    pub requested_page: u32,
    pub response_page: Option<u32>,
    pub requested_page_size: u32,
    pub reported_occurrences: Option<u64>,
    pub reported_pages: Option<u64>,
    pub completion: Completion,
    pub hits: Vec<Hit>,
}

impl Concordance {
    /// True only for a finished, first-page response reporting zero hits.
    /// This concerns the decoded response, not absence in Syriac literature.
    pub fn reported_zero(&self) -> bool {
        self.completion == Completion::ReportedFinished
            && self.requested_page == 1
            && self.response_page == Some(1)
            && self.reported_occurrences == Some(0)
            && self.hits.is_empty()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    Oversized,
    InvalidJsonOrShape,
    UpstreamError,
    Contradictory,
    TooManyHits,
}

pub fn decode_view(request: &ViewRequest, bytes: &[u8]) -> Result<Concordance, DecodeError> {
    if bytes.len() > MAX_RESPONSE_BYTES {
        return Err(DecodeError::Oversized);
    }
    // Parse once as JSON to recognize an explicit error even without Lines.
    let json: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if json.get("error").is_some_and(|v| !v.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let wire: WireView =
        serde_json::from_value(json).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if wire.error.is_some() {
        return Err(DecodeError::UpstreamError);
    }
    if wire.lines.len() > request.page_size as usize {
        return Err(DecodeError::TooManyHits);
    }
    let completion = match wire.finished {
        Some(Finished::Bool(true) | Finished::Number(1)) => Completion::ReportedFinished,
        Some(Finished::Bool(false) | Finished::Number(0)) => Completion::ReportedUnfinished,
        Some(Finished::Number(_)) => return Err(DecodeError::InvalidJsonOrShape),
        None => Completion::Unknown,
    };
    if wire.fromp.is_some_and(|p| p != request.page)
        || wire.concsize.is_some_and(|n| n < wire.lines.len() as u64)
        || wire.numofpages == Some(0) && !wire.lines.is_empty()
        || wire.lines.iter().any(|hit| {
            hit.kwic.is_empty()
                || hit
                    .kwic
                    .iter()
                    .all(|segment| segment.text.trim().is_empty())
        })
    {
        return Err(DecodeError::Contradictory);
    }
    Ok(Concordance {
        requested_corpus: REPORTED_CORPUS,
        reported_version: REPORTED_VERSION,
        cql: request.cql.clone(),
        requested_page: request.page,
        response_page: wire.fromp,
        requested_page_size: request.page_size,
        reported_occurrences: wire.concsize,
        reported_pages: wire.numofpages,
        completion,
        hits: wire.lines,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> ViewRequest {
        ViewRequest::new(r#"[word="ܐܣܛܠܐ"]"#.into(), 1, 2).unwrap()
    }

    #[test]
    fn bounded_candidate_parameters() {
        let request = request();
        let pairs = request.parameters();
        assert!(pairs.contains(&("corpname", "simthoV4".into())));
        assert!(pairs.contains(&("q", r#"q[word="ܐܣܛܠܐ"]"#.into())));
        assert!(pairs.contains(&("pagesize", "2".into())));
        assert!(pairs.contains(&("asyn", "0".into())));
        assert!(ViewRequest::new("x".into(), 0, 1).is_err());
        assert!(ViewRequest::new("x".into(), 1, 21).is_err());
        assert!(ViewRequest::new("x".into(), 101, 1).is_err());
        assert!(ViewRequest::new("".into(), 1, 1).is_err());
    }

    #[test]
    fn preserves_unicode_segments_and_raw_references() {
        let result = decode_view(
            &request(),
            include_bytes!("../tests/fixtures/synthetic_view.json"),
        )
        .unwrap();
        assert_eq!(result.hits.len(), 1);
        assert_eq!(result.reported_occurrences, Some(3));
        assert_eq!(result.reported_pages, Some(2));
        assert_eq!(result.completion, Completion::ReportedFinished);
        let hit = &result.hits[0];
        assert_eq!(hit.kwic[0].text, " ܡܠܟ̈ܐ");
        assert_eq!(hit.left[0].text, "ܐ ");
        assert_eq!(hit.right[0].text, " ܒ");
        assert_eq!(hit.toknum, Some(42));
        assert_eq!(
            hit.reference,
            Some(Value::String("SYNTHETIC DOCUMENT".into()))
        );
        assert_eq!(
            hit.references,
            Some(serde_json::json!(["SYNTHETIC-01", null]))
        );
        assert!(!result.reported_zero());
    }

    #[test]
    fn zero_unknown_and_partial_are_distinct() {
        let zero = decode_view(
            &request(),
            br#"{"Lines":[],"concsize":0,"fromp":1,"finished":1}"#,
        )
        .unwrap();
        assert!(zero.reported_zero());
        for body in [
            br#"{"Lines":[]}"#.as_slice(),
            br#"{"Lines":[],"concsize":0,"fromp":1}"#.as_slice(),
            br#"{"Lines":[],"concsize":0,"fromp":1,"finished":0}"#.as_slice(),
            br#"{"Lines":[],"concsize":0,"finished":true}"#.as_slice(),
        ] {
            assert!(!decode_view(&request(), body).unwrap().reported_zero());
        }
    }

    #[test]
    fn malformed_error_and_inconsistent_responses_fail_closed() {
        for (body, expected) in [
            ("{}", DecodeError::InvalidJsonOrShape),
            ("<html>error</html>", DecodeError::InvalidJsonOrShape),
            (r#"{"Lines":null}"#, DecodeError::InvalidJsonOrShape),
            (r#"{"error":"unavailable"}"#, DecodeError::UpstreamError),
            (
                r#"{"Lines":[],"error":"denied"}"#,
                DecodeError::UpstreamError,
            ),
            (r#"{"Lines":[],"fromp":2}"#, DecodeError::Contradictory),
            (
                r#"{"Lines":[],"finished":2}"#,
                DecodeError::InvalidJsonOrShape,
            ),
            (
                r#"{"Lines":[{"Left":[],"Kwic":[],"Right":[]}]}"#,
                DecodeError::Contradictory,
            ),
        ] {
            assert_eq!(
                decode_view(&request(), body.as_bytes()).unwrap_err(),
                expected
            );
        }
        let oversized = vec![b' '; MAX_RESPONSE_BYTES + 1];
        assert_eq!(
            decode_view(&request(), &oversized).unwrap_err(),
            DecodeError::Oversized
        );
    }

    #[test]
    fn enforces_page_size_and_count_consistency() {
        let mut fixture: Value =
            serde_json::from_slice(include_bytes!("../tests/fixtures/synthetic_view.json"))
                .unwrap();
        let hit = fixture["Lines"][0].clone();
        fixture["Lines"] = serde_json::json!([hit.clone(), hit.clone(), hit]);
        assert_eq!(
            decode_view(&request(), &serde_json::to_vec(&fixture).unwrap()).unwrap_err(),
            DecodeError::TooManyHits
        );
        fixture["Lines"].as_array_mut().unwrap().truncate(1);
        fixture["concsize"] = serde_json::json!(0);
        assert_eq!(
            decode_view(&request(), &serde_json::to_vec(&fixture).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
    }
}
