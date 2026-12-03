# Corpus discovery and identity (issue #23)

Observed public routes: GET corpora?format=json and GET corp_info?corpname=simthoV4&format=json. [Evidence](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47178254627). Published version mapping and confirmed IDs:

| ID | Version | Tokens | Words | Documents |
|---|---|---:|---:|---:|
| simthoV2 | 0.2 | 16,060,142 | 13,080,848 | 601 |
| simthoV3b | 0.3b | 17,843,070 | 16,811,554 | 1,211 |
| simthoV4 | 1.0 | 26,748,277 | 25,150,584 | 1,677 |

MCP list and info tools distinguish provider-reported metadata from verified retrieval modes. Known corpus identifiers form a typed enum; an unexpected ID in the listing can be reported but is not selectable. Schema inspection is permitted for the three observed IDs. Response caps 128 KiB, bounded list and schema field counts, exact request echo, unique IDs and attribute names; counts accept decimal strings or integers without conflating units. No traversal of arbitrary links or downloading documents.

Next slice: carry CorpusId through all requests, response identity and locators, preserve v1.0 as default, verify each legacy corpus with one small concordance and schema check. Require explicit corpus identity when following a legacy hit; position identity cannot be inferred. No silent fallback, no cross-version position reuse. Existing retrieval is still v1.0-only. POS tagset, coverage and semantics are open questions, not established by an id_range of 14. All three listing rows report zero aligned corpora; do not implement parallel concordance on that evidence alone.

## Schema comparison and identity propagation

MCP diagnostic 47179123367 verified list and info for all three corpora. V2 and V3b expose only word, V4 exposes word/lc/lemma/pos. V2 17 structures and 26 doc fields, V3b 25 and 27, V4 26 and 27. All list no alignment and no subcorpora. Request and response identities now propagate through search, frequency, metadata, context and wordlist; locators carry corpus. Legacy typed normalized modes are rejected; expert CQL is not parsed. At this stage legacy retrieval remained candidate until live checks. No change to default V4.

## Legacy exact word and source metadata verification

[Run 47182688965](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47182688965) verified four paced calls through the MCP server (58d3363): exact word ܕܪܕ in V3b returned 20 reported hits, first document CaveTreas, position 869951, 0.449 s; corresponding fullref returned 53 fields in 0.389 s. V2 returned 12 hits, first document Ps-Dion:ChronZuq, position 1572036, 0.362 s; fullref returned 46 fields in 0.374 s. Corpus identity and locators matched in both. The corpus list's retrieval_verified flag means at least concordance and hit metadata have been tested, not every possible mode. Context, frequency, phrase and wordlist legacy variants remain unverified. No new corpus-wide extraction.
