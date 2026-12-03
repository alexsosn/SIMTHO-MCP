"""Test one documented server-side sort chain on a known five-hit query."""
import json
import urllib.parse
import urllib.request
import urllib.error

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

query = 'q[word="ܕܪܕ"] within <doc id="Nars:Hom"/>'
sort = 'sword/ 1>0'
params = [
    ("corpname", "simthoV4"), ("q", query), ("q", sort),
    ("format", "json"), ("asyn", "0"), ("fromp", "1"), ("pagesize", "5"),
    ("attrs", "word"), ("refs", "=doc.id"), ("viewmode", "kwic"),
    ("kwicleftctx", "-1"), ("kwicrightctx", "1"),
]
url = "https://simtho.bethmardutho.org/bonito-free/run.cgi/view?"
request = urllib.request.Request(url + urllib.parse.urlencode(params), headers={
    "User-Agent": "simtho-mcp/0.1.0", "Accept": "application/json"})
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())
try:
    with opener.open(request, timeout=20) as res:
        raw = res.read(65537)
        print(json.dumps({"status":res.status,"media_type":res.headers.get_content_type(),"bytes":len(raw)}),flush=True)
        if len(raw)>65536 or res.headers.get_content_type() not in ("application/json","text/json"):
            raise SystemExit(1)
        data = json.loads(raw)
        if not isinstance(data, dict) or data.get("error"):
            print(json.dumps({"ok":False,"reason":"application_error"}))
            raise SystemExit(1)
        lines = data.get("Lines")
        if not isinstance(lines,list) or len(lines)>5:
            raise SystemExit("Unexpected result size")
        positions = [line.get("toknum") for line in lines]
        echo = data.get("request", {})
        chain = data.get("q")
        ok = (isinstance(chain,list) and sort in chain and len(lines)==5
              and data.get("concsize")==5 and data.get("finished")==1
              and all(isinstance(p,int) for p in positions)
              and len(set(positions))==5)
        print(json.dumps({"ok":ok,"effective_chain":chain,"counts":{k:data.get(k) for k in ("concsize","fullsize","finished")},"positions":positions,"echo_keys":list(echo),"response_keys":list(data)},ensure_ascii=True),flush=True)
        raise SystemExit(0 if ok else 1)
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError) as error:
    print(json.dumps({"error":type(error).__name__}))
    raise SystemExit(1)
