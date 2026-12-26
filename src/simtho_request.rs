//! Request construction from the user-supplied SIMTHO browser network capture.
//! No networking. See docs/live-validation.md for independently replayed modes.
use crate::bonito::{MAX_PAGE, MAX_PAGE_SIZE};
use crate::corpus::CorpusId;
use crate::query::QueryKind;
use crate::query::{MetadataFilter, QueryInput, filtered_literal, preview};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt::Write;

pub const CONCORDANCE_URL: &str = "https://simtho.bethmardutho.org/bonito-free/run.cgi/concordance";
pub const FREQUENCY_URL: &str = "https://simtho.bethmardutho.org/bonito-free/run.cgi/freqml";
pub const MAX_FREQUENCY_ITEMS: u32 = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
enum SearchKind {
    Basic,
    Cql,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NextWordFilter {
    /// Exact printed Syriac word in the selected logical neighbor.
    pub word: String,
    /// Exclude matches with this neighbor instead of including them.
    #[serde(default)]
    pub exclude: bool,
}

impl NextWordFilter {
    fn operation(&self, previous: bool) -> String {
        let op = if self.exclude { 'n' } else { 'p' };
        let bounds = if previous { "-1 -1 -1" } else { "1>0 1>0 1" };
        format!("{op}{bounds} [word=\"{}\"]", self.word)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicRequest {
    kind: SearchKind,
    corpus: CorpusId,
    requires_lexical_attributes: bool,
    query: String,
    page: u32,
    page_size: u32,
    lexical_attributes: bool,
    pos_attributes: bool,
    left_context: Option<u32>,
    right_context: Option<u32>,
    server_sort: bool,
    next_word_filter: Option<NextWordFilter>,
    previous_word_filter: Option<NextWordFilter>,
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
            kind: SearchKind::Basic,
            corpus: CorpusId::V4,
            requires_lexical_attributes: false,
            query,
            page,
            page_size,
            lexical_attributes: false,
            pos_attributes: false,
            left_context: None,
            right_context: None,
            server_sort: false,
            next_word_filter: None,
            previous_word_filter: None,
        })
    }

