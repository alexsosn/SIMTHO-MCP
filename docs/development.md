# Development

Read [AGENTS.md](../AGENTS.md) for the way of working, [Architecture](architecture.md) for the design and [the request rules](upstream.md) before any live check.

## Build and test

Install stable Rust with rustfmt and clippy. The tests and CI never contact SIMTHO or SEDRA.

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
python3 scripts/smoke.py target/debug/simtho-mcp
```

CI also checks the dependencies for known vulnerabilities. To do it yourself:

```sh
cargo install cargo-audit --version 0.23.0 --locked
cargo audit --file Cargo.lock --deny warnings
```

`python3 scripts/interop_check.py target/debug/simtho-mcp /path/to/cal-mcp` checks that this server and [CAL-MCP](interoperability.md) understand each other's data. It needs CAL-MCP 0.5.1 or newer and works offline.

To try your build in an assistant, use the full path of `target/debug/simtho-mcp` as the command. The server speaks MCP over stdio, so stdout is reserved for the protocol.

## Live checks

Live checks are for developers only and run by hand. Send at most six requests a minute in total across all running clients, one at a time and at least ten seconds apart. Stop at the first refusal.

```sh
export SIMTHO_ENABLE_LIVE=1 SIMTHO_ACCESS_POLICY_REVIEWED=1
python3 scripts/live_probe.py target/debug/simtho-mcp --confirm-reviewed-access
python3 scripts/live_probe.py target/debug/simtho-mcp --mode sedra-word --query 100 --confirm-reviewed-access
python3 scripts/live_probe.py target/debug/simtho-mcp --mode sedra-lexeme --query 1 --confirm-reviewed-access
```

Each command sends one request, prints counts and checks but no text from the corpus or the lexicon, and fails if the answer has an unexpected shape. Record what you verify in the [option table](feature-parity.md) and the [live record](live-validation.md).

## Release

[release.yml](../.github/workflows/release.yml) builds, tests and publishes to PyPI and GitHub when a `v*` tag is pushed. Zenodo then archives the GitHub release under a new DOI. The tag must match the version in `Cargo.toml`, and `docs/release-notes-VERSION.md` must exist. Update the version in the README, [installation](installation.md) and [SEDRA](sedra.md) pages in the same change.
