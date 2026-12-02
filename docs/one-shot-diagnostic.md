# One-shot live diagnostic (2026-12-03)

This isolated branch is not a PR and must not be merged. Its workflow is triggered only by the explicit push of its own file on this uniquely named branch. It does not run on main, normal PRs, a schedule, or reruns. Do not edit the trigger file to repeat the query automatically.

Access review: the public corpus selection page https://simtho.bethmardutho.org/ lists v1.0 as Free/Open; ordinary concordance searches are documented in https://etcbc.nl/bible/finding-attestations-in-syriac-literature-online-an-assessment-as-of-october-2026/. No specific API automation terms were found, and robots.txt could not be retrieved by the research tool. The maintainer supplied actual browser request/response evidence. This review is limited to one ordinary public search, without cookies, authentication, retries, redirects, downloading images, or logging passages; it is not provider authorization for unattended access or a larger benchmark. See issue #2.

The existing MCP probe sends one selective basic search for ܕܪܕ (page 1, page size 1) and reports only diagnostic metadata. An error is a failure, never an empty concordance. The regular CI workflows remain offline with respect to SIMTHO.