    /// Build a CQL request using the observed advanced-search envelope.
    /// This does not parse or estimate query cost.
    pub fn cql(input: &QueryInput, page: u32, page_size: u32) -> Result<Self, &'static str> {
        let cql = preview(input)?;
        let mut request = Self::new(cql, page, page_size)?;
        request.kind = SearchKind::Cql;
        request.requires_lexical_attributes = matches!(
            input.kind,
            QueryKind::Lemma | QueryKind::ReducedWord | QueryKind::ReducedPhrase
        );
        Ok(request)
    }

    pub fn filtered(
        input: &QueryInput,
        filters: &[MetadataFilter],
        page: u32,
        page_size: u32,
    ) -> Result<Self, &'static str> {
        let mut request = Self::cql(input, page, page_size)?;
        request.query = filtered_literal(input, filters)?;
        Ok(request)
    }

    /// The one verified view operation: sort by the word immediately after KWIC.
    pub fn with_right_word_sort(mut self, enabled: bool) -> Result<Self, &'static str> {
        if enabled
            && (self.kind != SearchKind::Cql
                || self.corpus != CorpusId::V4
                || self.lexical_attributes
                || self.previous_word_filter.is_some()
                || self.left_context.is_some()
                || self.right_context.is_some())
        {
            return Err(
                "Server sorting currently requires V4 CQL, word display and default view widths.",
            );
        }
        self.server_sort = enabled;
        Ok(self)
    }

    pub fn is_sorted(&self) -> bool {
        self.server_sort
    }

    pub fn with_next_word_filter(
        mut self,
        filter: Option<NextWordFilter>,
    ) -> Result<Self, &'static str> {
        if filter.as_ref().is_some_and(|f| {
            self.kind != SearchKind::Cql
                || self.corpus != CorpusId::V4
                || self.lexical_attributes
                || self.previous_word_filter.is_some()
                || self.left_context.is_some()
                || self.right_context.is_some()
                || f.word.chars().count() > 128
                || !crate::query::literal(&f.word, false)
        }) {
            return Err(
                "Next-word filter requires V4 CQL, one exact Syriac literal, word display and fixed view widths; cannot combine with previous-word filter.",
            );
        }
        self.next_word_filter = filter;
        Ok(self)
    }

    pub fn next_word_filter(&self) -> Option<&NextWordFilter> {
        self.next_word_filter.as_ref()
    }

    pub fn with_previous_word_filter(
        mut self,
        filter: Option<NextWordFilter>,
    ) -> Result<Self, &'static str> {
        if filter.as_ref().is_some_and(|f| {
            self.kind != SearchKind::Cql
                || self.corpus != CorpusId::V4
                || self.lexical_attributes
                || self.next_word_filter.is_some()
                || self.server_sort
                || self.left_context.is_some()
                || self.right_context.is_some()
                || f.word.chars().count() > 128
                || !crate::query::literal(&f.word, false)
        }) {
            return Err(
                "Previous-word filter requires V4 CQL, one exact Syriac literal, word display and fixed view widths; cannot combine with next-word filter or sort.",
            );
        }
        self.previous_word_filter = filter;
        Ok(self)
    }

    pub fn previous_word_filter(&self) -> Option<&NextWordFilter> {
        self.previous_word_filter.as_ref()
    }

    pub fn uses_view(&self) -> bool {
        self.server_sort || self.next_word_filter.is_some() || self.previous_word_filter.is_some()
    }

    pub fn sort_chain(&self) -> Vec<String> {
        let mut chain = vec![format!("q{}", self.query)];
        if let Some(filter) = &self.next_word_filter {
            chain.push(filter.operation(false));
        }
        if let Some(filter) = &self.previous_word_filter {
            chain.push(filter.operation(true));
        }
        if self.server_sort {
            chain.push("sword/ 1>0".into());
        }
        chain
    }

    pub fn view_parameters(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("corpname", self.corpus.name().into())];
        params.extend(self.sort_chain().into_iter().map(|q| ("q", q)));
        params.extend([
            ("format", "json".into()),
            ("asyn", "0".into()),
            ("fromp", self.page.to_string()),
            ("pagesize", self.page_size.to_string()),
            ("attrs", "word".into()),
            ("refs", "=doc.id".into()),
            ("viewmode", "kwic".into()),
            ("kwicleftctx", "-1".into()),
            ("kwicrightctx", "1".into()),
        ]);
        params
    }

    pub fn corpus(&self) -> CorpusId {
        self.corpus
    }

    /// Older schemas only advertise word. Expert raw CQL is passed through;
    /// the provider validates its attribute references.
    pub fn with_corpus(mut self, corpus: CorpusId) -> Result<Self, &'static str> {
        if corpus != CorpusId::V4
            && (self.kind == SearchKind::Basic
                || self.requires_lexical_attributes
                || self.lexical_attributes)
        {
            return Err(
                "Older SIMTHO corpora expose only word: use exact word/phrase or compatible expert CQL without lexical display.",
            );
        }
        self.corpus = corpus;
        Ok(self)
    }

    pub(crate) fn query_row(&self) -> Value {
        match self.kind {
            SearchKind::Basic => json!({
                "queryselector": "iqueryrow",
                "iquery": self.query
            }),
            SearchKind::Cql => json!({
                "queryselector": "cqlrow",
                "cql": self.query,
                "default_attr": ""
            }),
        }
    }

    pub fn page(&self) -> u32 {
        self.page
    }

    pub fn page_size(&self) -> u32 {
        self.page_size
    }

    /// Opt in to the observed word/lc/lemma display. The extra attribute
    /// string is provider-rendered and its separators are not interpreted.
    pub fn with_lexical_attributes(mut self, enabled: bool) -> Self {
        self.lexical_attributes = enabled || self.pos_attributes;
        self
    }

    /// Display only observed attribute combinations. POS implies lexical display.
    /// The # suffix is provider syntax; its unit has not been independently established.
    pub fn with_display(
        mut self,
        include_pos: bool,
        left: Option<u32>,
        right: Option<u32>,
    ) -> Result<Self, &'static str> {
        if [left, right]
            .into_iter()
            .flatten()
            .any(|width| !(1..=50).contains(&width))
        {
            return Err("Explicit context widths must be 1–50 in the provider's # units.");
        }
        if include_pos && self.corpus != CorpusId::V4 {
            return Err("POS display is unavailable in the older corpus schemas.");
        }
        self.pos_attributes = include_pos;
        self.lexical_attributes |= include_pos;
        self.left_context = left;
        self.right_context = right;
        Ok(self)
    }

    pub fn attributes(&self) -> &'static str {
        if self.pos_attributes {
            "word,lc,lemma,pos"
        } else if self.lexical_attributes {
            "word,lc,lemma"
        } else {
            "word"
        }
    }

    pub fn context_width(&self) -> &'static str {
        if self.lexical_attributes {
            "5#"
        } else {
            "100#"
        }
    }

    pub fn left_context_width(&self) -> String {
        if self.uses_view() {
            return "-1".into();
        }
        self.left_context
            .map_or_else(|| self.context_width().into(), |n| format!("{n}#"))
    }

    pub fn right_context_width(&self) -> String {
        if self.uses_view() {
            return "1".into();
        }
        self.right_context
            .map_or_else(|| self.context_width().into(), |n| format!("{n}#"))
    }

    pub fn explicit_left_context(&self) -> bool {
        self.left_context.is_some()
    }

    pub fn explicit_right_context(&self) -> bool {
        self.right_context.is_some()
    }

    /// Pass these to an HTTP client's query serializer exactly once.
    pub fn query_parameters(&self) -> Vec<(&'static str, String)> {
        let query = json!({"concordance_query": [self.query_row()]});
        vec![
            ("corpname", self.corpus.name().into()),
            ("attrs", self.attributes().into()),
            ("refs", "=doc.id".into()),
            ("attr_allpos", "all".into()),
            ("viewmode", "kwic".into()),
            ("cup_hl", "q".into()),
            ("structs", "s,g".into()),
            ("fromp", self.page.to_string()),
            ("pagesize", self.page_size.to_string()),
            ("kwicleftctx", self.left_context_width()),
            ("kwicrightctx", self.right_context_width()),
            ("json", query.to_string()),
        ]
    }

    /// Reopen the original search, not an exact snapshot of its response page.
    /// No provider-supplied URL or session information is used.
    pub fn query_url(&self) -> String {
        self.form_parameters().remove(0).1
    }

    /// Candidate form body; a browser capture contained results_url, but its
    /// necessity and the minimal accepted fragment have not been established.
    /// The original browser URL had a stale keyword; construct a coherent URL
    /// from this request instead of copying unrelated browser state.
    pub fn form_parameters(&self) -> Vec<(&'static str, String)> {
        if self.kind == SearchKind::Cql {
            let url = format!(
                "https://simtho.bethmardutho.org/#concordance?corpname={corpus}&tab=basic&queryselector=cql&cql={}&showresults=1",
                encode_component(&self.query),
                corpus = self.corpus.name()
            );
            return vec![("results_url", url)];
        }
        let operations = json!([{
            "name": "iquery",
            "arg": self.query,
            "query": {"queryselector": "iqueryrow", "iquery": self.query},
            "id": 1
        }]);
        let results_url = format!(
            "https://simtho.bethmardutho.org/#concordance?corpname={corpus}&tab=basic&keyword={}&attrs={}&viewmode=kwic&attr_allpos=all&itemsPerPage={}&structs=s%2Cg&refs=%3Ddoc.id&operations={}&showresults=1",
            encode_component(&self.query),
            encode_component(self.attributes()),
            self.page_size,
            encode_component(&operations.to_string()),
            corpus = self.corpus.name()
        );
        vec![("results_url", results_url)]
    }
}

