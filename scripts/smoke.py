"""Offline MCP stdio smoke test; no third-party Python dependencies."""
import gzip
import hashlib
import json
import os
import queue
import subprocess
import sys
import tempfile
import threading
from pathlib import Path


def test_sedra_probe_contract():
    # Synthetic records only; the probe must never print lexical content.
    from live_probe import sedra_request, summarize_sedra

    name, args = sedra_request("sedra-word", "100")
    assert name == "sedra_lookup_word" and args == {"query": "100"}
    word = {
        "provider": "SEDRA, Beth Mardutho: The Syriac Institute",
        "source_url": "https://sedra.bethmardutho.org/api/word/100.json",
        "data_license": "CC BY-NC 4.0",
        "payload": [{
            "word": {"id": 100}, "lexeme": {"id": 1},
            "syriac": "ܐܒܪܐ", "glosses": {"English": ["SYNTHETIC"]},
        }],
    }
    result = summarize_sedra(word, "sedra-word", args, 0.1)
    assert result["ok"] and result["records"] == 1 and result["id_verified"], result
    assert "SYNTHETIC" not in json.dumps(result) and "payload" not in result
    word["payload"][0]["error"] = "synthetic failure"
    assert not summarize_sedra(word, "sedra-word", args, 0.1)["ok"]
    word["payload"][0]["error"] = None
    assert summarize_sedra(word, "sedra-word", args, 0.1)["ok"]
    for invalid in ("N/A", "123", "ܰ", "   "):
        word["payload"][0]["syriac"] = invalid
        assert not summarize_sedra(word, "sedra-word", args, 0.1)["ok"]
    word["payload"][0]["syriac"] = "ܐܒܪܐ"
    word["payload"][0]["word"]["id"] = 101
    assert not summarize_sedra(word, "sedra-word", args, 0.1)["ok"]
    word["payload"] = []
    assert not summarize_sedra(word, "sedra-word", args, 0.1)["ok"]
    word["payload"] = [{"id": 100, "syriac": "ܐܒܪܐ"}]
    assert not summarize_sedra(word, "sedra-word", args, 0.1)["ok"]

    name, args = sedra_request("sedra-lexeme", "1")
    assert name == "sedra_get_lexeme" and args == {"lexeme_id": 1}
    lexeme = {
        "provider": word["provider"], "data_license": word["data_license"],
        "source_url": "https://sedra.bethmardutho.org/api/lexeme/1.json",
        "payload": [{"lexeme": {"id": 1}, "syriac": "ܐܒܪܐ"}],
    }
    assert summarize_sedra(lexeme, "sedra-lexeme", args, 0.1)["id_verified"]
    original = lexeme["payload"]
    lexeme["payload"] = original[0]
    assert not summarize_sedra(lexeme, "sedra-lexeme", args, 0.1)["ok"]
    lexeme["payload"] = [original[0], original[0]]
    assert not summarize_sedra(lexeme, "sedra-lexeme", args, 0.1)["ok"]
    lexeme["payload"] = [{"lexeme": {"id": 2}, "syriac": "ܐܒܪܐ"}]
    assert not summarize_sedra(lexeme, "sedra-lexeme", args, 0.1)["ok"]
    lexeme["payload"] = original
    lexeme["source_url"] = "https://example.invalid/api/lexeme/1.json"
    assert not summarize_sedra(lexeme, "sedra-lexeme", args, 0.1)["ok"]

    name, args = sedra_request("sedra-word", "ܡܠܟܐ")
    word["source_url"] = "https://sedra.bethmardutho.org/api/word/%DC%A1%DC%A0%DC%9F%DC%90.json"
    word["payload"] = [
        {"word": {"id": 100}, "lexeme": {"id": 1}, "syriac": "ܡܠܟܐ"},
        {"word": {"id": 101}, "lexeme": {"id": 2}, "syriac": "ܡܠܟܐ"},
    ]
    result = summarize_sedra(word, "sedra-word", args, 0.1)
    assert result["ok"] and result["records"] == 2 and result["unique_lexemes"] == 2
    assert result["id_verified"] is None

    for value in ("0", "-1", "abc", "18446744073709551616"):
        try:
            sedra_request("sedra-lexeme", value)
        except ValueError:
            pass
        else:
            raise AssertionError("Invalid probe lexeme ID accepted")


