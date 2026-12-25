# Working with CAL-MCP

[CAL-MCP](https://github.com/alexsosn/CAL-MCP) gives your assistant the Comprehensive Aramaic Lexicon (CAL). Add it next to SIMTHO-MCP, version 0.5.1 or newer, and you can move between the two in one conversation:

- "Find ܐܣܛܠܐ in SIMTHO, then show me what CAL says about this word."
- "Take CAL's entry for *mlk* 'king' and find examples in Syriac literature."
- "Which SEDRA entries could match this CAL entry? Show the meanings from both."

The assistant converts the spelling, because CAL writes Aramaic in its own Roman letters. Only the last question needs more: [your own copy of SEDRA](sedra.md#look-up-words-without-the-internet).

**A matching spelling is a suggestion, not proof.** Different words can be spelled alike: about one in five SEDRA entries shares its consonants with another. Compare the meaning and the part of speech before you treat a CAL entry and a SEDRA entry as the same word. Report counts from CAL and SIMTHO separately, because the two include some of the same works.

## How good are the suggestions?

`sedra_match_cal_entry` compares a CAL entry with SEDRA and marks each suggestion as strong or weak.

- **Strong:** the consonants of a CAL headword and a SEDRA entry are the same, their English meanings share a word, and the parts of speech do not disagree.
- **Weak:** the consonants are the same, but the meanings share no word or the parts of speech disagree.

We compared the meanings of 150 suggestions, chosen at random from those with an English meaning in both dictionaries:

| Suggestion | Same word |
| --- | --- |
| Strong | 56 of 58 (97%) |
| Weak | 29 of 92 (32%) |

So a strong suggestion is usually right, and a weak one needs your judgement. A weak one can still be right when the dictionaries use different words, such as "incitation" and "provocation", or when one has a plural that the comparison does not recognise ("horses" and "horse"). Without SEDRA's tables of meanings and languages, every suggestion is weak. The rule also misses entries: of the SEDRA entries with an English meaning under the same first letters, fewer than a third had any CAL entry with the same consonants. Names, Greek words and derived verb forms are often missing or filed differently.

The meanings were compared by an AI assistant (Claude), not by a Syriac scholar. All [493 suggestions from the sample](https://github.com/alexsosn/SIMTHO-MCP/blob/main/data/README.md) are published with the result of the check, so that you can correct them.

The rest of this page is for developers.

## Status

2026-12-25: the parts marked **done** are in SIMTHO-MCP 0.3.0. The rest is a proposal and needs agreement in both repositories.

**Goal.** A researcher can start in CAL, SEDRA or SIMTHO and carry a word, a dictionary entry or a passage into the other two, always seeing which source said what.

## Decision

Keep two independent servers. The assistant calls both and passes values between them. The servers share a small data contract, not code, a database or a network connection.

| Alternative | Why not |
| --- | --- |
| One merged server | Two languages, two release cycles, and two providers with different access rules in one process |
| One server calls the other | Hides requests from the user, mixes the providers' rate limits, and one failure breaks both |
| A shared dictionary database | CAL allows no mirroring; SEDRA's licence is non-commercial; the links would look like facts neither source states |

## The bridge

SEDRA V stores its own CAL-code transliteration of roots, lexemes and word forms (`transliteration_cal`). SEDRA sits between the two servers: SIMTHO texts are in Syriac script, CAL keys are in CAL code, and SEDRA rows have both.

```mermaid
flowchart LR
  CAL["CAL-MCP: lemma keys, texts"] <-->|CAL code| SEDRA["SIMTHO-MCP: SEDRA words and lexemes"]
  SEDRA <-->|Syriac Unicode| SIMTHO["SIMTHO-MCP: corpus"]
  CAL <-->|"cal_convert_script"| SIMTHO
```

- **From a SIMTHO word to CAL.** `cal_convert_script(value, target="cal_code")`, then `cal_lexicon_lookup`. The converter reports each sign it leaves out, such as East Syriac vowels.
- **From a CAL key to SIMTHO.** Take the headword, not the key: CAL often files a noun under its absolute form (`mlk N`), while Syriac dictionaries use the emphatic (`ܡܠܟܐ`). Convert it with `target="syriac"` and search SIMTHO with `kind="reduced_word"` or `"lemma"`.
- **From a CAL entry to SEDRA.** `sedra_match_cal_entry` with the fields of the entry. It makes no request. `sedra_local_search(mode="cal_code")` finds one spelling: use the CAL headword's consonants, not the lemma key.

### Measured on SEDRA 5.0, 2026-12-25

- **SEDRA's code is CAL's code, consonants only.** For 35,499 of 35,892 lexemes (98.9%) and 64,557 of 65,000 words (99.3%) it equals what `cal_convert_script` makes of the Syriac spelling.
- **SEDRA drops some rare letters without notice.** For example `ܡܐܜܠܘܢ` is `m)lwn`, without its ܜ. In 341 lexemes the code has fewer letters than the Syriac, because of ܜ, ܖ or ܧ. Do not link those by CAL code.
- **One spelling often covers several lexemes.** 21% of lexemes share their code with another.
- **Headwords match, keys may not.** Six Syriac words were looked up in CAL. CAL found four of them, with six entries. For all five noun entries the emphatic headword matched SEDRA lexemes. The key failed for one: `mdynh N` matches nothing, its headword `mdyntˀ` matches two lexemes. For the one verb, CAL's headword is the root in capitals (`KTB`), so use the key's consonants.
- CAL found no entry for the emphatic forms `ܩܕܝܫܐ` and `ܡܠܬܐ`, so a miss from SEDRA to CAL does not show that CAL lacks the word.

**The sample, 2026-12-25.** 40 three-letter beginnings were drawn at random from SEDRA entries with an English meaning (seed 20261225), and one CAL browse page was read for each, ten seconds apart. 38 pages, two of them empty, gave 553 CAL entries, of which 331 share their consonants with 355 SEDRA lexemes, in 493 pairs. Two pages could not be read because of an error in CAL-MCP 0.5.2. The check drew 150 pairs from the 372 with an English meaning in SEDRA that were known then.

- The rule was fixed before the check, and 56 of its 59 strong pairs were right (95%; 95% interval 86–98%). The released rule also counts CAL's verbal nouns (`v.n.`) as nouns. That made one wrong pair weak: 56 of 58.
- Equal consonants alone were right for 85 of 150 pairs (57%).
- 6 pairs were related words, such as a verb and its noun, and 6 could not be decided. Both count as not the same.
- An independent review before the release found that roots with aleph or ayin, such as `ˀMR`, had been left out by mistake. That added 20 pairs. One more had been missing from the table because of a capital letter in its headword. The 16 of these with an English meaning were all checked: 4 are the same word, including the only strong one. They are in the table, but not in the figures above, because they were not drawn at random.
- The same review compared the 150 pairs again and agreed with every pair marked as the same word. Three others were changed from different to related or undecided.
- Only 6 of the 150 pairs had a CAL verb. That is too few to say anything about verbs.
- Pairs found only through the headword were right more often (56 of 73) than pairs whose lemma key also matched (29 of 77). Short absolute forms are often homographs.

Script conversion stays in CAL-MCP. `sedra_match_cal_entry` only maps the consonants of CAL headwords to CAL code. Do not write a second converter in Rust.

## Contract, version 1

1. **Structured results.** Every JSON result is MCP structured content, with the same JSON as text for older hosts. **Done** here; CAL-MCP already does this.
2. **Provenance.** Every retrieved result has `provenance.source`, `source_url` and `retrieved_at` (UTC). `source_url` is null when there is no page that shows the same result. A local SEDRA result has `release` instead of a retrieval time. **Done** here; CAL-MCP already does this.
3. **Text.** Syriac Unicode is the exchange form, kept exactly as the source wrote it. A form without marks is a separate value, never a replacement.
4. **Identifiers carry their namespace.** These are never interchangeable:

   | Namespace | Example | Meaning |
   | --- | --- | --- |
   | `cal.lemma` | `mlk N` | CAL lemma key, copied exactly |
   | `cal.token` | `620570101` + word `1` | CAL coordinate and zero-based word index |
   | `sedra.lexeme`, `sedra.word` | `7` | SEDRA ID |
   | `simtho.token` | `simthoV4` + `42` + length `1` | position in one corpus version |

5. **Links are claims with evidence.** A link has `from`, `to`, `relation`, `evidence` and `status`:

   ```json
   {
     "from": {"ns": "cal.lemma", "id": "mlk N"},
     "to": {"ns": "sedra.lexeme", "id": "7"},
     "relation": "same_spelling",
     "evidence": ["same_consonants", "shared_meaning_word"],
     "status": "candidate"
   }
   ```

   A tool may add fields. `sedra_match_cal_entry` adds `strength`, `conflicts`, `shared_words` and `lexeme`.

   Neither server marks a link as confirmed. Same spelling does not mean same lexeme: homographs share it. CAL's part of speech and gloss, and the meanings from `sedra_get_lexeme`, can narrow the candidates, and a person decides. Links are not followed transitively.
6. **Counts are not added together.** CAL and SIMTHO include some of the same works. A CAL count, a SIMTHO count and a SEDRA entry are reported separately, each with its scope.
7. **Errors.** CAL-MCP returns `{"error": {"kind", "retryable", "upstream_reached", …}}`; this server returns `{"error": "<code>", "message"}`. Adopting CAL-MCP's form breaks existing clients, so it waits for a later release and will be named in its notes.

## Request limits

Each server keeps its own limits, and neither relaxes them for the other. SIMTHO and SEDRA share one gate: six starts a minute, stopping on refusal. CAL-MCP follows CAL's policy. A workflow over several words should use local steps first: conversion, then the local SEDRA release, then one selected live search.

## Order of work

| Step | Repository | State |
| --- | --- | --- |
| Structured results and provenance | SIMTHO-MCP | done |
| Local SEDRA release with CAL-code search (#49) | SIMTHO-MCP | done, checked on release 5.0 |
| Offline check of both servers together (`scripts/interop_check.py`) | SIMTHO-MCP | done |
| Error form (contract 7) | SIMTHO-MCP | later release |
| Meanings, roots and etymologies from a local release (#50) | SIMTHO-MCP | done |
| `links` from a CAL entry to SEDRA (`sedra_match_cal_entry`) | SIMTHO-MCP | done |
| `lemma_relations` in the same form | CAL-MCP | planned for 0.6.0 |
| A research skill with the three routes above | Agora | after both releases |

## Still open

- **Verbs.** The sample has too few. SEDRA gives derived stems their own entries, while CAL keeps them under one root.
- **A check by a Syriac scholar** of the published pairs.
- **More pairs.** The table grows only through small samples like this one. Neither lexicon is copied in bulk.
