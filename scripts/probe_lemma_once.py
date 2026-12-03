"""Two bounded diagnostic requests; no passages logged."""
import json
import re
import time
import urllib.parse as u
import urllib.request as r
import urllib.error

class NoRedirect(r.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

base = "https://simtho.bethmardutho.org"
query = '[lc="ܥܒܕ"] within <doc id="Nars:Hom"/>'
row = {"queryselector": "cqlrow", "cql": query, "default_attr": ""}
common = {"corpname": "simthoV4", "json": json.dumps({"concordance_query": [row]}, ensure_ascii=False)}
ui = base + "/#concordance?corpname=simthoV4&tab=basic&queryselector=cql&cql=" + u.quote(query, safe="") + "&showresults=1"
opener = r.build_opener(r.ProxyHandler({}), NoRedirect())

def post(route, params, url):
    req = r.Request(base + "/bonito-free/run.cgi/" + route + "?" + u.urlencode(params), data=u.urlencode({"results_url": url}).encode(), headers={"User-Agent": "simtho-mcp/0.1.0", "Accept": "application/json", "Content-Type": "application/x-www-form-urlencoded"})
    with opener.open(req, timeout=20) as res:
        raw = res.read(65537)
        print(json.dumps({"route": route, "status": res.status, "media_type": res.headers.get_content_type(), "bytes": len(raw)}))
        if len(raw) > 65536 or res.headers.get_content_type() not in ("application/json", "text/json"):
            raise RuntimeError("response bounds")
        data = json.loads(raw)
        if not isinstance(data, dict) or data.get("error"):
            raise RuntimeError("unexpected response")
        echo = data.get("request", {})
        if echo.get("corpname") != "simthoV4" or echo.get("concordance_query") != [row]:
            raise RuntimeError("echo mismatch")
        return data

def lexical(value):
    # Short Syriac labels, not passages; preserve separators, no arbitrary text.
    if isinstance(value, str) and len(value) <= 120 and re.fullmatch(r"[\u0700-\u074f\u0860-\u086f |,;:/_=\-0-9.]*", value):
        return value
    return "<redacted>"

def segment(seg):
    result = {}
    for key, value in seg.items():
        if key == "str":
            result[key] = lexical(value)
        elif key in ("coll", "toknum") and isinstance(value, int):
            result[key] = value
        elif key == "class" and isinstance(value, str) and re.fullmatch(r"[a-zA-Z0-9 _-]{0,40}", value):
            result[key] = value
        elif isinstance(value, list):
            result[key] = [lexical(v) for v in value[:8]]
        elif isinstance(value, str):
            result[key] = lexical(value)
        else:
            result[key] = {"type": type(value).__name__}
    return result

try:
    params = dict(common, attrs="word,lc,lemma", refs="=doc.id", attr_allpos="all", viewmode="kwic", cup_hl="q", structs="s,g", fromp="1", pagesize="5", kwicleftctx="5#", kwicrightctx="5#")
    data = post("concordance", params, ui)
    hits = data.get("Lines")
    if not isinstance(hits, list) or len(hits) > 5 or data["request"].get("attrs") != params["attrs"]:
        raise RuntimeError("unexpected concordance shape")
    print(json.dumps({"lemma_concordance": {"concsize": data.get("concsize"), "fullsize": data.get("fullsize"), "finished": data.get("finished"), "returned": len(hits), "hits": [{"toknum": hit.get("toknum"), "document_matches": hit.get("Refs") == ["Nars:Hom"], "kwic": [segment(seg) for seg in hit.get("Kwic", [])[:8]]} for hit in hits]}}, ensure_ascii=True))
    time.sleep(2)
    attrs = ["lc", "lemma"]
    fp = dict(common, format="json", fmaxitems="5", fpage="1", freq_sort="freq", group="0", showpoc="1", showreltt="1", showrel="1", freqlevel="2", ml1attr="lc", ml1ctx="NaN0", ml2attr="lemma", ml2ctx="NaN0")
    levels = [{"attr": attr, "context": "0", "base": "kwic"} for attr in attrs]
    table = post("freqml", fp, ui + "&f_freqml=" + u.quote(json.dumps(levels), safe="") + "&f_tab=advanced")
    blocks = table.get("Blocks")
    if not isinstance(blocks, list) or len(blocks) != 1:
        raise RuntimeError("unexpected table shape")
    block = blocks[0]
    items = block.get("Items")
    if not isinstance(items, list) or len(items) > 5:
        raise RuntimeError("row bounds")
    print(json.dumps({"lemma_frequency": {"total": block.get("total"), "totalfrq": block.get("totalfrq"), "concsize": table.get("concsize"), "fullsize": table.get("fullsize"), "lastpage": table.get("lastpage"), "wllimit": table.get("wllimit"), "rows": [{"values": [lexical(cell.get("n")) for cell in item.get("Word", [])], "frq": item.get("frq")} for item in items]}}, ensure_ascii=True))
except urllib.error.HTTPError as error:
    print(json.dumps({"status": error.code, "error": "http_error"}))
    raise SystemExit(1)
except (OSError, ValueError, TypeError, KeyError, RuntimeError) as error:
    print(json.dumps({"error": type(error).__name__}))
    raise SystemExit(1)
