# Architecture and first milestone

Decision: use official Rust MCP SDK (rmcp 3.x), Tokio, typed Serde/Schemars contracts, local stdio first. No remote service or auth until the upstream adapter is proven. Avoid premature multi-crate abstractions.

Current boundary: query construction is pure; MCP tool handlers expose offline previews. No HTTP dependency yet. Candidate CQL is not proof of deployed syntax.

Planned layers:

- query: word/lemma/phrase and bounded expert CQL, schema-aware normalization
- upstream: Bonito transport behind an injectable interface, fixed allowlisted provider, no redirect to other hosts, bounded request/response, single concurrency, timeouts, respect Retry-After
- domain: typed concordance records with corpus/version, query, total count (optional), page/truncation, left/match/right, source metadata and exact locators if provided
- server: rmcp tools, structured tool errors, no raw HTML or upstream instructions interpreted as commands
- tests: synthetic JSON response fixtures, mock transport and stdio integration, explicit opt-in limited live validation

Candidate API reference: https://www.sketchengine.eu/documentation/methods-documentation/ . Actual SIMTHO base URL, corpus identifier, attributes and response shape are unknown.

MVP acceptance: verified endpoint and access conditions, corpus info plus bounded CQL concordance; exact citation provenance; no inference of global non-attestation from a limited or failed search. Word/lemma/phrase convenience tools follow verified schema. Later: context, frequencies, metadata, experimental CAL-MCP comparison.

No lockfile was available at initial authoring because Cargo was unavailable. CI may generate it only during bootstrap; commit it and switch CI to fail on missing lockfile before merging.
