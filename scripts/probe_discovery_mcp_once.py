"""Four paced public metadata calls. Prints diagnostics only, never corpus passages.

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
            result = request(3, "tools/call", {"name":"simtho_list_corpora","arguments":{}})
            body = json.loads(result["content"][0]["text"])
            if result.get("isError"):
                return {"ok":False,"phase":"list","error":body.get("error")}
            corpora = {row["corpus"]: row for row in body["corpora"]}
            expected = {"simthoV2", "simthoV3b", "simthoV4"}
            if not expected <= corpora.keys() or not all(corpora[c]["user_can_read"] and not corpora[c]["is_error_corpus"] for c in expected):
                return {"ok":False,"phase":"list","error":"missing_or_unreadable_corpus"}
            print(json.dumps({"phase":"list","corpora":{c:corpora[c]["sizes"] for c in sorted(expected)}}),flush=True)
            for index, corpus in enumerate(("simthoV4", "simthoV3b", "simthoV2"),4):
                time.sleep(10.2)
                started = time.monotonic()
                result = request(index, "tools/call", {"name":"simtho_live_corpus_info","arguments":{"corpus":corpus}})
                body = json.loads(result["content"][0]["text"])
                if result.get("isError"):
                    return {"ok":False,"phase":"info","corpus":corpus,"error":body.get("error")}
                if body["corpus"] != corpus or body["sizes"] != corpora[corpus]["sizes"]:
                    return {"ok":False,"phase":"info","corpus":corpus,"error":"identity_or_size_mismatch"}
                print(json.dumps({"phase":"info","corpus":corpus,"attrs":[{"name":a["name"],"id_range":a["id_range"]} for a in body["positional_attributes"]],"structures":len(body["structures"]),"doc_attributes":[a["name"] for st in body["structures"] if st["name"]=="doc" for a in st["attributes"]],"alignments":body["reported_alignment_count"],"subcorpora":body["reported_subcorpus_count"],"seconds":round(time.monotonic()-started,3)}),flush=True)
            return {"ok":True,"completed":4}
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
