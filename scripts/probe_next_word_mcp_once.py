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
                ("positive","ܦ",False,[4571901,17255619]),
                ("negative","ܦ",True,[4615128,4754642,17298936]),
                ("zero","ܬܬܬܬܬܬ",False,[]),
            ]
            for index,(phase,word,exclude,expected) in enumerate(tests,3):
                if index > 3:
                    time.sleep(10.2)
                started = time.monotonic()
                result = request(index,"tools/call",{"name":"simtho_search_cql","arguments":{"cql":cql,"page_size":5,"next_word_filter":{"word":word,"exclude":exclude},"export_tsv":True}})
                body = json.loads(result["content"][0]["text"])
                elapsed = round(time.monotonic()-started,3)
                if result.get("isError"):
                    return {"ok":False,"phase":phase,"error":body.get("error")}
                c=body["concordance"]
                positions=[h["toknum"] for h in c["hits"]]
                operation=('n' if exclude else 'p')+'1>0 1>0 1 [word="'+word+'"]'
                if c["corpus"]!="simthoV4" or positions!=expected or c["reported_occurrences"]!=len(expected) or c["requested_operation_chain"]!=["q"+cql,operation] or c["next_word_filter"]!={"word":word,"exclude":exclude} or body["page_export"]["row_count"]!=len(expected):
                    return {"ok":False,"phase":phase,"error":"identity_chain_count_or_export"}
                if not expected and not body["reported_zero"]:
                    return {"ok":False,"phase":phase,"error":"zero_not_confirmed"}
                print(json.dumps({"phase":phase,"positions":positions,"count":c["reported_occurrences"],"effective_chain_present":c["effective_queries"] is not None,"reported_zero":body["reported_zero"],"seconds":elapsed}),flush=True)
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
