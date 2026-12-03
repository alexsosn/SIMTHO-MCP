//! Public corpus discovery; identities are explicit, not inferred from positions.
use crate::bonito::DecodeError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

pub const DISCOVERY_BASE: &str = "https://simtho.bethmardutho.org/bonito-free/run.cgi/";
pub const MAX_DISCOVERY_BYTES: usize = 128 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, JsonSchema)]
pub enum CorpusId {
    #[serde(rename = "simthoV2")]
    V2,
    #[serde(rename = "simthoV3b")]
    V3b,
    #[default]
    #[serde(rename = "simthoV4")]
    V4,
}

impl CorpusId {
    pub fn name(self) -> &'static str {
        match self {
            Self::V2 => "simthoV2",
            Self::V3b => "simthoV3b",
            Self::V4 => "simthoV4",
        }
    }

    pub fn version(self) -> &'static str {
        match self {
            Self::V2 => "0.2",
            Self::V3b => "0.3b",
            Self::V4 => "1.0",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "simthoV2" => Some(Self::V2),
            "simthoV3b" => Some(Self::V3b),
            "simthoV4" => Some(Self::V4),
            _ => None,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Count {
    Number(u64),
    Text(String),
}

impl Count {
    fn number(self) -> Result<u64, DecodeError> {
        match self {
            Self::Number(n) => Ok(n),
            Self::Text(s) => s.parse().map_err(|_| DecodeError::InvalidJsonOrShape),
        }
    }
}

#[derive(Debug, Deserialize)]
struct WireSizes {
    tokencount: Option<Count>,
    wordcount: Option<Count>,
    doccount: Option<Count>,
    sentcount: Option<Count>,
    parcount: Option<Count>,
}

#[derive(Debug, Serialize)]
pub struct CorpusSizes {
    pub tokens: Option<u64>,
    pub words: Option<u64>,
    pub documents: Option<u64>,
    pub sentences: Option<u64>,
    pub paragraphs: Option<u64>,
}

impl TryFrom<WireSizes> for CorpusSizes {
    type Error = DecodeError;

    fn try_from(sizes: WireSizes) -> Result<Self, Self::Error> {
        let result = Self {
            tokens: sizes.tokencount.map(Count::number).transpose()?,
            words: sizes.wordcount.map(Count::number).transpose()?,
            documents: sizes.doccount.map(Count::number).transpose()?,
            sentences: sizes.sentcount.map(Count::number).transpose()?,
            paragraphs: sizes.parcount.map(Count::number).transpose()?,
        };
        if let (Some(words), Some(tokens)) = (result.words, result.tokens)
            && words > tokens
        {
            return Err(DecodeError::Contradictory);
        }
        Ok(result)
    }
}

#[derive(Debug, Deserialize)]
struct WireCorpus {
    corpname: String,
    name: String,
    language_name: Option<String>,
    sizes: WireSizes,
    user_can_read: bool,
    is_error_corpus: bool,
    compilation_status: Option<String>,
    aligned: Vec<Value>,
}

#[derive(Debug, Serialize)]
pub struct CorpusEntry {
    pub corpus: String,
    pub name: String,
    pub reported_version: Option<&'static str>,
    pub language: Option<String>,
    pub sizes: CorpusSizes,
    pub user_can_read: bool,
    pub is_error_corpus: bool,
    pub compilation_status: Option<String>,
    pub reported_alignment_count: usize,
    /// At least one concordance and metadata call were verified for this corpus.
    /// Not a claim that every retrieval mode works or that the provider is up.
    pub retrieval_verified: bool,
}

#[derive(Debug, Deserialize)]
struct ListWire {
    data: Vec<WireCorpus>,
    request: Value,
    api_version: Option<String>,
    manatee_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CorpusList {
    pub default_corpus: CorpusId,
    pub corpora: Vec<CorpusEntry>,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    pub scope: &'static str,
}

fn parse(bytes: &[u8]) -> Result<Value, DecodeError> {
    if bytes.len() > MAX_DISCOVERY_BYTES {
        return Err(DecodeError::Oversized);
    }
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if raw.get("error").is_some_and(|v| !v.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    Ok(raw)
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 256 && !name.chars().any(char::is_control)
}

pub fn decode_corpora(bytes: &[u8]) -> Result<CorpusList, DecodeError> {
    let wire: ListWire =
        serde_json::from_value(parse(bytes)?).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if wire.request.get("format").and_then(Value::as_str) != Some("json") {
        return Err(DecodeError::Contradictory);
    }
    if wire.data.len() > 32 {
        return Err(DecodeError::Oversized);
    }
    let mut ids = BTreeSet::new();
    let mut corpora = Vec::new();
    for row in wire.data {
        if !valid_name(&row.corpname) || !ids.insert(row.corpname.clone()) {
            return Err(DecodeError::Contradictory);
        }
        let known = CorpusId::from_name(&row.corpname);
        corpora.push(CorpusEntry {
            corpus: row.corpname,
            name: row.name,
            reported_version: known.map(CorpusId::version),
            language: row.language_name,
            sizes: row.sizes.try_into()?,
            user_can_read: row.user_can_read,
            is_error_corpus: row.is_error_corpus,
            compilation_status: row.compilation_status,
            reported_alignment_count: row.aligned.len(),
            retrieval_verified: known.is_some() && row.user_can_read && !row.is_error_corpus,
        });
    }
    Ok(CorpusList {
        default_corpus: CorpusId::V4,
        corpora,
        api_version: wire.api_version,
        manatee_version: wire.manatee_version,
        scope: "Live public corpus list. Sizes are provider-reported; tokens, words and documents are different units. Exact word concordance and hit metadata verified on older corpora; other legacy retrieval modes require independent validation. Positions are corpus-local.",
    })
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PositionalAttribute {
    pub name: String,
    pub id_range: Option<u64>,
    pub label: Option<String>,
    pub dynamic: Option<String>,
    pub fromattr: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct StructuralAttribute {
    pub name: String,
    pub label: Option<String>,
    pub dynamic: Option<String>,
    pub fromattr: Option<String>,
    pub size: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Structure {
    pub name: String,
    pub label: Option<String>,
    pub attributes: Vec<StructuralAttribute>,
    pub size: Option<String>,
}

#[derive(Debug, Deserialize)]
struct InfoWire {
    request: Value,
    name: String,
    lang: Option<String>,
    encoding: Option<String>,
    defaultattr: Option<String>,
    righttoleft: Option<bool>,
    docstructure: Option<String>,
    shortref: Option<String>,
    compiled: Option<String>,
    sizes: WireSizes,
    attributes: Vec<PositionalAttribute>,
    structures: Vec<Structure>,
    aligned: Vec<Value>,
    subcorpora: Vec<Value>,
    is_error_corpus: bool,
    api_version: Option<String>,
    manatee_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LiveCorpusInfo {
    pub corpus: CorpusId,
    pub reported_version: &'static str,
    pub name: String,
    pub language: Option<String>,
    pub encoding: Option<String>,
    pub default_attribute: Option<String>,
    pub right_to_left: Option<bool>,
    pub document_structure: Option<String>,
    pub short_reference: Option<String>,
    pub reported_compilation_date: Option<String>,
    pub sizes: CorpusSizes,
    pub positional_attributes: Vec<PositionalAttribute>,
    pub structures: Vec<Structure>,
    pub reported_alignment_count: usize,
    pub reported_subcorpus_count: usize,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    pub scope: &'static str,
}

pub fn decode_corpus_info(corpus: CorpusId, bytes: &[u8]) -> Result<LiveCorpusInfo, DecodeError> {
    let wire: InfoWire =
        serde_json::from_value(parse(bytes)?).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if wire.request.get("corpname").and_then(Value::as_str) != Some(corpus.name())
        || wire.request.get("format").and_then(Value::as_str) != Some("json")
    {
        return Err(DecodeError::Contradictory);
    }
    if wire.is_error_corpus {
        return Err(DecodeError::UpstreamError);
    }
    if wire.attributes.len() > 64
        || wire.structures.len() > 128
        || wire.structures.iter().any(|s| s.attributes.len() > 128)
    {
        return Err(DecodeError::Oversized);
    }
    let mut names = BTreeSet::new();
    if wire
        .attributes
        .iter()
        .any(|a| !valid_name(&a.name) || !names.insert(&a.name))
    {
        return Err(DecodeError::Contradictory);
    }
    names.clear();
    for structure in &wire.structures {
        if !valid_name(&structure.name) || !names.insert(&structure.name) {
            return Err(DecodeError::Contradictory);
        }
        let mut attrs = BTreeSet::new();
        if structure
            .attributes
            .iter()
            .any(|a| !valid_name(&a.name) || !attrs.insert(&a.name))
        {
            return Err(DecodeError::Contradictory);
        }
    }
    Ok(LiveCorpusInfo {
        corpus,
        reported_version: corpus.version(),
        name: wire.name,
        language: wire.lang,
        encoding: wire.encoding,
        default_attribute: wire.defaultattr,
        right_to_left: wire.righttoleft,
        document_structure: wire.docstructure,
        short_reference: wire.shortref,
        reported_compilation_date: wire.compiled,
        sizes: wire.sizes.try_into()?,
        positional_attributes: wire.attributes,
        structures: wire.structures,
        reported_alignment_count: wire.aligned.len(),
        reported_subcorpus_count: wire.subcorpora.len(),
        api_version: wire.api_version,
        manatee_version: wire.manatee_version,
        scope: "Live provider schema; presence of pos or lemma attributes does not establish annotation quality, contextual disambiguation or applicability to every text. No alignment or subcorpus functionality is inferred from absent lists.",
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    fn list() -> Value {
        serde_json::from_slice(include_bytes!("../tests/fixtures/synthetic_corpora.json")).unwrap()
    }

    fn info() -> Value {
        serde_json::from_slice(include_bytes!(
            "../tests/fixtures/synthetic_corpus_info.json"
        ))
        .unwrap()
    }

    #[test]
    fn list_preserves_units_and_marks_known_retrieval_verified() {
        let result = decode_corpora(&serde_json::to_vec(&list()).unwrap()).unwrap();
        assert_eq!(result.corpora.len(), 3);
        assert_eq!(result.corpora[0].sizes.tokens, Some(120));
        assert_eq!(result.corpora[0].sizes.words, Some(100));
        assert!(result.corpora[0].retrieval_verified);
        assert!(result.corpora[1].retrieval_verified);
        assert!(result.corpora[2].retrieval_verified);
        assert_eq!(result.corpora[2].reported_version, Some("0.2"));
    }

    #[test]
    fn unknown_corpus_is_reported_but_not_selectable() {
        let mut body = list();
        body["data"][0]["corpname"] = json!("future");
        let result = decode_corpora(&serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(result.corpora[0].reported_version, None);
        assert!(!result.corpora[0].retrieval_verified);
        assert!(serde_json::from_value::<CorpusId>(json!("future")).is_err());
    }

    #[test]
    fn list_rejects_duplicate_ids_and_invalid_counts() {
        let mut body = list();
        body["data"][1]["corpname"] = json!("simthoV4");
        assert_eq!(
            decode_corpora(&serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        body = list();
        body["data"][0]["sizes"]["wordcount"] = json!("bad");
        assert_eq!(
            decode_corpora(&serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::InvalidJsonOrShape
        );
    }

    #[test]
    fn schema_preserves_pos_without_inferring_tag_quality() {
        let result =
            decode_corpus_info(CorpusId::V4, &serde_json::to_vec(&info()).unwrap()).unwrap();
        assert_eq!(result.corpus, CorpusId::V4);
        assert_eq!(result.positional_attributes[1].name, "pos");
        assert_eq!(result.structures[0].attributes[0].name, "id");
        assert_eq!(result.reported_alignment_count, 0);
        assert_eq!(result.reported_subcorpus_count, 0);
        assert!(
            result
                .scope
                .contains("does not establish annotation quality")
        );
    }

    #[test]
    fn schema_rejects_corpus_mismatch_duplicate_attribute_and_oversize() {
        assert_eq!(
            decode_corpus_info(CorpusId::V2, &serde_json::to_vec(&info()).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        let mut body = info();
        body["attributes"][1]["name"] = json!("word");
        assert_eq!(
            decode_corpus_info(CorpusId::V4, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        assert_eq!(
            decode_corpora(&vec![0; MAX_DISCOVERY_BYTES + 1]).unwrap_err(),
            DecodeError::Oversized
        );
    }
}
