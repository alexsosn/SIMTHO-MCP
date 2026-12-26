# Reading the results

SIMTHO-MCP passes on what SIMTHO and SEDRA report. It does not correct them, choose between readings or fill gaps. This page explains what the answers mean.

## Totals and examples

An answer gives the total that SIMTHO reports and one page of examples, at most 20. The assistant has seen only that page unless it asked for more.

A total counts occurrences in the corpus, not separate works or independent witnesses. The same text can appear in more than one edition. SIMTHO-MCP points out possible duplicates among the examples but does not remove them. A query with a gap between words can also count one place twice; `overlapping_hits` lists the examples on the page that begin at the same word.

## When nothing is found

- **A total of zero** means that this spelling, with this type of search, does not occur in this version of the corpus. Try another spelling, the lemma, or a search that ignores vowel signs.
- **An empty later page** only means that there are no more examples.
- **An error** (no connection, a pause, a refusal) says nothing about the word.

None of these shows that a word is absent from Syriac literature.

## Types of search

| Type | What it finds |
| --- | --- |
| `word` | The exact spelling, as printed in the edition |
| `reduced_word` | The same letters, ignoring vowel signs and other marks. Type the word without marks |
| `lemma` | The forms SIMTHO assigns to a dictionary form |
| `phrase`, `reduced_phrase` | Words next to each other, exact or without marks |

Lemma, reduced and part-of-speech searches work only in the current corpus, SIMTHO 1.0.

## Lemmas and parts of speech

SIMTHO assigns lemmas and parts of speech to its words. How it does this for words with the same spelling is not documented, and it can miss forms. Treat a lemma count as a starting point and read the examples. See [what is known about the lemmas](lemma-semantics.md).

## References

- **Edition.** SIMTHO's description of the author, work, editor and printed edition. Fields can be missing, contain a placeholder or contradict each other, and SIMTHO-MCP marks these.
- **Image links** open the scanned line in the edition, where SIMTHO has one. The number in the link is a scan number, not the printed page.
- **Position.** The number of the word within one version of the corpus. It is valid only together with that version and means nothing in another.

## Statistics

Neighbours are ranked by SIMTHO's own measures (T-score and MI). MI favours rare words. Comparing corpus versions shows how they differ, but the versions share most of their texts, so they are not independent samples.

## How to cite

Keep these for every result you use:

- the corpus and version, for example SIMTHO 1.0 (`simthoV4`)
- the search: type, spelling and any filters
- the author, work and printed edition, checked against the edition itself
- the date of the search. SIMTHO-MCP gives it as `retrieved_at`
- for SEDRA: the word, lexeme or root ID, and the release if you use a local copy

Cite the software separately, with its [DOI](https://doi.org/10.5281/zenodo.25633023) and the version you used.
