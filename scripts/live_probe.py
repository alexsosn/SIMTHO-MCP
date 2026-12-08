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
from urllib.parse import quote


SEDRA_MODES = ("sedra-word", "sedra-lexeme")


def sedra_request(mode, query):
    """Build one explicit SEDRA lookup; never enumerate or follow links."""
    query = query.strip() if isinstance(query, str) else ""
    if not query:
        raise ValueError("An explicit SEDRA query is required")
    if mode == "sedra-word":
        return "sedra_lookup_word", {"query": query}
    if mode == "sedra-lexeme":
        if not query.isascii() or not query.isdecimal() or len(query) > 20:
            raise ValueError("A positive numeric SEDRA lexeme ID is required")
        identifier = int(query)
        if not 0 < identifier <= 2**64 - 1:
            raise ValueError("SEDRA lexeme ID out of range")
        return "sedra_get_lexeme", {"lexeme_id": identifier}
    raise ValueError("Unknown SEDRA probe mode")


def summarize_sedra(body, mode, args, elapsed):
    """Check the documented IV shape independently; emit no record contents."""
    failure = {"ok": False, "error": "unexpected_sedra_shape", "seconds": elapsed}
    if mode not in SEDRA_MODES or not isinstance(body, dict):
        return failure
    word_mode = mode == "sedra-word"
    identifier = args["query"] if word_mode else str(args["lexeme_id"])
    path = "word" if word_mode else "lexeme"
    expected_url = "https://sedra.bethmardutho.org/api/" + path + "/" + quote(identifier, safe="") + ".json"
    if (
        body.get("provider") != "SEDRA, Beth Mardutho: The Syriac Institute"
        or body.get("source_url") != expected_url
        or body.get("data_license") != "CC BY-NC 4.0"
    ):
        return failure
    payload = body.get("payload")
    if os.environ.get("SEDRA_SHAPE_ONLY") == "1":
        # Strict allowlist: types, presence and equality flags only, no values
        # or dynamic upstream keys, even for an unexpected/error object.
        keys = ("id", "lexeme", "word", "syriac", "root", "glosses", "words",
                "forms", "category", "pos", "etymologies", "error", "message")
        def shape(record):
            if not isinstance(record, dict):
                return {"type": type(record).__name__}
            fields = {}
            for key in keys:
                if key not in record:
                    continue
                value = record[key]
                info = {"type": type(value).__name__}
                if isinstance(value, dict):
                    info["id_type"] = type(value.get("id")).__name__
                    info["id_matches_query"] = type(value.get("id")) is int and str(value["id"]) == identifier
                    info["syriac_type"] = type(value.get("syriac")).__name__
                if key == "id":
                    info["matches_query"] = type(value) is int and str(value) == identifier
                if key == "syriac":
                    info["nonempty"] = isinstance(value, str) and bool(value.strip())
                fields[key] = info
            return {"type": "dict", "field_count": len(record), "fields": fields}
        result = {"ok": False, "error": "shape_only_not_validated", "seconds": elapsed,
                  "payload_type": type(payload).__name__}
        if isinstance(payload, list):
            result["record_count"] = len(payload)
            result["sample_shapes"] = [shape(record) for record in payload[:3]]
        else:
            result["shape"] = shape(payload)
        return result
    if word_mode and isinstance(payload, list):
        records = payload
    elif not word_mode and isinstance(payload, dict):
        records = [payload]
    else:
        return failure
    if not records:
        return {"ok": False, "error": "no_probe_records", "seconds": elapsed}

    def ref_id(record, key):
        ref = record.get(key)
        value = ref.get("id") if isinstance(ref, dict) else None
        return value if type(value) is int and value > 0 else None

    for record in records:
        if not isinstance(record, dict):
            return failure
        syriac = record.get("syriac")
        if not isinstance(syriac, str) or not syriac.strip():
            return failure
        if ref_id(record, "lexeme") is None or (word_mode and ref_id(record, "word") is None):
            return failure
    id_verified = None
    if identifier.isascii() and identifier.isdecimal():
        key = "word" if word_mode else "lexeme"
        id_verified = len(records) == 1 and ref_id(records[0], key) == int(identifier)
        if not id_verified:
            return {"ok": False, "error": "sedra_id_mismatch", "seconds": elapsed}
    return {
        "ok": True, "seconds": elapsed, "mode": mode,
        "records": len(records),
        "unique_lexemes": len({ref_id(record, "lexeme") for record in records}),
        "id_verified": id_verified,
    }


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
            if mode in SEDRA_MODES:
                name, args = sedra_request(mode, query)
            elif mode == "frequency":
                name, args = "simtho_frequency", {
                    "cql": query, "attributes": ["document_id", "word"],
                    "page": 1, "limit": 5,
                }
            elif mode == "cql":
                name, args = "simtho_search_cql", {"cql": query}
            else:
                name, args = "simtho_search", {"text": query}
            if mode in ("basic", "cql"):
                args.update(page=1, page_size=1)
            started = time.monotonic()
            result = request(3, "tools/call", {"name": name, "arguments": args})
            elapsed = round(time.monotonic() - started, 3)
            body = json.loads(result["content"][0]["text"])
            if result.get("isError"):
                return {"ok": False, "error": body.get("error"), "seconds": elapsed}
            if mode in SEDRA_MODES:
                return summarize_sedra(body, mode, args, elapsed)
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
    parser.add_argument("--query")
    parser.add_argument("--mode", choices=["basic", "cql", "frequency", *SEDRA_MODES], default="basic")
    parser.add_argument("--confirm-reviewed-access", action="store_true")
    args = parser.parse_args()
    if args.mode in SEDRA_MODES:
        try:
            sedra_request(args.mode, args.query)
        except ValueError as exc:
            parser.error(str(exc))
    elif args.query is None:
        args.query = "ܕܪܕ"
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
