"""Offline check that SIMTHO-MCP and CAL-MCP can use each other's data over stdio.

Usage: python3 scripts/interop_check.py path/to/simtho-mcp path/to/cal-mcp
Needs CAL-MCP 0.5.1 or newer. Uses synthetic SEDRA rows and local operations only; no request to any provider.
"""
import json
import queue
import subprocess
import sys
import tempfile
import threading

from smoke import write_synthetic_release


class Server:
    def __init__(self, *command):
        self.process = subprocess.Popen(
            command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL, text=True, encoding="utf-8", bufsize=1,
        )
        self.lines = queue.Queue()
        self.last_id = 0
        threading.Thread(target=self._read, daemon=True).start()
        self._request("initialize", {
            "protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": {"name": "interop-check", "version": "0.1.0"},
        })
        self._send({"method": "notifications/initialized"})

    def _read(self):
        for line in self.process.stdout:
            self.lines.put(line)
        self.lines.put(None)

    def _send(self, message):
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")

    def _request(self, method, params):
        self.last_id += 1
        self._send({"id": self.last_id, "method": method, "params": params})
        while True:
            line = self.lines.get(timeout=30)
            assert line is not None, "Server exited before response"
            response = json.loads(line)
            if response.get("id") == self.last_id:
                assert "error" not in response, response
                return response["result"]

    def call(self, name, **arguments):
        result = self._request("tools/call", {"name": name, "arguments": arguments})
        assert isinstance(result.get("structuredContent"), dict), (name, result)
        return result

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.process.terminate()
        self.process.wait(timeout=10)


def convert(cal, value, target):
    word, = cal.call("cal_convert_script", value=value, target=target)["structuredContent"]["words"]
    candidate, = word["candidates"]
    return candidate


def main():
    simtho_command, cal_command = sys.argv[1:]
    with tempfile.TemporaryDirectory() as folder:
        write_synthetic_release(folder)
        with Server(simtho_command, "--offline", "--sedra-data", folder) as simtho, Server(cal_command) as cal:
            # Syriac word -> CAL code -> SEDRA word -> SEDRA lexeme.
            code = convert(cal, "ܒ", "cal_code")
            found = simtho.call("sedra_local_search", query=code, mode="cal_code", kind="word")
            row, = found["structuredContent"]["records"]
            assert row["syriac"] == "ܒ", row
            lexeme = simtho.call("sedra_local_get", kind="lexeme", id=row["lexeme_id"])
            headword = lexeme["structuredContent"]["record"]["syriac"]

            # SEDRA headword and CAL code -> a SIMTHO query.
            assert convert(cal, code, "syriac") == headword
            for text in (headword, convert(cal, "mlk)", "syriac")):
                query = simtho.call("simtho_preview_query", kind="reduced_word", text=text)
                assert query["structuredContent"] == {"cql": f'[lc="{text}"]', "executed": False}

            # A vocalized form needs conversion before a reduced search, and round-trips.
            vocalized = "ܡܰܠܟܳܐ"
            refused = simtho.call("simtho_preview_query", kind="reduced_word", text=vocalized)
            assert refused.get("isError"), refused
            code = convert(cal, vocalized, "cal_code")
            assert code == "malkA)", f"got {code}; vowels need CAL-MCP 0.5.1 or newer"

            # Both servers report errors as structured content.
            failed = cal.call("cal_convert_script", value="&hd", target="syriac")
            assert failed.get("isError") and failed["structuredContent"]["error"], failed
    print("Interoperability check passed (offline, synthetic data).")


if __name__ == "__main__":
    main()
