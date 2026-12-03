"""Three paced selective queries: one-level genre, 3-level table, configurable POS display."""
import json
import time
import urllib.parse as u
import urllib.request as r
import urllib.error
class NoRedirect(r.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None
base="https://simtho.bethmardutho.org"
cql='[word="ܕܪܕ"] within <doc id="Nars:Hom"/>'
query=json.dumps({"concordance_query":[{"queryselector":"cqlrow","cql":cql,"default_attr":""}]})
opener=r.build_opener(r.ProxyHandler({}),NoRedirect())
def call(route,p):
    req=r.Request(base+"/bonito-free/run.cgi/"+route+"?"+u.urlencode(p),
        data=u.urlencode({"results_url":base+"/#concordance?"+u.urlencode({"corpname":"simthoV4","tab":"basic","queryselector":"cql","cql":cql,"showresults":"1"})}).encode(),
        headers={"User-Agent":"simtho-mcp/0.1.0","Accept":"application/json","Content-Type":"application/x-www-form-urlencoded"})
    with opener.open(req,timeout=20) as res:
        raw=res.read(65537)
        print(json.dumps({"route":route,"status":res.status,"bytes":len(raw)}),flush=True)
        if len(raw)>65536 or res.headers.get_content_type() not in ("application/json","text/json"):
            raise RuntimeError("bounds")
        d=json.loads(raw)
        if not isinstance(d,dict) or d.get("error"):
            print(json.dumps({"error":"application_error"}),flush=True)
            raise RuntimeError("application_error")
        return d
try:
    for i,attrs in enumerate([["doc.Genre"],["doc.Genre","doc.Meter","word"]]):
        if i: time.sleep(10.2)
        p={"corpname":"simthoV4","format":"json","fmaxitems":"5","fpage":"1","freq_sort":"freq","group":"0","showpoc":"1","showreltt":"1","showrel":"1","freqlevel":str(len(attrs)),"json":query}
        for j,a in enumerate(attrs,1):
            p["ml%dattr"%j]=a
            p["ml%dctx"%j]="NaN0"
        d=call("freqml",p)
        print(json.dumps({"phase":"frequency","attrs":attrs,"blocks":[{"head":b.get("Head"),"total":b.get("total"),"totalfrq":b.get("totalfrq"),"rows":[{"values":len(row.get("Word",[])),"frq":row.get("frq")} for row in b.get("Items",[])]} for b in d.get("Blocks",[])],"counts":{k:d.get(k) for k in ("concsize","fullsize","lastpage","wllimit")},"echo":{k:v for k,v in d.get("request",{}).items() if k not in ("results_url","json")}},ensure_ascii=True),flush=True)
        if d.get("concsize")!=5 or len(d.get("Blocks",[]))!=1: raise RuntimeError("counts")
    time.sleep(10.2)
    p={"corpname":"simthoV4","attrs":"word,lc,lemma,pos","refs":"=doc.id","attr_allpos":"all","viewmode":"kwic","cup_hl":"q","structs":"s,g","fromp":"1","pagesize":"1","kwicleftctx":"3#","kwicrightctx":"7#","json":query}
    d=call("concordance",p)
    print(json.dumps({"phase":"display","echo":{k:v for k,v in d.get("request",{}).items() if k in ("corpname","attrs","refs","kwicleftctx","kwicrightctx","pagesize")},"counts":{k:d.get(k) for k in ("concsize","fullsize","finished")},"lines":[{"refs":l.get("Refs"),"left_segments":len(l.get("Left",[])),"right_segments":len(l.get("Right",[])),"kwic_has_attr":[bool(t.get("attr")) for t in l.get("Kwic",[])]} for l in d.get("Lines",[])]}),flush=True)
    print(json.dumps({"ok":True}))
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError,RuntimeError) as error:
    print(json.dumps({"error":type(error).__name__}))
    raise SystemExit(1)
