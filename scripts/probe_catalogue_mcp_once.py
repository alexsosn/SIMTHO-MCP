"""Three paced selective document metadata queries. Prints diagnostics only, never corpus passages.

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
            def call(index, name, args):
                started = time.monotonic()
                result = request(index, "tools/call", {"name":name,"arguments":args})
                body = json.loads(result["content"][0]["text"])
                elapsed = round(time.monotonic()-started,3)
                if result.get("isError"):
                    print(json.dumps({"phase":name,"error":body.get("error"),"seconds":elapsed}),flush=True)
                    raise RuntimeError("tool_error")
                return body, elapsed

            body, elapsed = call(3, "simtho_list_documents", {
                "corpus":"simthoV4","field":"document_id","value":"Nars:Hom","limit":2})
            rows = body["records"]
            if body["corpus"] != "simthoV4" or len(rows) != 2 or len({row["token_position"] for row in rows}) != 2 or any(row["document_id"] != "Nars:Hom" or row["author"] != "Narsai" or row["working_title"] != "Homilies" or row["corpus"] != "simthoV4" for row in rows):
                return {"ok":False,"phase":"exact_id","error":"unexpected_identity"}
            if any(key in body for key in ("hits","concordance","Lines","Kwic")):
                return {"ok":False,"phase":"exact_id","error":"unexpected_passages"}
            print(json.dumps({"phase":"exact_id","records":rows,"coverage":body["result_coverage"],"seconds":elapsed}),flush=True)
            time.sleep(10.2)
            hit = rows[0]
            meta, elapsed = call(4,"simtho_hit_metadata",{"corpus":hit["corpus"],"document_id":hit["document_id"],"token_position":hit["token_position"]})
            fields = meta["citation_fields"]
            if meta["corpus"] != hit["corpus"] or meta["token_position"] != hit["token_position"] or meta["document_id"] != hit["document_id"] or fields["doc.Author"].get("value") != hit["author"] or fields["doc.WorkingTitle"].get("value") != hit["working_title"]:
                return {"ok":False,"phase":"fullref","error":"metadata_mismatch"}
            print(json.dumps({"phase":"fullref","fields":len(meta["fields"]),"identity_matches":True,"seconds":elapsed}),flush=True)
            time.sleep(10.2)
            body, elapsed = call(5,"simtho_list_documents",{"corpus":"simthoV4","field":"author","value":"Nars","prefix":True,"limit":2})
            rows = body["records"]
            if body["corpus"] != "simthoV4" or not 1<=len(rows)<=2 or any(row["corpus"] != "simthoV4" or not row["author"].startswith("Nars") for row in rows):
                return {"ok":False,"phase":"author_prefix","error":"unexpected_identity"}
            print(json.dumps({"phase":"author_prefix","count":body["reported_occurrences"],"records":rows,"coverage":body["result_coverage"],"seconds":elapsed}),flush=True)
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
