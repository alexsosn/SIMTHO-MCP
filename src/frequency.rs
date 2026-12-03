//! Decode the observed freqml table schema; never interpret frequencies as
//! unique literary attestations or assume that a bounded table is exhaustive.
use crate::bonito::{DecodeError, REPORTED_CORPUS, REPORTED_VERSION};
use crate::simtho_request::FrequencyRequest;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MAX_FREQUENCY_BYTES: usize = 64 * 1024;

#[derive(Debug, Deserialize, Serialize)]
pub struct FrequencyCell {
    /// Provider-reported grouping value. Preserve empty strings and markers.
    pub n: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct FrequencyRow {
    #[serde(rename = "Word")]
    pub values: Vec<FrequencyCell>,
    pub frq: u64,
    pub rel: Option<f64>,
    pub reltt: Option<f64>,
    pub norm: Option<f64>,
    pub poc: Option<f64>,
    pub fpm: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct Block {
    #[serde(rename = "Head")]
    head: Vec<Value>,
    total: u64,
    totalfrq: u64,
    #[serde(rename = "Items")]
    items: Vec<FrequencyRow>,
}

#[derive(Debug, Deserialize)]
struct Wire {
    #[serde(rename = "Blocks")]
    blocks: Vec<Block>,
    request: Value,
    concsize: Option<u64>,
    fullsize: Option<u64>,
    lastpage: Option<u64>,
    wllimit: Option<u64>,
    paging: Option<Value>,
    api_version: Option<String>,
    manatee_version: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TableCoverage {
    AllReportedRowsReturned,
    Subset,
    Unknown,
}

#[derive(Debug, Serialize)]
pub struct FrequencyTable {
    pub corpus: &'static str,
    pub reported_version: &'static str,
    pub requested_query: Value,
    pub attributes: Vec<&'static str>,
    pub page: u32,
    pub limit: u32,
    pub reported_total_rows: u64,
    pub reported_total_frequency: u64,
    pub reported_concordance_size: Option<u64>,
    pub reported_fullsize: Option<u64>,
    pub reported_last_page: Option<u64>,
    pub reported_wordlist_limit: Option<u64>,
    pub reported_paging: Option<Value>,
    pub row_coverage: TableCoverage,
    pub rows: Vec<FrequencyRow>,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    pub scope: &'static str,
}

fn echo_matches(request: &FrequencyRequest, echo: &Value) -> bool {
    if echo.get("concordance_query") != Some(&request.requested_query()) {
        return false;
    }
    // Compare the actual echoed parameters. The opaque JSON string and
    // results_url are intentionally not interpreted or followed.
    request.query_parameters().iter().all(|(key, value)| {
        key == "json"
            || echo.get(key).is_some_and(|actual| {
                actual.as_str() == Some(value.as_str())
                    || actual.as_u64().is_some_and(|n| n.to_string() == *value)
            })
    })
}

pub fn decode_frequency(
    request: &FrequencyRequest,
    bytes: &[u8],
) -> Result<FrequencyTable, DecodeError> {
    if bytes.len() > MAX_FREQUENCY_BYTES {
        return Err(DecodeError::Oversized);
    }
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if raw.get("error").is_some_and(|v| !v.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let wire: Wire = serde_json::from_value(raw).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if !echo_matches(request, &wire.request) {
        return Err(DecodeError::Contradictory);
    }
    let [block] = wire.blocks.as_slice() else {
        return Err(DecodeError::InvalidJsonOrShape);
    };
    let attributes: Vec<_> = request
        .attributes()
        .iter()
        .map(|attr| attr.name())
        .collect();
    if block.head.len() < attributes.len()
        || !block
            .head
            .iter()
            .zip(&attributes)
            .all(|(header, attr)| header.get("n").and_then(Value::as_str) == Some(*attr))
    {
        return Err(DecodeError::Contradictory);
    }
    if block.items.len() > request.limit() as usize {
        return Err(DecodeError::TooManyHits);
    }
    let returned = block.items.len() as u64;
    let sum = block
        .items
        .iter()
        .try_fold(0_u64, |sum, row| sum.checked_add(row.frq))
        .ok_or(DecodeError::Contradictory)?;
    if returned > block.total
        || sum > block.totalfrq
        || block
            .items
            .iter()
            .any(|row| row.values.len() != attributes.len())
    {
        return Err(DecodeError::Contradictory);
    }
    // Coverage concerns returned table rows, not query recall or backend
    // completion (no finished flag was observed in the frequency response).
    let row_coverage = if request.page() > 1 || block.total > returned {
        TableCoverage::Subset
    } else if wire.lastpage == Some(1)
        && wire.wllimit == Some(0)
        && sum == block.totalfrq
        && wire.concsize.is_some()
        && wire.concsize == wire.fullsize
    {
        TableCoverage::AllReportedRowsReturned
    } else {
        TableCoverage::Unknown
    };
    let block = wire
        .blocks
        .into_iter()
        .next()
        .ok_or(DecodeError::InvalidJsonOrShape)?;
    Ok(FrequencyTable {
        corpus: REPORTED_CORPUS,
        reported_version: REPORTED_VERSION,
        requested_query: request.requested_query(),
        attributes,
        page: request.page(),
        limit: request.limit(),
        reported_total_rows: block.total,
        reported_total_frequency: block.totalfrq,
        reported_concordance_size: wire.concsize,
        reported_fullsize: wire.fullsize,
        reported_last_page: wire.lastpage,
        reported_wordlist_limit: wire.wllimit,
        reported_paging: wire.paging,
        row_coverage,
        rows: block.items,
        api_version: wire.api_version,
        manatee_version: wire.manatee_version,
        scope: "Provider-reported frequencies of matches in one requested table page; not unique literary attestations. No backend completion assertion. Relative statistics retain provider semantics.",
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::query::{QueryInput, QueryKind};
    use crate::simtho_request::FrequencyAttribute;
    use serde_json::json;

    pub(crate) fn request() -> FrequencyRequest {
        FrequencyRequest::new(
            &QueryInput {
                kind: QueryKind::Cql,
                text: r#"[word="ܡܠܟܐ"]"#.into(),
            },
            vec![FrequencyAttribute::DocumentId, FrequencyAttribute::Word],
            1,
            5,
        )
        .unwrap()
    }

    fn fixture() -> Value {
        serde_json::from_slice(include_bytes!("../tests/fixtures/synthetic_frequency.json"))
            .unwrap()
    }

    fn decode(value: &Value) -> Result<FrequencyTable, DecodeError> {
        decode_frequency(&request(), &serde_json::to_vec(value).unwrap())
    }

    #[test]
    fn decodes_observed_table_shape_and_preserves_grouping_order() {
        let response = decode(&fixture()).unwrap();
        assert_eq!(response.attributes, ["doc.id", "word"]);
        assert_eq!(response.rows[0].values[0].n, "SYNTHETIC");
        assert_eq!(response.rows[0].values[1].n, "ܡܠܟܐ");
        assert_eq!(response.rows[0].frq, 7);
        assert_eq!(response.rows[0].poc, Some(100.0));
        assert_eq!(response.reported_total_frequency, 7);
        assert_eq!(
            response.row_coverage,
            TableCoverage::AllReportedRowsReturned
        );
    }

    #[test]
    fn rejects_wrong_query_corpus_or_grouping() {
        for (field, value) in [
            ("corpname", json!("other")),
            ("fpage", json!("2")),
            ("ml2attr", json!("lemma")),
            ("ml1ctx", json!("other")),
            ("concordance_query", json!([])),
        ] {
            let mut body = fixture();
            body["request"][field] = value;
            assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        }
        let mut body = fixture();
        body["Blocks"][0]["Head"][0]["n"] = json!("word");
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
    }

    #[test]
    fn coverage_does_not_infer_completion() {
        let mut body = fixture();
        body["Blocks"][0]["total"] = json!(2);
        assert_eq!(decode(&body).unwrap().row_coverage, TableCoverage::Subset);
        body = fixture();
        body["wllimit"] = json!(50);
        assert_eq!(decode(&body).unwrap().row_coverage, TableCoverage::Unknown);
        body = fixture();
        body["fullsize"] = json!(null);
        assert_eq!(decode(&body).unwrap().row_coverage, TableCoverage::Unknown);
    }

    #[test]
    fn inconsistent_and_oversized_tables_fail_closed() {
        let mut body = fixture();
        body["Blocks"][0]["Items"][0]["frq"] = json!(8);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        body["Blocks"][0]["Items"][0]["Word"] = json!([]);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
        body = fixture();
        let item = body["Blocks"][0]["Items"][0].clone();
        body["Blocks"][0]["Items"] = json!(vec![item; 6]);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::TooManyHits);
        assert_eq!(
            decode_frequency(&request(), &vec![0; MAX_FREQUENCY_BYTES + 1]).unwrap_err(),
            DecodeError::Oversized
        );
        assert_eq!(
            decode(&json!({"error": "unavailable"})).unwrap_err(),
            DecodeError::UpstreamError
        );
    }
}
