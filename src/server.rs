//! MCP tool layer. Live requests are opt-in at process startup.
use crate::bonito::{DecodeError, REPORTED_CORPUS};
use crate::query::{QueryInput, QueryKind, preview};
use crate::simtho_request::BasicRequest;
use crate::simtho_response::{PossibleDuplicate, SimthoConcordance};
use crate::transport::{SimthoClient, TransportError};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    tool, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct Simtho {
    client: Option<SimthoClient>,
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    5
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SearchInput {
    /// Syriac text. Omit kind for the provider's basic search.
    pub text: String,
    /// Optional literal query mode. Raw CQL uses simtho_search_cql.
    pub kind: Option<QueryKind>,
    /// Explicit one-based page; no automatic pagination.
    #[serde(default = "default_page")]
    pub page: u32,
    /// Maximum number of returned hits, 1–20.
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CqlInput {
    /// Expert CQL. Use selective lexical constraints; avoid corpus-wide queries.
    pub cql: String,
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

#[derive(Serialize)]
struct SearchOutput {
    scope: &'static str,
    reported_zero: bool,
    returned_hits: usize,
    possible_duplicates: Vec<PossibleDuplicate>,
    concordance: SimthoConcordance,
}

impl Simtho {
    pub fn new(client: Option<SimthoClient>) -> Self {
        Self { client }
    }

    async fn execute(&self, request: BasicRequest) -> CallToolResult {
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "No live retrieval. Operator must review upstream access conditions and explicitly enable live access.",
            );
        };
        match client.search(&request).await {
            Ok(concordance) => {
                let output = SearchOutput {
                    scope: "One SIMTHO response page; occurrence counts are not unique literary attestations. Verify OCR and edition locators against the source.",
                    reported_zero: concordance.reported_zero(),
                    returned_hits: concordance.hits.len(),
                    possible_duplicates: concordance.possible_duplicates(),
                    concordance,
                };
                match serde_json::to_string(&output) {
                    Ok(body) => CallToolResult::success(vec![ContentBlock::text(body)]),
                    Err(_) => error("serialization_error", "Could not serialize concordance."),
                }
            }
            Err(failure) => {
                let (code, message) = describe_failure(&failure);
                error(code, message)
            }
        }
    }
}

#[tool_router(server_handler)]
impl Simtho {
    #[tool(description = "Report SIMTHO corpus and whether live access is configured.")]
    fn simtho_status(&self) -> String {
        let mode = if self.client.is_some() {
            "Live access configured; independent upstream replay not yet established."
        } else {
            "No live retrieval; offline mode."
        };
        format!("{mode} Provider: https://simtho.bethmardutho.org/. Corpus: {REPORTED_CORPUS}.")
    }

    #[tool(
        description = "Preview candidate CQL only. Does not execute a corpus query or verify a hit."
    )]
    fn simtho_preview_query(&self, Parameters(input): Parameters<QueryInput>) -> CallToolResult {
        match preview(&input) {
            Ok(cql) => CallToolResult::success(vec![ContentBlock::text(format!(
                "UNEXECUTED candidate CQL (not live-verified): {cql}"
            ))]),
            Err(message) => error("invalid_query", message),
        }
    }

    #[tool(
        description = "Search one bounded SIMTHO concordance page using basic search or an explicit literal word, reduced word, lemma or phrase mode. Returns source evidence and original token segments. Live access must be enabled."
    )]
    async fn simtho_search(&self, Parameters(input): Parameters<SearchInput>) -> CallToolResult {
        let request = match input.kind {
            None => BasicRequest::new(input.text, input.page, input.page_size),
            Some(QueryKind::Cql) => {
                return error("invalid_query", "Use simtho_search_cql for expert CQL.");
            }
            Some(kind) => BasicRequest::cql(
                &QueryInput {
                    kind,
                    text: input.text,
                },
                input.page,
                input.page_size,
            ),
        };
        match request {
            Ok(request) => self.execute(request).await,
            Err(message) => error("invalid_query", message),
        }
    }

    #[tool(
        description = "Execute selective expert CQL against SIMTHO. One bounded page only; no automatic pagination. Query length and output bounds do not guarantee low backend cost. Live access must be enabled."
    )]
    async fn simtho_search_cql(&self, Parameters(input): Parameters<CqlInput>) -> CallToolResult {
        let request = BasicRequest::cql(
            &QueryInput {
                kind: QueryKind::Cql,
                text: input.cql,
            },
            input.page,
            input.page_size,
        );
        match request {
            Ok(request) => self.execute(request).await,
            Err(message) => error("invalid_query", message),
        }
    }
}

fn error(code: &str, message: &str) -> CallToolResult {
    let body = serde_json::json!({"error": code, "message": message});
    CallToolResult::error(vec![ContentBlock::text(body.to_string())])
}

fn describe_failure(failure: &TransportError) -> (&'static str, &'static str) {
    match failure {
        TransportError::Busy | TransportError::Cooldown => (
            "local_throttle",
            "Local request limit reached. Do not retry automatically.",
        ),
        TransportError::Stopped | TransportError::AccessDenied => (
            "access_stopped",
            "Upstream access denied or stopped; operator review required.",
        ),
        TransportError::RateLimited { .. } => (
            "rate_limited",
            "Upstream rate limited this client; no further requests without operator review.",
        ),
        TransportError::Timeout => ("timeout", "The upstream request timed out."),
        TransportError::Oversized | TransportError::Decode(DecodeError::Oversized) => (
            "response_too_large",
            "The response exceeded the configured size limit.",
        ),
        TransportError::Decode(_) | TransportError::UnexpectedContentType => (
            "invalid_response",
            "Could not verify or decode the response; no attestation conclusion.",
        ),
        TransportError::Redirect => ("redirect", "Upstream redirect refused."),
        TransportError::ClientConfiguration
        | TransportError::Unavailable
        | TransportError::HttpStatus(_) => ("upstream_unavailable", "SIMTHO request failed."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::tests::fixed;

    #[test]
    fn error_categories_do_not_claim_absence() {
        assert_eq!(
            describe_failure(&TransportError::Decode(DecodeError::Contradictory)).0,
            "invalid_response"
        );
        assert_eq!(describe_failure(&TransportError::Timeout).0, "timeout");
    }

    #[tokio::test]
    async fn search_handler_runs_against_synthetic_http_fixture() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_simtho.json").to_vec(),
            "",
        );
        let service = Simtho::new(Some(client));
        let result = service
            .simtho_search(Parameters(SearchInput {
                text: "ܡܠܟܐ".into(),
                kind: None,
                page: 1,
                page_size: 2,
            }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_ne!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["returned_hits"], 2);
        assert_eq!(body["concordance"]["reported_occurrences"], 3);
        assert_eq!(
            body["possible_duplicates"][0]["token_positions"],
            serde_json::json!([42, 84])
        );
        assert_eq!(body["reported_zero"], false);
        server.join().unwrap();
    }
}
