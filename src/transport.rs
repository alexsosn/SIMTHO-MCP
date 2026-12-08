//! Bounded HTTPS adapter. The MCP entrypoint defaults to offline.
use crate::bonito::{DecodeError, MAX_RESPONSE_BYTES};
use crate::catalogue::{CataloguePage, CatalogueRequest, MAX_CATALOGUE_BYTES, decode_catalogue};
use crate::collocations::{
    CollocationRequest, CollocationTable, MAX_COLLOCATION_BYTES, decode_collocations,
};
use crate::context::{
    CONTEXT_URL, ContextRequest, ExtendedContext, MAX_CONTEXT_BYTES, decode_context,
};
use crate::corpus::{
    CorpusId, CorpusList, DISCOVERY_BASE, LiveCorpusInfo, MAX_DISCOVERY_BYTES, decode_corpora,
    decode_corpus_info,
};
use crate::frequency::{FrequencyTable, MAX_FREQUENCY_BYTES, decode_frequency};
use crate::keywords::{KeywordRequest, KeywordTable, MAX_KEYWORD_BYTES, decode_keywords};
use crate::metadata::{
    FULLREF_URL, HitMetadata, MAX_METADATA_BYTES, MetadataRequest, decode_fullref,
};
use crate::sedra::{MAX_SEDRA_BYTES, SEDRA_BASE, SedraRequest, decode_sedra};
use crate::simtho_request::{BasicRequest, CONCORDANCE_URL, FREQUENCY_URL, FrequencyRequest};
use crate::simtho_response::{SimthoConcordance, decode_concordance};
use crate::wordlist::{
    MAX_WORDLIST_BYTES, WORDLIST_URL, Wordlist, WordlistRequest, decode_wordlist,
};
use reqwest::{Client, RequestBuilder, StatusCode, header};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// At most six request starts per rolling minute, shared across all routes.
pub const COOLDOWN: Duration = Duration::from_secs(10);
const DEADLINE: Duration = Duration::from_secs(20);

#[derive(Debug, PartialEq, Eq)]
pub enum TransportError {
    ClientConfiguration,
    Busy,
    Cooldown,
    Stopped,
    AccessDenied,
    RateLimited { retry_after: Option<String> },
    Redirect,
    HttpStatus(u16),
    Timeout,
    Unavailable,
    UnexpectedContentType,
    Oversized,
    Decode(DecodeError),
}

#[derive(Default)]
struct Gate {
    next_start: Option<Instant>,
    stopped: bool,
}

impl Gate {
    fn reserve(&mut self, now: Instant) -> Result<(), TransportError> {
        if self.stopped {
            return Err(TransportError::Stopped);
        }
        if self.next_start.is_some_and(|next| next > now) {
            return Err(TransportError::Cooldown);
        }
        self.next_start = Some(now + COOLDOWN);
        Ok(())
    }
}

/// Clones share a single request gate. The MCP process must own only one
/// instance. No cookies, redirects, retries, or automatic pagination.
#[derive(Clone)]
pub struct SimthoClient {
    client: Client,
    endpoint: String,
    metadata_endpoint: String,
    frequency_endpoint: String,
    context_endpoint: String,
    wordlist_endpoint: String,
    discovery_base: String,
    sedra_base: String,
    gate: Arc<Mutex<Gate>>,
}

impl SimthoClient {
    /// Construction is inert. Use only bounded public read-only operations
    /// under the documented development policy.
    pub fn for_simtho() -> Result<Self, TransportError> {
        Self::build(
            CONCORDANCE_URL.to_owned(),
            FULLREF_URL.to_owned(),
            FREQUENCY_URL.to_owned(),
            CONTEXT_URL.to_owned(),
            WORDLIST_URL.to_owned(),
            DISCOVERY_BASE.to_owned(),
            DEADLINE,
        )
    }

