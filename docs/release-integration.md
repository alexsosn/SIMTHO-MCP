# Release integration review

The current cumulative proposal is the branch integration/release-0.1.0-candidate against main. It preserves all commits of the server stack through #43 and adds release archive verification. The server version remains 0.1.0; this is a draft review, not a release or merge approval.

## Verified baseline

See [release readiness](release-readiness.md), [feature coverage](feature-parity.md), and [live validation](live-validation.md). Baseline 2ddbb7932148c06aa7f12e8a27bd10f3e4647ff5 passed CI 47328848800. The same lockfile passed RustSec on 2026-12-03. Four native packages passed at 72da573. Exact integration commit `45f79ba75b0e77654f09dfb6ec8caeb101e586b2` passed [locked CI](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47329459959) (110 tests), [fresh RustSec audit](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47329459926) (173 dependencies, 1597 advisories loaded), and [four native archive checks](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47329459914). The auditor installation emitted a yanked pin-project-lite 0.2.17 warning from its own lockfile; the server lockfile has 0.2.19. No audit failure or server dependency change was indicated. The subsequent documentation revision does not alter executable source, but exact-head checks must be verified before merge.

## Ancestry and integration

Main 7298c7952095ef72c6ed8fe00078d700716cb216 and the merge base a4ca5927ad2f73877967120669b9964f8a145bda have the identical Git tree 6287520e5395d98d46f2817b700991dde6289bbf. The cumulative source head 2ddbb79 was 79 commits ahead, 1 behind, with 54 changed files. No main-only content needs to be discarded or replayed. The integration branch is based directly on that source head; no merge into main, rebase or force-push was performed. Recheck main at review and merge time.

The review chain remains #9 → #10 → #30 → #31 → #33 → #34 → #35 → #36 → #37 → #38 → #39 → #40 → #41 → #42 → #43. Keep all component PRs open until the maintainer decides the integration strategy. Older Intel-only #32 duplicates the packaging carried forward in #41. Offline benchmark #18 is separate and excluded.

## Review focus and remaining gates

- Fixed-host HTTPS transport, no proxies, redirects, cookies or retries, common cooldown across cloned clients, one in-flight request, bounded bodies and explicit stop on 401/403/429/503. Per-process limits do not coordinate separately launched processes; raw expert CQL length bounds do not guarantee low backend query cost.
- Strict response validation, separate error/unknown/zero states, corpus-local token positions, exact source locators, raw lexical annotations, no inference of verified bibliography or printed page from image names. No claim of complete code audit or full web-UI parity.
- Native packaging now checks the archive SHA-256 and CRC, exact member set, byte-for-byte equality with built executable and bundled docs, executable mode, and repeats the offline stdio smoke test using only the extracted executable.
- Verify integration CI, RustSec, all four native archive checks and review comments; recheck on the actual merged release commit if approved. No provider traffic in these checks.
- Confirm version, release notes, provider attribution and policy for public distribution. Unsigned and unnotarized macOS builds, tested on macOS 15 only. Upstream automated-access terms not established. No publication or tag until approval.
- Remaining unverified combinations and research benchmark are documented in release-readiness.md. They do not need to be presented as working features of a narrowly scoped release.
