# Browser request evidence (2026-12-02)

Source: maintainer-supplied browser Copy as cURL captures. These establish browser request shape, not independent HTTP success or permission for unattended use. No original headers, cookies, browser state or textual responses are stored.

| Method | Path | Observed operation |
|---|---|---|
| POST | /bonito-free/run.cgi/concordance | Basic and CQL concordance |
| POST | /bonito-free/run.cgi/freqml | Multi-level frequency distribution |
| GET | /bonito-free/run.cgi/findx_list | Frequency index listing |
| GET | /bonito-free/run.cgi/wordlist | Word list |
| POST | /bonito-free/run.cgi/extract_keywords | Corpus comparison / keywords |

Host https://simtho.bethmardutho.org, corpus simthoV4 (comparison corpus simthoV3b). No Authorization header or authentication cookie appeared in the supplied capture; consent cookies were present. Cookie-free basic replay was subsequently confirmed; see [live validation](live-validation.md).

## Concordance

POST with URL query parameters:

- corpname=simthoV4, attrs=word, refs==doc.id (value is literally =doc.id)
- attr_allpos=all, viewmode=kwic, cup_hl=q, structs=s,g
- fromp=1, pagesize=20 (the UI also issued a 1000-line request; adapter intentionally caps at 20)
- kwicleftctx=100#, kwicrightctx=100# (units not established)
- json={"concordance_query":[{"queryselector":"iqueryrow","iquery":"ܕܕ"}]}

Content-Type application/x-www-form-urlencoded; form body contains results_url, a nested UI fragment with search settings and encoded operations. The captured results_url keyword did not agree with the JSON search query. It may be stale UI state. The offline builder constructs a coherent candidate fragment; its minimality and server relevance remain untested. No assumption that iquery implements an exact word, lemma, or CQL search.

Do not substitute the historical /bonito/run.cgi/view GET method. The observed concordance response is decoded by src/simtho_response.rs; the generic parser is historical.

## Advanced CQL and multi-level frequency (second browser capture)

The captured concordance and freqml POST requests both use:

```json
{"concordance_query":[{"queryselector":"cqlrow","cql":"<doc>","default_attr":""}]}
```

The example is evidence of request shape only; it is a broad query and must not be automatically executed. CQL can express exact word, reduced form, lemma and phrase searches using the existing offline query builder.

The freqml route takes format=json, fmaxitems, fpage, freq_sort=freq, group=0, showpoc=1, showreltt=1, showrel=1, freqlevel=2, ml1attr=doc.Translation, ml2attr=word and ml1ctx=ml2ctx=NaN0. The ctx values are opaque until verified. The UI form body encodes f_freqml as a list of {attr,context:"0",base:"kwic"} objects. The offline candidate builder allows one or two distinct allowlisted attributes and caps fmaxitems at 50, rather than the observed 5000. Output limits do not bound backend query cost.

A two-level doc.id/word response was independently observed in run 47074826989; see docs/frequency.md. Other attribute combinations and doc.Translation value semantics remain unverified.

## Observed concordance response (third maintainer capture)

API version open-5.63.9, Manatee 2.36.7-open-2.223.6. A basic search returned 38 occurrences, fullsize 38, finished=1, concordance_size_limit=0. The effective q is a CQL disjunction of lc and lemma for that particular unmarked query. Do not generalize to every basic search.

- Lines: Left/Kwic/Right arrays contain token objects with str, usually no class; KWIC contains coll=1. Preserve segments verbatim without guessing whitespace or normalizing OCR.
- Each line has toknum, hitlen, Refs, Tbl_refs, Links, linegroup, linegroup_id. Links may be empty or contain {url,mediatype:"image"} with a precise IIIF image crop. Keep original URLs as evidence; never automatically fetch them or treat scan filename indices as printed page numbers.
- request echoes corpname, concordance_query, fromp and pagesize (strings). Validate against the submitted request before accepting hits. The server echoed a 1000-page-size UI request; our adapter still caps requests at 20.
- q contains effective query operations. Preserve them separately from user input. Counts concsize/fullsize/relsize and concordance_size_limit are reported fields; no unique-attestation inference.
- sc_strcts includes doc, chapter, para, title, section, verse, note, book, psalm, subsection, letter, page, line, lemma, sublemma, folio, column, volume, margin, heading, footnotes, s, stanza, question, red, arabic. Their attribute schemas require separate discovery.
- Duplicate corpus positions can share identical context and the exact same IIIF crop. Flag possible duplicates within the returned page; never silently collapse occurrences or extrapolate unique counts.

Only synthetic replacement tokens, document IDs and image URLs are retained in tests. No captured corpus passages or response bodies are committed.

## Required next evidence

- Concordance JSON shape captured; one basic replay passed HTTP and media-type checks. CQL and other response modes remain unverified.
- HTTP status/content type and redacted frequency response shape (optional for the concordance MVP). The CQL envelope is now captured.
- Broader provider access-policy review remains necessary; no automatic corpus harvesting.

No automated traffic, large page sizes, full wordlists or keyword extraction in CI. Do not copy browser cookies into clients.
