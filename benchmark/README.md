# Offline attestation benchmark harness

This directory contains a network-free planning, blinding and descriptive scoring tool. The Rust MCP server is unchanged. Python 3 standard library only; planning and scoring remain offline; an explicit local pilot runner is provided separately. Do not commit generated run data.

Source: [Matthias Benabdellah, 28 November 2026](https://etcbc.nl/bible/finding-attestations-in-syriac-literature-online-an-assessment-as-of-october-2026/). The article describes ten French questions, but does not publish their verbatim wording or the exact Ben Sira 51:11 stimulus. Our English reconstructions are exploratory, not a replication. Q02 is explicitly blocked, with no guessed text. Source-reported answers are not independently verified gold; all CAL/SIMTHO answerability fields are unassessed. Contact author for original prompts, grading grid and results. Ordinary small development pilots can proceed at the documented conservative request rate. Independently validate gold before a scored study.

## Plan

```sh
python3 benchmark/harness.py plan \
  --cases benchmark/cases/reconstructed.jsonl \
  --model synthetic-model-snapshot \
  --config benchmark/config.example.json \
  --replicates 5 --seed pilot-v1 --out benchmark/out/plan
```

With the nine available draft stimuli this generates 180 jobs (45 per arm). The blocked stimulus would add 20 after recovery and review. Four arms: baseline, CAL only, SIMTHO only, both. Each case/replicate occurs in every arm; order is stable hash-randomized. Freeze a real model snapshot, exact reasoning and output budget, tool-call ceiling, corpus/server versions and model configuration before a real run. Example configuration and synthetic model name are placeholders; the manifest is always marked execution_ready=false. The pilot runner enforces fresh sessions, tool namespace allowlists, budgets, disabled web/memory, no hidden tools, log latency/token costs and exact versions, and record errors without converting them into empty results. The scorer validates declared controls; run_pilot.py enforces the local execution controls. Use one live client at a time, at most six SIMTHO requests per minute in total, one request in flight, no retries or background harvesting. Stop on provider refusal or overload. Start with a small incremental pilot; do not treat these limits as provider-issued permission for bulk extraction.

jobs.jsonl contains prompts and assignment, but not gold or private mapping. private_key.jsonl maps jobs to cases/arms and carries preassessment status; keep separate from the model and reviewers. Manifest hashes lock the plan. All arms use the same common instructions; only tool availability changes.

## Blind review

Supply a response JSONL with one record per planned job, including job_id, exact model, config_sha256 (digest of the job config using harness.digest), status (ok/failed/blocked), tool_calls (list of provider namespace strings, repeats included). Successful rows additionally require answer, fresh_session=true, web_search=false, memory=false. Failed/blocked rows have no answer. No automatic retries. Record failures explicitly.

```sh
python3 benchmark/harness.py blind --plan benchmark/out/plan \
  --responses benchmark/out/responses.jsonl --seed private-review-seed \
  --out benchmark/out/review
```

Give reviewers only review_packet.jsonl and an independent gold/reference guide, not the private plan or review keys or tool traces. The packet excludes model/arm metadata but answer wording may reveal a tool; report this imperfect blinding. Do not redact evidential citations just to hide the arm. Reviewers independently check printed editions and citation identity; count each distinct asserted citation once per answer and adjudicate disagreements. Store a review note with edition evidence or an explicit reason for inability to verify. Reviewers classify answer verdict correct/partial/incorrect/abstained/undetermined, false_certainty and fabricated_evidence as true/false/null (null = not assessed), citations as verified/incorrect/unverifiable/fabricated. A false or unverifiable citation is not automatically fabricated. Answer about a scoped absence must distinguish exhaustive evidence from no retrieved matches.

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

## Execute one small paid pilot locally

Use reviewed binaries (CAL-MCP 0.2.1 or later with the agreed limits, SIMTHO current tested commit). Copy servers.example.json to a private local configuration with absolute command paths; tool lists are explicit and fail closed if discovery differs. Record binary revisions separately. The runner is deliberately limited to one case, one replicate, four arms, up to eight tool calls per answer; all tool calls are serialized with at least ten seconds after completion before the next call across both providers. This is a tool-call pacing rule; CAL's adapter may issue more than one HTTP request for a lookup and has its own internal retry/transport limits. It stops the pilot on any tool/model error, marking remaining rows blocked. No automatic retries by the runner. Ordinary CI uses a synthetic stdio server and injected model only.

```sh
python3 benchmark/harness.py plan \
  --cases benchmark/cases/reconstructed.jsonl --case-id Q04 \
  --model YOUR_EXACT_MODEL_SNAPSHOT --config benchmark/config.example.json \
  --replicates 1 --out benchmark/out/pilot-plan
python3 benchmark/run_pilot.py --plan benchmark/out/pilot-plan \
  --servers benchmark/out/servers.json --out benchmark/out/pilot-run \
  --confirm-paid-pilot
```

Set OPENAI_API_KEY in the local environment, choose a supported exact model snapshot and reasoning setting in the plan configuration; never put the key in files or pass it to MCP subprocesses. No paid calls without the explicit flag. API requests use only provided function definitions, fresh independent per-job model history, store=false, no hosted web or memory tools, sequential function calls with encrypted reasoning items preserved within each job, cumulative output-token budget and explicit tool-call budget. See https://developers.openai.com/api/docs/guides/reasoning and https://developers.openai.com/api/reference/resources/responses/methods/create. This is API-model evaluation, not a claim about identical consumer ChatGPT configuration. Tool schemas are recorded; responses, arguments/result hashes and usage are kept locally, not committed. Each provider process is reused for the four jobs, preserving its safety state; CAL's process-local cache may affect latency or freshness across arms. This small pilot is not a controlled cold-cache latency benchmark. Raw tool traces are not persisted; the answer may contain excerpts, so keep local outputs private and follow provider terms. The runner needs its own real-model smoke test before formal research. No empirical model comparison has yet been run.
