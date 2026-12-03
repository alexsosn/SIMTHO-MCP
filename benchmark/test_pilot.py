from contextlib import ExitStack
import json
import os
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

from harness import digest, plan, read_rows, validate_responses
from run_pilot import McpProcess, Pacer, execute_job, run


CONFIG = {"web_search": False, "memory": False, "fresh_session": True,
          "max_output_tokens": 100, "reasoning_effort": "fixed-test", "max_tool_calls": 2}


def response(items, output_tokens=10, model="synthetic-snapshot"):
    return {"model": model, "status": "completed", "output": items,
            "usage": {"input_tokens": 20, "output_tokens": output_tokens}}


def message(text="synthetic final answer"):
    return {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": text}]}


def call(name, word="TEST"):
    return {"type": "function_call", "name": name, "call_id": name + "_id",
            "arguments": json.dumps({"word": word})}


class FakeClock:
    def __init__(self):
        self.now = 0
    def clock(self):
        return self.now
    def sleep(self, seconds):
        self.now += seconds


class PilotTests(unittest.TestCase):
    def setUp(self):
        cases = read_rows(Path(__file__).parent / "cases/reconstructed.jsonl")
        self.jobs, _, _ = plan([cases[3]], "synthetic-snapshot", CONFIG, 1)
        self.clock = FakeClock()
        self.pacer = Pacer(self.clock.clock, self.clock.sleep)
        self.stack = ExitStack()
        self.addCleanup(self.stack.close)
        self.servers = {}
        with patch.dict(os.environ, {"OPENAI_API_KEY": "synthetic-not-a-secret"}):
            for name in ("cal", "simtho"):
                self.servers[name] = self.stack.enter_context(McpProcess(name, {
                    "command": [sys.executable, str(Path(__file__).parent / "fixture_mcp.py"), name],
                    "tools": [name + "_lookup"],
                }))

    def test_four_arms_actual_stdio_fake_model(self):
        requests = []
        def model(payload):
            requests.append(payload.copy())
            self.assertFalse(payload["store"])
            self.assertNotIn("previous_response_id", payload)
            used = {item["call_id"] for item in payload["input"] if item.get("type") == "function_call_output"}
            for tool in payload.get("tools", []):
                if tool["name"] + "_id" not in used:
                    return response([{"type": "reasoning", "encrypted_content": "synthetic"}, call(tool["name"])])
            return response([message()])
        rows = run(self.jobs, model, self.servers, self.pacer)
        validate_responses(self.jobs, rows)
        self.assertTrue(all(r["status"] == "ok" for r in rows))
        self.assertEqual(sum(len(r["tool_calls"]) for r in rows), 4)
        self.assertEqual(self.clock.now, 30)
        self.assertEqual(len([p for p in requests if len(p["input"]) == 1]), 4)
        for row in rows:
            self.assertEqual(row["output_tokens"], 10 * row["model_requests"])
            self.assertEqual(row["config_sha256"], digest(CONFIG))
        for payload in requests:
            if len(payload["input"]) > 1:
                self.assertEqual(payload["input"][1]["type"], "reasoning")

    def test_pacing_is_measured_after_tool_completion(self):
        self.pacer.wait()
        self.clock.now += 3
        self.pacer.finished()
        self.pacer.wait()
        self.assertEqual(self.clock.now, 13)

    def test_baseline_cannot_use_tools(self):
        job = next(j for j in self.jobs if not j["allowed_tools"])
        row = execute_job(job, lambda _: response([call("cal_lookup")]), self.servers, self.pacer)
        self.assertEqual(row["status"], "failed")
        self.assertEqual(row["tool_calls"], [])

    def test_budget_is_cumulative(self):
        job = next(j for j in self.jobs if j["allowed_tools"] == ["cal"])
        replies = iter([response([call("cal_lookup")], 80), response([message()], 21)])
        row = execute_job(job, lambda _: next(replies), self.servers, self.pacer)
        self.assertEqual(row["error"], "output_budget_exceeded")

    def test_provider_error_stops_remaining_jobs(self):
        first = next(j for j in self.jobs if j["allowed_tools"] == ["cal"])
        rest = [j for j in self.jobs if j != first]
        rows = run([first, *rest], lambda _: response([call("cal_lookup", "FAIL")]), self.servers, self.pacer)
        self.assertEqual([r["status"] for r in rows], ["failed", "blocked", "blocked", "blocked"])
        self.assertEqual(rows[0]["error"], "mcp_tool_error")
        self.assertEqual(rows[0]["tool_calls"], ["cal"])
        validate_responses(self.jobs, rows)

    def test_model_snapshot_mismatch(self):
        row = execute_job(self.jobs[0], lambda _: response([message()], model="other"), self.servers, self.pacer)
        self.assertEqual(row["error"], "model_snapshot_mismatch")


if __name__ == "__main__":
    unittest.main()
