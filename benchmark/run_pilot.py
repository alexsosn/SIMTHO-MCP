"""Run one four-arm pilot locally. CI tests inject a synthetic model and MCP servers."""
import argparse
from contextlib import ExitStack
import json
import os
from pathlib import Path
import queue
import re
import subprocess
import threading
import time
import urllib.error
import urllib.request

from harness import ARMS, digest, read_rows, require, unique, write_rows, write_object

MAX_WIRE = 2 * 1024 * 1024
MAX_TOOL_OUTPUT = 512 * 1024
API_URL = "https://api.openai.com/v1/responses"
INTERVAL = 10.0


class PilotError(Exception):
    """Only fixed, non-secret diagnostic codes should be exposed."""


def fail(code):
    raise PilotError(code)


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


class ResponsesModel:
    def __init__(self, key):
        self.key = key
        self.opener = urllib.request.build_opener(NoRedirect())

    def __call__(self, payload):
        data = json.dumps(payload, ensure_ascii=False).encode()
        if len(data) > MAX_WIRE:
            fail("model_request_too_large")
        req = urllib.request.Request(API_URL, data=data, headers={
            "Authorization": "Bearer " + self.key,
            "Content-Type": "application/json",
        })
        try:
            with self.opener.open(req, timeout=120) as res:
                raw = res.read(MAX_WIRE + 1)
            if len(raw) > MAX_WIRE:
                fail("model_response_too_large")
            return json.loads(raw)
        except urllib.error.HTTPError as error:
            fail("model_http_" + str(error.code))
        except (OSError, ValueError):
            fail("model_transport_error")


