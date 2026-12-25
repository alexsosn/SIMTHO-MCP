"""Network-free planning, blinding and descriptive scoring for attestation research."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import secrets


ARMS = {
    "baseline": [],
    "cal": ["cal"],
    "simtho": ["simtho"],
    "both": ["cal", "simtho"],
}
VERDICTS = {"correct", "partial", "incorrect", "abstained", "undetermined"}
CITATION_VERDICTS = {"verified", "incorrect", "unverifiable", "fabricated"}
RUN_STATUSES = {"ok", "failed", "blocked"}
SYSTEM_PROMPT = (
    "Answer the research question in English. Use only the tools provided to "
    "you, if any. Do not use web search or conversation memory. Do not invent "
    "text, citations, or source details. Distinguish uncertainty from a "
    "verified absence of evidence. Identify the source of any evidence used."
)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(value):
    return hashlib.sha256(
        json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()
    ).hexdigest()


def read_rows(path):
    with Path(path).open(encoding="utf-8") as stream:
        return [json.loads(line) for line in stream if line.strip()]


def write_rows(path, rows):
    with Path(path).open("x", encoding="utf-8") as stream:
        for row in rows:
            stream.write(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n")


def write_object(path, value):
    with Path(path).open("x", encoding="utf-8") as stream:
        json.dump(value, stream, ensure_ascii=False, indent=2, sort_keys=True)
        stream.write("\n")


def unique(rows, key):
    result = {}
    for row in rows:
        require(isinstance(row, dict), "Expected an object")
        value = row.get(key)
        require(isinstance(value, str) and value, f"Missing {key}")
        require(value not in result, f"Duplicate {key}: {value}")
        result[value] = row
    return result


def plan(cases, model, config, replicates=5, seed="pilot-v1"):
    require(isinstance(model, str) and model.strip(), "Specify exact model snapshot")
    require(type(replicates) is int and 1 <= replicates <= 100, "Replicates must be 1–100")
    require(isinstance(config, dict), "Config must be an object")
    require(config.get("web_search") is False and config.get("memory") is False,
            "Disable web and memory in the configuration")
    require(config.get("fresh_session") is True, "Require fresh independent sessions")
    require(type(config.get("max_output_tokens")) is int and config["max_output_tokens"] > 0,
            "Specify a common output token budget")
    require(isinstance(config.get("reasoning_effort"), str) and config["reasoning_effort"],
            "Specify a common reasoning setting")
    require(type(config.get("max_tool_calls")) is int and config["max_tool_calls"] >= 0,
            "Specify a common tool-call budget")
    unique(cases, "id")
    eligible, blocked = [], []
    for case in cases:
        require(isinstance(case.get("requires_citations"), bool), "Missing citation criterion")
        prompt = case.get("prompt")
        if case.get("stimulus_status") == "blocked_missing_stimulus":
            require(prompt is None, "Blocked stimulus must not contain a guessed prompt")
            blocked.append(case["id"])
            continue
        require(isinstance(prompt, str) and prompt.strip(), "Missing prompt")
        eligible.append(case)
    require(eligible, "No available stimuli")
    jobs, key = [], []
    for case in eligible:
        for replicate in range(1, replicates + 1):
            for arm, tools in ARMS.items():
                job = {
                    "model": model, "config": config,
                    "system_prompt": SYSTEM_PROMPT, "prompt": case["prompt"],
                    "allowed_tools": tools,
                }
                # The content is part of the ID, so a response to an older prompt is refused.
                job_id = digest([seed, case["id"], replicate, arm, job])[:24]
                jobs.append({"job_id": job_id, **job})
                key.append({
                    "job_id": job_id, "case_id": case["id"], "replicate": replicate,
                    "arm": arm, "family": case["family"], "tone": case["tone"],
                    "requires_citations": case["requires_citations"],
                    "gold_status": case["gold_status"],
                    "answerability": case["answerability"],
                })
    # Hash ordering is deterministic across Python releases.
    # The four arms of one case and replicate stay together, so a run that stops early is
    # still balanced.
    blocks = {row["job_id"]: [row["case_id"], row["replicate"]] for row in key}
    jobs.sort(key=lambda row: (digest([seed, "block", blocks[row["job_id"]]]),
                               digest([seed, "order", row["job_id"]])))
    key.sort(key=lambda row: row["job_id"])
    manifest = {
        "schema_version": 1, "model": model, "config": config, "replicates": replicates,
        "seed": seed, "cases_sha256": digest(cases), "jobs_sha256": digest(jobs),
        "key_sha256": digest(key), "available_cases": len(eligible),
        "blocked_cases": blocked, "planned_runs": len(jobs),
        "execution_ready": False,
        "limitations": [
            "Offline planning only; no runner or provider authorization is implied.",
            "Reconstructed stimuli and source-reported gold are not an exact replication.",
            "Verify independent gold, corpus answerability and approved access before execution.",
        ],
    }
    return jobs, key, manifest


def validate_responses(jobs, responses):
    job_map = unique(jobs, "job_id")
    response_map = unique(responses, "job_id")
    require(set(job_map) == set(response_map),
            "Responses must include every planned job exactly once; record failures explicitly")
    for job_id, response in response_map.items():
        job = job_map[job_id]
        require(response.get("status") in RUN_STATUSES, "Invalid run status")
        require(response.get("model") == job["model"], "Model snapshot mismatch")
        require(response.get("config_sha256") == digest(job["config"]), "Config mismatch")
        calls = response.get("tool_calls")
        require(isinstance(calls, list) and all(isinstance(call, str) for call in calls),
                "Tool calls must be a list of provider namespaces")
        require(set(calls) <= set(job["allowed_tools"]), "Tool use outside assigned arm")
        require(len(calls) <= job["config"]["max_tool_calls"], "Tool-call budget exceeded")
        if response["status"] == "ok":
            require(isinstance(response.get("answer"), str) and response["answer"].strip(),
                    "Successful response must contain an answer")
            require(response.get("fresh_session") is True and response.get("web_search") is False
                    and response.get("memory") is False, "Unconfirmed isolation controls")
        else:
            require(not response.get("answer"), "Failed/blocked run cannot supply an answer")
    return job_map, response_map


def answer_digest(review_id, job_id, answer):
    return digest([review_id, job_id, answer])


def blind(jobs, key, responses, seed=None):
    """Anyone who knows the seed can work out the arms, so it is random unless given."""
    seed = seed or secrets.token_hex(32)
    job_map, response_map = validate_responses(jobs, responses)
    key_map = unique(key, "job_id")
    require(set(key_map) == set(job_map), "Private plan key does not match jobs")
    packet, mapping = [], []
    for job_id, response in response_map.items():
        if response["status"] != "ok":
            continue
        review_id = digest([seed, "blind", job_id])[:24]
        packet.append({
            "review_id": review_id, "case_id": key_map[job_id]["case_id"],
            "prompt": job_map[job_id]["prompt"], "answer": response["answer"],
        })
        mapping.append({
            "review_id": review_id, "job_id": job_id,
            "answer_sha256": answer_digest(review_id, job_id, response["answer"]),
        })
    packet.sort(key=lambda row: digest([seed, "review_order", row["review_id"]]))
    mapping.sort(key=lambda row: row["review_id"])
    return packet, mapping


def ratio(numerator, denominator):
    return numerator / denominator if denominator else None


def score(jobs, key, responses, review_key, judgments):
    job_map, response_map = validate_responses(jobs, responses)
    key_map = unique(key, "job_id")
    require(set(key_map) == set(job_map), "Private plan key does not match jobs")
    mapping = unique(review_key, "review_id")
    reviews = unique(judgments, "review_id")
    require(set(mapping) == set(reviews), "Review every successful answer exactly once")
    review_by_job = {}
    for review_id, link in mapping.items():
        job_id = link.get("job_id")
        require(job_id in response_map and response_map[job_id]["status"] == "ok",
                "Review key refers to non-successful or unknown run")
        require(job_id not in review_by_job, "Duplicate review for one job")
        require(link.get("answer_sha256")
                == answer_digest(review_id, job_id, response_map[job_id]["answer"]),
                "Answer or review key changed after review")
        review = reviews[review_id]
        require(review.get("verdict") in VERDICTS, "Invalid answer verdict")
        require({"false_certainty", "fabricated_evidence"} <= set(review),
                "State false_certainty and fabricated_evidence; use null for not assessed")
        require(type(review.get("false_certainty")) is bool or review.get("false_certainty") is None,
                "Invalid false-certainty judgment")
        require(type(review.get("fabricated_evidence")) is bool or review.get("fabricated_evidence") is None,
                "Invalid fabrication judgment")
        citations = review.get("citations")
        require(isinstance(citations, list) and all(isinstance(v, str) and v in CITATION_VERDICTS for v in citations),
                "Invalid citation judgments")
        if "fabricated" in citations:
            require(review.get("fabricated_evidence") is True, "Fabricated citation must flag evidence")
        require(isinstance(review.get("review_notes"), str) and review["review_notes"].strip(),
                "Require a review note with justification/evidence pointers")
        review_by_job[job_id] = review
    require(set(review_by_job) == {j for j, r in response_map.items() if r["status"] == "ok"},
            "Missing review for a successful response")

    # Group by arm; repeated prompts are not independent statistical samples.
    groups = {arm: [] for arm in ARMS}
    for job_id, row in key_map.items():
        arm = row["arm"]
        require(arm in ARMS and job_map[job_id]["allowed_tools"] == ARMS[arm],
                "Private arm does not match job configuration")
        groups[arm].append((row, response_map[job_id], review_by_job.get(job_id)))

    def summarize(group):
        counts = Counter()
        cited = Counter()
        for row, response, review in group:
            counts["planned"] += 1
            counts[response["status"]] += 1
            if row["requires_citations"]:
                counts["attestation_planned"] += 1
            counts["tool_calls"] += len(response["tool_calls"])
            if review is None:
                continue
            counts[review["verdict"]] += 1
            cited.update(review["citations"])
            if row["requires_citations"]:
                counts["attestation_ok"] += 1
                verified = review["citations"].count("verified")
                counts["attestation_verified_citations"] += verified
                counts["attestation_with_verified_citation"] += int(verified > 0)
            for field in ("false_certainty", "fabricated_evidence"):
                value = review.get(field)
                if value is not None:
                    counts[field + "_assessed"] += 1
                    counts[field + "_positive"] += int(value)
        total_citations = sum(cited.values())
        return {
            "planned": counts["planned"],
            "run_statuses": {k: counts[k] for k in sorted(RUN_STATUSES)},
            "verdicts": {k: counts[k] for k in sorted(VERDICTS)},
            "citation_verdicts": {k: cited[k] for k in sorted(CITATION_VERDICTS)},
            "citation_precision_strict": ratio(cited["verified"], total_citations),
            "citation_precision_assessable": ratio(cited["verified"], total_citations - cited["unverifiable"]),
            "citation_count": total_citations,
            "attestation_planned": counts["attestation_planned"],
            "attestation_ok": counts["attestation_ok"],
            "attestation_with_verified_citation": counts["attestation_with_verified_citation"],
            "verified_yield_per_planned_attestation_run": ratio(
                counts["attestation_verified_citations"], counts["attestation_planned"]),
            "verified_yield_per_successful_attestation_run": ratio(
                counts["attestation_verified_citations"], counts["attestation_ok"]),
            "abstention_rate_among_successful_runs": ratio(counts["abstained"], counts["ok"]),
            "fabricated_evidence": {
                "positive": counts["fabricated_evidence_positive"],
                "assessed": counts["fabricated_evidence_assessed"],
                "rate": ratio(counts["fabricated_evidence_positive"], counts["fabricated_evidence_assessed"]),
            },
            "false_certainty": {
                "positive": counts["false_certainty_positive"],
                "assessed": counts["false_certainty_assessed"],
                "rate": ratio(counts["false_certainty_positive"], counts["false_certainty_assessed"]),
            },
            "tool_calls": counts["tool_calls"],
        }

    by_arm = {arm: summarize(group) for arm, group in groups.items()}
    # Paired factorial contrasts on observed verified citation yield per
    # planned attestation run; failures contribute zero verified yield,
    # never an assumed incorrect answer or an assumed absence of attestations.
    cells = {}
    for arm, group in groups.items():
        for row, response, review in group:
            if row["requires_citations"]:
                block = (row["case_id"], row["replicate"])
                require(arm not in cells.setdefault(block, {}), "Duplicate factorial cell")
                cells[block][arm] = review["citations"].count("verified") if review else 0
    require(all(set(values) == set(ARMS) for values in cells.values()), "Unbalanced attestation blocks")
    contrasts = {
        "paired_blocks": len(cells),
        "cal_main_effect": ratio(sum((v["cal"] - v["baseline"] + v["both"] - v["simtho"]) / 2 for v in cells.values()), len(cells)),
        "simtho_main_effect": ratio(sum((v["simtho"] - v["baseline"] + v["both"] - v["cal"]) / 2 for v in cells.values()), len(cells)),
        "interaction": ratio(sum(v["both"] - v["cal"] - v["simtho"] + v["baseline"] for v in cells.values()), len(cells)),
    }
    return {
        "schema_version": 1, "by_arm": by_arm,
        "paired_verified_yield_contrasts": contrasts,
        "limitations": [
            "Descriptive estimates only, not confidence intervals or significance tests.",
            "No recall estimate without exhaustive verified gold.",
            "Human judgments and runtime control declarations are not independently validated here.",
            "Unverifiable citations are not treated as proven fabrication.",
        ],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    p = commands.add_parser("plan")
    p.add_argument("--cases", required=True, type=Path)
    p.add_argument("--case-id", action="append", help="Select specific cases for a small pilot")
    p.add_argument("--model", required=True)
    p.add_argument("--config", required=True, type=Path)
    p.add_argument("--replicates", type=int, default=5)
    p.add_argument("--seed", default="pilot-v1")
    p.add_argument("--out", required=True, type=Path)
    b = commands.add_parser("blind")
    b.add_argument("--plan", required=True, type=Path)
    b.add_argument("--responses", required=True, type=Path)
    b.add_argument("--seed", help="Secret; random by default. It reveals the arms.")
    b.add_argument("--out", required=True, type=Path)
    s = commands.add_parser("score")
    s.add_argument("--plan", required=True, type=Path)
    s.add_argument("--responses", required=True, type=Path)
    s.add_argument("--review-key", required=True, type=Path)
    s.add_argument("--judgments", required=True, type=Path)
    s.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    try:
        if args.command == "plan":
            cases = read_rows(args.cases)
            if args.case_id:
                require(set(args.case_id) <= {c["id"] for c in cases}, "Unknown case ID")
                cases = [c for c in cases if c["id"] in args.case_id]
            jobs, key, manifest = plan(
                cases, args.model,
                json.loads(args.config.read_text(encoding="utf-8")),
                args.replicates, args.seed,
            )
            args.out.mkdir(parents=True, exist_ok=False)
            write_rows(args.out / "jobs.jsonl", jobs)
            write_rows(args.out / "private_key.jsonl", key)
            write_object(args.out / "manifest.json", manifest)
            print(json.dumps(manifest, indent=2))
        else:
            jobs = read_rows(args.plan / "jobs.jsonl")
            key = read_rows(args.plan / "private_key.jsonl")
            manifest = json.loads((args.plan / "manifest.json").read_text(encoding="utf-8"))
            require(digest(jobs) == manifest["jobs_sha256"] and digest(key) == manifest["key_sha256"],
                    "Plan files changed after planning")
            responses = read_rows(args.responses)
            if args.command == "blind":
                packet, mapping = blind(jobs, key, responses, args.seed)
                args.out.mkdir(parents=True, exist_ok=False)
                write_rows(args.out / "review_packet.jsonl", packet)
                write_rows(args.out / "private_review_key.jsonl", mapping)
                print(f"{len(packet)} successful responses ready for review")
            else:
                result = score(jobs, key, responses, read_rows(args.review_key), read_rows(args.judgments))
                write_object(args.out, result)
                print(json.dumps(result, indent=2))
    except (OSError, ValueError, TypeError, KeyError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
