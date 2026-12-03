"""One selective comparison of compatible word attributes across corpus versions."""
import json
import urllib.parse as u
import urllib.request as r
import urllib.error
class NoRedirect(r.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None
base = "https://simtho.bethmardutho.org"
params = {
    "corpname":"simthoV4","ref_corpname":"simthoV3b",
    "alnum":"1","icase":"0","k_attr":"word","attr":"word","maxfreq":"0",
    "minfreq":"1","onealpha":"1","simple_n":"1","include_nonwords":"0",
    "keywords":"1","wlpat":"ܕܪܕ","max_keywords":"5","reldocf":"0",
}
req = r.Request(base+"/bonito-free/run.cgi/extract_keywords?"+u.urlencode(params),
                data=u.urlencode({"results_url":base+"/#keywords?"+u.urlencode(params)}).encode(),
                headers={"User-Agent":"simtho-mcp/0.1.0","Accept":"application/json","Content-Type":"application/x-www-form-urlencoded"})
opener=r.build_opener(r.ProxyHandler({}),NoRedirect())
try:
    with opener.open(req,timeout=20) as res:
        raw=res.read(65537)
        print(json.dumps({"status":res.status,"media_type":res.headers.get_content_type(),"bytes":len(raw)}),flush=True)
        if len(raw)>65536 or res.headers.get_content_type() not in ("application/json","text/json"):
            raise SystemExit(1)
        data=json.loads(raw)
        if not isinstance(data,dict):
            raise SystemExit(1)
        if data.get("error"):
            err=data["error"]
            print(json.dumps({"ok":False,"error_type":type(err).__name__,"error":err[:200] if isinstance(err,str) and "<" not in err and "http" not in err else "redacted"}))
            raise SystemExit(1)
        def shape(v,depth=0):
            if depth>7: return "<depth>"
            if isinstance(v,dict):
                return {k:shape(x,depth+1) for k,x in list(v.items())[:80] if k not in ("results_url","pfilter","nfilter","pfilter_list","nfilter_list")}
            if isinstance(v,list):
                return {"length":len(v),"examples":[shape(x,depth+1) for x in v[:5]]}
            if isinstance(v,str):
                return v if len(v)<=100 and not v.startswith("http") else "<str>"
            return v
        print(json.dumps({"shape":shape(data)},ensure_ascii=True),flush=True)
        print(json.dumps({"ok":True,"note":"Schema captured; comparison semantics require inspection"}))
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError) as error:
    print(json.dumps({"error":type(error).__name__}))
    raise SystemExit(1)
