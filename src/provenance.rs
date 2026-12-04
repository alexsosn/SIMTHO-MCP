//! Citation locators derived solely from returned document references and image URLs.
//! A scan identifier is not a printed page number or a verified bibliography.
use crate::bonito::{Hit, MediaLink};
use crate::corpus::CorpusId;
use reqwest::Url;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ImageCrop {
    pub url: String,
    /// URI path component, as encoded by the provider.
    pub scan_identifier: String,
    /// x, y, width, height in pixels of the source image.
    pub pixel_region: [u32; 4],
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct SourceLocator {
    pub corpus: CorpusId,
    /// One-based index into the returned page's hits array.
    pub hit_number: usize,
    /// Only the single requested doc.id, if present and not contradicted.
    pub document_id: Option<String>,
    pub token_position: Option<u64>,
    pub hit_length: Option<u64>,
    pub image_crops: Vec<ImageCrop>,
    /// Always unknown at this layer. No filename-to-page inference.
    pub printed_page: Option<String>,
    pub bibliography_verified: bool,
}

fn document_id(hit: &Hit) -> Option<String> {
    let refs = hit.references.as_ref()?.as_array()?;
    let [reference] = refs.as_slice() else {
        return None;
    };
    let id = reference.as_str()?;
    if id.trim().is_empty() {
        return None;
    }
    if let Some(table) = &hit.table_references
        && Some(table) != hit.references.as_ref()
    {
        return None;
    }
    Some(id.to_owned())
}

/// Recognize only the observed SIMTHO IIIF v3 pixel-crop URL shape.
/// Preserve other links in the original Hit; never fetch them here.
fn image_crop(link: &MediaLink) -> Option<ImageCrop> {
    if link.mediatype != "image" {
        return None;
    }
    let url = Url::parse(&link.url).ok()?;
    if url.scheme() != "https"
        || url.host_str() != Some("simtho.bethmardutho.org")
        || url.port_or_known_default() != Some(443)
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    let path: Vec<_> = url.path_segments()?.collect();
    let ["iiif", "3", identifier, region, "max", "0", "default.jpg"] = path.as_slice() else {
        return None;
    };
    if identifier.is_empty() {
        return None;
    }
    let values: Vec<u32> = region
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let pixel_region: [u32; 4] = values.try_into().ok()?;
    if pixel_region[2] == 0 || pixel_region[3] == 0 {
        return None;
    }
    Some(ImageCrop {
        url: link.url.clone(),
        scan_identifier: (*identifier).to_owned(),
        pixel_region,
    })
}

pub fn source_locators(corpus: CorpusId, hits: &[Hit]) -> Vec<SourceLocator> {
    hits.iter()
        .enumerate()
        .map(|(index, hit)| SourceLocator {
            corpus,
            hit_number: index + 1,
            document_id: document_id(hit),
            token_position: hit.toknum,
            hit_length: hit.hitlen,
            image_crops: hit.links.iter().flatten().filter_map(image_crop).collect(),
            printed_page: None,
            bibliography_verified: false,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SYNTHETIC_URL: &str =
        "https://simtho.bethmardutho.org/iiif/3/SYNTHETIC_01-0199.png/1,2,3,4/max/0/default.jpg";

    fn hit() -> Hit {
        serde_json::from_value(json!({
            "Left": [], "Kwic": [{"str": "ܐ"}], "Right": [],
            "Refs": ["SYNTHETIC"], "Tbl_refs": ["SYNTHETIC"],
            "toknum": 42, "hitlen": 1,
            "Links": [{"url": SYNTHETIC_URL, "mediatype": "image"}]
        }))
        .unwrap()
    }

    #[test]
    fn exact_scan_locator_is_not_a_printed_page() {
        let locators = source_locators(CorpusId::V4, &[hit()]);
        let locator = &locators[0];
        assert_eq!(locator.hit_number, 1);
        assert_eq!(locator.document_id.as_deref(), Some("SYNTHETIC"));
        assert_eq!(locator.token_position, Some(42));
        assert_eq!(locator.hit_length, Some(1));
        assert_eq!(locator.image_crops[0].url, SYNTHETIC_URL);
        assert_eq!(
            locator.image_crops[0].scan_identifier,
            "SYNTHETIC_01-0199.png"
        );
        assert_eq!(locator.image_crops[0].pixel_region, [1, 2, 3, 4]);
        assert_eq!(locator.printed_page, None);
        assert!(!locator.bibliography_verified);
    }

    #[test]
    fn missing_ambiguous_or_conflicting_references_remain_unknown() {
        let mut sample = hit();
        sample.table_references = Some(json!(["DIFFERENT"]));
        assert_eq!(
            source_locators(CorpusId::V4, &[sample])[0].document_id,
            None
        );
        for refs in [None, Some(json!([""])), Some(json!(["A", "B"]))] {
            let mut sample = hit();
            sample.references = refs;
            sample.table_references = None;
            assert_eq!(
                source_locators(CorpusId::V4, &[sample])[0].document_id,
                None
            );
        }
    }

    #[test]
    fn unrecognized_links_are_not_projected_as_provider_crops() {
        for url in [
            "https://example.invalid/iiif/3/test.png/1,2,3,4/max/0/default.jpg",
            "https://simtho.bethmardutho.org.example.invalid/iiif/3/test.png/1,2,3,4/max/0/default.jpg",
            "https://simtho.bethmardutho.org/iiif/3/test.png/full/max/0/default.jpg",
            "https://simtho.bethmardutho.org/iiif/3/test.png/1,2,0,4/max/0/default.jpg",
            "https://simtho.bethmardutho.org/iiif/3/test.png/1,2,3,4/max/0/default.jpg?x=1",
            "https://user@simtho.bethmardutho.org/iiif/3/test.png/1,2,3,4/max/0/default.jpg",
        ] {
            let mut sample = hit();
            sample.links = Some(vec![MediaLink {
                url: url.into(),
                mediatype: "image".into(),
            }]);
            assert!(
                source_locators(CorpusId::V4, &[sample])[0]
                    .image_crops
                    .is_empty()
            );
        }
    }

    #[test]
    fn preserves_page_order_and_missing_evidence() {
        let mut second = hit();
        second.toknum = None;
        second.references = None;
        second.links = None;
        let locators = source_locators(CorpusId::V4, &[hit(), second]);
        assert_eq!(locators[1].hit_number, 2);
        assert_eq!(locators[1].document_id, None);
        assert_eq!(locators[1].token_position, None);
        assert!(locators[1].image_crops.is_empty());
    }
}
