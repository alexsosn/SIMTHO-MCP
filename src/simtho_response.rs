//! Decode the observed SIMTHO concordance response, offline.
//! Basic search independently validated; other modes require separate evidence.
use crate::bonito::{Completion, DecodeError, Finished, Hit, MAX_RESPONSE_BYTES};
use crate::simtho_request::{BasicRequest, NextWordFilter};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum NumberOrString {
    Number(u32),
    String(String),
}

impl NumberOrString {
    fn number(&self) -> Result<u32, DecodeError> {
        match self {
            Self::Number(n) => Ok(*n),
            Self::String(s) => s.parse().map_err(|_| DecodeError::InvalidJsonOrShape),
        }
    }
}

#[derive(Debug, Deserialize)]
struct Echo {
    corpname: String,
    fromp: NumberOrString,
    pagesize: NumberOrString,
    #[serde(default)]
    concordance_query: Value,
    q: Option<Vec<String>>,
    refs: Option<String>,
    viewmode: Option<String>,
    attrs: Option<String>,
    kwicleftctx: Option<String>,
    kwicrightctx: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Wire {
    #[serde(rename = "Lines")]
    lines: Vec<Hit>,
    request: Echo,
    concsize: Option<u64>,
    fullsize: Option<u64>,
    concordance_size_limit: Option<u64>,
    relsize: Option<f64>,
    finished: Option<Finished>,
    righttoleft: Option<bool>,
    q: Option<Vec<String>>,
    api_version: Option<String>,
    manatee_version: Option<String>,
    sc_strcts: Option<Vec<[String; 2]>>,
}

#[derive(Debug, Serialize)]
pub struct SimthoConcordance {
    pub corpus: &'static str,
    pub reported_version: &'static str,
    pub requested_query: Value,
    pub requested_attributes: &'static str,
    pub echoed_attributes: Option<String>,
    pub requested_left_context: String,
    pub requested_right_context: String,
    pub echoed_left_context: Option<String>,
    pub echoed_right_context: Option<String>,
    pub lexical_annotation_note: &'static str,
    pub effective_queries: Option<Vec<String>>,
    pub server_sort: Option<&'static str>,
    pub next_word_filter: Option<NextWordFilter>,
    pub previous_word_filter: Option<NextWordFilter>,
    pub requested_operation_chain: Option<Vec<String>>,
    pub page: u32,
    pub page_size: u32,
    pub reported_occurrences: Option<u64>,
    pub reported_fullsize: Option<u64>,
    pub reported_size_limit: Option<u64>,
    pub reported_relative_size: Option<f64>,
    pub completion: Completion,
    pub right_to_left: Option<bool>,
    pub api_version: Option<String>,
    pub manatee_version: Option<String>,
    pub structures: Option<Vec<[String; 2]>>,
    pub hits: Vec<Hit>,
}

/// Coverage of this response only, not a statement of lexical recall.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResultCoverage {
    AllReportedHitsReturned,
    Subset,
    Unknown,
}

/// Navigation hints for a single explicit page. Never fetch the next page automatically.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct PageNavigation {
    pub offset: u64,
    pub next_page: Option<u32>,
    pub previous_page: Option<u32>,
    pub end_of_reported_results: Option<bool>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct PossibleDuplicate {
    /// An exact image URL shared by multiple hits with matching KWIC/context.
    /// This is a hint, not a bibliographic identity or a unique-hit count.
    pub image_url: String,
    pub token_positions: Vec<u64>,
}

/// Hits on this page that begin at the same token, as a gap such as `[]{0,2}` can produce.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct OverlappingHits {
    pub token_position: u64,
    /// One-based numbers in this page's list of hits.
    pub hit_numbers: Vec<usize>,
}

impl SimthoConcordance {
    /// The same place counted more than once. Nothing is removed.
    pub fn overlapping_hits(&self) -> Vec<OverlappingHits> {
        let mut starts: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
        for (index, hit) in self.hits.iter().enumerate() {
            if let Some(position) = hit.toknum {
                starts.entry(position).or_default().push(index + 1);
            }
        }
        starts
            .into_iter()
            .filter(|(_, hit_numbers)| hit_numbers.len() > 1)
            .map(|(token_position, hit_numbers)| OverlappingHits {
                token_position,
                hit_numbers,
            })
            .collect()
    }

