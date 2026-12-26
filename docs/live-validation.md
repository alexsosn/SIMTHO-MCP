# Live validation

## Basic concordance, 2026-12-03 (EET)

[One-shot diagnostic run 46981178083](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/46981178083), isolated branch probe/simtho-one-hit-20261203, commit 2da9b41984b874f204e63f234a7906c1cff64a4c, built from transport head c5e401d86ed08e12cfe0fcf341feddf2a9a8c584.

- Actual MCP stdio request: basic query ܕܪܕ, page 1, page_size 1.
- Result: success, 0.512 seconds, simthoV4, API open-5.63.9, Manatee 2.36.7-open-2.223.6.
- Reported 38 corpus occurrences, finished; one returned hit with a reference, no image link in that hit. Count agrees with maintainer's earlier browser response.
- HTTP response passed the client's success-status, JSON media-type, size, echo and decoder checks. Exact status code and media type were not logged.
- No cookies, authentication, browser, automatic retry or image fetch. No text output persisted.

This establishes basic-search compatibility for this query only. See below for the separate CQL check. Later pages, genuine zero results, precise bibliography and frequency results remain to be verified. No statistical claims or unrestricted automation permission follow from this run. See #2 for access review.

[Locked CI 46980884207](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/46980884207) passed on the transport head. [RustSec 46980884199](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/46980884199) scanned 173 dependencies with no denied warnings after the pin-project-lite 0.2.19 update.

## Document-restricted CQL, 2026-12-03 (EET)

[One-shot diagnostic run 46987510252](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/46987510252), isolated commit cdcaa8790ed30c53598b1f806a5ee693e64aae33 from transport head f00460d.

- Actual MCP stdio CQL: `[word="ܕܪܕ"] within <doc id="Nars:Hom"/>`, page 1, page_size 1.
- Success: 1.166 seconds, same API/Manatee versions, 5 reported occurrences, finished; one returned hit with a reference and an image link.
- The response passed transport and echo validation. The diagnostic did not fetch the scan or inspect its printed page number.
- [Locked CI 46987454547](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/46987454547) passed all 32 tests on f00460d.

## Further checks

Run only independently useful, narrowly scoped diagnostics following the access review, never in ordinary CI or a schedule. Full bibliographic metadata and frequency response decoding await separate evidence. Citation locators can be projected from existing doc.id and IIIF URLs without a network call.

## Fullref metadata, 2026-12-03 (EET)

[Isolated direct HTTP diagnostic 47006526925](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47006526925) returned HTTP 200, application/json, 5306 bytes for the known position 4571901. Echo corpus simthoV4 and position agreed; doc.id Nars:Hom confirmed. Refs fields all strings. Field labels/types and two known identifiers logged, no passages or other values. This establishes route and schema, not live verification of the new Rust MCP metadata handler or population/accuracy of individual bibliographic fields.

## Metadata MCP and frequency HTTP, 2026-12-03

[Isolated diagnostic 47074826989](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47074826989) built b3f271e via diagnostic commit 17a8be0. `simtho_hit_metadata` for Nars:Hom token 4571901 succeeded in 0.354 s with 54 fields; provider metadata is not independently verified. Reported descriptors: doc.POSTagging=`None`, doc.DocTagging=`-`, doc.InputMethod=`OCR-Kraken`. These apply to that returned record only; they do not prove how lemmatization or contextual disambiguation works across SIMTHO. The direct freqml POST for `[word="ܕܪܕ"] within <doc id="Nars:Hom"/>` grouped by doc.id and word, first page limit 5, returned HTTP 200 JSON (2194 bytes), one table row, frequency 5, totalfrq 5, concsize/fullsize 5, lastpage 1, wllimit 0. This agrees with the earlier CQL count. No passage output; no retries. The subsequent MCP check below confirms the implemented handler. [CI 47074597841](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47074597841) passed all 43 tests on b3f271e.

## Frequency MCP, 2026-12-03

