# SIMTHO-MCP 0.3.0

Meanings and roots from your own copy of SEDRA, suggestions that connect CAL and SEDRA, and a fix for searches that failed. 21 tools; the 20 tools of 0.2.0 keep their names and inputs.

## Fixed

- **Some searches failed with `invalid_response`** when an example stood next to a sentence boundary, for example ܡܘܣܝܩܪܘܬܐ. The boundary now appears in the example as `strc`.
- **Periods and some names could not be used as filters.** Values such as `12th c.`, `Prose/Poetry` and `Draguet, René` now work in `simtho_search`, `simtho_list_documents` and `simtho_metadata_values`. The last one also gave a wrong zero for values that begin with a digit.

## New

- **Meanings, roots and etymologies from a local SEDRA release.** `sedra_local_search` finds entries by meaning (`mode: "meaning"`) and searches roots (`kind: "root"`). Results gain `details` with meanings, their sources and the names of grammatical codes, and `missing_tables`. If you downloaded only some files for 0.2.0, add the others from the same release.
- **`sedra_match_cal_entry`** suggests SEDRA entries for a CAL entry and says why. In a check of 150 pairs, 56 of 58 strong suggestions were right. See [how good are the suggestions](https://github.com/alexsosn/SIMTHO-MCP/blob/v0.3.0/docs/interoperability.md#how-good-are-the-suggestions).
- **A table of 493 candidate pairs** of CAL and SEDRA entries, with the result of the check: [data](https://github.com/alexsosn/SIMTHO-MCP/blob/v0.3.0/data/README.md).
- **New documentation** for first-time users.

## Install

    uvx simtho-mcp@0.3.0 --version

See [installation](https://github.com/alexsosn/SIMTHO-MCP/blob/v0.3.0/docs/installation.md). Prebuilt for Linux x86_64, macOS (Apple Silicon and Intel) and Windows x86_64. The macOS builds are not signed or notarized.

## Limits

- With all tables, a local SEDRA release needs about 230 MB of memory.
- The live `root` and `definitions` routes of SEDRA are not used.
- SEDRA data is CC BY-NC 4.0, edited by George A. Kiraz and James Bennett, Beth Mardutho: The Syriac Institute. The program contains no SEDRA, CAL or SIMTHO data.
