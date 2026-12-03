"""One frequency schema diagnostic. No raw corpus response is logged."""
import json
import re
import urllib.parse
import urllib.request
import urllib.error

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

query = '[word="ܕܪܕ"] within <doc id="Nars:Hom"/>'
attrs = ["doc.id", "word"]
params = {
    "corpname": "simthoV4", "format": "json", "fmaxitems": "5", "fpage": "1",
    "freq_sort": "freq", "group": "0", "showpoc": "1", "showreltt": "1",
    "showrel": "1", "freqlevel": "2",
    "ml1attr": attrs[0], "ml1ctx": "NaN0", "ml2attr": attrs[1], "ml2ctx": "NaN0",
    "json": json.dumps({"concordance_query": [{"queryselector": "cqlrow", "cql": query, "default_attr": ""}]}, ensure_ascii=False),
}
levels = [{"attr": attr, "context": "0", "base": "kwic"} for attr in attrs]
url = "https://simtho.bethmardutho.org/bonito-free/run.cgi/freqml?" + urllib.parse.urlencode(params)
ui = (
    "https://simtho.bethmardutho.org/#concordance?corpname=simthoV4&tab=basic&queryselector=cql&cql="
    + urllib.parse.quote(query, safe="") + "&showresults=1&f_freqml="
    + urllib.parse.quote(json.dumps(levels), safe="") + "&f_tab=advanced"
)
form = urllib.parse.urlencode({"results_url": ui}).encode()
request = urllib.request.Request(url, data=form, headers={
    "User-Agent": "simtho-mcp/0.1.0", "Accept": "application/json",
    "Content-Type": "application/x-www-form-urlencoded",
})
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())
allowed = {
    "simthoV4", "Nars:Hom", "ܕܪܕ", "doc.id", "word", "NaN0", "cqlrow",
    query, "", "freq", "json", "kwic", "0", "1", "2", "5",
    "open-5.63.9", "2.36.7-open-2.223.6"
}

def redact(value, depth=0):
    if depth > 12:
        return "<depth-limit>"
    if isinstance(value, dict):
        return {key if re.fullmatch(r"[A-Za-z0-9_.#-]{1,80}", key) else "<redacted-key>": redact(item, depth + 1)
                for key, item in list(value.items())[:100] if key != "results_url"}
    if isinstance(value, list):
        return [redact(item, depth + 1) for item in value[:5]]
    if isinstance(value, str):
        if value in allowed or re.fullmatch(r"-?\d{1,15}(?:\.\d{1,10})?", value):
            return value
        return "<string>"
    return value

try:
    with opener.open(request, timeout=20) as response:
        raw = response.read(65537)
        print(json.dumps({"status": response.status, "media_type": response.headers.get_content_type(), "bytes": len(raw)}))
        if len(raw) > 65536 or response.headers.get_content_type() not in ("application/json", "text/json"):
            raise SystemExit(1)
        data = json.loads(raw)
        if not isinstance(data, dict) or data.get("error"):
            print("Unexpected upstream response; body omitted")
            raise SystemExit(1)
        print(json.dumps({"schema_sample": redact(data)}, ensure_ascii=True))
        print(json.dumps({"top_level_list_lengths": {k: len(v) for k,v in data.items() if isinstance(v,list)}}))
except urllib.error.HTTPError as error:
    print(json.dumps({"status": error.code, "error": "http_error"}))
    raise SystemExit(1)
except (OSError, ValueError, TypeError) as error:
    print(json.dumps({"error": type(error).__name__}))
    raise SystemExit(1)
