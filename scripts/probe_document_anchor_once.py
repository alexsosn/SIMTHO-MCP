"""One selective document-anchor concordance; log metadata only."""
import json
import urllib.parse as u
import urllib.request as r
import urllib.error

class NoRedirect(r.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

base = "https://simtho.bethmardutho.org"
query = '<doc id="Nars:Hom"/>'
refs = "=doc.id,=doc.Author,=doc.WorkingTitle"
params = {
    "corpname":"simthoV4", "attrs":"word", "refs":refs,
    "attr_allpos":"all", "viewmode":"kwic", "cup_hl":"q",
    "structs":"s,g", "fromp":"1", "pagesize":"2",
    "kwicleftctx":"1#", "kwicrightctx":"1#",
    "json":json.dumps({"concordance_query":[{"queryselector":"cqlrow","cql":query,"default_attr":""}]}),
}
fragment = u.urlencode({"corpname":"simthoV4","tab":"basic","queryselector":"cql","cql":query,"showresults":"1"})
req = r.Request(base+"/bonito-free/run.cgi/concordance?"+u.urlencode(params),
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
        if not isinstance(data,dict) or data.get("error"):
            print(json.dumps({"ok":False,"reason":"application_error"}))
            raise SystemExit(1)
        echo = data.get("request",{})
        lines = data.get("Lines",[])
        # Do not log Left, Kwic, Right, links or any text.
        if not isinstance(lines,list) or len(lines)>2:
            raise SystemExit("Unexpected result size")
        print(json.dumps({"phase":"anchor","counts":{k:data.get(k) for k in ("concsize","fullsize","finished","concordance_size_limit")},"echo":{"corpname":echo.get("corpname"),"refs":echo.get("refs"),"pagesize":echo.get("pagesize"),"concordance_query":echo.get("concordance_query")},"rows":[{"toknum":line.get("toknum"),"hitlen":line.get("hitlen"),"Refs":line.get("Refs"),"Tbl_refs":line.get("Tbl_refs")} for line in lines]},ensure_ascii=True),flush=True)
        ok = echo.get("corpname")=="simthoV4" and echo.get("refs")==refs and len(lines)>0 and all(isinstance(line.get("Refs"),list) and len(line["Refs"])==3 and line["Refs"][0]=="Nars:Hom" for line in lines)
        print(json.dumps({"ok":ok,"note":"Document anchor semantics need manual inspection"}))
        raise SystemExit(0 if ok else 1)
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError) as error:
    print(json.dumps({"error":type(error).__name__}))
    raise SystemExit(1)
