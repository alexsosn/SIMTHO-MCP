"""Three paced, selective view queries. Verify positive and negative filters partition baseline."""
import json
import time
import urllib.parse as u
import urllib.request as r
import urllib.error
class NoRedirect(r.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None
base="https://simtho.bethmardutho.org/bonito-free/run.cgi/view?"
query='q[word="ܕܪܕ"] within <doc id="Nars:Hom"/>'
opener=r.build_opener(r.ProxyHandler({}),NoRedirect())
def call(chain):
    params=[("corpname","simthoV4")]+[("q",q) for q in chain]+[("format","json"),("asyn","0"),("fromp","1"),("pagesize","5"),("attrs","word"),("refs","=doc.id"),("viewmode","kwic"),("kwicleftctx","-1"),("kwicrightctx","1")]
    req=r.Request(base+u.urlencode(params),headers={"User-Agent":"simtho-mcp/0.1.0","Accept":"application/json"})
    with opener.open(req,timeout=20) as res:
        raw=res.read(65537)
        if len(raw)>65536 or res.headers.get_content_type() not in ("application/json","text/json"):
            raise RuntimeError("response_bounds")
        d=json.loads(raw)
        if not isinstance(d,dict) or d.get("error"):
            raise RuntimeError("application_error")
        hits=d["Lines"]
        positions=[h["toknum"] for h in hits]
        echo=d.get("request",{}).get("q")
        print(json.dumps({"phase":"envelope","effective":d.get("q"),"echo":echo,"finished":d.get("finished"),"concsize":d.get("concsize"),"fullsize":d.get("fullsize"),"positions":positions},ensure_ascii=True),flush=True)
        if isinstance(echo,str): echo=[echo]
        if (d.get("q")!=chain and not (d.get("q") is None and d.get("concsize")==0 and d.get("fullsize")==0)) or echo!=chain or d.get("finished")!=1 or d.get("concsize")!=len(hits) or len(hits)>5 or len(set(positions))!=len(hits):
            raise RuntimeError("chain_or_count")
        return d,positions
try:
    d,baseline=call([query])
    if len(baseline)!=5:
        raise RuntimeError("baseline_changed")
    # Pick a genuinely discriminating preceding token from the actual baseline,
    # only if it is a single unmarked Syriac literal. No passage logging.
    from collections import Counter
    preceding={}
    for h in d["Lines"]:
        segments=[x["str"].strip() for x in h.get("Left",[]) if x.get("str","").strip()]
        if segments:
            preceding[h["toknum"]]=segments[-1]
    print(json.dumps({"phase":"left_shape","counts":[len(h.get("Left",[])) for h in d["Lines"]],"nonempty_lengths":[len(v) for v in preceding.values()]}),flush=True)
    candidates=Counter(v for v in preceding.values() if v and all("\u0710"<=c<="\u072f" for c in v))
    values=sorted(v for v,n in candidates.items() if 0<n<len(baseline))
    if not values:
        raise RuntimeError("no_selective_literal")
    value=values[0]
    expected={k for k,v in preceding.items() if v==value}
    print(json.dumps({"phase":"baseline","positions":baseline,"expected_positive":sorted(expected)},ensure_ascii=True),flush=True)
    time.sleep(10.2)
    op='p1>0 1>0 1 [word="'+value+'"]'
    pos,positive=call([query,op])
    print(json.dumps({"phase":"positive","positions":positive,"fullsize":pos.get("fullsize"),"concsize":pos.get("concsize"),"operation":op},ensure_ascii=True),flush=True)
    if set(positive)!=expected:
        raise RuntimeError("positive_mismatch")
    time.sleep(10.2)
    op='n1>0 1>0 1 [word="'+value+'"]'
    neg,negative=call([query,op])
    print(json.dumps({"phase":"negative","positions":negative,"fullsize":neg.get("fullsize"),"concsize":neg.get("concsize"),"operation":op},ensure_ascii=True),flush=True)
    ok=set(negative)==set(baseline)-expected and not set(positive)&set(negative)
    print(json.dumps({"ok":ok,"completed":3}),flush=True)
    raise SystemExit(0 if ok else 1)
except urllib.error.HTTPError as error:
    print(json.dumps({"status":error.code,"error":"http_error"}))
    raise SystemExit(1)
except (OSError,ValueError,TypeError,KeyError,RuntimeError) as error:
    print(json.dumps({"error":type(error).__name__,"reason":str(error) if isinstance(error,RuntimeError) else "probe_failed"}))
    raise SystemExit(1)
