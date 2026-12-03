import json
import urllib.request
import urllib.error

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

url = "https://simtho.bethmardutho.org/bonito-free/run.cgi/fullref?corpname=simthoV4&pos=4571901"
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())
request = urllib.request.Request(url, headers={
    "User-Agent": "simtho-mcp/0.1.0",
    "Accept": "application/json",
})
try:
    with opener.open(request, timeout=20) as response:
        raw = response.read(65537)
        print(json.dumps({"status": response.status, "media_type": response.headers.get_content_type(), "bytes": len(raw)}))
        if len(raw) > 65536 or response.headers.get_content_type() not in ("application/json", "text/json"):
            raise SystemExit(1)
        data = json.loads(raw)
        if not isinstance(data, dict):
            raise SystemExit(1)
        print(json.dumps({"keys": sorted(data), "api_version": data.get("api_version"), "manatee_version": data.get("manatee_version")}))
        if data.get("error"):
            print("Upstream error (body omitted)")
            raise SystemExit(1)
        echo = data.get("request", {})
        print(json.dumps({"echo": {key: echo.get(key) for key in ("corpname", "pos")}}))
        refs = data.get("Refs")
        if not isinstance(refs, list) or len(refs) > 128:
            raise SystemExit(1)
        # Field identifiers and labels only, plus the single expected doc.id
        # and position. Never print corpus text or arbitrary field values.
        fields = []
        for field in refs:
            if not isinstance(field, dict):
                raise SystemExit(1)
            item = {key: str(field.get(key, ""))[:200] for key in ("id", "name")}
            item["value_type"] = type(field.get("val")).__name__
            if field.get("id") in ("#", "doc.id"):
                item["val"] = str(field.get("val"))[:200]
            fields.append(item)
        print(json.dumps({"refs": fields}, ensure_ascii=True))
        if echo.get("corpname") != "simthoV4" or str(echo.get("pos")) != "4571901":
            raise SystemExit(1)
        if not any(f.get("id") == "doc.id" and f.get("val") == "Nars:Hom" for f in refs):
            raise SystemExit(1)
except urllib.error.HTTPError as error:
    print(json.dumps({"status": error.code, "error": "http_error"}))
    raise SystemExit(1)
except (OSError, ValueError, TypeError) as error:
    print(json.dumps({"error": type(error).__name__}))
    raise SystemExit(1)
