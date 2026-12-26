//! Selective, case-sensitive word comparison across known corpus versions.
use crate::bonito::DecodeError;
use crate::corpus::CorpusId;
use crate::frequency::TableCoverage;
use crate::query::{is_letter, literal};
use crate::simtho_request::encode_component;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

pub const MAX_KEYWORD_BYTES: usize = 64 * 1024;
const MAX_ROWS: u32 = 50;

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeywordOptions {
    /// Focus corpus, defaults to v1.0.
    #[serde(default)]
    pub corpus: CorpusId,
    /// Reference must be a different known corpus version.
    pub reference_corpus: CorpusId,
    /// Selective Syriac word literal or optional .* at its edges.
    pub pattern: String,
    #[serde(default = "one")]
    pub min_frequency: u64,
    /// Zero means no maximum.
    #[serde(default)]
    pub max_frequency: u64,
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn one() -> u64 {
    1
}

fn default_limit() -> u32 {
    5
}

#[derive(Debug)]
pub struct KeywordRequest {
    options: KeywordOptions,
}

impl KeywordRequest {
    pub fn new(options: KeywordOptions) -> Result<Self, &'static str> {
        let pattern = &options.pattern;
        let core = pattern.strip_prefix(".*").unwrap_or(pattern);
        let core = core.strip_suffix(".*").unwrap_or(core);
        if options.corpus == options.reference_corpus {
            return Err("Focus and reference corpus must differ.");
        }
        if pattern.chars().count() > 128
            || !literal(core, false)
            || (core != pattern && core.chars().filter(|&c| is_letter(c)).count() < 2)
            || options.min_frequency == 0
            || (options.max_frequency != 0 && options.max_frequency < options.min_frequency)
            || !(1..=MAX_ROWS).contains(&options.limit)
        {
            return Err(
                "Use a selective Syriac literal or edge wildcard with at least two letters; check frequency and result limits.",
            );
        }
        Ok(Self { options })
    }

    pub fn query_parameters(&self) -> Vec<(&'static str, String)> {
        let o = &self.options;
        vec![
            ("corpname", o.corpus.name().into()),
            ("ref_corpname", o.reference_corpus.name().into()),
            ("alnum", "1".into()),
            ("icase", "0".into()),
            ("k_attr", "word".into()),
            ("attr", "word".into()),
            ("maxfreq", o.max_frequency.to_string()),
            ("minfreq", o.min_frequency.to_string()),
            ("onealpha", "1".into()),
            ("simple_n", "1".into()),
            ("include_nonwords", "0".into()),
            ("keywords", "1".into()),
            ("wlpat", o.pattern.clone()),
            ("max_keywords", o.limit.to_string()),
            ("reldocf", "0".into()),
        ]
    }

    pub fn form_parameters(&self) -> Vec<(&'static str, String)> {
        let fragment = self
            .query_parameters()
            .iter()
            .map(|(key, value)| format!("{key}={}", encode_component(value)))
            .collect::<Vec<_>>()
            .join("&");
        vec![(
            "results_url",
            format!("https://simtho.bethmardutho.org/#keywords?{fragment}"),
        )]
    }

    fn matches(&self, value: &str) -> bool {
        let pattern = &self.options.pattern;
        let leading = pattern.starts_with(".*");
        let trailing = pattern.ends_with(".*");
        let core = pattern.strip_prefix(".*").unwrap_or(pattern);
        let core = core.strip_suffix(".*").unwrap_or(core);
        match (leading, trailing) {
            (true, true) => value.contains(core),
            (true, false) => value.ends_with(core),
            (false, true) => value.starts_with(core),
            (false, false) => value == core,
        }
    }
}

