# Bibliographic metadata discovery

Kristian Heal's SIMTHO quick-start guide (2024-10-22) documents the information button next to a concordance result: https://studiasyriaca.org/2024/10/22/simtho-quick-start-guide/.

The official Sketch Engine OpenAPI specification (updated 2026-11-12) describes GET /search/fullref with corpname and pos, where pos is the first KWIC token position. Its generic response has Refs [{name,id,val}], optional corpus-specific keys, versions and a request echo. Source: https://www.sketchengine.eu/apidoc/openapi.yaml . The configuration manual documents FULLREF as the list of attributes shown when opening a concordance reference: https://www.sketchengine.eu/documentation/corpus-configuration-file-all-features/.

Candidate SIMTHO route: GET /bonito-free/run.cgi/fullref?corpname=simthoV4&pos=4571901 (position from the maintainer's earlier Nars:Hom result). This is a hypothesis from the generic API and established SIMTHO base path, not a captured request. One explicitly initiated read-only diagnostic will verify the shape; no enumeration or fallback probing. The generic Rust decoder is deliberately not exposed via MCP yet. It preserves field IDs, labels and values and requires echoed corpus/position and an unambiguous matching doc.id. Adjust only after evidence.

Fullref is per occurrence, not necessarily a document catalogue. In particular, different positions may have different page/line values; do not cache those at doc.id granularity. Treat author, work, edition and page as provider-reported metadata, not independent verification. Never derive missing values from filenames or fill them using model guesses.

No public standalone SIMTHO bibliography with a verified mapping to doc.id was located. External catalogues may help independent bibliographic verification but must not be joined on title similarity alone.
