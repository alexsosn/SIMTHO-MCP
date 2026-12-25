import copy
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from harness import ARMS, blind, digest, plan, read_rows, score, validate_responses, write_rows


CONFIG = {
    "web_search": False, "memory": False, "fresh_session": True,
    "max_output_tokens": 1024, "reasoning_effort": "fixed-test", "max_tool_calls": 5,
}


class HarnessTests(unittest.TestCase):
    def setUp(self):
        self.cases = read_rows(Path(__file__).parent / "cases/reconstructed.jsonl")
        self.jobs, self.key, self.manifest = plan(self.cases, "synthetic-model-snapshot", CONFIG)
        self.responses = [
            {
                "job_id": j["job_id"], "model": j["model"],
                "config_sha256": digest(j["config"]), "status": "ok",
                "answer": "Synthetic answer, not a corpus quotation.",
                "fresh_session": True, "web_search": False, "memory": False,
                "tool_calls": [],
            }
            for j in self.jobs
        ]

    def test_plan_is_balanced_reproducible_and_excludes_blocked_case(self):
        self.assertEqual(len(self.jobs), 180)
        self.assertEqual(self.manifest["blocked_cases"], ["Q02"])
        self.assertFalse(self.manifest["execution_ready"])
        self.assertEqual(plan(self.cases, "synthetic-model-snapshot", CONFIG),
                         (self.jobs, self.key, self.manifest))
        self.assertEqual({arm: sum(k["arm"] == arm for k in self.key) for arm in ARMS},
                         dict.fromkeys(ARMS, 45))
        self.assertNotIn("gold_note", self.jobs[0])
        self.assertNotIn("answerability", self.jobs[0])
        self.assertNotIn("arm", self.jobs[0])

    def test_config_and_isolation_fail_closed(self):
        for config in [dict(CONFIG, memory=True), dict(CONFIG, max_tool_calls=-1)]:
            with self.assertRaises(ValueError):
                plan(self.cases, "synthetic-model-snapshot", config)
        responses = copy.deepcopy(self.responses)
        responses[0]["web_search"] = True
        with self.assertRaises(ValueError):
            validate_responses(self.jobs, responses)
        responses = copy.deepcopy(self.responses)
        responses[0]["tool_calls"] = ["web"]
        with self.assertRaises(ValueError):
            validate_responses(self.jobs, responses)
        responses = copy.deepcopy(self.responses)
        responses[0]["config_sha256"] = "mismatch"
        with self.assertRaises(ValueError):
            validate_responses(self.jobs, responses)
        with self.assertRaises(ValueError):
            validate_responses(self.jobs, self.responses[:-1])

    def test_blind_packet_omits_assignment_and_trace(self):
        packet, mapping = blind(self.jobs, self.key, self.responses, "review-test")
        self.assertEqual(len(packet), 180)
        self.assertEqual(set(packet[0]), {"review_id", "case_id", "prompt", "answer"})
        self.assertEqual(len({r["review_id"] for r in mapping}), 180)
        self.assertEqual(blind(self.jobs, self.key, self.responses, "review-test"), (packet, mapping))

    def test_score_distinguishes_failures_and_unverifiable_citations(self):
        # Synthetic example: baseline has no evidence, CAL one verified citation,
        # SIMTHO two, both three. One baseline run fails.
        key = {k["job_id"]: k for k in self.key}
        failed = next(r for r in self.responses if key[r["job_id"]]["arm"] == "baseline"
                      and key[r["job_id"]]["requires_citations"])
        failed["status"] = "failed"
        failed.pop("answer")
        packet, mapping = blind(self.jobs, self.key, self.responses, "review-test")
        self.assertEqual(len(packet), 179)
        per_arm = {"baseline": 0, "cal": 1, "simtho": 2, "both": 3}
        judgments = []
        for link in mapping:
            assignment = key[link["job_id"]]
            n = per_arm[assignment["arm"]] if assignment["requires_citations"] else 0
            judgments.append({
                "review_id": link["review_id"], "verdict": "partial",
                "citations": ["verified"] * n + (["unverifiable"] if n else []),
                "fabricated_evidence": False, "false_certainty": None,
                "review_notes": "Synthetic judgment.",
            })
        result = score(self.jobs, self.key, self.responses, mapping, judgments)
        self.assertEqual(result["by_arm"]["baseline"]["run_statuses"]["failed"], 1)
        self.assertIsNone(result["by_arm"]["baseline"]["citation_precision_strict"])
        self.assertEqual(result["by_arm"]["cal"]["citation_precision_strict"], 0.5)
        self.assertEqual(result["by_arm"]["cal"]["citation_precision_assessable"], 1)
        self.assertEqual(result["by_arm"]["cal"]["citation_verdicts"]["fabricated"], 0)
        self.assertIsNone(result["by_arm"]["cal"]["false_certainty"]["rate"])
        self.assertEqual(result["paired_verified_yield_contrasts"],
                         {"paired_blocks": 20, "cal_main_effect": 1, "simtho_main_effect": 2,
                          "interaction": 0})
        with self.assertRaises(ValueError):
            score(self.jobs, self.key, self.responses, mapping, judgments[:-1])

    def judgments(self, mapping):
        return [
            {"review_id": link["review_id"], "verdict": "partial", "citations": [],
             "fabricated_evidence": False, "false_certainty": None,
             "review_notes": "Synthetic judgment."}
            for link in mapping
        ]

    def test_every_block_of_four_jobs_has_all_arms(self):
        arm = {k["job_id"]: k["arm"] for k in self.key}
        for start in range(0, len(self.jobs), 4):
            self.assertEqual({arm[j["job_id"]] for j in self.jobs[start:start + 4]}, set(ARMS))

    def test_responses_to_an_older_prompt_are_refused(self):
        cases = copy.deepcopy(self.cases)
        cases[0]["prompt"] += " Revised."
        jobs, _, _ = plan(cases, "synthetic-model-snapshot", CONFIG)
        with self.assertRaises(ValueError):
            validate_responses(jobs, self.responses)

    def test_review_ids_do_not_repeat_without_a_seed(self):
        first, _ = blind(self.jobs, self.key, self.responses)
        second, _ = blind(self.jobs, self.key, self.responses)
        self.assertFalse({r["review_id"] for r in first} & {r["review_id"] for r in second})

    def test_judgments_stay_with_the_answers_that_were_reviewed(self):
        _, mapping = blind(self.jobs, self.key, self.responses)
        judgments = self.judgments(mapping)
        score(self.jobs, self.key, self.responses, mapping, judgments)
        changed = copy.deepcopy(self.responses)
        changed[0]["answer"] = "Another answer."
        with self.assertRaises(ValueError):
            score(self.jobs, self.key, changed, mapping, judgments)
        jobs = [link["job_id"] for link in mapping]
        rotated = [dict(m, job_id=j) for m, j in zip(mapping, jobs[1:] + jobs[:1])]
        with self.assertRaises(ValueError):
            score(self.jobs, self.key, self.responses, rotated, judgments)
        del judgments[0]["false_certainty"]
        with self.assertRaises(ValueError):
            score(self.jobs, self.key, self.responses, mapping, judgments)

    def test_command_line_round_trip(self):
        here = Path(__file__).parent

        def run(*args):
            return subprocess.run([sys.executable, str(here / "harness.py"), *map(str, args)],
                                  capture_output=True, text=True)

        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            done = run("plan", "--cases", here / "cases/reconstructed.jsonl", "--model",
                       "synthetic-model-snapshot", "--config", here / "config.example.json",
                       "--replicates", 1, "--out", out / "plan")
            self.assertEqual(done.returncode, 0, done.stderr)
            jobs = read_rows(out / "plan/jobs.jsonl")
            template = self.responses[0]
            write_rows(out / "responses.jsonl", [
                dict(template, job_id=j["job_id"], config_sha256=digest(j["config"])) for j in jobs])
            common = ["--plan", out / "plan", "--responses", out / "responses.jsonl"]
            done = run("blind", *common, "--out", out / "review")
            self.assertEqual(done.returncode, 0, done.stderr)
            review_key = out / "review/private_review_key.jsonl"
            write_rows(out / "judgments.jsonl", self.judgments(read_rows(review_key)))
            score_args = ["score", *common, "--review-key", review_key,
                          "--judgments", out / "judgments.jsonl"]
            done = run(*score_args, "--out", out / "score.json")
            self.assertEqual(done.returncode, 0, done.stderr)
            result = json.loads((out / "score.json").read_text(encoding="utf-8"))
            self.assertEqual(result["by_arm"]["cal"]["planned"], 9)
            with (out / "plan/jobs.jsonl").open("a", encoding="utf-8") as stream:
                stream.write(json.dumps(jobs[0]) + "\n")
            done = run(*score_args, "--out", out / "again.json")
            self.assertIn("Plan files changed", done.stderr)

    def test_fabricated_citation_requires_evidence_flag(self):
        _, mapping = blind(self.jobs, self.key, self.responses, "review-test")
        judgments = [
            {"review_id": link["review_id"], "verdict": "partial", "citations": [],
             "fabricated_evidence": False, "false_certainty": False,
             "review_notes": "Synthetic judgment."}
            for link in mapping
        ]
        judgments[0]["citations"] = ["fabricated"]
        with self.assertRaises(ValueError):
            score(self.jobs, self.key, self.responses, mapping, judgments)


if __name__ == "__main__":
    unittest.main()
