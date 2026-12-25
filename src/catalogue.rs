//! Selective structural concordance, projected to metadata only.
//! A document ID is not necessarily a unique corpus record.
use crate::bonito::{Completion, DecodeError};
use crate::corpus::CorpusId;
use crate::query::{QueryInput, QueryKind, metadata_pattern};
use crate::simtho_request::BasicRequest;
use crate::simtho_response::{PageNavigation, ResultCoverage, decode_concordance};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_CATALOGUE_BYTES: usize = 128 * 1024;
const MAX_ROWS: u32 = 5;

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DocumentFilter {
    DocumentId,
    Author,
    WorkingTitle,
    Genre,
    Period,
}

impl DocumentFilter {
    fn name(self) -> &'static str {
        match self {
            Self::DocumentId => "id",
            Self::Author => "Author",
            Self::WorkingTitle => "WorkingTitle",
            Self::Genre => "Genre",
            Self::Period => "Period",
        }
    }
}

#[derive(Debug)]
pub struct CatalogueRequest {
    search: BasicRequest,
    field: DocumentFilter,
    value: String,
    prefix: bool,
    references: Vec<&'static str>,
}

impl CatalogueRequest {
    pub fn new(
        corpus: CorpusId,
        field: DocumentFilter,
        value: String,
        prefix: bool,
        page: u32,
        limit: u32,
    ) -> Result<Self, &'static str> {
        let in_range = (1..=MAX_ROWS).contains(&limit);
        let Some(pattern) = metadata_pattern(&value, prefix).filter(|_| in_range) else {
            return Err(
                "Supply a selective metadata literal or prefix (three alphanumeric characters for prefix); limit 1–5. No arbitrary regex.",
            );
        };
        let query = format!("<doc {}=\"{pattern}\"/>", field.name());
        let search = BasicRequest::cql(
            &QueryInput {
                kind: QueryKind::Cql,
                text: query,
            },
            page,
            limit,
        )?
        .with_corpus(corpus)?;
        let mut references = vec!["id", "Author", "WorkingTitle"];
        if !references.contains(&field.name()) {
            references.push(field.name());
        }
        Ok(Self {
            search,
            field,
            value,
            prefix,
            references,
        })
    }

    fn refs(&self) -> String {
        self.references
            .iter()
            .map(|name| format!("=doc.{name}"))
            .collect::<Vec<_>>()
            .join(",")
    }

    pub fn query_parameters(&self) -> Vec<(&'static str, String)> {
        self.search
            .query_parameters()
            .into_iter()
            .map(|(key, value)| {
                (
                    key,
                    match key {
                        "refs" => self.refs(),
                        "kwicleftctx" | "kwicrightctx" => "1#".into(),
                        _ => value,
                    },
                )
            })
            .collect()
    }

    pub fn form_parameters(&self) -> Vec<(&'static str, String)> {
        self.search.form_parameters()
    }
}

