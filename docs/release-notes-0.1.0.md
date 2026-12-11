# SIMTHO-MCP 0.1.0

First release. Independent Rust MCP adapter for [SIMTHO: The Syriac Thesaurus](https://simtho.bethmardutho.org/), operated by Beth Mardutho. No affiliation or endorsement implied. No corpus files are bundled.

## Research capabilities

- Search exact words, reduced forms, lemmas, adjacent phrases and expert CQL; paginate explicitly. The current corpus exposes word/lc/lemma/pos; legacy versions have word only.
- Inspect bibliographic metadata, corpus-local token positions, IIIF image-crop links, and bounded wider context. Preserve provider text and raw annotations, distinguish missing/placeholder/conflicting citation fields.
- Discover three corpus versions, positional/structural schemas, selective vocabulary lists, metadata values and document catalogue.
- Compute bounded frequency tables (including adjacent words), window collocations (counts, T-score and MI), and case-sensitive word keyness across overlapping versions.
- Filter by document metadata or neighboring word, and perform the verified server-side sorting operation. Export one retrieved page as TSV with JSON-valued cells; generate links to reopen the original query.
- Offline status, corpus profile and query preview require no corpus traffic. All live tools are disabled by default.

See the [feature matrix](feature-parity.md) and [live evidence](live-validation.md) for mode-specific validation. Examples do not imply that every parameter combination is supported.

## Install

From PyPI, as a prebuilt native executable in a platform wheel (Linux x86_64, macOS Apple Silicon and Intel, Windows x86_64):

    uvx simtho-mcp --version

MCP client configuration:

    {"mcpServers": {"simtho": {"command": "uvx", "args": ["simtho-mcp==0.1.0", "--live"]}}}

Without `--live` the server stays offline. From source: `cargo install --locked simtho-mcp` or `cargo install --locked --path .`. Native zip archives with SHA-256 files are attached to the GitHub release. macOS builds are unsigned and not notarized, tested on macOS 15. See [installation](installation.md).

## Scope and limitations

Live access is experimental and operator-controlled; use one server process, at most six request starts per minute in total, one request in flight, no retries, automatic pagination or corpus harvesting. Stop on provider refusal or overload. Public automated-access and redistribution terms have not been established. Do not treat opt-in as provider permission.

A zero result concerns the exact corpus and query; a retrieval error is not absence. Corpus-local token positions are not persistent scholarly identifiers across corpus versions. Raw lemma/POS annotations are not proven contextually disambiguated. Statistical results use provider definitions; overlapping corpus versions are not independent samples. Browser links do not replay all operation chains; arbitrary context windows and advanced combinations are not verified. Commercial Word Sketch and administrative operations are excluded. Model performance improvement has not been measured by adapter tests.

## Security

`serde_json` is upgraded from 1.0.154 to 1.0.157 for RUSTSEC-2026-0649 (unvalidated `RawValue` from map) and RUSTSEC-2026-0650 (stack overflow parsing untrusted `Value`), published 2026-12-06. The server parses provider JSON, so the second advisory applied to live responses.

## Validation

On `8ac346b`: 110 tests, locked lint/build and offline MCP smoke passed ([CI](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47896212309)); fresh RustSec audit passed on 2026-12-07 with 1627 advisories loaded and 173 dependencies ([audit](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47896212188)). Four native packages passed ([run](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47896212332)) archive integrity, contents, permissions and extracted executable smoke checks. [Integration review](release-integration.md) records exact runs. On 2026-12-07 all 15 tools passed one live end-to-end MCP pass ([record](live-validation.md#release-end-to-end-mcp-pass-2026-12-07)). The tagged release workflow rebuilds, tests and smoke-tests every wheel, the sdist and the native archives from the tagged commit before publishing.
