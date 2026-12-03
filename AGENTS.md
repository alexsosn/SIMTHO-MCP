# Agent development contract

Read README.md, docs/architecture.md, docs/upstream.md and the assigned issue before editing. GitHub issues are the durable work queue; PRs are the review boundary.

## Loop

1. Inspect current branch, issues, existing code and tests. Pick one unblocked issue with explicit acceptance criteria; record the plan on that issue.
2. Create a small branch. For bugs, first reproduce with a failing test; for features, define the contract and deterministic fixture before implementation.
3. Implement the smallest complete vertical slice. Keep domain/query logic separate from transport and upstream adapters.
4. Run cargo fmt --all --check, cargo clippy --all-targets --locked -- -D warnings, cargo test --locked, cargo build --locked, and the stdio smoke test. Commit dependency updates and their lockfile together; CI must never regenerate a missing lockfile.
5. Review the diff independently for error paths, evidence fidelity, resource bounds, and test coverage. Open a PR linking the issue, stating commands and actual results, unresolved risks and any deviations. Iterate on CI/review findings; never claim an unrun check passed.
6. Only a maintainer-approved, green PR may merge. Never bypass branch protection, rewrite unrelated work, or self-approve. Update docs and close issues after merge.

## Guardrails

- Stable Rust, edition 2024; official rmcp SDK; no custom MCP protocol implementation.
- No unsafe code, panics on external data, or credentials in logs or repo.
- Never invent corpus IDs, attributes, hits, counts, metadata, or citation locators. Unknown and zero are different states.
- Live access is opt-in. Ordinary small read-only development probes against the public interface are allowed under docs/upstream.md; do not block development on a separate large-scale access agreement. Max six request starts per minute total, across all routes and active development clients; serialize live diagnostics, no scraping, harvesting, automatic pagination, retries, or bypassing refusals. Stop on 401/403/429/503 or signs of overload. Default tests may use loopback but never the provider; ordinary CI never queries the corpus.
- Use synthetic fixtures only unless redistribution permission is explicitly documented. Preserve exact Syriac text and source attribution. Do not silently normalize diacritics.
- No autonomous deployment, secret changes, permission changes, or merges. Stop on policy/access blockers and record them in the issue.
