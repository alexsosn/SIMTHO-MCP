"""Synthetic stdio server for runner tests only; never contacts any provider."""
import json
import os
import sys

namespace = sys.argv[1]
for line in sys.stdin:
    msg = json.loads(line)
    if "id" not in msg:
        continue
    method = msg["method"]
    if method == "initialize":
        result = {"protocolVersion": "2025-11-25", "serverInfo": {"name": namespace, "version": "synthetic"}, "capabilities": {"tools": {}}}
    elif method == "tools/list":
        result = {"tools": [{"name": namespace + "_lookup", "description": "Synthetic lookup", "inputSchema": {"type": "object", "properties": {"word": {"type": "string"}}}}]}
    elif method == "tools/call":
        args = msg["params"]["arguments"]
        result = {"isError": args.get("word") == "FAIL", "content": [{"type": "text", "text": "synthetic evidence"}]}
        if "OPENAI_API_KEY" in os.environ:
            result["isError"] = True
    else:
        result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": msg["id"], "result": result}), flush=True)
