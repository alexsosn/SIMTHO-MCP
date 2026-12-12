# Release readiness — 0.1.0

Release checklist for version 0.1.0 (15 tools). The 2026-12-04 evidence below refers to the pre-release stack at 4bf8fee.

## Evidence already obtained

| Gate | Evidence |
|---|---|
| Locked fmt, lint, test, build and stdio smoke | [47328177102](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47328177102), 110 tests, passed |
| Native Linux x64, Windows x64, macOS ARM64 and Intel | [47237320645](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47237320645), all four passed at 72da573 (before formatter-only change); Intel artifact 15789333025, macOS 15, unsigned |
| Neighbor filters and sort | [47234369933](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47234369933), all three cases passed |
| Neighbor frequency and alternative sort | [47328411711](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47328411711), all three cases passed |
| Dependency audit | [47113268781](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47113268781), passed 2026-12-03 for identical Cargo.lock blob f6ca01b1aaf3512b2fc66285903914d83d3cf12d (173 dependencies). Not a fresh release-date audit. |

See feature-parity.md for exact mode-level evidence. Verified examples are not a claim of full web-UI parity.

## Integration candidate evidence

PR [#44](https://github.com/alexsosn/SIMTHO-MCP/pull/44) is the cumulative draft. On `45f79ba`, locked CI, fresh RustSec and four native archive checks passed; see [integration review](release-integration.md). See [draft release notes](release-notes-0.1.0.md). Re-run checks on the final integrated commit after approval.

## Integration plan

The cumulative stack at this snapshot contains 78 commits and 54 changed files relative to the merge base with main. The reverse comparison reports one main-only commit with no net file changes relative to the merge base (bootstrap merge). Recheck the comparison and conflict status at integration time.

The cumulative integration proposal and exact ancestry are described in [release-integration.md](release-integration.md). The review chain is #9 → #10 → #30 → #31 → #33 → #34 → #35 → #36 → #37 → #38 → #39 → #40 → #41 → #42 → #43. PR #32 is an older parallel Intel packaging change already carried forward in #41; reconcile it rather than applying the same patch twice. PR #18 is the independent offline benchmark harness: assess separately, not part of the server candidate.

Do not merge or publish autonomously. Maintainer can choose staged review/merge of the stack or a single cumulative integration review; preserve ancestry and evidence, avoid duplicate application. Do not equate draft PR green status with approval.

## Post-merge security update, 2026-12-07

The scheduled RustSec audit on main `6b74a91` failed ([47854596813](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47854596813)) on serde_json 1.0.154 (RUSTSEC-2026-0649, RUSTSEC-2026-0650). [#45](https://github.com/alexsosn/SIMTHO-MCP/pull/45) upgrades it to 1.0.157 with an unchanged dependency set. On `8ac346b`: locked CI with 110 tests ([47896212309](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47896212309)), fresh RustSec ([47896212188](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47896212188)) and four native archive checks ([47896212332](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47896212332)) passed. A code review of the transport and decoders found no panics on provider data, unbounded reads or unchecked arithmetic on provider values.

## Remaining release gates

- [x] Maintainer review and merge of the cumulative candidate (#44, merged 2026-12-04).
- [ ] Maintainer review and merge of the serde_json security update (#45).
- [ ] Release workflow (`release.yml`) on the `v0.1.0` tag: locked checks, crate dry run, four platform wheels installed and smoke-tested, sdist built from scratch, native archives verified, then PyPI trusted publishing (environment `pypi`) and GitHub release.
- [x] Live end-to-end MCP pass of all 15 tools, 2026-12-07 ([record](live-validation.md#release-end-to-end-mcp-pass-2026-12-07)); repeated after release on the v0.1.0 source (`e5f6bb7`) with 10 additional option checks, 2026-12-12 ([record](live-validation.md#post-release-re-check-of-v010-source-2026-12-12)).
- [x] Version 0.1.0, release notes, PyPI/crates.io packaging and installation instructions. Signing/notarization and older macOS compatibility are not established and are disclosed.
- [x] Maintainer decided on 2026-12-07 to publish with the limits below disclosed. No provider-specific automated-access terms have been located; this is not a claim of provider permission. Bounded development approval and free public search do not establish blanket automated-access or redistribution permission. Explicit operator opt-in, one process, six starts per minute total, one request in flight, no retries or harvesting remain mandatory.
- [x] Review remaining candidate options and disclose limits. Optional advanced parity is not required for a narrowly scoped release if explicitly excluded: unverified browser replay, arbitrary context windows and combined filters, broader wildcard/regex and legacy combinations, relative-frequency semantics, and unavailable commercial/parallel/subcorpus features. No claim of contextual lemma/POS disambiguation.
- [x] Keep benchmark evaluation separate; the corpus adapter checks do not establish improvement over a model baseline.

No additional upstream traffic is needed for review of this snapshot. Ordinary CI remains offline.