[Isolated validation 47078975849](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47078975849), based on dc3e090, passed all 49 tests, locked build, Clippy, rustfmt and stdio smoke before a single live request. Same selective document-restricted CQL as the earlier diagnostic; grouped by doc.id and word. Returned success in 0.395 s, total rows=1, total frequency=5, concordance size=5, returned rows=1, row sum=5, row_coverage=all_reported_rows_returned. One query/attribute pair only; other modes, relative metric semantics and zero behavior remain unverified. No new corpus passages persisted.

## Extended context HTTP, 2026-12-03

[Isolated diagnostic 47079843422](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47079843422) returned HTTP 200 application/json (2020 bytes), matching all six echoed request fields for position 4571901, hitlen 1, 25 tokens each side, structs=s,g. Three text segments, classes empty/coll/empty, lengths 145/3/144 characters; highlighted surface matched the known query. Response has maxcontext (integer), righttoleft, wrapdetail, leftlink/rightlink, versions, position and request. No doc.id in response. No text persisted. New Rust decoder uses this observed schema and never follows expansion links or claims document boundaries. Direct route verified; new MCP handler pending CI/live test.

## Context MCP, 2026-12-03

[Isolated validation 47080365010](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47080365010), based on 68159cd, passed all 57 tests, formatting, Clippy, locked build and stdio smoke. One live context call returned the expected highlight, three segments, 292 characters, 0.329 s, document_boundary_verified=false. [CI 47080280872](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47080280872) and [RustSec 47080280686](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47080280686) passed.

## Lexical attributes and lemma distribution, 2026-12-03

[Isolated direct HTTP diagnostic 47081460572](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47081460572), two bounded requests for the reduced form ܥܒܕ in Nars:Hom, returned HTTP 200 on both. Concordance with attrs=word,lc,lemma yielded five hits of 115; first two KWIC segments have raw attr=/ܥܒܕ/ܥܒܕ. Other labels were redacted by the diagnostic filter. Grouping by lc,lemma reported six rows, totalfrq=115; first five frequencies 58,44,7,4,1, lastpage=0, wllimit=0. One row not returned. Some grouping labels redacted; no inference about their identity or correctness. See docs/lemma-semantics.md. New optional lexical display in MCP not yet independently replayed.

## Lexical display MCP, 2026-12-03

[Isolated validation 47083667224](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47083667224) built 4ad9da6 and passed stdio smoke before one lexical-display CQL call for reduced ܥܒܕ in Nars:Hom. The response reported 115 occurrences, five returned hits, all five with raw KWIC attr strings; requested/echoed attributes word,lc,lemma, 0.532 s. No passages or annotation strings logged. [CI 47081970168](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47081970168) passed 59 tests and [RustSec 47081970248](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47081970248) passed. This establishes preservation of provider-rendered annotations, not morphological accuracy or contextual disambiguation.

## Pagination and empty response, 2026-12-03

[Bounded diagnostic 47099014634](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47099014634), based on fa72215, ran three sequential calls, each >10 seconds apart. The known document-restricted word query reported 5 finished matches on both pages, one hit per page, positions 4571901 (page 1, 0.638 s) and 4615128 (page 2, 0.517 s), both subset, no zero claim. The logically impossible same-token conjunction `[word="ܕܪܕ" & word="ܡܠܟܐ"] within <doc id="Nars:Hom"/>` returned 0/0 counts, finished, no hits, 1.101 s; size-limit and effective-query fields were absent/null. The existing client returned reported_zero=false and coverage unknown; diagnostic stopped as designed before lemma/phrase checks. This is observed empty-response metadata, not a test of absence of a natural lexeme. Decoder now accepts explicit reported zero despite omitted size limit while keeping coverage unknown. Synthetic regression mirrors the observed missing fields. No live retry performed yet.

## Corrected zero and lexical search, 2026-12-03

[Diagnostic 47099624712](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47099624712) passed all three paced calls. Impossible same-token conjunction: 0/0, finished, omitted limit, `reported_zero=true`, coverage unknown (0.751 s). Literal lemma ܐܣܛܠܐ: 848 reported hits (0.511 s), matching Benabdellah's published count; one hit returned. Reduced phrase ܡܠܬܐ ܕܐܠܗܐ: 729 reported hits (1.003 s), one hit returned with length two. Neither positive search proves corpus-wide recall. CI 47099573832 passed 63 tests; audit 47099573820 passed on 012e514.

