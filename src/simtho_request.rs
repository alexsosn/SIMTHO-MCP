//! Request construction from the user-supplied SIMTHO browser network capture.
//! No networking. Response compatibility and cookie-free replay remain unverified.
use crate::bonito::{MAX_PAGE, MAX_PAGE_SIZE, REPORTED_CORPUS};
use serde_json::json;
use std::fmt::Write;

pub const CONCORDANCE_URL: &str =
    "https://simtho.bethmardutho.org/bonito-free/run.cgi/concordance";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicRequest {
    query: String,
    page: u32,
    page_size: u32,
}

impl BasicRequest {
    /// Basic interface query (iquery), not an exact-word or CQL search.
    pub fn new(query: String, page: u32, page_size: u32) -> Result<Self, &'static str> {
        if query.trim().is_empty()
            || query.chars().count() > 512
            || query.chars().any(char::is_control)
        {
            return Err("Expected a nonempty basic query of at most 512 characters.");
        }
        if !(1..=MAX_PAGE).contains(&page) || !(1..=MAX_PAGE_SIZE).contains(&page_size) {
            return Err("Page or page size outside offline contract bounds.");
        }
        Ok(Self {
            query,
            page,
            page_size,
        })
    }

    /// Pass these to an HTTP client's query serializer exactly once.
    pub fn query_parameters(&self) -> Vec<(&'static str, String)> {
        let query = json!({
            "concordance_query": [{
                "queryselector": "iqueryrow",
                "iquery": self.query
            }]
        });
        vec![
            ("corpname", REPORTED_CORPUS.into()),
            ("attrs", "word".into()),
            ("refs", "=doc.id".into()),
            ("attr_allpos", "all".into()),
            ("viewmode", "kwic".into()),
            ("cup_hl", "q".into()),
            ("structs", "s,g".into()),
            ("fromp", self.page.to_string()),
            ("pagesize", self.page_size.to_string()),
            ("kwicleftctx", "100#".into()),
            ("kwicrightctx", "100#".into()),
            ("json", query.to_string()),
        ]
    }

    /// Candidate form body; a browser capture contained results_url, but its
    /// necessity and the minimal accepted fragment have not been established.
    /// The original browser URL had a stale keyword; construct a coherent URL
    /// from this request instead of copying unrelated browser state.
    pub fn form_parameters(&self) -> Vec<(&'static str, String)> {
        let operations = json!([{
            "name": "iquery",
            "arg": self.query,
            "query": {"queryselector": "iqueryrow", "iquery": self.query},
            "id": 1
        }]);
        let results_url = format!(
            "https://simtho.bethmardutho.org/#concordance?corpname={REPORTED_CORPUS}&tab=basic&keyword={}&attrs=word&viewmode=kwic&attr_allpos=all&itemsPerPage={}&structs=s%2Cg&refs=%3Ddoc.id&operations={}&showresults=1",
            encode_component(&self.query),
            self.page_size,
            encode_component(&operations.to_string())
        );
        vec![("results_url", results_url)]
    }
}

/// Percent encoding for individual components inside the nested UI URL.
/// The outer form body is serialized separately by the HTTP client.
fn encode_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            // Writing to a String is infallible.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::collections::BTreeMap;

    #[test]
    fn matches_captured_basic_request_shape() {
        let request = BasicRequest::new("ܕܕ".into(), 1, 20).unwrap();
        let params: BTreeMap<_, _> = request.query_parameters().into_iter().collect();
        assert_eq!(
            CONCORDANCE_URL,
            "https://simtho.bethmardutho.org/bonito-free/run.cgi/concordance"
        );
        assert_eq!(params["corpname"], "simthoV4");
        assert_eq!(params["refs"], "=doc.id");
        assert_eq!(params["pagesize"], "20");
        assert_eq!(params["kwicleftctx"], "100#");
        assert_eq!(params["kwicrightctx"], "100#");
        assert_eq!(params["structs"], "s,g");
        assert_eq!(params["attr_allpos"], "all");
        assert_eq!(params["cup_hl"], "q");
        let query: Value = serde_json::from_str(&params["json"]).unwrap();
        assert_eq!(
            query,
            json!({"concordance_query":[{"queryselector":"iqueryrow","iquery":"ܕܕ"}]})
        );
        assert!(!params.contains_key("q"));
        assert!(!params.contains_key("format"));
    }

    #[test]
    fn nested_url_encodes_query_without_stale_browser_state() {
        let request = BasicRequest::new("ܕܕ & +".into(), 1, 5).unwrap();
        let form = request.form_parameters();
        assert_eq!(form.len(), 1);
        assert_eq!(form[0].0, "results_url");
        let url = &form[0].1;
        assert!(url.contains("keyword=%DC%95%DC%95%20%26%20%2B&"));
        assert!(url.contains("itemsPerPage=5&"));
        assert!(url.contains("operations=%5B"));
        assert!(url.contains("%DC%95%DC%95%20%26%20%2B"));
        assert!(!url.contains("ܕܕ"));
        assert!(!url.contains("vulva"));
    }

    #[test]
    fn bounds_and_json_escaping() {
        for query in ["", " ", "a\nb"] {
            assert!(BasicRequest::new(query.into(), 1, 1).is_err());
        }
        assert!(BasicRequest::new("a".repeat(513), 1, 1).is_err());
        assert!(BasicRequest::new("ܐ".into(), 1, 1000).is_err());
        assert!(BasicRequest::new("ܐ".into(), 0, 1).is_err());
        let request = BasicRequest::new("ܐ\"\\ܒ".into(), 1, 1).unwrap();
        let params: BTreeMap<_, _> = request.query_parameters().into_iter().collect();
        let query: Value = serde_json::from_str(&params["json"]).unwrap();
        assert_eq!(query["concordance_query"][0]["iquery"], "ܐ\"\\ܒ");
    }
}
