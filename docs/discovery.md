# SIMTHO discovery evidence — 2026-12-02

Status: public documentation plus maintainer-supplied browser request capture (2026-12-02). A maintainer-supplied concordance response has been inspected; [independent basic replay succeeded](live-validation.md). See [browser request contract](simtho-browser-api.md).

| Item | Reported value | Evidence / confidence |
|---|---|---|
| v1.0 (Feb 2025) | 25,150,584 words | public corpus selector |
| v1.0 technical identifier | simthoV4 | published citation in Häberl et al., Modern Western Aramaic Versions of the Life of Thecla (accessed Aug 5, 2025); live basic replay verified |
| v0.3b technical identifier | simthoV3b | published concordance URL in Barbara Üzel dissertation; not independently verified |
| Historical Bonito path | /bonito/run.cgi/first_form | Decharneux, Creation and Contemplation (2023), historical reference only |
| Positional attributes | word, lc, lemma | Benabdellah's 2026 manual experiments |
| Structural attributes | doc.Author, doc.Period, doc.id, doc.Translation | first three: Benabdellah; Translation: second browser capture |

Sources:
- https://simtho.bethmardutho.org/#open
- https://simtho.bethmardutho.org/#dashboard?corpname=simthoV4
- https://www.academia.edu/170297421/MODERN_WESTERN_ARAMAIC_VERSIONS_OF_THE_LIFE_OF_THECLA
- https://refubium.fu-berlin.de/handle/fub188/47949
- https://api.pageplace.de/preview/DT0400.9783110794083_A47187691/preview-9783110794083_A47187691.pdf
- https://etcbc.nl/bible/finding-attestations-in-syriac-literature-online-an-assessment-as-of-october-2026/
- https://studiasyriaca.org/2024/10/22/simtho-quick-start-guide/
- https://www.sketchengine.eu/apidoc/

## Consequences for tool design

- Exact printed words, reduced forms, and lemma queries are different operations. The reduced attribute removes some marks; do not promise that it ignores every mark. Require explicit unmarked input until normalization is characterized.
- Lemma annotations miss inflected and cliticized tokens. Do not equate lemma concordance with exhaustive lexical recall.
- Punctuation may occupy a token position; adjacent queries can miss passages across punctuation.
- Corpus hits may duplicate the same passage in different editions. Report occurrence counts, not counts of unique literary attestations.
- Preserve edition/page/line locators if returned and label text as OCR-derived where appropriate. Researchers should verify the printed edition before citation.

## Remaining unknowns

The browser capture establishes the current request route, corpus identifier and basic and CQL query envelopes plus the freqml route. The concordance response shape is captured, including request echo, effective CQL and IIIF crop links. Cookie-free basic and document-restricted CQL replay succeeded. Exact HTTP status/media type were not logged; the transport checks passed. Other CQL modes, pagination, access conditions for broader automation, frequency response and full bibliographic metadata remain unverified. No speculative route probing or live search from ordinary CI.
