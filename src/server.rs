//! MCP tool layer. Live requests are opt-in at process startup.
use crate::bonito::{DecodeError, REPORTED_CORPUS};
use crate::catalogue::{CatalogueRequest, DocumentFilter};
use crate::clock::utc_timestamp;
use crate::collocations::{CollocationOptions, CollocationRequest};
use crate::context::ContextRequest;
use crate::corpus::CorpusId;
use crate::export::{PageExport, export_page};
use crate::keywords::{KeywordOptions, KeywordRequest};
use crate::metadata::MetadataRequest;
use crate::provenance::{SourceLocator, source_locators};
use crate::query::{MetadataFilter, QueryInput, QueryKind, preview};
use crate::sedra::SedraRequest;
use crate::sedra_local::{LocalRelease, MatchMode, RecordKind, open_release};
use crate::sedra_match::{CalEntry, links};
use crate::simtho_request::{
    BasicRequest, FrequencyAttribute, FrequencyContext, FrequencyRequest, FrequencySort,
    NextWordFilter,
};
use crate::simtho_response::{
    OverlappingHits, PageNavigation, PossibleDuplicate, ResultCoverage, SimthoConcordance,
};
use crate::transport::{LiveGateState, SimthoClient, TransportError};
use crate::wordlist::{MetadataAttribute, WordlistAttribute, WordlistRequest};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    tool, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;
use tokio::sync::OnceCell;

#[derive(Clone)]
pub struct Simtho {
    client: Option<SimthoClient>,
    local_sedra: Option<Arc<LocalSedra>>,
}

