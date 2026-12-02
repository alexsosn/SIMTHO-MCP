# SIMTHO-MCP

A Rust MCP adapter for [SIMTHO: The Syriac Thesaurus](https://simtho.bethmardutho.org/), operated by Beth Mardutho. Independent project, not affiliated with the corpus provider.

**Status: bootstrap / offline only.** No live API has been verified; the server currently offers query previews, not attestations. No corpus content is included or redistributed.

## Development

Install stable Rust with rustfmt and clippy. Run:

```sh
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
- `simtho_preview_query`: creates candidate CQL using exact surface forms (`word`), reduced surface forms (`lc`), lemmas (`lemma`), adjacent phrases or raw CQL. It does not execute searches. Reduced input must be unmarked; the adapter never silently strips marks. These attributes are reported in published research but not independently live-verified.

See [upstream evidence](docs/discovery.md), [architecture](docs/architecture.md), [upstream policy](docs/upstream.md), and [agent workflow](AGENTS.md). Follow GitHub issues for active work.

The code license does not apply to the upstream corpus or its editions.
