"""Three paced selective extended frequency and display calls. Prints diagnostics only, never corpus passages.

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
            cql = '[word="ܕܪܕ"] within <doc id="Nars:Hom"/>'
            def call(index, name, args):
                started = time.monotonic()
                result = request(index, "tools/call", {"name":name,"arguments":args})
                body = json.loads(result["content"][0]["text"])
                elapsed = round(time.monotonic()-started,3)
                if result.get("isError"):
                    print(json.dumps({"phase":name,"error":body.get("error"),"seconds":elapsed}),flush=True)
                    raise RuntimeError("tool_error")
                return body, elapsed
            for index, (attrs, expected) in enumerate((
                (["genre"], ["doc.Genre"]),
                (["genre","meter","word"], ["doc.Genre","doc.Meter","word"]),
            ),3):
                if index > 3:
                    time.sleep(10.2)
                body, elapsed = call(index,"simtho_frequency",{"corpus":"simthoV4","cql":cql,"attributes":attrs,"limit":5})
                if body["corpus"] != "simthoV4" or body["attributes"] != expected or body["reported_concordance_size"] != 5 or body["reported_total_frequency"] != 5 or len(body["rows"]) != 1 or body["rows"][0]["frq"] != 5 or body["row_coverage"] != "all_reported_rows_returned":
                    return {"ok":False,"phase":"frequency","error":"unexpected_counts_or_identity"}
                print(json.dumps({"phase":"frequency","attributes":expected,"count":5,"coverage":body["row_coverage"],"seconds":elapsed}),flush=True)
            time.sleep(10.2)
            body, elapsed = call(5,"simtho_search_cql",{"corpus":"simthoV4","cql":cql,"include_pos":True,"left_context":3,"right_context":7,"page_size":1})
            c = body["concordance"]
            if c["corpus"] != "simthoV4" or c["echoed_attributes"] != "word,lc,lemma,pos" or c["echoed_left_context"] != "3#" or c["echoed_right_context"] != "7#" or c["reported_occurrences"] != 5 or len(c["hits"]) != 1 or not any(t.get("attr") for t in c["hits"][0]["Kwic"]):
                return {"ok":False,"phase":"display","error":"unexpected_display"}
            print(json.dumps({"phase":"display","attributes":c["echoed_attributes"],"left_context":c["echoed_left_context"],"right_context":c["echoed_right_context"],"count":c["reported_occurrences"],"raw_annotation_present":True,"seconds":elapsed}),flush=True)
            return {"ok":True,"completed":3}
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