#[derive(Debug, Deserialize)]
struct WireRow {
    item: String,
    score: f64,
    frq1: u64,
    frq2: u64,
    rel_frq1: Option<f64>,
    rel_frq2: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct Wire {
    keywords: Vec<WireRow>,
    request: Value,
    reference_corpus_name: Option<String>,
    reference_corpus_size: Option<u64>,
    reference_subcorpus_size: Option<u64>,
    subcorpus_size: Option<u64>,
    corpus_size: Option<u64>,
    total: Option<u64>,
    totalfrq1: Option<u64>,
    totalfrq2: Option<u64>,
    wllimit: Option<u64>,
    note: Option<String>,
    api_version: Option<String>,
    manatee_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct KeywordRow {
    pub value: String,
    pub focus_frequency: u64,
    pub reference_frequency: u64,
    pub focus_relative_frequency: Option<f64>,
    pub reference_relative_frequency: Option<f64>,
    pub reported_score: f64,
    /// Check only against reported relative frequencies, with rounding tolerance.
    pub simple_maths_matches: Option<bool>,
    /// Independently compare reported relative frequencies to the two size fields.
    pub relative_frequencies_match_sizes: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct KeywordTable {
    pub corpus: CorpusId,
    pub reported_version: &'static str,
    pub reference_corpus: CorpusId,
    pub reference_version: &'static str,
    pub reference_corpus_name: Option<String>,
    pub attribute: &'static str,
    pub case_sensitive: bool,
    pub pattern: String,
    pub min_frequency: u64,
    pub max_frequency: Option<u64>,
    pub smoothing: u32,
    pub limit: u32,
    pub reported_focus_corpus_size: Option<u64>,
    pub reported_reference_corpus_size: Option<u64>,
    pub reported_focus_subcorpus_size: Option<u64>,
    pub reported_reference_subcorpus_size: Option<u64>,
    /// Observed exact-pattern response reports a corpus-wide total, not a row count.
    pub reported_total: Option<u64>,
    pub reported_totalfrq1: Option<u64>,
    pub reported_totalfrq2: Option<u64>,
    pub reported_wordlist_limit: Option<u64>,
    pub row_coverage: TableCoverage,
    pub rows: Vec<KeywordRow>,
    pub note: Option<String>,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    pub scope: &'static str,
}

fn near(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance + b.abs() * 1e-10
}

pub fn decode_keywords(
    request: &KeywordRequest,
    bytes: &[u8],
) -> Result<KeywordTable, DecodeError> {
    if bytes.len() > MAX_KEYWORD_BYTES {
        return Err(DecodeError::Oversized);
    }
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if raw.get("error").is_some_and(|v| !v.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let wire: Wire = serde_json::from_value(raw).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if !request.query_parameters().iter().all(|(key, expected)| {
        wire.request.get(*key).is_some_and(|actual| {
            actual.as_str() == Some(expected.as_str())
                || actual.as_u64().is_some_and(|n| n.to_string() == *expected)
        })
    }) {
        return Err(DecodeError::Contradictory);
    }
    if wire.keywords.len() > request.options.limit as usize {
        return Err(DecodeError::TooManyHits);
    }
    if wire
        .corpus_size
        .zip(wire.subcorpus_size)
        .is_some_and(|(a, b)| a != b)
        || wire
            .reference_corpus_size
            .zip(wire.reference_subcorpus_size)
            .is_some_and(|(a, b)| a != b)
    {
        return Err(DecodeError::Contradictory);
    }
    let o = &request.options;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for row in &wire.keywords {
        if !request.matches(&row.item)
            || !seen.insert(&row.item)
            || row.frq1 < o.min_frequency
            || (o.max_frequency != 0 && row.frq1 > o.max_frequency)
            || wire.corpus_size.is_some_and(|n| row.frq1 > n)
            || wire.reference_corpus_size.is_some_and(|n| row.frq2 > n)
            || !row.score.is_finite()
            || row.score < 0.0
            || row.rel_frq1.is_some_and(|n| !n.is_finite() || n < 0.0)
            || row.rel_frq2.is_some_and(|n| !n.is_finite() || n < 0.0)
        {
            return Err(DecodeError::Contradictory);
        }
        let simple_maths_matches = row
            .rel_frq1
            .zip(row.rel_frq2)
            .map(|(a, b)| near(row.score, (a + 1.0) / (b + 1.0), 0.00051));
        let relative_frequencies_match_sizes = match (
            row.rel_frq1,
            row.rel_frq2,
            wire.corpus_size,
            wire.reference_corpus_size,
        ) {
            (Some(a), Some(b), Some(focus), Some(reference)) if focus > 0 && reference > 0 => Some(
                near(a, row.frq1 as f64 / focus as f64 * 1e6, 0.00001)
                    && near(b, row.frq2 as f64 / reference as f64 * 1e6, 0.00001),
            ),
            _ => None,
        };
        rows.push(KeywordRow {
            value: row.item.clone(),
            focus_frequency: row.frq1,
            reference_frequency: row.frq2,
            focus_relative_frequency: row.rel_frq1,
            reference_relative_frequency: row.rel_frq2,
            reported_score: row.score,
            simple_maths_matches,
            relative_frequencies_match_sizes,
        });
    }
    Ok(KeywordTable {
        corpus: o.corpus,
        reported_version: o.corpus.version(),
        reference_corpus: o.reference_corpus,
        reference_version: o.reference_corpus.version(),
        reference_corpus_name: wire.reference_corpus_name,
        attribute: "word",
        case_sensitive: true,
        pattern: o.pattern.clone(),
        min_frequency: o.min_frequency,
        max_frequency: (o.max_frequency != 0).then_some(o.max_frequency),
        smoothing: 1,
        limit: o.limit,
        reported_focus_corpus_size: wire.corpus_size,
        reported_reference_corpus_size: wire.reference_corpus_size,
        reported_focus_subcorpus_size: wire.subcorpus_size,
        reported_reference_subcorpus_size: wire.reference_subcorpus_size,
        reported_total: wire.total,
        reported_totalfrq1: wire.totalfrq1,
        reported_totalfrq2: wire.totalfrq2,
        reported_wordlist_limit: wire.wllimit,
        row_coverage: TableCoverage::Unknown,
        rows,
        note: wire.note,
        api_version: wire.api_version,
        manatee_version: wire.manatee_version,
        scope: "Case-sensitive word comparison of overlapping SIMTHO versions, not independent samples or evidence of diachronic language change. Simple Maths uses (focus_fpm+1)/(reference_fpm+1); per-row checks are numerical consistency only, not significance tests. Reported totals do not establish completeness of the pattern result. Missing metrics remain null; an empty table is not proof of no attestations.",
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn request() -> KeywordRequest {
        KeywordRequest::new(
            serde_json::from_value(json!({
                "reference_corpus":"simthoV3b","pattern":"ܡܠܟܐ"
            }))
            .unwrap(),
        )
        .unwrap()
    }

    fn fixture() -> Value {
        serde_json::from_slice(include_bytes!("../tests/fixtures/synthetic_keywords.json")).unwrap()
    }

    fn decode(body: &Value) -> Result<KeywordTable, DecodeError> {
        decode_keywords(&request(), &serde_json::to_vec(body).unwrap())
    }

    #[test]
    fn restricts_version_pair_and_patterns() {
        for options in [
            json!({"reference_corpus":"simthoV4","pattern":"ܡܠܟܐ"}),
            json!({"reference_corpus":"simthoV3b","pattern":".*"}),
            json!({"reference_corpus":"simthoV3b","pattern":".*ܐ"}),
            json!({"reference_corpus":"simthoV3b","pattern":"ܡܠ[ܟܐ]"}),
            json!({"reference_corpus":"simthoV3b","pattern":"ܡܠܟܐ","limit":51}),
        ] {
            assert!(KeywordRequest::new(serde_json::from_value(options).unwrap()).is_err());
        }
        let params: std::collections::BTreeMap<_, _> =
            request().query_parameters().into_iter().collect();
        assert_eq!(params["icase"], "0");
        assert_eq!(params["attr"], "word");
        assert_eq!(params["ref_corpname"], "simthoV3b");
    }

    #[test]
    fn validates_simple_maths_and_distinct_sizes_without_claiming_coverage() {
        let table = decode(&fixture()).unwrap();
        assert_eq!(table.rows[0].focus_frequency, 6);
        assert_eq!(table.rows[0].reference_frequency, 2);
        assert_eq!(table.rows[0].simple_maths_matches, Some(true));
        assert_eq!(table.rows[0].relative_frequencies_match_sizes, Some(true));
        assert_eq!(table.row_coverage, TableCoverage::Unknown);
        assert_eq!(table.reported_total, Some(100));
        assert!(table.scope.contains("overlapping SIMTHO versions"));
    }

    #[test]
    fn missing_metrics_and_zero_reference_are_not_fabricated() {
        let mut body = fixture();
        body["keywords"][0]["frq2"] = json!(0);
        body["keywords"][0]["rel_frq2"] = json!(0.0);
        body["keywords"][0]["score"] = json!(4.0);
        assert_eq!(
            decode(&body).unwrap().rows[0].simple_maths_matches,
            Some(true)
        );
        body["reference_corpus_size"] = json!(null);
        body["keywords"][0]["rel_frq2"] = json!(null);
        let row = &decode(&body).unwrap().rows[0];
        assert_eq!(row.simple_maths_matches, None);
        assert_eq!(row.relative_frequencies_match_sizes, None);
        assert_eq!(row.reference_frequency, 0);
    }

    #[test]
    fn rejects_wrong_identity_pattern_and_application_error() {
        let mut body = fixture();
        body["request"]["ref_corpname"] = json!("simthoV2");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        body["keywords"][0]["item"] = json!("other");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        body["reference_subcorpus_size"] = json!(2);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        assert_eq!(
            decode(&json!({"error":"Invalid FSA source ATTR:lc"})).unwrap_err(),
            DecodeError::UpstreamError
        );
    }

    #[test]
    fn preserves_inconsistent_reported_score_as_flagged_not_recomputed() {
        let mut body = fixture();
        body["keywords"][0]["score"] = json!(9.0);
        let row = &decode(&body).unwrap().rows[0];
        assert_eq!(row.reported_score, 9.0);
        assert_eq!(row.simple_maths_matches, Some(false));
    }
}
