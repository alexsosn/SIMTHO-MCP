"""One selective metadata wordlist probe, then bounded joint fields if supported."""
import json
import time
import urllib.parse as u
import urllib.request as r
import urllib.error

class NoRedirect(r.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

base = "https://simtho.bethmardutho.org"
opener = r.build_opener(r.ProxyHandler({}), NoRedirect())
params = {
    "corpname":"simthoV4", "wlmaxitems":"5", "wlsort":"frq",
    "wlattr":"doc.id", "wlpat":"Nars:Hom", "wlminfreq":"1",
    "wlicase":"0", "wlmaxfreq":"0", "wltype":"simple",
    "include_nonwords":"0", "random":"0", "relfreq":"1",
    "reldocf":"0", "wlpage":"1", "format":"json",
}
def get(route, p):
    p = dict(p)
    p["results_url"] = base + "/#wordlist?" + u.urlencode(p)
    req = r.Request(base+"/bonito-free/run.cgi/"+route+"?"+u.urlencode(p),
                    headers={"User-Agent":"simtho-mcp/0.1.0","Accept":"application/json"})
    with opener.open(req, timeout=20) as res:
        raw = res.read(65537)
        print(json.dumps({"route":route,"status":res.status,"media_type":res.headers.get_content_type(),"bytes":len(raw)}),flush=True)
        if len(raw)>65536 or res.headers.get_content_type() not in ("application/json","text/json"):
            raise RuntimeError("response_bounds")
        data = json.loads(raw)
        if not isinstance(data,dict) or data.get("error"):
            print(json.dumps({"route":route,"error":"upstream_error","keys":list(data) if isinstance(data,dict) else []}))
            raise RuntimeError("upstream_error")
        return data

def shape(value, depth=0):
    if depth > 7:
        return "<depth>"
    if isinstance(value,dict):
        return {k:shape(v,depth+1) for k,v in list(value.items())[:80] if k not in ("results_url","pfilter","nfilter","pfilter_list","nfilter_list")}
    if isinstance(value,list):
        return {"length":len(value),"examples":[shape(x,depth+1) for x in value[:5]]}
    if isinstance(value,str):
        # This endpoint is bibliographic metadata, not concordance passages.
        return value if len(value)<=150 and not value.startswith("http") else "<str>"
    return value

try:
    result=get("wordlist",params)
    print(json.dumps({"phase":"metadata_value","shape":shape(result)},ensure_ascii=True),flush=True)
    items=result.get("Items")
    if result.get("wlattr_label")!="doc.id" or not isinstance(items,list) or not 1<=len(items)<=5 or any(row.get("str")!="Nars:Hom" for row in items):
        print(json.dumps({"ok":False,"reason":"metadata_value_contract_not_confirmed"}))
        raise SystemExit(1)
    time.sleep(10.2)
    result=get("struct_wordlist",dict(params,wltype="struct_wordlist",wlstruct_attr1="doc.id",wlstruct_attr2="doc.Author",wlstruct_attr3="doc.WorkingTitle"))
    print(json.dumps({"phase":"joint_metadata","shape":shape(result)},ensure_ascii=True),flush=True)
    print(json.dumps({"ok":True,"note":"Schema captured; joint semantics still require inspection"}))
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError,RuntimeError) as error:
    print(json.dumps({"error":type(error).__name__}))
    raise SystemExit(1)
