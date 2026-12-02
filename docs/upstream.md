# Upstream access and evidence

Provider: https://simtho.bethmardutho.org/ (Beth Mardutho). General NoSketch Engine API documentation is not evidence that the actual deployment exposes a particular route.

See [discovery evidence](discovery.md) for documented candidate corpus IDs, endpoint history and attribute semantics. None of these establishes current live compatibility or automated access permission.

## Gate before live access

- Obtain the browser network request from one manual concordance search (remove cookies, tokens, and personal data).
- Identify exact endpoint, corpus ID and version, attributes, pagination, count semantics, references, response schema and errors. Record date and redacted request shape.
- Review provider terms and seek clarification/permission for automated access and larger benchmarking if needed. Public searchability does not imply redistribution rights.
- Record evidence in an issue before implementing or enabling live tools.

Proposed conservative defaults pending review: one in-flight request, at least two seconds between upstream requests, at most 20 hits per call, no automatic pagination, no automatic retry, stop on 429/403, bounded time and response size. Do not work around access controls.

No corpus dump, real textual fixtures or caching by default. Keep synthetic fixtures visibly marked. Preserve source metadata and Unicode verbatim; mark missing locators/counts as unknown. Do not label failed, partial or truncated retrieval as absence. Research outputs must identify corpus/version and retrieval scope.

No live traffic from ordinary CI.
