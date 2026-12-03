"""Discover public corpus identities, then inspect one known corpus schema."""
import json
import re
import time
import urllib.parse as u
import urllib.request as r
import urllib.error

class NoRedirect(r.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

base = "https://simtho.bethmardutho.org/bonito-free/run.cgi/"
opener = r.build_opener(r.ProxyHandler({}), NoRedirect())
def get(route, params):
    req = r.Request(base + route + "?" + u.urlencode(params), headers={
        "User-Agent":"simtho-mcp/0.1.0", "Accept":"application/json"})
    with opener.open(req, timeout=20) as res:
        raw = res.read(131073)
        print(json.dumps({"route":route,"status":res.status,"media_type":res.headers.get_content_type(),"bytes":len(raw)}),flush=True)
        if len(raw)>131072 or res.headers.get_content_type() not in ("application/json","text/json"):
            raise RuntimeError("response_bounds")
        data = json.loads(raw)
        if isinstance(data, dict) and data.get("error"):
            raise RuntimeError("upstream_error")
        return data

def shape(value, depth=0):
    if depth > 5:
        return "<depth>"
    if isinstance(value,dict):
        return {k:shape(v,depth+1) for k,v in list(value.items())[:80]}
    if isinstance(value,list):
        return {"length":len(value),"examples":[shape(x,depth+1) for x in value[:5]]}
    if isinstance(value,str):
        if len(value)<100 and re.fullmatch(r"[a-zA-Z0-9_.:/ -]+",value) and not value.startswith("http"):
            return value
        return "<str>"
    return value

try:
    corpora=get("corpora",{"format":"json"})
    print(json.dumps({"corpora":shape(corpora)},ensure_ascii=True),flush=True)
    time.sleep(10.2)
    info=get("corp_info",{"corpname":"simthoV4","format":"json"})
    if not isinstance(info,dict):
        raise RuntimeError("unexpected_info")
    print(json.dumps({"corp_info":shape(info)},ensure_ascii=True),flush=True)
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError,RuntimeError) as error:
    print(json.dumps({"error":type(error).__name__}))
    raise SystemExit(1)
