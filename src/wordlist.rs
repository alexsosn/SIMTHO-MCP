//! Bounded wordlist requests using the independently observed SIMTHO schema.
use crate::bonito::{DecodeError, MAX_PAGE};
use crate::corpus::CorpusId;
use crate::frequency::TableCoverage;
use crate::query::{is_letter, literal};
use crate::simtho_request::encode_component;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const WORDLIST_URL: &str = "https://simtho.bethmardutho.org/bonito-free/run.cgi/wordlist";
pub const MAX_WORDLIST_BYTES: usize = 64 * 1024;
const MAX_ROWS: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WordlistAttribute {
    Word,
    ReducedWord,
    Lemma,
}

impl WordlistAttribute {
    fn name(self) -> &'static str {
        match self {
            Self::Word => "word",
            Self::ReducedWord => "lc",
            Self::Lemma => "lemma",
        }
    }
}

#[derive(Debug, Clone)]
pub struct WordlistRequest {
    corpus: CorpusId,
    attribute: WordlistAttribute,
    pattern: String,
    min_frequency: u64,
    max_frequency: u64,
    page: u32,
    limit: u32,
    include_nonwords: bool,
}

impl WordlistRequest {
    /// Allow a literal or a literal with one .* at either end (or both).
    /// Deliberately exclude unconstrained wildcard-all and arbitrary regex.
    pub fn new(
        attribute: WordlistAttribute,
        pattern: String,
        min_frequency: u64,
        max_frequency: u64,
        page: u32,
        limit: u32,
        include_nonwords: bool,
    ) -> Result<Self, &'static str> {
        let core = pattern.strip_prefix(".*").unwrap_or(&pattern);
        let core = core.strip_suffix(".*").unwrap_or(core);
        let wildcard = core != pattern;
        if pattern.chars().count() > 128
            || !literal(core, attribute == WordlistAttribute::ReducedWord)
            || (wildcard && core.chars().filter(|&c| is_letter(c)).count() < 2)
        {
            return Err(
                "Use a Syriac literal or a literal with .* at its edges; wildcards require at least two letters.",
            );
        }
        if min_frequency == 0
            || (max_frequency != 0 && max_frequency < min_frequency)
            || !(1..=MAX_PAGE).contains(&page)
            || !(1..=MAX_ROWS).contains(&limit)
        {
            return Err("Invalid frequency interval, page or row limit.");
        }
        Ok(Self {
            corpus: CorpusId::V4,
            attribute,
            pattern,
            min_frequency,
            max_frequency,
            page,
            limit,
            include_nonwords,
        })
    }

    pub fn corpus(&self) -> CorpusId {
        self.corpus
    }

    pub fn with_corpus(mut self, corpus: CorpusId) -> Result<Self, &'static str> {
        if corpus != CorpusId::V4 && self.attribute != WordlistAttribute::Word {
            return Err("Older SIMTHO corpora expose only word.");
        }
        self.corpus = corpus;
        Ok(self)
    }

    fn filters(&self) -> Vec<(&'static str, String)> {
        vec![
            ("corpname", self.corpus.name().into()),
            ("wlmaxitems", self.limit.to_string()),
            ("wlsort", "frq".into()),
            ("wlattr", self.attribute.name().into()),
            ("wlpat", self.pattern.clone()),
            ("wlminfreq", self.min_frequency.to_string()),
            ("wlicase", "0".into()),
            ("wlmaxfreq", self.max_frequency.to_string()),
            ("wltype", "simple".into()),
            (
                "include_nonwords",
                u8::from(self.include_nonwords).to_string(),
            ),
            ("random", "0".into()),
            ("relfreq", "1".into()),
            ("reldocf", "1".into()),
            ("wlpage", self.page.to_string()),
        ]
    }

    pub fn query_parameters(&self) -> Vec<(&'static str, String)> {
        let mut params = self.filters();
        let fragment = params
            .iter()
            .map(|(key, value)| format!("{key}={}", encode_component(value)))
            .collect::<Vec<_>>()
            .join("&");
        params.push((
            "results_url",
            format!("https://simtho.bethmardutho.org/#wordlist?{fragment}"),
        ));
        params
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct WordlistRow {
    #[serde(rename = "str")]
    pub value: String,
    pub frq: u64,
    pub relfreq: Option<f64>,
    pub reldocf: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct Wire {
    #[serde(rename = "Items")]
    items: Vec<WordlistRow>,
    request: Value,
    wlattr_label: String,
    total: Option<u64>,
    totalfrq: Option<u64>,
    lastpage: Option<u64>,
    wllimit: Option<u64>,
    new_maxitems: Option<u64>,
    frtp: Option<String>,
    api_version: Option<String>,
    manatee_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Wordlist {
    pub corpus: &'static str,
    pub reported_version: &'static str,
    pub attribute: &'static str,
    pub pattern: String,
    pub min_frequency: u64,
    pub max_frequency: Option<u64>,
    pub include_nonwords: bool,
    pub page: u32,
    pub limit: u32,
    pub reported_total_rows: Option<u64>,
    pub reported_total_frequency: Option<u64>,
    pub reported_last_page: Option<u64>,
    pub reported_wordlist_limit: Option<u64>,
    pub reported_maxitems: Option<u64>,
    pub reported_frequency_type: Option<String>,
    pub row_coverage: TableCoverage,
    pub rows: Vec<WordlistRow>,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    pub scope: &'static str,
}

pub fn decode_wordlist(request: &WordlistRequest, bytes: &[u8]) -> Result<Wordlist, DecodeError> {
    if bytes.len() > MAX_WORDLIST_BYTES {
        return Err(DecodeError::Oversized);
    }
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if raw.get("error").is_some_and(|v| !v.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let wire: Wire = serde_json::from_value(raw).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if wire.wlattr_label != request.attribute.name()
        || !request.filters().iter().all(|(key, expected)| {
            wire.request.get(*key).is_some_and(|actual| {
                actual.as_str() == Some(expected.as_str())
                    || actual.as_u64().is_some_and(|n| n.to_string() == *expected)
            })
        })
    {
        return Err(DecodeError::Contradictory);
    }
    if wire.items.len() > request.limit as usize {
        return Err(DecodeError::TooManyHits);
    }
    let returned = wire.items.len() as u64;
    let sum = wire
        .items
        .iter()
        .try_fold(0_u64, |sum, row| sum.checked_add(row.frq))
        .ok_or(DecodeError::Contradictory)?;
    if wire.total.is_some_and(|n| n < returned)
        || wire.totalfrq.is_some_and(|n| n < sum)
        || wire.items.iter().any(|row| {
            row.frq < request.min_frequency
                || (request.max_frequency != 0 && row.frq > request.max_frequency)
                || row.relfreq.is_some_and(|n| !n.is_finite() || n < 0.0)
                || row.reldocf.is_some_and(|n| !n.is_finite() || n < 0.0)
        })
    {
        return Err(DecodeError::Contradictory);
    }
    let row_coverage = if request.page > 1 || wire.total.is_some_and(|n| n > returned) {
        TableCoverage::Subset
    } else if wire.total == Some(returned)
        && wire.totalfrq == Some(sum)
        && wire.lastpage == Some(1)
        && wire.wllimit == Some(0)
    {
        TableCoverage::AllReportedRowsReturned
    } else {
        TableCoverage::Unknown
    };
    Ok(Wordlist {
        corpus: request.corpus().name(),
        reported_version: request.corpus().version(),
        attribute: request.attribute.name(),
        pattern: request.pattern.clone(),
        min_frequency: request.min_frequency,
        max_frequency: (request.max_frequency != 0).then_some(request.max_frequency),
        include_nonwords: request.include_nonwords,
        page: request.page,
        limit: request.limit,
        reported_total_rows: wire.total,
        reported_total_frequency: wire.totalfrq,
        reported_last_page: wire.lastpage,
        reported_wordlist_limit: wire.wllimit,
        reported_maxitems: wire.new_maxitems,
        reported_frequency_type: wire.frtp,
        row_coverage,
        rows: wire.items,
        api_version: wire.api_version,
        manatee_version: wire.manatee_version,
        scope: "Provider-reported corpus vocabulary frequencies for the requested attribute and pattern, not unique literary attestations. Relative metrics retain provider semantics; absent metrics remain null. Coverage describes reported rows, not exhaustive linguistic recall.",
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn request() -> WordlistRequest {
        WordlistRequest::new(
            WordlistAttribute::ReducedWord,
            "ܡܠܟܐ".into(),
            1,
            0,
            1,
            5,
            false,
        )
        .unwrap()
    }

    fn fixture() -> Value {
        serde_json::from_slice(include_bytes!("../tests/fixtures/synthetic_wordlist.json")).unwrap()
    }

    fn decode(body: &Value) -> Result<Wordlist, DecodeError> {
        decode_wordlist(&request(), &serde_json::to_vec(body).unwrap())
    }

    #[test]
    fn restricts_patterns_and_numeric_bounds() {
        for pattern in [".*", ".*ܐ", "ܡܠ[ܟܐ]", "ܡܠܟܐ\n", "ܡܠܟ̈ܐ", ""] {
            assert!(
                WordlistRequest::new(
                    WordlistAttribute::ReducedWord,
                    pattern.into(),
                    1,
                    0,
                    1,
                    5,
                    false
                )
                .is_err()
            );
        }
        for pattern in ["ܡܠܟܐ", "ܡܠ.*", ".*ܟܐ", ".*ܡܠ.*"] {
            assert!(
                WordlistRequest::new(
                    WordlistAttribute::ReducedWord,
                    pattern.into(),
                    1,
                    0,
                    1,
                    5,
                    false
                )
                .is_ok()
            );
        }
        assert!(
            WordlistRequest::new(WordlistAttribute::Word, "ܡܠܟ̈ܐ".into(), 3, 2, 1, 5, false)
                .is_err()
        );
        assert!(
            WordlistRequest::new(WordlistAttribute::Word, "ܡܠܟ̈ܐ".into(), 1, 0, 1, 51, false)
                .is_err()
        );
    }

    #[test]
    fn decodes_reported_metrics_without_inventing_missing_values() {
        let result = decode(&fixture()).unwrap();
        assert_eq!(result.rows[0].value, "ܡܠܟܐ");
        assert_eq!(result.rows[0].frq, 7);
        assert_eq!(result.rows[0].relfreq, Some(0.25));
        assert_eq!(result.rows[0].reldocf, None);
        assert_eq!(result.reported_total_frequency, Some(7));
        assert_eq!(result.row_coverage, TableCoverage::AllReportedRowsReturned);
    }

    #[test]
    fn rejects_wrong_echo_or_inconsistent_counts() {
        let mut body = fixture();
        body["request"]["corpname"] = json!("other");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        body["request"]["wlpat"] = json!("other");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        body["wlattr_label"] = json!("lemma");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        body["totalfrq"] = json!(6);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
    }

    #[test]
    fn coverage_remains_conservative_and_errors_are_not_empty_results() {
        let mut body = fixture();
        body["total"] = json!(2);
        assert_eq!(decode(&body).unwrap().row_coverage, TableCoverage::Subset);
        body = fixture();
        body["wllimit"] = json!(50);
        assert_eq!(decode(&body).unwrap().row_coverage, TableCoverage::Unknown);
        body["total"] = json!(null);
        body["totalfrq"] = json!(null);
        body["Items"] = json!([]);
        assert_eq!(decode(&body).unwrap().row_coverage, TableCoverage::Unknown);
        assert_eq!(
            decode(&json!({"error":"unavailable"})).unwrap_err(),
            DecodeError::UpstreamError
        );
        assert_eq!(
            decode_wordlist(&request(), &vec![0; MAX_WORDLIST_BYTES + 1]).unwrap_err(),
            DecodeError::Oversized
        );
    }
}
