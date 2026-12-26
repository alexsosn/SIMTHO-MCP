//! Serialize one already retrieved page, without fetching or reordering hits.
use crate::bonito::MAX_RESPONSE_BYTES;
use crate::corpus::CorpusId;
use crate::provenance::source_locators;
use crate::simtho_response::SimthoConcordance;
use serde::Serialize;

const MAX_EXPORT_BYTES: usize = 2 * MAX_RESPONSE_BYTES;

#[derive(Debug, Serialize)]
pub struct PageExport {
    pub format: &'static str,
    pub scope: &'static str,
    pub row_count: usize,
    pub content: String,
}

fn json_cell<T: Serialize>(value: &T) -> Result<String, &'static str> {
    serde_json::to_string(value).map_err(|_| "Cannot serialize export cell.")
}

/// TSV with JSON-valued cells. Tabs and newlines inside strings are escaped
/// by JSON; do not strip quotes or apply visual RTL reordering.
pub fn export_page(corpus: CorpusId, page: &SimthoConcordance) -> Result<PageExport, &'static str> {
    if corpus.name() != page.corpus {
        return Err("Export corpus does not match the page.");
    }
    let locators = source_locators(corpus, &page.hits);
    let mut content = String::from(
        "corpus\tpage\thit_number\trequested_query\teffective_queries\tcoverage\tdocument_id\ttoken_position\thit_length\tleft\tkwic\tright\timage_crops\tbefore\tmatch\tafter\n",
    );
    let requested = json_cell(&page.requested_query)?;
    let effective = json_cell(&page.effective_queries)?;
    let coverage = json_cell(&page.result_coverage())?;
    for (hit, locator) in page.hits.iter().zip(&locators) {
        let cells = [
            json_cell(&corpus)?,
            page.page.to_string(),
            locator.hit_number.to_string(),
            requested.clone(),
            effective.clone(),
            coverage.clone(),
            json_cell(&locator.document_id)?,
            json_cell(&locator.token_position)?,
            json_cell(&locator.hit_length)?,
            json_cell(&hit.left)?,
            json_cell(&hit.kwic)?,
            json_cell(&hit.right)?,
            json_cell(&locator.image_crops)?,
            json_cell(&hit.before)?,
            json_cell(&hit.matched)?,
            json_cell(&hit.after)?,
        ];
        let row = cells.join("\t");
        if content.len() + row.len() + 1 > MAX_EXPORT_BYTES {
            return Err("Serialized page exceeds the local export size limit.");
        }
        content.push_str(&row);
        content.push('\n');
    }
    Ok(PageExport {
        format: "tsv_json_cells",
        scope: "One returned page in provider order, not a corpus-wide export. Split lines and tabs, then JSON-decode each cell. before, match and after are plain text in reading order. Raw Left/Kwic/Right arrays are preserved: in right-to-left text left follows the match and right precedes it. Missing locators remain null. No additional HTTP calls.",
        row_count: locators.len(),
        content,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simtho_request::BasicRequest;
    use crate::simtho_response::decode_concordance;
    use serde_json::{Value, json};

    fn fixture() -> SimthoConcordance {
        let request = BasicRequest::new("ܡܠܟܐ".into(), 1, 2).unwrap();
        decode_concordance(
            &request,
            include_bytes!("../tests/fixtures/synthetic_simtho.json"),
        )
        .unwrap()
    }

    #[test]
    fn export_preserves_order_identity_and_raw_segments() {
        let page = fixture();
        let exported = export_page(CorpusId::V4, &page).unwrap();
        assert_eq!(exported.row_count, 2);
        let rows: Vec<_> = exported.content.lines().collect();
        assert_eq!(rows.len(), 3);
        for (index, row) in rows[1..].iter().enumerate() {
            let cells: Vec<Value> = row
                .split('\t')
                .map(|cell| serde_json::from_str(cell).unwrap())
                .collect();
            assert_eq!(cells.len(), 16);
            assert_eq!(cells[0], json!("simthoV4"));
            assert_eq!(cells[2], json!(index + 1));
            assert_eq!(cells[5], json!("subset"));
            assert_eq!(cells[7], json!(page.hits[index].toknum));
            assert_eq!(cells[9], json!(page.hits[index].left));
            assert_eq!(cells[10], json!(page.hits[index].kwic));
            assert_eq!(cells[11], json!(page.hits[index].right));
            assert_eq!(cells[13], json!(page.hits[index].before));
            assert_eq!(cells[14], json!(page.hits[index].matched));
            assert_eq!(cells[15], json!(page.hits[index].after));
            assert!(cells[13].is_string());
        }
    }

    #[test]
    fn escapes_control_characters_and_preserves_missing_refs() {
        let mut page = fixture();
        page.hits[0].kwic[0].text = "ܐ\tܒ\nܓ\"".into();
        page.hits[0].references = None;
        let output = export_page(CorpusId::V4, &page).unwrap();
        assert_eq!(output.content.lines().count(), 3);
        let row: Vec<Value> = output
            .content
            .lines()
            .nth(1)
            .unwrap()
            .split('\t')
            .map(|cell| serde_json::from_str(cell).unwrap())
            .collect();
        assert_eq!(row[6], Value::Null);
        assert_eq!(row[10][0]["str"], json!("ܐ\tܒ\nܓ\""));
    }

    #[test]
    fn rejects_wrong_corpus_and_bounds_expansion() {
        let mut page = fixture();
        assert!(export_page(CorpusId::V2, &page).is_err());
        page.hits[0].kwic[0].text = "\t".repeat(MAX_EXPORT_BYTES);
        assert!(export_page(CorpusId::V4, &page).is_err());
    }

    #[test]
    fn empty_page_has_header_not_fabricated_rows() {
        let mut page = fixture();
        page.hits.clear();
        let output = export_page(CorpusId::V4, &page).unwrap();
        assert_eq!(output.row_count, 0);
        assert_eq!(output.content.lines().count(), 1);
    }
}
