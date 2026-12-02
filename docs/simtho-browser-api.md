# Browser request evidence (2026-12-02)

Source: maintainer-supplied browser Copy as cURL captures. These establish browser request shape, not independent HTTP success or permission for unattended use. No original headers, cookies, browser state or textual responses are stored.

| Method | Path | Observed operation |
|---|---|---|
| POST | /bonito-free/run.cgi/concordance | Basic concordance |
| GET | /bonito-free/run.cgi/findx_list | Frequency index listing |
| GET | /bonito-free/run.cgi/wordlist | Word list |
| POST | /bonito-free/run.cgi/extract_keywords | Corpus comparison / keywords |

Host https://simtho.bethmardutho.org, corpus simthoV4 (comparison corpus simthoV3b). No Authorization header or authentication cookie appeared in the supplied capture; consent cookies were present. Cookie-free replay is not established.

## Concordance

POST with URL query parameters:

- corpname=simthoV4, attrs=word, refs==doc.id (value is literally =doc.id)
- attr_allpos=all, viewmode=kwic, cup_hl=q, structs=s,g
- fromp=1, pagesize=20 (the UI also issued a 1000-line request; adapter intentionally caps at 20)
- kwicleftctx=100#, kwicrightctx=100# (units not established)
- json={"concordance_query":[{"queryselector":"iqueryrow","iquery":"ܕܕ"}]}

Content-Type application/x-www-form-urlencoded; form body contains results_url, a nested UI fragment with search settings and encoded operations. The captured results_url keyword did not agree with the JSON search query. It may be stale UI state. The offline builder constructs a coherent candidate fragment; its minimality and server relevance remain untested. No assumption that iquery implements an exact word, lemma, or CQL search.

Do not substitute the historical /bonito/run.cgi/view GET method. The generic Bonito parser is only a provisional response decoder; no real response has been inspected.

## Required next evidence

- HTTP status, content type and top-level JSON keys/types from a single small concordance response; one redacted hit with original field names/types is sufficient.
- A manual Advanced/CQL search captured the same way, to establish the queryselector and query field.
- Bounded cookie-free replay if allowed, and provider access-policy review.

No automated traffic, large page sizes, full wordlists or keyword extraction in CI. Do not copy browser cookies into clients.
