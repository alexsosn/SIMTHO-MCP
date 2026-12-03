"""One opt-in live MCP call. Prints diagnostics only, never corpus passages.

Not run by CI. Review provider access conditions before use.
"""
import argparse
import json
import os
import queue
import subprocess
import threading
import time


def probe(binary, query, mode):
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
            if mode == "frequency":
                name, args = "simtho_frequency", {
                    "cql": query, "attributes": ["document_id", "word"],
                    "page": 1, "limit": 5,
                }
            elif mode == "cql":
                name, args = "simtho_search_cql", {"cql": query}
            else:
                name, args = "simtho_search", {"text": query}
            if mode != "frequency":
                args.update(page=1, page_size=1)
            started = time.monotonic()
            result = request(3, "tools/call", {"name": name, "arguments": args})
            elapsed = round(time.monotonic() - started, 3)
            body = json.loads(result["content"][0]["text"])
            if result.get("isError"):
                return {"ok": False, "error": body.get("error"), "seconds": elapsed}
            if mode == "frequency":
                return {
                    "ok": True, "seconds": elapsed, "corpus": body["corpus"],
                    "attributes": body["attributes"],
                    "reported_total_rows": body["reported_total_rows"],
                    "reported_total_frequency": body["reported_total_frequency"],
                    "reported_concordance_size": body["reported_concordance_size"],
                    "row_coverage": body["row_coverage"],
                    "returned_rows": len(body["rows"]),
                    "returned_frequency_sum": sum(row["frq"] for row in body["rows"]),
                    "api_version": body["api_version"],
                }
            concordance = body["concordance"]
            hits = concordance["hits"]
            return {
                "ok": True,
                "seconds": elapsed,
                "corpus": concordance["corpus"],
                "api_version": concordance.get("api_version"),
                "manatee_version": concordance.get("manatee_version"),
                "reported_occurrences": concordance["reported_occurrences"],
                "completion": concordance["completion"],
                "returned_hits": len(hits),
                "reported_zero": body["reported_zero"],
                "hits_with_references": sum(bool(hit.get("Refs")) for hit in hits),
                "hits_with_image_links": sum(
                    any(link.get("mediatype") == "image" for link in (hit.get("Links") or []))
                    for hit in hits
                ),
            }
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
    parser.add_argument("--query", default="ܕܪܕ")
    parser.add_argument("--mode", choices=["basic", "cql", "frequency"], default="basic")
    parser.add_argument("--confirm-reviewed-access", action="store_true")
    args = parser.parse_args()
    if args.mode == "frequency" and args.query == "ܕܪܕ":
        parser.error("Frequency mode requires an explicit selective CQL query.")
    if not args.confirm_reviewed_access or any(
        os.environ.get(key) != "1"
        for key in ("SIMTHO_ENABLE_LIVE", "SIMTHO_ACCESS_POLICY_REVIEWED")
    ):
        parser.error("Live probe requires reviewed access, both environment flags, and explicit confirmation.")
    try:
        result = probe(args.binary, args.query, args.mode)
    except (OSError, ValueError, KeyError, TypeError, RuntimeError, queue.Empty):
        # Do not log raw upstream responses, queries, or URLs.
        result = {"ok": False, "error": "probe_failed"}
    print(json.dumps(result, indent=2))
    raise SystemExit(0 if result["ok"] else 1)


if __name__ == "__main__":
    main()
