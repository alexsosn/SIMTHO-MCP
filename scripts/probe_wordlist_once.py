"""One restrictive public wordlist query; do not log arbitrary corpus strings."""
import json
import urllib.parse as u
import urllib.request as r
import urllib.error

class NoRedirect(r.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

base = "https://simtho.bethmardutho.org"
params = {
    "corpname": "simthoV4", "wlmaxitems": "5", "wlsort": "frq",
    "wlattr": "lc", "wlpat": "ܕܪܕ", "wlminfreq": "1", "wlicase": "0",
    "wlmaxfreq": "0", "wltype": "simple", "include_nonwords": "0",
    "random": "0", "relfreq": "1", "reldocf": "1", "wlpage": "1",
}
params["results_url"] = base + "/#wordlist?" + u.urlencode(params)
url = base + "/bonito-free/run.cgi/wordlist?" + u.urlencode(params)
req = r.Request(url, headers={"User-Agent": "simtho-mcp/0.1.0", "Accept": "application/json"})
opener = r.build_opener(r.ProxyHandler({}), NoRedirect())
allowed = set(params.values()) | {"ܕܪܕ"}
def redact(v, depth=0):
    if depth > 9:
        return "<depth>"
    if isinstance(v, dict):
        return {k: redact(x, depth+1) for k,x in list(v.items())[:80] if k != "results_url"}
    if isinstance(v, list):
        return [redact(x, depth+1) for x in v[:5]]
    if isinstance(v, str):
        return v if v in allowed or (len(v)<=20 and v.replace(".","",1).isdigit()) else "<str>"
    return v
try:
    with opener.open(req, timeout=20) as res:
        raw = res.read(65537)
        print(json.dumps({"status":res.status,"media_type":res.headers.get_content_type(),"bytes":len(raw)}))
        if len(raw)>65536 or res.headers.get_content_type() not in ("application/json","text/json"):
            raise SystemExit(1)
        data = json.loads(raw)
        if not isinstance(data, dict) or data.get("error"):
            print("Unexpected response; body omitted")
            raise SystemExit(1)
        print(json.dumps({"schema":redact(data)}, ensure_ascii=True))
        print(json.dumps({"top_level_list_lengths":{k:len(v) for k,v in data.items() if isinstance(v,list)}}))
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError) as error:
    print(json.dumps({"error":type(error).__name__}))
    raise SystemExit(1)