#[derive(Debug, Serialize)]
pub struct DocumentRecord {
    pub corpus: CorpusId,
    pub token_position: u64,
    pub document_id: String,
    pub author: String,
    pub working_title: String,
    pub fields: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct CataloguePage {
    pub corpus: CorpusId,
    pub reported_version: &'static str,
    pub requested_query: Value,
    pub page: u32,
    pub limit: u32,
    pub reported_occurrences: Option<u64>,
    pub reported_fullsize: Option<u64>,
    pub completion: Completion,
    pub reported_zero: bool,
    pub result_coverage: ResultCoverage,
    pub page_navigation: PageNavigation,
    pub records: Vec<DocumentRecord>,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    pub scope: &'static str,
}

pub fn decode_catalogue(
    request: &CatalogueRequest,
    bytes: &[u8],
) -> Result<CataloguePage, DecodeError> {
    if bytes.len() > MAX_CATALOGUE_BYTES {
        return Err(DecodeError::Oversized);
    }
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if raw.get("error").is_some_and(|v| !v.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let refs = request.refs();
    if raw.pointer("/request/refs").and_then(Value::as_str) != Some(refs.as_str()) {
        return Err(DecodeError::Contradictory);
    }
    let result = decode_concordance(&request.search, bytes)?;
    let mut positions = BTreeSet::new();
    let mut records = Vec::new();
    for hit in &result.hits {
        let position = hit.toknum.ok_or(DecodeError::Contradictory)?;
        if !positions.insert(position) {
            return Err(DecodeError::Contradictory);
        }
        let refs = hit
            .references
            .as_ref()
            .and_then(Value::as_array)
            .ok_or(DecodeError::Contradictory)?;
        if refs.len() != request.references.len()
            || hit
                .table_references
                .as_ref()
                .is_some_and(|table| Some(table) != hit.references.as_ref())
        {
            return Err(DecodeError::Contradictory);
        }
        let mut fields = BTreeMap::new();
        for (name, value) in request.references.iter().zip(refs) {
            let value = value.as_str().ok_or(DecodeError::Contradictory)?;
            fields.insert(format!("doc.{name}"), value.to_owned());
        }
        let selected = &fields[&format!("doc.{}", request.field.name())];
        if !(if request.prefix {
            selected.starts_with(&request.value)
        } else {
            selected == &request.value
        }) || fields["doc.id"].trim().is_empty()
        {
            return Err(DecodeError::Contradictory);
        }
        records.push(DocumentRecord {
            corpus: request.search.corpus(),
            token_position: position,
            document_id: fields["doc.id"].clone(),
            author: fields["doc.Author"].clone(),
            working_title: fields["doc.WorkingTitle"].clone(),
            fields,
        });
    }
    let result_coverage = result.result_coverage();
    let page_navigation = result.page_navigation();
    let reported_zero = result.reported_zero();
    Ok(CataloguePage {
        corpus: request.search.corpus(),
        reported_version: result.reported_version,
        requested_query: result.requested_query,
        page: result.page,
        limit: result.page_size,
        reported_occurrences: result.reported_occurrences,
        reported_fullsize: result.reported_fullsize,
        completion: result.completion,
        reported_zero,
        result_coverage,
        page_navigation,
        records,
        api_version: result.api_version,
        manatee_version: result.manatee_version,
        scope: "Provider-reported structural concordance records with associated bibliographic fields. Repeated document IDs are retained at distinct positions. Positions are corpus-local anchors, not verified document boundaries or unique edition identifiers. No passages returned. Use corpus, token_position and document_id for fullref; bibliography is not independently verified.",
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn request() -> CatalogueRequest {
        CatalogueRequest::new(
            CorpusId::V4,
            DocumentFilter::DocumentId,
            "Syn:Doc".into(),
            false,
            1,
            2,
        )
        .unwrap()
    }

    fn fixture() -> Value {
        serde_json::from_slice(include_bytes!("../tests/fixtures/synthetic_catalogue.json"))
            .unwrap()
    }

    #[test]
    fn keeps_joint_fields_and_duplicate_ids_without_passages() {
        let response =
            decode_catalogue(&request(), &serde_json::to_vec(&fixture()).unwrap()).unwrap();
        assert_eq!(response.records.len(), 2);
        assert_eq!(
            response.records[0].document_id,
            response.records[1].document_id
        );
        assert_ne!(
            response.records[0].token_position,
            response.records[1].token_position
        );
        assert_eq!(response.records[0].author, "Synthetic author");
        assert_eq!(
            response.result_coverage,
            ResultCoverage::AllReportedHitsReturned
        );
        let serialized = serde_json::to_string(&response).unwrap();
        assert!(!serialized.contains("ܡܠܟܐ"));
        assert!(!serialized.contains("Kwic"));
    }

    #[test]
    fn rejects_wrong_reference_order_conflicts_and_duplicate_positions() {
        let mut body = fixture();
        body["request"]["refs"] = json!("=doc.Author,=doc.id,=doc.WorkingTitle");
        assert_eq!(
            decode_catalogue(&request(), &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        body = fixture();
        body["Lines"][0]["Tbl_refs"][1] = json!("Other");
        assert_eq!(
            decode_catalogue(&request(), &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        body = fixture();
        body["Lines"][1]["toknum"] = body["Lines"][0]["toknum"].clone();
        assert_eq!(
            decode_catalogue(&request(), &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
    }

    #[test]
    fn restricts_filters_and_requests_only_bounded_metadata_projection() {
        for bad in ["", ".*", "a[bc]", "a\"b", "a\nb"] {
            assert!(
                CatalogueRequest::new(
                    CorpusId::V4,
                    DocumentFilter::Author,
                    bad.into(),
                    false,
                    1,
                    2
                )
                .is_err()
            );
        }
        assert!(
            CatalogueRequest::new(
                CorpusId::V4,
                DocumentFilter::Author,
                "ab".into(),
                true,
                1,
                2
            )
            .is_err()
        );
        assert!(
            CatalogueRequest::new(
                CorpusId::V4,
                DocumentFilter::Author,
                "Syn".into(),
                true,
                1,
                6
            )
            .is_err()
        );
        let req = CatalogueRequest::new(
            CorpusId::V2,
            DocumentFilter::Genre,
            "Poetry".into(),
            false,
            1,
            2,
        )
        .unwrap();
        let params: BTreeMap<_, _> = req.query_parameters().into_iter().collect();
        assert_eq!(
            params["refs"],
            "=doc.id,=doc.Author,=doc.WorkingTitle,=doc.Genre"
        );
        assert_eq!(params["corpname"], "simthoV2");
        assert_eq!(params["kwicleftctx"], "1#");
        let period = CatalogueRequest::new(
            CorpusId::V4,
            DocumentFilter::Period,
            "12th c.".into(),
            false,
            1,
            2,
        )
        .unwrap();
        assert!(
            period
                .query_parameters()
                .iter()
                .any(|(_, value)| value.contains(r"12th c\\."))
        );
    }
}
