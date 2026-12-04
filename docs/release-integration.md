# Release integration checklist

Review snapshot: 2026-12-04, tested code b767f333f5c960fc106851879099878cfcd589d1. This is a candidate, not an approved release. No merge or tag authorized.

## Reproducible candidate

- CI: [108 tests, lint, formatting, build, stdio smoke](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47234301711).
- Native matrix: [four successful platforms](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47234301910), including Intel macOS artifact 15788811957. Archives and SHA-256 files, not signed or notarized. macOS 15 is the verified OS version.
- Latest functional evidence: [neighbor filters / combined sort](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47234369933), all 3 calls passed. See the mode-specific matrix and live log for earlier routes.
- 15 MCP tools; default offline; no startup network calls. Ordinary CI offline. No corpus passages in fixtures.

## Integration strategy (proposal, maintainer decision required)

Main at 7298c7952095ef72c6ed8fe00078d700716cb216 was one merge commit ahead of the common bootstrap ancestor; reverse comparison to b767f33 reported no file changes. The feature stack was 74 commits ahead, 53 changed files. Recheck divergence and branch protection before integration; do not assume future main changes are harmless.

Review #9 -> #10 -> #30 -> #31 -> #33 -> #34 -> #35 -> #36 -> #37 -> #38 -> #39 -> #40 -> #41 -> #42 in order, or review an explicit integration PR against main containing the cumulative diff. Preserve reviewed commit history, verify actual ancestry and avoid force-pushing or silently dropping changes. #32 has the older standalone Intel implementation; #41 carries the equivalent packaging changes into the full stack. Reconcile/close redundant #32 only with maintainer approval. #18 is an independent optional benchmark harness; paid comparison has not run and is not required for the runtime release.

## Before publishing

- [ ] Maintainer approves reviewed integration and resolves open review comments.
- [ ] Independently review fixed-host transport, resource bounds, error and zero semantics, corpus identity, source locators, scope and raw annotations.
- [ ] All green CI checks on the actual integration commit, including RustSec/security, locked build, offline smoke and all four native packages.
- [ ] Reconcile documentation and capability matrix; preserve explicit limits for unverified options and RTL context.
- [ ] Confirm provider attribution, licensing and access-policy wording; do not imply endorsement or permission for redistribution.
- [ ] Decide release version and distribution method, then verify archive checksums and OS compatibility claims. No tag, upload or publication without approval.

## Remaining research and product gaps

Browser query link replay is unverified; links intentionally do not replay operation chains. Arbitrary context windows and multi-filter combinations are not verified; neighboring frequency and alternate sort verified via HTTP; MCP replay pending. Wildcard and additional version/attribute combinations are candidates. No verified alignment/subcorpus functionality; no inference of POS quality or document boundaries. These gaps should be explicit, not disguised as completed coverage. Large-scale harvesting is outside scope.

The benchmark harness remains separate; original prompts and independent gold data are missing, and no paid model comparison has been executed.