    fn build(
        endpoint: String,
        metadata_endpoint: String,
        frequency_endpoint: String,
        context_endpoint: String,
        wordlist_endpoint: String,
        discovery_base: String,
        timeout: Duration,
    ) -> Result<Self, TransportError> {
        let client = Client::builder()
            .user_agent(concat!("simtho-mcp/", env!("CARGO_PKG_VERSION")))
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .no_proxy()
            .connect_timeout(Duration::from_secs(5))
            .timeout(timeout)
            .build()
            .map_err(|_| TransportError::ClientConfiguration)?;
        Ok(Self {
            client,
            endpoint,
            metadata_endpoint,
            frequency_endpoint,
            context_endpoint,
            wordlist_endpoint,
            discovery_base,
            sedra_base: SEDRA_BASE.to_owned(),
            gate: Arc::new(Mutex::new(Gate::default())),
        })
    }

    pub async fn search(
        &self,
        request: &BasicRequest,
    ) -> Result<SimthoConcordance, TransportError> {
        let builder = if request.uses_view() {
            self.client
                .get(format!("{}view", self.discovery_base))
                .query(&request.view_parameters())
        } else {
            self.client
                .post(&self.endpoint)
                .query(&request.query_parameters())
                .form(&request.form_parameters())
        };
        self.fetch(builder, MAX_RESPONSE_BYTES, |body| {
            decode_concordance(request, body)
        })
        .await
    }

    pub async fn catalogue(
        &self,
        request: &CatalogueRequest,
    ) -> Result<CataloguePage, TransportError> {
        let builder = self
            .client
            .post(&self.endpoint)
            .query(&request.query_parameters())
            .form(&request.form_parameters());
        self.fetch(builder, MAX_CATALOGUE_BYTES, |body| {
            decode_catalogue(request, body)
        })
        .await
    }

    pub async fn metadata(&self, request: &MetadataRequest) -> Result<HitMetadata, TransportError> {
        let builder = self
            .client
            .get(&self.metadata_endpoint)
            .query(&request.query_parameters());
        self.fetch(builder, MAX_METADATA_BYTES, |body| {
            decode_fullref(request, body)
        })
        .await
    }

    pub async fn frequency(
        &self,
        request: &FrequencyRequest,
    ) -> Result<FrequencyTable, TransportError> {
        let builder = self
            .client
            .post(&self.frequency_endpoint)
            .query(&request.query_parameters())
            .form(&request.form_parameters());
        self.fetch(builder, MAX_FREQUENCY_BYTES, |body| {
            decode_frequency(request, body)
        })
        .await
    }

    pub async fn context(
        &self,
        request: &ContextRequest,
    ) -> Result<ExtendedContext, TransportError> {
        let builder = self
            .client
            .get(&self.context_endpoint)
            .query(&request.query_parameters());
        self.fetch(builder, MAX_CONTEXT_BYTES, |body| {
            decode_context(request, body)
        })
        .await
    }

    pub async fn wordlist(&self, request: &WordlistRequest) -> Result<Wordlist, TransportError> {
        let builder = self
            .client
            .get(&self.wordlist_endpoint)
            .query(&request.query_parameters());
        self.fetch(builder, MAX_WORDLIST_BYTES, |body| {
            decode_wordlist(request, body)
        })
        .await
    }

    pub async fn collocations(
        &self,
        request: &CollocationRequest,
    ) -> Result<CollocationTable, TransportError> {
        let builder = self
            .client
            .post(format!("{}collx", self.discovery_base))
            .query(&request.query_parameters())
            .form(&request.form_parameters());
        self.fetch(builder, MAX_COLLOCATION_BYTES, |body| {
            decode_collocations(request, body)
        })
        .await
    }

    pub async fn keywords(&self, request: &KeywordRequest) -> Result<KeywordTable, TransportError> {
        let builder = self
            .client
            .post(format!("{}extract_keywords", self.discovery_base))
            .query(&request.query_parameters())
            .form(&request.form_parameters());
        self.fetch(builder, MAX_KEYWORD_BYTES, |body| {
            decode_keywords(request, body)
        })
        .await
    }

    pub async fn list_corpora(&self) -> Result<CorpusList, TransportError> {
        let builder = self
            .client
            .get(format!("{}corpora", self.discovery_base))
            .query(&[("format", "json")]);
        self.fetch(builder, MAX_DISCOVERY_BYTES, decode_corpora)
            .await
    }

