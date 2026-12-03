"""Isolated one-position context schema diagnostic; no text is logged."""
import json
import re
import urllib.parse
import urllib.request
import urllib.error

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

params = {"corpname": "simthoV4", "pos": "4571901", "hitlen": "1",
          "detail_left_ctx": "25", "detail_right_ctx": "25", "structs": "s,g"}
url = "https://simtho.bethmardutho.org/bonito-free/run.cgi/widectx?" + urllib.parse.urlencode(params)
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())
request = urllib.request.Request(url, headers={
    "User-Agent": "simtho-mcp/0.1.0", "Accept": "application/json",
})
try:
    with opener.open(request, timeout=20) as response:
        raw = response.read(65537)
        print(json.dumps({"status": response.status, "media_type": response.headers.get_content_type(), "bytes": len(raw)}))
        if len(raw) > 65536 or response.headers.get_content_type() not in ("application/json", "text/json"):
            raise SystemExit(1)
        data = json.loads(raw)
        if not isinstance(data, dict) or data.get("error"):
            print("Unexpected upstream response; body omitted")
            raise SystemExit(1)
        print(json.dumps({"keys": sorted(data), "types": {k: type(v).__name__ for k,v in data.items()}}))
        echo = data.get("request", {})
        if not isinstance(echo, dict):
            raise SystemExit(1)
        print(json.dumps({"echo_matches": {k: str(echo.get(k)) == v for k,v in params.items()}}))
        content = data.get("content")
        if not isinstance(content, list) or len(content) > 512:
            raise SystemExit(1)
        segments = []
        for seg in content:
            if not isinstance(seg, dict) or not isinstance(seg.get("str"), str):
                raise SystemExit(1)
            cls = seg.get("class")
            segments.append({"keys": sorted(seg), "chars": len(seg["str"]),
                "class": cls if isinstance(cls, str) and re.fullmatch(r"[a-zA-Z0-9 _-]{0,40}", cls) else None,
                "known_surface_match": seg["str"].strip() == "ܕܪܕ"})
        print(json.dumps({"segments": segments, "segment_count": len(content),
            "total_chars": sum(x["chars"] for x in segments),
            "position_matches": str(data.get("pos")) == params["pos"],
            "maxcontent": data.get("maxcontent") if isinstance(data.get("maxcontent"), int) else None,
            "leftlink_present": bool(data.get("leftlink")), "rightlink_present": bool(data.get("rightlink")),
            "doc_id_matches": data.get("doc_id") == "Nars:Hom",
            "wrapdetail_type": type(data.get("wrapdetail")).__name__,
            "deletewrap": data.get("deletewrap") if isinstance(data.get("deletewrap"), bool) else None}))
        if not all(str(echo.get(k)) == v for k,v in params.items()) or str(data.get("pos")) != params["pos"]:
            raise SystemExit(1)
except urllib.error.HTTPError as error:
    print(json.dumps({"status": error.code, "error": "http_error"}))
    raise SystemExit(1)
except (OSError, ValueError, TypeError) as error:
    print(json.dumps({"error": type(error).__name__}))
    raise SystemExit(1)
