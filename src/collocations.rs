//! Bounded window-based collocations using observed collx contract.
use crate::bonito::DecodeError;
use crate::corpus::CorpusId;
use crate::frequency::TableCoverage;
use crate::query::{QueryInput, QueryKind};
use crate::simtho_request::BasicRequest;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const MAX_COLLOCATION_BYTES: usize = 64 * 1024;
const MAX_ROWS: u32 = 50;
const MAX_WINDOW: u32 = 5;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CollocateAttribute {
    #[default]
    Word,
    ReducedWord,
    Lemma,
}

impl CollocateAttribute {
    fn name(self) -> &'static str {
        match self {
            Self::Word => "word",
            Self::ReducedWord => "lc",
            Self::Lemma => "lemma",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CollocationSort {
    #[default]
    Cooccurrence,
    TScore,
    Mi,
}

impl CollocationSort {
    fn code(self) -> &'static str {
        match self {
            Self::Cooccurrence => "f",
            Self::TScore => "t",
            Self::Mi => "m",
        }
    }
}

/// A typed query configuration. The CQL itself remains expert input.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CollocationOptions {
    #[serde(default)]
    pub corpus: CorpusId,
    /// Selective CQL. Avoid broad or corpus-wide queries.
    pub cql: String,
    #[serde(default)]
    pub attribute: CollocateAttribute,
    /// Tokens before the match, 0–5.
    #[serde(default = "default_window")]
    pub left: u32,
    /// Tokens after the match, 0–5.
    #[serde(default = "default_window")]
    pub right: u32,
    #[serde(default = "one")]
    pub min_corpus_frequency: u32,
    #[serde(default = "one")]
    pub min_cooccurrence: u32,
    #[serde(default)]
    pub sort: CollocationSort,
    /// At most 50 rows. No automatic pagination.
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn one() -> u32 {
    1
}
fn default_window() -> u32 {
    2
}
fn default_limit() -> u32 {
    5
}

#[derive(Debug)]
pub struct CollocationRequest {
    search: BasicRequest,
    options: CollocationOptions,
}

impl CollocationRequest {
    pub fn new(options: CollocationOptions) -> Result<Self, &'static str> {
        if options.left > MAX_WINDOW
            || options.right > MAX_WINDOW
            || options.left + options.right == 0
            || options.min_corpus_frequency == 0
            || options.min_cooccurrence == 0
            || !(1..=MAX_ROWS).contains(&options.limit)
        {
            return Err("Invalid collocation window, frequency minimum or result limit.");
        }
        if options.corpus != CorpusId::V4 && options.attribute != CollocateAttribute::Word {
            return Err("Older SIMTHO corpora expose only word.");
        }
        let search = BasicRequest::cql(
            &QueryInput {
                kind: QueryKind::Cql,
                text: options.cql.clone(),
            },
            1,
            1,
        )?
        .with_corpus(options.corpus)?;
        Ok(Self { search, options })
    }

    fn scalar_parameters(&self) -> Vec<(&'static str, String)> {
        let o = &self.options;
        vec![
            ("corpname", o.corpus.name().into()),
            ("format", "json".into()),
            ("cattr", o.attribute.name().into()),
            ("cfromw", (-(i64::from(o.left))).to_string()),
            ("ctow", o.right.to_string()),
            ("cminfreq", o.min_corpus_frequency.to_string()),
            ("cminbgr", o.min_cooccurrence.to_string()),
            ("cmaxitems", o.limit.to_string()),
            ("csortfn", o.sort.code().into()),
        ]
    }

    fn requested_query(&self) -> Value {
        json!([self.search.query_row()])
    }

    pub fn query_parameters(&self) -> Vec<(&'static str, String)> {
        let mut params = self.scalar_parameters();
        // Repeated query parameters, not a comma-joined string.
        params.push(("cbgrfns", "t".into()));
        params.push(("cbgrfns", "m".into()));
        params.push((
            "json",
            json!({"concordance_query": self.requested_query()}).to_string(),
        ));
        params
    }

    pub fn form_parameters(&self) -> Vec<(&'static str, String)> {
        self.search.form_parameters()
    }
}

