# Upstream access and evidence

Provider: https://simtho.bethmardutho.org/ (Beth Mardutho). General NoSketch Engine API documentation is not evidence that the actual deployment exposes a particular route.

See [discovery evidence](discovery.md) for documented candidate corpus IDs, endpoint history and attribute semantics. The [live validation record](live-validation.md) establishes compatibility for one basic search, not general automated access permission.

## Gate before live access

- Completed: maintainer-supplied browser requests establish the current basic and advanced CQL concordance routes/envelopes and freqml route. See [browser request contract](simtho-browser-api.md). No cookies or tokens are retained.
- Completed: maintainer-supplied concordance response inspected; synthetic response parser tests preserve effective CQL, raw references and IIIF links.
- Completed: isolated one-shot cookie-free basic replay succeeded, including success-status and JSON media-type checks.
- Completed: isolated document-restricted CQL replay succeeded with a returned reference and image link (46987510252).
- Completed: isolated direct HTTP fullref lookup verified metadata field schema (47006526925); Rust MCP metadata handler subsequently passed a live diagnostic (47074826989); bibliography values not independently verified.
- Completed: one bounded two-level frequency HTTP diagnostic (47074826989); Rust MCP integration subsequently passed (47078975849).
- Remaining: other CQL modes, pagination, zero-result behavior, metadata completeness, other frequency modes and statistics semantics. Record redacted evidence without redistributing corpus text.
- Review provider terms and seek clarification/permission for automated access and larger benchmarking if needed. Public searchability does not imply redistribution rights.
- Record evidence in an issue before enabling live tools. Offline implementation and tests may proceed.

Proposed conservative defaults pending review: one in-flight request, at least two seconds between upstream requests, at most 20 hits per call, no automatic pagination, no automatic retry, stop on 429/403, bounded time and response size. Do not work around access controls.

No corpus dump, real textual fixtures or caching by default. Keep synthetic fixtures visibly marked. Preserve source metadata and Unicode verbatim; mark missing locators/counts as unknown. Do not label failed, partial or truncated retrieval as absence. Research outputs must identify corpus/version and retrieval scope.

No live traffic from ordinary CI.

The transport draft uses reqwest with no cookies, proxies, redirects or retries; one shared client per MCP process, a non-queuing request gate, a two-second start-to-start interval and a hard stop on 401/403/429. Retry-After is reported, not automatically acted on. Default tests use synthetic responses on loopback only; no provider requests. Live basic and one document-restricted CQL response passed the JSON media-type check; other response modes are unverified. Search handlers are wired but disabled by default; only the local operator can opt in after policy/replay review via both documented environment variables. No network request is performed by startup. The opt-in is an acknowledgment, not provider authorization.

Public-source review (2026-12-02): https://simtho.bethmardutho.org/ lists all versions as free corpora. The project lead discusses future interoperability and copyright restrictions in https://digitalorientalist.com/2021/04/13/ongoing-projects-in-beth-mardutho-the-syriac-digital-humanities-an-interview-with-george-a-kiraz-part-5/ . No specific automated-access terms were located; do not infer blanket permission or prohibition from these sources. Two limited live diagnostics (basic and document-restricted CQL) completed successfully. Broader automation terms remain unresolved.
