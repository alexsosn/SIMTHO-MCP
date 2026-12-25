# Frequency tables

Observed deployment route POST /bonito-free/run.cgi/freqml. One [diagnostic](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47074826989) returned HTTP 200 application/json for a document-restricted exact word query grouped by doc.id and word. The count 5 agreed with the separately observed CQL concordance.

Observed top-level Blocks array contained one block: Head (grouping columns followed by a metric column), total (reported number of rows), totalfrq, Items (rows). Each row has Word [{n: grouping value}], frq, rel, reltt, norm, poc, fpm and UI/filter fields. Request echoed concordance_query, corpname, grouping attributes and context, page, limit and flags. The response includes concsize, fullsize, lastpage, paging, wllimit, but no observed finished flag. Relative metric semantics are not independently validated; retain provider values. Filter expressions are not exposed or executed.

The Rust decoder requires a matching request echo, exactly one block, matching grouping header order, row width and bounds; checks count consistency with block totals. Coverage relates only to the reported rows. AllReportedRowsReturned requires first page, one reported last page, explicit zero wordlist limit, matching sum and count and matching known concordance/fullsize. It does not assert backend completion or unique attestations. Missing metrics remain null. Additional modes may fail closed until independently verified.

MCP example: simtho_frequency with cql = selective CQL, attributes = ["document_id", "word"], limit = 5, page = 1. Grouping attribute enum also accepts word, lemma, reduced_word, author, period, translation, genre and meter. Verified grouping combinations include doc.id/word, genre, and genre/meter/word; see live-validation.md for exact evidence. Maximum 50 rows, 64 KiB response, one explicit page, shared request gate. No corpus-wide queries, automated enumeration or retry. Ordinary CI is synthetic and never accesses the corpus. Both direct HTTP and the Rust MCP handler have now been independently verified for the same selective doc.id/word query. [MCP validation 47078975849](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47078975849) returned totalfrq=5, concsize=5, one row, row sum=5, all_reported_rows_returned in 0.395 s. All 49 tests and stdio smoke passed on dc3e090.

## What the relative figures mean

Recomputed from a live table on 2026-12-25 (lemma ܐܣܛܠܐ by genre: 848 occurrences, 365 of them in prose; corpus size 26,748,277):

| Field | Meaning | Prose |
| --- | --- | --- |
| `frq` | occurrences in the group | 365 |
| `poc` | percent of all occurrences: `frq` / 848 | 43.04 |
| `fpm` | per million tokens of the whole corpus | 13.65 |
| `norm` | tokens in the group | 16,608,511 |
| `reltt` | per million tokens of the group: `frq` / `norm` | 21.98 |
| `rel` | `reltt` as a percent of the frequency in the whole corpus; above 100 is more than average | 69.32 |

`norm`, `reltt` and `rel` are 0 when a table is grouped by a word attribute. There 0 means "not calculated". Compare groups with `reltt` or `rel`, not with `fpm`, which favours large groups.

## Logical neighboring positions

For V4 with a single word grouping, `context` accepts `previous_word` (`-1<0`), `next_word` (`1>0`), or default `kwic` (`NaN0`). `sort` accepts `frequency` or `first_value`. Use logical reading order rather than visual left/right in RTL. Example:

```json
{"cql":"[word=\"ܕܪܕ\"] within <doc id=\"Nars:Hom\"/>","attributes":["word"],"context":"next_word","sort":"frequency","limit":5}
```

[Verified MCP run 47328411711](https://github.com/alexsosn/SIMTHO-MCP/actions/runs/47328411711) confirms the next and previous count distributions, and alternate sort with the same next-word mapping. Other position, grouping and sorting combinations are not independently validated. This is a bounded server-side table, not a local count from a single concordance page. All reported rows returned does not prove exhaustiveness across literature or independent backend completion. Relative statistics and boundaries retain provider semantics.
