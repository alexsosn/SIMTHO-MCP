# SIMTHO-MCP

A Rust MCP adapter for [SIMTHO: The Syriac Thesaurus](https://simtho.bethmardutho.org/), operated by Beth Mardutho. Independent project, not affiliated with the corpus provider.

**Status: bootstrap / offline only.** No live API has been verified; the server currently offers query previews, not attestations. No corpus content is included or redistributed.

## Development

Install stable Rust with rustfmt and clippy. Run:

```sh
cargo generate-lockfile # only if Cargo.lock is absent during bootstrap
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
python3 scripts/smoke.py target/debug/simtho-mcp
```

The local server uses stdio; never print logs to stdout.

```json
{"mcpServers":{"simtho":{"command":"/absolute/path/to/target/debug/simtho-mcp"}}}
```

### Implemented tools (offline)

- `simtho_status`: reports live access is unavailable and identifies the provider.
- `simtho_preview_query`: creates a candidate exact word, lemma, phrase or raw CQL query. It does not execute the query. Actual attribute names and syntax remain subject to live verification.

See [architecture](docs/architecture.md), [upstream policy](docs/upstream.md), and [agent workflow](AGENTS.md). Follow GitHub issues for active work.

The code license does not apply to the upstream corpus or its editions.