## Wordlist HTTP, 2026-12-03

[Diagnostic 47176345213](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47176345213) returned HTTP 200 application/json (785 bytes) for exact reduced spelling ܕܪܕ, limit five rows, page one. One row, frq 34, relfreq 1.27111, total=1, totalfrq=34, lastpage=1, wllimit=0; matching request echo, wlattr_label=lc. reldocf requested but missing from row. This is a reduced-form count, not the earlier basic search's 38 lc-or-lemma matches. Independent exact CQL comparison and live MCP wordlist replay pending.

[Wordlist MCP comparison 47177253383](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47177253383), based on 9b2e87b, passed formatting, lint, 69 tests, build and smoke. Exact lc wordlist returned one row, 34 tokens, relfreq 1.27111, all_reported_rows_returned in 0.539 s. After 10.2 seconds, equivalent [lc="ܕܪܕ"] CQL returned finished counts 34/34. Both agree. Native candidate matrix 47177090094 passed on all three platforms. Other wordlist modes remain unverified.

## Public corpus discovery HTTP, 2026-12-03

[Diagnostic 47178254627](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47178254627): GET corpora?format=json returned HTTP 200 JSON (2736 bytes), exactly three public readable compiled corpora. V4 26,748,277 tokens/25,150,584 words/1,677 documents; V3b 17,843,070/16,811,554/1,211; V2 16,060,142/13,080,848/601. All report empty aligned arrays. After 10.2 seconds, GET corp_info?corpname=simthoV4&format=json returned 200 JSON (6991 bytes), matching identity and sizes, 4 positional attributes word/lc/lemma/pos (id_range 14 for pos), 26 structures including doc with 27 attributes, UTF-8 RTL, shortref doc.id, compiled 09/24/2025 14:17:12, no listed subcorpora or alignments. Presence of pos does not resolve annotation coverage or semantics. Both MCP discovery tools are implemented but await CI and live replay. Older retrieval remains unimplemented; do not reuse token positions across corpora.

[Discovery MCP 47179123367](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47179123367) passed 76 tests and four paced calls. All list/info sizes agree. V2 and V3b expose only word; V4 exposes word/lc/lemma/pos. V2/V3b/V4 respectively 17/25/26 structures and 26/27/27 doc attributes. No alignments or subcorpora listed. Identity propagation implemented separately, legacy retrieval not yet live verified.

[Legacy retrieval MCP 47182688965](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47182688965) passed all four paced exact word/metadata calls; V3b 20 hits, 53 metadata fields, V2 12 hits, 46 fields. Both corpus identities and locator positions matched. CI 47180770624 passed 78 tests. Other legacy modes remain candidates.

## Structural metadata values HTTP, 2026-12-03

[Diagnostic 47183430937](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47183430937) returned HTTP 200 JSON (797 bytes) for exact doc.id Nars:Hom, one row frq=2, relfreq=0.07477, total=1, totalfrq=2, lastpage=1, wllimit=0, matching echo. The value frequency is not independently established as a count of documents or tokens. The subsequent struct_wordlist request returned HTTP 200 JSON (861 bytes) with an application-level error; error contents were not logged, so the exact cause is unknown. This does not establish that the route is unavailable. A separate bounded metadata-values tool reuses the strict wordlist decoder and common transport. No joint catalogue is inferred.

[Metadata values MCP 47185311538](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47185311538) passed 80 tests and two paced live calls: exact doc.id Nars:Hom, frq 2, 0.371 s; doc.Author prefix Nars.*, Narsai frq 11, 0.279 s. Both all_reported_rows_returned. CI 47185188275 and native candidates 47185188298 passed. Count units remain unverified. No associations between distinct attributes inferred.