/// A SEDRA release folder, verified and indexed at the first local lookup.
struct LocalSedra {
    folder: PathBuf,
    release: OnceCell<LocalRelease>,
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    5
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchInput {
    /// ANDed exact metadata conditions; requires explicit literal kind.
    #[serde(default)]
    pub metadata_filters: Vec<MetadataFilter>,
    /// Sort globally by word immediately following KWIC (V4 CQL mode only).
    #[serde(default)]
    pub sort_right_word: bool,
    /// Include or exclude the exact next logical token; may combine with sorting.
    pub next_word_filter: Option<NextWordFilter>,
    /// Include or exclude the exact previous logical token; cannot combine with next filter or sort.
    pub previous_word_filter: Option<NextWordFilter>,
    /// Also serialize this retrieved page as TSV with JSON cells. No additional requests.
    #[serde(default)]
    pub export_tsv: bool,
    /// Also return each hit as SIMTHO's own list of tokens (`Left`, `Kwic`, `Right`), with marks
    /// such as sentence boundaries. Much longer; the text itself is in before, match and
    /// after. Always returned with lexical attributes, or if SIMTHO reports no reading direction.
    #[serde(default)]
    pub include_segments: bool,
    /// Corpus identity; pass the same ID from source locators. Defaults to v1.0.
    #[serde(default)]
    pub corpus: CorpusId,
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
    /// Request the provider's raw word/lc/lemma display; shorter context.
    #[serde(default)]
    pub include_lexical_attributes: bool,
    /// Include raw POS display along with word/lc/lemma (v1.0 only).
    #[serde(default)]
    pub include_pos: bool,
    /// Width of the text before the match, 1–50 in provider # units, not verified token counts.
    pub left_context: Option<u32>,
    /// Width of the text after the match, 1–50 in provider # units.
    pub right_context: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CqlInput {
    /// Sort globally by word immediately following KWIC (V4, word display, fixed context).
    #[serde(default)]
    pub sort_right_word: bool,
    /// Include or exclude the exact next logical token; may combine with sorting.
    pub next_word_filter: Option<NextWordFilter>,
    /// Include or exclude the exact previous logical token; cannot combine with next filter or sort.
    pub previous_word_filter: Option<NextWordFilter>,
    /// Also serialize this retrieved page as TSV with JSON cells. No additional requests.
    #[serde(default)]
    pub export_tsv: bool,
    /// Also return each hit as SIMTHO's own list of tokens (`Left`, `Kwic`, `Right`), with marks
    /// such as sentence boundaries. Much longer; the text itself is in before, match and
    /// after. Always returned with lexical attributes, or if SIMTHO reports no reading direction.
    #[serde(default)]
    pub include_segments: bool,
    /// Corpus identity; pass the same ID from source locators. Defaults to v1.0.
    #[serde(default)]
    pub corpus: CorpusId,
    /// Expert CQL. Use selective lexical constraints; avoid corpus-wide queries.
    pub cql: String,
    /// Up to three conditions on the work, all of which must hold, such as
    /// `[{"field":"period","value":"4th c."}]`. Only after a plain sequence of tokens.
    #[serde(default)]
    pub metadata_filters: Vec<MetadataFilter>,
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    /// Request raw word/lc/lemma display, not disambiguated morphological analysis.
    #[serde(default)]
    pub include_lexical_attributes: bool,
    /// Include raw POS display along with word/lc/lemma (v1.0 only).
    #[serde(default)]
    pub include_pos: bool,
    /// Width of the text before the match, 1–50 in provider # units, not verified token counts.
    pub left_context: Option<u32>,
    /// Width of the text after the match, 1–50 in provider # units.
    pub right_context: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MetadataInput {
    /// Corpus identity; pass the same ID from source locators. Defaults to v1.0.
    #[serde(default)]
    pub corpus: CorpusId,
    /// Token position from the source locator of a returned concordance hit.
    pub token_position: u64,
    /// Exact document_id from the same hit. Reject mismatches.
    pub document_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FrequencyInput {
    /// Match or immediate logical neighbor; extended options require a single word grouping in V4.
    #[serde(default)]
    pub context: FrequencyContext,
    /// Frequency ranking or first grouping value (single word grouping in V4).
    #[serde(default)]
    pub sort: FrequencySort,
    /// Corpus identity; pass the same ID from source locators. Defaults to v1.0.
    #[serde(default)]
    pub corpus: CorpusId,
    /// Selective CQL. Avoid broad or corpus-wide queries.
    pub cql: String,
    /// One to three distinct grouping attributes.
    pub attributes: Vec<FrequencyAttribute>,
    #[serde(default = "default_page")]
    pub page: u32,
    /// One explicit page of at most 50 rows; default 5.
    #[serde(default = "default_page_size")]
    pub limit: u32,
}

fn default_min_frequency() -> u64 {
    1
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WordlistInput {
    /// Corpus identity; pass the same ID from source locators. Defaults to v1.0.
    #[serde(default)]
    pub corpus: CorpusId,
    pub attribute: WordlistAttribute,
    /// Syriac literal, optionally with .* at its edges (at least two letters for wildcards).
    pub pattern: String,
    #[serde(default = "default_min_frequency")]
    pub min_frequency: u64,
    /// Zero means no maximum.
    #[serde(default)]
    pub max_frequency: u64,
    #[serde(default = "default_page")]
    pub page: u32,
    /// At most 50 rows.
    #[serde(default = "default_page_size")]
    pub limit: u32,
    #[serde(default)]
    pub include_nonwords: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MetadataValuesInput {
    #[serde(default)]
    pub corpus: CorpusId,
    /// The metadata field. Also accepted as `field`.
    #[serde(alias = "field")]
    pub attribute: MetadataAttribute,
    /// Exact metadata value, or a selective literal prefix. No arbitrary regex.
    pub value: String,
    #[serde(default)]
    pub prefix: bool,
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub limit: u32,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentListInput {
    #[serde(default)]
    pub corpus: CorpusId,
    /// The metadata field. Also accepted as `attribute`.
    #[serde(alias = "attribute")]
    pub field: DocumentFilter,
    /// Selective literal or prefix. No arbitrary regex.
    pub value: String,
    #[serde(default)]
    pub prefix: bool,
    #[serde(default = "default_page")]
    pub page: u32,
    /// Maximum five structural records.
    #[serde(default = "default_page_size")]
    pub limit: u32,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CorpusInfoInput {
    /// Explicit discovered corpus identifier. Defaults to v1.0.
    #[serde(default)]
    pub corpus: CorpusId,
}

fn default_context_width() -> u32 {
    25
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContextInput {
    /// Corpus identity; pass the same ID from source locators. Defaults to v1.0.
    #[serde(default)]
    pub corpus: CorpusId,
    /// Corpus token position from an existing concordance hit.
    pub token_position: u64,
    /// Hit length from that same result, 1–12 tokens.
    pub hit_length: u32,
    /// Tokens before the hit, 0–50.
    #[serde(default = "default_context_width")]
    pub left_tokens: u32,
    /// Tokens after the hit, 0–50.
    #[serde(default = "default_context_width")]
    pub right_tokens: u32,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SedraWordInput {
    /// Positive decimal SEDRA word ID or one Syriac spelling, preserving marks.
    pub query: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SedraLexemeInput {
    /// Positive SEDRA lexeme ID (not a SIMTHO token position or word ID).
    pub lexeme_id: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SedraRootInput {
    /// Positive SEDRA root ID (not a lexeme, word or SIMTHO ID).
    pub root_id: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SedraLocalSearchInput {
    /// One spelling, written as `mode` expects. Only spaces at the edges are ignored.
    pub query: String,
    /// `exact` Syriac spelling, `provider_key` for SEDRA's letters-only key (words only), `cal_code` for SEDRA's CAL-code transliteration (consonants only, such as `mlk)`), or `meaning` for whole words of a meaning such as `king` (lexemes only).
    pub mode: MatchMode,
    /// Search `word` forms, `lexeme` headwords or `root`s.
    pub kind: RecordKind,
    /// Records to skip.
    #[serde(default)]
    pub offset: usize,
    /// 1-50 records; default 5.
    #[serde(default = "default_local_limit")]
    pub limit: usize,
}

fn default_local_limit() -> usize {
    5
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SedraMatchInput {
    /// CAL lemma key, copied exactly, such as `mdynh N`. It identifies the entry and is not compared.
    pub lemma_key: String,
    /// The entry's `headwords` from CAL-MCP, all of them, such as `["mdynh", "mdyntˀ"]`.
    pub headwords: Vec<String>,
    /// The entry's part of speech in CAL, such as `n.f.`.
    #[serde(default)]
    pub part_of_speech: Option<String>,
    /// The entry's English gloss in CAL. Without it no link can be strong.
    #[serde(default)]
    pub gloss: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SedraLocalGetInput {
    pub kind: RecordKind,
    /// SEDRA word, lexeme or root ID, matching `kind`.
    pub id: u64,
}

#[derive(Serialize)]
struct SearchOutput {
    query_url: String,
    query_url_scope: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_export: Option<PageExport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_export_error: Option<&'static str>,
    scope: &'static str,
    reported_zero: bool,
    returned_hits: usize,
    result_coverage: ResultCoverage,
    page_navigation: PageNavigation,
    possible_duplicates: Vec<PossibleDuplicate>,
    overlapping_hits: Vec<OverlappingHits>,
    source_locators: Vec<SourceLocator>,
    concordance: SimthoConcordance,
}

impl Simtho {
    pub fn new(client: Option<SimthoClient>) -> Self {
        Self {
            client,
            local_sedra: None,
        }
    }

    pub fn with_local_sedra(mut self, folder: Option<PathBuf>) -> Self {
        self.local_sedra = folder.map(|folder| {
            Arc::new(LocalSedra {
                folder,
                release: OnceCell::new(),
            })
        });
        self
    }

    async fn local_release(&self) -> Result<&LocalRelease, CallToolResult> {
        let Some(local) = &self.local_sedra else {
            return Err(error(
                "local_data_not_configured",
                "No local SEDRA release. Download one from https://sedra.bethmardutho.org/pages/downloads.html, unpack it and start the server with --sedra-data FOLDER.",
            ));
        };
        local
            .release
            .get_or_try_init(|| async {
                let folder = local.folder.clone();
                tokio::task::spawn_blocking(move || open_release(&folder)).await?
            })
            .await
            .map_err(|failure| {
                error(
                    "invalid_local_data",
                    &format!("The local SEDRA release cannot be used: {failure:#}"),
                )
            })
    }

    async fn execute_sedra(&self, request: SedraRequest) -> CallToolResult {
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "No live retrieval. Explicitly enable bounded live access in the local server configuration.",
            );
        };
        let Ok(url) = request.source_url() else {
            return error("invalid_query", "Could not construct SEDRA lookup URL.");
        };
        match client.sedra(&request).await {
            Ok(payload) => {
                let output = serde_json::json!({
                    "provider": "SEDRA, Beth Mardutho: The Syriac Institute",
                    "citation": "Sedra, edited by George A. Kiraz and James Bennett. Beth Mardutho: The Syriac Institute. Live API; release not pinned.",
                    "api_contract": "SEDRA IV-compatible API; current data, release not pinned",
                    "data_license": "CC BY-NC 4.0",
                    "source_url": url.as_str(),
                    "scope": "Upstream lookup response, not a disambiguated analysis or a corpus attestation. IDs are SEDRA IDs, not SIMTHO token positions. No inferred cross-resource mapping. An empty array is an upstream response, not evidence of lexicon or corpus absence.",
                    "payload": payload
                });
                live_success(&output, SEDRA_SOURCE, Some(url.as_str()))
            }
            Err(TransportError::HttpStatus(503)) => error(
                "access_stopped",
                "SEDRA returned HTTP 503; shared live client stopped. Do not retry automatically.",
            ),
            Err(TransportError::HttpStatus(status)) => error(
                "upstream_http_status",
                &format!("SEDRA request returned HTTP {status}. No lookup conclusion."),
            ),
            Err(failure) => {
                if describe_failure(&failure).0 == "upstream_unavailable" {
                    error("upstream_unavailable", "SEDRA request failed.")
                } else {
                    failed(client, &failure)
                }
            }
        }
    }

    async fn execute(
        &self,
        request: BasicRequest,
        export_tsv: bool,
        include_segments: bool,
    ) -> CallToolResult {
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "No live retrieval. Explicitly enable bounded live access in the local server configuration.",
            );
        };
        match client.search(&request).await {
            Ok(concordance) => {
                let (page_export, page_export_error) = if export_tsv {
                    match export_page(request.corpus(), &concordance) {
                        Ok(export) => (Some(export), None),
                        Err(message) => (None, Some(message)),
                    }
                } else {
                    (None, None)
                };
                let output = SearchOutput {
                    query_url: request.query_url(),
                    query_url_scope: "Locally generated SIMTHO link to reopen the original query; does not encode server sorting, context filters, page or display settings. One replay in a browser gave the same query and count.",
                    page_export,
                    page_export_error,
                    scope: "One SIMTHO response page; occurrence counts are not unique literary attestations. reported_zero means the provider explicitly reported a finished zero count, not independently established absence. Coverage can remain unknown. Verify OCR and edition locators against the source.",
                    reported_zero: concordance.reported_zero(),
                    returned_hits: concordance.hits.len(),
                    result_coverage: concordance.result_coverage(),
                    page_navigation: concordance.page_navigation(),
                    possible_duplicates: concordance.possible_duplicates(),
                    overlapping_hits: concordance.overlapping_hits(),
                    source_locators: source_locators(request.corpus(), &concordance.hits),
                    concordance,
                };
                // The link would reopen the hits without the filter or the sorting.
                let link = (!request.uses_view()).then_some(output.query_url.as_str());
                let Ok(mut body) = serde_json::to_value(&output) else {
                    return error("serialization_error", "Could not serialize the result.");
                };
                if !include_segments && request.attributes() == "word" {
                    omit_segments(&mut body);
                }
                live_success(&body, SIMTHO_SOURCE, link)
            }
            Err(failure) => failed(client, &failure),
        }
    }
}

#[tool_router(server_handler)]
impl Simtho {
    #[tool(
        description = "Look up a SEDRA word ID or Syriac spelling (consonantal or vocalized) through the IV-compatible API. Returns upstream candidate analyses, not a disambiguated lemma. Requires bounded live access."
    )]
    async fn sedra_lookup_word(
        &self,
        Parameters(input): Parameters<SedraWordInput>,
    ) -> CallToolResult {
        match SedraRequest::word(&input.query) {
            Ok(request) => self.execute_sedra(request).await,
            Err(message) => error("invalid_query", message),
        }
    }

    #[tool(
        description = "Retrieve a SEDRA lexeme by positive numeric lexeme ID. Preserves upstream lexical, grammatical and other fields. Not a SIMTHO identifier. Requires bounded live access."
    )]
    async fn sedra_get_lexeme(
        &self,
        Parameters(input): Parameters<SedraLexemeInput>,
    ) -> CallToolResult {
        match SedraRequest::lexeme(input.lexeme_id) {
            Ok(request) => self.execute_sedra(request).await,
            Err(message) => error("invalid_query", message),
        }
    }

    #[tool(
        description = "Retrieve a SEDRA root by its numeric ID, such as root.id in a sedra_get_lexeme result: its spelling and links to all its lexemes. The number in each link is a lexeme_id for sedra_get_lexeme; open only those the user needs. Not a SIMTHO identifier. Requires bounded live access."
    )]
    async fn sedra_get_root(
        &self,
        Parameters(input): Parameters<SedraRootInput>,
    ) -> CallToolResult {
        match SedraRequest::root(input.root_id) {
            Ok(request) => self.execute_sedra(request).await,
            Err(message) => error("invalid_query", message),
        }
    }

    #[tool(
        description = "Search a SEDRA release the user downloaded, without any network request. Returns SEDRA's own rows, ordered by ID: candidates, not a disambiguated analysis. mode=cal_code matches SEDRA's CAL-code transliteration, which links to CAL-MCP: use a CAL headword without vowels, usually the emphatic one, not the lemma key. A shared spelling is a candidate link, not proof of the same lexeme. mode=meaning finds lexemes by a word of their meaning. No match means no such entry in this release, not that the word is unattested. `records` are SEDRA's rows; `details`, in the same order, names their codes and adds meanings with their source, root and etymologies when the folder has those tables. `missing_tables` lists the tables it lacks: do not guess what an unnamed *_id stands for."
    )]
    async fn sedra_local_search(
        &self,
        Parameters(input): Parameters<SedraLocalSearchInput>,
    ) -> CallToolResult {
        let local = match self.local_release().await {
            Ok(local) => local,
            Err(result) => return result,
        };
        let SedraLocalSearchInput {
            query,
            mode,
            kind,
            offset,
            limit,
        } = input;
        match local.index.search(kind, &query, mode, offset, limit) {
            Ok(page) => {
                let records: Vec<_> = page
                    .ids
                    .iter()
                    .filter_map(|id| local.index.record(kind, *id))
                    .collect();
                let details: Vec<_> = page
                    .ids
                    .iter()
                    .filter_map(|id| local.index.details(kind, *id))
                    .collect();
                local_sedra_success(
                    local,
                    serde_json::json!({
                        "query": query,
                        "mode": mode,
                        "kind": kind,
                        "total": page.total,
                        "offset": offset,
                        "records": records,
                        "details": details,
                        "missing_tables": local.index.missing_tables(),
                    }),
                )
            }
            Err(message) => error("invalid_query", &message.to_string()),
        }
    }

    #[tool(
        description = "Get one word, lexeme or root by SEDRA ID from a SEDRA release the user downloaded, without any network request. `record` is SEDRA's row; `details` names its codes and adds meanings with their source, root and etymologies, or the lexemes of a root, when the folder has those tables. `missing_tables` lists the tables it lacks: do not guess what an unnamed *_id stands for."
    )]
    async fn sedra_local_get(
        &self,
        Parameters(input): Parameters<SedraLocalGetInput>,
    ) -> CallToolResult {
        let local = match self.local_release().await {
            Ok(local) => local,
            Err(result) => return result,
        };
        let record = local.index.record(input.kind, input.id);
        local_sedra_success(
            local,
            serde_json::json!({
                "kind": input.kind,
                "id": input.id,
                "found": record.is_some(),
                "record": record,
                "details": local.index.details(input.kind, input.id),
                "missing_tables": local.index.missing_tables(),
            }),
        )
    }

    #[tool(
        description = "Suggest SEDRA lexemes for one CAL entry, from a SEDRA release the user downloaded and without any network request. Pass the entry's fields as CAL-MCP returned them. Every link is a candidate that names its evidence. strength=strong: same consonants, a shared word in the English meanings and no conflicting part of speech; 56 of 58 such links were right in a sample checked by meaning. strength=weak: about one in three were right where SEDRA has an English meaning, so compare the meanings. If missing_tables lists glosses or languages, every link is weak. Homographs share a spelling: present links as suggestions, never as the same word. No links means no lexeme with that spelling, not that SEDRA lacks the word; ignored_headwords were not looked up."
    )]
    async fn sedra_match_cal_entry(
        &self,
        Parameters(input): Parameters<SedraMatchInput>,
    ) -> CallToolResult {
        let local = match self.local_release().await {
            Ok(local) => local,
            Err(result) => return result,
        };
        let entry = CalEntry {
            lemma_key: &input.lemma_key,
            headwords: &input.headwords,
            part_of_speech: input.part_of_speech.as_deref(),
            gloss: input.gloss.as_deref(),
        };
        match links(&local.index, &entry) {
            Ok(found) => local_sedra_success(
                local,
                serde_json::json!({
                    "lemma_key": input.lemma_key,
                    "links": found.links,
                    "ignored_headwords": found.ignored_headwords,
                    "missing_tables": local.index.missing_tables(),
                }),
            ),
            Err(message) => error("invalid_query", &message.to_string()),
        }
    }

    #[tool(description = "Report SIMTHO corpus and whether live access is configured.")]
    fn simtho_status(&self) -> String {
        let mode = if self.client.is_some() {
            "Live access configured; basic and document-restricted CQL previously verified, current availability not checked."
        } else {
            "No live retrieval; offline mode."
        };
        format!("{mode} Provider: https://simtho.bethmardutho.org/. Corpus: {REPORTED_CORPUS}.")
    }

    #[tool(
        description = "Report the shared SIMTHO/SEDRA process-local live request gate: offline, ready, busy, cooldown (remaining_ms), or stopped. No network request or reservation. A snapshot only; ready does not mean upstream is available. Do not retry automatically or circumvent a stopped gate."
    )]
    fn simtho_live_status(&self) -> CallToolResult {
        #[derive(Serialize)]
        struct Status {
            #[serde(flatten)]
            gate: LiveGateState,
            provider_availability_checked: bool,
            scope: &'static str,
            policy: &'static str,
        }
        let status = Status {
            gate: self
                .client
                .as_ref()
                .map_or(LiveGateState::Offline, SimthoClient::live_gate_state),
            provider_availability_checked: false,
            scope: "Current MCP process only; snapshot does not reserve a slot or guarantee the next call.",
            policy: "One shared SIMTHO/SEDRA request at a time; ten seconds between starts. Do not retry automatically or circumvent a stopped gate.",
        };
        local_success(&status)
    }

    #[tool(
        description = "Return the documented SIMTHO corpus profile and dated validation evidence without contacting the provider. Distinguishes observed schema from published attributes."
    )]
    fn simtho_corpus_info(&self) -> CallToolResult {
        let verified_modes: &[&str] = &[
            "basic",
            "document_restricted_cql",
            "fullref_http",
            "hit_metadata_mcp",
            "frequency_http",
            "frequency_mcp",
            "context_http",
            "context_mcp",
            "lexical_attributes_http",
            "lemma_frequency_http",
            "lexical_attributes_mcp",
            "pagination_mcp",
            "zero_mcp",
            "lemma_mcp",
            "reduced_phrase_mcp",
            "wordlist_http",
            "wordlist_mcp",
            "corpora_http",
            "corp_info_http",
            "corpus_discovery_mcp",
            "legacy_word_metadata_mcp",
            "metadata_values_http",
            "metadata_values_mcp",
            "document_anchor_http",
            "document_catalogue_mcp",
            "collx_http",
            "collx_mcp",
            "keywords_http",
            "keywords_mcp",
            "extended_frequency_display_http",
            "extended_frequency_display_mcp",
            "server_sort_http",
            "typed_filters_sort_mcp",
            "next_word_filter_http",
            "next_word_filter_mcp",
            "previous_word_filter_sort_http",
            "previous_word_filter_sort_mcp",
            "neighbor_frequency_http",
            "neighbor_frequency_mcp",
        ];
        let mut profile = serde_json::json!({
            "corpus": REPORTED_CORPUS,
            "reported_version": "1.0",
            "provider": "Beth Mardutho",
            "homepage": "https://simtho.bethmardutho.org/",
            "source": "https://etcbc.nl/bible/finding-attestations-in-syriac-literature-online-an-assessment-as-of-october-2026/",
            "profile_is_static": true,
            "published_word_count": 25150584,
            "published_positional_attributes": ["word", "lc", "lemma"],
            "documented_structural_attributes": ["doc.id", "doc.Author", "doc.Period", "doc.Translation"],
            "observed_structures": ["doc", "chapter", "para", "title", "section", "verse", "note", "book", "psalm", "subsection", "letter", "page", "line", "lemma", "sublemma", "folio", "column", "volume", "margin", "heading", "footnotes", "s", "stanza", "question", "red", "arabic"],
            "verified_modes": verified_modes,
            "validation_date": "2026-12-03",
            "observed_positional_attributes": ["word", "lc", "lemma", "pos"],
            "lemma_disambiguation": "not established; see corpus-provided raw attr values and docs/lemma-semantics.md",
            "observed_api_version": "open-5.63.9",
            "observed_manatee_version": "2.36.7-open-2.223.6",
            "limitations": "Static evidence, not a live schema refresh; Basic and one document-restricted CQL query, fullref through MCP and one two-level frequency query through both HTTP and MCP have been independently replayed. Corpus matches are not unique literary attestations. Provider metadata is not independently verified. One widectx request through HTTP and MCP is verified; its response does not establish document boundaries. Raw lexical attribute display through HTTP and MCP, and one lc/lemma frequency HTTP request have been verified; morphological disambiguation has not. Pagination, explicit finished zero, literal lemma and reduced phrase queries were also validated in bounded MCP diagnostics."
        });
        for (key, run_id) in [
            ("validation_run", "46981178083"),
            ("cql_validation_run", "46987510252"),
            ("fullref_validation_run", "47006526925"),
            ("metadata_frequency_validation_run", "47074826989"),
            ("frequency_mcp_validation_run", "47078975849"),
            ("context_http_validation_run", "47079843422"),
            ("context_mcp_validation_run", "47080365010"),
            ("lexical_attribute_validation_run", "47081460572"),
            ("lexical_mcp_validation_run", "47083667224"),
            ("pagination_validation_run", "47099014634"),
            ("zero_lemma_phrase_validation_run", "47099624712"),
            ("wordlist_http_validation_run", "47176345213"),
            ("wordlist_mcp_validation_run", "47177253383"),
            ("corpus_discovery_validation_run", "47178254627"),
            ("corpus_discovery_mcp_validation_run", "47179123367"),
            ("legacy_retrieval_validation_run", "47182688965"),
            ("metadata_values_http_validation_run", "47183430937"),
            ("metadata_values_mcp_validation_run", "47185311538"),
            ("document_anchor_http_validation_run", "47188010038"),
            ("document_catalogue_mcp_validation_run", "47188764031"),
            ("collx_http_validation_run", "47189485660"),
            ("collx_mcp_validation_run", "47210890981"),
            ("keywords_http_validation_run", "47211334263"),
            ("keywords_mcp_validation_run", "47212054711"),
            (
                "extended_frequency_display_http_validation_run",
                "47214758296",
            ),
        ] {
            profile[key] = serde_json::Value::String(format!(
                "https://github.com/alexsosn/SIMTHO-MCP/actions/runs/{run_id}"
            ));
        }
        CallToolResult::structured(profile)
    }

    #[tool(
        description = "List live public SIMTHO corpora with provider-reported word, token and document counts. Older corpus schemas expose only word; exact word search and hit metadata verified, other legacy retrieval modes remain candidates. Live access must be enabled."
    )]
    async fn simtho_list_corpora(&self) -> CallToolResult {
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "Enable bounded live access to refresh the corpus list.",
            );
        };
        match client.list_corpora().await {
            Ok(value) => live_success(&value, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Get the live positional and structural attribute schema for a selected SIMTHO corpus. Schema presence does not establish annotation quality or retrieval compatibility. Live access must be enabled."
    )]
    async fn simtho_live_corpus_info(
        &self,
        Parameters(input): Parameters<CorpusInfoInput>,
    ) -> CallToolResult {
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "Enable bounded live access to refresh corpus information.",
            );
        };
        match client.corpus_info(input.corpus).await {
            Ok(value) => live_success(&value, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Preview candidate CQL only. Does not execute a corpus query or verify a hit."
    )]
    fn simtho_preview_query(&self, Parameters(input): Parameters<QueryInput>) -> CallToolResult {
        match preview(&input) {
            Ok(cql) => {
                let mut result = CallToolResult::structured(serde_json::json!({
                    "cql": cql, "executed": false
                }));
                result.content = vec![ContentBlock::text(format!(
                    "UNEXECUTED candidate CQL (not live-verified): {cql}"
                ))];
                result
            }
            Err(message) => error("invalid_query", message),
        }
    }

    #[tool(
        description = "Search one bounded SIMTHO concordance page using basic search or an explicit literal word, reduced word, lemma or phrase mode. Older corpora support verified exact word search and candidate phrase search; use explicit corpus. Quote each hit from before, match and after, which are plain text in reading order. All live tools together start at most one request every 10 seconds: call them one at a time, and after local_throttle wait retry_after_seconds. Also returns source evidence. Live access must be enabled."
    )]
    async fn simtho_search(&self, Parameters(input): Parameters<SearchInput>) -> CallToolResult {
        let request = match input.kind {
            None if !input.metadata_filters.is_empty() => {
                return error(
                    "invalid_query",
                    "Metadata filters require an explicit literal kind.",
                );
            }
            None => BasicRequest::new(input.text, input.page, input.page_size),
            Some(QueryKind::Cql) => {
                return error("invalid_query", "Use simtho_search_cql for expert CQL.");
            }
            Some(kind) => BasicRequest::filtered(
                &QueryInput {
                    kind,
                    text: input.text,
                },
                &input.metadata_filters,
                input.page,
                input.page_size,
            ),
        };
        match request {
            Ok(request) => {
                match request
                    .with_lexical_attributes(input.include_lexical_attributes)
                    .with_display(input.include_pos, input.left_context, input.right_context)
                    .and_then(|request| request.with_corpus(input.corpus))
                    .and_then(|request| request.with_right_word_sort(input.sort_right_word))
                    .and_then(|request| request.with_next_word_filter(input.next_word_filter))
                    .and_then(|request| {
                        request.with_previous_word_filter(input.previous_word_filter)
                    }) {
                    Ok(request) => {
                        self.execute(request, input.export_tsv, input.include_segments)
                            .await
                    }
                    Err(message) => error("invalid_query", message),
                }
            }
            Err(message) => error("invalid_query", message),
        }
    }

    #[tool(
        description = "Retrieve provider-reported metadata for one concordance hit, using its corpus, token_position and exact document_id. Includes available edition, author, page, line and tagging fields. Values may be missing; verify bibliography independently. Live access must be enabled."
    )]
    async fn simtho_hit_metadata(
        &self,
        Parameters(input): Parameters<MetadataInput>,
    ) -> CallToolResult {
        let request = match MetadataRequest::new(input.token_position, input.document_id)
            .and_then(|request| request.with_corpus(input.corpus))
        {
            Ok(request) => request,
            Err(message) => return error("invalid_query", message),
        };
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "No live retrieval. Explicitly enable bounded live access in the local server configuration.",
            );
        };
        match client.metadata(&request).await {
            Ok(metadata) => live_success(&metadata, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Return one bounded frequency table for a selective CQL query, grouped by one to three corpus attributes. Frequencies are provider-reported matches, not unique attestations. No automatic pagination. Live access must be enabled."
    )]
    async fn simtho_frequency(
        &self,
        Parameters(input): Parameters<FrequencyInput>,
    ) -> CallToolResult {
        let request = match FrequencyRequest::new(
            &QueryInput {
                kind: QueryKind::Cql,
                text: input.cql,
            },
            input.attributes,
            input.page,
            input.limit,
        )
        .and_then(|request| request.with_corpus(input.corpus))
        .and_then(|request| request.with_options(input.context, input.sort))
        {
            Ok(request) => request,
            Err(message) => return error("invalid_query", message),
        };
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "No live retrieval. Explicitly enable bounded live access in the local server configuration.",
            );
        };
        match client.frequency(&request).await {
            Ok(table) => live_success(&table, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Find bounded window-based collocates of a selective CQL query. Returns provider cooccurrence counts, candidate counts, T-score and MI. Not a grammatical word sketch; coverage unknown. Word/cooccurrence and lemma/MI modes with +/-2 window verified through MCP; other options are candidates. Live access must be enabled."
    )]
    async fn simtho_collocations(
        &self,
        Parameters(input): Parameters<CollocationOptions>,
    ) -> CallToolResult {
        let request = match CollocationRequest::new(input) {
            Ok(request) => request,
            Err(message) => return error("invalid_query", message),
        };
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "Enable bounded live access for collocations.",
            );
        };
        match client.collocations(&request).await {
            Ok(table) => live_success(&table, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Compare a selective case-sensitive Syriac word pattern across two distinct SIMTHO versions, returning focus/reference frequencies and reported Simple Maths keyness (N=1). Versions overlap; no independence or historical-change claim. Exact word V4/V3b verified through MCP and independent wordlists; other pairs and patterns are candidates. Live access must be enabled."
    )]
    async fn simtho_keywords(
        &self,
        Parameters(input): Parameters<KeywordOptions>,
    ) -> CallToolResult {
        let request = match KeywordRequest::new(input) {
            Ok(request) => request,
            Err(message) => return error("invalid_query", message),
        };
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "Enable bounded live access for keyword comparison.",
            );
        };
        match client.keywords(&request).await {
            Ok(table) => live_success(&table, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Return a bounded frequency-ranked SIMTHO vocabulary list for word, reduced_word or lemma. Use a selective Syriac literal or edge wildcard; no arbitrary regex or whole-corpus enumeration. Counts are provider-reported token frequencies. Live access must be enabled."
    )]
    async fn simtho_wordlist(
        &self,
        Parameters(input): Parameters<WordlistInput>,
    ) -> CallToolResult {
        let request = match WordlistRequest::new(
            input.attribute,
            input.pattern,
            input.min_frequency,
            input.max_frequency,
            input.page,
            input.limit,
            input.include_nonwords,
        )
        .and_then(|request| request.with_corpus(input.corpus))
        {
            Ok(request) => request,
            Err(message) => return error("invalid_query", message),
        };
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "No live retrieval. Explicitly enable bounded live access in the local server configuration.",
            );
        };
        match client.wordlist(&request).await {
            Ok(table) => live_success(&table, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Look up a selective structural metadata value or prefix in a single SIMTHO attribute, such as document_id, author, working_title, genre or period. Returns independent provider-reported frequencies, not a joined document catalogue. Count unit is unverified. Exact document ID and author prefix have been live tested through MCP; other modes are candidates. Live access must be enabled."
    )]
    async fn simtho_metadata_values(
        &self,
        Parameters(input): Parameters<MetadataValuesInput>,
    ) -> CallToolResult {
        let request = match WordlistRequest::metadata(
            input.corpus,
            input.attribute,
            input.value,
            input.prefix,
            input.page,
            input.limit,
        ) {
            Ok(request) => request,
            Err(message) => return error("invalid_query", message),
        };
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "Enable bounded live access to look up metadata values.",
            );
        };
        match client.wordlist(&request).await {
            Ok(table) => live_success(&table, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Find a bounded page of associated document IDs, authors and working titles using a selective metadata filter. Preserves duplicate corpus records and returns corpus-local token anchors for fullref. No text passages returned. Exact document ID and author prefix verified through MCP; other filters and corpus versions are candidates. Live access must be enabled."
    )]
    async fn simtho_list_documents(
        &self,
        Parameters(input): Parameters<DocumentListInput>,
    ) -> CallToolResult {
        let request = match CatalogueRequest::new(
            input.corpus,
            input.field,
            input.value,
            input.prefix,
            input.page,
            input.limit,
        ) {
            Ok(request) => request,
            Err(message) => return error("invalid_query", message),
        };
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "Enable bounded live access to list document records.",
            );
        };
        match client.catalogue(&request).await {
            Ok(page) => live_success(&page, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Retrieve bounded extended context around an existing concordance corpus, token position and hit length. Preserves highlighted segments; no automatic expansion. Document boundaries are not verified by this endpoint; use metadata for the hit's source. Live access must be enabled."
    )]
    async fn simtho_get_context(
        &self,
        Parameters(input): Parameters<ContextInput>,
    ) -> CallToolResult {
        let request = match ContextRequest::new(
            input.token_position,
            input.hit_length,
            input.left_tokens,
            input.right_tokens,
        )
        .and_then(|request| request.with_corpus(input.corpus))
        {
            Ok(request) => request,
            Err(message) => return error("invalid_query", message),
        };
        let Some(client) = &self.client else {
            return error(
                "live_disabled",
                "No live retrieval. Explicitly enable bounded live access in the local server configuration.",
            );
        };
        match client.context(&request).await {
            Ok(context) => live_success(&context, SIMTHO_SOURCE, None),
            Err(failure) => failed(client, &failure),
        }
    }

    #[tool(
        description = "Execute selective expert CQL against the selected SIMTHO corpus. Expert queries are not parsed for attribute compatibility; older corpora advertise only word. Quote each hit from before, match and after, which are plain text in reading order. All live tools together start at most one request every 10 seconds: call them one at a time, and after local_throttle wait retry_after_seconds. One bounded page only; no automatic pagination. metadata_filters limits the search to a period, author, genre or work; overlapping_hits lists hits that begin at the same token, as a gap such as []{0,2} can give. Query length and output bounds do not guarantee low backend cost. Live access must be enabled."
    )]
    async fn simtho_search_cql(&self, Parameters(input): Parameters<CqlInput>) -> CallToolResult {
        let request = BasicRequest::filtered(
            &QueryInput {
                kind: QueryKind::Cql,
                text: input.cql,
            },
            &input.metadata_filters,
            input.page,
            input.page_size,
        );
        match request {
            Ok(request) => {
                match request
                    .with_lexical_attributes(input.include_lexical_attributes)
                    .with_display(input.include_pos, input.left_context, input.right_context)
                    .and_then(|request| request.with_corpus(input.corpus))
                    .and_then(|request| request.with_right_word_sort(input.sort_right_word))
                    .and_then(|request| request.with_next_word_filter(input.next_word_filter))
                    .and_then(|request| {
                        request.with_previous_word_filter(input.previous_word_filter)
                    }) {
                    Ok(request) => {
                        self.execute(request, input.export_tsv, input.include_segments)
                            .await
                    }
                    Err(message) => error("invalid_query", message),
                }
            }
            Err(message) => error("invalid_query", message),
        }
    }
}