#[derive(Debug, Deserialize)]
struct Stat {
    n: String,
    s: String,
}

#[derive(Debug, Deserialize)]
struct WireRow {
    #[serde(rename = "str")]
    value: String,
    freq: u64,
    coll_freq: u64,
    #[serde(rename = "Stats")]
    stats: Vec<Stat>,
}

#[derive(Debug, Deserialize)]
struct Wire {
    #[serde(rename = "Head")]
    head: Vec<Value>,
    #[serde(rename = "Items")]
    items: Vec<WireRow>,
    request: Value,
    concsize: Option<u64>,
    lastpage: Option<u64>,
    wllimit: Option<u64>,
    api_version: Option<String>,
    manatee_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CollocationRow {
    pub value: String,
    pub cooccurrence_count: u64,
    pub candidate_count: u64,
    pub t_score: f64,
    pub mi: f64,
}

#[derive(Debug, Serialize)]
pub struct CollocationTable {
    pub corpus: CorpusId,
    pub reported_version: &'static str,
    pub requested_query: Value,
    pub attribute: &'static str,
    pub left: u32,
    pub right: u32,
    pub min_corpus_frequency: u32,
    pub min_cooccurrence: u32,
    pub sort_code: &'static str,
    pub limit: u32,
    pub reported_concordance_size: Option<u64>,
    pub reported_last_page: Option<u64>,
    pub reported_wordlist_limit: Option<u64>,
    pub row_coverage: TableCoverage,
    pub rows: Vec<CollocationRow>,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    pub scope: &'static str,
}

fn stat(row: &WireRow, name: &str) -> Result<f64, DecodeError> {
    let mut matches = row.stats.iter().filter(|s| s.n == name);
    let value = matches.next().ok_or(DecodeError::Contradictory)?;
    if matches.next().is_some() {
        return Err(DecodeError::Contradictory);
    }
    let score = value
        .s
        .parse::<f64>()
        .map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if !score.is_finite() {
        return Err(DecodeError::InvalidJsonOrShape);
    }
    Ok(score)
}

pub fn decode_collocations(
    request: &CollocationRequest,
    bytes: &[u8],
) -> Result<CollocationTable, DecodeError> {
    if bytes.len() > MAX_COLLOCATION_BYTES {
        return Err(DecodeError::Oversized);
    }
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if raw.get("error").is_some_and(|v| !v.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let wire: Wire = serde_json::from_value(raw).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    let o = &request.options;
    if wire.request.get("concordance_query") != Some(&request.requested_query())
        || wire.request.get("cbgrfns") != Some(&json!(["t", "m"]))
        || !request.scalar_parameters().iter().all(|(key, expected)| {
            wire.request.get(*key).is_some_and(|actual| {
                actual.as_str() == Some(expected.as_str())
                    || actual.as_i64().is_some_and(|n| n.to_string() == *expected)
            })
        })
    {
        return Err(DecodeError::Contradictory);
    }
    let expected_head = [
        ("", None),
        ("Cooccurrence count", Some("f")),
        ("Candidate count", Some("F")),
        ("T-score", Some("t")),
        ("MI", Some("m")),
    ];
    if wire.head.len() != expected_head.len()
        || !wire
            .head
            .iter()
            .zip(expected_head)
            .all(|(actual, (label, code))| {
                actual.get("n").and_then(Value::as_str) == Some(label)
                    && actual.get("s").and_then(Value::as_str) == code
            })
    {
        return Err(DecodeError::Contradictory);
    }
    if wire.items.len() > o.limit as usize {
        return Err(DecodeError::TooManyHits);
    }
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for row in &wire.items {
        if row.freq < u64::from(o.min_cooccurrence)
            || row.coll_freq < u64::from(o.min_corpus_frequency)
            || row.stats.len() != 2
            || !seen.insert(&row.value)
        {
            return Err(DecodeError::Contradictory);
        }
        rows.push(CollocationRow {
            value: row.value.clone(),
            cooccurrence_count: row.freq,
            candidate_count: row.coll_freq,
            t_score: stat(row, "t")?,
            mi: stat(row, "m")?,
        });
    }
    Ok(CollocationTable {
        corpus: o.corpus,
        reported_version: o.corpus.version(),
        requested_query: request.requested_query(),
        attribute: o.attribute.name(),
        left: o.left,
        right: o.right,
        min_corpus_frequency: o.min_corpus_frequency,
        min_cooccurrence: o.min_cooccurrence,
        sort_code: o.sort.code(),
        limit: o.limit,
        reported_concordance_size: wire.concsize,
        reported_last_page: wire.lastpage,
        reported_wordlist_limit: wire.wllimit,
        row_coverage: TableCoverage::Unknown,
        rows,
        api_version: wire.api_version,
        manatee_version: wire.manatee_version,
        scope: "Provider-reported window collocations for the exact query and corpus. Cooccurrence and candidate counts and T-score/MI retain provider semantics; formulas, denominator and document boundary handling are not independently validated. Candidate count is not the cooccurrence count. No total candidate count was observed, so row coverage is unknown. Rare-event high MI is not evidence of grammatical relation or statistical significance.",
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn request() -> CollocationRequest {
        CollocationRequest::new(
            serde_json::from_value(json!({"cql":"[word=\"ܡܠܟܐ\"]","limit":5})).unwrap(),
        )
        .unwrap()
    }

    fn fixture() -> Value {
        serde_json::from_slice(include_bytes!(
            "../tests/fixtures/synthetic_collocations.json"
        ))
        .unwrap()
    }

    fn decode(body: &Value) -> Result<CollocationTable, DecodeError> {
        decode_collocations(&request(), &serde_json::to_vec(body).unwrap())
    }

    #[test]
    fn request_bounds_and_repeated_measure_parameters() {
        let params = request().query_parameters();
        assert_eq!(
            params
                .iter()
                .filter(|(k, _)| *k == "cbgrfns")
                .map(|(_, v)| v.as_str())
                .collect::<Vec<_>>(),
            ["t", "m"]
        );
        for options in [
            json!({"cql":"x","left":6}),
            json!({"cql":"x","left":0,"right":0}),
            json!({"cql":"x","limit":51}),
            json!({"cql":"x","min_cooccurrence":0}),
            json!({"cql":"x","corpus":"simthoV2","attribute":"lemma"}),
        ] {
            assert!(CollocationRequest::new(serde_json::from_value(options).unwrap()).is_err());
        }
    }

    #[test]
    fn decodes_count_columns_and_named_metrics() {
        let result = decode(&fixture()).unwrap();
        assert_eq!(result.reported_concordance_size, Some(5));
        assert_eq!(result.rows[0].cooccurrence_count, 2);
        assert_eq!(result.rows[0].candidate_count, 12);
        assert_eq!(result.rows[0].t_score, 1.4);
        assert_eq!(result.rows[0].mi, 2.5);
        assert_eq!(result.row_coverage, TableCoverage::Unknown);
        let mut body = fixture();
        body["Items"][0]["Stats"].as_array_mut().unwrap().reverse();
        assert_eq!(decode(&body).unwrap().rows[0].mi, 2.5);
    }

    #[test]
    fn rejects_wrong_echo_and_headers() {
        let mut body = fixture();
        body["request"]["cfromw"] = json!("-3");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        body["Head"][2]["s"] = json!("f");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
    }

    #[test]
    fn rejects_duplicate_missing_nonfinite_metrics_and_errors() {
        let mut body = fixture();
        body["Items"][0]["Stats"][1]["n"] = json!("t");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        body["Items"][0]["Stats"][1]["s"] = json!("NaN");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::InvalidJsonOrShape);
        body = fixture();
        body["Items"][0]["Stats"] = json!([]);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        assert_eq!(
            decode(&json!({"error":"unavailable"})).unwrap_err(),
            DecodeError::UpstreamError
        );
        assert_eq!(
            decode_collocations(&request(), &vec![0; MAX_COLLOCATION_BYTES + 1]).unwrap_err(),
            DecodeError::Oversized
        );
    }
}
