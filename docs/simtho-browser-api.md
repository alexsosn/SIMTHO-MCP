# Browser request evidence (2026-12-02)

Source: maintainer-supplied browser Copy as cURL captures. These establish browser request shape, not independent HTTP success or permission for unattended use. No original headers, cookies, browser state or textual responses are stored.

| Method | Path | Observed operation |
|---|---|---|
| POST | /bonito-free/run.cgi/concordance | Basic and CQL concordance |
| POST | /bonito-free/run.cgi/freqml | Multi-level frequency distribution |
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

## Advanced CQL and multi-level frequency (second browser capture)

The captured concordance and freqml POST requests both use:

```json
{"concordance_query":[{"queryselector":"cqlrow","cql":"<doc>","default_attr":""}]}
```

The example is evidence of request shape only; it is a broad query and must not be automatically executed. CQL can express exact word, reduced form, lemma and phrase searches using the existing offline query builder.

The freqml route takes format=json, fmaxitems, fpage, freq_sort=freq, group=0, showpoc=1, showreltt=1, showrel=1, freqlevel=2, ml1attr=doc.Translation, ml2attr=word and ml1ctx=ml2ctx=NaN0. The ctx values are opaque until verified. The UI form body encodes f_freqml as a list of {attr,context:"0",base:"kwic"} objects. The offline candidate builder allows one or two distinct allowlisted attributes and caps fmaxitems at 50, rather than the observed 5000. Output limits do not bound backend query cost.

The response schema and semantics of doc.Translation values are not yet established. No frequency results are implemented.

## Required next evidence

- HTTP status, content type and top-level JSON keys/types from a single small concordance response; one redacted hit with original field names/types is sufficient.
- HTTP status/content type and redacted frequency response shape (optional for the concordance MVP). The CQL envelope is now captured.
- Bounded cookie-free replay if allowed, and provider access-policy review.

No automated traffic, large page sizes, full wordlists or keyword extraction in CI. Do not copy browser cookies into clients.
