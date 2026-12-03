"""Three paced selective filter and sort calls. Prints diagnostics only, never corpus passages.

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
            explicit = {"cql":cql,"page_size":5}
            typed = {"kind":"word","text":"ܕܪܕ","metadata_filters":[{"field":"document_id","value":"Nars:Hom"},{"field":"author","value":"Narsai"}],"page_size":5,"export_tsv":True}
            baseline = None
            for index,(name,args) in enumerate((("simtho_search_cql",explicit),("simtho_search",typed),("simtho_search_cql",dict(explicit,sort_right_word=True))),3):
                if index > 3:
                    time.sleep(10.2)
                started = time.monotonic()
                result = request(index,"tools/call",{"name":name,"arguments":args})
                body = json.loads(result["content"][0]["text"])
                elapsed = round(time.monotonic()-started,3)
                if result.get("isError"):
                    return {"ok":False,"phase":index,"error":body.get("error")}
                c = body["concordance"]
                positions = [h["toknum"] for h in c["hits"]]
                if c["corpus"] != "simthoV4" or c["reported_occurrences"] != 5 or len(set(positions)) != 5:
                    return {"ok":False,"phase":index,"error":"identity_or_counts"}
                if index == 3:
                    baseline = positions
                elif index == 4:
                    if positions != baseline or body["page_export"]["row_count"] != 5:
                        return {"ok":False,"phase":index,"error":"filter_or_export_mismatch"}
                elif set(positions) != set(baseline) or positions == baseline or c["server_sort"] != "word_after_kwic" or c["effective_queries"] != ["q"+cql,"sword/ 1>0"]:
                    return {"ok":False,"phase":index,"error":"sort_mismatch"}
                print(json.dumps({"phase":index,"count":5,"positions":positions,"server_sort":c.get("server_sort"),"seconds":elapsed}),flush=True)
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