/// A bounded candidate request for a multi-level frequency table.
/// Attribute selection is restricted to the captured and documented fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FrequencyAttribute {
    Word,
    Lemma,
    ReducedWord,
    DocumentId,
    Author,
    Period,
    Translation,
    Genre,
    Meter,
}

impl FrequencyAttribute {
    pub fn name(self) -> &'static str {
        match self {
            Self::Word => "word",
            Self::Lemma => "lemma",
            Self::ReducedWord => "lc",
            Self::DocumentId => "doc.id",
            Self::Author => "doc.Author",
            Self::Period => "doc.Period",
            Self::Translation => "doc.Translation",
            Self::Genre => "doc.Genre",
            Self::Meter => "doc.Meter",
        }
    }
}

/// Logical token position relative to the KWIC, independent of visual RTL.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FrequencyContext {
    #[default]
    Kwic,
    PreviousWord,
    NextWord,
}

impl FrequencyContext {
    fn code(self) -> &'static str {
        match self {
            Self::Kwic => "NaN0",
            Self::PreviousWord => "-1<0",
            Self::NextWord => "1>0",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FrequencySort {
    #[default]
    Frequency,
    FirstValue,
}

impl FrequencySort {
    fn code(self) -> &'static str {
        match self {
            Self::Frequency => "freq",
            Self::FirstValue => "0",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FrequencyRequest {
    search: BasicRequest,
    attributes: Vec<FrequencyAttribute>,
    context: FrequencyContext,
    sort: FrequencySort,
    page: u32,
    limit: u32,
}

impl FrequencyRequest {
    pub fn new(
        input: &QueryInput,
        attributes: Vec<FrequencyAttribute>,
        page: u32,
        limit: u32,
    ) -> Result<Self, &'static str> {
        if attributes.is_empty() || attributes.len() > 3 {
            return Err("Expected one to three frequency attributes.");
        }
        if !(1..=MAX_PAGE).contains(&page) || !(1..=MAX_FREQUENCY_ITEMS).contains(&limit) {
            return Err("Frequency page or limit outside offline contract bounds.");
        }
        if attributes
            .iter()
            .enumerate()
            .any(|(i, a)| attributes[..i].contains(a))
        {
            return Err("Frequency attributes must be distinct.");
        }
        Ok(Self {
            search: BasicRequest::cql(input, 1, 1)?,
            attributes,
            context: FrequencyContext::Kwic,
            sort: FrequencySort::Frequency,
            page,
            limit,
        })
    }

    pub fn corpus(&self) -> CorpusId {
        self.search.corpus()
    }

    pub fn with_corpus(mut self, corpus: CorpusId) -> Result<Self, &'static str> {
        if corpus != CorpusId::V4
            && (self.context != FrequencyContext::Kwic || self.sort != FrequencySort::Frequency)
        {
            return Err("Neighbor context and alternative sorting currently require V4.");
        }
        if corpus != CorpusId::V4
            && self.attributes.iter().any(|a| {
                matches!(
                    a,
                    FrequencyAttribute::Lemma | FrequencyAttribute::ReducedWord
                )
            })
        {
            return Err("Older SIMTHO corpora do not expose lemma or lc.");
        }
        self.search = self.search.with_corpus(corpus)?;
        Ok(self)
    }

    pub fn with_options(
        mut self,
        context: FrequencyContext,
        sort: FrequencySort,
    ) -> Result<Self, &'static str> {
        if (context != FrequencyContext::Kwic || sort != FrequencySort::Frequency)
            && (self.corpus() != CorpusId::V4 || self.attributes != [FrequencyAttribute::Word])
        {
            return Err(
                "Neighbor context and alternative sorting currently require V4 and a single word grouping.",
            );
        }
        self.context = context;
        self.sort = sort;
        Ok(self)
    }

    pub fn context(&self) -> FrequencyContext {
        self.context
    }

    pub fn sort(&self) -> FrequencySort {
        self.sort
    }

    pub fn attributes(&self) -> &[FrequencyAttribute] {
        &self.attributes
    }

    pub fn page(&self) -> u32 {
        self.page
    }

    pub fn limit(&self) -> u32 {
        self.limit
    }

    pub(crate) fn requested_query(&self) -> Value {
        json!([self.search.query_row()])
    }

    pub fn query_parameters(&self) -> Vec<(String, String)> {
        let mut params = vec![
            ("corpname".into(), self.corpus().name().into()),
            ("format".into(), "json".into()),
            ("fmaxitems".into(), self.limit.to_string()),
            ("fpage".into(), self.page.to_string()),
            ("freq_sort".into(), self.sort.code().into()),
            ("group".into(), "0".into()),
            ("showpoc".into(), "1".into()),
            ("showreltt".into(), "1".into()),
            ("showrel".into(), "1".into()),
            ("freqlevel".into(), self.attributes.len().to_string()),
        ];
        for (index, attr) in self.attributes.iter().enumerate() {
            params.push((format!("ml{}attr", index + 1), attr.name().into()));
            // The default retains the captured opaque NaN0; only explicit
            // single-word neighboring positions have independent live evidence.
            params.push((format!("ml{}ctx", index + 1), self.context.code().into()));
        }
        params.push((
            "json".into(),
            json!({"concordance_query": [self.search.query_row()]}).to_string(),
        ));
        params
    }

    /// Candidate nested UI state, derived from the supplied capture.
    pub fn form_parameters(&self) -> Vec<(&'static str, String)> {
        // For extended options use only the original query link, as in the
        // live diagnostic. Do not invent a browser state for the frequency form.
        if self.context != FrequencyContext::Kwic || self.sort != FrequencySort::Frequency {
            return self.search.form_parameters();
        }
        let levels: Vec<_> = self
            .attributes
            .iter()
            .map(|attr| json!({"attr": attr.name(), "context": "0", "base": "kwic"}))
            .collect();
        let url = format!(
            "https://simtho.bethmardutho.org/#concordance?corpname={corpus}&tab=basic&queryselector=cql&cql={}&showresults=1&f_freqml={}&f_tab=advanced",
            encode_component(&self.search.query),
            encode_component(&json!(levels).to_string()),
            corpus = self.corpus().name()
        );
        vec![("results_url", url)]
    }
}

/// Percent encoding for individual components inside the nested UI URL.
/// The outer form body is serialized separately by the HTTP client.
pub(crate) fn encode_component(value: &str) -> String {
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
    use crate::query::QueryKind;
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

    #[test]
    fn captured_cql_envelope() {
        let request = BasicRequest::cql(
            &QueryInput {
                kind: QueryKind::Cql,
                text: "<doc>".into(),
            },
            1,
            20,
        )
        .unwrap();
        let params: BTreeMap<_, _> = request.query_parameters().into_iter().collect();
        let query: Value = serde_json::from_str(&params["json"]).unwrap();
        assert_eq!(
            query,
            json!({"concordance_query":[{"queryselector":"cqlrow","cql":"<doc>","default_attr":""}]})
        );
        assert!(request.form_parameters()[0].1.contains("cql=%3Cdoc%3E"));
        assert!(!params.contains_key("q"));
    }

    #[test]
    fn lemma_builder_uses_cql_envelope() {
        let request = BasicRequest::cql(
            &QueryInput {
                kind: QueryKind::Lemma,
                text: "ܐܣܛܠܐ".into(),
            },
            1,
            5,
        )
        .unwrap();
        assert_eq!(request.query_row()["cql"], r#"[lemma="ܐܣܛܠܐ"]"#);
    }

    #[test]
    fn captured_multilevel_frequency_shape_is_bounded() {
        let input = QueryInput {
            kind: QueryKind::Cql,
            text: "<doc>".into(),
        };
        let request = FrequencyRequest::new(
            &input,
            vec![FrequencyAttribute::Translation, FrequencyAttribute::Word],
            1,
            50,
        )
        .unwrap();
        let params: BTreeMap<_, _> = request.query_parameters().into_iter().collect();
        assert_eq!(params["freqlevel"], "2");
        assert_eq!(params["ml1attr"], "doc.Translation");
        assert_eq!(params["ml2attr"], "word");
        assert_eq!(params["ml1ctx"], "NaN0");
        assert_eq!(params["ml2ctx"], "NaN0");
        assert_eq!(params["fmaxitems"], "50");
        assert_eq!(params["format"], "json");
        let body: Value = serde_json::from_str(&params["json"]).unwrap();
        assert_eq!(body["concordance_query"][0]["cql"], "<doc>");
        assert!(request.form_parameters()[0].1.contains("f_freqml=%5B"));
        assert!(FrequencyRequest::new(&input, vec![], 1, 1).is_err());
        assert!(
            FrequencyRequest::new(
                &input,
                vec![FrequencyAttribute::Word, FrequencyAttribute::Word],
                1,
                1,
            )
            .is_err()
        );
        assert!(FrequencyRequest::new(&input, vec![FrequencyAttribute::Word], 1, 5000).is_err());
    }

    #[test]
    fn lexical_display_uses_observed_attributes_and_short_context() {
        let request = BasicRequest::new("ܥܒܕ".into(), 1, 5)
            .unwrap()
            .with_lexical_attributes(true);
        let params: BTreeMap<_, _> = request.query_parameters().into_iter().collect();
        assert_eq!(params["attrs"], "word,lc,lemma");
        assert_eq!(params["attr_allpos"], "all");
        assert_eq!(params["kwicleftctx"], "5#");
        assert_eq!(params["kwicrightctx"], "5#");
    }
    #[test]
    fn legacy_query_identity_and_attribute_restrictions() {
        let q = QueryInput {
            kind: QueryKind::Word,
            text: "ܕܪܕ".into(),
        };
        let request = BasicRequest::cql(&q, 1, 1)
            .unwrap()
            .with_corpus(CorpusId::V2)
            .unwrap();
        assert_eq!(request.corpus(), CorpusId::V2);
        let params: BTreeMap<_, _> = request.query_parameters().into_iter().collect();
        assert_eq!(params["corpname"], "simthoV2");
        assert!(request.form_parameters()[0].1.contains("corpname=simthoV2"));
        assert!(
            BasicRequest::new("ܕܪܕ".into(), 1, 1)
                .unwrap()
                .with_corpus(CorpusId::V2)
                .is_err()
        );
        let q = QueryInput {
            kind: QueryKind::Lemma,
            text: "ܕܪܕ".into(),
        };
        assert!(
            BasicRequest::cql(&q, 1, 1)
                .unwrap()
                .with_corpus(CorpusId::V3b)
                .is_err()
        );
        assert!(
            FrequencyRequest::new(&q, vec![FrequencyAttribute::Lemma], 1, 1)
                .unwrap()
                .with_corpus(CorpusId::V2)
                .is_err()
        );
    }
    #[test]
    fn extended_display_preserves_defaults_and_rejects_legacy_pos() {
        let request = BasicRequest::new("ܕܪܕ".into(), 1, 1)
            .unwrap()
            .with_display(true, Some(3), Some(7))
            .unwrap();
        let params: BTreeMap<_, _> = request.query_parameters().into_iter().collect();
        assert_eq!(params["attrs"], "word,lc,lemma,pos");
        assert_eq!(params["kwicleftctx"], "3#");
        assert_eq!(params["kwicrightctx"], "7#");
        assert!(request.clone().with_corpus(CorpusId::V2).is_err());
        assert!(request.clone().with_display(true, Some(0), None).is_err());
        assert!(request.with_display(true, None, Some(51)).is_err());
    }

    #[test]
    fn three_distinct_frequency_levels_preserve_order() {
        let input = QueryInput {
            kind: QueryKind::Cql,
            text: "[word=\"ܕܪܕ\"]".into(),
        };
        let request = FrequencyRequest::new(
            &input,
            vec![
                FrequencyAttribute::Genre,
                FrequencyAttribute::Meter,
                FrequencyAttribute::Word,
            ],
            1,
            5,
        )
        .unwrap();
        let params: BTreeMap<_, _> = request.query_parameters().into_iter().collect();
        assert_eq!(params["freqlevel"], "3");
        assert_eq!(params["ml1attr"], "doc.Genre");
        assert_eq!(params["ml2attr"], "doc.Meter");
        assert_eq!(params["ml3attr"], "word");
        assert!(
            FrequencyRequest::new(
                &input,
                vec![
                    FrequencyAttribute::Genre,
                    FrequencyAttribute::Meter,
                    FrequencyAttribute::Genre
                ],
                1,
                5
            )
            .is_err()
        );
        assert!(
            FrequencyRequest::new(
                &input,
                vec![
                    FrequencyAttribute::Genre,
                    FrequencyAttribute::Meter,
                    FrequencyAttribute::Word,
                    FrequencyAttribute::Author
                ],
                1,
                5
            )
            .is_err()
        );
    }
    #[test]
    fn neighbor_filters_are_bounded_and_next_filter_precedes_sort() {
        let input = QueryInput {
            kind: QueryKind::Word,
            text: "ܡܠܟܐ".into(),
        };
        let request = BasicRequest::cql(&input, 1, 2).unwrap();
        let filter = NextWordFilter {
            word: "ܦ".into(),
            exclude: true,
        };
        let filtered = request
            .clone()
            .with_next_word_filter(Some(filter.clone()))
            .unwrap();
        assert!(filtered.uses_view());
        assert_eq!(filtered.sort_chain()[1], "n1>0 1>0 1 [word=\"ܦ\"]");
        let combined = filtered.clone().with_right_word_sort(true).unwrap();
        assert_eq!(
            combined.sort_chain(),
            vec!["q[word=\"ܡܠܟܐ\"]", "n1>0 1>0 1 [word=\"ܦ\"]", "sword/ 1>0"]
        );
        assert_eq!(
            combined
                .view_parameters()
                .into_iter()
                .filter(|(k, _)| *k == "q")
                .count(),
            3
        );
        assert!(
            filtered
                .with_previous_word_filter(Some(filter.clone()))
                .is_err()
        );
        let previous = request
            .clone()
            .with_previous_word_filter(Some(filter.clone()))
            .unwrap();
        assert_eq!(previous.sort_chain()[1], "n-1 -1 -1 [word=\"ܦ\"]");
        assert!(previous.clone().with_right_word_sort(true).is_err());
        assert!(
            previous
                .with_next_word_filter(Some(filter.clone()))
                .is_err()
        );
        assert_eq!(
            request
                .clone()
                .with_right_word_sort(true)
                .unwrap()
                .with_next_word_filter(Some(filter.clone()))
                .unwrap()
                .sort_chain(),
            combined.sort_chain()
        );
        assert!(
            request
                .clone()
                .with_corpus(CorpusId::V2)
                .unwrap()
                .with_next_word_filter(Some(filter))
                .is_err()
        );
        assert!(
            request
                .with_next_word_filter(Some(NextWordFilter {
                    word: "ܦ.*".into(),
                    exclude: false
                }))
                .is_err()
        );
    }
}
