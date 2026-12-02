# Offline Bonito contract

Historical candidate adapter against generic documentation. The actual SIMTHO browser request uses a different route and envelope; see [browser request contract](simtho-browser-api.md) and src/simtho_request.rs. The generic response parser is retained only for historical comparison. The actual captured concordance response uses the separate src/simtho_response.rs decoder; do not connect the generic decoder to the live endpoint. No networking is implemented or exposed by the MCP server.

References:
- https://www.sketchengine.eu/documentation/api-documentation/ (view response)
- https://www.sketchengine.eu/documentation/methods-documentation/ (view parameters)
- https://github.com/engisalor/sketch-grammar-explorer (examples against local NoSketch Engine)
- https://www.sketchengine.eu/apidoc/ (local deployment URL guidance)

The modern /search/corp_info route also exists in some installations; do not assume it applies to SIMTHO. Verify the actual URL and request format in a manual browser session.

## Request

Candidate view parameters: corpname=simthoV4, q=q<CQL>, format=json, asyn=0, fromp, pagesize, word-only attrs/ctxattrs, kwic context of eight tokens either side, and documented candidate references doc.id, doc.Author, doc.Period. Parameter values must be encoded by a future HTTP client, not concatenated into a URL.

The offline constructor limits one page to 20 lines, page numbers to 1–100, and CQL to 512 characters. Raw CQL is not parsed or cost-validated. These limits are provisional and not permission to query.

## Response

The generic API example uses Lines with Left, Kwic and Right segment arrays; preserve segment text and class verbatim. Keep ref and Refs separately as raw JSON because the documentation is inconsistent about the field name. Preserve toknum if present; never equate a token index to a publication locator.

Preserve absent count, page and completion as unknown. A response reporting zero is not proof of absence outside that result. The conservative zero predicate requires finished=true/1, echoed first page, explicit zero count, and an empty Lines array. No implicit completion is inferred from asyn=0 before live semantics are validated.

Reject malformed data, error envelopes, more hits than requested, contradictory counts/pages and bodies above 512 KiB. Future streaming transport must enforce size *before* allocating the complete body. No automatic pagination or retries. Fixtures are invented test data, not genuine SIMTHO passages or citations.

The parser is intentionally not exposed as an MCP search tool and has no access to the corpus.
