# SIMTHO-MCP

A Rust MCP adapter for [SIMTHO: The Syriac Thesaurus](https://simtho.bethmardutho.org/), operated by Beth Mardutho. Independent project, not affiliated with the corpus provider.

**Status: experimental, offline by default.** [Live basic and document-restricted CQL diagnostics](docs/live-validation.md) succeeded without cookies or API keys. The principal read-only routes have been verified; further bounded testing is ongoing. No corpus content is included or redistributed.

## Installation

From PyPI (prebuilt native executable, no Rust needed):

```sh
uvx simtho-mcp --version
```

Or from source with stable Rust:

```sh
cargo install --locked --path .
simtho-mcp --version
```

Configure your MCP client to start the installed executable with `--live` for bounded live research. It is offline by default. See [release readiness](docs/release-readiness.md) and [integration review](docs/release-integration.md) for the development stack review gates. See [installation and first queries](docs/installation.md) for MCP client configuration, Windows paths, CLI flags and native archives. Releases are built and published by [release.yml](.github/workflows/release.yml) from a `v*` tag.

## Development

Install stable Rust with rustfmt and clippy. Run:

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
python3 scripts/smoke.py target/debug/simtho-mcp
# Optional local security audit (CI runs this separately):
cargo install cargo-audit --version 0.23.0 --locked
cargo audit --file Cargo.lock --deny warnings
```

The local server uses stdio; server-mode stdout is reserved for MCP.

```json
{"mcpServers":{"simtho":{"command":"/absolute/path/to/target/debug/simtho-mcp"}}}
```

### MCP tools

- `simtho_status`: reports whether live access is configured and identifies the provider.
- `simtho_live_status`: machine-readable, offline-safe snapshot of the shared SIMTHO/SEDRA request gate. Returns `state` (`offline`, `ready`, `busy`, `cooldown`, or `stopped`), and rounded-up `remaining_ms` only during cooldown. It never reserves a slot or checks provider availability. `ready` is local only; another call may reserve the gate. If stopped, do not restart or retry to circumvent the provider's refusal; operator review is required. Existing `simtho_status` remains a startup/configuration report.
- `simtho_corpus_info`: offline corpus profile, documented attributes, observed structures and validation evidence; no live refresh.
- `simtho_preview_query`: creates candidate CQL using exact surface forms (`word`), reduced surface forms (`lc`), lemmas (`lemma`), adjacent phrases or raw CQL. It does not execute searches. Reduced input must be unmarked; the adapter never silently strips marks. The word and doc.id attributes, lemma mode, reduced phrase mode and explicit pagination have been tested live. Other combinations still need validation.

- `simtho_search`: basic search or explicit `kind` = word, reduced_word, lemma, phrase, reduced_phrase. Required text, optional page (default 1), page_size (default 5, max 20).
- `simtho_search_cql`: selective expert CQL, same page bounds. Required cql.
- `simtho_hit_metadata`: retrieve provider-reported bibliographic and structural fields for one hit, using its `corpus`, `token_position` and `document_id`. Direct fullref HTTP route and live MCP integration verified. No automatic enrichment. The `citation_fields` projection labels each bibliographic field as `reported`, `absent`, `placeholder_like` or `conflicting`; raw `fields` remain intact. Do not infer edition or printed page from scan names.
- `simtho_frequency`: bounded frequency table over selective CQL with one to three distinct grouping attributes (`word`, `lemma`, `reduced_word`, `document_id`, `author`, `period`, `translation`, `genre`, `meter`), optional page and limit (max 50). Document ID/word, genre, and genre/meter/word verified through MCP; other combinations remain candidates. Counts refer to matches, not unique passages.

Other tools (details below):

- `simtho_get_context`: bounded surrounding context.
- `simtho_wordlist`: selective vocabulary frequencies.
- `simtho_list_corpora` and `simtho_live_corpus_info`: live corpus identity and schema.
- `simtho_metadata_values`: structural value frequencies.
- `simtho_list_documents`: associated document ID, author, title and anchor.
- `simtho_collocations`: window counts and association scores.
- `simtho_keywords`: selective cross-version comparison.

Version 0.2.0 has 20 tools (16 SIMTHO and 4 SEDRA). See the [release notes](docs/release-notes-0.2.0.md). Status, local live gate status, static corpus info, preview and the two `sedra_local_*` tools work without live access. See [feature coverage](docs/feature-parity.md), [live evidence](docs/live-validation.md) and [release integration checklist](docs/release-integration.md) before relying on unverified option combinations.

Search tools return structured JSON as MCP text content with reported counts, effective queries, unmodified segments, references and IIIF URLs. The machine-readable result coverage distinguishes a returned subset from all reported hits or unknown coverage. Even all reported hits are limited to the exact corpus and query. `page_navigation` gives an explicit next-page hint only for a full returned page with a known finished count and within local bounds. An empty later page is not a zero-attestation result. `reported_zero` denotes an explicit finished zero in both provider counts on page one. The observed empty response omits the size-limit field; `result_coverage` remains `unknown` when that field is missing. This is not a proof of global non-attestation. No automatic navigation. Each returned hit has a source locator with corpus ID, doc.id (if unambiguous), corpus-local token position and recognized SIMTHO IIIF pixel crops. The scan identifier is not the printed page number; full bibliography remains unverified. Possible duplicate groups are hints; all corpus occurrences are retained. Offline calls return an explicit tool error.

### SEDRA lexical lookup (experimental)

The same executable exposes two additional tools, ported from the [Agora Python SEDRA plugin](https://github.com/alexsosn/Agora/tree/main/plugins/sedra):

- `sedra_lookup_word`: `{"query":"ܐܒܪܐ"}` or `{"query":"30862"}`. One Syriac spelling or positive decimal word ID; surrounding whitespace is trimmed, vocalization preserved. The bounded Rust port rejects non-Syriac, punctuation and multiword input that the Python wrapper previously passed through.
- `sedra_get_lexeme`: `{"lexeme_id":42}`. Positive integer SEDRA lexeme ID, not a SIMTHO position or SEDRA word ID.

Both require the same explicit live opt-in and share the existing request gate (six starts/minute total across SIMTHO and SEDRA). Each performs one GET to the fixed [SEDRA IV-compatible API](https://sedra.bethmardutho.org/pages/api-docs.html), currently backed by SEDRA V. Returns the original JSON array under `payload`, with source URL, provider and data license. Both routes were observed returning arrays; a nonempty numeric-ID response must contain exactly one record and the matching nested ID. Records require at least one Syriac letter in `syriac` and a positive nested lexeme ID, plus a word ID on the word route. Unknown fields are retained. No inferred disambiguation, cross-resource ID mapping, automatic follow-up or pinned data version. The 1 MiB cap rejects oversized responses rather than silently truncating them. Empty arrays are explicit upstream responses, not evidence of lexicon or corpus absence. HTTP, decoding and identity failures are errors. Numeric word lookup was verified in [live MCP run 48109020388](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/48109020388); [shape-only run 48126745979](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/48126745979) established that lexeme lookup also returns a singleton array with matching nested ID. [Strict live MCP replay 48127415999](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/48127415999) passed lexeme ID 1, consonantal ܡܠܟܐ (4 records, 2 lexeme IDs), partially vocalized ܐܶܒܪܐ (3 records, 2 lexeme IDs), and fully vocalized ܐܰܒܳܪܳܐ (1 record, 1 lexeme ID). These are observed candidate counts, not a proof of matching or lexical completeness for all spellings; the server does not normalize or disambiguate them. All four calls were paced at least 10 seconds apart; no lexical record content was logged.

Data: SEDRA, edited by George A. Kiraz and James Bennett, Beth Mardutho: The Syriac Institute, CC BY-NC 4.0. No data is bundled. For full/offline datasets use the provider's [versioned bulk downloads](https://sedra.bethmardutho.org/pages/downloads.html), not per-ID requests. The existing Agora Python plugin remains available until migration is validated.

#### Local SEDRA release, no network

SEDRA asks for its [release files](https://sedra.bethmardutho.org/pages/downloads.html) to be used instead of many single requests. Download and unpack a release yourself, then start the server with its folder:

```json
{"mcpServers":{"simtho":{"command":"/absolute/path/to/simtho-mcp","args":["--live","--sedra-data","/absolute/path/to/sedra-release"]}}}
```

The folder needs `words.jsonl.gz`, `lexemes.jsonl.gz` and the release's own file list: `release.json`, `latest.json` or `README.md`. At the first lookup the server checks both files against that list (size, SHA-256, number of rows) and refuses a mismatch. The check shows that the files are intact, not who made them.

- `sedra_local_search`: `{"query":"ܡܠܟܐ","mode":"exact","kind":"word"}`. `mode` is `exact`, `provider_key` (SEDRA's letters-only key, words only) or `cal_code` (SEDRA's own CAL-code transliteration, consonants only, for work with [CAL-MCP](docs/interoperability.md)). Spaces at the edges are ignored; nothing else is normalized. Up to 50 rows, with `total` and `offset`.
- `sedra_local_get`: `{"kind":"lexeme","id":7}`.

Rows are returned as SEDRA published them, with the release to cite. They have no meanings, and the `*_id` fields are SEDRA codes; `sedra_get_lexeme` gives meanings and needs `--live`. Checked on release 5.0 (65,000 words, 35,892 lexemes): the first lookup took about 0.6 s in an optimized build, and the server then used about 200 MB of memory. The README of release 5.0 names the release by its date, `2026-10-24`; so does the citation this server returns.

Developer-only live diagnostics (not invoked by ordinary CI). Run one command at a time with the reviewed-access flags; leave at least 10 seconds between request starts across all clients and stop on failure/refusal:

```sh
SIMTHO_ENABLE_LIVE=1 SIMTHO_ACCESS_POLICY_REVIEWED=1 \
  python3 scripts/live_probe.py target/debug/simtho-mcp --mode sedra-word --query 100 --confirm-reviewed-access
# A separate paced invocation, after the first succeeds:
SIMTHO_ENABLE_LIVE=1 SIMTHO_ACCESS_POLICY_REVIEWED=1 \
  python3 scripts/live_probe.py target/debug/simtho-mcp --mode sedra-lexeme --query 1 --confirm-reviewed-access
```

The diagnostic checks the observed IV-compatible array structure (nested word/lexeme IDs for words, matching nested lexeme ID for a lexeme), provenance and nonempty records for known examples, emitting only counts, timing and validation flags. The historical [OpenAPI schema](https://apis.guru/apis/bethmardutho.org) is contract evidence, not proof of current deployment behavior. An unexpected shape or contradictory numeric ID fails both the Rust decoder and the diagnostic; successful responses retain original fields and candidate order. Python is used solely for optional developer diagnostics and offline stdio smoke testing; the installed executable has no Python runtime dependency.

### Experimental operator-controlled access

For ordinary bounded research on the public interface, explicitly enable live access in the local MCP client with `--live` (the legacy environment flags remain supported):

```json
{"mcpServers":{"simtho":{"command":"/absolute/path/to/simtho-mcp","args":["--live"]}}}
```

This opt-in acknowledges the documented limits, not a provider-issued API license. Development testing does not require separate approval for every ordinary bounded query. The shared client permits at most six request starts per minute in total across all endpoints (one every ten seconds), one in flight, no automatic retries or pagination, and stops on 401/403/429/503. Keep one live client/process at a time; do not parallelize diagnostic jobs. Follow any stricter provider instructions. No automatic live calls at startup, routine CI or background harvesting. Raw CQL can be expensive even with small output; use selective queries only. Large-scale extraction, unattended deployment and redistribution are outside this development policy.

For a bounded diagnostic, using the same MCP stdio interface as an agent:

```sh
SIMTHO_ENABLE_LIVE=1 SIMTHO_ACCESS_POLICY_REVIEWED=1 \
  python3 scripts/live_probe.py target/debug/simtho-mcp --confirm-reviewed-access
```

The probe requests one result, reports only corpus/version/counts and presence of references/IIIF links, does not print passages, and exits nonzero on errors. Use a selective query. This command is never invoked by ordinary CI; a separate one-shot diagnostic already verified basic and document-restricted CQL search.

See [upstream evidence](docs/discovery.md), [architecture](docs/architecture.md), [upstream policy](docs/upstream.md), and [agent workflow](AGENTS.md). Follow GitHub issues for active work.

The code license does not apply to the upstream corpus or its editions.

### Extended context (experimental)

`simtho_get_context` takes `corpus`, `token_position`, `hit_length` from an existing concordance hit and optional `left_tokens`/`right_tokens` (default 25 each, max 50). Returns provider text segments with the `coll` highlight intact. No automatic expansion, no following UI links. Direct HTTP and Rust MCP context calls are live verified. Document boundaries are not established by this endpoint, so use fullref/concordance to attribute the hit, not the entire surrounding window.

### Lexical annotation display

Optional `include_lexical_attributes: true` on `simtho_search` and `simtho_search_cql` requests `word,lc,lemma` with a provider-defined `5#` context on each side by default (not independently established as five tokens). The original `attr` strings are preserved in segments; they are not split, normalized or promoted to disambiguated lexical IDs. Direct HTTP and Rust MCP lexical display calls are verified for one document-restricted CQL query. See [lemma semantics](docs/lemma-semantics.md).

### Corpus wordlists

`simtho_wordlist` returns one frequency-ranked vocabulary page, with `attribute` (`word`, `reduced_word`, `lemma`), `pattern` (Syriac literal with optional `.*` at either edge; at least two letters for wildcard patterns), `min_frequency` (default 1), `max_frequency` (0 means unbounded), `page` (1), `limit` (5, max 50), and `include_nonwords` (false). Arbitrary regex and whole-vocabulary enumeration are intentionally excluded from this first slice. Exact reduced-form verified against equivalent CQL; exact word on V4 and V3b verified against Keywords. Other options require live verification. See [wordlists](docs/wordlist.md).

### Live corpus discovery

`simtho_list_corpora` lists the provider's currently reported corpora and distinct size units. `simtho_live_corpus_info` accepts `corpus` (`simthoV2`, `simthoV3b`, `simthoV4`; default v1.0) and reports the live attribute schema. Retrieval tools accept an explicit `corpus` (default simthoV4). Legacy exact word search and hit metadata are live verified; phrase, context, frequency and wordlist modes remain candidates. Only exact word/phrase convenience searches and compatible expert CQL; no basic lc/lemma search or lexical display, lemma/lc frequency groups or lemma/lc wordlists. Pass the corpus from a source locator to metadata and context; never reuse positions between versions. The old static profile stays offline. Both discovery routes are verified through MCP for all three versions. The v1.0 live schema includes a `pos` attribute; this does not establish tagging coverage or accuracy.

### Structural metadata values

`simtho_metadata_values` returns a bounded page of values for one structural field. Example: `{"attribute":"document_id","value":"Nars:Hom"}`. Exact document ID and author prefix verified through MCP; other fields are candidate modes. Counts are provider frequencies of structural values, not verified token or unique-document counts. This tool cannot associate an author with a document ID. Use hit metadata for that association. Joint struct_wordlist returned an upstream application error and is not implemented.

### Document catalogue

`simtho_list_documents` accepts a selective `field` (`document_id`, `author`, `working_title`, `genre`, `period`), `value`, optional `prefix`, corpus, page and limit (max 5). It projects a structural concordance to associated document metadata only, retaining repeated IDs at distinct corpus-local token positions. Example: `{"field":"document_id","value":"Nars:Hom","limit":2}`. Exact ID and author prefix verified through MCP; matching fullref verified. Other fields and legacy corpus modes still require validation. Use the returned corpus, token_position and document_id with simtho_hit_metadata for fuller bibliography. No claim of unique documents or verified edition identities; no corpus text in catalogue output.

### Window collocations

`simtho_collocations` takes selective CQL, corpus, attribute (word/reduced_word/lemma), left/right window (0–5 each, not both zero), minimum corpus and cooccurrence frequencies, sort (cooccurrence/t_score/mi) and limit (max 50). Returns distinct provider counts, T-score and MI; row coverage is unknown because the observed response lacks total candidates. No automatic pagination, no grammar inference. Document-restricted word/frequency sort and lemma/MI sort with +/-2 window verified through MCP; other options pending.

### Cross-version keywords

`simtho_keywords` compares a selective literal or edge-wildcard word pattern across two distinct known versions. Example: `{"corpus":"simthoV4","reference_corpus":"simthoV3b","pattern":"ܕܪܕ","limit":5}`. The adapter fixes word, case-sensitive matching and Simple Maths N=1 because older corpora lack lc and lemma; a case-insensitive request failed. Reports raw/relative frequencies, scores, sizes and consistency checks, with unknown row coverage. Exact word V4/V3b verified through MCP against independent wordlists; other pairs and wildcard modes pending. Versions overlap and are not independent samples. No subcorpus mutation or full-vocabulary extraction.

### Extended frequency and display options

Frequency tables accept one to three distinct grouping attributes, including genre (`doc.Genre`) and meter (`doc.Meter`). Both single-level genre and three-level genre/meter/word returned five matching occurrences in bounded HTTP and MCP diagnostics. Search and CQL tools accept `include_pos` (implies raw word/lc/lemma/POS display in v1.0) plus optional `left_context` and `right_context`, each 1–50 in the provider's `#` syntax, not independently verified token counts. Defaults remain unchanged. Exact 3#/7# display verified through MCP. These settings expose raw annotations, not validated POS or morphology.

### Search links and bounded page export

Search tools return a locally constructed `query_url` for reopening the original query in SIMTHO; the exact page and UI view are not guaranteed and browser replay has not been verified. Set `export_tsv: true` to additionally serialize the same retrieved page as `page_export.content` (TSV with JSON-valued cells, including corpus, query, coverage, position, raw segment arrays and source crop locators). Split on tabs and newlines then JSON-decode cells; this is a machine-readable format rather than a spreadsheet-ready display. Default JSON response stays unchanged apart from the query link. No additional network calls, sorting or paging. If local export exceeds its 1 MiB cap, the normal concordance remains available with a separate export error.

### Typed document filters and server-side sorting

Use `simtho_search` with explicit `kind` and up to three `metadata_filters`, e.g. `{"kind":"word","text":"ܕܪܕ","metadata_filters":[{"field":"document_id","value":"Nars:Hom"}]}`. Filters are ANDed inside the same document structure, exact safe literals only; other punctuation, regex or advanced combinations require expert CQL. `sort_right_word: true` on either search tool with CQL mode requests the verified `view` sort operation by the word immediately following KWIC (V4 only, word display, fixed -1/+1 token contexts, no custom display). Result order is provider order across the concordance; only one page returned. The query URL targets the unsorted original query; browser replay remains unverified. Exact document ID + author filter equivalence, export and right-word sorting verified through MCP; other filter combinations remain candidates.

### Next-token context filter

Both search tools accept `next_word_filter: {"word":"ܦ","exclude":false}` in V4 CQL mode (typed lexical search or expert CQL). This filters the original KWIC by the next logical token; in the tested RTL view that token appears in `Left`. Set `exclude:true` for the complement. Word display and fixed signed context, one neighbor filter only. Next-token filter can be combined with right-word sorting (filter first); previous-token filter is separate. The original query link does not replay the filter; `requested_operation_chain` and `effective_queries` preserve requested/observed operations. Positive, negative and explicit zero modes verified through MCP. `previous_word_filter` has the same object shape and refers to the previous logical token (visual Right in tested RTL view). Previous positive/negative and next-negative plus sort verified through MCP.

### Neighboring frequency distributions

For `simtho_frequency` with `corpus: "simthoV4"` and `attributes: ["word"]`, set `context: "previous_word"` or `"next_word"` (logical reading order), and optionally `sort: "first_value"` instead of `"frequency"`. Default `context: "kwic"` retains the captured `NaN0` syntax; other grouping combinations use defaults only. Neighboring counts and alternate sort verified through MCP against independently tested filter counts. Returned context and sort are explicit. No claim that boundary handling or relative statistics are independently validated.
