"""Single selective collocation query; log statistics, no concordance passages."""
import json
import urllib.parse as u
import urllib.request as r
import urllib.error
class NoRedirect(r.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

base = "https://simtho.bethmardutho.org"
cql = '[word="ܕܪܕ"] within <doc id="Nars:Hom"/>'
params = [
    ("corpname","simthoV4"), ("format","json"),
    ("cattr","word"), ("cfromw","-2"), ("ctow","2"),
    ("cminfreq","1"), ("cminbgr","1"), ("cmaxitems","5"),
    ("cbgrfns","t"), ("cbgrfns","m"), ("csortfn","f"),
    ("json",json.dumps({"concordance_query":[{"queryselector":"cqlrow","cql":cql,"default_attr":""}]})),
]
fragment = u.urlencode({"corpname":"simthoV4","tab":"basic","queryselector":"cql","cql":cql,"showresults":"1"})
req = r.Request(base+"/bonito-free/run.cgi/collx?"+u.urlencode(params),
                data=u.urlencode({"results_url":base+"/#concordance?"+fragment}).encode(),
                headers={"User-Agent":"simtho-mcp/0.1.0","Accept":"application/json","Content-Type":"application/x-www-form-urlencoded"})
opener = r.build_opener(r.ProxyHandler({}), NoRedirect())
try:
    with opener.open(req,timeout=20) as res:
        raw = res.read(65537)
        print(json.dumps({"status":res.status,"media_type":res.headers.get_content_type(),"bytes":len(raw)}),flush=True)
        if len(raw)>65536 or res.headers.get_content_type() not in ("application/json","text/json"):
            raise SystemExit(1)
        data = json.loads(raw)
        if not isinstance(data,dict):
            raise SystemExit(1)
        if data.get("error"):
            err=data["error"]
            # Log a short plain error only, not a server-generated page or text.
            print(json.dumps({"ok":False,"error_type":type(err).__name__,"error":err[:200] if isinstance(err,str) and "<" not in err and "http" not in err else "redacted","keys":list(data)}))
            raise SystemExit(1)
        rows=data.get("Items")
        if not isinstance(rows,list) or len(rows)>5:
            print(json.dumps({"ok":False,"reason":"unexpected_rows","keys":list(data)}))
            raise SystemExit(1)
        # Keep statistical columns, omit collocate text and generated links.
        echo=data.get("request",{})
        print(json.dumps({"keys":list(data),"head":data.get("Head"),"rows":[{k:v for k,v in row.items() if k in ("freq","Stats","frq")} for row in rows],"row_keys":[list(row) for row in rows],"echo":{k:v for k,v in echo.items() if k not in ("results_url","json")},"scalars":{k:v for k,v in data.items() if isinstance(v,(int,float,bool)) or k in ("attrname","api_version","manatee_version")}},ensure_ascii=True),flush=True)
        print(json.dumps({"ok":True,"rows":len(rows)}))
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError) as error:
    print(json.dumps({"error":type(error).__name__}))
    raise SystemExit(1)
