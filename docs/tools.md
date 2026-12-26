# Tool reference

Your assistant chooses tools and options for you. Use this page to see what is possible, or to ask for a particular option.

[Search](#search) · [One example](#one-example) · [Counts and neighbours](#counts-and-neighbours) · [Works and versions](#works-and-versions) · [SEDRA](#sedra) · [State](#state) · [Results](#results)

Not every combination of options has been tried on the live corpus. The [option table](feature-parity.md) shows which have.

Names of authors, works and periods must be written as SIMTHO writes them, for example `12th c.` or `Draguet, René`.

## Search

### `simtho_search`

Finds a word, lemma or phrase. The main options:

| Option | Meaning |
| --- | --- |
| `text` | What to search for, in Syriac script |
| `kind` | `word`, `reduced_word`, `lemma`, `phrase` or `reduced_phrase`; see [types of search](reading-results.md#types-of-search). Without it, SIMTHO's own basic search is used |
| `page`, `page_size` | Which page, and how many examples: 5 by default, at most 20 |
| `metadata_filters` | Up to three conditions on the work, all of which must hold, for example `[{"field":"document_id","value":"Nars:Hom"}]`. Needs `kind` |
| `corpus` | `simthoV4` (SIMTHO 1.0, the default), `simthoV3b` or `simthoV2`. The older versions only have exact words and phrases |

`reduced_word` and `reduced_phrase` need text without marks. SIMTHO-MCP never removes marks for you.

Display and order:

- `include_lexical_attributes` shows SIMTHO's spelling, reduced spelling and lemma for each word, and `include_pos` adds the part of speech. These are the corpus's own annotations, unchecked.
- `left_context` sets the width of the text before the match and `right_context` after it, 1 to 50. The unit is SIMTHO's own, not a count of words; a larger number shows more text.
- `sort_right_word` sorts all results by the following word.
- `next_word_filter` or `previous_word_filter` keeps results beside a given word, for example `{"word":"ܦ","exclude":false}`. With `exclude: true` it drops them. "Next" and "previous" follow the reading order. Use one of the two; only `next_word_filter` can be combined with sorting.
- `export_tsv` adds the same page as a tab-separated table whose cells are JSON.
- `include_segments` adds SIMTHO's own lists of words for each example (`Left`, `Kwic`, `Right`), with marks such as sentence boundaries. They repeat the text and make the answer about a third longer, so they are left out unless you ask, or ask for `include_lexical_attributes` or `include_pos`.

Sorting and the neighbour filters work only in SIMTHO 1.0, with `kind` set and without the other display options.

### `simtho_search_cql`

Searches with a query in CQL, the query language of SIMTHO's advanced search, given as `cql`. For example, `[lemma="ܐܣܛܠܐ"]`. It has the options above except `text` and `kind`. A broad query is a heavy load on SIMTHO even when it shows few results, so keep queries selective.

To search only one period, author, genre, title, translation or work, add `metadata_filters`, for example `[{"field":"period","value":"4th c."}]`. This works after a plain sequence of words, with gaps such as `[]{0,2}` and alternatives in parentheses. For any other query, write the condition yourself at the end of the CQL, with a backslash before each point:

```
[lemma="ܡܠܟܐ"] within <doc Period="4th c\." />
```

With a gap, SIMTHO can count one place more than once. `overlapping_hits` lists the examples on the page that begin at the same word.

### `simtho_preview_query`

Shows the CQL query for a `kind` and `text` without running it.

## One example

Both tools take values from a search result (`source_locators`). A position is valid only in the corpus version it came from.

- **`simtho_hit_metadata`** gives SIMTHO's description of the source: author, work, editor, edition and more. Needs `corpus`, `token_position` and `document_id`. Each bibliographic field is marked `reported`, `absent`, `placeholder_like` or `conflicting`.
- **`simtho_get_context`** gives a wider passage: `left_tokens` before the example and `right_tokens` after it, 25 by default and at most 50. Needs `corpus`, `token_position` and `hit_length`. The passage can cross into another document.

## Counts and neighbours

- **`simtho_frequency`** counts the results of a CQL query by one to three `attributes`: `word`, `lemma`, `reduced_word`, `document_id`, `author`, `period`, `translation`, `genre` or `meter`. At most 50 rows a page. With `attributes: ["word"]`, `context` can be `previous_word` or `next_word` to count the neighbouring word, and `sort` can be `first_value`. [More](frequency.md)
- **`simtho_collocations`** ranks the words near the results of a CQL query. `left` (before the match) and `right` (after it) set the window (0 to 5 words), `attribute` chooses `word`, `reduced_word` or `lemma`, and `sort` chooses `cooccurrence`, `t_score` or `mi`. `min_cooccurrence` and `min_corpus_frequency` leave out rare ones. At most 50 rows. SIMTHO does not say how many rows there are in all.
- **`simtho_wordlist`** lists spellings or lemmas by frequency. `pattern` is a Syriac word, with `.*` at the beginning or end for any letters, for example `ܐܣܛܠ.*`. `min_frequency` and `max_frequency` narrow the list, and `include_nonwords` adds punctuation and the like. At most 50 rows a page. [More](wordlist.md)
- **`simtho_keywords`** compares how often words occur in two versions of the corpus (`corpus` and `reference_corpus`) for one `pattern`. The versions overlap, so they are not independent samples.

## Works and versions

- **`simtho_list_documents`** finds works by `document_id`, `author`, `working_title`, `genre` or `period` (`field` and `value`). With `prefix` set to true, the value is the beginning of the name. At most 5 a page. A work can appear more than once.
- **`simtho_metadata_values`** lists the values of one field and how often SIMTHO reports them, for example all authors that begin with "Nars" (`prefix` set to true). Besides the fields above it knows `epoch`, `denomination`, `translation`, `medium`, `document_type`, `editor` and `translator`. It does not say which work belongs to which author.
- **`simtho_list_corpora`** lists the versions of the corpus with their sizes, and **`simtho_live_corpus_info`** shows what one version can be searched by.
- **`simtho_corpus_info`** gives a stored description of SIMTHO 1.0, without a request.

## SEDRA

[Using SEDRA](sedra.md) explains when to use which.

- **`sedra_lookup_word`** takes one Syriac word, with or without vowels, or a SEDRA word ID, as `query`. It returns every matching word form with meanings and grammar.
- **`sedra_get_lexeme`** takes a `lexeme_id` from such a result and returns the whole dictionary entry.
- **`sedra_get_root`** takes a `root_id`, for example from the `root` of such an entry, and returns the root with links to all its entries. The number in each link is a `lexeme_id`.
- **`sedra_local_search`** searches your own copy, with `kind` (`word`, `lexeme` or `root`) and `mode`:

  | `mode` | Matches | Example |
  | --- | --- | --- |
  | `exact` | SEDRA's spelling, with or without vowels | `ܡܠܟܐ` |
  | `provider_key` | SEDRA's letters-only key (`word` only) | `ܡܠܟܐ` |
  | `cal_code` | SEDRA's spelling in CAL code, consonants only; see [working with CAL-MCP](interoperability.md) | `mlk)` |
  | `meaning` | Whole words of a meaning, in any language (`lexeme` only) | `robe` |

  Spaces at the edges are ignored and nothing else is changed. `limit` is 5 by default and at most 50; `offset` skips rows.
- **`sedra_local_get`** returns one row of your copy by `kind` and `id`.
- **`sedra_match_cal_entry`** suggests entries of your copy for one CAL entry. Give it `lemma_key`, all `headwords`, `part_of_speech` and `gloss` as CAL-MCP returned them. Headwords it cannot read, such as two forms joined by `/`, are listed in `ignored_headwords`. Each suggestion is `strong` or `weak` and names its `evidence`; see [how good they are](interoperability.md#how-good-are-the-suggestions).

In local results, `records` or `record` is SEDRA's row, unchanged. `details` adds the names of its codes, the meanings with their source, the root and the etymologies. `missing_tables` lists the SEDRA files your folder does not have.

SEDRA's entries are passed on unchanged, in SEDRA's order. An empty answer means that SEDRA returned nothing for that spelling.

## State

- **`simtho_status`** says whether searches are allowed (`--live`).
- **`simtho_live_status`** says whether a request can be sent now: `offline`, `ready`, `busy`, `cooldown` (with the time left in `remaining_ms`) or `stopped` after a refusal. It sends no request and does not check that SIMTHO is available.

## Results

Every retrieved result has `provenance`: the source, the time of retrieval in UTC and a link when a page shows the same result. A result from a local copy of SEDRA names the release instead of a time.

Search results also have:

- `before`, `match` and `after` in each example: the text in reading order. Quote these. SIMTHO's own `Left` and `Right` (see `include_segments`) name sides of the page, so in Syriac `Left` holds the words after the match. If SIMTHO reports no direction, the three fields are missing and `Left`, `Kwic` and `Right` are always given
- `overlapping_hits`: examples on this page that begin at the same word, by their numbers in the list. Nothing is removed
- `source_locators`: for each example, the corpus, document, position and image links
- `result_coverage`: whether you have all results, a part, or it is unknown
- `page_navigation`: the next page, if there is one
- `strc` in `Left`, `Kwic` or `Right`: a mark such as `</s><s>` where SIMTHO has a sentence boundary
- `reported_zero`: true only if SIMTHO itself reported zero
- `query_url`: a link that opens the query in SIMTHO. It does not repeat sorting or neighbour filters. A lemma search with three filters gave the same 30 examples in a browser (2026-12-26)

A tool that takes arguments refuses a name it does not know and lists the accepted ones. This message, and the one for a value of the wrong kind, is plain text without an `error` code.

Any other failed call returns `error`, a short code, and `message`. A failure is never evidence that a word does not occur. [Installation and troubleshooting](installation.md#if-something-does-not-work) explains the common codes.
