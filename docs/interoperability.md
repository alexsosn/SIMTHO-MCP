# Working with CAL-MCP

Status, 2026-12-25: the parts marked **done** are in SIMTHO-MCP 0.2.0. The rest is a proposal and needs agreement in both repositories. Use CAL-MCP 0.5.1 or newer: older converters leave out Syriac vowels.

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
- **Between CAL and SEDRA.** `sedra_local_search(mode="cal_code")` with the CAL headword's consonants, not the lemma key. It makes no request.

### Measured on SEDRA 5.0, 2026-12-25

- **SEDRA's code is CAL's code, consonants only.** For 35,499 of 35,892 lexemes (98.9%) and 64,557 of 65,000 words (99.3%) it equals what `cal_convert_script` makes of the Syriac spelling.
- **SEDRA drops some rare letters without notice.** For example `ܡܐܜܠܘܢ` is `m)lwn`, without its ܜ. In 341 lexemes the code has fewer letters than the Syriac, because of ܜ, ܖ or ܧ. Do not link those by CAL code.
- **One spelling often covers several lexemes.** 21% of lexemes share their code with another.
- **Headwords match, keys may not.** Six Syriac words were looked up in CAL. CAL found four of them, with six entries. For all five noun entries the emphatic headword matched SEDRA lexemes. The key failed for one: `mdynh N` matches nothing, its headword `mdyntˀ` matches two lexemes. For the one verb, CAL's headword is the root in capitals (`KTB`), so use the key's consonants.
- CAL found no entry for the emphatic forms `ܩܕܝܫܐ` and `ܡܠܬܐ`, so a miss from SEDRA to CAL does not show that CAL lacks the word.

Script conversion stays in CAL-MCP. Do not write a second converter in Rust.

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
     "from": {"ns": "sedra.lexeme", "id": "7"},
     "to": {"ns": "cal.lemma", "id": "mlk N"},
     "relation": "same_spelling",
     "evidence": ["sedra.transliteration_cal", "cal.headword"],
     "status": "candidate"
   }
   ```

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
| Namespaced identifiers and `links` in lookup results | both | after agreement; CAL-MCP 0.6.0 already plans `lemma_relations`, which should use this form |
| A research skill with the three routes above | Agora | after both releases |

## Open questions

- How often does the headword rule hold? Six words are too few to propose automatic candidates.
- Would CAL and Beth Mardutho welcome a published table of candidate links? That needs both providers' agreement.