class McpProcess:
    def __init__(self, namespace, config):
        self.namespace = namespace
        self.config = config
        self.index = 0
        self.lines = queue.Queue(maxsize=32)
        self.proc = None
        self.tools = {}
        self.server_info = None

    def __enter__(self):
        try:
            env = {k: os.environ[k] for k in (
                "PATH", "HOME", "USERPROFILE", "SYSTEMROOT", "WINDIR",
                "TEMP", "TMP", "TMPDIR", "LANG", "LC_ALL",
            ) if k in os.environ}
            # Explicit, non-secret provider flags only. Never pass the model key.
            if self.namespace == "simtho":
                env.update(SIMTHO_ENABLE_LIVE="1", SIMTHO_ACCESS_POLICY_REVIEWED="1")
            self.proc = subprocess.Popen(
                self.config["command"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL, env=env,
            )
            threading.Thread(target=self._read, daemon=True).start()
            info = self.request("initialize", {
                "protocolVersion": "2025-11-25", "capabilities": {},
                "clientInfo": {"name": "attestation-pilot", "version": "0.1.0"},
            })
            if info.get("protocolVersion") not in {"2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"}:
                fail("unsupported_mcp_protocol")
            self.server_info = info["serverInfo"]
            self.send({"method": "notifications/initialized"})
            listed = self.request("tools/list", {})
            if listed.get("nextCursor"):
                fail("unexpected_paginated_tools")
            available = unique(listed["tools"], "name")
            names = self.config["tools"]
            if not isinstance(names, list) or not names or len(set(names)) != len(names):
                fail("invalid_tool_allowlist")
            for name in names:
                if not isinstance(name, str) or not re.fullmatch(self.namespace + r"_[A-Za-z0-9_]{1,60}", name) or name not in available:
                    fail("unexpected_tool_schema")
                tool = available[name]
                if not isinstance(tool.get("inputSchema"), dict) or tool["inputSchema"].get("type") != "object":
                    fail("unexpected_tool_schema")
                self.tools[name] = {
                    "type": "function", "name": name,
                    "description": tool.get("description", ""),
                    "parameters": tool["inputSchema"], "strict": False,
                }
            return self
        except BaseException:
            self.close()
            raise

    def _read(self):
        try:
            while True:
                line = self.proc.stdout.readline(MAX_WIRE + 1)
                if not line or len(line) > MAX_WIRE:
                    break
                self.lines.put(line, timeout=2)
        except (OSError, queue.Full):
            pass
        finally:
            try:
                self.lines.put(None, timeout=2)
            except queue.Full:
                pass

    def send(self, message):
        data = json.dumps({"jsonrpc": "2.0", **message}, ensure_ascii=False).encode() + b"\n"
        if len(data) > 32768:
            fail("mcp_request_too_large")
        try:
            self.proc.stdin.write(data)
            self.proc.stdin.flush()
        except OSError:
            fail("mcp_write_failed")

    def request(self, method, params):
        self.index += 1
        self.send({"id": self.index, "method": method, "params": params})
        deadline = time.monotonic() + 40
        try:
            for _ in range(32):
                line = self.lines.get(timeout=max(0, deadline - time.monotonic()))
                if line is None:
                    fail("mcp_closed")
                response = json.loads(line)
                if response.get("id") != self.index:
                    # No server-initiated requests or sampling capability.
                    if "id" in response:
                        fail("unexpected_mcp_message")
                    continue
                if response.get("error") or not isinstance(response.get("result"), dict):
                    fail("mcp_protocol_error")
                return response["result"]
        except (queue.Empty, ValueError):
            fail("mcp_response_error")
        fail("mcp_response_limit")

    def call(self, name, args):
        if name not in self.tools:
            fail("tool_not_allowed")
        result = self.request("tools/call", {"name": name, "arguments": args})
        if result.get("isError"):
            # Never restart a provider after a refusal or retry an errored call.
            fail("mcp_tool_error")
        structured = result.get("structuredContent")
        if isinstance(structured, dict) and structured.get("error"):
            fail("mcp_tool_error")
        encoded = json.dumps(result, ensure_ascii=False)
        if len(encoded.encode()) > MAX_TOOL_OUTPUT:
            fail("mcp_output_too_large")
        return encoded

    def close(self):
        if self.proc is None:
            return
        if self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
        self.proc.stdin.close()
        self.proc.stdout.close()

    def __exit__(self, *exc):
        self.close()


class Pacer:
    def __init__(self, clock=time.monotonic, sleep=time.sleep):
        self.clock, self.sleep = clock, sleep
        self.next_start = None

    def wait(self):
        if self.next_start is not None:
            while self.clock() < self.next_start:
                self.sleep(self.next_start - self.clock())
        self.next_start = self.clock() + INTERVAL

    def finished(self):
        # Space actual upstream starts even when tool startup/transport work
        # happens after the runner's wait. Conservative across providers.
        self.next_start = self.clock() + INTERVAL


def execute_job(job, model, servers, pacer):
    config = job["config"]
    row = {
        "job_id": job["job_id"], "model": job["model"],
        "config_sha256": digest(config), "status": "failed",
        "fresh_session": True, "web_search": False, "memory": False,
        "tool_calls": [], "trace": [], "input_tokens": 0, "output_tokens": 0,
        "model_requests": 0,
    }
    started = time.monotonic()
    try:
        tools = {}
        for namespace in job["allowed_tools"]:
            for name, spec in servers[namespace].tools.items():
                if name in tools:
                    fail("duplicate_tool")
                tools[name] = (namespace, spec)
        history = [{"role": "user", "content": job["prompt"]}]
        seen_calls = set()
        budget = config["max_output_tokens"]
        max_calls = config["max_tool_calls"]
        for _ in range(max_calls + 1):
            remaining = budget - row["output_tokens"]
            if remaining <= 0:
                fail("output_budget_exhausted")
            payload = {
                "model": job["model"], "instructions": job["system_prompt"],
                "input": list(history), "store": False, "max_output_tokens": remaining,
                "reasoning": {"effort": config["reasoning_effort"]},
                "include": ["reasoning.encrypted_content"],
            }
            if tools and len(row["tool_calls"]) < max_calls:
                payload.update(tools=[spec for _, spec in tools.values()], parallel_tool_calls=False)
            row["model_requests"] += 1
            reply = model(payload)
            if reply.get("model") != job["model"]:
                fail("model_snapshot_mismatch")
            usage = reply.get("usage") or {}
            for key in ("input_tokens", "output_tokens"):
                value = usage.get(key)
                if type(value) is not int or value < 0:
                    fail("invalid_model_usage")
                row[key] += value
            if row["output_tokens"] > budget:
                fail("output_budget_exceeded")
            if reply.get("status") != "completed":
                fail("model_incomplete")
            items = reply.get("output")
            if not isinstance(items, list) or any(
                not isinstance(item, dict) or item.get("type") not in {"message", "reasoning", "function_call"}
                for item in items
            ):
                fail("unexpected_model_output")
            calls = [item for item in items if item["type"] == "function_call"]
            if not calls:
                answer = "\n".join(
                    part["text"] for item in items if item["type"] == "message"
                    for part in item.get("content", []) if part.get("type") == "output_text"
                )
                if not answer.strip():
                    fail("no_final_answer")
                row.update(status="ok", answer=answer)
                break
            if len(calls) != 1 or len(row["tool_calls"]) >= max_calls:
                fail("tool_budget_or_parallel_call")
            call = calls[0]
            name, call_id = call.get("name"), call.get("call_id")
            if name not in tools or not isinstance(call_id, str) or not call_id or call_id in seen_calls:
                fail("tool_not_allowed")
            seen_calls.add(call_id)
            args = json.loads(call["arguments"])
            if not isinstance(args, dict):
                fail("invalid_tool_arguments")
            namespace, _ = tools[name]
            pacer.wait()
            row["tool_calls"].append(namespace)
            trace = {"tool": name, "provider": namespace, "arguments_sha256": digest(args), "status": "failed"}
            row["trace"].append(trace)
            try:
                result = servers[namespace].call(name, args)
            finally:
                pacer.finished()
            trace.update(status="ok", result_sha256=digest(result), bytes=len(result.encode()))
            # Replay all response items in order, including encrypted reasoning.
            history.extend(items)
            history.append({"type": "function_call_output", "call_id": call_id, "output": result})
        else:
            fail("turn_budget_exhausted")
    except PilotError as error:
        row["error"] = str(error)
    except (OSError, ValueError, TypeError, KeyError, AttributeError):
        row["error"] = "invalid_response_or_transport"
    row["seconds"] = round(time.monotonic() - started, 3)
    return row


def run(jobs, model, servers, pacer):
    rows = []
    halted = False
    for job in jobs:
        if halted:
            rows.append({
                "job_id": job["job_id"], "model": job["model"],
                "config_sha256": digest(job["config"]), "status": "blocked",
                "tool_calls": [], "error": "previous_run_failed",
            })
            continue
        row = execute_job(job, model, servers, pacer)
        rows.append(row)
        halted = row["status"] != "ok"
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", type=Path, required=True)
    parser.add_argument("--servers", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--confirm-paid-pilot", action="store_true")
    args = parser.parse_args()
    if not args.confirm_paid_pilot:
        parser.error("Explicit confirmation required for paid model calls.")
    key = os.environ.get("OPENAI_API_KEY")
    if not key:
        parser.error("OPENAI_API_KEY is required.")
    try:
        jobs = read_rows(args.plan / "jobs.jsonl")
        assignment = read_rows(args.plan / "private_key.jsonl")
        manifest = json.loads((args.plan / "manifest.json").read_text(encoding="utf-8"))
        require(digest(jobs) == manifest["jobs_sha256"] and digest(assignment) == manifest["key_sha256"], "Plan hash mismatch")
        require(len(jobs) == 4 and len({(r["case_id"], r["replicate"]) for r in assignment}) == 1,
                "Use a one-case, one-replicate four-arm pilot plan.")
        require({r["arm"] for r in assignment} == set(ARMS), "Unbalanced pilot")
        mapping = unique(assignment, "job_id")
        require(set(unique(jobs, "job_id")) == set(mapping), "Assignment mismatch")
        for job in jobs:
            config = job["config"]
            require(job["allowed_tools"] == ARMS[mapping[job["job_id"]]["arm"]], "Tool assignment mismatch")
            require(job["model"] == manifest["model"] and config == manifest["config"], "Configuration mismatch")
            require(config["web_search"] is False and config["memory"] is False and config["fresh_session"] is True, "Isolation required")
            require(type(config["max_tool_calls"]) is int and 0 <= config["max_tool_calls"] <= 8, "Pilot tool-call cap is eight")
            require(type(config["max_output_tokens"]) is int and 16 <= config["max_output_tokens"] <= 32768, "Invalid pilot output budget")
        require(not manifest["model"].startswith("synthetic"), "Specify a real exact model snapshot.")
        settings = json.loads(args.servers.read_text(encoding="utf-8"))
        require(set(settings) == {"cal", "simtho"}, "Configure both providers")
        args.out.mkdir(parents=True, exist_ok=False, mode=0o700)
        with ExitStack() as stack:
            servers = {name: stack.enter_context(McpProcess(name, cfg)) for name, cfg in settings.items()}
            write_object(args.out / "execution.json", {
                "plan_sha256": digest(manifest), "model": manifest["model"],
                "servers": {name: {"server_info": srv.server_info, "tool_schemas": srv.tools,
                                  "schema_sha256": digest(srv.tools)} for name, srv in servers.items()},
                "scope": "exploratory paid four-arm pilot; local private outputs",
            })
            rows = run(jobs, ResponsesModel(key), servers, Pacer())
            write_rows(args.out / "responses.jsonl", rows)
            print(json.dumps({"completed": sum(r["status"] == "ok" for r in rows), "planned": len(rows)}))
            return 0 if all(r["status"] == "ok" for r in rows) else 1
    except (PilotError, OSError, ValueError, TypeError, KeyError):
        # Never print raw provider responses, API error bodies or secrets.
        parser.error("Pilot setup failed; inspect local configuration and plan.")


if __name__ == "__main__":
    raise SystemExit(main())