/// Leave out the provider's token lists where the plain text says the same.
fn omit_segments(body: &mut Value) {
    let hits = body["concordance"]["hits"].as_array_mut();
    for hit in hits.into_iter().flatten().filter_map(Value::as_object_mut) {
        if hit.contains_key("match") {
            for side in ["Left", "Kwic", "Right"] {
                hit.remove(side);
            }
        }
    }
}

const SIMTHO_SOURCE: &str = "SIMTHO, Beth Mardutho: The Syriac Institute";
const SEDRA_SOURCE: &str = "SEDRA, Beth Mardutho: The Syriac Institute";

/// The same JSON as MCP structured content and, for older hosts, as text.
fn local_success(value: &impl Serialize) -> CallToolResult {
    match serde_json::to_value(value) {
        Ok(value) if value.is_object() => CallToolResult::structured(value),
        _ => error("serialization_error", "Could not serialize the result."),
    }
}

fn local_sedra_success(local: &LocalRelease, mut body: Value) -> CallToolResult {
    body["provenance"] = serde_json::json!({
        "source": SEDRA_SOURCE,
        "source_url": local.source_url,
        "retrieved_at": null,
        "release": local.release,
        "retrieved_via": "local_sedra_release",
    });
    body["data_license"] = "CC BY-NC 4.0".into();
    body["citation"] = format!(
        "Sedra, edited by George A. Kiraz and James Bennett. Beth Mardutho: The Syriac Institute. Data release {}. {}",
        local.release, local.source_url
    )
    .into();
    local_success(&body)
}

