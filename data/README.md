# Candidate links between CAL and SEDRA

`cal-sedra-links.tsv` lists 493 pairs of an entry in the [Comprehensive Aramaic Lexicon](https://cal.huc.edu/) (CAL) and an entry in [SEDRA](https://sedra.bethmardutho.org/) that are written with the same consonants. They come from a random sample, not from the whole of either lexicon. [How the sample was made and what it shows](../docs/interoperability.md#how-good-are-the-suggestions).

**These are suggestions.** Only the pairs marked `same` were judged to be the same word, by an AI assistant that compared the English meanings, not by a Syriac scholar. 166 pairs were compared: 150 drawn at random and 16 added later. Corrections are welcome in [GitHub issues](https://github.com/alexsosn/SIMTHO-MCP/issues).

| Column | Content |
| --- | --- |
| `cal_lemma`, `cal_headwords` | CAL's lemma key and headwords |
| `sedra_lexeme`, `sedra_syriac` | SEDRA's lexeme ID and spelling |
| `strength` | `strong` or `weak` |
| `evidence`, `conflicts` | What agrees and what disagrees |
| `checked` | `same`, `related` (such as a verb and its noun), `different`, `unsure`, or empty if not checked |
| `cal_source`, `cal_retrieved` | The CAL page and the date it was read |

## Sources and license

- CAL: Comprehensive Aramaic Lexicon, Hebrew Union College, <https://cal.huc.edu/>, read on 2026-12-25.
- SEDRA: edited by George A. Kiraz and James Bennett, Beth Mardutho: The Syriac Institute, data release 5.0 (2026-10-24), [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/).

The SEDRA data here, and our own comparison, are under CC BY-NC 4.0, not under the MIT License of the program: credit the sources above and do not use them commercially. This license does not cover CAL's lemma keys and headwords. They are quoted to identify the entries, from 38 pages, and CAL's rights in them stay with CAL. The table has no definitions from either lexicon. It is not endorsed by CAL or Beth Mardutho.
