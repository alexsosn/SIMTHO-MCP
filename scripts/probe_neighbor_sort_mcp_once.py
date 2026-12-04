"""Three paced selective next-token filter calls. Prints diagnostics only, never corpus passages.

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
            tests = [
                ("previous_positive","previous_word_filter","ܐܝܢܐ",False,False,[4754642]),
                ("previous_negative","previous_word_filter","ܐܝܢܐ",True,False,[4571901,4615128,17255619,17298936]),
                ("combined","next_word_filter","ܦ",True,True,[4754642,4615128,17298936]),
            ]
            for index,(phase,field,word,exclude,sort,expected) in enumerate(tests,3):
                if index > 3:
                    time.sleep(10.2)
                started = time.monotonic()
                filt={"word":word,"exclude":exclude}
                args={"cql":cql,"page_size":5,field:filt,"sort_right_word":sort,"export_tsv":True}
                result=request(index,"tools/call",{"name":"simtho_search_cql","arguments":args})
                body=json.loads(result["content"][0]["text"])
                elapsed=round(time.monotonic()-started,3)
                if result.get("isError"):
                    return {"ok":False,"phase":phase,"error":body.get("error")}
                c=body["concordance"]
                positions=[h["toknum"] for h in c["hits"]]
                bounds="-1 -1 -1" if field=="previous_word_filter" else "1>0 1>0 1"
                operation=('n' if exclude else 'p')+bounds+' [word="'+word+'"]'
                chain=["q"+cql,operation]+(["sword/ 1>0"] if sort else [])
                if c["corpus"]!="simthoV4" or positions!=expected or c["reported_occurrences"]!=len(expected) or c["requested_operation_chain"]!=chain or c["effective_queries"]!=chain or c[field]!=filt or c["server_sort"]!=("word_after_kwic" if sort else None) or body["page_export"]["row_count"]!=len(expected):
                    return {"ok":False,"phase":phase,"error":"identity_chain_count_or_export"}
                print(json.dumps({"phase":phase,"positions":positions,"count":c["reported_occurrences"],"seconds":elapsed}),flush=True)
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