    pub fn result_coverage(&self) -> ResultCoverage {
        let returned = self.hits.len() as u64;
        if self.reported_occurrences.is_some_and(|n| n > returned)
            || self.reported_fullsize.is_some_and(|n| n > returned)
            || self.page > 1
        {
            return ResultCoverage::Subset;
        }
        if self.completion == Completion::ReportedFinished
            && self.reported_occurrences == Some(returned)
            && self.reported_fullsize == Some(returned)
            && self.reported_size_limit == Some(0)
        {
            ResultCoverage::AllReportedHitsReturned
        } else {
            ResultCoverage::Unknown
        }
    }

    pub fn page_navigation(&self) -> PageNavigation {
        let offset = u64::from(self.page - 1) * u64::from(self.page_size);
        let end = offset + self.hits.len() as u64;
        let known_total = match self.completion {
            Completion::ReportedFinished => self.reported_occurrences,
            _ => None,
        };
        let end_of_reported_results = known_total.map(|total| end >= total);
        let next_page = if self.hits.len() as u32 == self.page_size
            && self.page < crate::bonito::MAX_PAGE
            && known_total.is_some_and(|total| total > end)
        {
            Some(self.page + 1)
        } else {
            None
        };
        PageNavigation {
            offset,
            next_page,
            previous_page: self.page.checked_sub(1).filter(|&p| p > 0),
            end_of_reported_results,
        }
    }

    /// Explicit finished zero counts, not a proof of exhaustive search.
    /// The observed empty response omits size_limit and effective queries.
    pub fn reported_zero(&self) -> bool {
        self.page == 1
            && self.hits.is_empty()
            && self.completion == Completion::ReportedFinished
            && self.reported_occurrences == Some(0)
            && self.reported_fullsize == Some(0)
            && matches!(self.reported_size_limit, None | Some(0))
    }

    /// Never remove or collapse occurrences. Only flag same-image, same-context
    /// hits with different corpus token positions on this returned page.
    pub fn possible_duplicates(&self) -> Vec<PossibleDuplicate> {
        type Key = (String, Vec<String>, Vec<String>, Vec<String>);
        let mut groups: BTreeMap<Key, Vec<u64>> = BTreeMap::new();
        for hit in &self.hits {
            let (Some(position), Some(links)) = (hit.toknum, &hit.links) else {
                continue;
            };
            for link in links.iter().filter(|link| link.mediatype == "image") {
                let key = (
                    link.url.clone(),
                    hit.left.iter().map(|s| s.text.clone()).collect(),
                    hit.kwic.iter().map(|s| s.text.clone()).collect(),
                    hit.right.iter().map(|s| s.text.clone()).collect(),
                );
                groups.entry(key).or_default().push(position);
            }
        }
        groups
            .into_iter()
            .filter_map(|((image_url, _, _, _), mut positions)| {
                positions.sort_unstable();
                positions.dedup();
                (positions.len() > 1).then_some(PossibleDuplicate {
                    image_url,
                    token_positions: positions,
                })
            })
            .collect()
    }
}