    pub async fn corpus_info(&self, corpus: CorpusId) -> Result<LiveCorpusInfo, TransportError> {
        let builder = self
            .client
            .get(format!("{}corp_info", self.discovery_base))
            .query(&[("corpname", corpus.name()), ("format", "json")]);
        self.fetch(builder, MAX_DISCOVERY_BYTES, |body| {
            decode_corpus_info(corpus, body)
        })
        .await
    }

    /// One SEDRA lookup, sharing the SIMTHO request gate and response bounds.
    pub async fn sedra(&self, request: &SedraRequest) -> Result<serde_json::Value, TransportError> {
        let url = request
            .url(&self.sedra_base)
            .map_err(|_| TransportError::ClientConfiguration)?;
        let builder = self.client.get(url);
        self.fetch(builder, MAX_SEDRA_BYTES, |body| decode_sedra(request, body))
            .await
    }

    async fn fetch<T>(
        &self,
        builder: RequestBuilder,
        limit: usize,
        decode: impl FnOnce(&[u8]) -> Result<T, DecodeError>,
    ) -> Result<T, TransportError> {
        let mut gate = self.gate.try_lock().map_err(|_| TransportError::Busy)?;
        gate.reserve(Instant::now())?;
        let mut response = builder
            .header(header::ACCEPT, "application/json")
            .send()
            .await
            .map_err(request_error)?;

        let status = response.status();
        if status == StatusCode::FORBIDDEN || status == StatusCode::UNAUTHORIZED {
            gate.stopped = true;
            return Err(TransportError::AccessDenied);
        }
        if status == StatusCode::TOO_MANY_REQUESTS {
            gate.stopped = true;
            let retry_after = response
                .headers()
                .get(header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            return Err(TransportError::RateLimited { retry_after });
        }
        if status.is_redirection() {
            return Err(TransportError::Redirect);
        }
        if !status.is_success() {
            // Pause the entire client on upstream overload, not just this route.
            if status == StatusCode::SERVICE_UNAVAILABLE {
                gate.stopped = true;
            }
            return Err(TransportError::HttpStatus(status.as_u16()));
        }
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if content_type != "application/json"
            && content_type != "text/json"
            && !(content_type.starts_with("application/") && content_type.ends_with("+json"))
        {
            return Err(TransportError::UnexpectedContentType);
        }
        if response
            .content_length()
            .is_some_and(|size| size > limit as u64)
        {
            return Err(TransportError::Oversized);
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(request_error)? {
            if chunk.len() > limit - body.len() {
                return Err(TransportError::Oversized);
            }
            body.extend_from_slice(&chunk);
        }
        // Keep the gate held through decoding. Never turn errors into zero hits.
        decode(&body).map_err(TransportError::Decode)
    }
}

fn request_error(error: reqwest::Error) -> TransportError {
    // Do not expose reqwest URLs, query strings, or server error pages.
    if error.is_timeout() {
        TransportError::Timeout
    } else {
        TransportError::Unavailable
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::thread;

    // Isolated research branch only. Reuses the actual client gate; no
    // values, arbitrary field names, lexical records or response bodies logged.
    #[tokio::test]
    #[ignore = "explicit one-shot SEDRA endpoint research"]
    async fn sedra_root_definitions_shape_only() {
        use serde_json::{Value, json};

        fn kind(value: &Value) -> &'static str {
            match value {
                Value::Null => "null",
                Value::Bool(_) => "bool",
                Value::Number(_) => "number",
                Value::String(_) => "string",
                Value::Array(_) => "array",
                Value::Object(_) => "object",
            }
        }

        fn shape(value: &Value) -> Value {
            let keys = [
                "id", "root", "lexeme", "word", "syriac", "lexemes", "words",
                "glosses", "etymologies", "category", "categoryType", "categoryTypes",
                "category_types", "languages", "kaylos", "stems", "tenses",
                "numbers", "persons", "genders", "states", "vowels", "sources",
                "authors", "transliterationSchemes", "transliteration_schemes",
                "transliterationPatterns", "transliteration_patterns", "conjugations",
                "conjugationTemplates", "conjugation_templates", "definitions",
                "name", "description", "error", "message",
            ];
            let mut fields = serde_json::Map::new();
            if let Some(record) = value.as_object() {
                for key in keys {
                    if let Some(field) = record.get(key) {
                        let mut info = json!({"type": kind(field)});
                        if let Some(items) = field.as_array() {
                            info["count"] = json!(items.len());
                            if let Some(first) = items.first() {
                                info["item_type"] = json!(kind(first));
                            }
                        }
                        if let Some(object) = field.as_object() {
                            info["field_count"] = json!(object.len());
                            if key == "root" {
                                info["id_matches_requested_root"] =
                                    json!(object.get("id").and_then(Value::as_u64) == Some(5));
                            }
                        }
                        if key == "id" {
                            info["matches_requested_root"] = json!(field.as_u64() == Some(5));
                        }
                        fields.insert(key.to_owned(), info);
                    }
                }
                json!({"type": "object", "field_count": record.len(), "fields": fields})
            } else {
                json!({"type": kind(value)})
            }
        }

        fn parse(body: &[u8]) -> Result<Value, DecodeError> {
            let value: Value =
                serde_json::from_slice(body).map_err(|_| DecodeError::InvalidJsonOrShape)?;
            if value.get("error").is_some_and(|error| !error.is_null())
                || value.as_array().is_some_and(|rows| {
                    rows.iter().any(|row| row.get("error").is_some_and(|error| !error.is_null()))
                })
            {
                return Err(DecodeError::UpstreamError);
            }
            if !value.is_object() && !value.is_array() {
                return Err(DecodeError::InvalidJsonOrShape);
            }
            Ok(value)
        }

        assert_eq!(std::env::var("SIMTHO_ENABLE_LIVE").as_deref(), Ok("1"));
        assert_eq!(std::env::var("SIMTHO_ACCESS_POLICY_REVIEWED").as_deref(), Ok("1"));
        let client = SimthoClient::for_simtho().unwrap();
        for (index, path) in ["root/5.json", "definitions.json"].into_iter().enumerate() {
            if index != 0 {
                tokio::time::sleep(COOLDOWN).await;
            }
            let start = Instant::now();
            let value = client
                .fetch(client.client.get(format!("{SEDRA_BASE}{path}")), MAX_SEDRA_BYTES, parse)
                .await
                .expect("bounded lookup failed; stop without retry");
            let mut summary = json!({"endpoint": path, "type": kind(&value),
                "elapsed_ms": start.elapsed().as_millis()});
            if let Some(records) = value.as_array() {
                summary["record_count"] = json!(records.len());
                summary["sample_shapes"] = json!(records.iter().take(2).map(shape).collect::<Vec<_>>());
            } else {
                summary["shape"] = shape(&value);
            }
            println!("{}", summary);
            // Empty/unexpected root response is a stop, not proof of absence.
            if index == 0 {
                assert!(value.as_array().is_some_and(|rows| !rows.is_empty()) || value.as_object().is_some_and(|row| !row.is_empty()));
            }
        }
    }

    fn request() -> BasicRequest {
        BasicRequest::new("ܡܠܟܐ".into(), 1, 2).unwrap()
    }

    fn mock(
        status: &str,
        headers: &str,
        body: Vec<u8>,
        delay: Duration,
    ) -> (SimthoClient, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let status = status.to_owned();
        let headers = headers.to_owned();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut reader = BufReader::new(&mut stream);
            let mut head = String::new();
            loop {
                let mut line = String::new();
                assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                if line == "\r\n" {
                    break;
                }
                head.push_str(&line);
            }
            let length = head
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .map(|(_, value)| value.trim().parse::<usize>().unwrap())
                .unwrap_or(0);
            let mut form = vec![0; length];
            reader.read_exact(&mut form).unwrap();
            drop(reader);
            thread::sleep(delay);
            let prefix = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{headers}\r\n");
            // Timeouts and early rejection may close the socket before writing.
            let _ = stream.write_all(prefix.as_bytes());
            let _ = stream.write_all(&body);
            head.push('\n');
            head.push_str(&String::from_utf8(form).unwrap());
            head
        });
        let mut client = SimthoClient::build(
            format!("http://{address}/concordance"),
            format!("http://{address}/fullref"),
            format!("http://{address}/freqml"),
            format!("http://{address}/widectx"),
            format!("http://{address}/wordlist"),
            format!("http://{address}/"),
            DEADLINE,
        )
        .unwrap();
        client.sedra_base = format!("http://{address}/api/");
        (client, handle)
    }