def write_synthetic_release(folder):
    # The columns and file list SEDRA documents, with invented rows.
    tables = {
        "lexemes": [{"id": 7, "syriac": "ܒ", "transliteration_cal": "b"}],
        "words": [{"id": 20, "lexeme_id": 7, "syriac": "ܒ", "syr_key": "ܒ", "transliteration_cal": "b"}],
        "glosses": [{"id": 1, "lexeme_id": 7, "language_id": 10, "meaning": "invented"}],
        "languages": [{"id": 10, "name": "English"}],
    }
    files = []
    for name, rows in tables.items():
        body = gzip.compress("".join(json.dumps(row, ensure_ascii=False) + "\n" for row in rows).encode())
        Path(folder, f"{name}.jsonl.gz").write_bytes(body)
        files.append({"path": f"/releases/v0.0/{name}.jsonl.gz", "rows": len(rows),
                      "bytes": len(body), "sha256": hashlib.sha256(body).hexdigest()})
    Path(folder, "release.json").write_text(json.dumps({"files": files}))


def main():
    with tempfile.TemporaryDirectory() as folder:
        write_synthetic_release(folder)
        run(folder)


def run(sedra_folder):
    test_sedra_probe_contract()
    env = dict(os.environ)
    env.pop("SIMTHO_ENABLE_LIVE", None)
    env.pop("SIMTHO_ACCESS_POLICY_REVIEWED", None)
    binary = sys.argv[1]
    for flag, expected in [("--help", "Usage: simtho-mcp"), ("--version", "simtho-mcp ")]:
        cli = subprocess.run([binary, flag], capture_output=True, text=True, encoding="utf-8", env=env, timeout=10)
        assert cli.returncode == 0 and cli.stdout.startswith(expected if flag == "--version" else "SIMTHO-MCP"), cli
        assert expected in cli.stdout, cli
    invalid_cli = subprocess.run([binary, "--unknown"], capture_output=True, text=True, encoding="utf-8", env=env, timeout=10)
    assert invalid_cli.returncode != 0 and not invalid_cli.stdout, invalid_cli
    # Explicit offline mode must override legacy environment settings.
    env.update(SIMTHO_ENABLE_LIVE="1", SIMTHO_ACCESS_POLICY_REVIEWED="1")
    with subprocess.Popen(
        [binary, "--offline", "--sedra-data", sedra_folder], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        text=True, encoding="utf-8", bufsize=1, env=env,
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
            for _ in range(20):
                line = lines.get(timeout=10)
                assert line is not None, "Server exited before response"
                response = json.loads(line)
                if response.get("id") == index:
                    assert "error" not in response, response
                    return response["result"]
            raise AssertionError("No matching response")

        try:
            request(1, "initialize", {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "offline-smoke", "version": "0.1.0"},
            })
            send({"method": "notifications/initialized"})
            tools = request(2, "tools/list", {})
            names = {tool["name"] for tool in tools["tools"]}
            assert names == {"simtho_status", "simtho_preview_query",
                             "simtho_search", "simtho_search_cql", "simtho_corpus_info",
                             "simtho_hit_metadata", "simtho_frequency", "simtho_get_context", "simtho_wordlist", "simtho_list_corpora", "simtho_live_corpus_info", "simtho_metadata_values", "simtho_list_documents", "simtho_collocations", "simtho_keywords", "sedra_lookup_word", "sedra_get_lexeme", "sedra_get_root", "sedra_local_search", "sedra_local_get", "sedra_match_cal_entry", "simtho_live_status"}, names
            result = request(3, "tools/call", {
                "name": "simtho_preview_query",
                "arguments": {"kind": "word", "text": "ܐܣܛܠܐ"},
            })
            assert not result.get("isError"), result
            assert "UNEXECUTED" in result["content"][0]["text"], result
            assert '[word="ܐܣܛܠܐ"]' in result["content"][0]["text"], result
            assert result["structuredContent"] == {"cql": '[word="ܐܣܛܠܐ"]', "executed": False}, result
            found = request(24, "tools/call", {
                "name": "sedra_local_search",
                "arguments": {"query": "b", "mode": "cal_code", "kind": "word"},
            })["structuredContent"]
            assert found["total"] == 1 and found["records"][0]["lexeme_id"] == 7, found
            assert found["provenance"]["release"] == "v0.0", found
            lexeme = request(25, "tools/call", {
                "name": "sedra_local_get", "arguments": {"kind": "lexeme", "id": 7},
            })["structuredContent"]
            assert lexeme["found"] and lexeme["record"]["syriac"] == "ܒ", lexeme
            assert lexeme["details"]["meanings"] == [{"language": "English", "meaning": "invented", "source_id": None}], lexeme
            assert "roots" in lexeme["missing_tables"] and "glosses" not in lexeme["missing_tables"], lexeme
            meaning = request(27, "tools/call", {
                "name": "sedra_local_search",
                "arguments": {"query": "Invented", "mode": "meaning", "kind": "lexeme"},
            })["structuredContent"]
            assert [d["id"] for d in meaning["details"]] == [7], meaning
            links = request(28, "tools/call", {
                "name": "sedra_match_cal_entry",
                "arguments": {"lemma_key": "b N", "headwords": ["b"], "gloss": "an invented thing"},
            })["structuredContent"]["links"]
            assert [(x["to"]["id"], x["strength"]) for x in links] == [("7", "strong")], links
            missing = request(26, "tools/call", {
                "name": "sedra_local_get", "arguments": {"kind": "word", "id": 7},
            })["structuredContent"]
            assert missing["found"] is False and missing["record"] is None, missing
            invalid = request(4, "tools/call", {
                "name": "simtho_preview_query",
                "arguments": {"kind": "word", "text": ".*"},
            })
            assert invalid.get("isError"), invalid
            reduced = request(5, "tools/call", {
                "name": "simtho_preview_query",
                "arguments": {"kind": "reduced_word", "text": "ܐܣܛܠܐ"},
            })
            assert not reduced.get("isError"), reduced
            assert '[lc="ܐܣܛܠܐ"]' in reduced["content"][0]["text"], reduced
            status = request(6, "tools/call", {
                "name": "simtho_status", "arguments": {},
            })
            assert "simthoV4" in status["content"][0]["text"], status
            assert "No live retrieval" in status["content"][0]["text"], status
            gate = request(23, "tools/call", {
                "name": "simtho_live_status", "arguments": {},
            })
            assert not gate.get("isError"), gate
            gate = json.loads(gate["content"][0]["text"])
            assert gate["state"] == "offline", gate
            assert gate["provider_availability_checked"] is False, gate
            assert "remaining_ms" not in gate, gate
            for index, name, args in [
                (7, "simtho_search", {"text": "ܡܠܟܐ"}),
                (8, "simtho_search_cql", {"cql": '[lemma="ܡܠܟܐ"]'}),
                (11, "simtho_hit_metadata", {"token_position": 42, "document_id": "SYNTHETIC"}),
                (12, "simtho_frequency", {"cql": '[word="ܡܠܟܐ"]', "attributes": ["document_id", "word"]}),
                (13, "simtho_get_context", {"token_position": 42, "hit_length": 1}),
                (14, "simtho_wordlist", {"attribute": "reduced_word", "pattern": "ܡܠܟܐ"}),
                (15, "simtho_list_corpora", {}),
                (16, "simtho_live_corpus_info", {"corpus": "simthoV4"}),
                (17, "simtho_metadata_values", {"attribute": "document_id", "value": "Nars:Hom"}),
                (18, "simtho_list_documents", {"field": "document_id", "value": "Nars:Hom", "limit": 2}),
                (19, "simtho_collocations", {"cql": '[word="ܕܪܕ"]'}),
                (20, "simtho_keywords", {"reference_corpus": "simthoV3b", "pattern": "ܕܪܕ"}),
                (21, "sedra_lookup_word", {"query": "ܐܒܪܐ"}),
                (22, "sedra_get_lexeme", {"lexeme_id": 42}),
                (50, "sedra_get_root", {"root_id": 42}),
            ]:
                disabled = request(index, "tools/call", {
                    "name": name, "arguments": args,
                })
                assert disabled.get("isError"), disabled
                assert json.loads(disabled["content"][0]["text"])["error"] == "live_disabled"
                assert disabled["structuredContent"]["error"] == "live_disabled"
            profile = request(10, "tools/call", {
                "name": "simtho_corpus_info", "arguments": {},
            })
            profile = json.loads(profile["content"][0]["text"])
            assert profile["corpus"] == "simthoV4"
            assert profile["profile_is_static"] is True
            assert profile["verified_modes"] == ["basic", "document_restricted_cql", "fullref_http", "hit_metadata_mcp", "frequency_http", "frequency_mcp", "context_http", "context_mcp", "lexical_attributes_http", "lemma_frequency_http", "lexical_attributes_mcp", "pagination_mcp", "zero_mcp", "lemma_mcp", "reduced_phrase_mcp", "wordlist_http", "wordlist_mcp", "corpora_http", "corp_info_http", "corpus_discovery_mcp", "legacy_word_metadata_mcp", "metadata_values_http", "metadata_values_mcp", "document_anchor_http", "document_catalogue_mcp", "collx_http", "collx_mcp", "keywords_http", "keywords_mcp", "extended_frequency_display_http", "extended_frequency_display_mcp", "server_sort_http", "typed_filters_sort_mcp", "next_word_filter_http", "next_word_filter_mcp", "previous_word_filter_sort_http", "previous_word_filter_sort_mcp", "neighbor_frequency_http", "neighbor_frequency_mcp"]
            invalid_page = request(9, "tools/call", {
                "name": "simtho_search",
                "arguments": {"text": "ܡܠܟܐ", "page_size": 1000},
            })
            assert invalid_page.get("isError"), invalid_page
            assert json.loads(invalid_page["content"][0]["text"])["error"] == "invalid_query"
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()


if __name__ == "__main__":
    main()
