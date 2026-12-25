# Offline attestation benchmark harness

This directory contains a network-free planning, blinding and descriptive scoring tool. The Rust MCP server is unchanged. Python 3 standard library only; it calls no model and no corpus. A runner for a paid pilot is postponed (#19); its draft is on the branch `feature/attestation-benchmark`. Do not commit generated run data.

Source: [Matthias Benabdellah, 28 November 2026](https://etcbc.nl/bible/finding-attestations-in-syriac-literature-online-an-assessment-as-of-october-2026/). The article describes ten French questions, but does not publish their verbatim wording or the exact Ben Sira 51:11 stimulus. Our English reconstructions are exploratory, not a replication. Q02 is explicitly blocked, with no guessed text. Source-reported answers are not independently verified gold; all CAL/SIMTHO answerability fields are unassessed. Contact author for original prompts, grading grid and results. Ordinary small development pilots can proceed at the documented conservative request rate. Independently validate gold before a scored study.

## Plan

```sh
python3 benchmark/harness.py plan \
  --cases benchmark/cases/reconstructed.jsonl \
  --model synthetic-model-snapshot \
  --config benchmark/config.example.json \
  --replicates 5 --seed pilot-v1 --out benchmark/out/plan
```

With the nine available draft stimuli this generates 180 jobs (45 per arm). The blocked stimulus would add 20 after recovery and review. Four arms: baseline, CAL only, SIMTHO only, both. Each case/replicate occurs in every arm; the order is hash-randomized and stable, and the four arms of one case and replicate run together, so an early stop leaves the arms balanced. A job ID changes with the prompt, model and configuration. Freeze a real model snapshot, exact reasoning and output budget, tool-call ceiling, corpus/server versions and model configuration before a real run. Example configuration and synthetic model name are placeholders; the manifest is always marked execution_ready=false. Whatever runs the jobs must enforce fresh sessions, tool allowlists and budgets, keep web and memory off, log exact versions, latency and token costs, and record errors as errors, not as empty results. The scorer only validates what a run declares. Use one live client at a time, at most six SIMTHO requests per minute in total, one request in flight, no retries or background harvesting. Stop on provider refusal or overload. Start with a small incremental pilot; do not treat these limits as provider-issued permission for bulk extraction.

jobs.jsonl contains prompts and assignment, but not gold or private mapping. private_key.jsonl maps jobs to cases/arms and carries preassessment status; keep separate from the model and reviewers. Manifest hashes lock the plan. All arms use the same common instructions; only tool availability changes.

## Blind review

Supply a response JSONL with one record per planned job, including job_id, exact model, config_sha256 (digest of the job config using harness.digest), status (ok/failed/blocked), tool_calls (list of provider namespace strings, repeats included). Successful rows additionally require answer, fresh_session=true, web_search=false, memory=false. Failed/blocked rows have no answer. No automatic retries. Record failures explicitly.

```sh
python3 benchmark/harness.py blind --plan benchmark/out/plan \
  --responses benchmark/out/responses.jsonl \
  --out benchmark/out/review
```

The review order and IDs use a random secret. If you pass `--seed` yourself, keep it secret too: whoever knows it can work out the arms. Give reviewers only review_packet.jsonl and an independent gold/reference guide, not the private plan or review keys or tool traces. The packet excludes model/arm metadata but answer wording may reveal a tool; report this imperfect blinding. Do not redact evidential citations just to hide the arm. Reviewers independently check printed editions and citation identity; count each distinct asserted citation once per answer and adjudicate disagreements. Store a review note with edition evidence or an explicit reason for inability to verify. Reviewers classify answer verdict correct/partial/incorrect/abstained/undetermined, false_certainty and fabricated_evidence as true/false/null (null = not assessed), citations as verified/incorrect/unverifiable/fabricated. A false or unverifiable citation is not automatically fabricated. Answer about a scoped absence must distinguish exhaustive evidence from no retrieved matches.

Judgment schema example (synthetic):

```json
{"review_id":"replace-with-review-id","verdict":"partial","citations":["verified","unverifiable"],"false_certainty":null,"fabricated_evidence":false,"review_notes":"Synthetic example; real reviews require edition/source evidence."}
```

## Score

```sh
python3 benchmark/harness.py score --plan benchmark/out/plan \
  --responses benchmark/out/responses.jsonl \
  --review-key benchmark/out/review/private_review_key.jsonl \
  --judgments benchmark/out/judgments.jsonl --out benchmark/out/score.json
```

Report per-arm run failures separately from wrong answers, abstention, strict/assessable citation precision (unverifiable citations included/excluded from denominator respectively), verified citation yield for attestation questions per planned and successful run, explicit assessed denominators for fabricated evidence and false certainty, and paired descriptive 2x2 effects on verified yield. A failed run contributes zero observed yield, not a false claim or a proven negative. No recall without exhaustive gold. No inference from repeated runs as independent samples; later statistical analysis must resample case/lemma clusters and report uncertainty. Stratify by independently assessed answerability and question family in a later analysis, not by post hoc retrieval. No empirical model comparison has been executed.

Test: `python3 -m unittest discover -s benchmark -p 'test_*.py'`.
