# Upstream access and evidence

Provider: https://simtho.bethmardutho.org/ (Beth Mardutho). General NoSketch Engine API documentation is not evidence that the actual deployment exposes a particular route.

See [discovery evidence](discovery.md) for documented candidate corpus IDs, endpoint history and attribute semantics. The [live validation record](live-validation.md) records successful bounded public-interface diagnostics.

## Verified routes and remaining checks

- Completed: maintainer-supplied browser requests establish the current basic and advanced CQL concordance routes/envelopes and freqml route. See [browser request contract](simtho-browser-api.md). No cookies or tokens are retained.
- Completed: maintainer-supplied concordance response inspected; synthetic response parser tests preserve effective CQL, raw references and IIIF links.
- Completed: isolated one-shot cookie-free basic replay succeeded, including success-status and JSON media-type checks.
- Completed: isolated document-restricted CQL replay succeeded with a returned reference and image link (46987510252).
- Completed: isolated direct HTTP fullref lookup verified metadata field schema (47006526925); Rust MCP metadata handler subsequently passed a live diagnostic (47074826989); bibliography values not independently verified.
- Completed: one bounded two-level frequency HTTP diagnostic (47074826989); Rust MCP integration subsequently passed (47078975849).
- Completed: distinct consecutive pages, explicit finished zero with omitted size-limit metadata, lemma and reduced phrase modes (47099014634, 47099624712).
- Completed: bounded discovery of all three public schemas, selective structural catalogue and metadata, wordlists, collocations, cross-version keywords, expanded frequency grouping, typed document filters and next/previous token operations. See [feature coverage](feature-parity.md) and [live validation](live-validation.md) for exact verified options.
- Remaining: additional option combinations, browser link replay, metadata completeness and statistical semantics. Record redacted evidence without redistributing corpus text.
- Ordinary bounded development tests do not need a separate large-scale access agreement. Follow any provider-specific restrictions; public searchability does not imply redistribution rights.

## Development request policy (maintainer guidance, 2026-12-03)

Use a conservative ceiling of six requests per minute in total across all endpoints (stricter than six per endpoint), with ten seconds between starts and one in flight. One active live client/process; do not overlap one-shot workflows. The Rust client enforces the ceiling across its clones, not across separately launched processes; serialize any external diagnostic scripts and apply the same interval. Prefer synthetic fixtures for repeated regression tests. Use selective bounded queries, at most 20 concordance hits or 50 frequency rows per call, no automatic pagination or retries, and stop on 401/403/429/503 or signs of overload. Do not work around access controls. Small development tests and limited incremental research pilots may proceed without a separate large-scale agreement, subject to any applicable provider restrictions. This is a self-imposed development limit, not a published SIMTHO rate limit or permission to harvest or redistribute the corpus.

No corpus dump, real textual fixtures or caching by default. Keep synthetic fixtures visibly marked. Preserve source metadata and Unicode verbatim; mark missing locators/counts as unknown. Do not label failed, partial or truncated retrieval as absence. Research outputs must identify corpus/version and retrieval scope.

No live traffic from ordinary CI.

The transport uses reqwest with no cookies, proxies, redirects or retries; one shared client per MCP process, a non-queuing request gate, a ten-second start-to-start interval and a hard stop on 401/403/429/503. Retry-After is reported, not automatically acted on. Default tests use synthetic responses on loopback only; no provider requests. Live diagnostics verified basic/CQL search, metadata, frequency, extended context and lexical display; individual combinations remain to be tested. Search handlers are wired but disabled by default; only the local operator can opt in via `--live` or both documented legacy environment variables under the bounded development policy. No network request is performed by startup. The opt-in is an acknowledgment, not provider authorization.

Public-source review (2026-12-02): https://simtho.bethmardutho.org/ lists all versions as free corpora. The project lead discusses future interoperability and copyright restrictions in https://digitalorientalist.com/2021/04/13/ongoing-projects-in-beth-mardutho-the-syriac-digital-humanities-an-interview-with-george-a-kiraz-part-5/ . No specific automated-access terms were located; do not infer blanket permission or prohibition from these sources. Further bounded diagnostics are documented in live-validation.md. Broader automation and redistribution are outside the development policy.


## SEDRA lexical requests

The same process and request limits cover both SIMTHO and SEDRA. Each explicit lookup uses one GET under `https://sedra.bethmardutho.org/api/` for a word or lexeme. Both routes use the same stop state as corpus searches. A refusal from either service stops requests to both for operator review. Never use a second client to bypass this limit.

SEDRA IDs and corpus token positions belong to separate namespaces. Preserve the upstream candidate order and attribution. See [Using SEDRA](sedra.md) for the license and the [tool reference](tools.md#sedra) for inputs.

Each lookup returns the original JSON array under `payload`. Responses over 1 MiB, records without a Syriac spelling or a positive ID, and a numeric lookup that does not return exactly the requested ID are errors, not empty results. The [word lookup](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/48109020388), the [lexeme shape](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/48126745979) and a [strict replay](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/48127415999) of lexeme ID 1, ܡܠܟܐ (4 records, 2 lexeme IDs), ܐܶܒܪܐ (3 records, 2 lexeme IDs) and ܐܰܒܳܪܳܐ (1 record) were checked live. The historical [OpenAPI schema](https://apis.guru/apis/bethmardutho.org) is not proof of current behavior.

### MCP research session, 2026-12-24

A local stdio client tested the combined branches at 7b84c0c with seven sequential live requests, at least ten seconds between starts. SEDRA returned four records with two distinct lexeme IDs for ܡܠܟܐ. One selected lexeme and a separate word-ID lookup agreed with the original nested IDs. A vocalized lookup for ܐܰܒܳܪܳܐ returned one candidate. These observations do not establish completeness or contextual disambiguation.

SIMTHO V4 reduced-word search for ܡܠܟܐ reported 37,868 occurrences and returned two requested hits. The first hit's position led to three context segments and its document locator to 54 metadata fields. No passages or lexical records were stored. The spelling connects the searches, without equating corpus positions and dictionary IDs.

The shared client requires HTTP 200 for complete JSON responses. Synthetic tests cover partial HTTP 206 with a valid empty array and upstream errors inside otherwise well-formed records.
