# SIMTHO-MCP 0.5.0

Shorter answers, filters for CQL searches, and a clear message when a request comes too early. 22 tools: the 21 of 0.4.0 and `sedra_get_root`. ([#63](https://github.com/alexsosn/SIMTHO-MCP/issues/63))

## New

- **`sedra_get_root`** opens a SEDRA root by its number and lists all its entries. ([#50](https://github.com/alexsosn/SIMTHO-MCP/issues/50))
- **`simtho_search_cql` takes `metadata_filters`**, like `simtho_search`: for example, only works of the 4th century. If the query is too complex for this, the message shows how to write the condition in CQL.
- **A request that comes too early says how long to wait**, in the message and in `retry_after_seconds`. Nothing is sent to SIMTHO in that case.
- **`overlapping_hits`** lists examples that begin at the same word. A query with a gap, such as `[]{0,2}`, can count one place more than once.
- `metadata_filters`, `simtho_metadata_values` and `simtho_list_documents` accept either `field` or `attribute` as the name of the option (one of them, not both). The published schema lists only the main name.

## Changed

- **Search answers are much shorter**, usually by a third or more. An example has `before`, `match` and `after`. SIMTHO's own lists of words (`Left`, `Kwic`, `Right`), which repeat this text, now come only with `include_segments: true`. They are still there if you ask for lemmas or parts of speech.

## Install

    uvx simtho-mcp@0.5.0 --version

To upgrade, change the version number in your assistant's settings and restart it. See [installation](https://github.com/alexsosn/SIMTHO-MCP/blob/v0.5.0/docs/installation.md). Prebuilt for Linux x86_64, macOS (Apple Silicon and Intel) and Windows x86_64. The macOS builds are not signed or notarized.

## If you call the server from your own program

If you read `Left`, `Kwic` or `Right` in search results, add `include_segments: true`.