/// A result retrieved just now. `provenance` uses CAL-MCP's field names, so a host can
/// cite both servers' results the same way. Nothing is cached, so now is the retrieval time.
fn live_success(value: &impl Serialize, source: &str, source_url: Option<&str>) -> CallToolResult {
    let mut result = local_success(value);
    if let Some(Value::Object(body)) = &mut result.structured_content
        && result.is_error != Some(true)
    {
        body.insert(
            "provenance".into(),
            serde_json::json!({
                "source": source,
                "source_url": source_url,
                "retrieved_at": utc_timestamp(SystemTime::now()),
            }),
        );
        let text = Value::Object(body.clone()).to_string();
        result.content = vec![ContentBlock::text(text)];
    }
    result
}

fn error(code: &str, message: &str) -> CallToolResult {
    let body = serde_json::json!({"error": code, "message": message});
    CallToolResult::structured_error(body)
}

/// The error for a failed request. A refusal by the local gate says how long to wait.
fn failed(client: &SimthoClient, failure: &TransportError) -> CallToolResult {
    let (code, message) = describe_failure(failure);
    let (reason, seconds) = match (failure, client.live_gate_state()) {
        (TransportError::Cooldown, LiveGateState::Cooldown { remaining_ms }) => (
            "the next may start soon",
            remaining_ms.div_ceil(1000).max(1),
        ),
        // The pause ended between the refusal and this look at the gate.
        (TransportError::Cooldown, LiveGateState::Ready) => ("the pause has just ended", 1),
        (TransportError::Cooldown | TransportError::Busy, _) => {
            ("another request is still running", 10)
        }
        _ => return error(code, message),
    };
    CallToolResult::structured_error(serde_json::json!({
        "error": code,
        "message": format!("No request was sent. Requests to SIMTHO and SEDRA run one at a time and start at least 10 seconds apart; {reason}. Wait {seconds} s, then ask again once."),
        "retry_after_seconds": seconds,
    }))
}