    pub(crate) fn fixed(
        status: &str,
        body: Vec<u8>,
        extra: &str,
    ) -> (SimthoClient, thread::JoinHandle<String>) {
        let headers = format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n{extra}",
            body.len()
        );
        mock(status, &headers, body, Duration::ZERO)
    }

    #[tokio::test]
    async fn posts_encoded_request_and_decodes_realistic_fixture() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_simtho.json").to_vec(),
            "",
        );
        let clone = client.clone();
        let result = client.search(&request()).await.unwrap();
        assert_eq!(result.hits.len(), 2);
        assert_eq!(result.reported_occurrences, Some(3));
        assert_eq!(result.possible_duplicates().len(), 1);
        assert_eq!(
            clone.search(&request()).await.unwrap_err(),
            TransportError::Cooldown
        );
        let raw = server.join().unwrap();
        let path = raw
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap();
        assert!(raw.starts_with("POST "));
        let url = reqwest::Url::parse(&format!("http://localhost{path}")).unwrap();
        let params: std::collections::BTreeMap<_, _> = url.query_pairs().collect();
        assert_eq!(params["refs"], "=doc.id");
        assert_eq!(params["pagesize"], "2");
        assert!(params["json"].contains("ܡܠܟܐ"));
        assert!(!raw.to_ascii_lowercase().contains("\ncookie:"));
        assert!(raw.contains("results_url=https%3A%2F%2F"));
    }

    #[tokio::test]
    async fn access_denial_and_rate_limit_stop_shared_client() {
        for (status, expected, headers) in [
            ("403 Forbidden", TransportError::AccessDenied, ""),
            (
                "429 Too Many Requests",
                TransportError::RateLimited {
                    retry_after: Some("60".into()),
                },
                "Retry-After: 60\r\n",
            ),
        ] {
            let (client, server) = fixed(status, Vec::new(), headers);
            assert_eq!(client.search(&request()).await.unwrap_err(), expected);
            assert_eq!(
                client.clone().search(&request()).await.unwrap_err(),
                TransportError::Stopped
            );
            server.join().unwrap();
        }
    }

    #[tokio::test]
    async fn redirect_and_invalid_json_are_errors() {
        let (client, server) = fixed(
            "302 Found",
            Vec::new(),
            "Location: https://example.invalid/\r\n",
        );
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Redirect
        );
        server.join().unwrap();
        let (client, server) = fixed("200 OK", b"{".to_vec(), "");
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Decode(DecodeError::InvalidJsonOrShape)
        );
        server.join().unwrap();
    }

    #[tokio::test]
    async fn body_limit_applies_without_content_length() {
        let data = vec![b'x'; MAX_RESPONSE_BYTES + 1];
        let (client, server) = mock(
            "200 OK",
            "Content-Type: application/json\r\n",
            data,
            Duration::ZERO,
        );
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Oversized
        );
        server.join().unwrap();
    }

    #[tokio::test]
    async fn html_and_http_errors_are_not_empty_concordances() {
        let (client, server) = mock(
            "200 OK",
            "Content-Type: text/html\r\nContent-Length: 6\r\n",
            b"<html>".to_vec(),
            Duration::ZERO,
        );
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::UnexpectedContentType
        );
        server.join().unwrap();
        let (client, server) = fixed("503 Service Unavailable", Vec::new(), "");
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::HttpStatus(503)
        );
        assert_eq!(
            client.clone().search(&request()).await.unwrap_err(),
            TransportError::Stopped
        );
        server.join().unwrap();
    }

    #[tokio::test]
    async fn concurrent_call_is_rejected_without_queueing() {
        let (client, server) = mock(
            "200 OK",
            "Content-Type: application/json\r\n",
            b"{}".to_vec(),
            Duration::from_millis(50),
        );
        // Hold the shared gate directly to avoid a timing-dependent test.
        let guard = client.gate.lock().await;
        assert_eq!(
            client.clone().search(&request()).await.unwrap_err(),
            TransportError::Busy
        );
        drop(guard);
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Decode(DecodeError::InvalidJsonOrShape)
        );
        server.join().unwrap();
    }

    #[tokio::test]
    async fn response_timeout_is_not_zero_results() {
        let (client, server) = mock(
            "200 OK",
            "Content-Type: application/json\r\n",
            b"{}".to_vec(),
            Duration::from_millis(250),
        );
        let client = SimthoClient::build(
            client.endpoint,
            client.metadata_endpoint,
            client.frequency_endpoint,
            client.context_endpoint,
            client.wordlist_endpoint,
            client.discovery_base,
            Duration::from_millis(50),
        )
        .unwrap();
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Timeout
        );
        server.join().unwrap();
    }

    #[tokio::test]
    async fn metadata_uses_get_and_shares_search_cooldown() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_fullref.json").to_vec(),
            "",
        );
        let metadata_request = MetadataRequest::new(42, "SYNTHETIC".into()).unwrap();
        let response = client.metadata(&metadata_request).await.unwrap();
        assert_eq!(response.document_id, "SYNTHETIC");
        assert_eq!(response.token_position, 42);
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Cooldown
        );
        let raw = server.join().unwrap();
        assert!(raw.starts_with("GET /fullref?corpname=simthoV4&pos=42 "));
        assert!(!raw.to_ascii_lowercase().contains("\ncookie:"));
    }

    #[tokio::test]
    async fn metadata_refusal_stops_concordance_access() {
        let (client, server) = fixed("403 Forbidden", Vec::new(), "");
        let metadata_request = MetadataRequest::new(42, "SYNTHETIC".into()).unwrap();
        assert_eq!(
            client.metadata(&metadata_request).await.unwrap_err(),
            TransportError::AccessDenied
        );
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Stopped
        );
        server.join().unwrap();
    }

    #[tokio::test]
    async fn frequency_posts_and_shares_cooldown_with_metadata() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_frequency.json").to_vec(),
            "",
        );
        let frequency = crate::frequency::tests::request();
        let result = client.frequency(&frequency).await.unwrap();
        assert_eq!(result.rows[0].frq, 7);
        let metadata = MetadataRequest::new(42, "SYNTHETIC".into()).unwrap();
        assert_eq!(
            client.metadata(&metadata).await.unwrap_err(),
            TransportError::Cooldown
        );
        let raw = server.join().unwrap();
        assert!(raw.starts_with("POST /freqml?"));
        assert!(raw.contains("ml1attr=doc.id"));
        assert!(raw.contains("fmaxitems=5"));
    }

    #[tokio::test]
    async fn context_get_shares_gate_and_ignores_expansion_links() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_context.json").to_vec(),
            "",
        );
        let context = crate::context::tests::request();
        let response = client.context(&context).await.unwrap();
        assert_eq!(response.segments.len(), 3);
        assert_eq!(response.token_position, 42);
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Cooldown
        );
        let raw = server.join().unwrap();
        assert!(raw.starts_with("GET /widectx?"));
        assert!(raw.contains("detail_left_ctx=25"));
        assert!(raw.contains("detail_right_ctx=25"));
    }

    #[test]
    fn gate_allows_at_most_six_starts_per_minute_without_bursts() {
        let start = Instant::now();
        let mut gate = Gate::default();
        for n in 0..6 {
            let at = start + Duration::from_secs(n * 10);
            assert_eq!(gate.reserve(at), Ok(()));
            assert_eq!(
                gate.reserve(at + Duration::from_secs(9)),
                Err(TransportError::Cooldown)
            );
        }
        assert_eq!(gate.reserve(start + Duration::from_secs(60)), Ok(()));
        gate.stopped = true;
        assert_eq!(
            gate.reserve(start + Duration::from_secs(120)),
            Err(TransportError::Stopped)
        );
    }
    #[tokio::test]
    async fn wordlist_get_uses_shared_gate_and_encoded_pattern() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_wordlist.json").to_vec(),
            "",
        );
        let result = client
            .wordlist(&crate::wordlist::tests::request())
            .await
            .unwrap();
        assert_eq!(result.rows[0].frq, 7);
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Cooldown
        );
        let raw = server.join().unwrap();
        assert!(raw.starts_with("GET /wordlist?"));
        assert!(raw.contains("wlattr=lc"));
        assert!(raw.contains("wlmaxitems=5"));
    }
    #[tokio::test]
    async fn discovery_shares_the_request_gate() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_corpora.json").to_vec(),
            "",
        );
        assert_eq!(client.list_corpora().await.unwrap().corpora.len(), 3);
        assert_eq!(
            client.corpus_info(CorpusId::V4).await.unwrap_err(),
            TransportError::Cooldown
        );
        assert!(
            server
                .join()
                .unwrap()
                .starts_with("GET /corpora?format=json")
        );
    }

    #[tokio::test]
    async fn info_uses_explicit_corpus() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_corpus_info.json").to_vec(),
            "",
        );
        assert_eq!(
            client.corpus_info(CorpusId::V4).await.unwrap().corpus,
            CorpusId::V4
        );
        assert!(
            server
                .join()
                .unwrap()
                .starts_with("GET /corp_info?corpname=simthoV4&format=json")
        );
    }
    #[tokio::test]
    async fn catalogue_uses_concordance_gate_and_returns_joint_metadata() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_catalogue.json").to_vec(),
            "",
        );
        let page = client
            .catalogue(&crate::catalogue::tests::request())
            .await
            .unwrap();
        assert_eq!(page.records.len(), 2);
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Cooldown
        );
        let raw = server.join().unwrap();
        assert!(raw.starts_with("POST "));
        assert!(raw.contains("refs=%3Ddoc.id%2C%3Ddoc.Author%2C%3Ddoc.WorkingTitle"));
    }
    #[tokio::test]
    async fn collocations_share_gate_and_preserve_counts() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_collocations.json").to_vec(),
            "",
        );
        let result = client
            .collocations(&crate::collocations::tests::request())
            .await
            .unwrap();
        assert_eq!(result.rows[0].candidate_count, 12);
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Cooldown
        );
        let raw = server.join().unwrap();
        assert!(raw.starts_with("POST /collx?"));
        assert!(raw.contains("cbgrfns=t&cbgrfns=m"));
    }
    #[tokio::test]
    async fn keywords_uses_shared_gate_and_explicit_version_pair() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_keywords.json").to_vec(),
            "",
        );
        let result = client
            .keywords(&crate::keywords::tests::request())
            .await
            .unwrap();
        assert_eq!(result.rows[0].focus_frequency, 6);
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Cooldown
        );
        let raw = server.join().unwrap();
        assert!(raw.starts_with("POST /extract_keywords?"));
        assert!(raw.contains("ref_corpname=simthoV3b"));
        assert!(raw.contains("icase=0"));
    }
    #[tokio::test]
    async fn sorted_view_uses_shared_gate_and_repeated_query_parameters() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_sorted_view.json").to_vec(),
            "",
        );
        let sorted = BasicRequest::cql(
            &crate::query::QueryInput {
                kind: crate::query::QueryKind::Word,
                text: "ܡܠܟܐ".into(),
            },
            1,
            2,
        )
        .unwrap()
        .with_right_word_sort(true)
        .unwrap();
        let result = client.search(&sorted).await.unwrap();
        assert_eq!(result.hits[0].toknum, Some(84));
        assert_eq!(
            client.search(&request()).await.unwrap_err(),
            TransportError::Cooldown
        );
        let raw = server.join().unwrap();
        assert!(raw.starts_with("GET /view?"));
        assert!(raw.contains("&q=sword%2F+1%3E0"));
    }
}