[Selective document anchor HTTP 47188010038](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47188010038): POST concordance `<doc id="Nars:Hom"/>` with refs =doc.id,=doc.Author,=doc.WorkingTitle and page size 2 returned HTTP 200 JSON 13,231 bytes, finished 2/2, limit 0, two distinct positions 4539435 and 17223129, both Nars:Hom/Narsai/Homilies and identical Tbl_refs. Reported hitlen=100 for both, not interpreted as actual document length. This agrees with structural wordlist frq=2 for this ID but does not establish all frequency units. New catalogue projection omits all passages and retains both records; exact ID verified HTTP only, MCP and other filters pending. struct_wordlist not necessary for this narrow catalogue route.

[Catalogue MCP 47188764031](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47188764031) passed 84 tests and three paced live calls: exact Nars:Hom two associated structural records, all reported hits, 0.545 s; matching fullref 54 fields, 0.167 s; author prefix Nars.*, 11 reported records, two returned, subset, 1.020 s. Counts agree with structural wordlist for these examples, without establishing the count unit for every field. No corpus passages logged. CI 47188646426 passed. Exact ID via catalogue then explicit fullref covers document lookup while preserving repeated IDs. Other filters, legacy catalogue modes and arbitrary structural counts remain unverified.

[Collx HTTP 47189485660](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47189485660) returned 200 JSON 2855 bytes: CQL [word="ܕܪܕ"] within <doc id="Nars:Hom"/>, word, -2/+2, min frequencies 1, max 5, repeated cbgrfns=t,m, sort f. Five rows, each freq=2, Head columns Cooccurrence count (f), Candidate count (F), T-score (t), MI (m); row coll_freq key and Stats [{n:measure,s:decimal string}]. Echo matched all parameters, concsize=5,lastpage=0,wllimit=0, no total candidates. No proof of complete rows or formulas. Decoder preserves both counts, matches named metrics, rejects malformed/nonfinite scores and conflicting echo; no provider filters/links executed. Other modes and MCP replay pending.

[Collocation MCP 47210890981](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47210890981) passed two paced calls (058cb06), same five-hit CQL and +/-2 window, limit 5: word/cooccurrence sort 0.470 s; lemma/MI sort 0.442 s. Five rows each, distinct candidate and cooccurrence counts, named T-score and MI. Coverage unknown. Subsequent independent keyword diagnostic in the same workflow returned application error Invalid FSA source ATTR:lc (V4/V3b, word, icase=1); overall run failure does not invalidate the successful collocation step. No retry on refusal. CI 47190050876 passed 89 tests. Linux and Windows native builds passed; macOS ARM64 canceled, not verified for this commit. Keyword case-sensitive comparison needs a separate corrected diagnostic.

[Keyword case-sensitive HTTP 47211334263](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47211334263) returned HTTP 200 JSON 1105 bytes after changing only icase from 1 to 0. V4 focus/V3b reference, word, exact ܕܪܕ, simple_n=1, max_keywords=5: one row frq1=31, frq2=20, rel_frq1=1.15895, rel_frq2=1.12088, score=1.018. Sizes 26,748,277 and 17,843,070, match prior corpus discovery. Relative frequencies agree with raw counts per million tokens to rounding, score agrees with (1.15895+1)/(1.12088+1). The global total 1,426,885 and totalfrq1/2 26,748,277/17,168,045 do not establish exact-pattern row coverage. Keep these raw as reported, not denominator substitutions. Word-only, icase=0, N=1 adapter implemented; numerical flags expose inconsistencies without replacing provider results. MCP replay and other version pairs/patterns pending. Formula source https://www.sketchengine.eu/documentation/simple-maths/ .

[Keyword MCP 47212054711](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47212054711) passed 95 tests and three paced calls: exact V4/V3b keyword comparison 31/20, numerical consistency flags true, 1.966 s; independent V4 wordlist 31 (0.355 s), V3b wordlist 20 (0.316 s). Coverage unknown. CI 47211954220 and native candidates 47211954164 passed. No independence or diachronic language-change inference. Other pairs and patterns remain candidates.

