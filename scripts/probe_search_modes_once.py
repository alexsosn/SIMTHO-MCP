"""Five sequential bounded MCP diagnostic calls. Prints diagnostics only, never corpus passages.

Not run by CI. Review provider access conditions before use.
"""
import argparse
import json
import os
import queue
import subprocess
import threading
import time


def probe(binary):
    with subprocess.Popen(
        [binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        text=True, encoding="utf-8", bufsize=1,
    ) as proc:
        lines = queue.Queue()

        def read():
            for line in proc.stdout:
                lines.put(line)
            lines.put(None)

        threading.Thread(target=read, daemon=True).start()

        def send(message):
            proc.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
            proc.stdin.flush()

        def request(index, method, params):
            send({"id": index, "method": method, "params": params})
            deadline = time.monotonic() + 30
            for _ in range(20):
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    raise RuntimeError("MCP response timed out")
                line = lines.get(timeout=remaining)
                if line is None:
                    raise RuntimeError("MCP server exited early")
                result = json.loads(line)
                if result.get("id") == index:
                    if "error" in result:
                        raise RuntimeError("MCP protocol error")
                    return result["result"]
            raise RuntimeError("No matching MCP response")

        try:
            request(1, "initialize", {
                "protocolVersion": "2025-11-25", "capabilities": {},
                "clientInfo": {"name": "simtho-live-probe", "version": "0.1.0"},
            })
            send({"method": "notifications/initialized"})
            status = request(2, "tools/call", {
                "name": "simtho_status", "arguments": {},
            })
            if "Live access configured" not in status["content"][0]["text"]:
                raise RuntimeError("Live access is not configured")
            query = '[word="ܕܪܕ"] within <doc id="Nars:Hom"/>'
            tests = [
                ("page_one", "simtho_search_cql", {"cql": query, "page": 1}),
                ("page_two", "simtho_search_cql", {"cql": query, "page": 2}),
                ("impossible_conjunction", "simtho_search_cql", {
                    "cql": '[word="ܕܪܕ" & word="ܡܠܟܐ"] within <doc id="Nars:Hom"/>'}),
                ("lemma", "simtho_search", {"kind": "lemma", "text": "ܐܣܛܠܐ"}),
                ("reduced_phrase", "simtho_search", {"kind": "reduced_phrase", "text": "ܡܠܬܐ ܕܐܠܗܐ"}),
            ]
            first = None
            for index, (label, tool, args) in enumerate(tests):
                if index:
                    time.sleep(10.2)
                args["page_size"] = 1
                started = time.monotonic()
                result = request(index + 3, "tools/call", {"name": tool, "arguments": args})
                body = json.loads(result["content"][0]["text"])
                elapsed = round(time.monotonic() - started, 3)
                if result.get("isError"):
                    print(json.dumps({"test": label, "ok": False, "error": body.get("error"), "seconds": elapsed}), flush=True)
                    return {"ok": False, "completed": index}
                c = body["concordance"]
                hits = c["hits"]
                positions = [h.get("toknum") for h in hits]
                summary = {
                    "test": label, "ok": True, "seconds": elapsed, "corpus": c["corpus"],
                    "page": c["page"], "page_size": c["page_size"],
                    "occurrences": c["reported_occurrences"], "fullsize": c["reported_fullsize"],
                    "size_limit": c["reported_size_limit"], "completion": c["completion"],
                    "returned": len(hits), "positions": positions,
                    "hit_lengths": [h.get("hitlen") for h in hits],
                    "coverage": body["result_coverage"], "reported_zero": body["reported_zero"],
                    "requested_query": c["requested_query"], "effective_queries": c["effective_queries"],
                }
                print(json.dumps(summary, ensure_ascii=True), flush=True)
                if c["corpus"] != "simthoV4" or c["page"] != args.get("page", 1) or len(hits) > 1:
                    return {"ok": False, "completed": index, "reason": "identity_or_bounds"}
                if label == "page_one":
                    if len(positions) != 1 or positions[0] is None or body["reported_zero"] or c["reported_occurrences"] != 5:
                        return {"ok": False, "completed": index, "reason": "known_query_changed"}
                    first = positions[0]
                elif label == "page_two":
                    if len(positions) != 1 or positions[0] is None or positions[0] == first or c["reported_occurrences"] != 5 or body["result_coverage"] != "subset":
                        return {"ok": False, "completed": index, "reason": "pagination"}
                elif label == "impossible_conjunction":
                    if hits or not body["reported_zero"]:
                        return {"ok": False, "completed": index, "reason": "zero_semantics"}
                elif label == "reduced_phrase":
                    if any(h.get("hitlen") != 2 for h in hits):
                        return {"ok": False, "completed": index, "reason": "phrase_length"}
            return {"ok": True, "completed": len(tests)}
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary")
    parser.add_argument("--confirm-reviewed-access", action="store_true")
    args = parser.parse_args()
    if not args.confirm_reviewed_access or any(
        os.environ.get(key) != "1"
        for key in ("SIMTHO_ENABLE_LIVE", "SIMTHO_ACCESS_POLICY_REVIEWED")
    ):
        parser.error("Live probe requires reviewed access, both environment flags, and explicit confirmation.")
    try:
        result = probe(args.binary)
    except (OSError, ValueError, KeyError, TypeError, RuntimeError, queue.Empty):
        # Do not log raw upstream responses, queries, or URLs.
        result = {"ok": False, "error": "probe_failed"}
    print(json.dumps(result, indent=2))
    raise SystemExit(0 if result["ok"] else 1)


if __name__ == "__main__":
    main()
