# SIMTHO-MCP 0.4.0

Examples now come in reading order, and a misspelled option is no longer ignored. 21 tools; their names and options are those of 0.3.0.

## Fixed

- **The words around a match were easy to quote in the wrong order.** SIMTHO names the sides of the page, so in Syriac its `Left` holds the words *after* the match. Each example now also has `before`, `match` and `after`: plain text in reading order. Quote these. (They are missing if SIMTHO does not report the direction of the text.) `Left`, `Kwic` and `Right` are still there, unchanged. If you quoted examples from an earlier version, check the order of the words. ([#61](https://github.com/alexsosn/SIMTHO-MCP/issues/61))
- **An unknown option was silently ignored.** For example, `limit` on `simtho_search_cql` had no effect, because the option is called `page_size`. A tool that takes options now refuses a name it does not know and lists the accepted ones. ([#62](https://github.com/alexsosn/SIMTHO-MCP/issues/62))
- The descriptions of `left_context` and `right_context` and of the collocation window now say which side comes before the match.

## New

- The tab-separated table from `export_tsv` has three more columns at the end: `before`, `match` and `after`.

## Install

    uvx simtho-mcp@0.4.0 --version

To upgrade, change the version number in your assistant's settings and restart it. See [installation](https://github.com/alexsosn/SIMTHO-MCP/blob/v0.4.0/docs/installation.md). Prebuilt for Linux x86_64, macOS (Apple Silicon and Intel) and Windows x86_64. The macOS builds are not signed or notarized.

## If you call the server from your own program

A call with an option the tool does not have used to succeed and now fails. Remove such options.