[Extended frequency/display HTTP 47214758296](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47214758296) passed three paced selective calls: Nars:Hom five-hit exact word CQL, single doc.Genre grouping returned one row frq=5, 1864 bytes; triple doc.Genre/doc.Meter/word grouping returned one row frq=5, 2222 bytes; both finished-size fields 5/5, lastpage=1, wllimit=0, matching echo. Concordance with word,lc,lemma,pos and 3#/7# widths returned one hit with nonempty raw attr and exact echoed settings, 2522 bytes. This does not establish POS semantics or # unit equivalence to tokens. MCP integration pending; typed filters and nonzero frequency context remain separate work.

[Extended frequency/display MCP 47215840734](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47215840734) passed 98 tests and three paced live calls: single genre frequency sum 5 (0.599 s), genre/meter/word sum 5 (0.744 s), POS/raw lexical display with 3#/7# (0.528 s). CI 47215790551 and native matrix 47215790365 passed. Neighboring frequency context, typed metadata filters and alternate sorting remain unverified. Local query links and optional bounded TSV projection require no extra provider calls; browser replay not yet verified.

[Server sort HTTP 47227647605](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47227647605): GET view with q=[q[word="ܕܪܕ"] within <doc id="Nars:Hom"/>, sword/ 1>0], word, -1/+1 signed context, refs =doc.id, page 1 limit 5 returned 200 JSON 4025 bytes; exact effective chain, finished 5/5, positions 4754642,4615128,17298936,4571901,17255619. Generic position syntax and signed context documented at https://www.sketchengine.eu/documentation/methods-documentation/ ; # notation documented as characters, not yet independently verified in this deployment. Sorted adapter and typed filters implemented; MCP replay and equivalence pending. Export CI 47227520165 passed 102 tests, native matrix 47227520171 passed.

[Typed filters and sort MCP 47228846242](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47228846242) passed 105 tests, three paced calls: baseline 5 hits 0.535 s; ID+author exact constraints same positions/order with TSV 5 rows 1.081 s; right-word sort same positions, changed order and exact chain 0.470 s. CI 47228770487 and Linux/Windows/ARM64 native 47228770514 passed. This verifies one combination, not arbitrary fields or all sorting options. Query links do not reproduce operation chains.

Context filter diagnostics 47231554015 / 47231660346 / 47231855661 established single q echo scalar vs repeated q array, trimmed visual Left context, and finished zero omitting effective q. A filter at -1 on the visually left token returned zero; do not identify visual left with preceding logical position in RTL. [RTL diagnostic 47232020849](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47232020849) verified p1>0 1>0 1 [word="ܦ"] returned positions 4571901,17255619 (2/2); n1>0 counterpart returned 4615128,4754642,17298936 (3/3); disjoint exact partition of five baseline positions. This proves one positive and negative next-token case, not all context windows. Added typed one-token filter and explicit zero handling with strict request-chain echo. CI 47231791806 passed 105 tests after switching capability evidence array to slice (Serde fixed-size array limit). New filter MCP replay pending.

[Next-token filter MCP 47232646781](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47232646781) passed 107 tests and three paced calls: positive 2 positions 0.530 s, negative 3 complementary positions 0.525 s, explicit zero 0.585 s (effective q absent, exact request chain retained). TSV counts match. CI 47232600145 and native Linux/Windows/ARM64 matrix 47232600103 passed. Prior lint failure corrected in 9c1227a. No claim for previous token or combined sort/filter yet.

[Previous token and combined sort HTTP 47233850120](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47233850120): p-1 -1 -1 [word="ܐܝܢܐ"] returned 4754642, negative counterpart returned remaining four baseline positions. n1>0 1>0 1 [word="ܦ"] then sword/ 1>0 returned 4754642,4615128,17298936, matching the independently verified filtered set and global sorted order. Exact three-operation echo and effective chain. Four paced calls. Added previous_word_filter and optional next-filter + sort, preserving prior input shape, restricting previous to standalone filter. Other context windows and combined positive sort candidate. MCP replay pending.

