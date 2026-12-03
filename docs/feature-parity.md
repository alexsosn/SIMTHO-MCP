# SIMTHO feature coverage

Status at 2026-12-04, feature/context-filters. This describes the development stack, not the current main branch or a published release. A verified example does not validate every option. Evidence is dated, not a live health check.

| Web capability | Route | MCP | Evidence / limitation | Issue |
|---|---|---|---|---|
| Basic search | concordance | simtho_search | [V4 live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/46981178083); legacy basic search disabled by client | #5, #23 |
| Exact word and expert CQL | concordance | simtho_search, simtho_search_cql | [V4 live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/46987510252); [V2/V3b exact word live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47182688965); other CQL candidate | #5, #23 |
| Lemma / reduced phrase | concordance | simtho_search | [V4 live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47099624712); attributes not present in legacy schemas | #6, #16, #23 |
| Paging / explicit zero | concordance | simtho_search, simtho_search_cql | [Pages](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47099014634), [zero](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47099624712); zero is not proof of global absence | #20 |
| Lexical display | concordance | include_lexical_attributes | [V4 live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47083667224); raw annotations only; [POS + asymmetric context HTTP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47214758296), [MCP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47215840734) | #16, #27 |
| Citation metadata | fullref | simtho_hit_metadata | [V4 live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47074826989); [V2/V3b live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47182688965); bibliography not independently verified | #13 |
| Image crops | concordance | source_locators | V4 observed IIIF URLs; no scan fetching or page inference | #12 |
| Wider context | widectx | simtho_get_context | [V4 live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47080365010); document boundaries unverified | #15 |
| Frequency distribution | freqml | simtho_frequency | [V4 live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47078975849); [one and three grouping levels incl. genre/meter HTTP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47214758296); [MCP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47215840734); neighboring context/sort pending | #14, #27 |
| Vocabulary list | wordlist | simtho_wordlist | [V4 exact lc live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47177253383), count agrees with CQL; other modes candidate | #22 |
| Corpus list | corpora | simtho_list_corpora | [Live](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47179123367), three known IDs | #23 |
| Corpus schema | corp_info | simtho_live_corpus_info | Same live run, all three schemas; V2/V3b word only, V4 word/lc/lemma/pos | #23 |
| Metadata values | wordlist on doc.* | simtho_metadata_values | [Exact doc.id HTTP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47183430937); [Exact ID and author prefix MCP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47185311538); count unit unknown; other modes pending | #24 |
| Document catalogue | selective structural concordance | simtho_list_documents | [Exact ID joint references HTTP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47188010038); [Exact ID, author prefix and fullref MCP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47188764031); other filters pending; repeated IDs retained | #24 |
| Collocations | collx | simtho_collocations | [Word, +/-2, frequency sort HTTP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47189485660); [Word/cooccurrence and lemma/MI MCP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47210890981); other options pending | #25 |
| Keywords | extract_keywords | simtho_keywords | [Exact case-sensitive word V4/V3b HTTP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47211334263); [MCP/wordlist equivalence verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47212054711); other pairs/patterns pending; overlapping versions | #26 |
| Typed metadata filters / richer views | concordance/freqml | simtho_search metadata_filters | [ID + author MCP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47228846242); other combinations candidate | #27 |
| Search links / bounded TSV | local projection | simtho_search, simtho_search_cql | Locally generated query URL; browser replay unverified. Optional one-page export, no further HTTP. CI passed | #28 |
| Server-side sorting / context filters | view | sort_right_word | [HTTP verified right-word sort](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47227647605); [MCP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47228846242); [positive/negative next-token HTTP verified](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47232020849), next_word_filter MCP pending | #28 |
| Parallel concordance | deployment-dependent | not established | All three live corpus entries and schemas report no alignments | #29 |
| Read-only subcorpus selection | deployment-dependent | not established | All three live schemas report no subcorpora | #29 |
| Word Sketch, Sketch Difference, thesaurus, n-grams, trends | standard commercial functionality | out of scope unless deployment proves otherwise | Standard NoSketch feature comparison excludes these; a menu label is insufficient | #29 |
| Accounts, server-side corpus creation, unrestricted export | administrative or bulk operations | out of scope | Public read-only bounded research client | #29 |

References: [SIMTHO guide](https://studiasyriaca.org/2024/10/22/simtho-quick-start-guide/), [Sketch Engine OpenAPI](https://www.sketchengine.eu/apidoc/openapi.yaml), [NoSketch feature comparison](https://www.sketchengine.eu/nosketch-engine/), [browser capture](simtho-browser-api.md), [live evidence](live-validation.md). Generic documentation is candidate evidence, not proof of SIMTHO support. The confirmed live discovery exposes a POS attribute but does not prove annotation quality, distribution or contextual disambiguation.

Development limits remain six request starts per minute in total, one live process, no retries or automatic pagination, stop on refusal or overload. Each new claim should link a bounded diagnostic and passing offline CI. 
