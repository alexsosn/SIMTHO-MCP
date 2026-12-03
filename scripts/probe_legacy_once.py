"""Up to four paced legacy corpus queries. Prints diagnostics only, never corpus passages.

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
            index = 3
            completed = 0
            for corpus in ("simthoV3b", "simthoV2"):
                if index > 3:
                    time.sleep(10.2)
                started = time.monotonic()
                result = request(index, "tools/call", {"name":"simtho_search","arguments":{
                    "corpus":corpus,"text":"ܕܪܕ","kind":"word","page_size":1}})
                body = json.loads(result["content"][0]["text"])
                if result.get("isError"):
                    return {"ok":False,"phase":"search","corpus":corpus,"error":body.get("error")}
                c = body["concordance"]
                locators = body["source_locators"]
                if c["corpus"] != corpus or len(locators) != 1 or locators[0]["corpus"] != corpus:
                    return {"ok":False,"phase":"search","corpus":corpus,"error":"identity_or_missing_hit"}
                hit = locators[0]
                if not hit["document_id"] or hit["token_position"] is None:
                    return {"ok":False,"phase":"search","corpus":corpus,"error":"missing_locator"}
                print(json.dumps({"phase":"search","corpus":corpus,"reported_version":c["reported_version"],"count":c["reported_occurrences"],"document_id":hit["document_id"],"token_position":hit["token_position"],"seconds":round(time.monotonic()-started,3)}),flush=True)
                index += 1
                completed += 1
                time.sleep(10.2)
                started = time.monotonic()
                result = request(index, "tools/call", {"name":"simtho_hit_metadata","arguments":{
                    "corpus":corpus,"document_id":hit["document_id"],"token_position":hit["token_position"]}})
                body = json.loads(result["content"][0]["text"])
                if result.get("isError"):
                    return {"ok":False,"phase":"metadata","corpus":corpus,"error":body.get("error")}
                if body["corpus"] != corpus or body["document_id"] != hit["document_id"] or body["token_position"] != hit["token_position"]:
                    return {"ok":False,"phase":"metadata","corpus":corpus,"error":"identity_mismatch"}
                print(json.dumps({"phase":"metadata","corpus":corpus,"fields":len(body["fields"]),"seconds":round(time.monotonic()-started,3)}),flush=True)
                index += 1
                completed += 1
            return {"ok":True,"completed":completed}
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
