# Architecture and first milestone

Decision: use official Rust MCP SDK (rmcp 3.x), Tokio, typed Serde/Schemars contracts, local stdio first. No remote service or auth until the upstream adapter is proven. Avoid premature multi-crate abstractions.

Version 0.5.0 has 22 MCP tools, including three live SEDRA lookups and seven local operations. JSON results are MCP structured content, repeated as text; retrieved results carry `provenance`. See [working with CAL-MCP](interoperability.md). The shared HTTP client enforces a single request budget across both fixed origins. See [feature coverage](feature-parity.md) and [live validation](live-validation.md) for SIMTHO evidence.

`simtho_status` reports startup configuration. `simtho_live_status` reads the process-local gate without waiting, reserving a request or contacting either service. A missing client reports `offline`, lock contention reports `busy`, and an acquired gate reports `stopped`, `cooldown` or `ready` in that priority order. Only cooldown includes `remaining_ms`, rounded up. A ready snapshot cannot guarantee provider availability or reserve the next call.

`sedra_local_search` and `sedra_local_get` read a SEDRA release the operator downloaded (`--sedra-data`). `src/sedra_local.rs` checks every table it reads against the release's file list, decompresses them within fixed limits and indexes them in memory at the first lookup. It never uses the network, and live lookups never fall back to it. The tables for meanings, roots, etymologies and code names are optional: `src/sedra_details.rs` joins them only through ID columns SEDRA documents, and a missing table is reported in `missing_tables`. `src/sedra_match.rs` compares one CAL entry with the lexemes and returns candidate links.

Implemented layers:

- query: word/lemma/phrase and bounded expert CQL, schema-aware normalization
- upstream: Bonito and SEDRA transport, fixed allowlisted providers, no redirect to other hosts, bounded request/response, single concurrency, timeouts, respect Retry-After
- domain: typed concordance records with corpus/version, query, total count (optional), page/truncation, left/match/right, source metadata and exact locators if provided
- server: rmcp tools, structured tool errors, no raw HTML or upstream instructions interpreted as commands
- tests: synthetic JSON response fixtures, mock transport and stdio integration, explicit opt-in limited live validation

Candidate API reference: https://www.sketchengine.eu/documentation/methods-documentation/ . See [discovery](discovery.md) for published corpus identifiers, historical API path and reported attributes. The [browser request capture](simtho-browser-api.md) identifies the actual basic/CQL concordance and multi-level frequency request envelopes. A concordance response capture informs src/simtho_response.rs; full metadata/frequency schema and other query modes require validation.

MVP acceptance: verified endpoint and conservative access controls, corpus info plus bounded CQL concordance; exact citation provenance; no inference of global non-attestation from a limited or failed search. Word/lemma/phrase convenience tools follow verified schema. Later: context, frequencies, metadata, experimental CAL-MCP comparison.

CI requires the tracked lockfile and uses --locked. The exact lockfile resolved by transport CI run 46946686834 was committed with verified Git blob hash b6804c17248ca6645f3e86b2f07cce38aa4ea15f; the temporary lockfile workflow was removed.

Verification layers: the in-memory MCP test exercises initialization, discovery, tools/call, real loopback HTTP and response parsing, while scripts/smoke.py checks the compiled binary over stdio with networking disabled. scripts/live_probe.py is a separate operator-initiated one-request diagnostic. The RustSec security workflow audits the exact committed lockfile, independently from deterministic CI; no upstream corpus requests in ordinary CI.

The provenance module projects source_locators from each returned Hit using only the requested doc.id reference and recognized provider IIIF crop URLs. It preserves hit order, keeps raw fields unchanged, and never derives printed pages or a complete bibliography from filenames. No extra HTTP requests.

Fullref metadata request and decoder in src/metadata.rs are based on the published API and one successful deployment-specific HTTP diagnostic. simtho_hit_metadata uses the same shared request gate, a 64 KiB cap and strict document/position validation. No automatic enrichment or doc.id-only cache. Live Rust MCP metadata replay succeeded.

Frequency is implemented in src/frequency.rs against the observed freqml response, with strict request echo and grouping header checks, row/size bounds and conservative table coverage. It uses the same shared request gate as search and fullref. No automatic pagination, no interpretation of returned filter expressions, no extra dependency. See docs/frequency.md.

Metadata citation_fields is an additive projection over exact Refs IDs, preserving the raw list. Missing, placeholder-like and conflicting values are distinguished; no additional HTTP requests or bibliography synthesis. Citation verification remains a separate research task.

Extended context uses the observed widectx GET route (src/context.rs). Position and request echo are validated; original segment order and class markers preserved. No UI link traversal or HTML wrapper rendering; document boundary verification explicitly false because the observed response lacks doc.id. Width, hit length, byte, segment and character limits; shared upstream gate. See live-validation.md.

Lexical display is opt-in via BasicRequest::with_lexical_attributes, using the observed attrs=word,lc,lemma and 5# context width. Segment.attr is preserved verbatim (if present), including separators and markers. Require the exact attrs echo for opt-in; never assert lexical IDs, disambiguation, or POS from raw rendered strings. No new endpoint or dependency.

Concordance navigation is derived from the validated page echo and reported finished count. A nonempty page extending beyond that count is contradictory. Next-page hints are explicit and bounded; unknown/unfinished counts do not offer a next-page hint. End-of-reported-results refers to the reported concordance only, not lexical completeness. Empty later pages never establish zero occurrences.

The live zero-response shape omits size-limit and effective-query fields. reported_zero reflects the explicit finished zero in both provider counts on the first page with no hits and no positive reported limit. result_coverage remains independent and unknown if the limit is missing; no inference of exhaustive lexical absence. See run 47099014634.
