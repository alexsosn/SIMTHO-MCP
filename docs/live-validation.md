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