fn describe_failure(failure: &TransportError) -> (&'static str, &'static str) {
    match failure {
        TransportError::Busy | TransportError::Cooldown => (
            "local_throttle",
            "No request was sent. One shared request at a time, at least 10 seconds between starts: another one is still running or has just started.",
        ),
        TransportError::Stopped | TransportError::AccessDenied => (
            "access_stopped",
            "Upstream access denied, rate limited or unavailable; client stopped. Do not circumvent the stop.",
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
    use crate::transport::tests::{fixed, mock};
    use rmcp::ServiceExt;
    use std::time::Duration;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    #[tokio::test]
    async fn sedra_handler_preserves_payload_and_shares_cooldown() {
        let payload = serde_json::json!([
            {"word": {"id": 42}, "lexeme": {"id": 7}, "syriac": "ܐܰܒܪܐ", "unknown": null}
        ]);
        let (client, server) = fixed("200 OK", payload.to_string().into_bytes(), "");
        let service = Simtho::new(Some(client.clone()));
        let result = service
            .sedra_lookup_word(Parameters(SedraWordInput {
                query: "ܐܒܪܐ".into(),
            }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_ne!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["payload"], payload);
        assert_eq!(body["data_license"], "CC BY-NC 4.0");
        assert_eq!(
            body["source_url"],
            "https://sedra.bethmardutho.org/api/word/%DC%90%DC%92%DC%AA%DC%90.json"
        );
        assert!(
            server
                .join()
                .unwrap()
                .starts_with("GET /api/word/%DC%90%DC%92%DC%AA%DC%90.json ")
        );
        assert_eq!(
            client.list_corpora().await.unwrap_err(),
            TransportError::Cooldown
        );
    }

    #[tokio::test]
    async fn sedra_lexeme_handler_preserves_singleton_array() {
        let payload = serde_json::json!([
            {"lexeme": {"id": 42}, "syriac": "ܐܒܪܐ", "words": [], "glosses": {}}
        ]);
        let (client, server) = fixed("200 OK", payload.to_string().into_bytes(), "");
        let service = Simtho::new(Some(client));
        let result = service
            .sedra_get_lexeme(Parameters(SedraLexemeInput { lexeme_id: 42 }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_ne!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["payload"], payload);
        server.join().unwrap();
    }

    #[tokio::test]
    async fn sedra_root_handler_preserves_the_payload() {
        let payload = serde_json::json!([{
            "id": 42, "syriac": "ܐܒ",
            "lexemes": ["https://sedra.bethmardutho.org/api/lexeme/7.json"]
        }]);
        let (client, server) = fixed("200 OK", payload.to_string().into_bytes(), "");
        let result = Simtho::new(Some(client))
            .sedra_get_root(Parameters(SedraRootInput { root_id: 42 }))
            .await;
        assert_ne!(result.is_error, Some(true));
        assert_eq!(result.structured_content.unwrap()["payload"], payload);
        assert!(server.join().unwrap().starts_with("GET /api/root/42.json "));
    }

    #[tokio::test]
    async fn sedra_lexeme_identity_mismatch_is_a_tool_error() {
        let payload = serde_json::json!([{"lexeme": {"id": 43}, "syriac": "ܐܒܪܐ"}]);
        let (client, server) = fixed("200 OK", payload.to_string().into_bytes(), "");
        let service = Simtho::new(Some(client));
        let result = service
            .sedra_get_lexeme(Parameters(SedraLexemeInput { lexeme_id: 42 }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_eq!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["error"], "invalid_response");
        assert!(body.get("payload").is_none());
        server.join().unwrap();
    }

    #[tokio::test]
    async fn sedra_lexeme_http_error_is_not_empty_success() {
        let (client, server) = fixed("404 Not Found", b"{}".to_vec(), "");
        let service = Simtho::new(Some(client));
        let result = service
            .sedra_get_lexeme(Parameters(SedraLexemeInput { lexeme_id: 42 }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_eq!(result["isError"], true);
        assert!(
            result["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("HTTP 404")
        );
        assert!(
            server
                .join()
                .unwrap()
                .starts_with("GET /api/lexeme/42.json ")
        );
    }

    #[tokio::test]
    async fn sedra_rate_limit_stops_shared_client() {
        let (client, server) = fixed("429 Too Many Requests", b"{}".to_vec(), "");
        let service = Simtho::new(Some(client.clone()));
        let result = service
            .sedra_get_lexeme(Parameters(SedraLexemeInput { lexeme_id: 42 }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_eq!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["error"], "rate_limited");
        let status = service.simtho_live_status();
        let status = serde_json::to_value(status).unwrap();
        assert_ne!(status["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(status["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["state"], "stopped");
        assert_eq!(body["provider_availability_checked"], false);
        assert!(body.get("remaining_ms").is_none());
        server.join().unwrap();
        assert_eq!(
            client.list_corpora().await.unwrap_err(),
            TransportError::Stopped
        );
    }

    #[test]
    fn error_categories_do_not_claim_absence() {
        assert_eq!(
            describe_failure(&TransportError::Decode(DecodeError::Contradictory)).0,
            "invalid_response"
        );
        assert_eq!(describe_failure(&TransportError::Timeout).0, "timeout");
    }

    fn cql_input(extra: Value) -> CqlInput {
        let mut input = serde_json::json!({"cql": r#"[word="ܡܠܟܐ"]"#, "page_size": 2});
        for (name, value) in extra.as_object().unwrap() {
            input[name] = value.clone();
        }
        serde_json::from_value(input).unwrap()
    }

    #[test]
    fn segments_are_omitted_only_where_plain_text_replaces_them() {
        let mut body = serde_json::json!({"concordance": {"hits": [
            {"match": "ܐ", "before": "", "after": "", "Left": [], "Kwic": [1], "Right": [], "toknum": 1},
            {"Left": [], "Kwic": [1], "Right": [], "toknum": 2},
        ]}});
        omit_segments(&mut body);
        assert_eq!(
            body["concordance"]["hits"],
            serde_json::json!([
                {"match": "ܐ", "before": "", "after": "", "toknum": 1},
                {"Left": [], "Kwic": [1], "Right": [], "toknum": 2},
            ])
        );
    }

    fn args<T: serde::de::DeserializeOwned>(value: Value) -> Parameters<T> {
        Parameters(serde_json::from_value(value).unwrap())
    }

    fn assert_wait(result: CallToolResult, allowed: std::ops::RangeInclusive<u64>) {
        assert_eq!(result.is_error, Some(true));
        let body = result.structured_content.unwrap();
        assert_eq!(body["error"], "local_throttle");
        let seconds = body["retry_after_seconds"].as_u64().unwrap();
        assert!(allowed.contains(&seconds), "{seconds}");
        let message = body["message"].as_str().unwrap();
        assert!(message.contains(&format!("Wait {seconds} s")), "{message}");
    }

    #[tokio::test]
    async fn every_live_tool_called_too_early_says_how_long_to_wait() {
        let (client, server) = fixed("200 OK", b"[]".to_vec(), "");
        let s = Simtho::new(Some(client));
        let word = serde_json::json!({"query": "ܐܒܪܐ"});
        s.sedra_lookup_word(args(word.clone())).await;
        server.join().unwrap();
        let cql = r#"[word="ܕܪܕ"]"#;
        for result in [
            s.sedra_lookup_word(args(word)).await,
            s.sedra_get_lexeme(args(serde_json::json!({"lexeme_id": 42})))
                .await,
            s.sedra_get_root(args(serde_json::json!({"root_id": 42})))
                .await,
            s.simtho_list_corpora().await,
            s.simtho_live_corpus_info(args(serde_json::json!({"corpus": "simthoV4"})))
                .await,
            s.simtho_search(args(serde_json::json!({"text": "ܕܪܕ"})))
                .await,
            s.simtho_search_cql(args(serde_json::json!({"cql": cql})))
                .await,
            s.simtho_hit_metadata(args(
                serde_json::json!({"token_position": 42, "document_id": "Nars:Hom"}),
            ))
            .await,
            s.simtho_frequency(args(
                serde_json::json!({"cql": cql, "attributes": ["word"]}),
            ))
            .await,
            s.simtho_collocations(args(serde_json::json!({"cql": cql})))
                .await,
            s.simtho_keywords(args(
                serde_json::json!({"reference_corpus": "simthoV3b", "pattern": "ܕܪܕ"}),
            ))
            .await,
            s.simtho_wordlist(args(
                serde_json::json!({"attribute": "word", "pattern": "ܕܪܕ"}),
            ))
            .await,
            s.simtho_metadata_values(args(
                serde_json::json!({"attribute": "document_id", "value": "Nars:Hom"}),
            ))
            .await,
            s.simtho_list_documents(args(
                serde_json::json!({"field": "document_id", "value": "Nars:Hom"}),
            ))
            .await,
            s.simtho_get_context(args(
                serde_json::json!({"token_position": 42, "hit_length": 1}),
            ))
            .await,
        ] {
            assert_wait(result, 1..=10);
        }
    }

    #[tokio::test]
    async fn a_call_beside_a_running_one_says_how_long_to_wait() {
        let (client, server) = mock(
            "200 OK",
            "Content-Type: application/json\r\nContent-Length: 2\r\n",
            b"[]".to_vec(),
            Duration::from_millis(300),
        );
        let service = Simtho::new(Some(client));
        let word = || args(serde_json::json!({"query": "ܐܒܪܐ"}));
        let (first, second) = tokio::join!(
            service.sedra_lookup_word(word()),
            service.sedra_lookup_word(word())
        );
        server.join().unwrap();
        assert_ne!(first.is_error, Some(true));
        assert_wait(second, 10..=10);
    }

    async fn page(change: impl Fn(&mut Value), cql: bool, options: Value) -> Value {
        let mut body: Value =
            serde_json::from_slice(include_bytes!("../tests/fixtures/synthetic_simtho.json"))
                .unwrap();
        change(&mut body);
        let query = r#"[word="ܡܠܟܐ"]"#;
        let mut input = options;
        input["page_size"] = 2.into();
        if cql {
            input["cql"] = query.into();
            body["request"]["concordance_query"] = serde_json::json!([
                {"queryselector": "cqlrow", "cql": query, "default_attr": ""}
            ]);
        } else {
            input["text"] = "ܡܠܟܐ".into();
        }
        let (client, server) = fixed("200 OK", body.to_string().into_bytes(), "");
        let service = Simtho::new(Some(client));
        let result = if cql {
            service.simtho_search_cql(args(input)).await
        } else {
            service.simtho_search(args(input)).await
        };
        server.join().unwrap();
        assert_ne!(result.is_error, Some(true), "{result:?}");
        result.structured_content.unwrap()
    }

    #[tokio::test]
    async fn token_lists_are_returned_on_request_and_with_lexical_attributes() {
        for cql in [false, true] {
            let short = page(|_| {}, cql, serde_json::json!({})).await;
            let hit = &short["concordance"]["hits"][0];
            assert!(hit.get("Kwic").is_none() && hit["match"].is_string());

            let full = page(|_| {}, cql, serde_json::json!({"include_segments": true})).await;
            let hit = &full["concordance"]["hits"][0];
            for side in ["Left", "Kwic", "Right"] {
                assert!(hit[side].is_array(), "{side}");
            }

            let lexical = page(
                |body| {
                    body["request"]["attrs"] = "word,lc,lemma".into();
                    body["Lines"][0]["Kwic"][0]["attr"] = "/ܡܠܟܐ/ܡܠܟܐ".into();
                },
                cql,
                serde_json::json!({"include_lexical_attributes": true}),
            )
            .await;
            assert_eq!(
                lexical["concordance"]["hits"][0]["Kwic"][0]["attr"],
                "/ܡܠܟܐ/ܡܠܟܐ"
            );
        }
    }

    #[tokio::test]
    async fn overlapping_hits_reach_the_answer() {
        let body = page(
            |body| body["Lines"][1]["toknum"] = 42.into(),
            true,
            serde_json::json!({}),
        )
        .await;
        assert_eq!(
            body["overlapping_hits"],
            serde_json::json!([{"token_position": 42, "hit_numbers": [1, 2]}])
        );
        assert_eq!(body["returned_hits"], 2);
    }

    #[tokio::test]
    async fn expert_search_refuses_a_filter_it_cannot_apply_to_the_whole_query() {
        let client = SimthoClient::for_simtho().unwrap();
        let service = Simtho::new(Some(client));
        let result = service
            .simtho_search_cql(Parameters(cql_input(serde_json::json!({
                "cql": r#"[word="ܐ"] within <s/>"#,
                "metadata_filters": [{"field": "period", "value": "4th c."}],
            }))))
            .await;
        let body = result.structured_content.unwrap();
        assert_eq!(body["error"], "invalid_query");
        assert!(body["message"].as_str().unwrap().contains("within <doc"));
    }

    #[test]
    fn field_and_attribute_name_the_same_thing() {
        for name in ["field", "attribute"] {
            let body = serde_json::json!({name: "author", "value": "Aphrahat"});
            assert!(serde_json::from_value::<MetadataValuesInput>(body.clone()).is_ok());
            assert!(serde_json::from_value::<DocumentListInput>(body).is_ok());
        }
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
                export_tsv: true,
                include_segments: false,
                metadata_filters: vec![],
                sort_right_word: false,
                next_word_filter: None,
                previous_word_filter: None,
                corpus: CorpusId::V4,
                text: "ܡܠܟܐ".into(),
                kind: None,
                page: 1,
                page_size: 2,
                include_lexical_attributes: false,
                include_pos: false,
                left_context: None,
                right_context: None,
            }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_ne!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert!(
            body["query_url"]
                .as_str()
                .unwrap()
                .starts_with("https://simtho.bethmardutho.org/#concordance?")
        );
        assert_eq!(body["page_export"]["row_count"], 2);
        assert_eq!(body["returned_hits"], 2);
        assert_eq!(body["result_coverage"], "subset");
        assert_eq!(body["page_navigation"]["next_page"], 2);
        assert_eq!(body["page_navigation"]["end_of_reported_results"], false);
        assert_eq!(body["concordance"]["reported_occurrences"], 3);
        assert_eq!(
            body["possible_duplicates"][0]["token_positions"],
            serde_json::json!([42, 84])
        );
        assert_eq!(body["overlapping_hits"], serde_json::json!([]));
        let hit = &body["concordance"]["hits"][0];
        assert!(hit["match"].is_string() && hit["toknum"].is_u64());
        for side in ["Left", "Kwic", "Right"] {
            assert!(hit.get(side).is_none(), "{side}");
        }
        assert_eq!(body["source_locators"][0]["document_id"], "SYNTHETIC");
        assert_eq!(body["source_locators"][0]["token_position"], 42);
        assert!(body["source_locators"][0]["printed_page"].is_null());
        assert_eq!(body["reported_zero"], false);
        server.join().unwrap();
    }

    #[tokio::test]
    async fn sorted_search_does_not_cite_the_unsorted_link() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_sorted_view.json").to_vec(),
            "",
        );
        let input = serde_json::from_value(serde_json::json!({
            "cql": "[word=\"ܡܠܟܐ\"]", "page_size": 2, "sort_right_word": true
        }))
        .unwrap();
        let result = Simtho::new(Some(client))
            .simtho_search_cql(Parameters(input))
            .await;
        let body = result.structured_content.unwrap();
        assert!(body["query_url"].is_string(), "{body}");
        assert!(body["provenance"]["source_url"].is_null());
        server.join().unwrap();
    }

    #[test]
    fn every_argument_object_refuses_unknown_names() {
        let mut checked = 0;
        for tool in Simtho::tool_router().list_all() {
            let schema = serde_json::to_value(&tool.input_schema).unwrap();
            let nested = schema["$defs"].as_object().into_iter().flatten();
            for (name, object) in nested
                .map(|(name, value)| (name.as_str(), value))
                .chain([("arguments", &schema)])
            {
                if object["properties"]
                    .as_object()
                    .is_some_and(|properties| !properties.is_empty())
                {
                    assert_eq!(
                        object["additionalProperties"], false,
                        "{} {name}",
                        tool.name
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked >= 17, "{checked}");
    }

    #[test]
    fn an_unknown_argument_is_named_with_the_accepted_ones() {
        let error = serde_json::from_value::<CqlInput>(
            serde_json::json!({"cql": "[word=\"ܡܠܟܐ\"]", "limit": 20}),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("unknown field `limit`"), "{error}");
        assert!(error.contains("`page_size`"), "{error}");
        let nested = serde_json::from_value::<SearchInput>(serde_json::json!({
            "text": "ܡܠܟܐ",
            "next_word_filter": {"word": "ܐ", "exclud": true}
        }));
        assert!(nested.is_err());
    }

    #[tokio::test]
    async fn mcp_search_returns_evidence_and_shares_cooldown_with_sedra() {
        let (client, http_server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_simtho.json").to_vec(),
            "",
        );
        let (server_io, client_io) = tokio::io::duplex(64 * 1024);
        let service = tokio::spawn(async move {
            let service = Simtho::new(Some(client)).serve(server_io).await.unwrap();
            service.waiting().await.unwrap();
        });
        tokio::time::timeout(Duration::from_secs(5), async {
            let (read, mut write) = tokio::io::split(client_io);
            let mut reader = BufReader::new(read);
            let requests = [
                serde_json::json!({
                    "jsonrpc": "2.0", "id": 1, "method": "initialize",
                    "params": {
                        "protocolVersion": "2025-11-25",
                        "capabilities": {},
                        "clientInfo": {"name": "synthetic-e2e", "version": "0.1.0"}
                    }
                }),
                serde_json::json!({
                    "jsonrpc": "2.0", "method": "notifications/initialized"
                }),
                serde_json::json!({
                    "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}
                }),
                serde_json::json!({
                    "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                    "params": {"name": "simtho_live_status", "arguments": {}}
                }),
                serde_json::json!({
                    "jsonrpc": "2.0", "id": 4, "method": "tools/call",
                    "params": {
                        "name": "simtho_search",
                        "arguments": {"text": "ܡܠܟܐ", "page_size": 2}
                    }
                }),
                serde_json::json!({
                    "jsonrpc": "2.0", "id": 5, "method": "tools/call",
                    "params": {
                        "name": "simtho_search",
                        "arguments": {"text": "ܡܠܟܐ", "page_size": 1000}
                    }
                }),
                serde_json::json!({
                    "jsonrpc": "2.0", "id": 6, "method": "tools/call",
                    "params": {"name": "simtho_live_status", "arguments": {}}
                }),
                serde_json::json!({
                    "jsonrpc": "2.0", "id": 7, "method": "tools/call",
                    "params": {"name": "sedra_get_lexeme", "arguments": {"lexeme_id": 42}}
                }),
            ];
            for message in requests {
                write
                    .write_all(format!("{message}\n").as_bytes())
                    .await
                    .unwrap();
                write.flush().await.unwrap();
                let Some(id) = message.get("id") else {
                    continue;
                };
                let response = loop {
                    let mut line = String::new();
                    assert_ne!(reader.read_line(&mut line).await.unwrap(), 0);
                    let response: serde_json::Value = serde_json::from_str(&line).unwrap();
                    if response.get("id") == Some(id) {
                        break response;
                    }
                };
                assert!(response.get("error").is_none(), "{response}");
                let result = &response["result"];
                match id.as_u64().unwrap() {
                    1 => assert!(result["serverInfo"].is_object()),
                    2 => assert!(
                        result["tools"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|tool| tool["name"] == "simtho_search")
                    ),
                    4 => {
                        assert_ne!(result["isError"], true);
                        let body: serde_json::Value =
                            serde_json::from_str(result["content"][0]["text"].as_str().unwrap())
                                .unwrap();
                        assert!(body.get("page_export").is_none());
                        assert_eq!(result["structuredContent"], body);
                        let provenance = &body["provenance"];
                        assert_eq!(provenance["source_url"], body["query_url"]);
                        assert!(provenance["retrieved_at"].as_str().unwrap().ends_with('Z'));
                        assert_eq!(body["returned_hits"], 2);
                        assert_eq!(body["concordance"]["reported_occurrences"], 3);
                        assert_eq!(
                            body["possible_duplicates"][0]["token_positions"],
                            serde_json::json!([42, 84])
                        );
                    }
                    5 => {
                        assert_eq!(result["isError"], true);
                        let body: serde_json::Value =
                            serde_json::from_str(result["content"][0]["text"].as_str().unwrap())
                                .unwrap();
                        assert_eq!(body["error"], "invalid_query");
                        assert!(body.get("returned_hits").is_none());
                    }
                    3 | 6 => {
                        let body: serde_json::Value =
                            serde_json::from_str(result["content"][0]["text"].as_str().unwrap())
                                .unwrap();

                        assert_ne!(result["isError"], true);
                        assert_eq!(body["provider_availability_checked"], false);
                        if id == 3 {
                            assert_eq!(body["state"], "ready");
                            assert!(body.get("remaining_ms").is_none());
                        } else {
                            assert_eq!(body["state"], "cooldown");
                            assert!((1..=10_000).contains(&body["remaining_ms"].as_u64().unwrap()));
                        }
                    }
                    7 => {
                        assert_eq!(result["isError"], true);
                        let body: serde_json::Value =
                            serde_json::from_str(result["content"][0]["text"].as_str().unwrap())
                                .unwrap();
                        assert_eq!(body["error"], "local_throttle");
                    }
                    _ => unreachable!(),
                }
            }
            write.shutdown().await.unwrap();
            drop(reader);
            drop(write);
        })
        .await
        .expect("MCP protocol test timed out");
        tokio::time::timeout(Duration::from_secs(5), service)
            .await
            .expect("MCP service did not stop")
            .unwrap();
        http_server.join().unwrap();
    }

    #[tokio::test]
    async fn local_sedra_needs_a_configured_and_valid_folder() {
        let input = || {
            Parameters(SedraLocalGetInput {
                kind: RecordKind::Word,
                id: 1,
            })
        };
        let missing = Simtho::new(None).sedra_local_get(input()).await;
        assert_eq!(missing.is_error, Some(true));
        assert_eq!(
            missing.structured_content.unwrap()["error"],
            "local_data_not_configured"
        );
        // This folder exists but holds no release.
        let folder = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
        let service = Simtho::new(None).with_local_sedra(Some(folder));
        let invalid = service.sedra_local_get(input()).await;
        assert_eq!(
            invalid.structured_content.unwrap()["error"],
            "invalid_local_data"
        );
    }

    #[tokio::test]
    async fn metadata_handler_preserves_provider_reference_fields() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_fullref.json").to_vec(),
            "",
        );
        let service = Simtho::new(Some(client));
        let result = service
            .simtho_hit_metadata(Parameters(MetadataInput {
                corpus: CorpusId::V4,
                token_position: 42,
                document_id: "SYNTHETIC".into(),
            }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_ne!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["document_id"], "SYNTHETIC");
        assert_eq!(body["fields"][4]["id"], "doc.Reference");
        assert_eq!(body["fields"][5]["val"], "17");
        assert_eq!(body["citation_fields"]["page.nr"]["value"], "17");
        assert_eq!(body["citation_fields"]["page.nr"]["status"], "reported");
        assert_eq!(body["citation_fields"]["folio.nr"]["status"], "absent");
        assert_eq!(body["bibliography_verified"], false);
        server.join().unwrap();
    }

    #[tokio::test]
    async fn frequency_handler_preserves_reported_counts_and_scope() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_frequency.json").to_vec(),
            "",
        );
        let service = Simtho::new(Some(client));
        let result = service
            .simtho_frequency(Parameters(FrequencyInput {
                context: FrequencyContext::Kwic,
                sort: FrequencySort::Frequency,
                corpus: CorpusId::V4,
                cql: r#"[word="ܡܠܟܐ"]"#.into(),
                attributes: vec![FrequencyAttribute::DocumentId, FrequencyAttribute::Word],
                page: 1,
                limit: 5,
            }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_ne!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["rows"][0]["frq"], 7);
        assert_eq!(body["row_coverage"], "all_reported_rows_returned");
        assert!(body["scope"].as_str().unwrap().contains("not unique"));
        server.join().unwrap();
    }

    #[tokio::test]
    async fn context_handler_keeps_anchor_and_disclaims_document_boundaries() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_context.json").to_vec(),
            "",
        );
        let service = Simtho::new(Some(client));
        let result = service
            .simtho_get_context(Parameters(ContextInput {
                corpus: CorpusId::V4,
                token_position: 42,
                hit_length: 1,
                left_tokens: 25,
                right_tokens: 25,
            }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_ne!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["token_position"], 42);
        assert_eq!(body["segments"][1]["class"], "coll");
        assert_eq!(body["document_boundary_verified"], false);
        assert!(body.get("leftlink").is_none());
        server.join().unwrap();
    }
    #[tokio::test]
    async fn wordlist_handler_preserves_frequencies_and_scope() {
        let (client, server) = fixed(
            "200 OK",
            include_bytes!("../tests/fixtures/synthetic_wordlist.json").to_vec(),
            "",
        );
        let service = Simtho::new(Some(client));
        let result = service
            .simtho_wordlist(Parameters(WordlistInput {
                corpus: CorpusId::V4,
                attribute: WordlistAttribute::ReducedWord,
                pattern: "ܡܠܟܐ".into(),
                min_frequency: 1,
                max_frequency: 0,
                page: 1,
                limit: 5,
                include_nonwords: false,
            }))
            .await;
        let result = serde_json::to_value(result).unwrap();
        assert_ne!(result["isError"], true);
        let body: serde_json::Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["rows"][0]["frq"], 7);
        assert_eq!(body["attribute"], "lc");
        assert!(body["rows"][0]["reldocf"].is_null());
        server.join().unwrap();
    }
}