pub fn decode_concordance(
    request: &BasicRequest,
    bytes: &[u8],
) -> Result<SimthoConcordance, DecodeError> {
    if bytes.len() > MAX_RESPONSE_BYTES {
        return Err(DecodeError::Oversized);
    }
    let json: Value = serde_json::from_slice(bytes).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    if json.get("error").is_some_and(|v| !v.is_null()) {
        return Err(DecodeError::UpstreamError);
    }
    let wire: Wire = serde_json::from_value(json).map_err(|_| DecodeError::InvalidJsonOrShape)?;
    let requested_query = json!([request.query_row()]);
    let page = wire.request.fromp.number()?;
    let page_size = wire.request.pagesize.number()?;
    let explicit_empty_view = wire.lines.is_empty()
        && page == 1
        && wire.concsize == Some(0)
        && wire.fullsize == Some(0)
        && matches!(
            wire.finished,
            Some(Finished::Bool(true) | Finished::Number(1))
        )
        && matches!(wire.concordance_size_limit, None | Some(0));
    if wire.request.corpname != request.corpus().name()
        || page != request.page()
        || page_size != request.page_size()
        || (!request.uses_view() && wire.request.concordance_query != requested_query)
        || (request.uses_view()
            && (wire.request.q.as_ref() != Some(&request.sort_chain())
                || (wire.q.as_ref() != Some(&request.sort_chain())
                    && !(explicit_empty_view && wire.q.is_none()))
                || wire.request.refs.as_deref() != Some("=doc.id")
                || wire.request.viewmode.as_deref() != Some("kwic")
                || wire.request.attrs.as_deref() != Some("word")
                || wire.request.kwicleftctx.as_deref() != Some("-1")
                || wire.request.kwicrightctx.as_deref() != Some("1")))
        || wire
            .request
            .attrs
            .as_deref()
            .is_some_and(|a| a != request.attributes())
        || (request.attributes() != "word" && wire.request.attrs.is_none())
        || (request.explicit_left_context()
            && wire.request.kwicleftctx.as_deref() != Some(request.left_context_width().as_str()))
        || (request.explicit_right_context()
            && wire.request.kwicrightctx.as_deref() != Some(request.right_context_width().as_str()))
    {
        return Err(DecodeError::Contradictory);
    }
    if wire.lines.len() > page_size as usize {
        return Err(DecodeError::TooManyHits);
    }
    let completion = match wire.finished {
        Some(Finished::Bool(true) | Finished::Number(1)) => Completion::ReportedFinished,
        Some(Finished::Bool(false) | Finished::Number(0)) => Completion::ReportedUnfinished,
        Some(Finished::Number(_)) => return Err(DecodeError::InvalidJsonOrShape),
        None => Completion::Unknown,
    };
    let offset = u64::from(page - 1) * u64::from(page_size);
    let returned_end = offset + wire.lines.len() as u64;
    if (!wire.lines.is_empty()
        && completion == Completion::ReportedFinished
        && wire.concsize.is_some_and(|n| n < returned_end))
        || wire.concsize.is_some_and(|n| n < wire.lines.len() as u64)
        || wire.fullsize.is_some_and(|n| n < wire.lines.len() as u64)
        || wire
            .lines
            .iter()
            .any(|hit| hit.kwic.is_empty() || hit.kwic.iter().all(|s| s.text.trim().is_empty()))
    {
        return Err(DecodeError::Contradictory);
    }
    let mut hits = wire.lines;
    if let Some(right_to_left) = wire.righttoleft {
        for hit in &mut hits {
            hit.set_reading_order(right_to_left);
        }
    }
    Ok(SimthoConcordance {
        corpus: request.corpus().name(),
        reported_version: request.corpus().version(),
        requested_query,
        requested_attributes: request.attributes(),
        echoed_attributes: wire.request.attrs,
        requested_left_context: request.left_context_width(),
        requested_right_context: request.right_context_width(),
        echoed_left_context: wire.request.kwicleftctx,
        echoed_right_context: wire.request.kwicrightctx,
        lexical_annotation_note: "Quote before, match and after when present: they are in reading order, and absent if the provider reports no direction. Left and Right (with include_segments) are the provider's sides of the page: in right-to-left text Left follows the match and Right precedes it. left_context sets the width before the match, right_context after it. Operation view uses signed token widths per provider documentation; ordinary concordance uses # units. Raw attr strings are provider-rendered; lemma/POS accuracy, separator semantics and contextual disambiguation are not established. Context widths use provider # units, not verified token counts. A search match is not a validated morphological analysis.",
        effective_queries: wire.q,
        server_sort: request.is_sorted().then_some("word_after_kwic"),
        next_word_filter: request.next_word_filter().cloned(),
        previous_word_filter: request.previous_word_filter().cloned(),
        requested_operation_chain: request.uses_view().then(|| request.sort_chain()),
        page,
        page_size,
        reported_occurrences: wire.concsize,
        reported_fullsize: wire.fullsize,
        reported_size_limit: wire.concordance_size_limit,
        reported_relative_size: wire.relsize,
        completion,
        right_to_left: wire.righttoleft,
        api_version: wire.api_version,
        manatee_version: wire.manatee_version,
        structures: wire.sc_strcts,
        hits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> BasicRequest {
        BasicRequest::new("ܡܠܟܐ".into(), 1, 2).unwrap()
    }

    fn fixture() -> Value {
        serde_json::from_slice(include_bytes!("../tests/fixtures/synthetic_simtho.json")).unwrap()
    }

    fn decode(value: &Value) -> Result<SimthoConcordance, DecodeError> {
        decode_concordance(&request(), &serde_json::to_vec(value).unwrap())
    }

    #[test]
    fn keeps_sentence_marks_beside_a_hit() {
        // Observed for a word near a sentence boundary: a mark in place of text.
        let mut body = fixture();
        let mark = json!({"strc": "</s><s>"});
        body["Lines"][0]["Right"]
            .as_array_mut()
            .unwrap()
            .insert(0, mark);
        let hit = &decode(&body).unwrap().hits[0];
        assert_eq!(hit.right[0].structure.as_deref(), Some("</s><s>"));
        assert_eq!(hit.right[0].text, "");
        body["Lines"][0]["Right"][0] = json!({"class": "x"});
        assert_eq!(decode(&body).unwrap_err(), DecodeError::InvalidJsonOrShape);
        // A mark is not a matched word.
        let mut body = fixture();
        body["Lines"][0]["Kwic"] = json!([{"strc": "<s>"}]);
        assert_eq!(decode(&body).unwrap_err(), DecodeError::Contradictory);
    }

    #[test]
    fn reading_order_follows_the_reported_direction() {
        let mut body = fixture();
        body["Lines"][0]["Left"] = json!([{"str": "ܓ"}, {"strc": "</s><s>"}, {"str": "ܕ "}]);
        body["Lines"][0]["Kwic"] = json!([{"str": "ܒ"}, {"str": " ܗ"}]);
        body["Lines"][0]["Right"] = json!([{"str": "ܐ"}, {"str": ","}]);
        let sides = |body: &Value| {
            let hit = &decode(body).unwrap().hits[0];
            let sides = (hit.before.clone(), hit.matched.clone(), hit.after.clone());
            // The provider's own arrays never move.
            assert_eq!(hit.left[0].text, "ܓ");
            assert_eq!(hit.right[0].text, "ܐ");
            sides
        };
        let text = |s: &str| Some(s.to_owned());
        assert_eq!(sides(&body), (text("ܐ ,"), text("ܒ ܗ"), text("ܓ ܕ")));
        body["righttoleft"] = json!(false);
        assert_eq!(sides(&body), (text("ܓ ܕ"), text("ܒ ܗ"), text("ܐ ,")));
        // No reported direction: no guess.
        body.as_object_mut().unwrap().remove("righttoleft");
        assert_eq!(sides(&body), (None, None, None));
        let serialized = serde_json::to_value(&decode(&body).unwrap().hits[0]).unwrap();
        assert!(serialized.get("before").is_none());
    }

    #[test]
    fn text_at_the_edge_of_a_page_is_empty_not_missing() {
        let mut body = fixture();
        body["Lines"][0]["Right"] = json!([]);
        let hit = serde_json::to_value(&decode(&body).unwrap().hits[0]).unwrap();
        assert_eq!(hit["before"], json!(""));
        assert_eq!(hit["match"], json!("ܡܠܟ̈ܐ"));
    }

    #[test]
    fn observed_shape_without_class_and_with_image_links() {
        let response = decode(&fixture()).unwrap();
        assert_eq!(response.reported_occurrences, Some(3));
        assert_eq!(response.reported_fullsize, Some(3));
        assert_eq!(response.reported_size_limit, Some(0));
        assert_eq!(response.right_to_left, Some(true));
        assert_eq!(response.page_size, 2);
        assert_eq!(response.completion, Completion::ReportedFinished);
        assert_eq!(response.hits.len(), 2);
        let hit = &response.hits[0];
        assert_eq!(hit.kwic[0].text, "ܡܠܟ̈ܐ");
        assert_eq!(hit.kwic[0].class, None);
        assert_eq!(hit.kwic[0].coll, Some(1));
        assert_eq!(hit.hitlen, Some(1));
        assert_eq!(hit.references, Some(json!(["SYNTHETIC"])));
        assert_eq!(hit.table_references, hit.references);
        assert_eq!(
            response.effective_queries,
            Some(vec![r#"q[lc="ܡܠܟܐ" | lemma="ܡܠܟܐ"]"#.into()])
        );
        assert_eq!(response.structures.unwrap()[0], ["doc", "doc"]);
        assert_eq!(hit.links.as_ref().unwrap()[0].mediatype, "image");
    }

    #[test]
    fn duplicate_hint_does_not_change_hit_count() {
        let response = decode(&fixture()).unwrap();
        assert_eq!(response.possible_duplicates().len(), 1);
        assert_eq!(
            response.possible_duplicates()[0].token_positions,
            vec![42, 84]
        );
        assert_eq!(response.hits.len(), 2);
        let mut altered = fixture();
        altered["Lines"][1]["Kwic"][0]["str"] = json!("ܐ");
        assert!(decode(&altered).unwrap().possible_duplicates().is_empty());
        altered["Lines"][1]["Links"] = json!([]);
        assert!(decode(&altered).unwrap().possible_duplicates().is_empty());
    }

    #[test]
    fn hits_that_begin_at_one_token_are_listed_and_kept() {
        assert!(decode(&fixture()).unwrap().overlapping_hits().is_empty());
        let mut altered = fixture();
        altered["Lines"][1]["toknum"] = json!(42);
        altered["Lines"][1]["hitlen"] = json!(3);
        let response = decode(&altered).unwrap();
        assert_eq!(
            response.overlapping_hits(),
            [OverlappingHits {
                token_position: 42,
                hit_numbers: vec![1, 2],
            }]
        );
        assert_eq!(response.hits.len(), 2);
    }

    #[test]
    fn mismatched_echo_is_rejected() {
        for (field, value) in [
            ("corpname", json!("simthoV3b")),
            ("fromp", json!("2")),
            ("pagesize", json!("1000")),
            ("concordance_query", json!([])),
        ] {
            let mut altered = fixture();
            altered["request"][field] = value;
            assert_eq!(decode(&altered).unwrap_err(), DecodeError::Contradictory);
        }
        let mut missing = fixture();
        missing.as_object_mut().unwrap().remove("request");
        assert_eq!(
            decode(&missing).unwrap_err(),
            DecodeError::InvalidJsonOrShape
        );
    }

    #[test]
    fn zero_requires_finished_echo_and_counts() {
        let mut zero = fixture();
        zero["Lines"] = json!([]);
        zero["concsize"] = json!(0);
        zero["fullsize"] = json!(0);
        assert!(decode(&zero).unwrap().reported_zero());
        let mut observed = zero.clone();
        observed
            .as_object_mut()
            .unwrap()
            .remove("concordance_size_limit");
        observed.as_object_mut().unwrap().remove("q");
        let response = decode(&observed).unwrap();
        assert!(response.reported_zero());
        assert_eq!(response.reported_size_limit, None);
        assert_eq!(response.effective_queries, None);
        assert_eq!(response.result_coverage(), ResultCoverage::Unknown);
        for (field, value) in [
            ("finished", json!(0)),
            ("fullsize", json!(null)),
            ("concordance_size_limit", json!(10)),
        ] {
            let mut altered = zero.clone();
            altered[field] = value;
            assert!(!decode(&altered).unwrap().reported_zero());
        }
    }

    #[test]
    fn malformed_oversized_and_over_limit_responses_fail() {
        assert_eq!(
            decode_concordance(&request(), b"{").unwrap_err(),
            DecodeError::InvalidJsonOrShape
        );
        assert_eq!(
            decode(&json!({"error":"denied"})).unwrap_err(),
            DecodeError::UpstreamError
        );
        assert_eq!(
            decode_concordance(&request(), &vec![b' '; MAX_RESPONSE_BYTES + 1]).unwrap_err(),
            DecodeError::Oversized
        );
        let mut altered = fixture();
        let hit = altered["Lines"][0].clone();
        altered["Lines"].as_array_mut().unwrap().push(hit);
        assert_eq!(decode(&altered).unwrap_err(), DecodeError::TooManyHits);
    }
    #[test]
    fn completion_does_not_imply_all_occurrences_returned() {
        let mut response = decode(&fixture()).unwrap();
        assert_eq!(response.completion, Completion::ReportedFinished);
        assert_eq!(response.result_coverage(), ResultCoverage::Subset);
        response.reported_occurrences = Some(2);
        response.reported_fullsize = Some(2);
        assert_eq!(
            response.result_coverage(),
            ResultCoverage::AllReportedHitsReturned
        );
        response.reported_size_limit = Some(20);
        assert_eq!(response.result_coverage(), ResultCoverage::Unknown);
        response.reported_size_limit = Some(0);
        response.completion = Completion::ReportedUnfinished;
        assert_eq!(response.result_coverage(), ResultCoverage::Unknown);
        response.completion = Completion::ReportedFinished;
        response.reported_fullsize = None;
        assert_eq!(response.result_coverage(), ResultCoverage::Unknown);
        response.reported_fullsize = Some(2);
        response.page = 2;
        assert_eq!(response.result_coverage(), ResultCoverage::Subset);
    }

    #[test]
    fn lexical_display_is_preserved_and_echo_checked() {
        let request = request().with_lexical_attributes(true);
        let mut body = fixture();
        body["request"]["attrs"] = json!("word,lc,lemma");
        body["Lines"][0]["Kwic"][0]["attr"] = json!("/ܡܠܟܐ/ܡܠܟܐ");
        let response = decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(response.requested_attributes, "word,lc,lemma");
        assert_eq!(response.echoed_attributes.as_deref(), Some("word,lc,lemma"));
        assert_eq!(response.hits[0].kwic[0].attr.as_deref(), Some("/ܡܠܟܐ/ܡܠܟܐ"));
        assert!(response.hits[1].kwic[0].attr.is_none());
        body["request"]["attrs"] = json!("word");
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        body["request"].as_object_mut().unwrap().remove("attrs");
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
    }
    #[test]
    fn navigation_distinguishes_last_page_and_empty_later_page() {
        let first = decode(&fixture()).unwrap();
        assert_eq!(first.page_navigation().next_page, Some(2));
        assert_eq!(first.page_navigation().end_of_reported_results, Some(false));

        let request = BasicRequest::new("ܡܠܟܐ".into(), 2, 2).unwrap();
        let mut body = fixture();
        body["request"]["fromp"] = json!("2");
        body["Lines"].as_array_mut().unwrap().truncate(1);
        let response = decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(response.page_navigation().offset, 2);
        assert_eq!(response.page_navigation().previous_page, Some(1));
        assert_eq!(response.page_navigation().next_page, None);
        assert_eq!(
            response.page_navigation().end_of_reported_results,
            Some(true)
        );
        assert!(!response.reported_zero());

        let request = BasicRequest::new("ܡܠܟܐ".into(), 3, 2).unwrap();
        body["request"]["fromp"] = json!("3");
        body["Lines"] = json!([]);
        let response = decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(response.page_navigation().offset, 4);
        assert_eq!(
            response.page_navigation().end_of_reported_results,
            Some(true)
        );
        assert!(!response.reported_zero());
        assert_eq!(response.result_coverage(), ResultCoverage::Subset);
    }

    #[test]
    fn rejects_nonempty_page_beyond_reported_finished_count() {
        let request = BasicRequest::new("ܡܠܟܐ".into(), 2, 2).unwrap();
        let mut body = fixture();
        body["request"]["fromp"] = json!("2");
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
    }

    #[test]
    fn unknown_or_unfinished_counts_do_not_offer_next_page() {
        let mut response = decode(&fixture()).unwrap();
        response.completion = Completion::ReportedUnfinished;
        assert_eq!(response.page_navigation().next_page, None);
        assert_eq!(response.page_navigation().end_of_reported_results, None);
        response.completion = Completion::ReportedFinished;
        response.reported_occurrences = None;
        assert_eq!(response.page_navigation().end_of_reported_results, None);
    }
    #[test]
    fn older_corpus_must_match_echo() {
        let input = crate::query::QueryInput {
            kind: crate::query::QueryKind::Cql,
            text: "[word=\"ܡܠܟܐ\"]".into(),
        };
        let request = BasicRequest::cql(&input, 1, 2)
            .unwrap()
            .with_corpus(crate::corpus::CorpusId::V2)
            .unwrap();
        let mut body = fixture();
        body["request"]["concordance_query"] = json!([request.query_row()]);
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        body["request"]["corpname"] = json!("simthoV2");
        let result = decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(result.corpus, "simthoV2");
        assert_eq!(result.reported_version, "0.2");
    }
    #[test]
    fn explicit_display_requires_matching_attributes_and_width_echo() {
        let request = request().with_display(true, Some(3), Some(7)).unwrap();
        let mut body = fixture();
        body["request"]["attrs"] = json!("word,lc,lemma,pos");
        body["request"]["kwicleftctx"] = json!("3#");
        body["request"]["kwicrightctx"] = json!("7#");
        let result = decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(result.requested_left_context, "3#");
        assert_eq!(result.echoed_right_context.as_deref(), Some("7#"));
        body["request"]["kwicrightctx"] = json!("8#");
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        body["request"]["kwicrightctx"] = json!(null);
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
    }
    #[test]
    fn sorted_view_preserves_server_order_and_requires_both_chains() {
        let request = BasicRequest::cql(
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
        let bytes = include_bytes!("../tests/fixtures/synthetic_sorted_view.json");
        let page = decode_concordance(&request, bytes).unwrap();
        assert_eq!(page.server_sort, Some("word_after_kwic"));
        assert_eq!(page.hits[0].toknum, Some(84));
        assert_eq!(page.hits[0].before.as_deref(), Some("ܒ 100"));
        assert_eq!(page.hits[0].after.as_deref(), Some("ܐ --"));
        assert_eq!(page.result_coverage(), ResultCoverage::Subset);
        let mut body: Value = serde_json::from_slice(bytes).unwrap();
        body["q"][1] = json!("sword/ 0");
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        body = serde_json::from_slice(bytes).unwrap();
        body["request"]["q"] = Value::Null;
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
    }
    #[test]
    fn context_filter_requires_chain_and_preserves_explicit_zero() {
        let request = BasicRequest::cql(
            &crate::query::QueryInput {
                kind: crate::query::QueryKind::Word,
                text: "ܡܠܟܐ".into(),
            },
            1,
            2,
        )
        .unwrap()
        .with_next_word_filter(Some(NextWordFilter {
            word: "ܦ".into(),
            exclude: false,
        }))
        .unwrap();
        let mut body: Value = serde_json::from_slice(include_bytes!(
            "../tests/fixtures/synthetic_sorted_view.json"
        ))
        .unwrap();
        let chain = request.sort_chain();
        assert_eq!(chain[1], "p1>0 1>0 1 [word=\"ܦ\"]");
        body["q"] = json!(chain);
        body["request"]["q"] = json!(chain);
        let page = decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(page.next_word_filter, request.next_word_filter().cloned());
        assert_eq!(page.requested_operation_chain, Some(chain));
        assert_eq!(page.server_sort, None);
        body.as_object_mut().unwrap().remove("q");
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
        body["Lines"] = json!([]);
        body["concsize"] = json!(0);
        body["fullsize"] = json!(0);
        let empty = decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap();
        assert!(empty.reported_zero());
        assert!(empty.effective_queries.is_none());
        body["request"]["q"] = json!(["wrong"]);
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
    }
    #[test]
    fn combined_filter_sort_requires_complete_chain() {
        let request = BasicRequest::cql(
            &crate::query::QueryInput {
                kind: crate::query::QueryKind::Word,
                text: "ܡܠܟܐ".into(),
            },
            1,
            2,
        )
        .unwrap()
        .with_next_word_filter(Some(NextWordFilter {
            word: "ܦ".into(),
            exclude: true,
        }))
        .unwrap()
        .with_right_word_sort(true)
        .unwrap();
        let mut body: Value = serde_json::from_slice(include_bytes!(
            "../tests/fixtures/synthetic_sorted_view.json"
        ))
        .unwrap();
        let chain = request.sort_chain();
        body["q"] = json!(chain);
        body["request"]["q"] = json!(chain);
        let page = decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(page.server_sort, Some("word_after_kwic"));
        assert_eq!(page.next_word_filter, request.next_word_filter().cloned());
        assert_eq!(page.requested_operation_chain, Some(chain));
        body["q"].as_array_mut().unwrap().remove(1);
        assert_eq!(
            decode_concordance(&request, &serde_json::to_vec(&body).unwrap()).unwrap_err(),
            DecodeError::Contradictory
        );
    }
}