[Neighbor and sort MCP 47234369933](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47234369933) passed 108 tests and all three paced calls: previous positive 1 (0.522 s), previous negative 4 (0.402 s), next-negative plus sort 3 (0.393 s), exact positions and chains, TSV row counts. CI 47234301711 passed; four native builds 47234301910 succeeded incl. Intel macOS artifact 15788811957. Tested macOS 15, unsigned. No arbitrary-window or multi-filter claim.

[Neighboring frequency HTTP 47236783753](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47236783753) succeeded for 3 paced freqml calls on the five-hit Nars:Hom CQL: word 1>0 freq sort, -1<0 freq sort, 1>0 freq_sort=0. Each had three rows, totalfrq=5, sum=5; independently verified ܦ next count 2 and ܐܝܢܐ previous count 1. Frequency order [2,2,1], value sort [1,2,2]; fcrit confirms positions. Extended options restricted to V4 single word grouping; default NaN0 unchanged. MCP replay pending.

[Neighboring frequency MCP 47328411711](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47328411711) passed 110 tests and three paced calls: next-word frequency order [2,2,1] (0.481 s), previous-word frequency order [2,2,1] (0.437 s), next-word first-value order [1,2,2] (0.447 s). All three tables have five reported occurrences, three distinct rows, all reported rows returned; known form frequencies match independent filter results. Sorting preserves the next-word count mapping. CI 47328177102 passed after rustfmt correction 4bf8fee. Four native packages from the preceding source-equivalent pre-format commit 72da573 passed in 47237320645. RustSec 47113268781 passed for identical Cargo.lock Git blob f6ca01b1aaf3512b2fc66285903914d83d3cf12d (173 dependencies, advisory database fetched 2026-12-03); a fresh integrated release audit remains required.

## Release end-to-end MCP pass, 2026-12-07

One local `--live` process on macOS 15 Intel, using the verified CI archive of `8ac346b` (run 47896212332, SHA-256 checked). The release branch changes packaging only, not `src/`. Twelve serialized live calls, at least 11 s apart, one per live tool, plus three offline tools. No refusal, retry or overload signal. No corpus text kept.

| Tool | Request | Result |
|---|---|---|
| simtho_status, simtho_corpus_info, simtho_preview_query | offline | pass |
| simtho_list_corpora | — | 3 corpora, API open-5.63.9, Manatee 2.36.7-open-2.223.6, 0.66 s |
| simtho_live_corpus_info | simthoV4 | version 1.0, 4 positional attributes, 26 structures, RTL, 0.60 s |
| simtho_search | word ܕܪܕ, page_size 2, TSV | 2 hits with source locators, subset, 1.65 s |
| simtho_search_cql | `[word="ܕܪܕ"] within <doc id="Nars:Hom"/>`, lexical display | 1 hit, 1.49 s |
| simtho_hit_metadata | first locator of the search above | 54 fields, bibliography_verified false, 0.61 s |
| simtho_get_context | same locator, 10/10 tokens | 3 segments, document boundary not verified, 1.62 s |
| simtho_frequency | `[word="ܕܪܕ"]` by document_id, limit 5 | 17 rows, total 31, 5 returned, 0.89 s |
| simtho_wordlist | word ܕܪܕ.*, limit 5 | 263 rows, 5 returned, 2.17 s |
| simtho_metadata_values | document_id Nars:Hom | 1 row, frequency 2, all returned, 1.20 s |
| simtho_list_documents | document_id Nars:Hom | 2 records, finished, 2.14 s |
| simtho_collocations | `[word="ܕܪܕ"]`, word, ±2, limit 5 | concordance size 31, 5 rows, coverage unknown, 1.02 s |
| simtho_keywords | V4 vs simthoV3b, ܕܪܕ | 1 row, 2.49 s |
| simtho_search | nonexistent word | reported_zero true, 0 hits, 1.43 s |

The exact-word count 31 matches the 2026-12-03 keyword diagnostic. The earlier basic-search figure of 38 is a different query mode, not a regression.

## Remaining option combinations, 2026-12-25 (#54)

One local process at a time, at least 11 s apart, no refusal and no overload signal. Counts and structure only; no corpus text kept.

