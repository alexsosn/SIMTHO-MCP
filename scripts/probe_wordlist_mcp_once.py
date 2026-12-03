"""Two paced bounded live MCP calls. Prints diagnostics only, never corpus passages.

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
            started = time.monotonic()
            result = request(3, "tools/call", {"name":"simtho_wordlist","arguments":{
                "attribute":"reduced_word","pattern":"ܕܪܕ","limit":5}})
            body = json.loads(result["content"][0]["text"])
            if result.get("isError"):
                return {"ok":False,"phase":"wordlist","error":body.get("error")}
            if body["corpus"] != "simthoV4" or body["attribute"] != "lc" or len(body["rows"]) != 1 or body["rows"][0]["str"] != "ܕܪܕ":
                return {"ok":False,"phase":"wordlist","error":"unexpected_identity"}
            count = body["rows"][0]["frq"]
            print(json.dumps({"phase":"wordlist","count":count,"relative":body["rows"][0]["relfreq"],"coverage":body["row_coverage"],"seconds":round(time.monotonic()-started,3)}),flush=True)
            time.sleep(10.2)
            started = time.monotonic()
            result = request(4, "tools/call", {"name":"simtho_search_cql","arguments":{"cql":'[lc="ܕܪܕ"]',"page_size":1}})
            body = json.loads(result["content"][0]["text"])
            if result.get("isError"):
                return {"ok":False,"phase":"cql","error":body.get("error")}
            c = body["concordance"]
            equivalent = c["corpus"] == "simthoV4" and c["completion"] == "reported_finished" and c["reported_occurrences"] == count and c["reported_fullsize"] == count and c["reported_size_limit"] == 0
            return {"ok":equivalent,"phase":"comparison","wordlist_count":count,"cql_count":c["reported_occurrences"],"cql_fullsize":c["reported_fullsize"],"seconds":round(time.monotonic()-started,3)}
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
