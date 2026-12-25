# SIMTHO-MCP 0.2.0

Adds the SEDRA Syriac lexicon and makes results easier to use together with [CAL-MCP](https://github.com/alexsosn/CAL-MCP). 20 tools; the 15 tools of 0.1.0 keep their names, inputs and fields.

## New

- **SEDRA, live.** `sedra_lookup_word` and `sedra_get_lexeme` ask the public SEDRA API. They need `--live` and share the limit of six requests a minute with SIMTHO.
- **SEDRA, local.** Start the server with `--sedra-data FOLDER`, where the folder holds a [SEDRA release](https://sedra.bethmardutho.org/pages/downloads.html) you downloaded. `sedra_local_search` and `sedra_local_get` then work without the network. The server checks the files against the release's own list first.
- **SEDRA by CAL code.** `sedra_local_search` with `mode: "cal_code"` finds the entries whose spelling matches a CAL headword. A match is a candidate, not proof that the two entries are the same word. See [working with CAL-MCP](https://github.com/alexsosn/SIMTHO-MCP/blob/v0.2.0/docs/interoperability.md).
- **`simtho_live_status`** shows the local request limit without making a request.

## Changed

- JSON results are also returned as MCP structured content. The text is the same JSON as before, with `provenance` added to retrieved results: the source, its URL when there is one, and the time of retrieval in UTC.

## Install

    uvx simtho-mcp@0.2.0 --version

See [installation](https://github.com/alexsosn/SIMTHO-MCP/blob/v0.2.0/docs/installation.md). Prebuilt for Linux x86_64, macOS (Apple Silicon and Intel) and Windows x86_64. The macOS builds are not signed or notarized.

## Limits

- The local lookups cover words and lexemes. Glosses, roots and etymologies in a local release are not read.
- SEDRA data is CC BY-NC 4.0, edited by George A. Kiraz and James Bennett, Beth Mardutho: The Syriac Institute. No SEDRA or SIMTHO data is included.
- The limits of [0.1.0](https://github.com/alexsosn/SIMTHO-MCP/blob/v0.2.0/docs/release-notes-0.1.0.md) on live access and on lemma annotations still apply.