| Mode | Request | Result |
|---|---|---|
| Expert CQL, sequence | lemma ܐܣܛܠܐ followed by `[word="ܕ.*"]` | 4 |
| Expert CQL, pattern within a genre | `[lc="ܐܣܛܠ.*"]` in Poetry | 183 |
| simthoV3b | phrase 415; wordlist, frequency by document and context | pass |
| simthoV2 | phrase and wordlist | pass |
| Wordlist | leading wildcard on word; lemma pattern, page 2 | pass |
| Metadata values | genre prefix, exact genre with a slash (152), editor prefix, period `12th c.` (144) | pass after the fixes below |
| Catalogue | genre Prose (1,240), title prefix, period `12th c.` (144) | pass |
| Collocations | reduced_word, T-score, window 0/3 | pass |
| Keywords | V4 against V2 with a wildcard | pass, scores recomputed |
| Frequency | period; author, page 2; lemma with document; reduced_word | pass |
| Typed filters | period 281, equal to the frequency table; period and genre 23 | pass |
| Views | excluded previous word; context 20 left and 1 right | pass |
| Context | first token of a document, 5 tokens to the left | text from the preceding document is returned |

What this settles:

- **Metadata counts are documents.** The value count and the catalogue agree for `12th c.` (144).
- **Context crosses document boundaries.**
- **Relative frequencies** are explained in [frequency tables](frequency.md#what-the-relative-figures-mean).

Two errors were found and fixed for 0.3.0:

- A sentence boundary near a hit arrives as a segment with `strc` and no `str`. The decoder refused the whole page, for example for ܡܘܣܝܩܪܘܬܐ (14 occurrences).
- Metadata values with a point, comma, slash or parenthesis were refused, and values beginning with a digit gave a false zero, because SIMTHO counts them as nonwords.

Not verified on this date: replay of `query_url` in a browser and three filters at once. Both were checked the next day, below.

## Last combinations and version 0.5.0, 2026-12-26 (#54, #63)

One local process, at least 10.6 s between starts, no refusal. A development build of 0.5.0.

| Request | Result |
|---|---|
| CQL `[lemma="ܡܠܟܐ"]` with `metadata_filters` period `4th c.` | 2,007; SIMTHO echoes `within <doc Period="4th c\."/>` |
| The next call 0.2 s later | `local_throttle` with `retry_after_seconds` 8, nothing sent |
| CQL lemma ܫܡܝܐ, `[]{0,2}`, lemma ܐܪܥܐ, same period, 20 examples | 316; no two examples on the page begin at the same word; 16,483 characters |
| Frequency of lemma ܐܣܛܠܐ by author, period and genre | Ephrem the Syrian, 4th c., Poetry: 30 |
| Lemma ܐܣܛܠܐ with these three as filters | 30 |
| The `query_url` of that search, opened in a browser | the same query, 30 |
| simthoV2: word ܕܪܕ, its context, its frequency | 12; context returned; 12 |

On saved 0.4.0 answers with 20 examples, `Left`, `Kwic` and `Right` took 9,000 to 12,000 of 24,600 to 26,900 characters. 0.5.0 leaves them out by default.

`overlapping_hits` has been tested only on synthetic data.

Two combinations in #54 do not exist in SIMTHO-MCP: a neighbour filter takes one exact word, without wildcards, and `simtho_keywords` compares words, not lemmas.

### SEDRA root and definitions (#50)

One request each on 2026-12-26, answered with 200. On 2026-12-08 SEDRA had refused with 429.

- `GET /api/root/5.json`: an array with one object, which has `id`, `syriac` and `lexemes`, a list of links to lexeme records. The identifier is `id` in the object itself, not nested as in lexemes. The answer to an unknown ID is not known.
- `GET /api/definitions.json`: 2,704 bytes that describe the types and permitted values of SEDRA's fields, for example `state`: absolute, emphatic, construct. It has no words or meanings. A comma before the last brace makes it invalid JSON. There is no tool for it, because records already contain these values as words.
