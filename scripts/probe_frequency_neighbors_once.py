"""Three paced selective frequency queries: previous and next logical token, alternative sort."""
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
    for i,(ctx,sort,expected_word,expected_count) in enumerate([("1>0","freq","ܦ",2),("-1<0","freq","ܐܝܢܐ",1),("1>0","0","ܦ",2)]):
        if i: time.sleep(10.2)
        p={"corpname":"simthoV4","format":"json","fmaxitems":"5","fpage":"1","freq_sort":sort,"group":"0","showpoc":"1","showreltt":"1","showrel":"1","freqlevel":"1","ml1attr":"word","ml1ctx":ctx,"json":query}
        d=call("freqml",p)
        echo=d.get("request",{})
        blocks=d.get("Blocks",[])
        if len(blocks)!=1 or d.get("concsize")!=5 or str(echo.get("ml1ctx"))!=ctx or str(echo.get("freq_sort"))!=sort:
            raise RuntimeError("echo_or_counts")
        b=blocks[0]
        rows=b["Items"]
        matched=[row["frq"] for row in rows if row["Word"][0]["n"]==expected_word]
        print(json.dumps({"phase":"neighbor_frequency","ctx":ctx,"sort":sort,"head":b.get("Head"),"total":b["total"],"totalfrq":b["totalfrq"],"row_count":len(rows),"frequencies":[row["frq"] for row in rows],"expected_form_frequency":matched,"fcrit":d.get("fcrit"),"counts":{k:d.get(k) for k in ("concsize","fullsize","lastpage","wllimit")}},ensure_ascii=True),flush=True)
        if len(rows)>5 or b["totalfrq"]!=5 or matched!=[expected_count] or sum(row["frq"] for row in rows)!=5:
            raise RuntimeError("frequency_mismatch")
    print(json.dumps({"ok":True,"completed":3}))
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError,RuntimeError) as error:
    print(json.dumps({"error":type(error).__name__}))
    raise SystemExit(1)
