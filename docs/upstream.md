# Upstream access and evidence

Provider: https://simtho.bethmardutho.org/ (Beth Mardutho). General NoSketch Engine API documentation is not evidence that the actual deployment exposes a particular route.

See [discovery evidence](discovery.md) for documented candidate corpus IDs, endpoint history and attribute semantics. None of these establishes current live compatibility or automated access permission.

## Gate before live access

- Completed: maintainer-supplied browser requests establish the current basic and advanced CQL concordance routes/envelopes and freqml route. See [browser request contract](simtho-browser-api.md). No cookies or tokens are retained.
- Completed: maintainer-supplied concordance response inspected; synthetic response parser tests preserve effective CQL, raw references and IIIF links.
- Remaining: verify cookie-free replay, status/content type, count semantics, full bibliographic metadata, errors and frequency response semantics. Record redacted evidence without redistributing corpus text.
- Review provider terms and seek clarification/permission for automated access and larger benchmarking if needed. Public searchability does not imply redistribution rights.
- Record evidence in an issue before implementing or enabling live tools.

Proposed conservative defaults pending review: one in-flight request, at least two seconds between upstream requests, at most 20 hits per call, no automatic pagination, no automatic retry, stop on 429/403, bounded time and response size. Do not work around access controls.

No corpus dump, real textual fixtures or caching by default. Keep synthetic fixtures visibly marked. Preserve source metadata and Unicode verbatim; mark missing locators/counts as unknown. Do not label failed, partial or truncated retrieval as absence. Research outputs must identify corpus/version and retrieval scope.

No live traffic from ordinary CI.

The transport draft uses reqwest with no cookies, proxies, redirects or retries; one shared client per MCP process, a non-queuing request gate, a two-second start-to-start interval and a hard stop on 401/403/429. Retry-After is reported, not automatically acted on. Default tests use synthetic responses on loopback only; no provider requests. JSON content type is provisional pending live replay. The code must not be connected to the public MCP tools until policy/replay review.
